use crate::protocol::{Change, Model, State};
use std::{
    io::Write,
    net::TcpStream,
    os::windows::io::FromRawSocket,
    sync::mpsc::*,
    thread,
    time::{Duration, Instant},
};
use windows_sys::{
    Win32::{Devices::Bluetooth::*, Networking::WinSock::*},
    core::GUID,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub name: String,
    pub addr: u64,
    pub model: Model,
    pub connected: bool,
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
                if let Some(model) = Model::detect(&name) {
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
pub enum Request {
    Select(u64),
    Refresh,
    Set(u64, Change),
}
#[derive(Default, Clone)]
pub struct View {
    pub devices: Vec<Device>,
    pub active: Option<Device>,
    pub state: State,
    pub message: String,
}
fn connect_device(d: &Device, service: u128) -> Option<TcpStream> {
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
struct Link {
    stream: TcpStream,
    seq: u8,
    device: Device,
}
impl Link {
    fn send(&mut self, id: u16, p: &[u8]) -> std::io::Result<()> {
        self.seq = self.seq % 190 + 1;
        self.stream
            .write_all(&self.device.model.frame(id, self.seq, p))?;
        thread::sleep(Duration::from_millis(200));
        Ok(())
    }
    fn query(&mut self) -> std::io::Result<State> {
        let model = self.device.model;
        let mut state = State::default();
        for (id, p) in model.queries() {
            if id == 0x100 && self.seq != 0 {
                continue;
            }
            self.send(id, p)?;
        }
        let until = Instant::now() + Duration::from_secs(4);
        while Instant::now() < until {
            match model.read(&mut self.stream) {
                Ok((id, p)) => model.update(&mut state, id, &p),
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                    ) =>
                {
                    break;
                }
                Err(e) => return Err(e),
            }
            if state.battery.iter().any(Option::is_some)
                && state.noise.is_some()
                && state.eq.is_some()
                && state.dual.is_some()
            {
                break;
            }
        }
        if state == State::default() {
            return Err(std::io::ErrorKind::TimedOut.into());
        }
        Ok(state)
    }
}
pub fn start() -> (Sender<Request>, Receiver<View>) {
    let (tx, rx) = channel();
    let (out, views) = channel();
    thread::spawn(move || {
        let mut wsa = WSADATA::default();
        if unsafe { WSAStartup(0x202, &mut wsa) } != 0 {
            return;
        }
        let mut link: Option<Link> = None;
        let mut selected = None;
        let mut view = View::default();
        let mut request = Request::Refresh;
        loop {
            let devices = list();
            if let Request::Select(id) = request {
                selected = Some(id)
            }
            let active = devices
                .iter()
                .find(|d| Some(d.addr) == selected)
                .or(devices.first())
                .cloned();
            if view.active != active {
                link = None;
                view.state = State::default()
            }
            view.devices = devices;
            view.active = active.clone();
            view.message = "Pair supported earbuds in Windows".into();
            if let Some(d) = active {
                if !d.connected {
                    view.message = "Connect in Windows Bluetooth settings".into();
                } else {
                    let mut change = None;
                    if let Some(session) = link.as_mut() {
                        if let Request::Set(addr, c) = request {
                            if addr == d.addr {
                                if let Some((id, p)) = d.model.write(c, &view.state) {
                                    change = Some(c);
                                    if session.send(id, &p).is_err() {
                                        link = None
                                    }
                                }
                            }
                        }
                    }
                    let mut result = link.as_mut().and_then(|s| s.query().ok());
                    if result.is_none() {
                        link = None;
                        view.state = State::default();
                        view.message = "Opening control link…".into();
                        if out.send(view.clone()).is_err() {
                            break;
                        }
                        for &uuid in d.model.services() {
                            if let Some(stream) = connect_device(&d, uuid) {
                                let mut session = Link {
                                    stream,
                                    seq: 0,
                                    device: d.clone(),
                                };
                                thread::sleep(Duration::from_millis(300));
                                if let Ok(s) = session.query() {
                                    link = Some(session);
                                    result = Some(s);
                                    break;
                                }
                            }
                        }
                    }
                    view.message = match result {
                        Some(s) => {
                            let ok = change.is_none_or(|c| c.confirmed(&s));
                            view.state = s;
                            if ok {
                                "Connected"
                            } else {
                                "Change not confirmed · refresh"
                            }
                        }
                        None => "No reply · close other earbud apps and retry",
                    }
                    .into();
                }
            }
            if out.send(view.clone()).is_err() {
                break;
            }
            request =
                match rx.recv_timeout(Duration::from_secs(if link.is_some() { 25 } else { 6 })) {
                    Ok(r) => r,
                    Err(RecvTimeoutError::Timeout) => Request::Refresh,
                    Err(_) => break,
                }
        }
        drop(link);
        unsafe {
            WSACleanup();
        }
    });
    (tx, views)
}
