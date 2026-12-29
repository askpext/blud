use crate::{protocol::Model, radio::Device};
use std::{
    os::{fd::FromRawFd, unix::net::UnixStream},
    process::Command,
    time::Duration,
};
pub type Stream = UnixStream;
unsafe extern "C" {
    fn blud_open(address: u64, service: *const u8) -> i32;
}
pub fn initialize() -> bool {
    Command::new("bluetoothctl")
        .arg("--version")
        .output()
        .is_ok()
}
pub fn shutdown() {}
pub fn settings() {
    if Command::new("gnome-control-center")
        .arg("bluetooth")
        .spawn()
        .is_err()
        && Command::new("systemsettings")
            .arg("kcm_bluetooth")
            .spawn()
            .is_err()
    {
        let _ = Command::new("blueman-manager").spawn();
    }
}
fn devices(filter: &str) -> String {
    Command::new("bluetoothctl")
        .args(["devices", filter])
        .env("LC_ALL", "C")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}
pub fn list() -> Vec<Device> {
    parse(&devices("Paired"), &devices("Connected"))
}
fn parse(paired: &str, online: &str) -> Vec<Device> {
    let mut devices: Vec<_> = paired
        .lines()
        .filter_map(|l| {
            let (address, name) = l.strip_prefix("Device ")?.split_once(' ')?;
            let addr = u64::from_str_radix(&address.replace(':', ""), 16).ok()?;
            Some(Device {
                model: Model::detect(name).or_else(|| {
                    if !online
                        .lines()
                        .any(|s| s.split_whitespace().nth(1) == Some(address))
                    {
                        return None;
                    }
                    let output = Command::new("bluetoothctl")
                        .args(["info", address])
                        .env("LC_ALL", "C")
                        .output()
                        .ok()?;
                    let text = String::from_utf8_lossy(&output.stdout);
                    text.contains("0000110b-0000-1000-8000-00805f9b34fb")
                        .then_some(Model::Basic("Unknown"))
                })?,
                addr,
                name: name.into(),
                connected: online
                    .lines()
                    .any(|s| s.split_whitespace().nth(1) == Some(address)),
            })
        })
        .collect();
    devices.sort_by_key(|d| (!d.connected, d.addr));
    devices
}
pub fn connect_device(d: &Device, service: u128) -> Option<Stream> {
    let fd = unsafe { blud_open(d.addr, service.to_be_bytes().as_ptr()) };
    if fd < 0 {
        return None;
    }
    // A connected SOCK_STREAM descriptor. Only stream reads and writes are used.
    let stream = unsafe { UnixStream::from_raw_fd(fd) };
    stream
        .set_read_timeout(Some(Duration::from_millis(1500)))
        .ok()?;
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .ok()?;
    Some(stream)
}
#[test]
fn paired_devices() {
    let line = "Device 01:02:03:04:05:06 CMF Buds 2a";
    let d = parse(line, line);
    assert_eq!(d[0].addr, 0x010203040506);
    assert!(d[0].connected);
}
pub fn battery(addr: u64) -> Option<u8> {
    let mac = addr.to_be_bytes()[2..]
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(":");
    let out = Command::new("bluetoothctl")
        .args(["info", &mac])
        .env("LC_ALL", "C")
        .output()
        .ok()?;
    parse_level(&String::from_utf8_lossy(&out.stdout))
}
fn parse_level(info: &str) -> Option<u8> {
    let value = info
        .lines()
        .find_map(|l| l.trim().strip_prefix("Battery Percentage:"))?
        .split_whitespace()
        .next()?;
    let n = if let Some(hex) = value.strip_prefix("0x") {
        u8::from_str_radix(hex, 16).ok()?
    } else {
        value.trim_end_matches('%').parse().ok()?
    };
    (n <= 100).then_some(n)
}
#[test]
fn battery_formats() {
    assert_eq!(parse_level("  Battery Percentage: 0x4b (75)"), Some(75));
    assert_eq!(parse_level("Battery Percentage: 0xff"), None);
    assert_eq!(parse_level("Battery Percentage: 0%"), Some(0));
}
pub fn sound_settings() {
    if Command::new("gnome-control-center")
        .arg("sound")
        .spawn()
        .is_err()
        && Command::new("systemsettings")
            .arg("kcm_pulseaudio")
            .spawn()
            .is_err()
    {
        let _ = Command::new("pavucontrol").spawn();
    }
}
pub fn model_ids(addr: u64) -> Option<String> {
    let mac = addr.to_be_bytes()[2..]
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(":");
    let out = Command::new("bluetoothctl")
        .args(["info", &mac])
        .env("LC_ALL", "C")
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let alias = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("Modalias: bluetooth:v"))?;
    let (v, rest) = alias.split_once('p')?;
    let (p, _) = rest.split_once('d')?;
    Some(format!(
        "VID {:04X} / PID {:04X}",
        u16::from_str_radix(v, 16).ok()?,
        u16::from_str_radix(p, 16).ok()?
    ))
}
