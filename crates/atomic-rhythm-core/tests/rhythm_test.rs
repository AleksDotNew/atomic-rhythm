use atomic_rhythm_core::chem::smiles::parse_smiles;
use atomic_rhythm_core::rhythm::euclid::generate_euclidean;
use atomic_rhythm_core::rhythm::pattern::{generate_molecular_rhythm, RhythmHit};

#[test]
fn test_euclidean_tresillo() {
    // E(3, 8) = [1, 0, 0, 1, 0, 0, 1, 0]
    let tresillo = generate_euclidean(3, 8, 0);
    assert_eq!(
        tresillo,
        vec![true, false, false, true, false, false, true, false]
    );
}

#[test]
fn test_euclidean_cinquillo() {
    // E(5, 8) = [1, 0, 1, 1, 0, 1, 1, 0]
    let cinquillo = generate_euclidean(5, 8, 0);
    assert_eq!(
        cinquillo,
        vec![true, false, true, true, false, true, true, false]
    );
}

#[test]
fn test_euclidean_bossa_nova() {
    // E(5, 16) = [1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 0]
    let bossa_nova = generate_euclidean(5, 16, 0);
    assert_eq!(
        bossa_nova,
        vec![
            true, false, false, true, false, false, true, false, false, true, false, false, true,
            false, false, false
        ]
    );
}

#[test]
fn test_euclidean_edge_cases_and_rotations() {
    // 0 steps -> empty
    assert_eq!(generate_euclidean(3, 0, 0), Vec::<bool>::new());

    // 0 hits -> all false
    assert_eq!(generate_euclidean(0, 8, 0), vec![false; 8]);

    // hits >= steps -> all true
    assert_eq!(generate_euclidean(8, 8, 0), vec![true; 8]);
    assert_eq!(generate_euclidean(12, 8, 0), vec![true; 8]);

    // Rotation by 1: Tresillo [1, 0, 0, 1, 0, 0, 1, 0] -> [0, 1, 0, 0, 1, 0, 0, 1]
    let rotated_1 = generate_euclidean(3, 8, 1);
    assert_eq!(
        rotated_1,
        vec![false, true, false, false, true, false, false, true]
    );

    // Full rotation wrapping (rotation == steps)
    let rotated_8 = generate_euclidean(3, 8, 8);
    assert_eq!(
        rotated_8,
        vec![true, false, false, true, false, false, true, false]
    );

    // Large rotation (rotation % steps == 2)
    let rotated_10 = generate_euclidean(3, 8, 10);
    let rotated_2 = generate_euclidean(3, 8, 2);
    assert_eq!(rotated_10, rotated_2);
}

#[test]
fn test_molecular_rhythm_empty_molecule() {
    let empty_mol = atomic_rhythm_core::chem::Molecule {
        name: "Empty".to_string(),
        smiles: "".to_string(),
        atoms: vec![],
    };
    let seq = generate_molecular_rhythm(&empty_mol, 2, 0.0, 0.0, 36, &[0, 2, 3, 5, 7, 8, 10]);
    assert_eq!(seq.total_bars, 1);
    assert!(seq.hits.is_empty());
}

#[test]
fn test_molecular_rhythm_single_atom_hydrogen() {
    let hydrogen = parse_smiles("Hydrogen", "[H]").unwrap();
    let seq = generate_molecular_rhythm(&hydrogen, 1, 0.0, 0.0, 36, &[0, 2, 3, 5, 7, 8, 10]);
    assert_eq!(seq.total_bars, 1);
    assert!(!seq.hits.is_empty());

    for hit in &seq.hits {
        assert_eq!(hit.atom_index, 0);
        assert_eq!(hit.symbol, "H");
        assert_eq!(hit.bar_index, 0);
        assert!(hit.step_in_bar < 16);
        assert!(hit.pitch >= 24 && hit.pitch <= 108);
        assert!(hit.velocity >= 0.05 && hit.velocity <= 1.0);
        assert_eq!(hit.duration_ticks, 12); // H mass ~ 1.008 < 4.0
        assert_eq!(hit.shell, 1);
        assert!(!hit.is_accent); // H EN = 2.2 < 3.0
    }
}

