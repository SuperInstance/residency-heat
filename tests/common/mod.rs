//! Shared fixtures.
//!
//! The walk fixtures are **ported verbatim** from OpenConstruct's
//! `crates/openshell-construct/src/residency.rs` test module, so the
//! extracted crate is measured against the same synthetic rooms the original
//! was measured against.

#![allow(dead_code)]

use residency_heat::substrates::room_walks::{self, Walk};
use residency_heat::{HeatConfig, Observation};

/// The configuration the room substrate reads with: the local road is the
/// default label, exactly as in the original (`LOCAL_ROAD = "local"`).
pub fn config() -> HeatConfig {
    HeatConfig::with_default_label(room_walks::DEFAULT_ROAD)
}

// The walk fixtures, ported from the original implementation.

/// Warm: varied roads, swinging link quality, writes against need.
pub fn warm_walks() -> Vec<Walk> {
    let roads = ["h-road-0", "north", "h-road-2", "rim"];
    let lqs = [0.20, 0.55, 0.90, 0.35, 0.75, 0.45, 0.95, 0.60];
    let gaps = [30_u64, 90, 15, 120, 45, 75, 10];
    let mut ts = 1_000_u64;
    let mut walks = Vec::new();
    for i in 0..8 {
        walks.push(Walk::new(ts, roads[i % roads.len()], lqs[i]));
        ts += gaps[i % gaps.len()];
    }
    walks
}

/// Cooling: roads defaulted to local, link quality flatlining but not dead.
pub fn cooling_walks() -> Vec<Walk> {
    let lqs = [0.50, 0.52, 0.48, 0.51, 0.49, 0.52, 0.48, 0.50];
    lqs.iter()
        .enumerate()
        .map(|(i, lq)| Walk::new(u64::try_from(i).expect("index fits u64") * 70, "local", *lq))
        .collect()
}

/// Cold: flatline, commission standing, one write a minute.
pub fn cold_walks() -> Vec<Walk> {
    (0..8_u64)
        .map(|i| Walk::new(i * 60, "local", 0.50))
        .collect()
}

/// The same walks, as the signal the core reads.
pub fn signal(walks: &[Walk]) -> Vec<Observation> {
    room_walks::signal(walks)
}
