use crate::{protocol::Model, radio::Device};
use std::{net::TcpStream, os::windows::io::FromRawSocket, time::Duration};
use windows_sys::{
    Win32::{Devices::Bluetooth::*, Networking::WinSock::*},
    core::GUID,
};

fn device_model(name: &str, class: u32) -> Option<Model> {
    Model::detect(name).or_else(|| (class & 0x1f00 == 0x0400).then_some(Model::Basic("Unknown")))
}

#[test]
fn vention_detection_does_not_require_audio_class() {
    for class in [0, 0x0404] {
        assert_eq!(
            device_model("Vention E11 Pro", class),
            Some(Model::Basic("Vention"))
        );
    }
    assert_eq!(
        device_model("Other headset", 0x0404),
        Some(Model::Basic("Unknown"))
    );
    assert_eq!(device_model("Vention USB Adapter", 0), None);
}

pub fn list() -> Vec<Device> {
    let mut devices = vec![];
    let search = BLUETOOTH_DEVICE_SEARCH_PARAMS {
        dwSize: size_of::<BLUETOOTH_DEVICE_SEARCH_PARAMS>() as _,
        fReturnAuthenticated: 1,
        fReturnRemembered: 1,
        fReturnConnected: 1,
        ..Default::default()
    };
    let mut info = BLUETOOTH_DEVICE_INFO {
        dwSize: size_of::<BLUETOOTH_DEVICE_INFO>() as _,
        ..Default::default()
    };
    // Windows owns the search handle. Never initiate pairing or an inquiry.
    unsafe {
        let handle = BluetoothFindFirstDevice(&search, &mut info);
        if !handle.is_null() {
            loop {
                let name = String::from_utf16_lossy(
                    info.szName.split(|c| *c == 0).next().unwrap_or_default(),
                );
                if let Some(model) = device_model(&name, info.ulClassofDevice) {
                    devices.push(Device {
                        name,
                        model,
                        addr: info.Address.Anonymous.ullLong,
                        connected: info.fConnected != 0,
                    });
                }
                if BluetoothFindNextDevice(handle, &mut info) == 0 {
                    break;
                }
            }
            BluetoothFindDeviceClose(handle);
        }
    }
    devices.sort_by_key(|d| (!d.connected, d.model == Model::Cmf, d.addr));
    devices
}
pub fn connect_device(d: &Device, service: u128) -> Option<TcpStream> {
    let addr = SOCKADDR_BTH {
        addressFamily: AF_BTH,
        btAddr: d.addr,
        serviceClassId: GUID::from_u128(service),
        port: 0,
    };
    // Winsock uses the same stream I/O and close semantics for RFCOMM.
    unsafe {
        let fd = socket(AF_BTH as i32, SOCK_STREAM, BTHPROTO_RFCOMM as i32);
        if fd == INVALID_SOCKET {
            return None;
        }
        let stream = TcpStream::from_raw_socket(fd as _);
        if connect(
            fd,
            (&raw const addr).cast(),
            size_of::<SOCKADDR_BTH>() as i32,
        ) != 0
        {
            return None;
        }
        stream
            .set_read_timeout(Some(Duration::from_millis(1500)))
            .ok()?;
        stream
            .set_write_timeout(Some(Duration::from_secs(2)))
            .ok()?;
        Some(stream)
    }
}

pub type Stream = TcpStream;
pub fn initialize() -> bool {
    unsafe { WSAStartup(0x202, &mut WSADATA::default()) == 0 }
}
pub fn shutdown() {
    unsafe {
        WSACleanup();
    }
}
pub fn settings() {
    let _ = std::process::Command::new("explorer.exe")
        .arg("ms-settings:bluetooth")
        .spawn();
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
    let _ = std::process::Command::new("explorer.exe")
        .arg("ms-settings:sound")
        .spawn();
}
pub fn model_ids(addr: u64) -> Option<String> {
    unsafe extern "C" {
        fn blud_model_ids(addr: u64, vid: *mut u32, pid: *mut u32) -> i32;
    }
    let (mut vid, mut pid) = (0, 0);
    (unsafe { blud_model_ids(addr, &mut vid, &mut pid) } != 0)
        .then(|| format!("VID {vid:08X} / PID {pid:04X}"))
}
