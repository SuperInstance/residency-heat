//! **residency-heat** — the residency heat, as a library.
//!
//! A residency heat is a **temperature sense** over one substrate's activity
//! trace. It answers a single question — *how alive is this?* — and answers
//! it as a reading, never as a verdict:
//!
//! - **[\`HeatState\`]** — \`Warm\`, \`Cooling\` or \`Cold\`.
//! - **[\`HeatReading\`]** — the state, a confidence, and whether a novel
//!   label arrived against flat sediment.
//!
//! The mechanism was written for OpenShell's rooms (RFC 0004, *The Room Grows
//! a Mask*) and **extracted** here with the activity signal injected by the
//! caller: the classification core knows about a *signal*, never about rooms,
//! walks, costumes or timeouts. See the [`substrates`] module for the two
//! substrates the crate ships adapters for.
//!
//! # What this crate IS
//!
//! - A **pure, deterministic** function over a slice of observations and a
//!   window: [`heat\`].
//! - A **hand-tuned threshold ladder**, named and overridable, not magic
//!   numbers in the middle of a function.
//! - The **cold-cell anomaly**: a novel label against a sustained-cold
//!   prefix, held *without verdict*.
//!
//! # What this crate IS NOT
//!
//! - **Not a metric of productivity.** The RFC is explicit: heat is a
//!   temperature *sense*. A cold reading is not a judgement of worth.
//! - **Not a scheduler.** There is no eviction policy here, no budget, no
//!   LRU rule. A caller decides what a reading *means*.
//! - **Not \`heat-spectral\`.** That crate is graph heat diffusion (Laplacian,
//!   heat kernel, Fiedler value) and keeps its own job. This one is a
//!   residency priority. Same word, different mechanism.
//! - **Not a persistence layer.** There is no log, no chain, no serde here.
//!   Those belong to the substrate that owns the trace.
//!
//! # Example
//!
//! ```
//! use residency_heat::{heat, HeatConfig, Observation};
//!
//! let config = HeatConfig::with_default_label("local");
//! let observations = vec![
//!     Observation::new("local", 0.50, Some(60)).unwrap(),
//!     Observation::new("h-road-0", 0.20, Some(30)).unwrap(),
//!     Observation::new("h-road-2", 0.95, Some(90)).unwrap(),
//! ];
//!
//! // One arrival on the default label out of three, a quality spread, and
//! // a rhythm too short to judge: the room is neither warm nor cold.
//! let reading = heat(&observations, 8, &config);
//! assert_eq!(reading.state.label(), "cooling");
//! assert!(!reading.novel_label_detected);
//! ```
//!
//! # Provenance
//!
//! The classification core is **extracted** from
//! [`SuperInstance/OpenConstruct\`](https://github.com/SuperInstance/OpenConstruct)
//! (`crates/openshell-construct/src/residency.rs`, Apache-2.0, (c) 2025-2026
//! NVIDIA CORPORATION). The behaviour is unchanged; the vocabulary is
//! generalized and the thresholds are now named and overridable. See the
//! `NOTICE` file.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod config;
mod heat;
mod signal;

pub mod substrates;

pub use config::{HeatConfig, HeatThresholds};
pub use heat::{heat, HeatReading, HeatState};
pub use signal::{Observation, SignalError};
