use std::fs;
use std::path::Path;

use atomic_rhythm_core::chem::smiles::parse_smiles;
use atomic_rhythm_core::midi::build_standard_midi_file_with_excitation;
use atomic_rhythm_core::rhythm::pattern::generate_molecular_rhythm;
use atomic_rhythm_core::DEFAULT_SCALE_NOTES;

pub struct DemoClipConfig {
    pub file_name: &'static str,
    pub title: &'static str,
    pub smiles: &'static str,
    pub bpm: f32,
    pub root_note: u8,
    pub excitation: f32,
    pub atoms_per_bar: usize,
}

pub static DEMO_CLIPS: [DemoClipConfig; 8] = [
    DemoClipConfig {
        file_name: "Testosterone_Gojira_Meshuggah_19_16.mid",
        title: "Testosterone 19/16 Djent",
        smiles: "CC12CCC3C(C1CCC2O)CCC4=CC(=O)CCC34C",
        bpm: 125.0,
        root_note: 37, // Db1 / C#1 Drop C#
        excitation: 0.8,
        atoms_per_bar: 4,
    },
    DemoClipConfig {
        file_name: "MDMA_Prodigy_BigBeat.mid",
        title: "MDMA Big Beat",
        smiles: "CC(NC)CC1=CC2=C(C=C1)OCO2",
        bpm: 136.0,
        root_note: 48, // C2
        excitation: 0.5,
        atoms_per_bar: 4,
    },
    DemoClipConfig {
        file_name: "TNT_Hardcore_Gabber.mid",
        title: "TNT Gabber",
        smiles: "CC1=C(C=C(C=C1[N+](=O)[O-])[N+](=O)[O-])[N+](=O)[O-]",
        bpm: 175.0,
        root_note: 36, // C1
        excitation: 0.9,
        atoms_per_bar: 4,
    },
    DemoClipConfig {
        file_name: "Adrenaline_Industrial_Techno.mid",
        title: "Adrenaline Industrial Techno",
        smiles: "CNC[C@H](O)C1=CC(=C(C=C1)O)O",
        bpm: 140.0,
        root_note: 45, // A1
        excitation: 0.4,
        atoms_per_bar: 4,
    },
    DemoClipConfig {
        file_name: "LSD_Psytrance_Ergoline.mid",
        title: "LSD Ergoline Psytrance",
        smiles: "CCN(CC)C(=O)[C@H]1CN(C)[C@@H]2Cc3c[nH]c4cccc(C2=C1)c34",
        bpm: 145.0,
        root_note: 48, // C2
        excitation: 0.6,
        atoms_per_bar: 4,
    },
    DemoClipConfig {
        file_name: "Morphine_NIN_Industrial.mid",
        title: "Morphine NIN Industrial",
        smiles: "CN1CCC23C4C1CC5=C2C(=C(C=C5)O)OC3C(C=C4)O",
        bpm: 90.0,
        root_note: 38, // D1
        excitation: 0.2,
        atoms_per_bar: 4,
    },
    DemoClipConfig {
        file_name: "Serotonin_Clockwork_Trance.mid",
        title: "Serotonin Clockwork Trance",
        smiles: "C1=CC2=C(C=C1O)C(=CN2)CCN",
        bpm: 138.0,
        root_note: 50, // D2
        excitation: 0.3,
        atoms_per_bar: 3,
    },
    DemoClipConfig {
        file_name: "Glycine_Bonding.mid",
        title: "Glycine Bonding",
        smiles: "NCC(=O)O",
        bpm: 115.0,
        root_note: 60, // C3
        excitation: 0.0,
        atoms_per_bar: 2,
    },
];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = Path::new("presets/bitwig/clips");
    fs::create_dir_all(out_dir)?;

    println!("Generating 8 signature Bitwig demo MIDI clips...");

    for config in &DEMO_CLIPS {
        let mol = parse_smiles(config.title, config.smiles).map_err(|e| {
            format!(
                "Failed to parse SMILES for {}: {} ({})",
                config.title, e, config.smiles
            )
        })?;

        let seq = generate_molecular_rhythm(
            &mol,
            config.atoms_per_bar,
            0.0, // Clean deterministic timing for clip loops
            config.excitation,
            config.root_note,
            &DEFAULT_SCALE_NOTES,
        );

        let midi_bytes = build_standard_midi_file_with_excitation(
            &seq,
            config.bpm,
            config.title,
            config.excitation,
        );

        let out_path = out_dir.join(config.file_name);
        fs::write(&out_path, &midi_bytes)?;

        println!(
            "  -> Generated {} ({} bytes, {} hits, {} bars)",
            config.file_name,
            midi_bytes.len(),
            seq.hits.len(),
            seq.total_bars
        );
    }

    println!("All 8 demo clips successfully exported to presets/bitwig/clips/");
    Ok(())
}
