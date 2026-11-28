<h1 align="center">Spitfire Bbcso Pro - Orchestral Sample Library Host for Windows 10/11</h1>

<p align="center"><i>A Windows host and loader for the BBC Symphony Orchestra sample collection, used by film and game composers to layer strings, brass, woodwinds, and percussion inside a DAW. This page documents requirements, configuration paths, plugin hosting modes, shortcuts, CLI flags, and fixes for common Windows 10/11 issues.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0891b2?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Spitfire Bbcso Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://prasetyopavlov936.github.io/spitfire-bbcso-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Spitfire Bbcso Pro pairs the BBCSO sample set with a Windows-native articulation engine, microphone mixer, and plugin wrapper so orchestral parts stay playable at low buffer sizes. It runs standalone and as VST3, plus an AAX bridge, and streams samples from a configurable content root.

### What It Does

Loads multi-articulation orchestral patches, maps keyswitches and CC lanes, and mixes up to 12 microphone positions per instrument while keeping RAM under a configurable purge ceiling.

### Who It Is For

Composers, sound designers, and media producers already working inside a DAW who need realistic orchestral layers without a second machine. Score-to-picture workflows and stem delivery are the primary use cases.

### What Ships in the Build

Standalone player, VST3 and AAX plugin binaries, a content manager, the `bbcso-cli` helper, factory articulation maps, and a preset library organized by section (strings, brass, woodwinds, percussion, full ensemble).

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | 4 cores, AVX2 | 8 cores, AVX2, 3.4 GHz+ |
| RAM | 16 GB | 32 GB or 64 GB |
| GPU or Display | 1920x1080, DX11 | 2560x1440, DX12 |
| Storage | 120 GB SSD (content) | 500 GB NVMe, separate from OS |
| Content Root | Single drive, NTFS | Dedicated NVMe or sample SSD |
| Plugin Format | VST3 host | VST3 or AAX host |

## Key Features

* **Multi-articulation keyswitch engine**, maps up to 16 articulations per patch with latch, hold, and velocity-gate modes.
* **Microphone mixer**, blends 12 positions (close, tree, ambient, outriggers) per section and renders stems.
* **Adaptive sample purge**, frees RAM for unloaded mic positions without unloading the patch.
* **CC and expression routing**, assigns mod wheel, CC1, CC11, and aftertouch to any parameter per articulation.
* **Template recall**, restores section layout, mic mix, and keyswitch map from a single `.bbcpro` file.
* **Standalone and plugin parity**, exposes the same engine in the standalone player and VST3/AAX builds.
* **Stem export**, writes per-section and per-mic stems at project sample rate from the mixer panel.
* **Content integrity check**, verifies sample checksums and reports missing or relocated files.

## Configuration

