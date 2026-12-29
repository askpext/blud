<p align="center"><img src="assets/blud.png" width="84" alt="Blud icon"></p>

<h1 align="center">blud</h1>
<p align="center">One desktop app for your earbuds.</p>
<p align="center"><a href="https://github.com/askpext/blud/releases/latest">Download Blud</a> · <a href="#supported-earbuds">Supported earbuds</a> · <a href="#build-from-source">Build from source</a></p>

<p align="center"><img src="assets/lake.png" width="540" alt="Pixel art from Blud showing a mountain lake and cabin"></p>

Check battery levels, switch noise control, and manage dual connection from a single window. Blud talks directly to paired earbuds over Bluetooth. No account, cloud service, or vendor app is required for the supported controls.

## Install

Choose a package from [GitHub Releases](https://github.com/askpext/blud/releases/latest).

| Platform | Package | How to run |
| --- | --- | --- |
| Windows 11 x64 | `Blud-1.1.0-windows-x64.exe` | Run the portable executable. Minimize it and click the tray icon to return. |
| macOS on Apple Silicon | `Blud-1.1.0-macos-arm64.zip` | Unzip, move Blud to Applications and allow Bluetooth access. |
| Ubuntu 24.04 x64 | `blud_1.1.0_amd64.deb` | Run `sudo apt install ./blud_1.1.0_amd64.deb`, then launch Blud. |
| Linux x64 archive | `blud-1.1.0-linux-x64.tar.gz` | Extract and run `bin/blud`. Requires BlueZ, bluetoothctl, glibc 2.39+, and a Vulkan-capable graphics driver. |

The Windows executable is unsigned. The Mac app has a local ad hoc signature and is not notarized. Your OS may warn or block launch. The release includes SHA-256 checksums.

1. Pair and connect your earbuds in system Bluetooth settings. Keep the original device name.
2. Open Blud. Use **Devices** to switch between supported pairs. The app also checks periodically for connections.
3. Choose a setting. Blud queries the buds again before displaying the result. Use the refresh arrow to check sooner.

## Supported earbuds

| Model | Controls | Verification |
| --- | --- | --- |
| realme Buds T200x | Battery, ANC, ambient mode, four EQ presets, dual connection | Live Windows readings verified. Setting writes still need hardware validation. |
| CMF Buds 2a | Battery, noise control, dual connection, read-only listening mode | Experimental. Protocol tests only. |

### Basic support for 24 brands

**Devices → Supported devices** lists the catalog. For [recognized Bluetooth names](src/catalog.rs), Blud shows pairing and connection status, the computer's battery reading if available, and shortcuts to sound and Bluetooth settings.

| Brand | Examples of recognized names |
| --- | --- |
| Samsung, Apple, Google, Sony | Galaxy Buds2 Pro, AirPods Pro, Pixel Buds Pro, WF-1000XM5 |
| Bose, JBL, Jabra, Sennheiser | Bose QuietComfort Earbuds, JBL Tune Flex, Jabra Elite 7, MOMENTUM True Wireless |
| Soundcore, Beats, OnePlus, OPPO | soundcore Liberty 4, Beats Fit Pro, OnePlus Nord Buds, OPPO Enco |
| Xiaomi, Redmi, Huawei, Nothing | Xiaomi Buds, Redmi Buds, FreeBuds, Nothing Ear |
| CMF, realme, Motorola, boAt | CMF Buds, realme Buds, moto buds bass, Airdopes |
| Noise, TRIGGR, vivo, Skullcandy | Noise Buds, TRIGGR Ultrabuds, vivo TWS, Skullcandy Dime |

Only the two exact models in the first table use vendor commands. All other matches use system information only. Blud never splits an overall reading into invented left and right levels. Windows reads the hands-free device property, Linux uses BlueZ and macOS looks for a main battery level in System Information. A device needs to appear in the OS Bluetooth list with a recognized name. Custom names and some BLE-only devices can be missed. Linux and macOS hardware support is experimental.

The large percentage is the lower of the available earbud readings. A dash means the device has not reported a value. Try opening the case lid to check the case battery. If audio works but Blud gets no reply, close other control apps and refresh. A vendor app on a second device may be holding the Bluetooth control channel.

## Not connecting?

Select your pair under **Devices**, then click **Not connecting?**. If the pair never appears, choose **My earbuds aren't listed**. Blud prepares an editable GitHub report with the model or family, shared vendor and product IDs, firmware when readable, connection state, OS and Blud version.

Review it first. The Bluetooth name is optional because it can contain a personal name. The report excludes Bluetooth addresses, serial number fields, raw packets and the rest of your device list. **Open GitHub issue** sends the preview fields to GitHub in a browser URL, which can appear in browser history. Sign in if needed, add any missing model details and select **Create issue** to post publicly.

Our target is to add catalog recognition within 12 hours of a useful report. Full controls may require protocol documentation and a volunteer with the device. Firmware usually cannot be read if the control link fails.

## Build from source

Use current stable Rust. Windows builds need MSVC and the Windows SDK with `rc.exe` available. macOS builds need Xcode. Linux packages and the exact CI build steps are in the [desktop workflow](.github/workflows/windows.yml).

```sh
cargo test --locked
cargo run --release --locked
```

The UI uses [GPUI](https://github.com/zed-industries/gpui). A background worker handles Bluetooth Classic RFCOMM using Winsock, BlueZ or IOBluetooth. [Protocol adapters](src/protocol.rs) handle device-specific frames separately from the [dashboard](src/main.rs). The icon and original pixel landscape are generated by the scripts in `assets/` with Node.js 22 or newer.

## Contributing

For device reports include the exact model, firmware, OS, and which controls worked. Leave out Bluetooth addresses, serial numbers, and personal device names. New adapters should include sample frames, parser tests and a description of hardware checks.

Thanks to [QuickBuds](https://github.com/spizganed/QuickBuds/blob/main/docs/OPPO-PROTOCOL.md) for the Realme protocol documentation, and to [ear (web)](https://github.com/radiance-project/ear-web) and [Nothing Windows UI](https://github.com/noiab3d/nothing-windows-ui) for reference material on Nothing and CMF devices.

Independent community project. Blud is unaffiliated with the device manufacturers. [MIT license](LICENSE).
