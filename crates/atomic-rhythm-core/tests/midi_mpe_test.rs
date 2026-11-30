use atomic_rhythm_core::chem::parse_smiles;
use atomic_rhythm_core::midi::build_standard_midi_file;
use atomic_rhythm_core::mpe::{compute_mpe, to_midi_byte, MpeValues};
use atomic_rhythm_core::rhythm::{generate_molecular_rhythm, RhythmHit, RhythmSequence};

/// Helper to decode a Variable Length Quantity (VLQ) from a slice.
/// Returns (value, bytes_consumed).
fn decode_vlq(bytes: &[u8]) -> (u32, usize) {
    let mut value: u32 = 0;
    let mut count = 0;
    for &b in bytes {
        count += 1;
        value = (value << 7) | ((b & 0x7F) as u32);
        if (b & 0x80) == 0 {
            break;
        }
    }
    (value, count)
}

#[test]
fn test_mpe_pressure_calculation() {
    // 1. Hydrogen (light: mass ~1.008) -> pressure ~0.164
    let hit_h = RhythmHit {
        atom_index: 0,
        symbol: "H".to_string(),
        pitch: 60,
        velocity: 0.8,
        step_in_bar: 0,
        bar_index: 0,
        duration_ticks: 12,
        mass: 1.008,
        shell: 1,
        is_accent: false,
    };
    let mpe_h = compute_mpe(&hit_h, 0.0);
    // formula: 0.15 + 0.85 * (1.008 / 60.0) = 0.15 + 0.01428 = 0.16428
    assert!(
        (mpe_h.pressure - 0.164).abs() < 0.01,
        "Hydrogen pressure expected ~0.164, got {}",
        mpe_h.pressure
    );

    // 2. Iron (intermediate/heavy: mass ~55.845) -> pressure ~0.941
    let hit_fe = RhythmHit {
        atom_index: 0,
        symbol: "Fe".to_string(),
        pitch: 48,
        velocity: 0.8,
        step_in_bar: 0,
        bar_index: 0,
        duration_ticks: 48,
        mass: 55.845,
        shell: 4,
        is_accent: false,
    };
    let mpe_fe = compute_mpe(&hit_fe, 0.0);
    // formula: 0.15 + 0.85 * (55.845 / 60.0) = 0.15 + 0.7911 = 0.9411
    assert!(
        (mpe_fe.pressure - 0.941).abs() < 0.01,
        "Iron pressure expected ~0.941, got {}",
        mpe_fe.pressure
    );

    // 3. Gold (heavy: mass ~196.97) -> clamped to 1.0
    let hit_au = RhythmHit {
        atom_index: 0,
        symbol: "Au".to_string(),
        pitch: 36,
        velocity: 0.9,
        step_in_bar: 0,
        bar_index: 0,
        duration_ticks: 192,
        mass: 196.97,
        shell: 6,
        is_accent: false,
    };
    let mpe_au = compute_mpe(&hit_au, 0.0);
    assert_eq!(
        mpe_au.pressure, 1.0,
        "Gold pressure must clamp to 1.0, got {}",
        mpe_au.pressure
    );

    // 4. Lead (heavy: mass ~207.2) -> clamped to 1.0
    let hit_pb = RhythmHit {
        atom_index: 0,
        symbol: "Pb".to_string(),
        pitch: 36,
        velocity: 0.9,
        step_in_bar: 0,
        bar_index: 0,
        duration_ticks: 384,
        mass: 207.2,
        shell: 6,
        is_accent: false,
    };
    let mpe_pb = compute_mpe(&hit_pb, 0.0);
    assert_eq!(
        mpe_pb.pressure, 1.0,
        "Lead pressure must clamp to 1.0, got {}",
        mpe_pb.pressure
    );

    // 5. Zero or negative mass -> minimum clamp 0.15
    let hit_zero = RhythmHit {
        atom_index: 0,
        symbol: "X".to_string(),
        pitch: 60,
        velocity: 0.5,
        step_in_bar: 0,
        bar_index: 0,
        duration_ticks: 24,
        mass: 0.0,
        shell: 1,
        is_accent: false,
    };
    let mpe_zero = compute_mpe(&hit_zero, 0.0);
    assert_eq!(mpe_zero.pressure, 0.15);

    // Test serialization/deserialization of MpeValues
    let json = serde_json::to_string(&mpe_h).expect("serialize MpeValues");
    let deserialized: MpeValues = serde_json::from_str(&json).expect("deserialize MpeValues");
    assert_eq!(deserialized, mpe_h);
}

