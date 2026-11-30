//! Sample-accurate note scheduler synchronized to DAW host transport.

use std::sync::Arc;

use atomic_rhythm_core::chem::{parse_smiles, Molecule, PRESETS};
use atomic_rhythm_core::mpe::compute_mpe;
use atomic_rhythm_core::rhythm::{generate_molecular_rhythm, RhythmSequence};
use nih_plug::prelude::*;

use crate::params::{AtomicRhythmParams, PlaybackMode, ScaleOption};

/// A lightweight copyable snapshot of host transport timing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransportSnapshot {
    /// Whether the host transport is currently playing.
    pub playing: bool,
    /// Host audio sample rate in Hz.
    pub sample_rate: f32,
    /// Host master tempo in BPM.
    pub tempo: f64,
    /// Playhead position at the start of the audio block, in quarter note beats.
    pub pos_beats: f64,
}

impl TransportSnapshot {
    /// Extract a timing snapshot from NIH-plug's `Transport`.
    pub fn from_transport(t: &Transport) -> Self {
        Self {
            playing: t.playing,
            sample_rate: t.sample_rate,
            tempo: t.tempo.unwrap_or(120.0),
            pos_beats: t.pos_beats().unwrap_or(0.0),
        }
    }
}

/// A currently sounding active note on the CLAP output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActiveNote {
    /// MIDI channel (0..15).
    pub channel: u8,
    /// MIDI pitch number (0..127).
    pub note: u8,
    /// Song beat position when this note must be terminated with NoteOff.
    pub off_beat: f64,
}

/// Key identifying chemical molecule identity for parsed SMILES caching.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CachedMoleculeKey {
    pub preset: i32,
    pub custom_smiles: Option<String>,
}

/// Cached parameter snapshot for invalidation of `RhythmSequence`.
#[derive(Debug, Clone, PartialEq)]
pub struct CachedParams {
    pub preset: i32,
    pub custom_smiles: Option<String>,
    pub temperature: f32,
    pub excitation: f32,
    pub atoms_per_bar: usize,
    pub root_note: u8,
    pub scale: ScaleOption,
    pub mode: PlaybackMode,
}

/// Sample-accurate real-time note scheduler for `AtomicRhythmPlugin`.
pub struct NoteScheduler {
    /// List of actively sounding notes awaiting NoteOff.
    pub active_notes: Vec<ActiveNote>,
    /// Last processed 16th-note tick index (where tick 0 = beat 0.0, tick 1 = beat 0.25).
    pub last_tick_index: Option<i64>,
    /// Last observed beat position for transport seek/loop detection.
    pub last_beat: Option<f64>,
    /// Cached molecule identity key.
    pub cached_molecule_key: Option<CachedMoleculeKey>,
    /// Cached parsed molecule graph.
    pub cached_molecule: Option<Molecule>,
    /// Cached rhythm sequence.
    pub cached_sequence: Option<Arc<RhythmSequence>>,
    /// Snapshot of parameters matching `cached_sequence`.
    pub cached_params: Option<CachedParams>,
}

impl Default for NoteScheduler {
    fn default() -> Self {
        Self::new()
    }
}

impl NoteScheduler {
    /// Create a new note scheduler with clean state and preallocated note buffers.
    pub fn new() -> Self {
        Self {
            active_notes: Vec::with_capacity(32),
            last_tick_index: None,
            last_beat: None,
            cached_molecule_key: None,
            cached_molecule: None,
            cached_sequence: None,
            cached_params: None,
        }
    }

    /// Reset internal playback state and clear active notes.
    pub fn reset(&mut self) {
        self.active_notes.clear();
        self.last_tick_index = None;
        self.last_beat = None;
    }

