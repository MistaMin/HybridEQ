# HybridEQ 2.0.2 release, 2026-11-29

Owner decisions (2026-11-29): Windows and Linux from the GitHub runs; move the installed 2.0.0 aside for the
host tests and put it back; merge, tag and publish. Standing decisions from 2.0.0 apply: Windows installers
unsigned, no standalone. Version 2.0.2 follows from the scope (an SDK move, no feature).

Source: HybridEQ 8b2e6ea (version commit; later commits change only documents and QA evidence), OpenPluginSDK
247999b (main, GoodLookin DRI in its tree). macOS: this Mac, universal, VST3 SDK v3.8.1 (Water Channel's
checkout), AudioUnitSDK, AAX SDK 2.8.1. Windows and Linux: CI run 46206557516 at 8b2e6ea (windows-latest,
windows-11-arm, ubuntu-22.04, ubuntu-22.04-arm), VST3 SDK v3.8.0_build_66.

Scope: the SDK move 19fac89 -> 247999b and the version. No HybridEQ source changed besides the version string.
What the SDK move brings to HybridEQ: the VST3 controller stores the values the host set (state `OPCS`), an edit
right after setProcessing(true) reaches the state, and the macOS VST3, AU and AAX shells export only their entry
points (12 MB -> 5.6 MB). Not relevant here: the AU sidechain element (HybridEQ has no sidechain) and the
pointer-leave move in the macOS editor (the editor acts on a move only during a drag: editor.rs, mouse_move).

| Check | Result | Evidence |
|---|---|---|
| Full tier on 8b2e6ea: rt-lint, clippy, release tests (plugin/) | PASS | full-tier.txt |
| Soak, 200 seeds (RL-1), and strict fuzz, on 8b2e6ea with SDK 247999b | PASS (soak_many_seeds ok, 7222 s on a busy machine; fuzz_strict ok) | soak.txt |
| Audio against 2.0.1 | bit-identical: 17 renders built at 8b2e6ea with SDK 19fac89 and with SDK 247999b (every preamp type, full and reduced models, HQ, 2/4/8x with both filters, M/S EQ, harmonics, Autogain, Delta, mono, block 333); 17 distinct, finite, not silent | ../2026-11-26-sdk-main/null/null_render.rs |
| Editor against 2.0.1 | pixel-identical at 2x, idle and with audio (same source, both SDKs) | |
| Identity: VST3 class ids, AU aufx/HyEq/Hybr, CLAP id, AAX bundle id, LV2 URI and port symbols | Info.plists and the LV2 description differ from 2.0.1 in the version only | |
| Projects saved by 2.0.1 | VST3, AU, CLAP: the 2.0.1 round-trip project and the 2.0.2 one (same values set) show the same value on every parameter when opened in 2.0.2 (51 / 50 / 50 parameters, 0 differ) | xversion.py, xversion-*/result.txt |
| macOS bundles | universal, minos 11.0 both slices, Developer ID with timestamp and hardened runtime (AAX: Developer ID, PACE signing-only wrap, no runtime flag, as 2.0.0), no build path in any binary; VST3 exports GetPluginFactory, bundleEntry, bundleExit only | dist-release/macos-2.0.2-build.log (not committed) |
| Fonts in the binaries | Source Sans Pro Semibold only, as 2.0.1 and as the notices say; none of the SDK's other bundled faces | |
| macOS installer | productsigned, notarized (9bbe6a7a-a6d0-447a-b3e9-2d8c40a130c5), stapled, spctl: Notarized Developer ID; 12.1 MB (2.0.1: 19.8 MB) | |
| clap-validator | 34 pass, 0 fail, 10 skipped | validators/clap-validator.txt |
| VST3 SDK validator | 47/47 | validators/vst3-validator.txt |
| pluginval strictness 10, VST3 | SUCCESS (GUI tests skipped, as 2.0.0 on macOS) | validators/pluginval-vst3.txt |
| auval | AU VALIDATION SUCCEEDED, 2.0.2 (0x20002), user folder with 2.0.0 moved out of /Library | validators/auval.txt |
| AAX Validator, PACE-signed AAX | PASS: describe_validation, parameters, parameter_traversal (linear, random, random.fast), page_table.load, page_table.automation_list, load_unload, info.support.audiosuite, info.support.s6_feature. Aborted: info.productids, info.support.general, test.data_model, the same three as 2.0.0 and 2.0.1 (the validator's disk survey stops before the plugin loads, ../2026-11-26-sdk-main/aax/). Skipped: cycle_counts (HDX) | aax/summary.txt |
| REAPER suite, VST3 / AU / CLAP, each in a fresh hidden instance | PASS on all three: loads, finite, not silent, deterministic (-240 dB), editor opens, every parameter changes the sound (band bypasses CONDITIONAL: they act once the band has gain), every parameter shown, state survives save and reopen, editor reopens 5 times. lsof: the 2.0.2 binaries in ~/Library | reaper-vst3/, reaper-au/, reaper-clap/ |
| Windows x64 / ARM64, Linux x86_64 / aarch64 (CI) | tests 24 pass on each; VST3 validator 47/47 on each; clap-validator 0 fail (33 pass on Windows, 34 on Linux); pluginval SUCCESS on Windows x64 and Linux x86_64 (with the editor; Linux under Xvfb); not available on ARM | dist-release/ci-2.0.2/*/qa (not committed) |

The machine ran other sessions' builds and host tests throughout (load average 18 to 36).

## Not verified

- The two VST3 saving fixes are proved by the SDK's own VST3 test (`check_save_before_delivery` and the
  setProcessing case). They were not reproduced with HybridEQ in a host that saves early (an Ardour-based host
  without a window). The REAPER round trip passes, as it did for 2.0.1.
- The one-off VST3 render difference of the 2.0.1 runs (see that ledger) did not appear here: one render pair,
  bit-identical. The SDK's reset on a processing restart is unchanged, so the finding stays open.

## Not done

Pro Tools (AAX in a host), Logic, Windows and Linux in a DAW by hand, listening tests.
