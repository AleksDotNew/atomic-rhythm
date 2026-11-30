//! Automatable plugin parameters for Bitwig Studio and CLAP host integration.

use std::sync::Arc;

use atomic_rhythm_core::chem::{find_preset_by_id, find_preset_by_name, PRESETS};
use nih_plug::prelude::*;
use nih_plug_egui::EguiState;
use parking_lot::RwLock;

/// Scale quantization options for mapping molecular intervals to musical harmony.
#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleOption {
    #[id = "chromatic"]
    #[name = "Chromatic"]
    Chromatic,
    #[id = "natural_minor"]
    #[name = "Natural Minor"]
    NaturalMinor,
    #[id = "major"]
    #[name = "Major"]
    Major,
    #[id = "dorian"]
    #[name = "Dorian"]
    Dorian,
    #[id = "phrygian"]
    #[name = "Phrygian"]
    Phrygian,
    #[id = "lydian"]
    #[name = "Lydian"]
    Lydian,
    #[id = "pentatonic"]
    #[name = "Pentatonic"]
    Pentatonic,
}

impl ScaleOption {
    /// Pitch chroma notes within an octave `[0..11]` for this scale.
    pub fn notes(&self) -> &'static [u8] {
        match self {
            ScaleOption::Chromatic => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
            ScaleOption::NaturalMinor => &[0, 2, 3, 5, 7, 8, 10],
            ScaleOption::Major => &[0, 2, 4, 5, 7, 9, 11],
            ScaleOption::Dorian => &[0, 2, 3, 5, 7, 9, 10],
            ScaleOption::Phrygian => &[0, 1, 3, 5, 7, 8, 10],
            ScaleOption::Lydian => &[0, 2, 4, 6, 7, 9, 11],
            ScaleOption::Pentatonic => &[0, 2, 4, 7, 9],
        }
    }
}

/// Molecule traversal and polyphonic voice assignment mode.
#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackMode {
    /// Sequential traversal of atoms across multi-bar structures.
    #[id = "sequential"]
    #[name = "Sequential"]
    Sequential,
    /// Simultaneous polyphonic evaluation of all atoms on a shared 16-step grid.
    #[id = "overlay"]
    #[name = "Overlay"]
    Overlay,
}

/// Convert MIDI note number to note name string (e.g. 36 -> "C2 (36)").
pub fn midi_note_to_name(note: u8) -> String {
    let names = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    let octave = (note as i32 / 12) - 1;
    let name = names[(note % 12) as usize];
    format!("{name}{octave} ({note})")
}

/// Automatable plugin parameters exposed to Bitwig Studio.
#[derive(Params)]
pub struct AtomicRhythmParams {
    /// Editor state for window sizing and persistence.
    #[persist = "editor-state"]
    pub editor_state: Arc<EguiState>,

    /// Active canonical chemical preset index (0..=70).
    #[id = "preset"]
    pub preset: IntParam,

    /// Thermodynamic temperature in °C controlling humanization and micro-timing.
    #[id = "temperature"]
    pub temperature: FloatParam,

    /// Energy excitation level (0.0..1.0) promoting electron jumps and fills.
    #[id = "excitation"]
    pub excitation: FloatParam,

    /// Atoms per 4/4 musical bar (1..8).
    #[id = "atoms_per_bar"]
    pub atoms_per_bar: IntParam,

    /// Base root MIDI note pitch (24..72).
    #[id = "root_note"]
    pub root_note: IntParam,

    /// Pitch quantization scale.
    #[id = "scale"]
    pub scale: EnumParam<ScaleOption>,

    /// Velocity dynamic range contrast ratio (0.0..1.0).
    #[id = "dynamic_range"]
    pub dynamic_range: FloatParam,

    /// Molecular playback mode (Sequential vs Overlay).
    #[id = "mode"]
    pub mode: EnumParam<PlaybackMode>,

    /// Custom user SMILES formula, synchronized across DAW project saves.
    #[persist = "custom_smiles"]
    pub custom_smiles: Arc<RwLock<Option<String>>>,
}

impl Default for AtomicRhythmParams {
    fn default() -> Self {
        Self::new(
            0,
            20.0,
            0.0,
            2,
            36,
            ScaleOption::NaturalMinor,
            0.8,
            PlaybackMode::Sequential,
        )
    }
}

impl AtomicRhythmParams {
    /// Create a new parameter set with specified initial values.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        preset: i32,
        temperature: f32,
        excitation: f32,
        atoms_per_bar: i32,
        root_note: i32,
        scale: ScaleOption,
        dynamic_range: f32,
        mode: PlaybackMode,
    ) -> Self {
        Self {
            editor_state: EguiState::from_size(680, 520),

            preset: IntParam::new("Preset", preset, IntRange::Linear { min: 0, max: 70 })
                .with_value_to_string(Arc::new(move |val: i32| {
                    let idx = val as usize;
                    if idx < PRESETS.len() {
                        PRESETS[idx].name.to_string()
                    } else {
                        format!("Preset {}", val)
                    }
                }))
                .with_string_to_value(Arc::new(move |string: &str| {
                    let trimmed = string.trim();
                    if let Ok(idx) = trimmed.parse::<i32>() {
                        if idx >= 0 && idx < PRESETS.len() as i32 {
                            return Some(idx);
                        }
                    }
                    if let Some(entry) = find_preset_by_name(trimmed) {
                        if let Some(pos) = PRESETS.iter().position(|p| p.id == entry.id) {
                            return Some(pos as i32);
                        }
                    }
                    if let Some(entry) = find_preset_by_id(trimmed) {
                        if let Some(pos) = PRESETS.iter().position(|p| p.id == entry.id) {
                            return Some(pos as i32);
                        }
                    }
                    None
                })),

            temperature: FloatParam::new(
                "Temperature",
                temperature,
                FloatRange::Linear {
                    min: 0.0,
                    max: 100.0,
                },
            )
            .with_unit("°C")
            .with_value_to_string(formatters::v2s_f32_rounded(1)),

            excitation: FloatParam::new(
                "Excitation",
                excitation,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_value_to_string(formatters::v2s_f32_percentage(0)),

            atoms_per_bar: IntParam::new(
                "Atoms Per Bar",
                atoms_per_bar,
                IntRange::Linear { min: 1, max: 8 },
            ),

            root_note: IntParam::new(
                "Root Note",
                root_note,
                IntRange::Linear { min: 24, max: 72 },
            )
            .with_value_to_string(Arc::new(move |val: i32| midi_note_to_name(val as u8))),

            scale: EnumParam::new("Scale", scale),

            dynamic_range: FloatParam::new(
                "Dynamic Range",
                dynamic_range,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_value_to_string(formatters::v2s_f32_percentage(0)),

            mode: EnumParam::new("Mode", mode),

            custom_smiles: Arc::new(RwLock::new(None)),
        }
    }
}
