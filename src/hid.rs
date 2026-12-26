use crate::{
    pad::{self, Mode},
    shared::CloseHandle,
};
use std::io::{self, Error};
use std::ptr::null;
type H = isize;
#[repr(C)]
#[derive(Default)]
struct Overlapped {
    internal: usize,
    count: usize,
    offset: [u32; 2],
    event: H,
}
#[repr(C)]
struct Attr {
    length: u32,
    vendor: u16,
    product: u16,
    version: u16,
}
#[link(
    name = "cfgmgr32",
    kind = "raw-dylib",
    import_name_type = "undecorated"
)]
extern "system" {
    fn CM_Get_Device_Interface_List_SizeW(
        n: *mut u32,
        g: *const u32,
        id: *const u16,
        flags: u32,
    ) -> u32;
    fn CM_Get_Device_Interface_ListW(
        g: *const u32,
        id: *const u16,
        out: *mut u16,
        n: u32,
        flags: u32,
    ) -> u32;
}
#[link(name = "hid", kind = "raw-dylib", import_name_type = "undecorated")]
extern "system" {
    fn HidD_GetHidGuid(g: *mut u32);
    fn HidD_GetAttributes(h: H, a: *mut Attr) -> u8;
    fn HidD_GetPreparsedData(h: H, p: *mut H) -> u8;
    fn HidD_FreePreparsedData(p: H) -> u8;
    fn HidP_GetCaps(p: H, caps: *mut u16) -> i32;
    fn HidD_SetNumInputBuffers(h: H, n: u32) -> u8;
    fn HidD_GetFeature(h: H, buf: *mut u8, len: u32) -> u8;
}
#[link(name = "kernel32")]
extern "system" {
    fn CreateFileW(
        name: *const u16,
        access: u32,
        share: u32,
        sa: usize,
        disp: u32,
        attrs: u32,
        template: H,
    ) -> H;
    fn ReadFile(h: H, b: *mut u8, n: u32, count: *mut u32, o: *mut Overlapped) -> i32;
    fn WriteFile(h: H, b: *const u8, n: u32, count: *mut u32, o: *mut Overlapped) -> i32;
    fn CreateEventW(sa: usize, manual: i32, initial: i32, name: *const u16) -> H;
    fn WaitForSingleObject(h: H, ms: u32) -> u32;
    fn CancelIoEx(h: H, o: *mut Overlapped) -> i32;
    fn GetOverlappedResult(h: H, o: *mut Overlapped, n: *mut u32, wait: i32) -> i32;
}
struct Handle(H);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
pub struct Pad {
    h: Handle,
    event: Handle,
    pub bt: bool,
    seq: u8,
    armed: bool,
    rumble: bool,
    report_size: usize,
}
impl Pad {
    pub fn open() -> io::Result<Option<Self>> {
        unsafe {
            let mut guid = [0u32; 4];
            HidD_GetHidGuid(guid.as_mut_ptr());
            let mut n = 0;
            if CM_Get_Device_Interface_List_SizeW(&mut n, guid.as_ptr(), null(), 0) != 0 {
                return Err(Error::other("Не удалось получить список HID"));
            }
            let mut buf = vec![0u16; n as usize];
            if CM_Get_Device_Interface_ListW(guid.as_ptr(), null(), buf.as_mut_ptr(), n, 0) != 0 {
                return Err(Error::other("Список HID изменился"));
            }
            let mut error = None;
            for path in buf.split(|x| *x == 0).filter(|s| !s.is_empty()) {
                let lower = String::from_utf16_lossy(path).to_ascii_lowercase();
                if !lower.contains("054c") || !["0ce6", "0df2"].iter().any(|id| lower.contains(id))
                {
                    continue;
                }
                // path is followed by the terminating zero inside the MULTI_SZ.
                let h = CreateFileW(path.as_ptr(), 0xc0000000, 3, 0, 3, 0x40000000, 0);
                if h == -1 {
                    error = Some(Error::last_os_error());
                    continue;
                }
                let h = Handle(h);
                let mut a = Attr {
                    length: size_of::<Attr>() as u32,
                    vendor: 0,
                    product: 0,
                    version: 0,
                };
                if HidD_GetAttributes(h.0, &mut a) == 0
                    || a.vendor != 0x054c
                    || !matches!(a.product, 0x0ce6 | 0x0df2)
                {
                    continue;
                }
                let mut p = 0;
                if HidD_GetPreparsedData(h.0, &mut p) == 0 {
                    continue;
                }
                let mut caps = [0u16; 32];
                let status = HidP_GetCaps(p, caps.as_mut_ptr());
                HidD_FreePreparsedData(p);
                if status < 0 || caps[0] != 5 || caps[1] != 1 || !matches!(caps[2], 64 | 78) {
                    continue;
                }
                let bt = caps[2] == 78;
                if bt {
                    let mut feature = [0u8; 41];
                    feature[0] = 5;
                    HidD_GetFeature(h.0, feature.as_mut_ptr(), 41);
                }
                HidD_SetNumInputBuffers(h.0, 4);
                let event = CreateEventW(0, 1, 0, null());
                if event == 0 {
                    return Err(Error::last_os_error());
                }
                return Ok(Some(Self {
                    h,
                    event: Handle(event),
                    bt,
                    seq: 0,
                    armed: false,
                    rumble: false,
                    report_size: caps[3] as usize,
                }));
            }
            match error {
                Some(e) => Err(e),
                None => Ok(None),
            }
        }
    }
    fn transfer(&self, buf: &mut [u8], write: bool) -> io::Result<usize> {
        unsafe {
            let mut op = Overlapped {
                event: self.event.0,
                ..Default::default()
            };
            let mut n = 0;
            let h = self.h.0;
            let ok = if write {
                WriteFile(h, buf.as_ptr(), buf.len() as u32, &mut n, &mut op)
            } else {
                ReadFile(h, buf.as_mut_ptr(), buf.len() as u32, &mut n, &mut op)
            };
            if ok == 0 {
                let err = Error::last_os_error();
                if err.raw_os_error() != Some(997) {
                    return Err(err);
                }
                if WaitForSingleObject(self.event.0, 150) != 0 {
                    CancelIoEx(h, &mut op);
                    // Pending I/O must release both stack buffers before returning.
                    GetOverlappedResult(h, &mut op, &mut n, 1);
                    return Err(Error::new(io::ErrorKind::TimedOut, "Нет ответа DualSense"));
                }
                if GetOverlappedResult(h, &mut op, &mut n, 1) == 0 {
                    return Err(Error::last_os_error());
                }
            }
            Ok(n as usize)
        }
    }
    pub fn read(&self) -> io::Result<(crate::shared::State, bool, u8)> {
        let mut bytes = [0u8; 78];
        let n = self.transfer(&mut bytes[..if self.bt { 78 } else { 64 }], false)?;
        let feedback = if self.bt && bytes[0] == 1 {
            255
        } else {
            bytes[48 + self.bt as usize]
        };
        pad::decode(&bytes[..n], self.bt)
            .map(|(s, t)| (s, t, feedback))
            .ok_or_else(|| Error::other("Неизвестный ответ DualSense"))
    }
    pub fn send(&mut self, mode: Mode, motors: Option<u32>) -> io::Result<()> {
        let mut buf = pad::output(self.bt, self.seq, mode, motors);
        self.seq = self.seq.wrapping_add(1);
        self.rumble |= motors.is_some();
        self.armed = true;
        let payload = buf.len();
        buf.resize(self.report_size.max(payload), 0);
        let written = self.transfer(&mut buf, true)?;
        if written < payload {
            return Err(Error::other(format!(
                "Записано {written} байт из {payload}, размер HID {}",
                self.report_size
            )));
        }
        Ok(())
    }
    pub fn reset(&mut self) -> io::Result<()> {
        self.send(Mode::Free, self.rumble.then_some(0))?;
        self.armed = false;
        Ok(())
    }
}
impl Drop for Pad {
    fn drop(&mut self) {
        if self.armed {
            let _ = self.reset();
        }
    }
}
