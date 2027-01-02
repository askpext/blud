use crate::platform::{Stream, connect_device, list};
use crate::protocol::{Change, Model, State};
use std::{
    io::Write,
    sync::mpsc::*,
    thread,
    time::{Duration, Instant},
};
#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub name: String,
    pub addr: u64,
    pub model: Model,
    pub connected: bool,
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
    pub level: Option<u8>,
    pub ids: Option<String>,
    pub message: String,
}
struct Link {
    stream: Stream,
    seq: u8,
    firmware: Option<String>,
    product: Option<String>,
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
            if (id == 0x103 && self.product.is_some())
                || (matches!(id, 0x105 | 0xc042) && self.firmware.is_some())
            {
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
                && (model != Model::RealmeT310 || state.spatial.is_some())
            {
                break;
            }
        }
        if !(matches!(model, Model::RealmePreview(_))
            && (state.product.is_some() || state.firmware.is_some()))
            && state.battery == [None; 3]
            && state.noise.is_none()
            && state.eq.is_none()
            && state.spatial.is_none()
            && state.dual.is_none()
        {
            return Err(std::io::ErrorKind::TimedOut.into());
        }
        if state.firmware.is_some() {
            self.firmware = state.firmware.clone()
        }
        if state.product.is_some() {
            self.product = state.product.clone()
        }
        state.firmware = self.firmware.clone();
        state.product = self.product.clone();
        Ok(state)
    }
}
pub fn start() -> (Sender<Request>, Receiver<View>) {
    let (tx, rx) = channel();
    let (out, views) = channel();
    thread::spawn(move || {
        if !crate::platform::initialize() {
            let _ = out.send(View {
                message: "Bluetooth unavailable".into(),
                ..Default::default()
            });
            return;
        }
        let mut link: Option<Link> = None;
        let mut selected = None;
        let mut view = View::default();
        let mut request = Request::Refresh;
        loop {
            let mut devices = list();
            // Keep this test build off unrelated devices, even if they connect first.
            devices.retain(|d| matches!(d.model, Model::RealmePreview(_)));
            devices.sort_by_key(|d| (!d.connected, matches!(d.model, Model::Basic(_))));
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
                view.ids = active
                    .as_ref()
                    .and_then(|d| crate::platform::model_ids(d.addr));
                view.state = State::default()
            }
            view.level = None;
            view.devices = devices;
            view.active = active.clone();
            view.message = "Pair realme Buds N1 or Air 7".into();
            if let Some(d) = active {
                if !d.connected {
                    view.message = "Connect in Bluetooth settings".into();
                } else if matches!(d.model, Model::Basic(_)) {
                    view.level = crate::platform::battery(d.addr);
                    view.message = "Connected · System battery".into();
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
                                    firmware: None,
                                    product: None,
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
                                "Connected · Read only"
                            } else {
                                "Change not confirmed · refresh"
                            }
                        }
                        None => {
                            view.level = crate::platform::battery(d.addr);
                            "No control link · close other earbud apps and retry"
                        }
                    }
                    .into();
                }
            }
            if out.send(view.clone()).is_err() {
                break;
            }
            request = match rx.recv_timeout(Duration::from_secs(
                if link.is_some()
                    || view
                        .active
                        .as_ref()
                        .is_some_and(|d| d.connected && matches!(d.model, Model::Basic(_)))
                {
                    25
                } else {
                    6
                },
            )) {
                Ok(r) => r,
                Err(RecvTimeoutError::Timeout) => Request::Refresh,
                Err(_) => break,
            }
        }
        drop(link);
        crate::platform::shutdown();
    });
    (tx, views)
}
