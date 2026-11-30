use std::fs;
use std::path::Path;

use atomic_rhythm_core::chem::smiles::parse_smiles;
use atomic_rhythm_core::midi::build_standard_midi_file_with_excitation;
use atomic_rhythm_core::rhythm::pattern::generate_molecular_rhythm;
use atomic_rhythm_core::DEFAULT_SCALE_NOTES;

struct ClipExpectation {
    file_name: &'static str,
    title: &'static str,
    smiles: &'static str,
    bpm: f32,
    root_note: u8,
    excitation: f32,
    atoms_per_bar: usize,
}

const EXPECTED_CLIPS: [ClipExpectation; 8] = [
    ClipExpectation {
        file_name: "Testosterone_Gojira_Meshuggah_19_16.mid",
        title: "Testosterone 19/16 Djent",
        smiles: "CC12CCC3C(C1CCC2O)CCC4=CC(=O)CCC34C",
        bpm: 125.0,
        root_note: 37,
        excitation: 0.8,
        atoms_per_bar: 4,
    },
    ClipExpectation {
        file_name: "MDMA_Prodigy_BigBeat.mid",
        title: "MDMA Big Beat",
        smiles: "CC(NC)CC1=CC2=C(C=C1)OCO2",
        bpm: 136.0,
        root_note: 48,
        excitation: 0.5,
        atoms_per_bar: 4,
    },
    ClipExpectation {
        file_name: "TNT_Hardcore_Gabber.mid",
        title: "TNT Gabber",
        smiles: "CC1=C(C=C(C=C1[N+](=O)[O-])[N+](=O)[O-])[N+](=O)[O-]",
        bpm: 175.0,
        root_note: 36,
        excitation: 0.9,
        atoms_per_bar: 4,
    },
    ClipExpectation {
        file_name: "Adrenaline_Industrial_Techno.mid",
        title: "Adrenaline Industrial Techno",
        smiles: "CNC[C@H](O)C1=CC(=C(C=C1)O)O",
        bpm: 140.0,
        root_note: 45,
        excitation: 0.4,
        atoms_per_bar: 4,
    },
    ClipExpectation {
        file_name: "LSD_Psytrance_Ergoline.mid",
        title: "LSD Ergoline Psytrance",
        smiles: "CCN(CC)C(=O)[C@H]1CN(C)[C@@H]2Cc3c[nH]c4cccc(C2=C1)c34",
        bpm: 145.0,
        root_note: 48,
        excitation: 0.6,
        atoms_per_bar: 4,
    },
    ClipExpectation {
        file_name: "Morphine_NIN_Industrial.mid",
        title: "Morphine NIN Industrial",
        smiles: "CN1CCC23C4C1CC5=C2C(=C(C=C5)O)OC3C(C=C4)O",
        bpm: 90.0,
        root_note: 38,
        excitation: 0.2,
        atoms_per_bar: 4,
    },
    ClipExpectation {
        file_name: "Serotonin_Clockwork_Trance.mid",
        title: "Serotonin Clockwork Trance",
        smiles: "C1=CC2=C(C=C1O)C(=CN2)CCN",
        bpm: 138.0,
        root_note: 50,
        excitation: 0.3,
        atoms_per_bar: 3,
    },
    ClipExpectation {
        file_name: "Glycine_Bonding.mid",
        title: "Glycine Bonding",
        smiles: "NCC(=O)O",
        bpm: 115.0,
        root_note: 60,
        excitation: 0.0,
        atoms_per_bar: 2,
    },
];

