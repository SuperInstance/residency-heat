use crate::config::HeatConfig;
use crate::signal::Observation;

/// The temperature a substrate reads.
///
/// The RFC's three words, unchanged: a room — or a wardrobe, or any trace
/// with a rhythm — is warm, cooling or cold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HeatState {
    /// Varied arrivals, high quality variance, writes against need.
    Warm,
    /// Defaulting to one label, quality flatlining, but not yet a metronome.
    Cooling,
    /// Flatline; commission standing; one write a minute, like a gate tread.
    Cold,
}

impl HeatState {
    /// The lowercase heat word, as it appears in keeper-facing details
    /// (\`"warm"\`, \`"cooling"\`, \`"cold"\`).
    pub fn label(&self) -> &'static str {
        match self {
            Self::Warm => "warm",
            Self::Cooling => "cooling",
            Self::Cold => "cold",
        }
    }
}

/// A heat reading — a reading, not a verdict.
///
/// The RFC is explicit that heat is "a temperature *sense*, not a metric of
/// productivity", and that a cold cell's first tick after a novel expensive
/// action "is not an error to suppress — it is the most informative event in
/// the room's life, and the Ensign should hold it without verdict".
///
/// - \`state\` is the temperature.
/// - \`confidence\` is **how decisively** the state was read: the smallest
///   relative margin by which a criterion sat past the threshold that
///   decided the state. It is a self-assessed margin in \`[0.0, 1.0]\` — not
///   a probability, not a score, not a productivity metric. A reading whose
///   window carries no margin evidence (fewer than two observations, or a
///   non-finite quality) reports \`0.0\`.
/// - \`novel_label_detected\` is the **cold-cell anomaly**: a label never
///   seen before, arriving against a sustained-cold prefix. The state stays
///   cold on purpose — the event is held without verdict and surfaced to the
///   keeper.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeatReading {
    /// The heat state.
    pub state: HeatState,
    /// How decisively the state was read, in \`[0.0, 1.0]\`.
    pub confidence: f64,
    /// A novel label arrived against flat sediment (the cold-cell anomaly).
    pub novel_label_detected: bool,
}

/// Read the temperature of a trace.
///
/// \`observations\` is the substrate's activity trace, oldest first;
/// \`window\` is how many of the **most recent** observations are read (all
/// of them if \`window\` exceeds the length; none if \`window == 0\`).
///
/// The function is **pure and deterministic**: the same trace and window
/// always produce the same reading, bit for bit. It never panics, never
/// allocates on the hot path, and never writes anywhere.
///
/// The state ladder, over the window:
///
/// - **Warm** — quality variance ≥ \`warm_quality_variance_min\` AND
///   default-label fraction ≤ \`warm_default_fraction_max\` AND a
///   non-metronomic rhythm (CV > \`warm_cadence_cv_min\`) whenever the
///   rhythm is judgeable (≥ \`min_gaps_for_cadence\` known intervals).
/// - **Cold** — quality variance ≤ \`cold_quality_variance_max\` AND
///   default-label fraction ≥ \`cold_default_fraction_min\` AND a
///   metronomic rhythm (CV ≤ \`cold_cadence_cv_max\`) whenever judgeable.
/// - **Cooling** — everything between the flatline and the flame.
/// - Fewer than two observations in the window read as \`Cold\`: a single
///   arrival is not a residency.
///
/// **Cold-cell anomaly** — if the observations before the last one are
/// sustained cold (≥ \`sustained_cold_min_observations\`) and the last one
/// arrives on a label never seen before in that prefix, and that label is
/// not the default label, the reading is \`Cold\` with
/// \`novel_label_detected\` set. The room must NOT flip to \`Warm\`.
pub fn heat(observations: &[Observation], window: usize, config: &HeatConfig) -> HeatReading {
    let window = windowed(observations, window);

    // A single arrival is not a residency.
    if window.len() < 2 {
        return HeatReading {
            state: HeatState::Cold,
            confidence: 0.0,
            novel_label_detected: false,
        };
    }

    // The cold-cell anomaly: a novel label against flat sediment.
    if let Some(reading) = cold_cell_anomaly(window, config) {
        return reading;
    }

    let criteria = Criteria::measure(window, config);
    let state = if criteria.warm_satisfied() {
        HeatState::Warm
    } else if criteria.cold_satisfied() {
        HeatState::Cold
    } else {
        HeatState::Cooling
    };

    HeatReading {
        state,
        confidence: criteria.confidence(state),
        novel_label_detected: false,
    }
}

/// The most recent \`window\` observations (all of them if \`window\`
/// exceeds the length; none if \`window == 0\`).
fn windowed(observations: &[Observation], window: usize) -> &[Observation] {
    if window == 0 {
        &[]
    } else {
        &observations[observations.len().saturating_sub(window)..]
    }
}

