//! MIDI Polyphonic Expression (MPE) calculations for molecular rhythm hits.
//!
//! Maps atomic physical properties (mass, electron shell, and thermal excitation)
//! to per-note MPE dimensions:
//! - Pressure (Channel / Polyphonic Aftertouch): atomic mass (inertia).
//! - Timbre (CC 74 / Brightness): principal quantum shell and excitation level.

use serde::{Deserialize, Serialize};

use crate::rhythm::RhythmHit;

/// Normalized MPE per-note expression parameters (0.0 ..= 1.0).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct MpeValues {
    /// Note pressure (aftertouch), mapped from atomic mass: 0.0 ..= 1.0.
    pub pressure: f32,
    /// Note timbre (CC 74 / brightness), mapped from electron shell and excitation: 0.0 ..= 1.0.
    pub timbre: f32,
}

/// Compute per-note MPE expression values from a rhythm hit and excitation level.
///
/// # Formulas
/// - Pressure:
///   `clamp(0.15 + 0.85 * (mass / 60.0), 0.15, 1.0)`
///   Light atoms (e.g. H mass 1.008) have delicate pressure (~0.16),
///   while heavy atoms (e.g. Fe mass ~55.8, Au mass ~197) have heavy pressure (~0.94 to 1.0).
/// - Timbre:
///   `clamp((shell / 7.0) + excitation * 0.3, 0.0, 1.0)`
///   Inner shells (n=1) produce mellow timbre (~0.14),
///   while outer shells (n=6,7) produce bright timbre (~0.85 to 1.0), boosted by excitation.
#[inline]
pub fn compute_mpe(hit: &RhythmHit, excitation: f32) -> MpeValues {
    let mass = hit.mass.max(0.0);
    let pressure = (0.15 + 0.85 * (mass / 60.0)).clamp(0.15, 1.0);

    let shell = (hit.shell.clamp(1, 7) as f32) / 7.0;
    let timbre = (shell + excitation * 0.3).clamp(0.0, 1.0);

    MpeValues { pressure, timbre }
}

/// Convert a normalized float value in `[0.0, 1.0]` to a 7-bit MIDI data byte `[0, 127]`.
#[inline]
pub fn to_midi_byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 127.0).round() as u8
}