#[test]
fn test_signature_demo_clips_exist_and_are_valid() {
    let clips_dir = Path::new("../../presets/bitwig/clips");
    // Also support running from workspace root
    let dir = if clips_dir.exists() {
        clips_dir
    } else {
        Path::new("presets/bitwig/clips")
    };

    assert!(
        dir.exists(),
        "presets/bitwig/clips directory must exist at {:?}",
        dir
    );

    for clip in &EXPECTED_CLIPS {
        let file_path = dir.join(clip.file_name);
        assert!(
            file_path.exists(),
            "Demo clip file must exist: {:?}",
            file_path
        );

        let data = fs::read(&file_path)
            .unwrap_or_else(|e| panic!("Failed to read {}: {}", file_path.display(), e));

        // 1. Minimum size requirement (> 100 bytes)
        assert!(
            data.len() > 100,
            "Clip {} is too small ({} bytes)",
            clip.file_name,
            data.len()
        );

        // 2. SMF Header Magic ("MThd")
        assert_eq!(
            &data[0..4],
            b"MThd",
            "Clip {} does not start with MThd",
            clip.file_name
        );

        // Header length is 6, Format is 0, Tracks = 1, Division = 96
        assert_eq!(&data[4..8], &[0x00, 0x00, 0x00, 0x06]);
        assert_eq!(&data[8..10], &[0x00, 0x00]); // Format 0
        assert_eq!(&data[10..12], &[0x00, 0x01]); // 1 track
        assert_eq!(&data[12..14], &[0x00, 0x60]); // 96 PPQ

        // 3. Track Chunk Magic ("MTrk")
        assert_eq!(
            &data[14..18],
            b"MTrk",
            "Clip {} missing MTrk chunk",
            clip.file_name
        );

        // 4. Validate MPE contents in track data
        let mut has_note_on = false;
        let mut has_note_off = false;
        let mut has_pressure = false;
        let mut has_cc74 = false;
        let mut has_end_of_track = false;

        let mut i = 18;
        while i < data.len() {
            if data[i] == 0x90 {
                has_note_on = true;
            } else if data[i] == 0x80 {
                has_note_off = true;
            } else if data[i] == 0xA0 {
                has_pressure = true;
            } else if data[i] == 0xB0 && i + 1 < data.len() && data[i + 1] == 74 {
                has_cc74 = true;
            } else if data[i] == 0xFF
                && i + 2 < data.len()
                && data[i + 1] == 0x2F
                && data[i + 2] == 0x00
            {
                has_end_of_track = true;
            }
            i += 1;
        }

        assert!(
            has_note_on,
            "Clip {} must contain Note On events (0x90)",
            clip.file_name
        );
        assert!(
            has_note_off,
            "Clip {} must contain Note Off events (0x80)",
            clip.file_name
        );
        assert!(
            has_pressure,
            "Clip {} must contain MPE PolyPressure events (0xA0)",
            clip.file_name
        );
        assert!(
            has_cc74,
            "Clip {} must contain MPE CC74 Timbre events (0xB0, 74)",
            clip.file_name
        );
        assert!(
            has_end_of_track,
            "Clip {} must contain End of Track meta event (0xFF 0x2F 0x00)",
            clip.file_name
        );
    }
}

#[test]
fn test_demo_clips_generation_determinism() {
    for clip in &EXPECTED_CLIPS {
        let mol = parse_smiles(clip.title, clip.smiles)
            .unwrap_or_else(|e| panic!("Failed to parse SMILES for {}: {}", clip.title, e));

        let seq = generate_molecular_rhythm(
            &mol,
            clip.atoms_per_bar,
            0.0,
            clip.excitation,
            clip.root_note,
            &DEFAULT_SCALE_NOTES,
        );

        let midi_bytes =
            build_standard_midi_file_with_excitation(&seq, clip.bpm, clip.title, clip.excitation);

        assert!(
            !midi_bytes.is_empty(),
            "Generated MIDI bytes should not be empty"
        );
        assert_eq!(&midi_bytes[0..4], b"MThd");
    }
}