/// The cold-cell anomaly: the last observation of the window arrives on a
/// label never seen in a sustained-cold prefix.
///
/// Returns the held reading, or \`None\` when the anomaly does not fire.
fn cold_cell_anomaly(window: &[Observation], config: &HeatConfig) -> Option<HeatReading> {
    let min_sustained = config.thresholds.sustained_cold_min_observations;
    if window.len() <= min_sustained {
        return None;
    }

    let (prefix, tail) = window.split_at(window.len() - 1);
    let last = &tail[0];

    let criteria = Criteria::measure(prefix, config);
    if !criteria.cold_satisfied() {
        return None;
    }
    if last.label == config.default_label {
        return None;
    }
    if prefix.iter().any(|o| o.label == last.label) {
        return None;
    }

    Some(HeatReading {
        state: HeatState::Cold,
        confidence: criteria.confidence(HeatState::Cold),
        novel_label_detected: true,
    })
}

/// One criterion's standing on the warm side and on the cold side.
///
/// Positive means the criterion is on that side; negative means it falls
/// short of it. \`None\` for a criterion that cannot be judged at all (a
/// window too short to have a rhythm).
#[derive(Debug, Clone, Copy)]
struct Sided {
    warm: f64,
    cold: f64,
}

/// The three criteria the ladder reads, each measured once.
#[derive(Debug, Clone, Copy)]
struct Criteria {
    /// Variance of the quality of the window's observations.
    variance: Option<Sided>,
    /// Fraction of the window's observations on the default label.
    fraction: Sided,
    /// Coefficient of variation of the inter-observation intervals.
    cadence: Option<Sided>,
}

impl Criteria {
    /// Measure all three criteria over a window.
    fn measure(window: &[Observation], config: &HeatConfig) -> Self {
        let t = &config.thresholds;
        let n = window.len() as f64;

        // Default-label fraction.
        let default_count = window
            .iter()
            .filter(|o| o.label == config.default_label)
            .count();
        let fraction = default_count as f64 / n;
        let fraction = Sided {
            warm: margin_below(
                fraction,
                t.warm_default_fraction_max,
                t.warm_default_fraction_max,
            ),
            cold: margin_above(
                fraction,
                t.cold_default_fraction_min,
                1.0 - t.cold_default_fraction_min,
            ),
        };

        // Quality variance.
        let variance = quality_variance(window).map(|var| Sided {
            warm: margin_above(
                var,
                t.warm_quality_variance_min,
                t.warm_quality_variance_min,
            ),
            cold: margin_below(
                var,
                t.cold_quality_variance_max,
                t.cold_quality_variance_max,
            ),
        });

        // Rhythm of the arrivals.
        let cadence = cadence_cv(window, t.min_gaps_for_cadence).map(|cv| Sided {
            warm: margin_above(cv, t.warm_cadence_cv_min, t.warm_cadence_cv_min),
            cold: margin_below(cv, t.cold_cadence_cv_max, t.cold_cadence_cv_max),
        });

        Self {
            variance,
            fraction,
            cadence,
        }
    }

    /// Is every judgeable criterion on the warm side?
    fn warm_satisfied(&self) -> bool {
        self.variance.is_none_or(|s| s.warm >= 0.0)
            && self.fraction.warm >= 0.0
            // The rhythm comparison is strict (CV > threshold), as in the
            // original implementation.
            && self.cadence.is_none_or(|s| s.warm > 0.0)
    }

    /// Is every judgeable criterion on the cold side?
    fn cold_satisfied(&self) -> bool {
        self.variance.is_none_or(|s| s.cold >= 0.0)
            && self.fraction.cold >= 0.0
            && self.cadence.is_none_or(|s| s.cold >= 0.0)
    }

    /// The smallest warm-side margin over the judgeable criteria.
    fn warm_margin_min(&self) -> f64 {
        let mut margins = Vec::with_capacity(3);
        if let Some(s) = self.variance {
            margins.push(s.warm);
        }
        margins.push(self.fraction.warm);
        if let Some(s) = self.cadence {
            margins.push(s.warm);
        }
        min_all(&margins)
    }

    /// The smallest cold-side margin over the judgeable criteria.
    fn cold_margin_min(&self) -> f64 {
        let mut margins = Vec::with_capacity(3);
        if let Some(s) = self.variance {
            margins.push(s.cold);
        }
        margins.push(self.fraction.cold);
        if let Some(s) = self.cadence {
            margins.push(s.cold);
        }
        min_all(&margins)
    }

    /// How decisively the state was read.
    ///
    /// - **Warm / Cold** — the smallest margin past the threshold that
    ///   decided the state. Zero when a criterion sits exactly on its
    ///   threshold.
    /// - **Cooling** — how far the binding criterion falls short of warm
    ///   *and* of cold. A reading that is a hair away from either state
    ///   reports a low confidence, because it is not committed to cooling.
    fn confidence(&self, state: HeatState) -> f64 {
        let raw = match state {
            HeatState::Warm => self.warm_margin_min(),
            HeatState::Cold => self.cold_margin_min(),
            HeatState::Cooling => {
                let to_warm = -self.warm_margin_min();
                let to_cold = -self.cold_margin_min();
                to_warm.min(to_cold)
            }
        };
        if raw.is_finite() {
            raw.clamp(0.0, 1.0)
        } else {
            // No margin evidence (a non-finite quality, say). Not a panic,
            // not a guess: no confidence.
            0.0
        }
    }
}

