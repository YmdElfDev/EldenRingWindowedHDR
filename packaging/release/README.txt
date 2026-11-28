Elden Ring Native Windowed HDR 1.0.4
=====================================

WHAT THIS MOD DOES
------------------

This mod enables Elden Ring's native HDR rendering in both Borderless
Windowed and Windowed display modes. It uses the game's own HDR rendering
path; it is not a ReShade preset, post-processing filter, or Auto HDR effect.

The in-game HDR switch remains usable, and its enabled/disabled state is
saved by the game. When HDR is turned off, the mod restores normal SDR output.

REQUIREMENTS
------------

The Windows x64 DLL imports VCRUNTIME140.dll. If it is missing, install the Microsoft Visual C++ v14 x64 Redistributable. https://learn.microsoft.com/en-us/cpp/windows/latest-supported-vc-redist/

For App 1.17.1 and 1.17.2, each of the three HDR code signatures matches exactly once offline. The complete runtime resolver and HDR output still need an in-game check on those builds.

- Elden Ring. App Ver. 1.16.2 / eldenring.exe 2.6.2.0 and App Ver. 1.17 /
  eldenring.exe 2.7.0.0 have been tested in the real game.
- An HDR-capable display.
- HDR enabled in Windows for the display currently showing the game.
- ModEngine3.
- Easy Anti-Cheat disabled and offline play only.

Statically audited and real-game-tested builds:

- App Ver. 1.16.2 / eldenring.exe 2.6.2.0;
  size 86,998,096 bytes;
  SHA-256 34102B1C08BB5F769A724427A6F70FE29B3B732C31CF73693F861C48D3492DDB.
- App Ver. 1.17 / eldenring.exe 2.7.0.0;
  size 87,024,720 bytes;
  SHA-256 D1A84083C6C7C7902162FF098F7D86812839AA6B3575959398857E539C488134.

Both listed builds passed the same runtime target resolver and windowed HDR
regression on the current NVIDIA test system. If a future update leaves the
relevant code structure unchanged, the DLL can continue after strict
validation. Any ambiguity safely preserves native game behavior and is
explained in the log instead of using stale addresses.

INSTALLATION AND USE
--------------------

1. Extract the complete archive. Keep the .me3 file and the natives folder in
   their original relative locations.
2. Load EldenRingWindowedHDR.me3 with ModEngine3 and launch the game through
   ModEngine3.
3. In Windows Settings, enable HDR for the HDR-capable display.
4. In Elden Ring, select Borderless Windowed or Windowed display mode.
5. Open the game's HDR settings page and enable High Dynamic Range Rendering.

When merging this mod into another .me3 profile, keep BOTH settings in its
native DLL entry (the DLL path must point to this version):

    load_early = true
    initializer = { function = "elden_ring_windowed_hdr_init" }

Late loading has a guarded recovery path in 1.0.3, but is not a replacement
for these settings. Initialization success alone does not prove that the
game's swap chain has been captured. Check LOADING / LATE CAPTURE log lines.
This new recovery path still needs real-game regression testing.

The included INI already uses the normal release setting:

    [HDR]
    mode = windowed_hdr

If Windows HDR is disabled or the active display/swap chain does not meet the
required HDR conditions, the in-game HDR option will remain unavailable. The
mod does not and cannot turn an SDR display into an HDR display.

The game swap chain still uses a 10-bit HDR10 format. If Windows reports an
8-bpc active wire format on an otherwise valid HDR output, version 1.0.2 allows
it and writes a COMPATIBILITY warning to the log. This is not an SDR/PQ color-
space mismatch, but final output precision is lower and gradient banding may be
more visible. Select 10 bpc in the GPU/display settings when the available link
mode supports it.

UNINSTALLATION
--------------

Stop using EldenRingWindowedHDR.me3 in ModEngine3, or remove the extracted mod
folder. The mod does not modify eldenring.exe, Windows HDR settings, graphics
driver settings, the registry, or Elden Ring save files.

TROUBLESHOOTING
---------------

- Confirm that Windows HDR is enabled on the display showing the game.
- In a v2 log, AdvancedColor active_mode=2 [HDR], hdr_active=true means the
  output is actually using Windows HDR. active_mode=1 [WCG] is wide-gamut/
  automatic color management and is not the same as Use HDR. The older v1
  fallback likewise requires hdr_active=true and rejects WCG_enforced=true.
- Check the COMPATIBILITY lines in the log. COMPATIBILITY FAILURE means the
  current game build or another mod changed critical code, so this mod will not
  enable windowed HDR.
- A "COMPATIBILITY WARNING: allowing windowed HDR ... 8 bpc" line is a
  precision notice, not a compatibility failure.
- Keep EldenRingWindowedHDR.dll and EldenRingWindowedHDR.ini together in the
  natives folder.
- Temporarily disable other DXGI/HDR mods if they also change swap-chain color
  spaces or fullscreen behavior.
- Include natives/EldenRingWindowedHDR.log when reporting a problem. The log is
  replaced on every launch, so save it before starting the game again.

COMPATIBILITY NOTES
-------------------

The core HDR/SDR toggle, saved-state restoration, and ordinary windowed mode
have been verified on both listed game builds on the current NVIDIA test
system. The final cross-version runs also passed Alt+Tab and coexistence with
UnlockTheFps. Windows HDR unavailable-at-start fallback, movement between two
HDR displays, 8-bpc HDR/SDR toggling, and movement between HDR and SDR displays
also passed. Version 1.0.1 exposed stale DXGI state when Windows HDR changes on
the same display. The 1.0.2 real-game regression on that NVIDIA/1.17 system
passed Windows HDR off/on with stale raw DXGI state in both directions, including
HDR activation on an 8-bpc secondary display. AMD, Intel, other drivers/displays,
sleep/resume, and broad overlay/mod combinations are not yet fully visually
verified. Diagnostic logs from one AMD system identified its 1.0.0
failure as the old 10-bpc output gate rather than a known AMD API failure; this
does not represent all AMD hardware.

Future builds logged as "unknown executable accepted" remain experimental
until they receive their own static review and real-game regression test.

This mod is intended only for offline ModEngine3 use. Do not use it to enter
official matchmaking with anti-cheat bypassed.

LICENSE
-------

Copyright (C) 2026 Luna (a492219408).
Open source under GPL-3.0-only (version 3 only, not any later version).
See LICENSE.txt, COPYRIGHT.txt, and THIRD_PARTY_NOTICES.txt; incorporated MIT
portions retain their original terms. Corresponding source for this release:
https://github.com/YmdElfDev/EldenRingWindowedHDR/releases
The matching -source.zip is provided alongside the runtime archive.
