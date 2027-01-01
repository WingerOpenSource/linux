<p align="center">
  <img src="wingerdash.jpg" alt="Winger Dash" width="200" style="border-radius: 28px;">
</p>

<h1 align="center">Winger Dash Launcher — Linux</h1>

<p align="center">
  The Winger Dash (WDPS) launcher for <b>Linux</b>: installs the game and runs it through <b>Proton</b>.
</p>

<p align="center">
  <b>English</b> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://github.com/WingerOpenSource/linux/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/WingerOpenSource/linux?style=for-the-badge&label=release&color=5CDDB4"></a>
  <a href="https://github.com/WingerOpenSource/linux/actions/workflows/build.yml"><img alt="Build" src="https://img.shields.io/github/actions/workflow/status/WingerOpenSource/linux/build.yml?style=for-the-badge&label=build"></a>
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/github/license/WingerOpenSource/linux?style=for-the-badge&color=5CDDB4"></a>
  <a href="https://dsc.gg/wdps"><img alt="Discord" src="https://img.shields.io/badge/Discord-dsc.gg%2Fwdps-5865F2?style=for-the-badge&logo=discord&logoColor=white"></a>
</p>

Looking for another system? [Windows](https://github.com/WingerOpenSource/windows) · [Android](https://github.com/WingerOpenSource/android)

## Install

1. Download `WingerDashSetup-linux-x64.tar.gz` from the [latest release](https://github.com/WingerOpenSource/linux/releases/latest).
2. Unpack it and run `WingerDashSetup`.
3. Start **Winger Dash** from the application menu, press **Install** and pick a disk.

The launcher goes to `~/.local/opt/winger-dash-launcher`. To remove it, right-click its menu entry and choose **Uninstall**, or run `WingerDashLauncher --uninstall`. The game, its saves and Proton are kept.

## Proton

Winger Dash is a Windows game, so the launcher runs it through Proton. Plain Wine is never used.

- It looks in Steam (native, Flatpak and Snap), every Steam library and the system folders.
- It prefers GE-Proton, then Valve's stable releases, then any other build, and takes the newest one.
- If there is none, it says so and offers to install GE-Proton (about 600 MB to download, 2.5 GB on disk).
- With [`umu-run`](https://github.com/Open-Wine-Components/umu-launcher) installed, Proton runs inside the Steam Linux Runtime (recommended). Without it, Proton is started directly and needs `python3`.
- Set `PROTONPATH` to a Proton folder to use that build.

## Settings

| Setting | What it does |
|---|---|
| Language | English or Russian. The system language is the default |
| `-noboarder` | Makes the game window borderless and fullscreen |
| `-fixwindow` | Only passed to the game: on Linux the window manager controls the window |
| Install folder | Moves the game to another disk |
| Delete game | Deletes the game files and keeps the saves |

## Files

| Path | Contents |
|---|---|
| `~/.config/WingerDash/config.json` | Settings |
| `~/.local/share/Winger Dash` | The game, unless you picked another disk |
| `~/.local/share/WingerDash/prefix` | Proton prefix with the saves |
| `~/.local/share/WingerDash/proton` | GE-Proton installed by the launcher |
| `~/.local/share/WingerDash/proton.log` | Log of the last start |

## Errors

| Code | Meaning | What to do |
|---|---|---|
| `IVALID_SERVER` | The game could not be downloaded | Check the connection and try again |
| `FAKE_DISC` | Files could not be written or moved | Check free space and permissions |
| `DEL_ERR` | The game could not be deleted | Close the game and try again |
| `CONNECT_ERR` | Port `127.0.0.1:47811` is used by another program | Close that program and restart the launcher |
| `LAUNCH_ERR` | The game did not start | See `proton.log` |
| `PROTON_ERR` | GE-Proton could not be installed | Check the connection and free space |

## Build

```bash
cargo build --release -p winger-dash-launcher
cp target/release/WingerDashLauncher Installer/payload/WingerDashLauncher
cargo build --release -p wdps-installer
```

Tests run with `cargo test --workspace`. GitHub Actions builds every push to `main` and every pull request; a tag such as `v1.4` also publishes a release.

```
launcher/    the launcher (Rust, eframe/egui)
Installer/   the installer, with the launcher embedded from payload/
ui-common/   shared theme, widgets, translations and desktop entries
```

## License

[GNU GPL v3](LICENSE). Based on the [Windows launcher](https://github.com/WingerOpenSource/windows).
