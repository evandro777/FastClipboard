# <img src="packaging/io.github.evandro777.FastClipboard.svg" width="36" height="36" alt=""> FastClipboard

[![CI](https://github.com/evandro777/FastClipboard/actions/workflows/ci.yml/badge.svg)](https://github.com/evandro777/FastClipboard/actions/workflows/ci.yml)
[![Flatpak](https://github.com/evandro777/FastClipboard/actions/workflows/flatpak.yml/badge.svg)](https://github.com/evandro777/FastClipboard/actions/workflows/flatpak.yml)
[![AppImage](https://github.com/evandro777/FastClipboard/actions/workflows/appimage.yml/badge.svg)](https://github.com/evandro777/FastClipboard/actions/workflows/appimage.yml)
[![VirusTotal](https://github.com/evandro777/FastClipboard/actions/workflows/virustotal.yml/badge.svg)](https://github.com/evandro777/FastClipboard/actions/workflows/virustotal.yml)
[![made-for-linux](https://img.shields.io/badge/Linux-1f425f?logo=linux)](https://www.linux.org/)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-orange)](https://opensource.org/licenses/GPL-3.0)

A tiny clipboard history for Linux (X11), inspired by CopyQ. Written in Rust with [Slint](https://slint.dev), software renderer, no GL. It runs in the background, remembers what you copy (text, HTML and images) and brings it back with a global shortcut. **Light and fast**: the goal is a quick start and little memory.

Page: <https://evandro777.github.io/FastClipboard/>

![The FastClipboard popup: a search box over the clipboard history, with the Alt+Enter menu open on a copied image](docs/screenshots/popup.png)

## Features

- History of text, HTML and **images** (PNG, up to 8 MB), deduplicated, up to 500 entries; search as you type (all words must match, case-insensitive)
- Each entry shows how long ago it was last copied or picked from the list (`now`, `5 min`, `3 h`, `2 d`)
- Size limits: all text together is capped at 4 MiB and all images together at 1 GiB, and the oldest entries go first. A copy skipped for size is reported on stderr
- Images show as a thumbnail with their size; Enter pastes the original PNG. Plain text pastes text only (it does not change the stored entry)
- Keyboard first: run it once and press **Ctrl+Alt+V**; `Alt+Enter` (or right click) opens the options menu for plain text and OCR
- Opens centered on the mouse pointer (kept inside that monitor), remembers the size you give it, and closes when it loses focus
- Pastes back into the window you were using with Ctrl+V (Ctrl+Shift+V in terminals). If that window cannot be refocused, nothing is sent and the entry stays on the clipboard
- Copies from password managers (the `x-kde-passwordManagerHint` flag, set by KeePassXC, Bitwarden and others) are never recorded. A password manager that does not set it is recorded like any other copy, in clear text in `history.toml` (readable only by your user) until the entry is dropped: use **Clear history** or Shift+Delete when that matters
- Tray icon (**Open**, **Preferences…**, **Quit**) and start at login; the gear button next to the search box opens the preferences too
- Interface in English and Português (Brasil); follows the system locale

| Key                   | Action                                                              |
|-----------------------|---------------------------------------------------------------------|
| type                  | search                                                              |
| Up / Down             | move the selection                                                  |
| Enter                 | paste the selection, keeping its formatting                         |
| Alt+Enter             | options menu (Up/Down, Enter, Esc)                                  |
| PgUp / PgDn           | move one page of rows at a time                                     |
| ↓ / scroll to the end | the list shows 20 entries and loads the next 20 on reaching the end |
| Right click           | the Alt+Enter options menu for the row under the pointer          |
| Shift+Delete          | delete the entry                                                    |
| Esc                   | close                                                               |

## Status

Works on **X11** (tested on Cinnamon). On **Wayland**, FastClipboard uses the compositor's data-control protocol when available, followed by the permission-based Clipboard portal and XWayland compatibility. The supported clipboard formats remain text, HTML and PNG. On current Cinnamon Wayland, use a desktop shortcut and paste manually when the RemoteDesktop portal is unavailable.

Automatic paste is enabled by default and can be turned off in Preferences. Wayland requests keyboard permission through the RemoteDesktop portal, without screen sharing. Preferences shows the active clipboard backend, keyboard permission status and an option to retry permission. After a denied or revoked permission, paste manually using the restored clipboard.

FastClipboard opens a native Wayland window if it cannot connect to XWayland. Without data-control, granted clipboard access or XWayland, background history is unavailable. An existing plain-text entry can still be copied from the focused native window.

The tray icon needs a StatusNotifier host (Cinnamon, KDE and GNOME with the AppIndicator extension have one). Without one the app prints a message and keeps working, only without the icon.

## Keyboard shortcut

- **X11: the built-in shortcut** (Preferences, default `Ctrl+Alt+V`). It is instant because FastClipboard stays in memory. On Cinnamon avoid combos with `Super`: while the menu opens on a bare `Super` tap, a quick `Super+key` never reaches FastClipboard (only holding the keys works).
- **Wayland:** In Preferences, click **Copy command** and paste it into a custom shortcut in your desktop's keyboard settings. The command targets the FastClipboard build you are running.
- **Desktop shortcut** running `flatpak run io.github.evandro777.FastClipboard --toggle`: works, but `flatpak run` takes about 0.5 s, so the first keys you type land in the previous window.
- **Fast desktop shortcut** (needs `socat`): it writes to the running instance's socket and starts the Flatpak only if nobody answers. Use `show` instead of `toggle` if the key should only open the popup.

```bash
sh -c 'echo toggle | socat - UNIX-CONNECT:$XDG_RUNTIME_DIR/app/io.github.evandro777.FastClipboard/fastclipboard.sock || flatpak run io.github.evandro777.FastClipboard'
```

## Install

### OCR: Tesseract (optional)

To extract text from an image, install `tesseract`. Example of a Debian/Ubuntu command line to install English and Portuguese:

```bash
sudo apt install tesseract-ocr tesseract-ocr-eng tesseract-ocr-por
```

More information in [BUILD.md](BUILD.md#text-from-an-image-ocr).

### Flatpak

#### Install from file (no updates)

A `.flatpak` file downloaded from Releases is a one-off install: to get automatic updates, go to [Install with automatic updates](<#Install with automatic updates>).

Download `FastClipboard-<version>-x86_64.flatpak` from [Releases](https://github.com/evandro777/FastClipboard/releases), then execute:

```bash
flatpak install --user ~/Downloads/FastClipboard-<version>-x86_64.flatpak
```

Installing from file, will not auto update.

#### Install with automatic updates

This app is not in Flathub yet. You need to add this repository as a remote. Every release is also published as a Flatpak remote, so `flatpak update` (or your software centre) keeps the app updated.

```bash
flatpak remote-add --system --if-not-exists fastclipboard https://evandro777.github.io/FastClipboard/fastclipboard.flatpakrepo
flatpak install --system fastclipboard io.github.evandro777.FastClipboard
```

**`--system` vs `--user` matters for updates.** Linux Mint's Update Manager (and probably other software centres) only looks at *system-wide* Flatpaks; With `--user`, update by hand: `flatpak update --user`.

The remote is GPG-signed (system-wide installs refuse unsigned remotes), but the key lives in this same repository. It needs the Flathub remote for the runtime (`flatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo`, with `--system` or `--user` to match).

For a desktop shortcut use the command `flatpak run io.github.evandro777.FastClipboard --toggle`.

- **Start at login** asks the desktop through the Background portal; if you refuse, reset it with `flatpak permission-reset io.github.evandro777.FastClipboard`. The portal writes a bare entry (the app id as its name, no icon, no description). To get a complete one, optionally let FastClipboard write its own entry in your autostart folder (FastClipboard uses it automatically when it is there; switch **Start at login** off and on once afterwards):

    ```bash
    flatpak override --user --filesystem=xdg-config/autostart io.github.evandro777.FastClipboard
    ```

    - Need to restart the application after managing permissions. It only opens `~/.config/autostart`, nothing else. Undo it with `flatpak override --user --reset io.github.evandro777.FastClipboard`.

- **OCR** needs the host's `tesseract`, which the sandbox cannot see. It is off unless you grant it yourself, on your own account (until then the OCR menu entries are dimmed, and the preferences show this command):

    ```bash
    flatpak override --user --talk-name=org.freedesktop.Flatpak io.github.evandro777.FastClipboard
    ```

- FastClipboard runs the host's `tesseract` through `flatpak-spawn --host`. This lets it start commands outside the sandbox, which removes most of what the sandbox protects, so it is your choice. Undo it with `flatpak override --user --reset io.github.evandro777.FastClipboard`.

### AppImage (with delta updates)

Download `FastClipboard-<version>-x86_64.AppImage` from [Releases](https://github.com/evandro777/FastClipboard/releases), then execute:

```bash
sudo chmod +x ~/Downloads/FastClipboard-<version>-x86_64.AppImage
~/Downloads/FastClipboard-<version>-x86_64.AppImage
```

It uses the fontconfig, xkbcommon and X11 libraries already on your system.

For a keyboard shortcut use the command `/path/to/FastClipboard-<version>-x86_64.AppImage --toggle` (it must point at the file, so keep it in a fixed place).

The AppImage does not update itself, but it has update information built in, so a tool such as [AppImageUpdate](https://github.com/AppImageCommunity/AppImageUpdate) (`appimageupdatetool FastClipboard-*.AppImage`), [Gear Lever](https://github.com/mijorus/gearlever) or [AppManager](https://github.com/kem-a/AppManager) downloads only the changed parts of the next release.

## Build & Configurations

[Build and configurations information](BUILD.md): building from source, the Flatpak and AppImage builds, the settings file, OCR and using your desktop's own shortcut. To see what the app decides (open, focus, paste), run `FASTCLIPBOARD_DEBUG=1 fastclipboard`.

## Other FastApps

- [FastProcMan](https://github.com/evandro777/FastProcMan): Lightweight Linux process manager built with Rust + Slint.
- [FastMoji](https://github.com/evandro777/FastMoji): Popup emoji picker light and fast. Written in Rust with Slint.

## Contributing and releases

See [`CONTRIBUTING.md`](CONTRIBUTING.md) to build, test and send a change, and [`RELEASING.md`](RELEASING.md) for how a release is cut. CI (format, clippy, tests, `cargo audit` against the RustSec advisories, MSRV, packaging checks, and the AppImage and Flatpak builds) runs on every pull request.

## License

GPL-3.0-or-later. See [`LICENSE`](LICENSE).
