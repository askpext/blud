<p align="center"><img src="assets/blud.png" width="72" alt=""></p>
<h1 align="center">Blud</h1>
<p align="center">Check your earbuds’ battery and change supported settings right from your computer.<br>No phone app or account needed.</p>

<p align="center">
  <strong><a href="https://github.com/askpext/blud/releases/download/v1.2.0/Blud-1.2.0-windows-x64.exe">Download for Windows</a></strong> ·
  <strong><a href="https://github.com/askpext/blud/releases/download/v1.2.0/Blud-1.2.0-macos-arm64.zip">Download for Mac</a></strong> ·
  <strong><a href="https://github.com/askpext/blud/releases/download/v1.2.0/blud_1.2.0_amd64.deb">Download for Ubuntu</a></strong> ·
  <a href="https://github.com/askpext/blud/releases/download/v1.2.0/blud-1.2.0-linux-x64.tar.gz">Other Linux</a>
</p>


<p align="center"> <img width="350" height="500" alt="flat,750x,075,f-pad,750x1000,f8f8f8 u3" src="https://github.com/user-attachments/assets/cdec8e92-a720-4eb3-a447-8c73b865ec8c" /> <img src="assets/dashboard.png" width="360" alt="Blud showing connected realme Buds T200x, both earbuds at 100%, Ambient mode, Clear Bass and dual connection on."></p>

## Get started

1. **Connect your earbuds** in your computer’s Bluetooth settings. Keep their original Bluetooth name so Blud can recognize them.
2. **Open your download** using the instructions below.
3. **Choose your pair** under **Devices**. Blud refreshes automatically. Click **↻** to check now.

| Your computer | What to do after downloading |
| --- | --- |
| Windows 11 (x64) | Double-click the downloaded file. No installation needed. If you minimize Blud, click its icon near the clock to bring it back. |
| Mac with Apple silicon (M series) | Unzip the file, drag Blud to Applications and open it. Allow Bluetooth access when asked. |
| Ubuntu 24.04 (x64) | Open the downloaded `.deb` with App Center, click **Install**, then look for Blud in your apps. |
| Other Linux (x64) | Extract the archive and run `bin/blud`. [Check system requirements](ENGINEERING.md#build-from-source). |

Windows or macOS may warn you or block the app. The Windows download is unsigned and the Mac app hasn’t been notarized. [Release notes and checksums](https://github.com/askpext/blud/releases/tag/v1.2.0)

## Supported earbuds

Open **Devices → Supported devices** to browse models from **27 brands**. Most show connection status and battery level when your computer provides it. A dash means the reading is unavailable.

**Vention E11 Pro**, **TOZO NC9** and **Shokz OpenRun Pro** have basic support. Keep the original Bluetooth name, such as `Vention E11 Pro`, `TOZO-NC9` or `OpenRun Pro by Shokz`.

Three models have extra controls like the ones in the screenshot.

- **realme Buds T200x** — noise cancellation, ambient mode, equalizer presets and dual connection. We’ve verified live readings on Windows. Settings changes still need testing.
- **realme Buds T310** — noise cancellation, ambient mode, equalizer presets, spatial audio (realme's 3D sound) and dual connection. Live readings and settings changes verified on Windows (firmware 1.1.0.45).
- **CMF Buds 2a** — experimental noise control and dual connection. You can also see the listening mode.

Mac and Linux support is experimental. [See which earbuds we recognize](ENGINEERING.md#hardware-coverage)

## Not connecting?

Close any other earbud control apps and click **↻**. If that doesn’t help, click **Not connecting?** in Blud. If your pair is missing, choose **My earbuds aren't listed**.

Blud fills in the details it can read. Review them, click **Open GitHub issue**, add anything missing and select **Create issue**. You’ll need a GitHub account to post. Reports are public, so leave out personal names and serial numbers.

We aim to list new models within **12 hours** of receiving enough details. Adding controls can take longer.

## Want to help?

We welcome pull requests, including first-time contributions. **Using AI? We do too.** Read through the changes and tell us what you tested.

You can also help without writing code. Try Blud with your earbuds and share your results in an [open issue](https://github.com/askpext/blud/issues).

[Read the contribution guide](CONTRIBUTING.md)

---

[How we built Blud](ENGINEERING.md) · [All downloads](https://github.com/askpext/blud/releases) · [MIT license](LICENSE)
