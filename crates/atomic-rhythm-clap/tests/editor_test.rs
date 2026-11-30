use std::fs;
use std::sync::Arc;

use atomic_rhythm_clap::editor::{
    create_editor, export_drag_midi, format_chemical_formula, get_active_molecule,
    get_current_sequence, DRAG_MIDI_FILE_PATH,
};
use atomic_rhythm_clap::params::{AtomicRhythmParams, PlaybackMode, ScaleOption};
use atomic_rhythm_core::chem::{parse_smiles, ParsedAtom};

#[test]
fn test_editor_creation_and_default_state() {
    let params = Arc::new(AtomicRhythmParams::default());

    // Window dimensions must match the specified 680x520 default
    assert_eq!(
        params.editor_state.size(),
        (680, 520),
        "Editor initial dimensions must be 680x520"
    );

    // create_editor must successfully return a valid Box<dyn Editor>
    let editor = create_editor(params.clone());
    assert!(
        editor.is_some(),
        "create_editor must return Some(Box<dyn Editor>)"
    );
}

#[test]
fn test_editor_active_molecule_preset() {
    let params = Arc::new(AtomicRhythmParams::default());
    let mol = get_active_molecule(&params);

    assert_eq!(mol.name, "Hydrogen (Protium)");
    assert_eq!(mol.smiles, "[H]");
    assert_eq!(mol.atoms.len(), 1);
}

#[test]
fn test_editor_custom_smiles_validation_and_apply() {
    let params = Arc::new(AtomicRhythmParams::default());

    // Valid SMILES: Aspirin
    let aspirin_smiles = "CC(=O)Oc1ccccc1C(=O)O";
    let parsed = parse_smiles("Custom", aspirin_smiles);
    assert!(parsed.is_ok(), "Aspirin SMILES must parse successfully");
    let aspirin_mol = parsed.unwrap();
    assert_eq!(aspirin_mol.atoms.len(), 13);

    // Apply to params
    *params.custom_smiles.write() = Some(aspirin_smiles.to_string());

    let active_mol = get_active_molecule(&params);
    assert_eq!(active_mol.name, "Custom");
    assert_eq!(active_mol.atoms.len(), 13);
    assert_eq!(active_mol.smiles, aspirin_smiles);

    let formula = format_chemical_formula(&active_mol.atoms);
    assert_eq!(formula, "C9O4");

    // Invalid SMILES: syntax error
    let invalid_smiles = "INVALID((C=O";
    let invalid_result = parse_smiles("Custom", invalid_smiles);
    assert!(
        invalid_result.is_err(),
        "Malformed SMILES must produce parse error"
    );

    // Reset to preset
    *params.custom_smiles.write() = None;
    let reset_mol = get_active_molecule(&params);
    assert_eq!(reset_mol.name, "Hydrogen (Protium)");
}

#[test]
fn test_editor_chemical_formula_formatting() {
    assert_eq!(format_chemical_formula(&[]), "Empty");

    // Water: H2O
    let water_atoms = vec![
        ParsedAtom {
            symbol: "O".to_string(),
            atomic_number: 8,
            valence: 2,
            connections: vec![1, 2],
            shell: 2,
            mass: 15.999,
            electronegativity: 3.44,
        },
        ParsedAtom {
            symbol: "H".to_string(),
            atomic_number: 1,
            valence: 1,
            connections: vec![0],
            shell: 1,
            mass: 1.008,
            electronegativity: 2.20,
        },
        ParsedAtom {
            symbol: "H".to_string(),
            atomic_number: 1,
            valence: 1,
            connections: vec![0],
            shell: 1,
            mass: 1.008,
            electronegativity: 2.20,
        },
    ];
    assert_eq!(format_chemical_formula(&water_atoms), "H2O");

    // Caffeine: parsed heavy atoms are C8N4O2
    let caffeine = parse_smiles("Caffeine", "CN1C=NC2=C1C(=O)N(C(=O)N2C)C").unwrap();
    assert_eq!(format_chemical_formula(&caffeine.atoms), "C8N4O2");
}

