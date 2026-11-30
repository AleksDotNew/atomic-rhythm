//! Pure-Rust Standard MIDI File (SMF 1.0) Format 0 Binary Builder.
//!
//! Generates valid SMF Format 0 binary files from molecular `RhythmSequence` data,
//! writing MIDI Note On/Off, Polyphonic Aftertouch (Pressure), and CC 74 (Timbre)
//! per-note MPE expressions with PPQ = 96 resolution.

use crate::mpe::{compute_mpe, to_midi_byte};
use crate::rhythm::RhythmSequence;

/// Ticks per quarter note (PPQ = 96).
pub const TICKS_PER_QUARTER: u16 = 96;

/// Ticks per 16th note (24 ticks).
pub const TICKS_PER_16TH: u32 = 24;

/// Ticks per 4/4 bar (384 ticks).
pub const TICKS_PER_BAR: u32 = 384;

/// Encode a 32-bit unsigned integer as a MIDI Variable-Length Quantity (VLQ).
pub fn encode_vlq(mut value: u32) -> Vec<u8> {
    let mut buffer = [0u8; 5];
    buffer[0] = (value & 0x7F) as u8;
    let mut i = 0;
    value >>= 7;
    while value > 0 {
        i += 1;
        buffer[i] = ((value & 0x7F) as u8) | 0x80;
        value >>= 7;
    }
    let mut result = Vec::with_capacity(i + 1);
    for idx in (0..=i).rev() {
        result.push(buffer[idx]);
    }
    result
}

/// Internal representation of a timestamped MIDI event prior to delta-time encoding.
struct TimedMidiEvent {
    tick: u32,
    priority: u8,
    hit_index: usize,
    data: Vec<u8>,
}

/// Build a Standard MIDI File (SMF 1.0) Format 0 binary file from a `RhythmSequence`.
///
/// Uses default thermal excitation (0.0).
pub fn build_standard_midi_file(seq: &RhythmSequence, bpm: f32, track_name: &str) -> Vec<u8> {
    build_standard_midi_file_with_excitation(seq, bpm, track_name, 0.0)
}

/// Build a Standard MIDI File (SMF 1.0) Format 0 binary file from a `RhythmSequence`
/// with custom thermal excitation for MPE timbre brightness scaling.
pub fn build_standard_midi_file_with_excitation(
    seq: &RhythmSequence,
    bpm: f32,
    track_name: &str,
    excitation: f32,
) -> Vec<u8> {
    let effective_name = if track_name.trim().is_empty() {
        "Atomic Rhythm"
    } else {
        track_name
    };

    let effective_bpm = if bpm.is_finite() && bpm > 0.0 {
        bpm.clamp(20.0, 300.0)
    } else {
        120.0
    };

    let mut events: Vec<TimedMidiEvent> = Vec::new();

    // 1. Meta Events at Tick 0
    // Track Name Meta Event (0xFF 0x03)
    let name_bytes = effective_name.as_bytes();
    let mut track_name_event = vec![0xFF, 0x03];
    track_name_event.extend_from_slice(&encode_vlq(name_bytes.len() as u32));
    track_name_event.extend_from_slice(name_bytes);
    events.push(TimedMidiEvent {
        tick: 0,
        priority: 0,
        hit_index: 0,
        data: track_name_event,
    });

    // Set Tempo Meta Event (0xFF 0x51 0x03)
    let us_per_beat = (60_000_000.0 / effective_bpm).round() as u32;
    events.push(TimedMidiEvent {
        tick: 0,
        priority: 1,
        hit_index: 0,
        data: vec![
            0xFF,
            0x51,
            0x03,
            ((us_per_beat >> 16) & 0xFF) as u8,
            ((us_per_beat >> 8) & 0xFF) as u8,
            (us_per_beat & 0xFF) as u8,
        ],
    });

    // Time Signature Meta Event (0xFF 0x58 0x04: 4/4 time)
    events.push(TimedMidiEvent {
        tick: 0,
        priority: 2,
        hit_index: 0,
        data: vec![0xFF, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08],
    });

    // 2. Rhythm Hits to Note On/Off + MPE Messages
    for (hit_index, hit) in seq.hits.iter().enumerate() {
        let start_tick =
            (hit.bar_index as u32) * TICKS_PER_BAR + (hit.step_in_bar as u32) * TICKS_PER_16TH;
        let duration = hit.duration_ticks.max(12);
        let end_tick = start_tick + duration;

        let mpe = compute_mpe(hit, excitation);
        let pitch = hit.pitch.clamp(0, 127);
        let velocity = (hit.velocity * 127.0).round().clamp(1.0, 127.0) as u8;
        let pressure = to_midi_byte(mpe.pressure);
        let timbre = to_midi_byte(mpe.timbre);

        // Note On (Channel 0: 0x90)
        events.push(TimedMidiEvent {
            tick: start_tick,
            priority: 20,
            hit_index,
            data: vec![0x90, pitch, velocity],
        });

        // Polyphonic Aftertouch / Pressure (Channel 0: 0xA0)
        events.push(TimedMidiEvent {
            tick: start_tick,
            priority: 30,
            hit_index,
            data: vec![0xA0, pitch, pressure],
        });

        // Control Change 74 / Timbre (Channel 0: 0xB0)
        events.push(TimedMidiEvent {
            tick: start_tick,
            priority: 40,
            hit_index,
            data: vec![0xB0, 74, timbre],
        });

        // Note Off (Channel 0: 0x80)
        events.push(TimedMidiEvent {
            tick: end_tick,
            priority: 10,
            hit_index,
            data: vec![0x80, pitch, 0x00],
        });
    }

    // 3. End of Track Meta Event (0xFF 0x2F 0x00)
    let max_tick = events.iter().map(|e| e.tick).max().unwrap_or(0);
    events.push(TimedMidiEvent {
        tick: max_tick,
        priority: 255,
        hit_index: usize::MAX,
        data: vec![0xFF, 0x2F, 0x00],
    });

    // Sort events chronologically.
    // If ticks are identical, Note Off (priority 10) comes before Note On (priority 20).
    events.sort_by_key(|e| (e.tick, e.priority, e.hit_index));

    // 4. Encode Track Data with Delta Times (VLQ)
    let mut track_data = Vec::new();
    let mut current_tick = 0u32;

    for event in events {
        let delta = event.tick.saturating_sub(current_tick);
        track_data.extend_from_slice(&encode_vlq(delta));
        track_data.extend_from_slice(&event.data);
        current_tick = event.tick;
    }

    // 5. Construct SMF Binary Structure
    // Header chunk: "MThd" (4 bytes) + length 6 (4 bytes) + format 0 (2 bytes) + 1 track (2 bytes) + division 96 (2 bytes) = 14 bytes
    let mut smf_bytes = Vec::with_capacity(14 + 8 + track_data.len());
    smf_bytes.extend_from_slice(b"MThd");
    smf_bytes.extend_from_slice(&6u32.to_be_bytes());
    smf_bytes.extend_from_slice(&0u16.to_be_bytes()); // Format 0
    smf_bytes.extend_from_slice(&1u16.to_be_bytes()); // 1 track
    smf_bytes.extend_from_slice(&TICKS_PER_QUARTER.to_be_bytes()); // Division 96

    // Track chunk: "MTrk" (4 bytes) + length (4 bytes) + track_data
    smf_bytes.extend_from_slice(b"MTrk");
    smf_bytes.extend_from_slice(&(track_data.len() as u32).to_be_bytes());
    smf_bytes.extend_from_slice(&track_data);

    smf_bytes
}
