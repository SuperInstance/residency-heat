//! Differential test: the extracted crate against the original.
//!
//! The oracle is OpenConstruct's own `residency.rs`, vendored byte-for-byte
//! (see [`oracle`]). This file asserts that the extracted crate reads every
//! trace **exactly** as the original does — same state, same anomaly flag —
//! across the original's own fixtures, across every window length, and
//! across a large generated sweep of random traces.
//!
//! A test that only checked the extracted code against itself would prove
//! nothing. This one does not.

mod common;
mod oracle;

use common::{cold_walks, config, cooling_walks, signal, warm_walks};
use oracle::WalkRecord;
use residency_heat::substrates::room_walks::Walk;
use residency_heat::{heat, HeatState};

/// Build the oracle's own record type from the shared fixture.
fn oracle_walks(walks: &[Walk]) -> Vec<WalkRecord> {
    walks
        .iter()
        .map(|w| WalkRecord {
            ts: w.ts,
            road: w.road.clone(),
            link_quality: w.link_quality,
            arrival_meta: None,
        })
        .collect()
}

/// Compare one trace at one window length, extracted crate against oracle.
fn assert_agrees(walks: &[Walk], window: usize) -> (HeatState, bool) {
    let mine = heat(&signal(walks), window, &config());
    let theirs = oracle::heat(&oracle_walks(walks), window);

    assert_eq!(
        mine.state.label(),
        theirs.state.label(),
        "state disagrees at window {window} on {walks:?}"
    );
    assert_eq!(
        mine.novel_label_detected, theirs.novel_road_detected,
        "anomaly flag disagrees at window {window} on {walks:?}"
    );
    (mine.state, mine.novel_label_detected)
}

#[test]
fn the_ported_fixtures_agree_with_the_oracle() {
    let mut fixtures: Vec<Vec<Walk>> =
        vec![warm_walks(), cooling_walks(), cold_walks(), Vec::new()];

    // Sustained cold, then a novel road: the cold-cell anomaly.
    let mut anomaly = cold_walks();
    let last_ts = anomaly.last().expect("cold fixture is not empty").ts + 60;
    anomaly.push(Walk::new(last_ts, "h-road-9", 0.95));
    fixtures.push(anomaly);

    // The same spike by a road already walked.
    let mut known = cold_walks();
    known[0] = Walk::new(0, "h-road-9", 0.50);
    let last_ts = known.last().expect("cold fixture is not empty").ts + 60;
    known.push(Walk::new(last_ts, "h-road-9", 0.95));
    fixtures.push(known);

    for fixture in &fixtures {
        for window in 0..=(fixture.len() + 2) {
            assert_agrees(fixture, window);
        }
        assert_agrees(fixture, usize::MAX);
    }
}

#[test]
fn a_non_finite_quality_agrees_with_the_oracle() {
    // The oracle propagates a NaN link quality into the variance and reads
    // the room as Cooling; the extracted crate must do the same.
    let mut walks = cold_walks();
    walks[3].link_quality = f32::NAN;
    for window in 0..=(walks.len() + 2) {
        assert_agrees(&walks, window);
    }
}

#[test]
fn a_generated_sweep_agrees_with_the_oracle() {
    // 4,000 generated traces, each read at every window length.
    let mut rng = Lcg(0x5eed_1234_9abc_def0);
    let mut states = [0usize; 3];
    let mut anomalies = 0usize;
    let mut comparisons = 0usize;

    for _ in 0..4_000 {
        let walks = generate_trace(&mut rng);
        for window in 0..=(walks.len() + 2) {
            let (state, anomaly) = assert_agrees(&walks, window);
            comparisons += 1;
            match state {
                HeatState::Warm => states[0] += 1,
                HeatState::Cooling => states[1] += 1,
                HeatState::Cold => states[2] += 1,
            }
            if anomaly {
                anomalies += 1;
            }
        }
    }

    // The sweep must not be vacuous: it has to have exercised every state
    // and the anomaly, or "the two agree" would be a statement about one
    // state only.
    assert!(
        comparisons > 10_000,
        "the sweep was too small: {comparisons}"
    );
    assert!(states[0] > 0, "the sweep never produced a warm reading");
    assert!(states[1] > 0, "the sweep never produced a cooling reading");
    assert!(states[2] > 0, "the sweep never produced a cold reading");
    assert!(
        anomalies > 0,
        "the sweep never produced the cold-cell anomaly"
    );
}

/// A tiny deterministic generator (no dev-dependency, no entropy).
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        // xorshift64*, so the sequence is reproducible everywhere.
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// Generate one random room trace.
///
/// The generator mixes three kinds of room so that the sweep actually
/// exercises every state and the anomaly: a **cold** room (one road, one
/// quality, one interval — sometimes with a novel road arriving at the
/// end), a **warm** room (varied roads, swinging quality, irregular
/// rhythm), and a **random** room. The ingredient lists are deliberately
/// coarse so that the generated traces land on the threshold boundaries
/// often, which is where an extraction usually breaks.
fn generate_trace(rng: &mut Lcg) -> Vec<Walk> {
    const ROADS: [&str; 6] = ["local", "local", "local", "local", "h-road-0", "north"];
    const QUALITIES: [f32; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];
    const GAPS: [u64; 6] = [0, 10, 30, 60, 60, 120];

    let len = rng.below(13) as usize;
    let mode = rng.below(10);
    let mut ts = rng.below(1000);
    let mut walks = Vec::with_capacity(len + 1);

    if mode < 4 {
        // A cold room: one road, one quality, one interval. Sometimes a
        // novel road arrives at the end — the cold-cell anomaly.
        let quality = QUALITIES[rng.below(QUALITIES.len() as u64) as usize];
        let gap = GAPS[rng.below(GAPS.len() as u64) as usize];
        for _ in 0..len {
            walks.push(Walk::new(ts, "local", quality));
            ts += gap;
        }
        if len >= 5 && rng.below(2) == 0 {
            walks.push(Walk::new(ts, "h-road-9", 0.95));
        }
        return walks;
    }

    if mode < 7 {
        // A warm room: varied roads, swinging quality, writes against need.
        let roads = ["h-road-0", "north", "h-road-2", "rim"];
        let qualities = [0.20, 0.55, 0.90, 0.35, 0.75, 0.45, 0.95, 0.60];
        let gaps = [30_u64, 90, 15, 120, 45, 75, 10];
        for i in 0..len {
            walks.push(Walk::new(
                ts,
                roads[i % roads.len()],
                qualities[i % qualities.len()],
            ));
            ts += gaps[i % gaps.len()];
        }
        return walks;
    }

    // A random room.
    for _ in 0..len {
        let road = ROADS[rng.below(ROADS.len() as u64) as usize];
        let quality = QUALITIES[rng.below(QUALITIES.len() as u64) as usize];
        walks.push(Walk::new(ts, road, quality));
        ts += GAPS[rng.below(GAPS.len() as u64) as usize];
    }
    walks
}
