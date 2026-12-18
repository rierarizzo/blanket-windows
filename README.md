# Blanket for Windows

> **Unofficial Windows rewrite.** Not affiliated with or endorsed by the
> original Blanket project. Original Blanket by Rafael Mardojai CM and
> contributors: <https://github.com/rafaelmardojai/blanket>

A native Windows 11 rewrite of [Blanket](https://github.com/rafaelmardojai/blanket),
built in Rust with [windows-reactor](https://docs.rs/windows-reactor/latest/windows_reactor/)
(WinUI 3) and WASAPI.

<p align="center">
  <img
    src="docs/screenshots/main-window.png"
    alt="Blanket main window showing the sound mixer, with two sounds enabled"
    width="720" />
</p>

## Status

The app includes all 14 built-in Blanket sounds, mixed from a single WASAPI
output with independent volume controls and persisted state. Sounds with a
different sample rate are resampled to the output device format, and all sound
and icon assets are embedded in the executable. Closing the window while audio
plays keeps the sounds running in the notification area; closing it while
silent exits the app.

## Requirements

- Windows 11 22H2 or later
- Rust 1.95 or later with the `x86_64-pc-windows-msvc` toolchain
- Network access on the first build (the build script stages a private Windows
  App Runtime 2.6.4 beside the executable via `windows-reactor-setup`)

## Build and run

```powershell
cargo run -p blanket
```

Build a release executable (distribute the whole output directory with its
staged runtime files):

```powershell
cargo build --release -p blanket
```

The app stores its settings in `%LOCALAPPDATA%\Blanket\state.json`.

## Tests

```powershell
cargo test
```

## Project layout

- `crates/blanket-core`: domain models, JSON state store, Vorbis decoding,
  pure DSP mixer (looping, resampling, smoothed volume), WASAPI output and the
  UI-independent application controller.
- `crates/blanket-app`: windows-reactor window, views, notification icon and
  embedded assets.
- `tests` inside `blanket-core`: unit and integration tests for mixing,
  persistence, audio source errors and controller behavior.

## Attribution and licensing

- Application code, the upstream Blanket icon and the sound icons are
  distributed under **GPL-3.0-or-later**; see [LICENSE](LICENSE).
- Sound files are distributed unmodified and keep their individual licenses;
  see [SOUNDS_LICENSING.md](SOUNDS_LICENSING.md).
- Third-party dependencies retain their respective licenses; see
  [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
