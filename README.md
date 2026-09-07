# Elden Ring Native Windowed HDR

[简体中文](README.zh-CN.md)

This is a Rust 2024 in-process DLL for ModEngine3 that enables Elden Ring's native HDR rendering in Borderless Windowed and Windowed modes. It preserves the game's own HDR toggle and saved state, synchronizes the HDR10/PQ color-space transition with the corresponding `Present`, and restores the previous color space when HDR is disabled.

Two executable fingerprints have been statically audited and real-game tested on the current NVIDIA test system:

- App Ver. 1.16.2 / file version 2.6.2.0: `86,998,096` bytes, SHA-256
  `34102B1C08BB5F769A724427A6F70FE29B3B732C31CF73693F861C48D3492DDB`.
- App Ver. 1.17 / file version 2.7.0.0: `87,024,720` bytes, SHA-256
  `D1A84083C6C7C7902162FF098F7D86812839AA6B3575959398857E539C488134`.

App Ver. 1.16.2 and 1.17 both passed the same runtime target resolver and windowed HDR regression in the real game. For unknown future hashes, the DLL scans only executable PE sections and requires unique signatures plus caller, RTTI/vtable, field-copy, security-cookie, and memory-boundary checks. A structurally unchanged update may therefore continue to work; any ambiguity falls back to diagnostic DXGI/AGS logging without taking ownership of HDR or PQ. It does not modify the game executable, Windows HDR settings, graphics driver settings, the registry, or save files.

## Status

Version 1.0.3 installs passive DXGI/AGS observation before hashing/signature scanning and adds bounded recovery for an existing swap chain obtained from the verified live game backend. Late attachment validates COM interfaces, process-owned HWND, vtable stability, and an explicitly established SDR baseline before allowing HDR; it does not assume the unknown historical color space. Keep both `load_early = true` and `initializer = { function = "elden_ring_windowed_hdr_init" }`. Three real-game runs on the current NVIDIA/App Ver. 1.17 system passed early observation, saved-HDR restoration and the recorded window/display transitions, with all 14 managed color-space submissions successful and no reported visual issue. The two late-loaded runs captured creation before scanning finished, so the recovery fallback itself was not exercised and still awaits real-game coverage. This is not guaranteed compatibility with arbitrary late loading or every overlay; see [the test evidence and its limits](docs/testing.zh-CN.md).

The runtime resolver, core HDR/SDR path, game-owned persistence, and ordinary windowed mode have been verified on App Ver. 1.16.2 and 1.17 on the current NVIDIA test system. The final cross-version runs also passed Alt+Tab and coexistence with UnlockTheFps. Windows HDR unavailable fallback and movement between two HDR-enabled displays were additionally verified on 1.17. Logs from one AMD system showed that the 1.0.0 failure was the mod's conservative 10-bpc output gate rather than an AMD API failure: the same system passed every logged state transition after selecting a 10-bpc PQ display mode, including on a non-primary HDR display. Those AMD logs did not provide an archived visual verdict, so they are not universal hardware validation.

Version 1.0.1 kept the game's HDR10 swap-chain requirement while allowing an active output wire format below 10 bpc. Its real-game NVIDIA regression passed 8-bpc HDR/SDR toggling and movement between HDR and SDR displays, but found that a retained `IDXGIOutput6::GetDesc1` can keep reporting stale PQ/SDR state when Windows HDR changes on the same display. Version 1.0.2 therefore monitors the matched Windows DisplayConfig target and requires its current Advanced Color mode to be HDR; the raw DXGI output color space remains diagnostic. A real-game App Ver. 1.17 regression on the current NVIDIA system passed same-display Windows HDR off/on and enabling HDR after moving to an 8-bpc secondary display, including both stale-PQ and stale-SDR DXGI cases; all managed color-space calls succeeded and the maintainer reported no visual issue. This project therefore does not claim universal compatibility across AMD, Intel, other displays/drivers, sleep/resume, and every DXGI Overlay or mod.

Player-facing installation instructions are maintained in [`packaging/release/README.txt`](packaging/release/README.txt) and [`packaging/release/README.zh-CN.txt`](packaging/release/README.zh-CN.txt). Detailed reverse-engineering evidence and test boundaries are in `docs/`; the cross-version resolver is documented in [`docs/version-compatibility.zh-CN.md`](docs/version-compatibility.zh-CN.md).

## Build

```powershell
mise exec -- cargo fmt --all -- --check
mise exec -- cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings
mise exec -- cargo test --locked --target x86_64-pc-windows-msvc
mise exec -- cargo build --locked --release --target x86_64-pc-windows-msvc
```

If Cargo is not managed by mise, use the same Cargo commands without `mise exec --`. The formal release package is generated with:

```powershell
.\scripts\package.ps1
```

GitHub Actions pins Rust 1.98.0 so CI and release lint results remain reproducible instead of changing whenever the floating `stable` channel advances.

## License

MIT License. See [`LICENSE`](LICENSE) and [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md).
