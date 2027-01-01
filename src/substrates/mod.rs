//! The substrates this crate has been asked to serve.
//!
//! The classification core knows nothing about rooms or wardrobes. It reads
//! an [`Observation`](crate::Observation). Each module here is an **adapter**:
//! it turns one substrate's trace into the signal the core reads, and it
//! documents the mapping.
//!
//! | module | substrate | trace | default label |
//! |---|---|---|---|
//! | [`room_walks`] | an OpenShell room's arrival telemetry | `walks/2` lines | the local road |
//! | [`wardrobe`] | a wardrobe's costume residency | costume uses | the pinned costume |
//!
//! **Policy stays with the caller.** These adapters build a signal and
//! nothing else. Which reading means "evict this first", what a budget
//! pressure is worth, how a reading reaches a keeper — that belongs to the
//! substrate's owner, not to this crate.

pub mod room_walks;
pub mod wardrobe;
