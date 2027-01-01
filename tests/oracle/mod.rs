//! THE ORACLE — OpenConstruct's original residency implementation.
//!
//! `residency.rs` in this directory is a **byte-for-byte copy** of
//! `crates/openshell-construct/src/residency.rs` at
//! [`SuperInstance/OpenConstruct`](https://github.com/SuperInstance/OpenConstruct)
//! revision `b47ef7966134c80b48bf34b06918ca82b1943d1c`:
//!
//! - sha256 `ee7da81b9a4333130e6697d5bcea9b8f299ac01a6886e9cdaefa1a7a88c643b2`
//! - 529 lines
//!
//! It is vendored rather than depended on because **cargo forbids a single
//! dependency from naming both `git` and `path`**, and the upstream package
//! lives in a subdirectory of a workspace repository. A path dependency would
//! also make this repository unbuildable for anyone who has not cloned
//! OpenConstruct next to it; a git dependency cannot name a package that is
//! not at the root of its repository.
//!
//! Vendoring is only worth anything if the copy is *provably* upstream, so it
//! is:
//!
//! - checked by a test in this repository
//!   ([`the_vendored_oracle_is_the_pinned_upstream_file`]), and
//! - re-downloaded from upstream at the pinned revision and diffed
//!   byte-for-byte by the `oracle-is-upstream` CI job.
//!
//! The file is upstream's, unchanged: Apache-2.0, (c) 2025-2026 NVIDIA
//! CORPORATION. See the repository `NOTICE` file. Its own `#[cfg(test)]`
//! module runs here too, so upstream's own tests run inside this suite.

// Upstream's code, not ours: it is held to upstream's standards, not to
// this repository's lint set.
#![allow(clippy::all, clippy::pedantic, clippy::nursery)]
// Upstream's public surface is re-exported whole, and upstream's own module
// carries items this repository does not use. Neither is a defect here.
#![allow(dead_code, unused_imports)]

#[path = "residency.rs"]
pub mod residency;

// Only the public items of the upstream module are re-exported: upstream's
// own crate-private helpers (`windowed`, `novel_road_against_cold`) are
// deliberately not part of the comparison surface.
pub use residency::{heat, HeatReading, HeatState, WalkLog, WalkRecord, GENESIS_CHAIN};
