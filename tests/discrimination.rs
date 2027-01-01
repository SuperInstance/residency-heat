//! Discriminating tests: one per state transition, each of which **fails if
//! the classifier is broken**.
//!
//! A test that asserts "this fixture reads warm" only proves that the
//! fixture reads warm *today*. The tests here go one step further: each one
//! removes or bends exactly one ingredient of the reading and asserts that
//! the reading moves. If the variance criterion were ignored, the first test
//! would fail. If the rhythm criterion were ignored, the third would fail.
//! If the window were ignored, the ninth would fail.

mod common;

use common::{cold_walks, config, signal, warm_walks};
use residency_heat::substrates::room_walks::Walk;
use residency_heat::{heat, HeatState, HeatThresholds};

/// Every walk on the same quality: the variance criterion dies.
fn flatten_quality(walks: &[Walk]) -> Vec<Walk> {
    walks
        .iter()
        .map(|w| Walk::new(w.ts, w.road.clone(), 0.5))
        .collect()
}

/// Every walk on the same road: the default-label criterion dies.
fn flatten_road(walks: &[Walk]) -> Vec<Walk> {
    walks
        .iter()
        .map(|w| Walk::new(w.ts, "local", w.link_quality))
        .collect()
}

/// Every walk one minute apart: the rhythm criterion dies.
fn flatten_rhythm(walks: &[Walk]) -> Vec<Walk> {
    walks
        .iter()
        .enumerate()
        .map(|(i, w)| Walk::new(i as u64 * 60, w.road.clone(), w.link_quality))
        .collect()
}

/// A jagged rhythm: the metronome dies.
fn jagged_rhythm(walks: &[Walk]) -> Vec<Walk> {
    const GAPS: [u64; 7] = [60, 120, 30, 90, 45, 75, 15];
    let mut ts = 0_u64;
    walks
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let walk = Walk::new(ts, w.road.clone(), w.link_quality);
            ts += GAPS[i % GAPS.len()];
            walk
        })
        .collect()
}

#[test]
fn warm_reading_depends_on_the_quality_variance_criterion() {
    assert_eq!(
        heat(&signal(&warm_walks()), usize::MAX, &config()).state,
        HeatState::Warm
    );
    // Flatten the quality: the room is no longer varied.
    assert_ne!(
        heat(
            &signal(&flatten_quality(&warm_walks())),
            usize::MAX,
            &config()
        )
        .state,
        HeatState::Warm
    );
}

#[test]
fn warm_reading_depends_on_the_default_label_criterion() {
    // Five of the eight arrivals fall back to the default road: the room is
    // no longer varied in where it goes.
    let mut walks = warm_walks();
    for walk in walks.iter_mut().take(5) {
        walk.road = "local".to_string();
    }
    assert_ne!(
        heat(&signal(&walks), usize::MAX, &config()).state,
        HeatState::Warm
    );
}

#[test]
fn warm_reading_depends_on_the_rhythm_criterion() {
    // Same arrivals, same quality spread, but now on a metronome.
    assert_ne!(
        heat(
            &signal(&flatten_rhythm(&warm_walks())),
            usize::MAX,
            &config()
        )
        .state,
        HeatState::Warm
    );
}

#[test]
fn cold_reading_depends_on_the_quality_variance_criterion() {
    assert_eq!(
        heat(&signal(&cold_walks()), usize::MAX, &config()).state,
        HeatState::Cold
    );
    // One arrival of a different quality breaks the flatline.
    let mut walks = cold_walks();
    walks[3].link_quality = 0.9;
    assert_ne!(
        heat(&signal(&walks), usize::MAX, &config()).state,
        HeatState::Cold
    );
}

#[test]
fn cold_reading_depends_on_the_default_label_criterion() {
    // Two arrivals off the default road: the room is no longer defaulting.
    let mut walks = cold_walks();
    walks[0].road = "h-road-0".to_string();
    walks[1].road = "h-road-0".to_string();
    assert_ne!(
        heat(&signal(&walks), usize::MAX, &config()).state,
        HeatState::Cold
    );
}

#[test]
fn cold_reading_depends_on_the_rhythm_criterion() {
    assert_eq!(
        heat(&signal(&cold_walks()), usize::MAX, &config()).state,
        HeatState::Cold
    );
    // A jagged rhythm is no longer a metronome.
    assert_ne!(
        heat(
            &signal(&jagged_rhythm(&cold_walks())),
            usize::MAX,
            &config()
        )
        .state,
        HeatState::Cold
    );
}

#[test]
fn the_anomaly_needs_a_label_the_prefix_has_not_seen() {
    let mut walks = cold_walks();
    let last_ts = walks.last().expect("cold fixture is not empty").ts + 60;
    walks.push(Walk::new(last_ts, "h-road-9", 0.95));

    // The novel road is novel: the anomaly fires.
    assert!(heat(&signal(&walks), usize::MAX, &config()).novel_label_detected);

    // The same road, already walked earlier: informative, not novel.
    let mut known = cold_walks();
    known[0].road = "h-road-9".to_string();
    let last_ts = known.last().expect("cold fixture is not empty").ts + 60;
    known.push(Walk::new(last_ts, "h-road-9", 0.95));
    assert!(!heat(&signal(&known), usize::MAX, &config()).novel_label_detected);
}

