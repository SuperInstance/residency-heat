//! The original implementation's fixtures, ported to the extracted crate.
//!
//! Every test here exists in `OpenConstruct`'s
//! `crates/openshell-construct/src/residency.rs` and asserts the same thing.
//! The extracted crate must read the same rooms the same way.

mod common;

use common::{cold_walks, config, cooling_walks, signal, warm_walks};
use residency_heat::{heat, HeatState};

#[test]
fn warm_room_reads_warm() {
    let walks = warm_walks();
    let reading = heat(&signal(&walks), usize::MAX, &config());
    assert_eq!(reading.state, HeatState::Warm);
    assert!(!reading.novel_label_detected);
}

#[test]
fn cooling_room_reads_cooling() {
    let walks = cooling_walks();
    let reading = heat(&signal(&walks), usize::MAX, &config());
    assert_eq!(reading.state, HeatState::Cooling);
    assert!(!reading.novel_label_detected);
}

#[test]
fn cold_room_reads_cold() {
    let walks = cold_walks();
    let reading = heat(&signal(&walks), usize::MAX, &config());
    assert_eq!(reading.state, HeatState::Cold);
    assert!(!reading.novel_label_detected);
}

#[test]
fn cold_cell_anomaly_holds_without_verdict() {
    // Sustained cold, then the 06:11 write: one novel road with a spike.
    let mut walks = cold_walks();
    let last_ts = walks.last().expect("cold fixture is not empty").ts + 60;
    walks.push(residency_heat::substrates::room_walks::Walk::new(
        last_ts, "h-road-9", 0.95,
    ));

    // The prefix alone reads cold.
    let prefix_reading = heat(&signal(&walks[..8]), usize::MAX, &config());
    assert_eq!(prefix_reading.state, HeatState::Cold);

    // The full window must NOT warm — hold without verdict, signal the keeper.
    let reading = heat(&signal(&walks), usize::MAX, &config());
    assert_eq!(reading.state, HeatState::Cold);
    assert!(reading.novel_label_detected);
}

#[test]
fn known_road_spike_is_not_the_anomaly() {
    // Same spike, but by a road already walked: informative, not novel.
    let mut walks = cold_walks();
    walks[0] = residency_heat::substrates::room_walks::Walk::new(0, "h-road-9", 0.50);
    let last_ts = walks.last().expect("cold fixture is not empty").ts + 60;
    walks.push(residency_heat::substrates::room_walks::Walk::new(
        last_ts, "h-road-9", 0.95,
    ));

    let reading = heat(&signal(&walks), usize::MAX, &config());
    assert!(!reading.novel_label_detected);
}

#[test]
fn empty_window_reads_cold() {
    assert_eq!(heat(&[], usize::MAX, &config()).state, HeatState::Cold);
    assert_eq!(
        heat(&signal(&cold_walks()), 0, &config()).state,
        HeatState::Cold
    );
    assert!(!heat(&signal(&cold_walks()), 0, &config()).novel_label_detected);
}

#[test]
fn window_reads_only_the_recent_tail() {
    // Cold sediment, then a warm tail: a small window sees only the tail.
    let mut walks = cold_walks();
    walks.extend(warm_walks());
    let reading = heat(&signal(&walks), 8, &config());
    assert_eq!(reading.state, HeatState::Warm);
}
