//! Atomic Rhythm Core library.
//!
//! Provides the chemical element database, SMILES molecule parser,
//! Euclidean Bjorklund rhythm generator, and MPE expression calculators.

pub mod chem;

pub use chem::{
    find_preset_by_id, find_preset_by_name, get_canonical_presets, get_element_by_z,
    get_element_info, parse_smiles, ElementInfo, Molecule, ParsedAtom, PresetEntry,
};