/// Population variance of the window's qualities.
///
/// The arithmetic is deliberately identical to the original implementation's:
/// same fold order, same mean, same divisor. A NaN or infinite quality
/// propagates exactly as it does there — the criterion then fails on both
/// sides and the reading falls to \`Cooling\`.
fn quality_variance(window: &[Observation]) -> Option<f64> {
    if window.is_empty() {
        return None;
    }
    let n = window.len() as f64;

    let mut sum = 0.0_f64;
    for o in window {
        sum += o.quality;
    }
    let mean = sum / n;

    let mut acc = 0.0_f64;
    for o in window {
        let d = o.quality - mean;
        acc += d * d;
    }
    Some(acc / n)
}

/// Coefficient of variation of the inter-observation intervals.
///
/// The interval of an observation is the time since the *previous* one, so
/// the rhythm of a window is measured from the second observation onward.
/// Unknown intervals are dropped from the sample rather than guessed, and a
/// window with too few known intervals has no judgeable rhythm.
fn cadence_cv(window: &[Observation], min_gaps: usize) -> Option<f64> {
    let mut gaps: Vec<f64> = Vec::with_capacity(window.len());
    for pair in window.windows(2) {
        if let Some(gap) = pair[1].interval {
            gaps.push(gap as f64);
        }
    }
    if gaps.len() < min_gaps {
        return None;
    }

    let m = gaps.len() as f64;
    let mut sum = 0.0_f64;
    for g in &gaps {
        sum += g;
    }
    let mean = sum / m;
    if mean == 0.0 {
        // Every interval is zero: a perfectly metronomic trace.
        return Some(0.0);
    }

    let mut acc = 0.0_f64;
    for g in &gaps {
        let d = g - mean;
        acc += d * d;
    }
    let var = acc / m;
    Some(var.sqrt() / mean)
}

/// Margin above a threshold, normalized by \`scale\`.
///
/// Positive means the value is above the threshold. The scale is the
/// distance from the threshold to the metric's natural ceiling (for a
/// bounded fraction) or to the threshold itself (for a metric that grows
/// without bound).
fn margin_above(value: f64, threshold: f64, scale: f64) -> f64 {
    if scale > 0.0 {
        ((value - threshold) / scale).clamp(-1.0, 1.0)
    } else {
        // A zero-width band: only the direction matters.
        if value > threshold {
            1.0
        } else if value < threshold {
            -1.0
        } else {
            0.0
        }
    }
}

/// Margin below a threshold, normalized by \`scale\`.
///
/// Positive means the value is below the threshold. The scale is the
/// distance from the threshold to the metric's natural floor (zero).
fn margin_below(value: f64, threshold: f64, scale: f64) -> f64 {
    if scale > 0.0 {
        ((threshold - value) / scale).clamp(-1.0, 1.0)
    } else {
        if value < threshold {
            1.0
        } else if value > threshold {
            -1.0
        } else {
            0.0
        }
    }
}

/// The smallest of a set of margins, propagating NaN.
///
/// \`f64::min\` ignores NaN, which would let a poisoned criterion vanish
/// from the margin instead of poisoning it.
fn min_all(values: &[f64]) -> f64 {
    let mut acc = f64::INFINITY;
    for v in values {
        if v.is_nan() {
            return f64::NAN;
        }
        acc = acc.min(*v);
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obs(label: &str, quality: f64, interval: Option<u64>) -> Observation {
        Observation {
            label: label.to_string(),
            quality,
            interval,
        }
    }

    #[test]
    fn window_takes_the_tail() {
        let obs = vec![
            obs("a", 0.0, None),
            obs("b", 0.0, None),
            obs("c", 0.0, None),
        ];
        assert_eq!(windowed(&obs, 0).len(), 0);
        assert_eq!(windowed(&obs, 2).len(), 2);
        assert_eq!(windowed(&obs, 99).len(), 3);
        assert_eq!(windowed(&obs, 2)[0].label, "b");
    }

    #[test]
    fn min_all_propagates_nan() {
        assert!(min_all(&[0.5, f64::NAN]).is_nan());
        assert_eq!(min_all(&[0.5, 0.25]), 0.25);
    }

    #[test]
    fn margins_are_signed_and_bounded() {
        assert_eq!(margin_above(2.0, 1.0, 1.0), 1.0);
        assert_eq!(margin_above(0.5, 1.0, 1.0), -0.5);
        assert_eq!(margin_below(0.0, 1.0, 1.0), 1.0);
        assert_eq!(margin_below(2.0, 1.0, 1.0), -1.0);
    }
}
