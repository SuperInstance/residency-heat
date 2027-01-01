/// The hand-tuned thresholds of residency heat v0.
///
/// These numbers came from RFC 0004 (*The Room Grows a Mask*), where they
/// were "hand-tuned thresholds on walks". They are **kept, not re-derived**:
/// the extraction did not move a single one of them, and the differential
/// test suite proves it against the original implementation.
///
/// They are named, they are documented, and they are overridable at the call
/// site through [`HeatConfig::with_thresholds`]. A substrate with its own
/// physiology (a wardrobe, a fleet of peers) can supply its own; a caller
/// that wants the RFC's numbers asks for [`HeatThresholds::default`], which
/// is exactly what this impl provides.
///
/// # Meaning of each threshold
///
/// The three criteria the state ladder reads:
///
/// | criterion | warm side | cold side |
/// |---|---|---|
/// | quality variance | high — arrivals differ | low — a flatline |
/// | default-label fraction | low — arrivals go elsewhere | high — arrivals default |
/// | cadence CV | high — writes against need | low — a metronome |
///
/// A window is \`Warm\` when *every* judgeable criterion is on the warm
/// side; \`Cold\` when every judgeable criterion is on the cold side;
/// \`Cooling\` when neither holds.
#[derive(Debug, Clone, PartialEq)]
pub struct HeatThresholds {
    /// Quality variance at or below this is a flatline (cold side).
    ///
    /// Origin: \`COLD_LQ_VARIANCE_MAX = 1e-4\` (population variance of link
    /// quality; stdev ≤ 0.01).
    pub cold_quality_variance_max: f64,
    /// Quality variance at or above this means varied arrivals (warm side).
    ///
    /// Origin: \`WARM_LQ_VARIANCE_MIN = 1e-2\` (stdev ≥ 0.1).
    pub warm_quality_variance_min: f64,
    /// Fraction of arrivals on the default label at or above this means
    /// defaulting (cold side).
    ///
    /// Origin: \`COLD_LOCAL_FRACTION_MIN = 0.8\`.
    pub cold_default_fraction_min: f64,
    /// Fraction of arrivals on the default label at or below this means varied
    /// arrivals (warm side).
    ///
    /// Origin: \`WARM_LOCAL_FRACTION_MAX = 0.3\`.
    pub warm_default_fraction_max: f64,
    /// Coefficient of variation of inter-arrival intervals at or below this is
    /// a metronome (cold side).
    ///
    /// Origin: \`COLD_CADENCE_CV_MAX = 0.25\`.
    pub cold_cadence_cv_max: f64,
    /// Coefficient of variation of inter-arrival intervals above this means
    /// writes against need, not on a metronome (warm side).
    ///
    /// Origin: \`WARM_CADENCE_CV_MIN = 0.10\`. The comparison is strict
    /// (\`>\`), as in the original.
    pub warm_cadence_cv_min: f64,
    /// A prefix must hold at least this many observations to count as
    /// sustained cold before the cold-cell anomaly can fire.
    ///
    /// Origin: \`SUSTAINED_COLD_MIN_WALKS = 4\`.
    pub sustained_cold_min_observations: usize,
    /// How many known intervals are needed before the rhythm of a window is
    /// judged at all.
    ///
    /// Origin: \`MIN_GAPS_FOR_CADENCE = 3\`.
    pub min_gaps_for_cadence: usize,
}

impl Default for HeatThresholds {
    /// The RFC 0004 values, verbatim. Hand-tuned, and documented as such.
    fn default() -> Self {
        Self {
            cold_quality_variance_max: 1e-4,
            warm_quality_variance_min: 1e-2,
            cold_default_fraction_min: 0.8,
            warm_default_fraction_max: 0.3,
            cold_cadence_cv_max: 0.25,
            warm_cadence_cv_min: 0.10,
            sustained_cold_min_observations: 4,
            min_gaps_for_cadence: 3,
        }
    }
}

/// How a substrate reads: which label is the default one, and on which
/// thresholds.
///
/// There is deliberately **no** \`Default\` impl: there is no honest
/// universal default label. "The default channel" is a substrate's own word —
/// OpenShell calls it the local road, a wardrobe calls it the pinned
/// costume — so the caller must name it.
#[derive(Debug, Clone, PartialEq)]
pub struct HeatConfig {
    /// The label that means "this stayed home".
    ///
    /// Origin: \`LOCAL_ROAD = "local"\` in the original.
    pub default_label: String,
    /// The threshold ladder.
    pub thresholds: HeatThresholds,
}

impl HeatConfig {
    /// A configuration with the RFC 0004 thresholds and the given default
    /// label.
    pub fn with_default_label(default_label: impl Into<String>) -> Self {
        Self {
            default_label: default_label.into(),
            thresholds: HeatThresholds::default(),
        }
    }

    /// Replace the thresholds with a caller-supplied ladder.
    ///
    /// This is the override seam: a substrate with its own physiology sets
    /// its own numbers here, at the call site, without touching the
    /// mechanism.
    pub fn with_thresholds(mut self, thresholds: HeatThresholds) -> Self {
        self.thresholds = thresholds;
        self
    }
}
