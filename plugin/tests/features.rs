//! Autogain and Delta, the two features 2.0.0 adds (ledger S19, S20).
use hybrideq::HybridEq;
use hybrideq_engine::params::{idx, PARAMS};
use openplugin::prelude::*;

const SR: f32 = 48000.0;

fn plugin(settings: &[(usize, f32)]) -> HybridEq {
    let mut p = HybridEq::default();
    for &(i, v) in settings {
        p.set_param(PARAMS[i].id, v);
    }
    p.prepare(SR, 512, 2);
    p
}

/// Runs `seconds` of `signal` and returns (input, output) of the last `tail` seconds, left channel.
fn run(p: &mut HybridEq, seconds: f32, tail: f32, signal: impl Fn(usize) -> f32) -> (Vec<f32>, Vec<f32>) {
    let n = (seconds * SR) as usize;
    let keep = n - (tail * SR) as usize;
    let (mut input, mut output) = (Vec::new(), Vec::new());
    for start in (0..n).step_by(512) {
        let block: Vec<f32> = (start..start + 512).map(&signal).collect();
        let mut io = [block.clone(), block.clone()];
        p.process(&mut io.iter_mut().map(Vec::as_mut_slice).collect::<Vec<_>>(), 512);
        if start >= keep {
            input.extend_from_slice(&block);
            output.extend_from_slice(&io[0]);
        }
    }
    (input, output)
}

fn rms_db(x: &[f32]) -> f32 {
    10.0 * (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).max(1e-30).log10()
}

