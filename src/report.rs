//! Only these fields may leave the application, after review in the UI.
//! Never serialize the View: it contains addresses and other paired devices.
use crate::{catalog, protocol::Model, radio::View};

#[derive(Clone)]
pub struct Report {
    pub brand: &'static str,
    pub model: String,
    pub alias: Option<String>,
    pub share_alias: bool,
    pub firmware: String,
    pub product: String,
    pub ids: String,
    pub status: String,
    pub support: &'static str,
    pub system: String,
}
const NA: &str = "Unavailable";
fn clean_alias(name: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty()
        || name.chars().count() > 48
        || name
            .split(|c: char| !c.is_ascii_hexdigit())
            .any(|s| s.len() >= 10)
        || !name
            .chars()
            .all(|c| c.is_alphanumeric() || " ._-+()'’".contains(c))
    {
        return None;
    }
    let pieces = name
        .split(|c: char| !c.is_ascii_hexdigit())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    if pieces.windows(6).any(|g| {
        g.iter()
            .all(|s| s.len() == 2 && s.chars().all(|c| c.is_ascii_hexdigit()))
    }) {
        return None;
    }
    Some(name.to_owned())
}
impl Report {
    pub fn new(view: &View) -> Self {
        let d = view.active.as_ref();
        let (brand, model, support) = match d.map(|d| d.model) {
            Some(Model::Realme) => ("realme", "realme Buds T200x", "Realme adapter"),
            Some(Model::RealmeT310) => ("realme", "realme Buds T310", "Realme T310 adapter"),
            Some(Model::RealmePreview(name)) => ("realme", name, "Read-only preview"),
            Some(Model::Cmf) => ("CMF", "CMF Buds 2a", "CMF adapter"),
            Some(Model::Basic(brand)) => (brand, "Unknown model", "Basic"),
            None => ("Unknown", "Not listed", "Undetected"),
        };
        let alias = d
            .filter(|d| matches!(d.model, Model::Basic(_)))
            .and_then(|d| clean_alias(&d.name));
        let base = d
            .filter(|d| matches!(d.model, Model::Basic(_)))
            .and_then(|d| catalog::lookup(&d.name))
            .filter(|(detected, _)| *detected == brand)
            .map(|(_, family)| family);
        let status = match d {
            None => "Not detected",
            Some(dev) if !dev.connected => "Paired, disconnected",
            Some(_) if support == "Basic" => "Connected, no model adapter",
            Some(_) if view.state == Default::default() => "Connected, no control data",
            Some(_) => "Connected, control data received",
        };
        Self {
            brand,
            model: base.unwrap_or(model).into(),
            alias,
            share_alias: false,
            firmware: view.state.firmware.clone().unwrap_or_else(|| NA.into()),
            product: view.state.product.clone().unwrap_or_else(|| NA.into()),
            ids: view.ids.clone().unwrap_or_else(|| NA.into()),
            status: status.into(),
            support,
            system: format!(
                "Blud {} · {} {}",
                env!("CARGO_PKG_VERSION"),
                std::env::consts::OS,
                std::env::consts::ARCH
            ),
        }
    }
    pub fn name(&self) -> &str {
        if self.share_alias {
            self.alias.as_deref().unwrap_or(&self.model)
        } else {
            &self.model
        }
    }
    pub fn url(&self) -> String {
        let title = format!(
            "[Device support] {} / {} on {}",
            self.brand,
            self.name(),
            std::env::consts::OS
        );
        let body = format!(
            "### Connection report\n\n- Brand: {}\n- Model or family: {}\n- Product ID: {}\n- Hardware: {}\n- Firmware: {}\n- Connection: {}\n- Support: {}\n- System: {}\n\n### Expected\n\nBlud should detect my earbuds and show their supported controls.\n\n<!-- If detection failed, add your model and what happened. Please leave out serial numbers and Bluetooth addresses. -->",
            self.brand,
            self.name(),
            self.product,
            self.ids,
            self.firmware,
            self.status,
            self.support,
            self.system
        );
        format!(
            "https://github.com/askpext/blud/issues/new?title={}&body={}",
            encode(&title),
            encode(&body)
        )
    }
}
fn encode(s: &str) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char)
        } else {
            write!(out, "%{b:02X}").unwrap()
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::radio::Device;
    #[test]
    fn issue_is_private_until_review() {
        let mut v = View::default();
        v.active = Some(Device {
            model: Model::Basic("Apple"),
            addr: 0xaabbccddeeff,
            connected: true,
            name: "Tara’s AirPods Pro".into(),
        });
        let mut r = Report::new(&v);
        assert!(!r.url().contains("Tara"));
        r.share_alias = true;
        let url = r.url();
        assert!(url.contains("Tara%E2%80%99s%20AirPods%20Pro"));
        assert!(!url.contains("aabbccddeeff") && !url.contains("187723572702975"));
        assert!(url.len() < 1800);
        assert_eq!(url.matches('&').count(), 1);
        assert!(clean_alias("Headset\n&assignee=me").is_none());
        assert!(clean_alias("Buds 00-01-AA-BB-CC-DD").is_none());
    }
    #[test]
    fn community_models_report_only_catalog_names() {
        for (name, brand, family) in [
            ("vention e11 pro", "Vention", "Vention E11 Pro"),
            ("LE_VENTION E11Pro (Personal)", "Vention", "Vention E11 Pro"),
            ("Vention Echo Lite E11 Pro", "Vention", "Vention E11 Pro"),
            ("Vention E11", "Vention", "Vention E11"),
            ("TOZO-NC9", "TOZO", "TOZO NC9"),
            ("LE_TOZO- NC9", "TOZO", "TOZO NC9"),
            ("Tozo   NC9 (Personal)", "TOZO", "TOZO NC9"),
            ("OpenRun Pro by Shokz", "Shokz", "OpenRun Pro by Shokz"),
            ("LE-Shokz OpenRun Pro", "Shokz", "Shokz OpenRun Pro"),
            ("OpenRun Pro 2 by Shokz", "Shokz", "OpenRun Pro 2 by Shokz"),
        ] {
            let model = Model::detect(name);
            assert_eq!(model, Some(Model::Basic(brand)), "{name}");
            let mut view = View::default();
            view.active = Some(Device {
                model: model.unwrap(),
                addr: 1,
                connected: true,
                name: name.into(),
            });
            let report = Report::new(&view);
            assert_eq!(report.brand, brand);
            assert_eq!(report.name(), family);
            assert!(!report.url().contains("Personal"));
        }
        for name in [
            "Vention E110",
            "Vention E11 Pro Avrcp Transport",
            "Vention USB Adapter",
            "E11 Pro",
            "TOZO NC90",
            "TOZO T10",
            "OpenRun Project",
            "OpenRun Pro by Shokz Avrcp Transport",
        ] {
            assert_eq!(Model::detect(name), None, "{name}");
        }
    }

    #[test]
    fn no_connection_required() {
        let url = Report::new(&View::default()).url();
        assert!(url.starts_with("https://github.com/askpext/blud/issues/new?title="));
        assert!(url.contains("Not%20detected") && url.contains("Firmware%3A%20Unavailable"));
    }
    #[test]
    fn versions_and_shared_ids_only() {
        let mut v = View::default();
        Model::Realme.update(&mut v.state, 0x8103, &[0, 0x52, 0x58, 6, 0, 2, 1]);
        Model::Realme.update(
            &mut v.state,
            0x8105,
            b"\0\x041,2,138,2,2,138,3,1,01,3,2,105",
        );
        let r = Report::new(&v);
        assert_eq!(r.product, "065852");
        assert_eq!(r.firmware, "138.138.105");
        Model::Cmf.update(&mut v.state, 0xc042, b"1.0.12.3\0");
        assert_eq!(Report::new(&v).firmware, "1.0.12.3");
        Model::Cmf.update(&mut v.state, 0xc042, b"unrelated data");
        assert_eq!(Report::new(&v).firmware, NA);
    }
    #[test]
    fn t310_report_uses_exact_model_name_and_no_address() {
        let mut v = View::default();
        v.active = Some(Device {
            model: Model::RealmeT310,
            addr: 0x112233445566,
            connected: true,
            name: "realme Buds T310".into(),
        });
        assert_eq!(Report::new(&v).status, "Connected, no control data");
        v.state.noise = Some(2);
        v.state.eq = Some(3);
        v.state.dual = Some(false);
        let mut fw = vec![0, 2];
        fw.extend_from_slice(b"1,2,1.1.0.45,2,2,1.1.0.45");
        Model::RealmeT310.update(&mut v.state, 0x8105, &fw);
        Model::RealmeT310.update(&mut v.state, 0x8103, &[0, 0x12, 0x3c, 0x06]);
        let r = Report::new(&v);
        assert_eq!(r.brand, "realme");
        assert_eq!(r.name(), "realme Buds T310");
        assert_eq!(r.firmware, "1.1.0.45");
        assert_eq!(r.product, "063C12");
        assert_eq!(r.status, "Connected, control data received");
        assert!(r.alias.is_none());
        let url = r.url();
        assert!(!url.contains("112233445566") && !url.contains(&0x112233445566u64.to_string()));
    }
}
