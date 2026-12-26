use crate::shared::State;
use std::io;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

type Handle = usize;
const OK: u32 = 0x20000000;
#[repr(C)]
#[derive(Clone, Copy)]
struct Lightbar {
    red: u8,
    green: u8,
    blue: u8,
}
type Notification = extern "system" fn(Handle, Handle, u8, u8, Lightbar, usize);
#[link(
    name = "ViGEmClient",
    kind = "raw-dylib",
    import_name_type = "undecorated"
)]
extern "C" {
    fn vigem_alloc() -> Handle;
    fn vigem_connect(client: Handle) -> u32;
    fn vigem_target_ds4_alloc() -> Handle;
    fn vigem_target_add(client: Handle, pad: Handle) -> u32;
    fn vigem_target_ds4_register_notification(
        client: Handle,
        pad: Handle,
        cb: Notification,
        data: usize,
    ) -> u32;
    fn vigem_target_ds4_unregister_notification(pad: Handle);
    fn vigem_target_ds4_update(client: Handle, pad: Handle, state: State) -> u32;
    fn vigem_target_remove(client: Handle, pad: Handle) -> u32;
    fn vigem_target_free(pad: Handle);
    fn vigem_disconnect(client: Handle);
    fn vigem_free(client: Handle);
}
static MOTORS: AtomicU32 = AtomicU32::new(0);
extern "system" fn feedback(_: Handle, _: Handle, big: u8, small: u8, _: Lightbar, _: usize) {
    MOTORS.store((u32::from(big) << 8) | (u32::from(small) << 24), Relaxed);
}
fn check(rc: u32, what: &str) -> io::Result<()> {
    if rc != OK {
        Err(io::Error::other(format!("{what} · ViGEm {rc:08X}")))
    } else {
        Ok(())
    }
}
pub struct Bridge {
    client: Handle,
    target: Handle,
    connected: bool,
    added: bool,
    feedback: bool,
}
impl Bridge {
    pub fn new() -> io::Result<Self> {
        unsafe {
            let mut b = Self {
                client: vigem_alloc(),
                target: 0,
                connected: false,
                added: false,
                feedback: false,
            };
            if b.client == 0 {
                return Err(io::Error::other("Не удалось создать клиент ViGEm"));
            }
            check(vigem_connect(b.client), "ViGEmBus unavailable. Check the driver, then restart TombPad.\nПроверьте драйвер ViGEmBus и перезапустите TombPad.\nhttps://github.com/nefarius/ViGEmBus/releases/tag/v1.22.0\n")?;
            b.connected = true;
            b.target = vigem_target_ds4_alloc();
            if b.target == 0 {
                return Err(io::Error::other("Не удалось создать DualShock 4"));
            }
            check(
                vigem_target_add(b.client, b.target),
                "Подключение DualShock 4",
            )?;
            b.added = true;
            MOTORS.store(0, Relaxed);
            let rc = vigem_target_ds4_register_notification(b.client, b.target, feedback, 0);
            b.feedback = rc == OK;
            if !b.feedback {
                eprintln!("Обратная вибрация недоступна · {rc:08X}")
            }
            b.update(State::default())?;
            Ok(b)
        }
    }
    pub fn update(&self, s: State) -> io::Result<()> {
        check(
            unsafe { vigem_target_ds4_update(self.client, self.target, s) },
            "Передача кнопок",
        )
    }
    pub fn motors(&self) -> Option<u32> {
        self.feedback.then(|| MOTORS.load(Relaxed))
    }
}
impl Drop for Bridge {
    fn drop(&mut self) {
        unsafe {
            if self.feedback {
                vigem_target_ds4_unregister_notification(self.target)
            }
            if self.added {
                let _ = self.update(State::default());
                vigem_target_remove(self.client, self.target);
            }
            if self.target != 0 {
                vigem_target_free(self.target)
            }
            if self.connected {
                vigem_disconnect(self.client)
            }
            if self.client != 0 {
                vigem_free(self.client)
            }
        }
    }
}