#[test]
fn test_editor_sequence_generation_for_views() {
    let params = Arc::new(AtomicRhythmParams::default());

    // Sequential mode sequence
    let (mol_seq, seq) = get_current_sequence(&params);
    assert_eq!(mol_seq.name, "Hydrogen (Protium)");
    assert!(!seq.hits.is_empty());
    assert_eq!(seq.total_bars, 1);

    // Overlay mode sequence with Caffeine
    let params_overlay = Arc::new(AtomicRhythmParams::new(
        0,
        20.0,
        0.0,
        2,
        36,
        ScaleOption::Dorian,
        0.8,
        PlaybackMode::Overlay,
    ));
    *params_overlay.custom_smiles.write() = Some("CN1C=NC2=C1C(=O)N(C(=O)N2C)C".to_string());

    let (mol_overlay, seq_overlay) = get_current_sequence(&params_overlay);
    assert_eq!(mol_overlay.name, "Custom");
    assert_eq!(mol_overlay.atoms.len(), 14);
    assert_eq!(seq_overlay.total_bars, 1);
    assert!(!seq_overlay.hits.is_empty());
}

#[test]
fn test_midi_clip_export_to_file() {
    let params = Arc::new(AtomicRhythmParams::default());

    // Clean up any pre-existing export file
    let _ = fs::remove_file(DRAG_MIDI_FILE_PATH);

    // Export MIDI
    let export_res = export_drag_midi(&params);
    assert!(export_res.is_ok(), "export_drag_midi must succeed");
    let status_msg = export_res.unwrap();
    assert_eq!(
        status_msg,
        format!("MIDI clip exported to {}", DRAG_MIDI_FILE_PATH)
    );

    // Verify file exists on disk
    let metadata = fs::metadata(DRAG_MIDI_FILE_PATH)
        .expect("Exported MIDI file must exist at /tmp/atomic_rhythm_drag.mid");
    assert!(metadata.is_file());
    assert!(metadata.len() > 22, "MIDI file must have non-trivial size");

    // Read and validate binary SMF format 0 contents
    let bytes = fs::read(DRAG_MIDI_FILE_PATH).expect("Must read exported MIDI file");

    // Header Chunk
    assert_eq!(
        &bytes[0..4],
        b"MThd",
        "SMF must start with MThd header chunk"
    );
    assert_eq!(&bytes[4..8], &[0, 0, 0, 6], "Header length must be 6 bytes");
    assert_eq!(
        &bytes[8..10],
        &[0, 0],
        "SMF format must be 0 (single track)"
    );
    assert_eq!(&bytes[10..12], &[0, 1], "Track count must be 1");
    assert_eq!(
        &bytes[12..14],
        &[0, 96],
        "Division must be 96 ticks per quarter note (PPQ = 96)"
    );

    // Track Chunk
    assert_eq!(
        &bytes[14..18],
        b"MTrk",
        "Second chunk must be MTrk track chunk"
    );
    let track_len = u32::from_be_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]) as usize;
    assert_eq!(
        bytes.len(),
        14 + 8 + track_len,
        "Total file length must equal header + track chunk header + track data"
    );

    // Track data must contain Note On (0x90), PolyPressure (0xA0), CC74 (0xB0), and Note Off (0x80)
    let track_data = &bytes[22..];
    assert!(
        track_data.windows(2).any(|w| w[0] == 0x90),
        "Track data must contain Note On (0x90)"
    );
    assert!(
        track_data.windows(2).any(|w| w[0] == 0xA0),
        "Track data must contain PolyPressure (0xA0)"
    );
    assert!(
        track_data.windows(2).any(|w| w[0] == 0xB0 && w[1] == 74),
        "Track data must contain CC 74 Timbre"
    );
    assert!(
        track_data.windows(2).any(|w| w[0] == 0x80),
        "Track data must contain Note Off (0x80)"
    );

    // Must end with End of Track meta event: 0xFF 0x2F 0x00
    assert!(
        track_data.windows(3).any(|w| w == [0xFF, 0x2F, 0x00]),
        "Track data must end with End of Track meta event"
    );
}
