//! Atomic Rhythm Core library.
//!
//! Provides the chemical element database, SMILES molecule parser,
//! Euclidean Bjorklund rhythm generator, and MPE expression calculators.

pub mod chem;
pub mod rhythm;

pub use chem::{
    find_preset_by_id, find_preset_by_name, get_canonical_presets, get_element_by_z,
    get_element_info, parse_smiles, ElementInfo, Molecule, ParsedAtom, PresetEntry,
};
pub use rhythm::{
    calculate_duration_ticks, calculate_electronegativity_scale, generate_euclidean,
    generate_molecular_rhythm, quantize_to_scale, RhythmHit, RhythmSequence, DEFAULT_SCALE_NOTES,
};
