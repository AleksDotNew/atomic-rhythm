//! Molecular rhythm pattern generator and IR data structures.
//!
//! Maps molecular graphs into multi-bar Euclidean rhythm sequences,
//! computing per-atom note pitches, velocities, durations, and accents
//! based on quantum shells, electronegativity, mass, and thermal excitation.

use serde::{Deserialize, Serialize};

use crate::chem::smiles::Molecule;
use crate::rhythm::euclid::generate_euclidean;

/// Default pitch scale (Natural Minor scale degrees: C, D, Eb, F, G, Ab, Bb).
pub const DEFAULT_SCALE_NOTES: [u8; 7] = [0, 2, 3, 5, 7, 8, 10];

/// An individual rhythmic hit event in the molecular sequence.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RhythmHit {
    /// 0-based index of the generating atom in `Molecule.atoms`.
    pub atom_index: usize,
    /// Chemical symbol of the atom (e.g., "C", "O", "Fe").
    pub symbol: String,
    /// Quantized MIDI note number (24..=108).
    pub pitch: u8,
    /// Normalized MIDI velocity (0.05..=1.0).
    pub velocity: f32,
    /// Step index within the bar (0..15 for 16th-note grid).
    pub step_in_bar: usize,
    /// 0-based bar index within the sequence.
    pub bar_index: usize,
    /// Note duration in ticks (PPQ = 96).
    pub duration_ticks: u32,
    /// Standard atomic mass (Da).
    pub mass: f32,
    /// Principal quantum shell number (1..7).
    pub shell: u8,
    /// Whether this hit is accented (e.g. high electronegativity oxidizer).
    pub is_accent: bool,
}

/// A structured multi-bar molecular rhythm sequence.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RhythmSequence {
    /// Total number of bars in the generated pattern.
    pub total_bars: usize,
    /// All active rhythm hits ordered chronologically.
    pub hits: Vec<RhythmHit>,
}

/// Calculate base note duration in ticks (PPQ = 96) from atomic mass:
/// - Mass < 4.0 (e.g. H): 12 ticks (1/32 note)
/// - Mass < 30.0 (e.g. C, N, O): 24 ticks (1/16 note)
/// - Mass < 80.0 (e.g. S, Fe): 48 ticks (1/8 note)
/// - Mass < 150.0 (e.g. Br, Ag): 96 ticks (1/4 note)
/// - Mass < 200.0 (e.g. Au): 192 ticks (1/2 note)
/// - Mass >= 200.0 (e.g. Pb, U): 384 ticks (1/1 whole note)
pub fn calculate_duration_ticks(mass: f32) -> u32 {
    if mass < 4.0 {
        12
    } else if mass < 30.0 {
        24
    } else if mass < 80.0 {
        48
    } else if mass < 150.0 {
        96
    } else if mass < 200.0 {
        192
    } else {
        384
    }
}

/// Calculate velocity scaling factor and accent flag based on Pauling electronegativity:
/// - High EN >= 3.0 (oxidizers like O, N, F, Cl): boost up to +20%, is_accent = true.
/// - Low EN < 1.5 (electropositive metals like Na, K, Li): soft attack -10% to -20%.
/// - Intermediate / inert: 1.0.
pub fn calculate_electronegativity_scale(en: f32) -> (f32, bool) {
    if en >= 3.0 {
        let boost = ((en - 3.0) * 0.15 + 0.05).min(0.20);
        (1.0 + boost, true)
    } else if en < 1.5 && en > 0.0 {
        let soft = (1.0 - (1.5 - en) * 0.20).max(0.80);
        (soft, false)
    } else {
        (1.0, false)
    }
}

/// Quantizes an arbitrary semitone pitch into the given pitch scale,
/// preserving scale membership and octave bounds within MIDI range [24, 108].
pub fn quantize_to_scale(pitch: i32, root: u8, scale: &[u8]) -> u8 {
    if scale.is_empty() {
        return pitch.clamp(24, 108) as u8;
    }
    let diff = pitch - root as i32;
    let octave = diff.div_euclid(12);
    let chroma = diff.rem_euclid(12) as u8;

    let selected_chroma = if scale.contains(&chroma) {
        chroma
    } else {
        let mut best = scale[0];
        let mut min_dist = 100;
        for &note in scale {
            let direct_dist = (note as i32 - chroma as i32).abs();
            let cyclic_dist = direct_dist.min(12 - direct_dist);
            if cyclic_dist < min_dist {
                min_dist = cyclic_dist;
                best = note;
            }
        }
        best
    };

    let mut final_pitch = root as i32 + octave * 12 + selected_chroma as i32;
    while final_pitch < 24 {
        final_pitch += 12;
    }
    while final_pitch > 108 {
        final_pitch -= 12;
    }
    final_pitch as u8
}

