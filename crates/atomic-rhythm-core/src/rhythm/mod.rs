//! Rhythm generation, Euclidean sequencing, and molecular pattern IR.

pub mod euclid;
pub mod pattern;

pub use euclid::generate_euclidean;
pub use pattern::{
    calculate_duration_ticks, calculate_electronegativity_scale, generate_molecular_rhythm,
    quantize_to_scale, RhythmHit, RhythmSequence, DEFAULT_SCALE_NOTES,
};
