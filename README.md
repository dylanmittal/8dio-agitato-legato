<h1 align="center">8dio Agitato Legato - Cinematic String Legato Library on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat&labelColor=24292e" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-0a65c2?style=flat&labelColor=24292e" alt="Version 2026"></p>
​
<p align="center"><i>8dio Agitato Legato - cinematic strings, legato transitions, Kontakt library, string articulations</i></p>

<p align="center"><img src="./assets/cover.png" alt="8dio Agitato Legato on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 One-Click Setup</h2>

<p align="center">
  <a href="https://dylanmittal.github.io/8dio-agitato-legato/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a re-bow control on the Legato page that retriggers the recorded transition without releasing the note.
* Fixed an uneven vibrato crossfade on the Violas Legato patch when the mod wheel moved past 90 percent.
* Improved voice-stealing behavior so sustained legato lines no longer cut off during fast divisi passages.
* Removed the legacy 16-bit sample set from the default install path to reduce library footprint by 4.2 GB.
* Updated the bundled Kontakt snapshot loader to read `.nksn` files saved by the previous library version.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Re-bow control, vibrato fix, smaller install |
| 2026.1 | 2026-01-14 | New Cellos legato patch, snapshot loader update |
| 2025.4 | 2025-11-03 | Bow-change timing fix, faster patch loading |
| 2025.3 | 2025-09-19 | Ensemble size switch, revised release tails |
| 2025.2 | 2025-07-08 | Legato speed slider, library browser cleanup |

## Core features

* Plays true recorded legato transitions across violins, violas, cellos, and basses.
* Ships separate patches for legato, sustain, spiccato, and staccato articulations.
* Includes a legato speed control that adjusts transition timing in real time.
* Provides divisi and ensemble size switching inside each section patch.
* Supports round-robin bow changes with adjustable repetition count.
* Loads as a Kontakt instrument with full NKS snapshot compatibility.
* Bundles a standalone Windows library browser for auditioning patches before loading.
* Stores articulation and mic settings per patch as `.nksn` snapshots.

## Migration from previous versions

Version 2026.2 drops the legacy 16-bit sample set, so projects that referenced those samples will prompt for missing files until the patch is reloaded with the 24-bit set. Snapshot files saved under 2025.x keep their articulation mappings, but per-patch mic settings now live in a new `Snapshots` subfolder inside the library directory.

Before upgrading, back up your existing `Snapshots` folder to a separate drive. After running the 2026.2 installer, open the library browser, choose Import Snapshots, and point it at the backup so your custom articulation and mic settings carry over. Kontakt will rescan the library on first launch.

## FAQ

### Does the Legato page retrigger work with sustained notes already held?

Yes. Press the re-bow control while a note is held and the patch restarts the recorded transition from the current dynamic level without releasing the key.

### Can I mix the 2025.x and 2026.2 patch folders in one Kontakt instance?

You can load both, but the 2026.2 patches expect the 24-bit samples and the removed 16-bit set will report as missing until you point Kontakt at the new library path.

### Where are my mic settings stored after the update?

Per-patch mic settings now save inside the `Snapshots` subfolder of the library directory, and they are written to the `.nksn` file alongside articulation mappings.
​
### Why does the library browser show fewer patches after upgrading?

The 16-bit sample set and its associated patches were removed in 2026.2. Use the 24-bit Legato, Sustain, Spiccato, and Staccato patches, which cover the same articulations.

## Notes
​
8Dio and Agitato are trademarks of their respective owners. Kontakt is a trademark of Native Instruments. This page documents the Windows release of the library and its version history only.

<!-- m:19ef1a4c7d -->

