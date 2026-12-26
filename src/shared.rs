#[link(name = "kernel32")]
extern "system" {
    pub fn CloseHandle(h: isize) -> i32;
}

// DS4_REPORT layout from ViGEmClient. Explicit padding for the Win32 C ABI.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    pub axes: [u8; 4],
    pub buttons: u16,
    pub special: u8,
    pub lt: u8,
    pub rt: u8,
    pub padding: u8,
}
const _: () = assert!(size_of::<State>() == 10);
impl Default for State {
    fn default() -> Self {
        Self {
            axes: [128; 4],
            buttons: 8,
            special: 0,
            lt: 0,
            rt: 0,
            padding: 0,
        }
    }
}
