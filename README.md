# Blanket for Windows

> **Unofficial Windows rewrite.** Not affiliated with or endorsed by the
> original Blanket project. Original Blanket by Rafael Mardojai CM and
> contributors: <https://github.com/rafaelmardojai/blanket>

A native Windows 11 rewrite of [Blanket](https://github.com/rafaelmardojai/blanket),
built with WinUI 3 and Windows App SDK.

<p align="center">
  <img
    src="docs/screenshots/main-window.png"
    alt="Blanket main window showing the sound mixer, with two sounds enabled"
    width="720" />
</p>

## Status

Early milestone. The app includes all 14 built-in Blanket sounds, mixed from a
single WASAPI output with independent volume controls and persisted state.
Sounds with a different sample rate are resampled to the mixer format.

## Requirements

- Windows 11 22H2 or later
- .NET 10 SDK
- Developer Mode enabled for local packaged deployment
- WinApp CLI: `winget install Microsoft.winappcli --source winget`

## Build and run

```powershell
dotnet build Blanket.sln -p:Platform=x64
dotnet run --project src/Blanket/Blanket.csproj -p:Platform=x64
```

WinApp CLI 0.8 enables its experimental DevTools toolbar on `dotnet run`.
Disable it for a normal app launch:

```powershell
dotnet run --project src/Blanket/Blanket.csproj -p:Platform=x64 -p:WinAppRunDevTools=off
```

## Tests

```powershell
dotnet test tests/Blanket.Core.Tests/Blanket.Core.Tests.csproj
dotnet test tests/Blanket.Tests/Blanket.Tests.csproj
```

## Project layout

- `src/Blanket`: WinUI views, ViewModels and dependency-injection setup.
- `src/Blanket.Core`: audio mixing and local state persistence.
- `tests/Blanket.Core.Tests`: unit tests for audio and persistence.
- `tests/Blanket.Tests`: unit tests for the ViewModels.

## Attribution and licensing

- Application code, the upstream Blanket icon and the sound icons are
  distributed under **GPL-3.0-or-later**; see [LICENSE](LICENSE).
- Sound files are distributed unmodified and keep their individual licenses;
  see [SOUNDS_LICENSING.md](SOUNDS_LICENSING.md).
- Third-party dependencies retain their respective licenses; see
  [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
