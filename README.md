<h1 align="center">NVIDIA Filters Geforce - Real-Time Game Post-Processing Filters for Windows 10/11</h1>

<p align="center"><i>Real-time post-processing filter stack for supported Windows games, driven by the NVIDIA overlay and the Freestyle engine. Written for players, capture artists, and admins who need to look up filter behavior, config paths, shortcuts, and CLI flags without digging through driver release notes.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-4c9a2a?style=flat" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="NVIDIA Filters Geforce on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rudilong05.github.io/nvidia-filters-geforce/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#filter-mode-comparison">Filter Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

NVIDIA Filters Geforce applies a shader-based post-processing chain over a game's rendered frame, before it reaches the display. Filters are injected at the compositor level, so no game files are modified and no per-title patch is required. Everything below describes the Windows 10/11 behavior of the overlay and the Freestyle filter runtime.

### What It Does

The Freestyle runtime intercepts the swap chain after the game renders its final frame and applies a configurable stack of color, tone, and detail shaders. Filters stack in order, so brightness adjustments feed into color corrections, which feed into sharpening. Each title carries a whitelist flag that determines whether the injection path is exposed at all.

### Who It Is For

Competitive players use the sharpen and clarity passes to improve edge legibility at low render scales. Screenshot and clip creators use the color and tone stacks to establish a consistent look across titles. System administrators use the config and CLI surface to deploy a fixed filter profile across shared machines.

### What Ships in the Build

The package delivers the overlay host, the Freestyle shader runtime, a default filter catalog, and the `nvidiafilterctl` helper binary. A signed driver-level component is registered on first launch. No separate game patches, no injected DLLs per title, and no per-application manifests to maintain.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 20H2 (64-bit) | Windows 11 23H2 or later |
| CPU | Dual-core x86-64, 2.4 GHz | Quad-core x86-64, 3.0 GHz or faster |
| RAM | 8 GB | 16 GB |
| GPU or display | GTX 900 series, driver 472.12 | RTX 20 series or newer, driver 550.x or later |
| Storage | 600 MB free on system volume | 1.5 GB free, SSD |
| Overlay support | Game must be on the Freestyle whitelist | Whitelisted title with DX11/DX12/Vulkan render path |

## Key Features

* **Shader Stack Composer** , orders up to eight filter passes per title and persists the order across sessions.
* **Per-Title Profiles** , binds a filter set to an executable name so switching games swaps the stack automatically.
* **Detail and Clarity Pass** , applies an unsharp mask and local contrast boost without touching texture assets.
* **Color and Tone Controls** , exposes exposure, saturation, temperature, and tint as independent sliders.
* **Cinematic Look Presets** , bundles film-grain, vignette, and tone-curve shaders into single selectable entries.
* **Overlay Hotkey Routing** , maps every filter action to a configurable global chord.
* **Headless Profile Apply** , pushes a saved profile to the running session from the `nvidiafilterctl` helper.
* **Filter Telemetry Toggle** , disables anonymous usage counters from the settings panel or the config file.

## Configuration

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\NVIDIA\NvBackend\ApplicationOntology\` | Per-title application metadata and whitelist cache |
| `%LOCALAPPDATA%\NVIDIA\Freestyle\Profiles\` | Saved filter stacks, one JSON file per title |
| `%PROGRAMDATA%\NVIDIA Corporation\NvContainer\` | Overlay host service state and runtime logs |
| `%APPDATA%\NVIDIA\GeForce Experience\` | User-level overlay, hotkey, and account settings |
| `%PROGRAMDATA%\NVIDIA Corporation\Downloader\` | Staged driver and filter catalog updates |

| Setting | Default | Notes |
|---|---|---|
| Overlay hotkey | `Alt+Z` | Opens the overlay panel; rebindable per user |
| Filter toggle key | `Alt+F3` | Opens the Freestyle filter picker for the active title |
| Auto-start overlay | Enabled | Registers the host with the user logon session |
| Update channel | Production | Switch to `Beta` to receive catalog previews |
| Log verbosity | `Info` | Raise to `Debug` only while diagnosing injection |
| Filter telemetry | Enabled | Set to `Disabled` to stop anonymous counters |
| Profile sync | Local only | Enable to mirror profiles to the signed-in account |

## Filter Mode Comparison

| Mode | Passes Applied | Added Frame Time | VRAM Overhead | Best For |
|---|---|---|---|---|
| Off | 0 | 0.0 ms | 0 MB | Ranking, anti-cheat sensitive titles |
| Sharpen only | 1 | 0.2 ms | 18 MB | Low render-scale competitive play |
| Color and tone | 3 | 0.5 ms | 34 MB | Consistent screenshot grading |
| Cinematic stack | 5 | 0.9 ms | 61 MB | Clip capture and trailer work |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Toggle overlay | `Alt+Z` |
| Open filter picker | `Alt+F3` |
| Toggle all filters on or off | `Alt+F3` then `Space` |
| Reset active filter stack | `Ctrl+R` in filter panel |
| Save current stack as profile | `Ctrl+S` in filter panel |
| Cycle to next saved profile | `Ctrl+Tab` in filter panel |
| Capture filtered screenshot | `Alt+F1` |
| Capture last 30 seconds with filters | `Alt+F10` |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--profile` | `<name>` | Load a saved filter profile by name |
| `--apply` | `<exe>` | Attach the active profile to the named process |
| `--filter` | `<id>` | Enable a single filter by catalog identifier |
| `--intensity` | `0.0-1.0` | Set intensity for the most recently named filter |
| `--disable` | `<id>` | Remove a filter from the active stack |
| `--list-profiles` | none | Enumerate profiles under the user profile folder |
| `--no-telemetry` | none | Suppress anonymous counters for this session |
| `--log-level` | `info|debug|trace` | Override log verbosity at launch |

