//! Sample-accurate note scheduler synchronized to DAW host transport.

use atomic_rhythm_core::chem::{parse_smiles, Molecule, PRESETS};
use atomic_rhythm_core::mpe::compute_mpe;
use atomic_rhythm_core::rhythm::{generate_molecular_rhythm, RhythmHit, RhythmSequence};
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
#[derive(Default)]
pub struct NoteScheduler {
    /// List of actively sounding notes awaiting NoteOff.
    pub active_notes: Vec<ActiveNote>,
    /// Last processed 16th-note tick index (where tick 0 = beat 0.0, tick 1 = beat 0.25).
    pub last_tick_index: Option<i64>,
    /// Last observed beat position for transport seek/loop detection.
    pub last_beat: Option<f64>,
    /// Cached rhythm sequence.
    pub cached_sequence: Option<RhythmSequence>,
    /// Snapshot of parameters matching `cached_sequence`.
    pub cached_params: Option<CachedParams>,
}

impl NoteScheduler {
    /// Create a new note scheduler with clean state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reset internal playback state and clear active notes.
    pub fn reset(&mut self) {
        self.active_notes.clear();
        self.last_tick_index = None;
        self.last_beat = None;
    }

    /// Retrieve or regenerate the `RhythmSequence` based on current parameter values.
    pub fn get_or_update_sequence(&mut self, params: &AtomicRhythmParams) -> &RhythmSequence {
        let custom_smiles = params.custom_smiles.read().clone();
        let current_params = CachedParams {
            preset: params.preset.value(),
            custom_smiles,
            temperature: params.temperature.value(),
            excitation: params.excitation.value(),
            atoms_per_bar: params.atoms_per_bar.value() as usize,
            root_note: params.root_note.value() as u8,
            scale: params.scale.value(),
            mode: params.mode.value(),
        };

        let needs_update = match (&self.cached_params, &self.cached_sequence) {
            (Some(cached_p), Some(_)) => *cached_p != current_params,
            _ => true,
        };

        if needs_update {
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

            let apb = match current_params.mode {
                PlaybackMode::Sequential => current_params.atoms_per_bar,
                PlaybackMode::Overlay => mol.atoms.len().max(1),
            };

            let sequence = generate_molecular_rhythm(
                &mol,
                apb,
                current_params.temperature,
                current_params.excitation,
                current_params.root_note,
                current_params.scale.notes(),
            );

            self.cached_params = Some(current_params);
            self.cached_sequence = Some(sequence);
        }

        self.cached_sequence.as_ref().unwrap()
    }

    fn molecule_from_preset(preset: i32) -> Molecule {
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

            // Collect hits matching this step
            let mut hits_to_emit: Vec<RhythmHit> = Vec::new();
            for hit in &sequence.hits {
                let matches = match mode {
                    PlaybackMode::Sequential => {
                        hit.bar_index == bar_in_seq && hit.step_in_bar == step_in_bar
                    }
                    PlaybackMode::Overlay => hit.step_in_bar == step_in_bar,
                };
                if matches {
                    if mode == PlaybackMode::Overlay {
                        if let Some(existing) =
                            hits_to_emit.iter_mut().find(|h| h.pitch == hit.pitch)
                        {
                            if hit.velocity > existing.velocity {
                                *existing = hit.clone();
                            }
                        } else {
                            hits_to_emit.push(hit.clone());
                        }
                    } else {
                        hits_to_emit.push(hit.clone());
                    }
                }
            }

            for hit in hits_to_emit {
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
                let mpe = compute_mpe(&hit, excitation);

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