#[test]
fn the_anomaly_needs_a_sustained_cold_prefix() {
    // Three cold arrivals are not a sustained cold: no anomaly.
    let mut walks = cold_walks()[..3].to_vec();
    let last_ts = walks.last().expect("cold fixture is not empty").ts + 60;
    walks.push(Walk::new(last_ts, "h-road-9", 0.95));
    assert!(!heat(&signal(&walks), usize::MAX, &config()).novel_label_detected);

    // Four is the threshold; five is enough.
    let mut walks = cold_walks()[..5].to_vec();
    let last_ts = walks.last().expect("cold fixture is not empty").ts + 60;
    walks.push(Walk::new(last_ts, "h-road-9", 0.95));
    assert!(heat(&signal(&walks), usize::MAX, &config()).novel_label_detected);
}

#[test]
fn the_window_selects_the_tail() {
    // Cold sediment, then a warm tail.
    let mut walks = cold_walks();
    walks.extend(warm_walks());
    assert_eq!(heat(&signal(&walks), 8, &config()).state, HeatState::Warm);
    // A window of one arrival is not a residency: the warm tail is not read.
    assert_eq!(heat(&signal(&walks), 1, &config()).state, HeatState::Cold);
}

#[test]
fn the_thresholds_are_overridable_at_the_call_site() {
    let config = config();
    assert_eq!(
        heat(&signal(&warm_walks()), usize::MAX, &config).state,
        HeatState::Warm
    );

    // Demand a variance no room of this shape can show: the warm reading
    // disappears, without touching the mechanism.
    let strict = config.clone().with_thresholds(HeatThresholds {
        warm_quality_variance_min: 10.0,
        ..HeatThresholds::default()
    });
    assert_ne!(
        heat(&signal(&warm_walks()), usize::MAX, &strict).state,
        HeatState::Warm
    );

    // Demand a default fraction no room of this shape can show: the cold
    // reading disappears too.
    let strict = config.with_thresholds(HeatThresholds {
        cold_default_fraction_min: 1.01,
        ..HeatThresholds::default()
    });
    assert_ne!(
        heat(&signal(&cold_walks()), usize::MAX, &strict).state,
        HeatState::Cold
    );
}

#[test]
fn the_default_label_is_the_caller_s_word() {
    // The same trace, read with a different default label, reads differently.
    let walks = flatten_road(&warm_walks());
    let local = config();
    assert_ne!(
        heat(&signal(&walks), usize::MAX, &local).state,
        HeatState::Warm
    );

    // Read the same arrivals as if "h-road-0" were the default channel.
    // The warm fixture arrives on "h-road-0" twice in eight, so naming it
    // the default gives a fraction of 0.25 — still on the warm side.
    let walks = warm_walks();
    let other = residency_heat::HeatConfig::with_default_label("h-road-0");
    let reading = heat(&signal(&walks), usize::MAX, &other);
    assert_eq!(reading.state, HeatState::Warm);
}

#[test]
fn the_confidence_is_zero_on_a_threshold_and_rises_past_it() {
    // Ten arrivals: exactly three on the default label (a fraction of 0.3,
    // exactly the warm threshold) and seven elsewhere, with a wide quality
    // spread and a jagged rhythm. The state is warm, and the reading is
    // sitting exactly on the threshold, so the confidence is zero.
    let mut walks = Vec::new();
    let mut ts = 0_u64;
    const INTERVALS: [u64; 9] = [10, 90, 30, 120, 45, 75, 15, 200, 60];
    const QUALITIES: [f32; 10] = [0.5, 0.5, 0.5, 0.1, 0.2, 0.3, 0.9, 0.8, 0.7, 0.6];
    for i in 0..10 {
        let road = if i < 3 { "local" } else { "h-road-9" };
        walks.push(Walk::new(ts, road, QUALITIES[i]));
        ts += INTERVALS[i % INTERVALS.len()];
    }

    let on_threshold = heat(&signal(&walks), usize::MAX, &config());
    assert_eq!(on_threshold.state, HeatState::Warm);
    assert_eq!(on_threshold.confidence, 0.0);

    // One arrival fewer on the default label: the fraction is 0.2, the
    // margin is a third of the threshold, and the confidence rises.
    walks[2].road = "h-road-9".to_string();
    let past_threshold = heat(&signal(&walks), usize::MAX, &config());
    assert_eq!(past_threshold.state, HeatState::Warm);
    assert!(past_threshold.confidence > 0.0);
    assert!(past_threshold.confidence <= 1.0);
}
