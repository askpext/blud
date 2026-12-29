use crate::{protocol::Model, radio::Device};
use std::{
    ffi::{CStr, c_char, c_void},
    io,
    process::Command,
};
type Handle = *mut c_void;
unsafe extern "C" {
    fn blud_list(context: Handle, found: extern "C" fn(Handle, u64, *const c_char, i32));
    fn blud_open(addr: u64, uuid: *const u8) -> Handle;
    fn blud_read(link: Handle, p: *mut u8, n: usize) -> i32;
    fn blud_write(link: Handle, p: *const u8, n: u16) -> i32;
    fn blud_close(link: Handle);
}
pub fn initialize() -> bool {
    true
}
pub fn shutdown() {}
pub fn settings() {
    let _ = Command::new("open")
        .arg("x-apple.systempreferences:com.apple.BluetoothSettings")
        .spawn();
}
pub fn list() -> Vec<Device> {
    extern "C" fn found(ctx: Handle, addr: u64, text: *const c_char, connected: i32) {
        if text.is_null() {
            return;
        }
        let name = unsafe { CStr::from_ptr(text) }
            .to_string_lossy()
            .into_owned();
        if let Some(model) =
            Model::detect(&name).or_else(|| (connected & 2 != 0).then_some(Model::Basic("Unknown")))
        {
            // The callback runs synchronously during blud_list.
            unsafe { &mut *ctx.cast::<Vec<Device>>() }.push(Device {
                name,
                addr,
                model,
                connected: connected & 1 != 0,
            });
        }
    }
    let mut result: Vec<Device> = vec![];
    unsafe { blud_list((&raw mut result).cast(), found) }
    result.sort_by_key(|d| (!d.connected, d.addr));
    result
}
pub struct Stream(Handle);
pub fn connect_device(d: &Device, service: u128) -> Option<Stream> {
    let ptr = unsafe { blud_open(d.addr, service.to_be_bytes().as_ptr()) };
    if ptr.is_null() {
        None
    } else {
        Some(Stream(ptr))
    }
}
impl io::Read for Stream {
    fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
        if b.is_empty() {
            return Ok(0);
        }
        let n = unsafe { blud_read(self.0, b.as_mut_ptr(), b.len()) };
        if n < 0 {
            Err(io::ErrorKind::TimedOut.into())
        } else {
            Ok(n as usize)
        }
    }
}
impl io::Write for Stream {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        let len = b.len().min(u16::MAX as usize);
        if unsafe { blud_write(self.0, b.as_ptr(), len as u16) } == 0 {
            Err(io::ErrorKind::BrokenPipe.into())
        } else {
            Ok(len)
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
impl Drop for Stream {
    fn drop(&mut self) {
        unsafe { blud_close(self.0) }
    }
}
unsafe extern "C" {
    fn blud_battery(addr: u64) -> i32;
}
pub fn battery(addr: u64) -> Option<u8> {
    u8::try_from(unsafe { blud_battery(addr) })
        .ok()
        .filter(|v| *v <= 100)
}
pub fn sound_settings() {
    let _ = Command::new("open")
        .arg("x-apple.systempreferences:com.apple.Sound-Settings.extension")
        .spawn();
}
pub fn model_ids(addr: u64) -> Option<String> {
    unsafe extern "C" {
        fn blud_model_ids(addr: u64, vid: *mut u32, pid: *mut u32) -> i32;
    }
    let (mut vid, mut pid) = (0, 0);
    (unsafe { blud_model_ids(addr, &mut vid, &mut pid) } != 0)
        .then(|| format!("VID {vid:04X} / PID {pid:04X}"))
}