```bash
nvidiafilterctl --profile "cinematic-warm" --apply game.exe --log-level debug
```

| Exit Code | Meaning |
|---|---|
| `0` | Profile applied, filter stack active |
| `2` | Invalid flag or missing argument |
| `4` | Target process not on Freestyle whitelist |
| `8` | Overlay host not running or driver mismatch |

## Troubleshooting

### Filter panel is empty for a specific title

The game launches but `Alt+F3` opens a panel with no available filters, which means the injection path was blocked or the title is not whitelisted.

1. Confirm the title appears in the ApplicationOntology whitelist cache under `%LOCALAPPDATA%\NVIDIA\NvBackend\`.
2. Launch the game in borderless windowed mode, then re-open `Alt+F3`.
3. Set the log level to `debug` and check `%PROGRAMDATA%\NVIDIA Corporation\NvContainer\` for injection errors.
4. Disable any third-party overlay (Discord, Steam, MSI Afterburner) and retest.

### Filters render but colors look washed out

The stack is applying but the output is over-bright, which usually indicates a conflict between a tone pass and an HDR game setting.

1. Disable the cinematic preset and re-enable filters one at a time.
2. Turn off HDR in the game, then re-apply the filter stack.
3. Reset intensity on the tone curve to `0.5` before re-tuning.
4. Save a known-good stack as a profile before further edits.

### Overlay hotkey does nothing in fullscreen mode

The overlay host is running, but `Alt+Z` is swallowed by a game that grabs exclusive fullscreen.

1. Switch the title to borderless windowed rendering.
2. Verify the hotkey in `%APPDATA%\NVIDIA\GeForce Experience\` is set to `Alt+Z` and not remapped.
3. Restart the `NvContainer` service after the change.
4. Rebind to a chord the game does not capture, then retest.

### Profile from `nvidiafilterctl` returns exit code 4

The helper cannot attach because the target process is not on the whitelist.

1. Run `nvidiafilterctl --list-profiles` to confirm the profile exists.
2. Verify the exact executable name passed to `--apply`, case-sensitive.
3. Check the whitelist cache for the title, then launch the game once before re-running the command.
4. Update the driver if the title was added to the catalog in a newer release.

## FAQ

### Does the filter stack survive a game update?

Yes. Filters live in the overlay runtime and reference the executable, not the game's asset files, so patching the title does not clear a saved profile. Re-verify with `nvidiafilterctl --list-profiles` after a major patch.

### Can I apply a filter stack without opening the overlay?

Use `nvidiafilterctl --profile <name> --apply <exe>` from a script or shortcut. The helper applies the stack to the running process and returns exit code `0` on success, which makes it usable from launchers and scheduled tasks.

### Why do some titles ignore the sharpening slider?

A handful of titles ship their own temporal upscaler that resamples after the Freestyle injection point, so the sharpen pass operates on a frame the game then re-filters. Switch the in-game upscaler to off or to the native render path to see the filter effect directly.

## Notes

NVIDIA, GeForce, Freestyle, and related marks are trademarks of NVIDIA Corporation. This page documents the Windows 10/11 overlay and filter runtime for reference only. Filter catalogs, whitelist coverage, and default hotkeys may change between driver releases and software versions.