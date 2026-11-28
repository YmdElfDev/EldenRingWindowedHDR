# Elden Ring Native Windowed HDR

Version 1.0.4 · Luna (a492219408)

[简体中文](README.zh-CN.md)

Enable Elden Ring's native HDR rendering in **Borderless Windowed** and **Windowed** modes through ModEngine3. This is not Auto HDR, a ReShade preset, or an SDR-to-HDR filter. The game keeps its own HDR toggle and saved settings; the mod synchronizes PQ/SDR output with presentation.

[Nexus Mods](https://www.nexusmods.com/eldenring/mods/10772) · [GitHub Releases](https://github.com/YmdElfDev/EldenRingWindowedHDR/releases)

## Requirements and use

- An HDR-capable display, with Windows **Use HDR** enabled for the display showing the game.
- ModEngine3. Offline play only; do not enter official matchmaking with anti-cheat bypassed.
- A compatible game executable and 10-bit flip-model game swap chain. An 8-bpc display wire format is allowed when Windows HDR is active, with a precision warning; use 10 bpc when available.

Download a release, extract it, and launch the included `EldenRingWindowedHDR.me3` with ModEngine3. Select Borderless Windowed or Windowed in the game, then enable HDR in its settings. Keep the DLL and INI together. The default INI uses `mode = windowed_hdr`.

The extracted `EldenRingWindowedHDR/` folder contains a bilingual `README.txt`, the full guides in `docs/`, and license notices in `licenses/`.

When merging this mod into another profile, keep both loading settings in its DLL entry:

```toml
[[natives]]
path = 'natives/EldenRingWindowedHDR.dll'
optional = false
enabled = true
load_early = true
initializer = { function = "elden_ring_windowed_hdr_init" }
```

Full player instructions are in [English TXT](packaging/release/README.txt) and [Chinese TXT](packaging/release/README.zh-CN.txt).

## Compatibility and verification

For App 1.17.1 and 1.17.2, each of the three HDR code signatures matches exactly once offline. The maintainer observed native HDR working on App 1.17.2 / Calibrations 1.17.3, including with The Convergence. The test did not record output measurements for each window mode. The 1.17.1 checks cover executable signatures.

App Ver. 1.16.2 / file version 2.6.2.0 and App Ver. 1.17 / file version 2.7.0.0 passed native windowed HDR, SDR restoration and saved-state regression on the maintainer's NVIDIA system. Future game updates are accepted only when unique signatures, calling relationships, vtable/RTTI and memory checks all pass. A failed check leaves native behavior intact and explains the reason in the log.

Version 1.0.3 installs passive DXGI observation before executable hashing and signature scanning. Three NVIDIA/App Ver. 1.17 regression runs passed, including two late-loading profiles that previously reproduced the uncaptured-swap-chain problem; all 14 managed color-space submissions succeeded. Those runs captured creation early, so the guarded existing-swap-chain recovery fallback itself remains unverified in the real game.

Windows HDR state monitoring, ordinary window resizing and recorded cross-display transitions passed in the tested setup. AMD/Intel, arbitrary overlays, display disconnection and sleep/resume are not universally verified. The mod cannot turn an SDR display into an HDR display, and it does not change Windows HDR settings or directly edit game/save files.

## Troubleshooting

Preserve `natives/EldenRingWindowedHDR.log` before the next launch overwrites it. For loading problems, include the actual .me3 profile and corresponding ModEngine3 log. Initialization success alone does not prove swap-chain capture or HDR readiness.

```powershell
.\scripts\collect-logs.ps1 -LogPath 'path\EldenRingWindowedHDR.log' -Label 'HDR-test' -ProfilePath 'path\profile.me3'
```

Optional: `-GameExePath`, `-LoaderLogPath`, and `-OutputRoot`. Unicode labels are supported in Windows PowerShell 5.1 and PowerShell 7. Logs/profiles may reveal personal paths; redact them before public posting.

## Build and package

The public repository contains everything required to build; no private research, game binaries or private generators are needed. Install Rust with the `x86_64-pc-windows-msvc` target and the Visual C++ build tools, then run:

```powershell
.\scripts\build.ps1
.\scripts\package.ps1 -SkipBuild
```

The build script runs format checks, strict Clippy, tests and the release build. It uses mise-managed Cargo when available, otherwise PATH Cargo. GitHub Actions pins Rust 1.100.1. Packaging requires a clean Git checkout and produces a runtime ZIP, matching source ZIP, and SHA-256 files under `dist/`. Source archives also build without a private repository.

## License

Copyright (C) 2026 Luna (a492219408). **GPL-3.0-only** (version 3 only, not “or later”). See [LICENSE](LICENSE), [COPYRIGHT](COPYRIGHT), and [third-party notices](THIRD_PARTY_NOTICES.md). Adapted MIT portions retain their original notices. When distributing binaries, provide the corresponding source for that exact release; the source ZIP is generated alongside the runtime package.
