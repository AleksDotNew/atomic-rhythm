//! Atomic Rhythm Core library.
//!
//! Provides the chemical element database, SMILES molecule parser,
//! Euclidean Bjorklund rhythm generator, MPE expression calculators,
//! and SMF 1.0 MIDI file generation.

pub mod chem;
pub mod midi;
pub mod mpe;
pub mod rhythm;

pub use chem::{
    find_preset_by_id, find_preset_by_name, get_canonical_presets, get_element_by_z,
    get_element_info, parse_smiles, ElementInfo, Molecule, ParsedAtom, PresetEntry,
};
pub use midi::{
    build_standard_midi_file, build_standard_midi_file_with_excitation, encode_vlq, TICKS_PER_16TH,
    TICKS_PER_BAR, TICKS_PER_QUARTER,
};
pub use mpe::{compute_mpe, to_midi_byte, MpeValues};
pub use rhythm::{
    calculate_duration_ticks, calculate_electronegativity_scale, generate_euclidean,
    generate_molecular_rhythm, quantize_to_scale, RhythmHit, RhythmSequence, DEFAULT_SCALE_NOTES,
};
