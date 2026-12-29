fn main() {
    println!("cargo:rerun-if-changed=native");
    println!("cargo:rerun-if-changed=assets/blud.ico");
    match std::env::var("CARGO_CFG_TARGET_OS").unwrap().as_str() {
        "windows" => {
            cc::Build::new()
                .file("native/battery.c")
                .compile("blud_power");
            println!("cargo:rustc-link-lib=setupapi");
            let out =
                std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("blud.res");
            let mut rc = cc::windows_registry::find(&std::env::var("TARGET").unwrap(), "rc.exe")
                .unwrap_or_else(|| std::process::Command::new("rc.exe"));
            assert!(
                rc.arg("/nologo")
                    .arg("/fo")
                    .arg(&out)
                    .arg("native/blud.rc")
                    .status()
                    .unwrap()
                    .success()
            );
            println!("cargo:rustc-link-arg={}", out.display());
        }
        "linux" => {
            cc::Build::new().file("native/bluez.c").compile("blud_bt");
            println!("cargo:rustc-link-lib=bluetooth");
        }
        "macos" => {
            cc::Build::new()
                .file("native/apple.m")
                .flag("-fobjc-arc")
                .flag("-fblocks")
                .compile("blud_bt");
            for lib in ["IOBluetooth", "Foundation"] {
                println!("cargo:rustc-link-lib=framework={lib}");
            }
        }
        _ => panic!("Blud requires a supported desktop"),
    }
}
