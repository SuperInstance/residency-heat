use std::error::Error;
use std::fmt;

/// One observation in a substrate's activity trace.
///
/// The classification core never asks what an observation *means*. It asks
/// three questions of a window of them:
///
/// - **label** — which channel did this arrive on? A road, a costume, a
///   task, a peer. The core only counts labels and asks whether one of them
///   is new.
/// - **quality** — how good was this arrival? A continuous score in
///   \`[0.0, 1.0]\` by convention. The core measures how much the quality
///   *moves*; it never reads the absolute value.
/// - **interval** — how long since the previous observation? The core
///   measures the *rhythm* of arrivals. \`None\` means "unknown", and an
///   unknown interval is dropped from the rhythm sample rather than guessed.
///
/// Both shipped substrates ([\`crate::substrates::room_walks\`] and
/// [`crate::substrates::wardrobe\`]) produce exactly this shape.
#[derive(Debug, Clone, PartialEq)]
pub struct Observation {
    /// The channel this observation arrived on.
    pub label: String,
    /// The quality of this arrival. Conventionally in \`[0.0, 1.0]\`.
    pub quality: f64,
    /// Seconds elapsed since the previous observation in the same trace.
    /// \`None\` when the interval is unknown (typically the first
    /// observation of a trace).
    pub interval: Option<u64>,
}

impl Observation {
    /// Build an observation, rejecting a non-finite quality.
    ///
    /// # Errors
    ///
    /// Returns [`SignalError::NonFiniteQuality\`] if \`quality\` is NaN or
    /// infinite. A non-finite quality would poison every mean and variance
    /// downstream, so the trace is refused at the door.
    ///
    /// The fields are public, so an observation built by struct literal can
    /// still carry a non-finite quality. The classifier handles that: it
    /// treats the quality criterion as *not judgeable* rather than reading
    /// NaN. See [`crate::heat\`].
    pub fn new(
        label: impl Into<String>,
        quality: f64,
        interval: Option<u64>,
    ) -> Result<Self, SignalError> {
        if !quality.is_finite() {
            return Err(SignalError::NonFiniteQuality { value: quality });
        }
        Ok(Self {
            label: label.into(),
            quality,
            interval,
        })
    }
}

/// Why an observation could not be built.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SignalError {
    /// The quality was NaN or infinite.
    NonFiniteQuality {
        /// The offending value.
        value: f64,
    },
}

impl fmt::Display for SignalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonFiniteQuality { value } => {
                write!(f, "observation quality {value} is not finite")
            }
        }
    }
}

impl Error for SignalError {}