#[test]
fn test_molecular_rhythm_simple_molecules_glycine_ethanol() {
    // Glycine: NCC(=O)O (5 atoms: N, C, C, O, O)
    let glycine = parse_smiles("Glycine", "NCC(=O)O").unwrap();
    assert_eq!(glycine.atoms.len(), 5);

    // 2 atoms per bar -> 3 bars: (0,1) in bar 0, (2,3) in bar 1, (4) in bar 2
    let seq = generate_molecular_rhythm(&glycine, 2, 0.0, 0.0, 36, &[0, 2, 3, 5, 7, 8, 10]);
    assert_eq!(seq.total_bars, 3);
    assert!(!seq.hits.is_empty());

    for hit in &seq.hits {
        assert_eq!(hit.bar_index, hit.atom_index / 2);
        assert!(hit.step_in_bar < 16);
        assert!(hit.pitch >= 24 && hit.pitch <= 108);
        assert!(hit.velocity >= 0.05 && hit.velocity <= 1.0);
    }

    // Ethanol: CCO (3 atoms: C, C, O)
    let ethanol = parse_smiles("Ethanol", "CCO").unwrap();
    let eth_seq = generate_molecular_rhythm(&ethanol, 2, 0.0, 0.0, 48, &[0, 2, 4, 5, 7, 9, 11]);
    assert_eq!(eth_seq.total_bars, 2);
    assert!(!eth_seq.hits.is_empty());
}

#[test]
fn test_molecular_rhythm_ring_molecules_benzene_and_testosterone() {
    // Benzene: c1ccccc1 (6 aromatic carbons)
    let benzene = parse_smiles("Benzene", "c1ccccc1").unwrap();
    assert_eq!(benzene.atoms.len(), 6);
    let b_seq = generate_molecular_rhythm(&benzene, 2, 0.0, 0.0, 36, &[0, 2, 3, 5, 7, 8, 10]);
    assert_eq!(b_seq.total_bars, 3);
    assert!(!b_seq.hits.is_empty());

    // Testosterone: CC12CCC3C(C1CCC2O)CCC4=CC(=O)CCC34C (21 atoms)
    let testosterone = parse_smiles("Testosterone", "CC12CCC3C(C1CCC2O)CCC4=CC(=O)CCC34C").unwrap();
    assert_eq!(testosterone.atoms.len(), 21);
    let t_seq = generate_molecular_rhythm(&testosterone, 4, 15.0, 0.2, 36, &[0, 2, 3, 5, 7, 8, 10]);
    assert_eq!(t_seq.total_bars, 21_usize.div_ceil(4)); // 6 bars
    assert!(!t_seq.hits.is_empty());
    for hit in &t_seq.hits {
        assert!(hit.pitch >= 24 && hit.pitch <= 108);
        assert!(hit.velocity >= 0.05 && hit.velocity <= 1.0);
    }
}

#[test]
fn test_molecular_rhythm_pitch_mapping_and_scale_quantization() {
    let glycine = parse_smiles("Glycine", "NCC(=O)O").unwrap();
    let scale = [0, 2, 3, 5, 7, 8, 10]; // Natural minor
    let root = 36;
    let seq = generate_molecular_rhythm(&glycine, 2, 0.0, 0.0, root, &scale);

    for hit in &seq.hits {
        assert!(hit.pitch >= 24 && hit.pitch <= 108);
        let semitones_from_root = (hit.pitch as i32 - root as i32).rem_euclid(12) as u8;
        assert!(
            scale.contains(&semitones_from_root),
            "Pitch {} (semitones: {}) must belong to scale {:?}",
            hit.pitch,
            semitones_from_root,
            scale
        );
    }

    // Default scale when scale_notes is empty
    let seq_default_scale = generate_molecular_rhythm(&glycine, 2, 0.0, 0.0, root, &[]);
    for hit in &seq_default_scale.hits {
        let semitones_from_root = (hit.pitch as i32 - root as i32).rem_euclid(12) as u8;
        assert!(
            scale.contains(&semitones_from_root),
            "Pitch {} must belong to default minor scale",
            hit.pitch
        );
    }
}

