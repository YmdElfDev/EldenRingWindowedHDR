# Elden Ring Native Windowed HDR 1.0.3

- Installs passive DXGI observation before executable hashing/signature scanning, reducing missed factory and swap-chain creation during late loading.
- Adds bounded, validated recovery for an existing swap chain; unknown color-space history never directly enables HDR/PQ.
- Improves loading diagnostics and collects optional ME3 profile/loader logs; Unicode labels work in PowerShell 7 and Windows PowerShell 5.1.
- Keeps `load_early = true` and the explicit initializer as the recommended configuration.
- Uses GPL-3.0-only, Copyright (C) 2026 Luna (a492219408), while retaining original MIT third-party notices. Releases include a matching source ZIP.

Three NVIDIA/App Ver. 1.17 runs passed the early-observation path and all 14 recorded managed color-space submissions. The late-capture fallback itself was not triggered and remains unverified in the real game. This is not universal AMD/Intel or overlay validation.

## Elden Ring Native Windowed HDR 1.0.2

Windows HDR hot-change correctness update.

## Changes

- Uses the active Windows DisplayConfig target and `DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2` to distinguish current HDR, WCG, and SDR composition modes. Older Windows versions fall back to `DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO` only when the v2 packet is unsupported, and reject its `wideColorEnforced` state so SDR/WCG auto color management is not mistaken for HDR.
- Treats the DisplayConfig HDR-active result as authoritative when a retained `IDXGIOutput6::GetDesc1` object keeps reporting a stale PQ or SDR color space after Windows HDR changes on the same display.
- Keeps every existing swap-chain safety requirement: `R10G10B10A2_UNORM`, windowed flip-model presentation, an attached output, and `CheckColorSpaceSupport(PQ)` with `PRESENT` support.
- Includes Advanced Color API version, flags, active mode, user HDR state, policy state, output encoding, and bit depth in candidate and environment-transition logs.
- Safely restores SDR and rejects HDR emulation when the active DisplayConfig path cannot be matched or queried.

The DisplayConfig ABI layouts, v1/v2 state interpretation, stale-DXGI decision cases, and a live maintainer probe pass locally. A real-game App Ver. 1.17 regression on the current NVIDIA system also passed: disabling Windows HDR restored SDR even while raw DXGI remained stale PQ; re-enabling it restored PQ; and enabling HDR after moving to an 8-bpc secondary display worked even while raw DXGI remained stale SDR. Every managed color-space call succeeded, and the maintainer reported no visual issue. AMD/Intel and other hardware/display combinations remain incompletely verified.

## Elden Ring Native Windowed HDR 1.0.1

Display-output compatibility update.

## Changes

- Accepts an active display wire format below 10 bpc when Windows reports that output as HDR10/PQ and every other strict DXGI prerequisite passes. The game swap chain must still be `R10G10B10A2_UNORM`.
- Writes one deduplicated `COMPATIBILITY` warning for reduced output precision and possible gradient banding. A 10-bpc display mode remains recommended when available.
- Rechecks the active output at a 500 ms maximum cadence so moving a window, changing Windows HDR, changing the output mode, or reconnecting a display invalidates cached HDR eligibility even when the swap chain is not resized.
- Cancels a pending PQ submission without permanently latching failure if output eligibility disappears before `Present`; actual `SetColorSpace1` failures and external color-space conflicts remain latched.
- Adds focused unit tests and a three-part real-game test plan for 8-bpc HDR, mixed HDR/SDR displays, output movement, Windows HDR hot changes, and a minimal AMD retest.
- Makes the development log collector reject evidence from a DLL version that does not match the repository, and records the source log path, timestamp, hash, reported version, and loaded DLL path.

The 8-bpc HDR enable/disable path and movement between HDR displays passed on the NVIDIA maintenance system. Moving between HDR and SDR displays also restored and re-enabled the renderer correctly. However, same-display Windows HDR changes exposed stale `IDXGIOutput6::GetDesc1` state: HDR-off remained labeled PQ and became overexposed, while HDR-on could remain labeled SDR and fail to reactivate. Version 1.0.2 replaces that single hot-state signal with DisplayConfig Advanced Color state.

## Elden Ring Native Windowed HDR 1.0.0

First public release.

## Highlights

- Enables the game's native HDR rendering in Borderless Windowed and Windowed modes.
- Keeps the in-game HDR switch and the game's own saved HDR state.
- Restores the previous SDR color space when HDR is disabled.
- Rejects unsupported displays, swap chains, and game executables instead of forcing PQ.
- Resolves version-specific HDR targets from executable PE sections, allowing structurally unchanged game updates to work without trusting stale RVAs.
- Loads early through ModEngine3 and keeps `start_online = false`.

## Game build compatibility

- App Ver. 1.17 / `eldenring.exe` 2.7.0.0 is statically and real-game tested.
- App Ver. 1.16.2 / `eldenring.exe` 2.6.2.0 is statically and real-game tested with the same runtime resolver and HDR regression.
- Unknown hashes are accepted only when all unique signatures, caller relationships, RTTI/vtable checks, security-cookie relocation, and memory boundaries pass. Otherwise the DLL keeps only diagnostic DXGI/AGS logging and leaves native HDR behavior unchanged.

The core path has been verified on the current NVIDIA test system, including ordinary windowed mode and HDR on/off persistence on both listed game builds. The final cross-version runs also passed Alt+Tab and coexistence with UnlockTheFps. Windows HDR unavailable fallback, movement between HDR and SDR displays, and Windows HDR hot changes were verified on 1.17. AMD, Intel, sleep/resume, display disconnection, and broad Overlay/MOD combinations remain incompletely tested.