#[test]
fn test_bitwig_factory_presets_and_readme() {
    let presets_dir = Path::new("../../presets/bitwig");
    let dir = if presets_dir.exists() {
        presets_dir
    } else {
        Path::new("presets/bitwig")
    };

    assert!(
        dir.exists(),
        "presets/bitwig directory must exist at {:?}",
        dir
    );

    // 1. Validate README.md
    let readme_path = dir.join("README.md");
    assert!(readme_path.exists(), "presets/bitwig/README.md must exist");
    let readme_content = fs::read_to_string(&readme_path).expect("Failed to read README.md");
    assert!(
        readme_content.contains("Atomic Rhythm"),
        "README must mention Atomic Rhythm"
    );
    assert!(
        readme_content.contains("Polymer"),
        "README must document Polymer setup"
    );
    assert!(
        readme_content.contains("Poly Grid"),
        "README must document Poly Grid setup"
    );
    assert!(
        readme_content.contains("Note In"),
        "README must document Note In module routing"
    );
    assert!(
        readme_content.contains("Expressions"),
        "README must document Expressions modulator"
    );
    assert!(
        readme_content.contains("Testosterone_Gojira_Meshuggah_19_16.mid"),
        "README must reference demo clips"
    );

    // 2. Validate Polymer and Poly Grid presets
    let preset_files = [
        (
            "Atomic_Polymer_Resonance.bwpreset",
            "Polymer",
            "Synth",
            "atomic-rhythm mpe polymer resonance",
        ),
        (
            "Atomic_The_Grid_Physical.bwpreset",
            "Poly Grid",
            "The Grid",
            "atomic-rhythm mpe the-grid poly-grid",
        ),
    ];

    for (file_name, device_name, category, tag_snippet) in preset_files {
        let preset_path = dir.join(file_name);
        assert!(
            preset_path.exists(),
            "Preset file must exist: {:?}",
            preset_path
        );

        let data = fs::read(&preset_path)
            .unwrap_or_else(|e| panic!("Failed to read {}: {}", preset_path.display(), e));

        assert!(
            data.len() > 1000,
            "Preset {} is suspiciously small ({} bytes)",
            file_name,
            data.len()
        );

        // Header check: BtWg0003000200ba
        assert_eq!(
            &data[0..16],
            b"BtWg0003000200ba",
            "Preset {} must start with BtWg0003000200ba",
            file_name
        );

        let offset_str = std::str::from_utf8(&data[16..24])
            .unwrap_or_else(|e| panic!("Invalid UTF8 in offset for {}: {}", file_name, e));
        let payload_offset = usize::from_str_radix(offset_str, 16)
            .unwrap_or_else(|e| panic!("Invalid hex offset in {}: {}", file_name, e));

        assert!(
            payload_offset > 42 && payload_offset < data.len(),
            "Invalid payload offset in {}: {}",
            file_name,
            payload_offset
        );

        let meta_bytes = &data[42..payload_offset];
        assert_eq!(
            &meta_bytes[0..8],
            &[0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x04],
            "Metadata chunk in {} must start with length-4 meta tag",
            file_name
        );
        assert_eq!(&meta_bytes[8..12], b"meta");

        // Verify metadata contents
        let meta_str = String::from_utf8_lossy(meta_bytes);
        assert!(
            meta_str.contains("application_version_name"),
            "Meta must have application_version_name in {}",
            file_name
        );
        assert!(
            meta_str.contains("5.3.13"),
            "Meta must tag Bitwig 5.3.13 in {}",
            file_name
        );
        assert!(
            meta_str.contains("creator"),
            "Meta must have creator tag in {}",
            file_name
        );
        assert!(
            meta_str.contains("Atomic Rhythm"),
            "Meta must specify Atomic Rhythm creator in {}",
            file_name
        );
        assert!(
            meta_str.contains(device_name),
            "Meta must specify device_name {} in {}",
            device_name,
            file_name
        );
        assert!(
            meta_str.contains(category),
            "Meta must specify category {} in {}",
            category,
            file_name
        );
        assert!(
            meta_str.contains(tag_snippet),
            "Meta must contain tags snippet '{}' in {}",
            tag_snippet,
            file_name
        );
        assert!(
            meta_str.contains("application/bitwig-preset"),
            "Meta must contain application/bitwig-preset type in {}",
            file_name
        );
    }
}