#[test]
fn test_electronegativity_velocity_scaling_and_accents() {
    // Glycine: NCC(=O)O has N (EN = 3.04), O (EN = 3.44), and C (EN = 2.55)
    let glycine = parse_smiles("Glycine", "NCC(=O)O").unwrap();
    let seq = generate_molecular_rhythm(&glycine, 5, 0.0, 0.0, 36, &[0, 2, 3, 5, 7, 8, 10]);

    let mut found_accent = false;
    let mut found_non_accent = false;

    for hit in &seq.hits {
        if hit.symbol == "O" || hit.symbol == "N" {
            assert!(
                hit.is_accent,
                "Electronegative atom {} must be accented",
                hit.symbol
            );
            assert!(
                hit.velocity > 0.75,
                "Accented atom {} must have boosted velocity > 0.75, got {}",
                hit.symbol,
                hit.velocity
            );
            found_accent = true;
        } else if hit.symbol == "C" {
            assert!(!hit.is_accent, "Carbon (EN = 2.55) should not be accented");
            assert!(
                (hit.velocity - 0.75).abs() < 1e-4,
                "Carbon without temperature should have base velocity 0.75, got {}",
                hit.velocity
            );
            found_non_accent = true;
        }
    }
    assert!(found_accent && found_non_accent);

    // Test low electronegativity atom: Sodium Chloride [Na+].[Cl-]
    let nacl = parse_smiles("NaCl", "[Na+].[Cl-]").unwrap();
    let nacl_seq = generate_molecular_rhythm(&nacl, 2, 0.0, 0.0, 36, &[0, 2, 3, 5, 7, 8, 10]);
    let na_hits: Vec<&RhythmHit> = nacl_seq.hits.iter().filter(|h| h.symbol == "Na").collect();
    assert!(!na_hits.is_empty());
    for h in na_hits {
        assert!(!h.is_accent);
        assert!(
            h.velocity < 0.75,
            "Sodium (EN = 0.93) must have soft attack (< 0.75), got {}",
            h.velocity
        );
    }
}

#[test]
fn test_temperature_humanization() {
    let glycine = parse_smiles("Glycine", "NCC(=O)O").unwrap();

    // T = 0.0 is strictly deterministic
    let seq_t0_a = generate_molecular_rhythm(&glycine, 2, 0.0, 0.0, 36, &[0, 2, 3, 5, 7, 8, 10]);
    let seq_t0_b = generate_molecular_rhythm(&glycine, 2, 0.0, 0.0, 36, &[0, 2, 3, 5, 7, 8, 10]);
    assert_eq!(seq_t0_a.hits, seq_t0_b.hits);

    // T = 25.0 introduces subtle variation across hits while keeping them valid
    let seq_t25 = generate_molecular_rhythm(&glycine, 2, 25.0, 0.0, 36, &[0, 2, 3, 5, 7, 8, 10]);
    let diff_count = seq_t0_a
        .hits
        .iter()
        .zip(seq_t25.hits.iter())
        .filter(|(h0, h25)| (h0.velocity - h25.velocity).abs() > 1e-5)
        .count();
    assert!(diff_count > 0, "Temperature > 0 must vary velocities");

    for hit in &seq_t25.hits {
        assert!(hit.velocity >= 0.05 && hit.velocity <= 1.0);
    }
}

#[test]
fn test_excitation_effects() {
    let glycine = parse_smiles("Glycine", "NCC(=O)O").unwrap();

    let seq_ground = generate_molecular_rhythm(&glycine, 2, 0.0, 0.0, 36, &[0, 2, 3, 5, 7, 8, 10]);
    let seq_excited = generate_molecular_rhythm(&glycine, 2, 0.0, 1.0, 36, &[0, 2, 3, 5, 7, 8, 10]);

    // Excitation increases or maintains hit count
    assert!(
        seq_excited.hits.len() >= seq_ground.hits.len(),
        "Excited hits ({}) should be >= ground hits ({})",
        seq_excited.hits.len(),
        seq_ground.hits.len()
    );

    // Excitation shifts pitches upward
    let avg_ground_pitch: f32 =
        seq_ground.hits.iter().map(|h| h.pitch as f32).sum::<f32>() / seq_ground.hits.len() as f32;
    let avg_excited_pitch: f32 = seq_excited.hits.iter().map(|h| h.pitch as f32).sum::<f32>()
        / seq_excited.hits.len() as f32;

    assert!(
        avg_excited_pitch > avg_ground_pitch,
        "Excited average pitch ({}) must exceed ground average pitch ({})",
        avg_excited_pitch,
        avg_ground_pitch
    );
}