#[test]
fn test_mpe_timbre_calculation_and_excitation() {
    // 1. Shell 1 without excitation: 1 / 7 = ~0.1428
    let hit_s1 = RhythmHit {
        atom_index: 0,
        symbol: "H".to_string(),
        pitch: 60,
        velocity: 0.8,
        step_in_bar: 0,
        bar_index: 0,
        duration_ticks: 12,
        mass: 1.008,
        shell: 1,
        is_accent: false,
    };
    let mpe_s1 = compute_mpe(&hit_s1, 0.0);
    assert!(
        (mpe_s1.timbre - (1.0 / 7.0)).abs() < 1e-4,
        "Shell 1 timbre expected ~0.142857, got {}",
        mpe_s1.timbre
    );

    // 2. Shell 6 without excitation: 6 / 7 = ~0.8571
    let hit_s6 = RhythmHit {
        atom_index: 0,
        symbol: "Pt".to_string(),
        pitch: 48,
        velocity: 0.8,
        step_in_bar: 0,
        bar_index: 0,
        duration_ticks: 96,
        mass: 195.08,
        shell: 6,
        is_accent: false,
    };
    let mpe_s6 = compute_mpe(&hit_s6, 0.0);
    assert!(
        (mpe_s6.timbre - (6.0 / 7.0)).abs() < 1e-4,
        "Shell 6 timbre expected ~0.85714, got {}",
        mpe_s6.timbre
    );

    // 3. Excitation boost: shell 1 with excitation = 0.5 -> 1/7 + 0.5 * 0.3 = ~0.2928
    let mpe_s1_ex = compute_mpe(&hit_s1, 0.5);
    assert!(
        (mpe_s1_ex.timbre - (1.0 / 7.0 + 0.15)).abs() < 1e-4,
        "Shell 1 with 0.5 excitation expected ~0.292857, got {}",
        mpe_s1_ex.timbre
    );

    // 4. Excitation boost clamping: shell 6 with excitation = 0.8 -> 6/7 + 0.24 = 1.097 -> clamped to 1.0
    let mpe_s6_ex = compute_mpe(&hit_s6, 0.8);
    assert_eq!(
        mpe_s6_ex.timbre, 1.0,
        "Timbre must clamp to 1.0 on high excitation, got {}",
        mpe_s6_ex.timbre
    );
}

#[test]
fn test_to_midi_byte_clamping_and_range() {
    assert_eq!(to_midi_byte(0.0), 0);
    assert_eq!(to_midi_byte(1.0), 127);
    assert_eq!(to_midi_byte(-1.0), 0);
    assert_eq!(to_midi_byte(2.0), 127);
    assert_eq!(to_midi_byte(0.5), 64);

    // Verify all steps produce bytes in 0..=127
    for i in 0..=100 {
        let f = (i as f32) / 100.0;
        let b = to_midi_byte(f);
        assert!(b <= 127);
    }
}

#[test]
fn test_smf_header_and_structure() {
    let mol = parse_smiles("Ethanol", "CCO").expect("parse CCO");
    let seq = generate_molecular_rhythm(&mol, 4, 0.0, 0.0, 48, &[]);
    let midi_bytes = build_standard_midi_file(&seq, 120.0, "Ethanol Sequence");

    // SMF header must be at least 14 bytes + 8 bytes track header
    assert!(midi_bytes.len() > 22);

    // 1. Header chunk signature "MThd"
    assert_eq!(&midi_bytes[0..4], b"MThd");

    // 2. Header length = 6 (32-bit big endian)
    assert_eq!(&midi_bytes[4..8], &[0x00, 0x00, 0x00, 0x06]);

    // 3. Format = 0 (16-bit big endian)
    assert_eq!(&midi_bytes[8..10], &[0x00, 0x00]);

    // 4. Tracks = 1 (16-bit big endian)
    assert_eq!(&midi_bytes[10..12], &[0x00, 0x01]);

    // 5. Division = 96 PPQ (16-bit big endian: 0x0060)
    assert_eq!(&midi_bytes[12..14], &[0x00, 0x60]);

    // 6. Track chunk signature "MTrk"
    assert_eq!(&midi_bytes[14..18], b"MTrk");

    // 7. Track chunk length
    let track_len = u32::from_be_bytes([
        midi_bytes[18],
        midi_bytes[19],
        midi_bytes[20],
        midi_bytes[21],
    ]) as usize;
    assert_eq!(
        midi_bytes.len(),
        22 + track_len,
        "Total length must match header (22) + track length"
    );

    // 8. End of Track event must terminate track (0xFF 0x2F 0x00)
    assert_eq!(
        &midi_bytes[midi_bytes.len() - 3..],
        &[0xFF, 0x2F, 0x00],
        "Track must terminate with End of Track meta event"
    );
}

