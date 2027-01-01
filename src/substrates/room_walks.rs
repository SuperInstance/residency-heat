//! The OpenShell room substrate: arrival telemetry (`walks/2`).
//!
//! A room records one line per arrival: `{ts, road, link_quality, arrival_meta}`.
//! The recorder has no semantics; the heat reads the arrivals.
//!
//! # Mapping
//!
//! | walk field | observation field | why |
//! |---|---|---|
//! | `road` | `label` | which channel the arrival came by; the default label is [`DEFAULT_ROAD`] |
//! | `link_quality` | `quality` | how good the arrival was; the core only measures how much it moves |
//! | `ts` | `interval` | the time since the previous arrival; the core measures the rhythm |
//!
//! The hash chain, the `walks/2` file format and the serde plumbing are
//! **not** here. They belong to the room that owns the trace.

use crate::signal::Observation;

/// The default road — arrivals that never left the room's own lane.
pub const DEFAULT_ROAD: &str = "local";

/// One arrival at a room. The serde-free mirror of the room's walk record.
#[derive(Debug, Clone, PartialEq)]
pub struct Walk {
    /// Monotonic tick of the arrival.
    pub ts: u64,
    /// The road the arrival came by (e.g. `"local"`, `"h-road-0"`).
    pub road: String,
    /// Link quality of the arrival, 0.0–1.0.
    pub link_quality: f32,
}

impl Walk {
    /// A walk record.
    pub fn new(ts: u64, road: impl Into<String>, link_quality: f32) -> Self {
        Self {
            ts,
            road: road.into(),
            link_quality,
        }
    }
}

/// Turn a room's arrivals into the signal the core reads.
///
/// The first arrival has no predecessor, so its interval is unknown
/// (`None`); every later arrival carries the gap since the one before it.
pub fn signal(walks: &[Walk]) -> Vec<Observation> {
    let mut observations = Vec::with_capacity(walks.len());
    for (i, walk) in walks.iter().enumerate() {
        let interval = if i == 0 {
            None
        } else {
            Some(walk.ts.saturating_sub(walks[i - 1].ts))
        };
        observations.push(Observation {
            label: walk.road.clone(),
            quality: f64::from(walk.link_quality),
            interval,
        });
    }
    observations
}
