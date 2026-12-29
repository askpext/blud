//! Bluetooth names are hints for discovery, never authorization to write settings.
pub const BRANDS: &[(&str, &[&str])] = &[
    ("Samsung", &["galaxy buds", "samsung galaxy buds"]),
    ("Apple", &["airpods"]),
    ("Google", &["pixel buds", "google pixel buds"]),
    ("Sony", &["wf-", "linkbuds", "sony wf-", "sony linkbuds"]),
    (
        "Bose",
        &[
            "bose qc earbuds",
            "bose qc ultra earbuds",
            "bose quietcomfort earbuds",
            "bose quietcomfort ultra earbuds",
            "bose ultra open earbuds",
            "bose sport earbuds",
            "bose qc ultra",
        ],
    ),
    (
        "JBL",
        &[
            "jbl tune buds",
            "jbl tune beam",
            "jbl tune flex",
            "jbl live pro",
            "jbl live free",
            "jbl live beam",
            "jbl live buds",
            "jbl live flex",
            "jbl wave",
            "jbl vibe",
            "jbl tour pro",
            "jbl endurance peak",
            "jbl reflect",
            "jbl tune2",
        ],
    ),
    ("Jabra", &["jabra elite", "jabra evolve2 buds"]),
    (
        "Sennheiser",
        &[
            "momentum true wireless",
            "sennheiser momentum true wireless",
            "sennheiser cx true wireless",
            "cx plus true wireless",
            "mtw3",
            "mtw4",
        ],
    ),
    (
        "Soundcore",
        &[
            "soundcore liberty",
            "soundcore space a",
            "soundcore life p",
            "soundcore r5",
            "soundcore p2",
            "soundcore p3",
            "soundcore p4",
            "soundcore a1",
            "soundcore a2",
            "soundcore a3",
            "soundcore a4",
            "soundcore sport",
            "soundcore c1",
            "soundcore c3",
            "soundcore c4",
            "soundcore k2",
            "soundcore sleep",
            "soundcore v1",
            "soundcore aero",
        ],
    ),
    (
        "Beats",
        &[
            "beats studio buds",
            "beats fit pro",
            "beats solo buds",
            "powerbeats pro",
        ],
    ),
    ("OnePlus", &["oneplus buds", "oneplus nord buds"]),
    ("OPPO", &["oppo enco"]),
    ("Xiaomi", &["xiaomi buds", "mi true wireless", "mi earbuds"]),
    ("Redmi", &["redmi buds", "redmi airdots"]),
    ("Huawei", &["huawei freebuds", "freebuds"]),
    ("Nothing", &["nothing ear"]),
    ("CMF", &["cmf buds"]),
    ("realme", &["realme buds"]),
    ("Motorola", &["moto buds", "motorola moto buds"]),
    ("boAt", &["boat airdopes", "airdopes", "boat nirvana ion"]),
    ("Noise", &["noise buds", "noise air buds"]),
    ("TRIGGR", &["triggr ultrabuds"]),
    ("vivo", &["vivo tws", "iqoo tws"]),
    (
        "Skullcandy",
        &["skullcandy dime", "dime 3", "sesh evo", "indy evo"],
    ),
];

pub fn brand(name: &str) -> Option<&'static str> {
    let mut key = name
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    if let Some(s) = key.strip_prefix("le_").or_else(|| key.strip_prefix("le-")) {
        key = s.into();
    }
    if key.ends_with("avrcp transport") {
        return None;
    }
    if key.contains("’s airpods") || key.contains("'s airpods") {
        return Some("Apple");
    }
    BRANDS
        .iter()
        .find(|(_, prefixes)| prefixes.iter().any(|p| key.starts_with(p)))
        .map(|entry| entry.0)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn families() {
        for (brand_name, aliases) in BRANDS {
            for alias in *aliases {
                assert_eq!(brand(alias), Some(*brand_name), "{alias}");
            }
        }
        for (name, expected) in [
            ("Galaxy Buds2 Pro (9B35)", "Samsung"),
            ("LE_WF-1000XM5", "Sony"),
            ("Aadi’s AirPods Pro", "Apple"),
            ("OnePlus   Nord Buds 3", "OnePlus"),
            ("Redmi Buds 5 Pro", "Redmi"),
            ("CMF Buds 2a", "CMF"),
            ("Pixel Buds Pro 2", "Google"),
            ("JBL Tune Flex", "JBL"),
            ("soundcore Liberty 4 NC", "Soundcore"),
            ("boAt Airdopes 141", "boAt"),
            ("moto buds bass", "Motorola"),
            ("TRIGGR Ultrabuds N3", "TRIGGR"),
        ] {
            assert_eq!(brand(name), Some(expected));
        }
        for name in [
            "",
            "Galaxy S24",
            "JBL Flip 6",
            "Pixel 9",
            "My mouse",
            "CMF Buds 2a Avrcp Transport",
            "Sony TV",
        ] {
            assert_eq!(brand(name), None);
        }
    }
}
