# How Blud works

[Download and use Blud](README.md) · [Desktop builds](.github/workflows/windows.yml)

Blud started with a simple problem. Switching earbuds meant switching phone apps just to change one setting. The desktop already knows which pair is connected. What it can tell us about that pair varies a lot.

## From Bluetooth name to dashboard

1. The platform scanner finds devices through [Windows](src/windows.rs), [Linux](src/linux.rs) or [macOS](src/macos.rs). The OS owns pairing and audio playback.
2. [Model detection](src/protocol.rs) checks for an exact control adapter first. A [catalog](src/catalog.rs) match like a family name gives the device a basic dashboard. A brand alone never authorizes a settings command.
3. The [radio worker](src/radio.rs) communicates with the [GPUI window](src/main.rs) through channels. It normally refreshes after 25 seconds with a live control link or connected basic device, and retries after 6 seconds otherwise. Keeping Bluetooth reads off the UI thread lets the window respond while a device is asleep.
4. For a model with controls, the worker opens a Bluetooth Classic serial connection (RFCOMM). The adapter builds and parses the model's packets. After a settings request the worker reads back the device state. A successful socket write alone cannot confirm a change.

### Why some pairs show just one percentage

A computer may expose only one battery value. That reading stays separate from the three optional slots for left, right and case. For example, if the buds report 82% and 64% and the case is asleep, the main number is 64% and the case shows a dash.

### Reading a battery packet by hand

Take this realme `0x8106` payload from the [battery parser test](src/protocol.rs). All bytes below are decimal.

```text
0  3  |  1  90  |  2  208  |  3  255
      |  left   |  right   |  case
```

The first two bytes indicate success and three entries. Each entry pairs a component ID with a single byte that carries both charge level and charging state.

- Left sends 90. The high bit is clear, so the level is 90%.
- Right sends 208. The high bit is set, which means charging. Mask it off with `208 & 0x7f` and the level is 80%.
- The case sends 255. Masking leaves 127, outside the valid percentage range, so the dashboard shows a dash.

The main reading is 80%. A CMF response uses different component IDs and a different packet header. Its adapter converts those into the same three slots so the dashboard can stay independent of the wire format.

## Hardware coverage

| Model | Controls | Verification |
| --- | --- | --- |
| realme Buds T200x | Battery, ANC, ambient mode, four EQ presets, dual connection | Live Windows readings verified. Setting writes still need hardware validation. |
| realme Buds T310 | Battery, ANC, ambient mode, four EQ presets, spatial audio (3D sound switch `0x1B`), dual connection | Live Windows readings and setting writes verified on firmware 1.1.0.45 over RFCOMM `0x079A`. |
| CMF Buds 2a | Battery, noise control, dual connection, read-only listening mode | Experimental. Protocol tests only. |

### Basic support for 27 brands

**Devices → Supported devices** lists the catalog. For [recognized Bluetooth names](src/catalog.rs), Blud shows pairing and connection status, the computer's battery reading if available, and shortcuts to sound and Bluetooth settings.

| Brand | Examples of recognized names |
| --- | --- |
| Vention | Vention E11 Pro, Vention E11 |
| TOZO, Shokz | TOZO NC9, TOZO-NC9, OpenRun Pro by Shokz, Shokz OpenRun Pro 2 |
| Samsung, Apple, Google, Sony | Galaxy Buds2 Pro, AirPods Pro, Pixel Buds Pro, WF-1000XM5 |
| Bose, JBL, Jabra, Sennheiser | Bose QuietComfort Earbuds, JBL Tune Flex, Jabra Elite 7, MOMENTUM True Wireless |
| Soundcore, Beats, OnePlus, OPPO | soundcore Liberty 4, Beats Fit Pro, OnePlus Nord Buds, OPPO Enco |
| Xiaomi, Redmi, Huawei, Nothing | Xiaomi Buds, Redmi Buds, FreeBuds, Nothing Ear |
| CMF, realme, Motorola, boAt | CMF Buds, realme Buds, moto buds bass, Airdopes |
| Noise, TRIGGR, vivo, Skullcandy | Noise Buds, TRIGGR Ultrabuds, vivo TWS, Skullcandy Dime |

Only the three exact models in the first table use vendor commands. All other matches use system information only. Blud never splits an overall reading into invented left and right levels. Windows reads the hands-free device property, Linux uses BlueZ and macOS looks for a main battery level in System Information. A device needs to appear in the OS Bluetooth list with a recognized name. Custom names and some BLE-only devices can be missed. Linux and macOS hardware support is experimental.

The large percentage is the lower of the available earbud readings. A dash means the device has not reported a value. Try opening the case lid to check the case battery. If audio works but Blud gets no reply, close other control apps and refresh. A vendor app on a second device may be holding the Bluetooth control channel.

## Connection reports

[Report generation](src/report.rs) uses the available device data to prepare a GitHub issue URL. If the control channel never opens, the OS may still have a product identifier but no firmware reading. Unavailable fields stay explicit. There is no automatic submission or background issue service.

Select your pair under **Devices**, then click **Not connecting?**. If the pair never appears, choose **My earbuds aren't listed**. Blud prepares an editable GitHub report with the model or family, shared vendor and product IDs, firmware when readable, connection state, OS and Blud version.

Review it first. The Bluetooth name is optional because it can contain a personal name. The report excludes Bluetooth addresses, serial number fields, raw packets and the rest of your device list. **Open GitHub issue** sends the preview fields to GitHub in a browser URL, which can appear in browser history. Sign in if needed, add any missing model details and select **Create issue** to post publicly.

Our target is to add catalog recognition within 12 hours of a useful report. Full controls may require protocol documentation and a volunteer with the device. Firmware usually cannot be read if the control link fails.

## Adding a model

For recognition only, add a distinctive family name to the catalog and test both the intended match and a similar unrelated name. For controls, document the service and packet format, add an exact match and exercise parsing with sanitized examples. Test disconnected devices, missing battery values and rejected commands. Record which reads and writes were checked against real hardware and on which platform.

## Build from source

The Linux archive needs BlueZ, bluetoothctl, glibc 2.39+ and a Vulkan-capable graphics driver. On Ubuntu 24.04 you can also install the downloaded package with `sudo apt install ./blud_1.2.0_amd64.deb` from the download folder.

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

## Windows code signing

The public 1.1.0 EXE is unsigned. The [Desktop workflow](.github/workflows/windows.yml) includes an opt-in SignPath job. It needs an approved signing project before use.

1. [Apply to SignPath Foundation](https://signpath.org/apply) and follow its [terms](https://signpath.org/terms), including publishing the approved project policy before signing. Configure the GitHub connector, a single Windows EXE in the artifact ZIP, a main-branch restriction and human release approval.
2. Protect the GitHub environment `windows-signing` for main only. Add the submitter-only secret `SIGNPATH_API_TOKEN` and variables `SIGNPATH_ORGANIZATION_ID`, `SIGNPATH_PROJECT_SLUG`, `SIGNPATH_POLICY_SLUG` and `SIGNPATH_PUBLISHER` (the expected certificate simple name).
3. Run **Desktop** manually on main with **Request an approved Windows release signature** checked. This runs only the Windows build. A separate job requests signing and verifies Authenticode trust, timestamp presence and publisher. Ordinary pushes and pull requests never run that job.
4. For a new release use only the EXE from `blud-Windows-signed`. Include its post-signing hash in the combined release checksums. If signing fails, stop the signed release. Never substitute the raw build.
