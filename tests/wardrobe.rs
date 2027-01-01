//! The second substrate: a wardrobe.
//!
//! These fixtures prove the crate is not a room-shaped mechanism wearing a
//! generic name. The same core, the same thresholds, the same anomaly — read
//! over costume residency instead of arrival telemetry.

use residency_heat::substrates::wardrobe::{self, CostumeUse};
use residency_heat::{heat, HeatConfig, HeatState};

/// The pinned costume: the one the wardrobe falls back to.
const PINNED: &str = "cobalt";

fn config() -> HeatConfig {
    HeatConfig::with_default_label(PINNED)
}

/// Cold: one costume, one fit, one interval — the wardrobe on a metronome.
fn cold_wardrobe() -> Vec<CostumeUse> {
    (0..8_u64)
        .map(|i| CostumeUse::new(PINNED, i * 60, 0.50))
        .collect()
}

/// Cooling: mostly the pinned costume, the fit barely moving.
fn cooling_wardrobe() -> Vec<CostumeUse> {
    (0..8_u64)
        .map(|i| {
            let costume = if i % 4 == 3 { "vermilion" } else { PINNED };
            let quality = if i % 2 == 0 { 0.50 } else { 0.51 };
            CostumeUse::new(costume, i * 70, quality)
        })
        .collect()
}

/// Warm: many costumes, swinging fit, worn against need.
fn warm_wardrobe() -> Vec<CostumeUse> {
    const COSTUMES: [&str; 8] = [
        "cobalt",
        "vermilion",
        "saffron",
        "indigo",
        "verdigris",
        "crimson",
        "saffron",
        "indigo",
    ];
    const QUALITIES: [f64; 8] = [0.20, 0.55, 0.90, 0.35, 0.75, 0.45, 0.95, 0.60];
    const INTERVALS: [u64; 8] = [30, 90, 15, 120, 45, 75, 10, 200];
    let mut at = 1_000_u64;
    let mut uses = Vec::new();
    for i in 0..8 {
        uses.push(CostumeUse::new(COSTUMES[i], at, QUALITIES[i]));
        at += INTERVALS[i];
    }
    uses
}

#[test]
fn a_cold_wardrobe_reads_cold() {
    let uses = cold_wardrobe();
    let reading = heat(&wardrobe::signal(&uses), usize::MAX, &config());
    assert_eq!(reading.state, HeatState::Cold);
    assert!(!reading.novel_label_detected);
}

#[test]
fn a_cooling_wardrobe_reads_cooling() {
    let uses = cooling_wardrobe();
    let reading = heat(&wardrobe::signal(&uses), usize::MAX, &config());
    assert_eq!(reading.state, HeatState::Cooling);
    assert!(!reading.novel_label_detected);
}

#[test]
fn a_warm_wardrobe_reads_warm() {
    let uses = warm_wardrobe();
    let reading = heat(&wardrobe::signal(&uses), usize::MAX, &config());
    assert_eq!(reading.state, HeatState::Warm);
    assert!(!reading.novel_label_detected);
}

#[test]
fn a_novel_costume_against_a_cold_wardrobe_is_the_anomaly() {
    let mut uses = cold_wardrobe();
    let at = uses.last().expect("wardrobe is not empty").at + 60;
    uses.push(CostumeUse::new("saffron", at, 0.95));

    // The prefix alone reads cold.
    let prefix = heat(&wardrobe::signal(&uses[..8]), usize::MAX, &config());
    assert_eq!(prefix.state, HeatState::Cold);

    // The full window holds cold and flags the novel costume.
    let reading = heat(&wardrobe::signal(&uses), usize::MAX, &config());
    assert_eq!(reading.state, HeatState::Cold);
    assert!(reading.novel_label_detected);
}

#[test]
fn a_known_costume_is_not_the_anomaly() {
    let mut uses = cold_wardrobe();
    uses[0] = CostumeUse::new("saffron", 0, 0.50);
    let at = uses.last().expect("wardrobe is not empty").at + 60;
    uses.push(CostumeUse::new("saffron", at, 0.95));

    let reading = heat(&wardrobe::signal(&uses), usize::MAX, &config());
    assert!(!reading.novel_label_detected);
}

#[test]
fn the_wardrobe_signal_carries_the_gap_since_the_previous_use() {
    let uses = vec![
        CostumeUse::new(PINNED, 1_000, 0.5),
        CostumeUse::new(PINNED, 1_030, 0.5),
        CostumeUse::new(PINNED, 1_210, 0.5),
    ];
    let signal = wardrobe::signal(&uses);
    assert_eq!(signal.len(), 3);
    assert_eq!(signal[0].interval, None);
    assert_eq!(signal[1].interval, Some(30));
    assert_eq!(signal[2].interval, Some(180));
    assert_eq!(signal[2].label, PINNED);
    assert_eq!(signal[2].quality, 0.5);
}

#[test]
fn the_pinned_costume_is_the_callers_default_label() {
    // Read with the wrong default label and the same trace is not cold: the
    // wardrobe is only as cold as the caller's idea of "default".
    let uses = cold_wardrobe();
    let other = HeatConfig::with_default_label("vermilion");
    let reading = heat(&wardrobe::signal(&uses), usize::MAX, &other);
    assert_ne!(reading.state, HeatState::Cold);
}
