//! The crate's own properties: determinism, totality, and the
//! provenance of the oracle.

use residency_heat::substrates::room_walks::Walk;
use residency_heat::{heat, HeatState, Observation, SignalError};

use sha2::{Digest, Sha256};

/// The upstream file this crate's oracle is vendored from.
const UPSTREAM_REV: &str = "b47ef7966134c80b48bf34b06918ca82b1943d1c";
const UPSTREAM_SHA256: &str = "ee7da81b9a4333130e6697d5bcea9b8f299ac01a6886e9cdaefa1a7a88c643b2";

/// Every source file of the crate.
const SOURCES: &[&str] = &[
    include_str!("../src/lib.rs"),
    include_str!("../src/heat.rs"),
    include_str!("../src/config.rs"),
    include_str!("../src/signal.rs"),
    include_str!("../src/substrates/mod.rs"),
    include_str!("../src/substrates/room_walks.rs"),
    include_str!("../src/substrates/wardrobe.rs"),
];

fn config() -> residency_heat::HeatConfig {
    residency_heat::HeatConfig::with_default_label("local")
}

#[test]
fn the_vendored_oracle_is_the_pinned_upstream_file() {
    let bytes = include_bytes!("oracle/residency.rs");
    let hex: String = Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(
        hex, UPSTREAM_SHA256,
        "the vendored oracle no longer matches upstream revision {UPSTREAM_REV}"
    );
    let text = String::from_utf8_lossy(bytes);
    assert!(text.starts_with("// SPDX-FileCopyrightText:"));
    assert!(text.contains("SPDX-License-Identifier: Apache-2.0"));
    assert_eq!(text.lines().count(), 529);
}

#[test]
fn the_crate_contains_no_unsafe_code() {
    assert!(SOURCES[0].contains("#![forbid(unsafe_code)]"));
    for source in SOURCES {
        for forbidden in [
            "unsafe {",
            "unsafe fn",
            "unsafe impl",
            "unsafe trait",
            "unsafe static",
        ] {
            assert!(
                !source.contains(forbidden),
                "unsafe construct `{forbidden}` found in the crate's sources"
            );
        }
    }
}

#[test]
fn a_reading_is_deterministic() {
    let config = config();
    let observations: Vec<Observation> = vec![
        Observation::new("local", 0.5, Some(60)).expect("finite"),
        Observation::new("h-road-0", 0.2, Some(30)).expect("finite"),
        Observation::new("h-road-2", 0.9, Some(90)).expect("finite"),
        Observation::new("h-road-2", 0.4, Some(15)).expect("finite"),
    ];
    let first = heat(&observations, 4, &config);
    for _ in 0..100 {
        let again = heat(&observations, 4, &config);
        assert_eq!(first.state, again.state);
        assert_eq!(first.confidence.to_bits(), again.confidence.to_bits());
        assert_eq!(first.novel_label_detected, again.novel_label_detected);
    }
}

#[test]
fn untrusted_input_does_not_panic() {
    let config = config();

    // Nothing at all.
    let _ = heat(&[], 0, &config);
    let _ = heat(&[], usize::MAX, &config);

    // One arrival, and a window far larger than the trace.
    let one = vec![Observation::new("local", 0.5, None).expect("finite")];
    let _ = heat(&one, usize::MAX, &config);

    // Non-finite qualities, built by struct literal to bypass the guard.
    for quality in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let observations = vec![
            Observation {
                label: "local".to_string(),
                quality,
                interval: Some(60),
            },
            Observation {
                label: "local".to_string(),
                quality: 0.5,
                interval: Some(60),
            },
            Observation {
                label: "local".to_string(),
                quality: 0.5,
                interval: Some(60),
            },
            Observation {
                label: "local".to_string(),
                quality: 0.5,
                interval: Some(60),
            },
        ];
        let reading = heat(&observations, usize::MAX, &config);
        assert_eq!(reading.state, HeatState::Cooling);
        assert!(reading.confidence.is_finite());
        assert!((0.0..=1.0).contains(&reading.confidence));
    }

    // Hostile labels and intervals.
    let hostile = vec![
        Observation::new("", 0.5, Some(0)).expect("finite"),
        Observation::new("x".repeat(1 << 20), 0.5, Some(u64::MAX)).expect("finite"),
        Observation::new("\u{1F600}\u{0}\u{2028}", 0.5, Some(1)).expect("finite"),
        Observation::new("local", 0.5, Some(0)).expect("finite"),
    ];
    let reading = heat(&hostile, usize::MAX, &config);
    assert!(reading.confidence.is_finite());
    assert!((0.0..=1.0).contains(&reading.confidence));
}

#[test]
fn the_constructor_refuses_a_non_finite_quality() {
    let err = Observation::new("local", f64::NAN, None).expect_err("NaN must be refused");
    // NaN is not equal to itself, so the variant is matched rather than the
    // value compared.
    assert!(matches!(err, SignalError::NonFiniteQuality { .. }));
    assert!(err.to_string().contains("not finite"));
    assert!(Observation::new("local", 0.0, None).is_ok());
    assert!(Observation::new("local", 1.0, None).is_ok());
}

#[test]
fn a_walk_of_a_room_the_caller_owns_is_read_without_a_panic() {
    // A trace of ten thousand arrivals, and every window over it.
    let cfg = config();
    let walks: Vec<Walk> = (0..10_000_u64)
        .map(|i| Walk::new(i * 7, if i % 5 == 0 { "local" } else { "h-road-0" }, 0.5))
        .collect();
    let signal = residency_heat::substrates::room_walks::signal(&walks);
    for window in [0, 1, 2, 3, 4, 5, 99, 1_000, usize::MAX] {
        let reading = heat(&signal, window, &cfg);
        assert!(reading.confidence.is_finite());
        assert!((0.0..=1.0).contains(&reading.confidence));
    }
}

#[test]
fn the_confidence_is_always_bounded() {
    let cfg = config();
    let walks: Vec<Walk> = (0..64_u64)
        .map(|i| {
            Walk::new(
                i * 13,
                if i % 3 == 0 { "local" } else { "h-road-0" },
                0.1 + (i % 11) as f32 * 0.08,
            )
        })
        .collect();
    let signal = residency_heat::substrates::room_walks::signal(&walks);
    for window in 0..=walks.len() {
        let reading = heat(&signal, window, &cfg);
        assert!(
            (0.0..=1.0).contains(&reading.confidence),
            "confidence out of range: {}",
            reading.confidence
        );
    }
}