#[test]
fn test_smf_meta_events() {
    let mol = parse_smiles("Methane", "C").expect("parse C");
    let seq = generate_molecular_rhythm(&mol, 4, 0.0, 0.0, 48, &[]);
    let track_name = "Methane Beat";
    let bpm = 120.0;
    let midi_bytes = build_standard_midi_file(&seq, bpm, track_name);

    let track_data = &midi_bytes[22..];

    // Meta event 1: Delta 0, Track Name: 0x00 0xFF 0x03 len bytes
    assert_eq!(track_data[0], 0x00, "Track name delta time must be 0");
    assert_eq!(track_data[1], 0xFF);
    assert_eq!(track_data[2], 0x03);
    let name_len = track_data[3] as usize;
    assert_eq!(name_len, track_name.len());
    let name_str = std::str::from_utf8(&track_data[4..4 + name_len]).unwrap();
    assert_eq!(name_str, track_name);

    let mut cursor = 4 + name_len;

    // Meta event 2: Delta 0, Set Tempo: 0x00 0xFF 0x51 0x03 [3-byte tempo]
    assert_eq!(track_data[cursor], 0x00, "Set tempo delta time must be 0");
    assert_eq!(track_data[cursor + 1], 0xFF);
    assert_eq!(track_data[cursor + 2], 0x51);
    assert_eq!(track_data[cursor + 3], 0x03);
    let us_per_beat = ((track_data[cursor + 4] as u32) << 16)
        | ((track_data[cursor + 5] as u32) << 8)
        | (track_data[cursor + 6] as u32);
    // At 120 BPM: 60,000,000 / 120 = 500,000 us per beat
    assert_eq!(us_per_beat, 500_000);
    cursor += 7;

    // Meta event 3: Delta 0, Time Signature: 0x00 0xFF 0x58 0x04 0x04 0x02 0x18 0x08
    assert_eq!(
        track_data[cursor], 0x00,
        "Time signature delta time must be 0"
    );
    assert_eq!(
        &track_data[cursor + 1..cursor + 8],
        &[0xFF, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08]
    );
}