fn noise() -> impl Fn(usize) -> f32 {
    |i| {
        let mut s = (i as u32).wrapping_mul(2654435761).wrapping_add(12345);
        s ^= s >> 13;
        s = s.wrapping_mul(1274126177);
        ((s >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0) * 0.25
    }
}

/// A clean path: preamp off, every band bypassed, so only the oversampling (if any) touches the audio.
const CLEAN: [(usize, f32); 7] = [
    (idx::PREAMP_TYPE, 0.0),
    (idx::LC_BYPASS, 1.0),
    (idx::HC_BYPASS, 1.0),
    (idx::LOW_BYPASS, 1.0),
    (idx::MID1_BYPASS, 1.0),
    (idx::MID2_BYPASS, 1.0),
    (idx::HIGH_BYPASS, 1.0),
];

#[test]
fn autogain_brings_the_output_back_to_the_input_loudness() {
    let mut settings = CLEAN.to_vec();
    settings.extend([(idx::OUTPUT_GAIN, 6.0), (idx::AUTO_GAIN, 1.0)]);
    let mut p = plugin(&settings);
    let (input, output) = run(&mut p, 8.0, 2.0, noise());
    // white noise through a flat path: the K-weighted difference equals the RMS difference
    let diff = rms_db(&output) - rms_db(&input);
    assert!(diff.abs() < 0.5, "output {diff:+.2} dB from the input with +6 dB output gain");

    let mut off = plugin(&settings[..settings.len() - 1]);
    let (input, output) = run(&mut off, 2.0, 1.0, noise());
    assert!((rms_db(&output) - rms_db(&input) - 6.0).abs() < 0.1, "without Autogain the +6 dB stays");
}

#[test]
fn delta_is_silent_when_nothing_is_processed() {
    let tone = |i: usize| (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / SR).sin() * 0.5;
    // 1x: no latency, bit-exact silence
    let mut settings = CLEAN.to_vec();
    settings.push((idx::DELTA, 1.0));
    let (_, out) = run(&mut plugin(&settings), 1.0, 0.5, tone);
    assert!(rms_db(&out) < -140.0, "1x: {:.1} dB", rms_db(&out));
    // 4x linear phase: the dry signal is delayed by the reported latency; only the filter's ripple remains
    settings.extend([(idx::OVERSAMPLE_MODE, 2.0), (idx::OVERSAMPLE_FILTER, 1.0)]);
    let mut p = plugin(&settings);
    assert!(p.latency() > 0);
    let (input, out) = run(&mut p, 1.0, 0.5, tone);
    assert!(rms_db(&out) - rms_db(&input) < -60.0, "4x FIR: delta {:.1} dB below the input", rms_db(&input) - rms_db(&out));
}

/// The fitted EQ bands start from the previous design: a host that loads the project before the first
/// prepare must get the sound of one that loads it afterwards.
#[test]
fn the_sound_does_not_depend_on_when_the_project_is_loaded() {
    let settings = [(idx::LOW_GAIN, 10.8), (idx::MID1_GAIN, -10.8), (idx::HIGH_GAIN, 14.4), (idx::LC_FREQ, 140.0)];
    let click = |i: usize| if i == 0 { 0.5 } else { 0.0 };
    let mut before = plugin(&settings);
    let mut after = plugin(&[]);
    for (i, v) in settings {
        after.set_param(PARAMS[i].id, v);
    }
    after.reset();
    let (a, b) = (run(&mut before, 0.1, 0.1, click).1, run(&mut after, 0.1, 0.1, click).1);
    let diff = a.iter().zip(&b).fold(0.0f32, |m, (x, y)| m.max((x - y).abs()));
    assert!(diff < 1e-6, "the two differ by {diff}");
}

/// Delta on when a pass starts is on from its first sample, however the host orders the calls: it does
/// not start with the whole signal and fade to the difference. Switched while playing it still glides.
#[test]
fn delta_is_on_from_the_first_sample() {
    let tone = |i: usize| (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / SR).cos() * 0.4;
    let far = |a: &[f32], b: &[f32]| a.iter().zip(b).fold(0.0f32, |m, (x, y)| m.max((x - y).abs()));
    let block = |p: &mut HybridEq| run(p, 512.0 / SR, 512.0 / SR, tone).1;
    let set = |p: &mut HybridEq, i: usize, v: f32| assert!(p.set_param(PARAMS[i].id, v));
    // 1x without latency, and 4x linear phase with it
    for more in [[(idx::OVERSAMPLE_MODE, 0.0), (idx::OVERSAMPLE_FILTER, 0.0)], [(idx::OVERSAMPLE_MODE, 2.0), (idx::OVERSAMPLE_FILTER, 1.0)]] {
        let mut settings = vec![(idx::MID1_GAIN, 6.0), (idx::HIGH_GAIN, -6.0)];
        settings.extend(more);

        // The processed signal, less the input as late as the plugin says it is, is Delta.
        let mut plain = plugin(&settings);
        let late = plain.latency();
        assert_eq!(late > 0, more[0].1 > 0.0);
        let wet = block(&mut plain);
        let expected: Vec<f32> = (0..512).map(|i| wet[i] - if i < late { 0.0 } else { tone(i - late) }).collect();

        // prepare, then the values, then a reset
        let mut p = plugin(&settings);
        set(&mut p, idx::DELTA, 1.0);
        p.reset();
        let d = far(&block(&mut p), &expected);
        assert!(d < 1e-5, "latency {late}, values after prepare: off by {d}");

        // switched while playing: near the old signal first, near the new one after the glide
        let mut off = plugin(&settings);
        let mut on = plugin(&settings);
        block(&mut off);
        block(&mut on);
        set(&mut on, idx::DELTA, 1.0);
        let (a, b) = (block(&mut off), block(&mut on));
        assert!(far(&a[..8], &b[..8]) < 0.01, "latency {late}, switched while playing: it glides");

        // the values, then prepare; and a second pass on the same instance
        settings.push((idx::DELTA, 1.0));
        let mut p = plugin(&settings);
        let d = far(&block(&mut p), &expected);
        assert!(d < 1e-5, "latency {late}, values before prepare: off by {d}");
        p.reset();
        let d = far(&block(&mut p), &expected);
        assert!(d < 1e-5, "latency {late}, after a reset: off by {d}");
    }
}
