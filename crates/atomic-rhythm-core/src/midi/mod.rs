//! Standard MIDI File (SMF 1.0) generation module.

pub mod builder;

pub use builder::{
    build_standard_midi_file, build_standard_midi_file_with_excitation, encode_vlq, TICKS_PER_16TH,
    TICKS_PER_BAR, TICKS_PER_QUARTER,
};