    /// Ensure internal `cached_sequence` is up-to-date with current plugin parameters.
    pub fn update_sequence(&mut self, params: &AtomicRhythmParams) {
        let custom_smiles = params.custom_smiles.read().clone();
        let current_params = CachedParams {
            preset: params.preset.value(),
            custom_smiles: custom_smiles.clone(),
            temperature: params.temperature.value(),
            excitation: params.excitation.value(),
            atoms_per_bar: params.atoms_per_bar.value() as usize,
            root_note: params.root_note.value() as u8,
            scale: params.scale.value(),
            mode: params.mode.value(),
        };

        let params_changed = match &self.cached_params {
            Some(cached_p) => *cached_p != current_params,
            None => true,
        };

        if params_changed || self.cached_sequence.is_none() {
            // Check if molecule identity changed (re-parse SMILES only when preset or custom_smiles changes)
            let mol_key = CachedMoleculeKey {
                preset: current_params.preset,
                custom_smiles: current_params.custom_smiles.clone(),
            };

            let mol_changed = match &self.cached_molecule_key {
                Some(cached_key) => *cached_key != mol_key,
                None => true,
            };

            if mol_changed || self.cached_molecule.is_none() {
                let mol = if let Some(ref smiles) = current_params.custom_smiles {
                    let trimmed = smiles.trim();
                    if trimmed.is_empty() {
                        Self::molecule_from_preset(current_params.preset)
                    } else {
                        parse_smiles("Custom", trimmed)
                            .unwrap_or_else(|_| Self::molecule_from_preset(current_params.preset))
                    }
                } else {
                    Self::molecule_from_preset(current_params.preset)
                };
                self.cached_molecule = Some(mol);
                self.cached_molecule_key = Some(mol_key);
            }

            let mol = self.cached_molecule.as_ref().unwrap();

            let apb = match current_params.mode {
                PlaybackMode::Sequential => current_params.atoms_per_bar,
                PlaybackMode::Overlay => mol.atoms.len().max(1),
            };

            let sequence = generate_molecular_rhythm(
                mol,
                apb,
                current_params.temperature,
                current_params.excitation,
                current_params.root_note,
                current_params.scale.notes(),
            );

            self.cached_params = Some(current_params);
            self.cached_sequence = Some(Arc::new(sequence));
        }
    }

    /// Retrieve or regenerate the `RhythmSequence` based on current parameter values.
    ///
    /// Performance optimized:
    /// - Caches the parsed `Molecule`. Only re-parses SMILES when `preset` or `custom_smiles` changes.
    /// - When only synthesis/rhythm parameters change, regenerates `RhythmSequence` using the cached `Molecule`.
    pub fn get_or_update_sequence(&mut self, params: &AtomicRhythmParams) -> Arc<RhythmSequence> {
        self.update_sequence(params);
        self.cached_sequence.as_ref().unwrap().clone()
    }

    /// Construct a `Molecule` from a canonical preset index.
    pub fn molecule_from_preset(preset: i32) -> Molecule {
        let index = preset.clamp(0, (PRESETS.len() - 1) as i32) as usize;
        let entry = &PRESETS[index];
        parse_smiles(entry.name, entry.smiles).unwrap_or_else(|_| Molecule {
            name: entry.name.to_string(),
            smiles: entry.smiles.to_string(),
            atoms: Vec::new(),
        })
    }