/// Fast, deterministic pseudo-random unit float in `[-1.0, 1.0]` for humanization.
fn pseudo_random_unit(seed: u32) -> f32 {
    let mut x = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    x = (x ^ (x >> 16)).wrapping_mul(0x045d_9f3b);
    let norm = (x & 0x7FFF_FFFF) as f32 / 0x7FFF_FFFF as f32;
    norm * 2.0 - 1.0
}

/// Generate a complete molecular rhythm sequence from a chemical molecule.
///
/// # Arguments
/// - `mol`: Parsed chemical molecule containing atoms and bonds.
/// - `atoms_per_bar`: Number of atoms mapped to each 4/4 musical bar (1..8).
/// - `temperature`: Thermodynamic temperature (°C or normalized 0.0..1.0) controlling stochastic variation.
/// - `excitation`: Energy excitation level (0.0..1.0) increasing Euclidean hit counts and note pitch.
/// - `root_pitch`: Base MIDI root pitch (e.g. 36 for C2, 48 for C3).
/// - `scale_notes`: Pitch scale chroma array (e.g. `[0, 2, 3, 5, 7, 8, 10]`). Defaults to Natural Minor if empty.
pub fn generate_molecular_rhythm(
    mol: &Molecule,
    atoms_per_bar: usize,
    temperature: f32,
    excitation: f32,
    root_pitch: u8,
    scale_notes: &[u8],
) -> RhythmSequence {
    let effective_apb = atoms_per_bar.max(1);
    if mol.atoms.is_empty() {
        return RhythmSequence {
            total_bars: 1,
            hits: Vec::new(),
        };
    }

    let total_bars = mol.atoms.len().div_ceil(effective_apb);
    let scale_to_use = if scale_notes.is_empty() {
        &DEFAULT_SCALE_NOTES[..]
    } else {
        scale_notes
    };

    let mut hits = Vec::new();

    for (atom_index, atom) in mol.atoms.iter().enumerate() {
        let bar_index = atom_index / effective_apb;

        // Euclidean hits calculation
        let raw_hits = (atom.valence as f32 + atom.connections.len() as f32 + excitation * 2.0)
            .round() as isize;
        let hits_count = raw_hits.clamp(1, 16) as usize;

        // Rotation based on atom index and bond connectivity
        let rotation = atom_index + atom.connections.len();
        let pattern = generate_euclidean(hits_count, 16, rotation);

        // Duration from atomic mass
        let duration_ticks = calculate_duration_ticks(atom.mass);

        // Electronegativity attack scaling
        let (en_scale, is_accent) = calculate_electronegativity_scale(atom.electronegativity);

        // Pitch mapping
        let degree_idx = (atom.atomic_number as usize + atom.shell as usize) % scale_to_use.len();
        let scale_degree = scale_to_use[degree_idx] as i32;
        let shell_octave = (atom.shell.max(1) as i32 - 1) * 12;
        let excitation_shift = (excitation * 12.0).round() as i32;
        let raw_pitch = root_pitch as i32 + shell_octave + scale_degree + excitation_shift;
        let pitch = quantize_to_scale(raw_pitch, root_pitch, scale_to_use);

        for (step, &is_hit) in pattern.iter().enumerate() {
            if is_hit {
                let seed = (atom_index as u32)
                    .wrapping_mul(10_007)
                    .wrapping_add((bar_index as u32).wrapping_mul(1_009))
                    .wrapping_add((step as u32).wrapping_mul(97))
                    .wrapping_add(1_337);

                let var = if temperature <= 0.0 {
                    0.0
                } else {
                    let t_factor = if temperature <= 1.0 {
                        temperature
                    } else {
                        (temperature / 100.0).min(1.0)
                    };
                    pseudo_random_unit(seed) * (0.1 * t_factor)
                };

                let velocity = (0.75 * en_scale + var).clamp(0.05, 1.0);

                hits.push(RhythmHit {
                    atom_index,
                    symbol: atom.symbol.clone(),
                    pitch,
                    velocity,
                    step_in_bar: step,
                    bar_index,
                    duration_ticks,
                    mass: atom.mass,
                    shell: atom.shell,
                    is_accent,
                });
            }
        }
    }

    hits.sort_by_key(|h| (h.bar_index, h.step_in_bar, h.atom_index));

    RhythmSequence { total_bars, hits }
}
