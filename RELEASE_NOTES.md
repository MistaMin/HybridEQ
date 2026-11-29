# HybridEQ 2.0.2

![HybridEQ 2.0.2](https://raw.githubusercontent.com/MistaMin/HybridEQ/v2.0.2/Docs/HybridEQ-2.0.2.png)

A maintenance release built on the current OpenPluginSDK. The sound, the plug-in IDs, the parameter
IDs and saved projects are unchanged from 2.0.1: renders of the two versions are bit-identical.

## What is fixed

- **VST3, saving:** a setting changed just before the project is saved is kept. Some hosts save
  before they have passed the change on to the audio side (Ardour-based hosts running without a
  window do); the project then held the older value. The plug-in now also stores the values the
  host set, and a project saved with 2.0.0 or 2.0.1 opens as before.
- **VST3, start of processing:** a setting changed right after the host starts processing, before
  any audio has run, is saved as well.
- **macOS:** the VST3, Audio Unit and AAX plug-ins are less than half the size (5.6 MB, was 12 MB).
  They carried code they never used.
- **Audio Unit:** the component version is 2.0.2, so hosts take the build as an update.

## Downloads

| File | System | Formats |
|---|---|---|
| HybridEQ-2.0.2-macos.pkg | macOS 11+, Apple silicon and Intel | VST3, AU, AAX (PACE-signed), CLAP, LV2 |
| HybridEQ-2.0.2-windows-x64-setup.exe | Windows 10+, x64 | VST3, CLAP, LV2 |
| HybridEQ-2.0.2-windows-arm64-setup.exe | Windows 10+, ARM64 | VST3, CLAP, LV2 |
| HybridEQ-2.0.2-linux-x86_64.tar.gz | Linux x86_64, glibc 2.35+ | VST3, CLAP, LV2 |
| HybridEQ-2.0.2-linux-aarch64.tar.gz | Linux aarch64, glibc 2.35+ | VST3, CLAP, LV2 |
| HybridEQ-2.0.2-User-Manual.pdf | | the user manual |
| opengrid-manifest.json | | sizes and SHA-256 of the installers, for the Plugin Manager |

Every download has a `.sha256` file.

**Install.** macOS: run the installer (Developer ID signed and notarized); it replaces 2.0.0 or 2.0.1 in place.
Windows: run the installer for your processor and choose the formats; it is not code-signed, so
SmartScreen may ask first ("More info", "Run anyway"). Linux: copy `usr/lib/vst3`, `usr/lib/clap` and
`usr/lib/lv2` from the archive to `~/.vst3`, `~/.clap` and `~/.lv2`. Close the DAW first, remove
older copies, rescan.

## Checks

PENDING: filled in from the release build and tests.

## Known limits

- The Windows and Linux builds pass the validators but have not been tried in a DAW by hand. The ARM
  builds are validated without pluginval, which ships for x64 only.
- AAX is macOS only. There is no standalone application.
- In one of several REAPER test runs, on a heavily loaded machine, two VST3 renders of the same input
  differed for about 0.4 s. It did not happen again in more than 40 later renders. The likely cause is the host
  restarting processing between two blocks of a render; 2.0.0 behaves the same there.