    /// Process a block of audio samples, dispatching sample-accurate note events.
    pub fn process_block(
        &mut self,
        transport: &TransportSnapshot,
        num_samples: usize,
        params: &AtomicRhythmParams,
        mut send_event: impl FnMut(NoteEvent<()>),
    ) {
        if num_samples == 0 {
            return;
        }

        // If transport is paused or stopped, immediately flush all active notes
        if !transport.playing {
            if !self.active_notes.is_empty() {
                for active in &self.active_notes {
                    send_event(NoteEvent::NoteOff {
                        timing: 0,
                        voice_id: None,
                        channel: active.channel,
                        note: active.note,
                        velocity: 0.0,
                    });
                }
                self.active_notes.clear();
            }
            self.last_tick_index = None;
            self.last_beat = None;
            return;
        }

        let sample_rate = transport.sample_rate.max(1.0) as f64;
        let tempo = transport.tempo.max(1.0);
        let b_start = transport.pos_beats;

        // Detect transport seek or loop wrap
        if let Some(last_beat) = self.last_beat {
            if b_start < last_beat || b_start > last_beat + 1.0 {
                for active in &self.active_notes {
                    send_event(NoteEvent::NoteOff {
                        timing: 0,
                        voice_id: None,
                        channel: active.channel,
                        note: active.note,
                        velocity: 0.0,
                    });
                }
                self.active_notes.clear();
                self.last_tick_index = None;
            }
        }
        self.last_beat = Some(b_start);

        // Calculate interval of beats covered by this sample buffer
        let samples_per_beat = sample_rate * 60.0 / tempo;
        let delta_b_block = num_samples as f64 / samples_per_beat;
        let b_end = b_start + delta_b_block;

        // 1. Dispatch NoteOff for active notes expiring within this block
        self.active_notes.retain(|active| {
            if active.off_beat < b_end {
                let timing = if active.off_beat <= b_start {
                    0
                } else {
                    let dt = active.off_beat - b_start;
                    let s = (dt * samples_per_beat).floor() as u32;
                    s.min(num_samples.saturating_sub(1) as u32)
                };
                send_event(NoteEvent::NoteOff {
                    timing,
                    voice_id: None,
                    channel: active.channel,
                    note: active.note,
                    velocity: 0.0,
                });
                false
            } else {
                true
            }
        });

        // 2. Identify 16th-note boundary ticks (0.25 beats per tick)
        let k_start = (b_start / 0.25).floor() as i64;
        let k_end = ((b_end - 1e-9) / 0.25).floor() as i64;

        for k in k_start..=k_end {
            if k < 0 {
                continue;
            }
            let tick_beat = k as f64 * 0.25;
            if tick_beat < b_start || tick_beat >= b_end {
                continue;
            }

            if let Some(last_k) = self.last_tick_index {
                if k <= last_k {
                    continue;
                }
            }

            let delta_b = (tick_beat - b_start).max(0.0);
            let timing = ((delta_b * samples_per_beat).floor() as u32)
                .min(num_samples.saturating_sub(1) as u32);

            let sequence = self.get_or_update_sequence(params);
            let total_bars = sequence.total_bars.max(1);
            let mode = params.mode.value();
            let dynamic_range = params.dynamic_range.value();
            let excitation = params.excitation.value();

            let (bar_in_seq, step_in_bar) = match mode {
                PlaybackMode::Sequential => ((k / 16) as usize % total_bars, (k % 16) as usize),
                PlaybackMode::Overlay => (0, (k % 16) as usize),
            };

            // Collect hit indices matching this step into a stack-allocated buffer (zero heap allocations)
            let mut hit_indices = [0usize; 128];
            let mut hit_count = 0;
            let mut pitch_to_best = [usize::MAX; 128];

            for (idx, hit) in sequence.hits.iter().enumerate() {
                let matches = match mode {
                    PlaybackMode::Sequential => {
                        hit.bar_index == bar_in_seq && hit.step_in_bar == step_in_bar
                    }
                    PlaybackMode::Overlay => hit.step_in_bar == step_in_bar,
                };
                if matches {
                    if mode == PlaybackMode::Overlay {
                        let p = (hit.pitch as usize).min(127);
                        let prev = pitch_to_best[p];
                        if prev == usize::MAX {
                            if hit_count < hit_indices.len() {
                                hit_indices[hit_count] = idx;
                                pitch_to_best[p] = idx;
                                hit_count += 1;
                            }
                        } else if hit.velocity > sequence.hits[prev].velocity {
                            if let Some(pos) =
                                hit_indices[..hit_count].iter().position(|&i| i == prev)
                            {
                                hit_indices[pos] = idx;
                            }
                            pitch_to_best[p] = idx;
                        }
                    } else if hit_count < hit_indices.len() {
                        hit_indices[hit_count] = idx;
                        hit_count += 1;
                    }
                }
            }

            for &hit_idx in &hit_indices[..hit_count] {
                let hit = &sequence.hits[hit_idx];
                // If note is already active, turn it off before re-triggering
                if let Some(pos) = self
                    .active_notes
                    .iter()
                    .position(|a| a.channel == 0 && a.note == hit.pitch)
                {
                    self.active_notes.swap_remove(pos);
                    send_event(NoteEvent::NoteOff {
                        timing,
                        voice_id: None,
                        channel: 0,
                        note: hit.pitch,
                        velocity: 0.0,
                    });
                }

                // Dynamic range velocity scaling
                let vel = ((hit.velocity - 0.75) * dynamic_range + 0.75).clamp(0.05, 1.0);

                // Compute per-note MPE expressions
                let mpe = compute_mpe(hit, excitation);

                // Note On
                send_event(NoteEvent::NoteOn {
                    timing,
                    voice_id: None,
                    channel: 0,
                    note: hit.pitch,
                    velocity: vel,
                });

                // Per-note MPE: PolyPressure
                send_event(NoteEvent::PolyPressure {
                    timing,
                    voice_id: None,
                    channel: 0,
                    note: hit.pitch,
                    pressure: mpe.pressure,
                });

                // Per-note MPE: PolyVolume (Timbre / Y-Axis)
                send_event(NoteEvent::PolyVolume {
                    timing,
                    voice_id: None,
                    channel: 0,
                    note: hit.pitch,
                    gain: mpe.timbre,
                });

                // Calculate note duration in beats (PPQ = 96)
                let dur_beats = hit.duration_ticks as f64 / 96.0;
                let off_beat = tick_beat + dur_beats;

                self.active_notes.push(ActiveNote {
                    channel: 0,
                    note: hit.pitch,
                    off_beat,
                });
            }

            self.last_tick_index = Some(k);
        }
    }
}

/// Parse and return the currently active molecule graph according to plugin parameter state.
pub fn parse_active_molecule(params: &AtomicRhythmParams) -> Molecule {
    let custom = params.custom_smiles.read().clone();
    if let Some(ref smiles) = custom {
        let trimmed = smiles.trim();
        if !trimmed.is_empty() {
            if let Ok(mol) = parse_smiles("Custom", trimmed) {
                return mol;
            }
        }
    }
    NoteScheduler::molecule_from_preset(params.preset.value())
}