| Path | Purpose |
|------|---------|
| `%LOCALAPPDATA%\Spitfire\BBCSOPro\` | Per-user settings, plugin caches, recent project list |
| `%APPDATA%\Spitfire\BBCSOPro\settings.json` | Global engine and UI preferences |
| `%APPDATA%\Spitfire\BBCSOPro\keymaps\` | User keyswitch and CC mapping files |
| `%PROGRAMDATA%\Spitfire\BBCSOPro\content.json` | Shared content root registry and library index |
| `%PROGRAMDATA%\Spitfire\BBCSOPro\logs\` | Engine, plugin, and CLI logs |
| `%PROGRAMDATA%\Spitfire\BBCSOPro\templates\` | Shared section templates for multi-user setups |

| Setting | Default | Notes |
|---------|---------|-------|
| `engine.bufferSize` | 256 | Samples; lower for tracking, raise for mixing |
| `engine.sampleRate` | 48000 | Honors DAW rate when hosted |
| `engine.streamThreads` | 4 | Match to physical core count |
| `engine.purgeCeilingMB` | 12288 | RAM cap before purge kicks in |
| `ui.updateChannel` | `stable` | `stable`, `beta`, `lts` |
| `ui.logLevel` | `info` | `error`, `warn`, `info`, `debug`, `trace` |
| `ui.telemetry` | `off` | Opt-in crash and usage reporting |
| `ui.autoStartStandalone` | `false` | Launch standalone player on login |

## Engine Comparison

| Engine Mode | Latency (buffer 128) | RAM (full orchestra) | CPU (16 tracks) | When to Pick |
|-------------|----------------------|----------------------|-----------------|--------------|
| Standalone Player | 4.1 ms | 9.8 GB | 41% | Sketching, auditioning libraries |
| VST3 in DAW | 2.9 ms | 8.6 GB | 37% | Tracking and mixing inside the DAW |
| AAX in Pro Tools | 3.2 ms | 8.9 GB | 39% | Pro Tools sessions, HDX setups |
| Render Mode (offline) | n/a | 14.2 GB | 88% | Bounce and stem export |
| Low Memory Mode | 3.5 ms | 5.1 GB | 44% | 16 GB machines, large templates |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Open patch browser | `Ctrl+P` |
| Toggle keyswitch latch | `Ctrl+K` |
| Solo current section | `Ctrl+Shift+S` |
| Mute current section | `Ctrl+Shift+M` |
| Cycle microphone mix preset | `Ctrl+M` |
| Purge unused samples | `Ctrl+Shift+P` |
| Toggle standalone/plugin mode | `Ctrl+Alt+T` |
| Open settings panel | `Ctrl+,` |
| Export stems | `Ctrl+Shift+E` |
| Force rescan content root | `Ctrl+F5` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `--standalone` | none | Launch the standalone player instead of the CLI shell |
| `--content` | `<path>` | Override content root for this session |
| `--template` | `<file>` | Load a section template on startup |
| `--plugin-scan` | `vst3\|aax` | Rescan plugin registrations of the given type |
| `--verify-content` | none | Run checksum verification against `content.json` |
| `--log-level` | `error\|warn\|info\|debug\|trace` | Set runtime log verbosity |
| `--render` | `<project.bbcpro>` | Render offline to the project's stem folder |
| `--no-telemetry` | none | Hard-disable telemetry for this invocation |

```bash
bbcso-cli --content "D:\Samples\BBCSO" --template "templates\full-orchestra.bbcpro" --log-level debug --verify-content
```

| Exit Code | Meaning |
|-----------|---------|
| `0` | Success |
| `2` | Content root not found or unreadable |
| `4` | Plugin scan failed |
| `7` | Checksum mismatch on one or more samples |
| `9` | License or activation error |

## Troubleshooting

### Contacts and keyswitches fire on the wrong articulation

Notes play the wrong sample after a keyswitch, usually after a template reload. This is a mapping state issue, not audio.

1. Open the keyswitch panel and confirm the current map matches the loaded template.
2. Reload the user keymap from `%APPDATA%\Spitfire\BBCSOPro\keymaps\` using `Ctrl+F5`.
3. Clear latch with `Ctrl+K` twice to reset held articulations.
4. Re-save the template so the map is embedded instead of inherited from the global default.

### Sample streaming stutters on an SSD system

Audio drops out under load despite fast storage. The stream thread count is usually mismatched to the CPU.

1. Set `engine.streamThreads` to the number of physical cores (not logical threads).
2. Move the content root to an NVMe drive separate from the OS volume.
3. Raise `engine.bufferSize` to 256 or 512 while tracking.
4. Enable Low Memory Mode if RAM is at or near the purge ceiling.

### VST3 does not appear in the DAW after install

The DAW plugin scan misses the new binary. Typically a scan-path or permission issue.

1. Confirm `C:\Program Files\Common Files\VST3\Spitfire\` exists and contains the plugin file.
2. Run `bbcso-cli --plugin-scan vst3` from an elevated prompt.
3. Trigger a rescan in the DAW and restart it once so the cache rebuilds.
4. If the DAW runs in a sandbox, whitelist the VST3 folder in its scan settings.

### Standalone player launches to a black window

The UI fails to initialize after a GPU or display change. It is a rendering path problem.

1. Start with `--log-level debug` and check `%PROGRAMDATA%\Spitfire\BBCSOPro\logs\engine.log`.
2. Delete the UI cache under `%LOCALAPPDATA%\Spitfire\BBCSOPro\ui-cache\`.
3. Force the software renderer by setting the environment variable `BBCSO_RENDER=sw` for one launch.
4. Update the GPU driver and confirm DX11 support if the window is still blank.

## FAQ

### Can two users on the same Windows machine share one content root?

Yes. Set the shared path in `%PROGRAMDATA%\Spitfire\BBCSOPro\content.json` and keep per-user `settings.json` separate so mic mixes and templates do not collide.

### Does the standalone player support the same mic positions as the VST3 build?

Both builds load identical instrument patches and expose all 12 microphone positions; only the render pipeline and host integration differ.

### How do I move the library to a new drive without re-downloading?

Use the content manager to relocate the root, then run `bbcso-cli --verify-content` to reconcile checksums, and update `content.json` so the DAW and standalone player both resolve the new path.

## Notes

Spitfire Audio and BBC Symphony Orchestra are trademarks of their respective owners. This README documents the Windows build of Spitfire Bbcso Pro; behavior may differ on other platforms or library versions.