#[test]
fn test_smf_note_events_and_mpe_controls() {
    let mol = parse_smiles("Ethanol", "CCO").expect("parse CCO");
    let seq = generate_molecular_rhythm(&mol, 4, 0.0, 0.0, 48, &[]);
    let midi_bytes = build_standard_midi_file(&seq, 120.0, "CCO Track");

    let track_data = &midi_bytes[22..];

    // Scan through track events and collect MIDI messages
    let mut cursor = 0;
    let mut current_tick: u32 = 0;
    let mut note_on_count = 0;
    let mut note_off_count = 0;
    let mut poly_aftertouch_count = 0;
    let mut cc74_count = 0;

    let mut active_notes = std::collections::HashMap::new();

    while cursor < track_data.len() {
        let (delta, vlq_len) = decode_vlq(&track_data[cursor..]);
        cursor += vlq_len;
        current_tick += delta;

        let status = track_data[cursor];
        cursor += 1;

        if status == 0xFF {
            // Meta event
            let meta_type = track_data[cursor];
            cursor += 1;
            let (len, len_bytes) = decode_vlq(&track_data[cursor..]);
            cursor += len_bytes + len as usize;
            if meta_type == 0x2F {
                // End of track
                break;
            }
        } else if (status & 0xF0) == 0x90 {
            // Note On
            let pitch = track_data[cursor];
            let vel = track_data[cursor + 1];
            cursor += 2;
            if vel > 0 {
                note_on_count += 1;
                *active_notes.entry(pitch).or_insert(0) += 1;
            } else {
                // Velocity 0 is Note Off
                note_off_count += 1;
                let count = active_notes.entry(pitch).or_insert(0);
                assert!(*count > 0, "Note Off without Note On for pitch {}", pitch);
                *count -= 1;
            }
        } else if (status & 0xF0) == 0x80 {
            // Note Off
            let pitch = track_data[cursor];
            let _vel = track_data[cursor + 1];
            cursor += 2;
            note_off_count += 1;
            let count = active_notes.entry(pitch).or_insert(0);
            assert!(*count > 0, "Note Off without Note On for pitch {}", pitch);
            *count -= 1;
        } else if (status & 0xF0) == 0xA0 {
            // Polyphonic Aftertouch (Pressure)
            let _pitch = track_data[cursor];
            let press = track_data[cursor + 1];
            cursor += 2;
            poly_aftertouch_count += 1;
            assert!(press <= 127);
        } else if (status & 0xF0) == 0xB0 {
            // Control Change (Timbre CC 74)
            let cc_num = track_data[cursor];
            let cc_val = track_data[cursor + 1];
            cursor += 2;
            if cc_num == 74 {
                cc74_count += 1;
                assert!(cc_val <= 127);
            }
        } else {
            panic!("Unexpected MIDI status byte: 0x{:02X}", status);
        }
    }

    assert_eq!(note_on_count, seq.hits.len(), "Each hit must emit Note On");
    assert_eq!(
        note_off_count,
        seq.hits.len(),
        "Each hit must emit Note Off"
    );
    assert_eq!(
        poly_aftertouch_count,
        seq.hits.len(),
        "Each hit must emit PolyAftertouch"
    );
    assert_eq!(cc74_count, seq.hits.len(), "Each hit must emit CC74 Timbre");

    // All notes must have been closed
    for (pitch, count) in active_notes {
        assert_eq!(count, 0, "Unclosed note on pitch {}", pitch);
    }
    assert!(current_tick > 0, "Total tick duration must be non-zero");
}

#[test]
fn test_smf_empty_sequence() {
    let empty_seq = RhythmSequence {
        total_bars: 1,
        hits: Vec::new(),
    };
    let midi_bytes = build_standard_midi_file(&empty_seq, 120.0, "Empty");

    assert_eq!(&midi_bytes[0..4], b"MThd");
    assert_eq!(&midi_bytes[14..18], b"MTrk");
    assert_eq!(&midi_bytes[midi_bytes.len() - 3..], &[0xFF, 0x2F, 0x00]);
}

#[test]
fn test_vlq_and_chronological_ordering() {
    let mol = parse_smiles("Benzene", "c1ccccc1").expect("parse benzene");
    let seq = generate_molecular_rhythm(&mol, 2, 0.0, 0.0, 48, &[]);
    assert!(seq.total_bars >= 3);

    let midi_bytes = build_standard_midi_file(&seq, 140.0, "Benzene");
    let track_data = &midi_bytes[22..];

    let mut cursor = 0;
    let mut last_tick: u32 = 0;
    let mut current_tick: u32 = 0;

    while cursor < track_data.len() {
        let (delta, vlq_len) = decode_vlq(&track_data[cursor..]);
        cursor += vlq_len;
        current_tick += delta;

        assert!(
            current_tick >= last_tick,
            "Ticks must be monotonically increasing"
        );
        last_tick = current_tick;

        let status = track_data[cursor];
        cursor += 1;

        if status == 0xFF {
            let meta_type = track_data[cursor];
            cursor += 1;
            let (len, len_bytes) = decode_vlq(&track_data[cursor..]);
            cursor += len_bytes + len as usize;
            if meta_type == 0x2F {
                break;
            }
        } else if (status & 0xF0) == 0x90
            || (status & 0xF0) == 0x80
            || (status & 0xF0) == 0xA0
            || (status & 0xF0) == 0xB0
        {
            cursor += 2;
        }
    }
}
