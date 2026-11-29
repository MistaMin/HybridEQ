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

All five downloads were built from HybridEQ `8b2e6ea` with OpenPluginSDK `247999b`: macOS on a Mac,
Windows and Linux each on its own GitHub runner. Renders of 2.0.2 and 2.0.1 are bit-identical in 17
settings that cover every preamp circuit, the HQ and reduced models, 2x to 8x oversampling with both
filters, mid/side, harmonics, AUTO GAIN, DELTA and mono, and the editor draws the same pixels.

| Check | macOS | Windows x64 | Windows ARM64 | Linux x86_64 | Linux aarch64 |
|---|---|---|---|---|---|
| Engine and plug-in tests (including the null tests against 1.6.16 renders) | pass | pass | pass | pass | pass |
| Conformance soak, 200 seeds, and strict fuzz | pass | | | | |
| VST3 SDK validator | 47 / 47 | 47 / 47 | 47 / 47 | 47 / 47 | 47 / 47 |
| clap-validator 0.4.1 | 34 pass, 0 fail | 33 pass, 0 fail | 33 pass, 0 fail | 34 pass, 0 fail | 34 pass, 0 fail |
| pluginval, strictness 10 (VST3) | pass (no editor tests) | pass, with the editor | not available | pass, with the editor | not available |
| auval | pass (2.0.2) | | | | |
| AAX Validator (signed AAX) | every test that loads the plug-in passes | | | | |
| REAPER: VST3, AU and CLAP | pass | | | | |
| Projects saved by 2.0.1, opened in REAPER: VST3, AU and CLAP | every parameter restored | | | | |
| Signing | Developer ID, notarized, PACE | none | none | | |

In REAPER, each format loads, renders the same audio twice, has every parameter act on the sound and
appear in the editor, keeps its settings through saving and reopening the project, and reopens its
editor five times. Three AAX Validator tests (product IDs, general support, data model) stop inside the
validator before the plug-in loads, on this Mac and for 2.0.0 and 2.0.1 alike.

## Known limits

- The Windows and Linux builds pass the validators but have not been tried in a DAW by hand. The ARM
  builds are validated without pluginval, which ships for x64 only.
- AAX is macOS only. There is no standalone application.
- The two VST3 saving fixes are proved by the SDK's own VST3 test. They were not reproduced with
  HybridEQ in a host that saves early; in REAPER, saving and reopening passed before and passes now.
- In one REAPER test run of 2.0.1, on a heavily loaded machine, two VST3 renders of the same input
  differed for about 0.4 s. It did not happen again in more than 40 later renders, nor in the 2.0.2
  runs. The likely cause is the host restarting processing between two blocks of a render; 2.0.2
  handles that as 2.0.0 and 2.0.1 do.
