//! The wardrobe substrate: costume residency.
//!
//! A wardrobe records one event per costume use: which costume, when, and
//! how well it fitted the occasion. The heat reads the *trace*, the same way
//! it reads a room's arrivals.
//!
//! # Mapping
//!
//! | wardrobe fact | observation field | why |
//! |---|---|---|
//! | which costume | `label` | the default label is the **pinned** costume — the one the wardrobe falls back to |
//! | when it was used | `interval` | recency, and the rhythm the wardrobe is kept at |
//! | how well it fitted | `quality` | the core measures how much the fit *moves*, never the fit itself |
//!
//! **Budget pressure is not a field, on purpose.** The RFC's rule is that
//! "subtext is observed, not declared": a wardrobe under pressure shows up as
//! a *metronomic* rhythm (the same costume, the same interval, again), and
//! the core reads that as what it is — a cold rhythm. A caller that wants
//! pressure to move the reading more sharply can supply its own thresholds
//! through [`HeatConfig::with_thresholds`](crate::HeatConfig::with_thresholds);
//! it cannot declare the pressure itself.

use crate::signal::Observation;

/// One use of a costume.
#[derive(Debug, Clone, PartialEq)]
pub struct CostumeUse {
    /// Which costume was used.
    pub costume: String,
    /// Seconds since the wardrobe's epoch.
    pub at: u64,
    /// How well the costume fitted the occasion, 0.0–1.0 by convention.
    pub quality: f64,
}

impl CostumeUse {
    /// A costume use.
    pub fn new(costume: impl Into<String>, at: u64, quality: f64) -> Self {
        Self {
            costume: costume.into(),
            at,
            quality,
        }
    }
}

/// Turn a wardrobe's costume uses into the signal the core reads.
///
/// The first use has no predecessor, so its interval is unknown (`None`);
/// every later use carries the gap since the one before it.
pub fn signal(uses: &[CostumeUse]) -> Vec<Observation> {
    let mut observations = Vec::with_capacity(uses.len());
    for (i, use_) in uses.iter().enumerate() {
        let interval = if i == 0 {
            None
        } else {
            Some(use_.at.saturating_sub(uses[i - 1].at))
        };
        observations.push(Observation {
            label: use_.costume.clone(),
            quality: use_.quality,
            interval,
        });
    }
    observations
}
