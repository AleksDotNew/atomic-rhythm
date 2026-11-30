use atomic_rhythm_core::chem::presets::{find_preset_by_id, get_canonical_presets};
use atomic_rhythm_core::chem::smiles::parse_smiles;

#[test]
fn test_simple_linear_molecules() {
    // Ethanol CCO
    let ethanol = parse_smiles("Ethanol", "CCO").expect("Ethanol should parse");
    assert_eq!(ethanol.name, "Ethanol");
    assert_eq!(ethanol.smiles, "CCO");
    assert_eq!(ethanol.atoms.len(), 3);
    assert_eq!(ethanol.atoms[0].symbol, "C");
    assert_eq!(ethanol.atoms[1].symbol, "C");
    assert_eq!(ethanol.atoms[2].symbol, "O");

    assert_eq!(ethanol.atoms[0].atomic_number, 6);
    assert_eq!(ethanol.atoms[1].atomic_number, 6);
    assert_eq!(ethanol.atoms[2].atomic_number, 8);

    // Bidirectional connections: 0 <-> 1 <-> 2
    assert_eq!(ethanol.atoms[0].connections, vec![1]);
    assert_eq!(ethanol.atoms[1].connections, vec![0, 2]);
    assert_eq!(ethanol.atoms[2].connections, vec![1]);

    // Water O (implicit hydrogens not expanded into atoms in core)
    let water = parse_smiles("Water", "O").expect("Water should parse");
    assert_eq!(water.atoms.len(), 1);
    assert_eq!(water.atoms[0].symbol, "O");
    assert_eq!(water.atoms[0].atomic_number, 8);
    assert!(water.atoms[0].connections.is_empty());

    // Methane C
    let methane = parse_smiles("Methane", "C").expect("Methane should parse");
    assert_eq!(methane.atoms.len(), 1);
    assert_eq!(methane.atoms[0].symbol, "C");
    assert_eq!(methane.atoms[0].valence, 4);
    assert_eq!(methane.atoms[0].shell, 2);
}

#[test]
fn test_branched_molecules() {
    // Isobutane CC(C)C
    let isobutane = parse_smiles("Isobutane", "CC(C)C").expect("Isobutane should parse");
    assert_eq!(isobutane.atoms.len(), 4);
    // Atom 0: C
    // Atom 1: C (connected to 0, 2, 3)
    // Atom 2: C (branch, connected to 1)
    // Atom 3: C (connected to 1)
    assert_eq!(isobutane.atoms[0].connections, vec![1]);
    assert_eq!(isobutane.atoms[1].connections, vec![0, 2, 3]);
    assert_eq!(isobutane.atoms[2].connections, vec![1]);
    assert_eq!(isobutane.atoms[3].connections, vec![1]);

    // Acetone CC(=O)C
    let acetone = parse_smiles("Acetone", "CC(=O)C").expect("Acetone should parse");
    assert_eq!(acetone.atoms.len(), 4);
    assert_eq!(acetone.atoms[0].symbol, "C");
    assert_eq!(acetone.atoms[1].symbol, "C");
    assert_eq!(acetone.atoms[2].symbol, "O");
    assert_eq!(acetone.atoms[3].symbol, "C");

    assert_eq!(acetone.atoms[1].connections, vec![0, 2, 3]);
    assert_eq!(acetone.atoms[2].connections, vec![1]);
}

#[test]
fn test_cyclic_molecules_and_aromatic_rings() {
    // Cyclohexane C1CCCCC1
    let cyclohexane = parse_smiles("Cyclohexane", "C1CCCCC1").expect("Cyclohexane should parse");
    assert_eq!(cyclohexane.atoms.len(), 6);
    for atom in &cyclohexane.atoms {
        assert_eq!(atom.symbol, "C");
        assert_eq!(atom.connections.len(), 2);
    }
    // Ring closure connects 0 and 5
    assert!(cyclohexane.atoms[0].connections.contains(&1));
    assert!(cyclohexane.atoms[0].connections.contains(&5));
    assert!(cyclohexane.atoms[5].connections.contains(&4));
    assert!(cyclohexane.atoms[5].connections.contains(&0));

    // Benzene c1ccccc1 (aromatic lowercase)
    let benzene = parse_smiles("Benzene", "c1ccccc1").expect("Benzene should parse");
    assert_eq!(benzene.atoms.len(), 6);
    for atom in &benzene.atoms {
        assert_eq!(atom.symbol, "C");
        assert_eq!(atom.atomic_number, 6);
        assert_eq!(atom.connections.len(), 2);
    }
    assert!(benzene.atoms[0].connections.contains(&1));
    assert!(benzene.atoms[0].connections.contains(&5));

    // Kekule Benzene C1=CC=CC=C1
    let benzene_kekule =
        parse_smiles("Benzene", "C1=CC=CC=C1").expect("Kekule benzene should parse");
    assert_eq!(benzene_kekule.atoms.len(), 6);
}

#[test]
fn test_multiple_and_fused_rings() {
    // Naphthalene c1ccc2ccccc2c1 (10 carbons, fused 6-6 rings)
    let naphthalene =
        parse_smiles("Naphthalene", "c1ccc2ccccc2c1").expect("Naphthalene should parse");
    assert_eq!(naphthalene.atoms.len(), 10);
    for atom in &naphthalene.atoms {
        assert_eq!(atom.symbol, "C");
        assert_eq!(atom.atomic_number, 6);
    }
    // Bridgehead carbons (atoms 3 and 8 in standard SMILES indexing) have 3 connections
    let bridgeheads = naphthalene
        .atoms
        .iter()
        .filter(|a| a.connections.len() == 3)
        .count();
    assert_eq!(bridgeheads, 2);

    // Two-digit ring closures %10
    let two_digit = parse_smiles("Ring10", "C%10CCCC%10").expect("Two-digit ring should parse");
    assert_eq!(two_digit.atoms.len(), 5);
    assert!(two_digit.atoms[0].connections.contains(&4));
    assert!(two_digit.atoms[4].connections.contains(&0));
}

#[test]
fn test_bracketed_atoms_and_isotopes() {
    // Hydrogen [H]
    let h = parse_smiles("H", "[H]").expect("[H] should parse");
    assert_eq!(h.atoms.len(), 1);
    assert_eq!(h.atoms[0].symbol, "H");
    assert_eq!(h.atoms[0].atomic_number, 1);
    assert!((h.atoms[0].mass - 1.008).abs() < 0.05);

    // Deuterium [2H]
    let d = parse_smiles("D", "[2H]").expect("[2H] should parse");
    assert_eq!(d.atoms.len(), 1);
    assert_eq!(d.atoms[0].symbol, "H");
    assert_eq!(d.atoms[0].atomic_number, 1);
    assert!((d.atoms[0].mass - 2.0).abs() < 0.1);

    // Carbon-14 [14C]
    let c14 = parse_smiles("C-14", "[14C]").expect("[14C] should parse");
    assert_eq!(c14.atoms.len(), 1);
    assert_eq!(c14.atoms[0].symbol, "C");
    assert!((c14.atoms[0].mass - 14.0).abs() < 0.1);

    // Sodium cation [Na+]
    let na = parse_smiles("Sodium", "[Na+]").expect("[Na+] should parse");
    assert_eq!(na.atoms.len(), 1);
    assert_eq!(na.atoms[0].symbol, "Na");
    assert_eq!(na.atoms[0].atomic_number, 11);

    // Oxide anion [O-]
    let o_minus = parse_smiles("O-", "[O-]").expect("[O-] should parse");
    assert_eq!(o_minus.atoms.len(), 1);
    assert_eq!(o_minus.atoms[0].symbol, "O");

    // Diatomic hydrogen [H][H]
    let h2 = parse_smiles("H2", "[H][H]").expect("[H][H] should parse");
    assert_eq!(h2.atoms.len(), 2);
    assert_eq!(h2.atoms[0].connections, vec![1]);
    assert_eq!(h2.atoms[1].connections, vec![0]);
}

#[test]
fn test_disconnected_components() {
    // Salt NaCl [Na+].[Cl-]
    let nacl = parse_smiles("NaCl", "[Na+].[Cl-]").expect("NaCl should parse");
    assert_eq!(nacl.atoms.len(), 2);
    assert_eq!(nacl.atoms[0].symbol, "Na");
    assert_eq!(nacl.atoms[1].symbol, "Cl");
    assert!(nacl.atoms[0].connections.is_empty());
    assert!(nacl.atoms[1].connections.is_empty());

    // Benzene + Na+
    let mixture = parse_smiles("Mixture", "c1ccccc1.[Na+]").expect("Mixture should parse");
    assert_eq!(mixture.atoms.len(), 7);
    assert_eq!(mixture.atoms[6].symbol, "Na");
    assert!(mixture.atoms[6].connections.is_empty());
    assert_eq!(mixture.atoms[0].connections.len(), 2);
}

#[test]
fn test_preset_catalogue_integrity() {
    let presets = get_canonical_presets();
    assert!(
        presets.len() >= 69,
        "Preset catalogue must contain all canonical molecules, got {}",
        presets.len()
    );

    // Verify key landmark molecules are present
    let landmark_ids = [
        "testosterone",
        "mdma",
        "caffeine",
        "atp",
        "tnt",
        "adrenaline",
        "ethanol",
        "benzene",
        "glucose",
        "lsd",
        "psilocybin",
    ];

    for id in &landmark_ids {
        let preset = find_preset_by_id(id);
        assert!(preset.is_some(), "Landmark preset '{}' must exist", id);
    }

    // Every preset must parse into a valid Molecule without error
    for preset in presets {
        let mol = parse_smiles(preset.name, preset.smiles).unwrap_or_else(|e| {
            panic!(
                "Failed to parse preset '{}' (id: '{}', smiles: '{}'): {}",
                preset.name, preset.id, preset.smiles, e
            )
        });

        assert!(
            !mol.atoms.is_empty(),
            "Preset '{}' resulted in 0 atoms",
            preset.name
        );

        for (i, atom) in mol.atoms.iter().enumerate() {
            assert!(
                atom.atomic_number > 0 && atom.atomic_number <= 118,
                "Preset '{}' atom {} has invalid Z={}",
                preset.name,
                i,
                atom.atomic_number
            );
            assert!(
                atom.mass > 0.0,
                "Preset '{}' atom {} has invalid mass={}",
                preset.name,
                i,
                atom.mass
            );
            assert!(
                atom.shell >= 1 && atom.shell <= 7,
                "Preset '{}' atom {} has invalid shell={}",
                preset.name,
                i,
                atom.shell
            );

            // Verify bidirectional connections symmetry and bounds
            for &neighbor in &atom.connections {
                assert!(
                    neighbor < mol.atoms.len(),
                    "Preset '{}' atom {} has out-of-bounds neighbor {}",
                    preset.name,
                    i,
                    neighbor
                );
                assert_ne!(
                    neighbor, i,
                    "Preset '{}' atom {} has self-connection",
                    preset.name, i
                );
                assert!(
                    mol.atoms[neighbor].connections.contains(&i),
                    "Preset '{}' asymmetric connection: atom {} links to {}, but {} does not link back to {}",
                    preset.name,
                    i,
                    neighbor,
                    neighbor,
                    i
                );
            }
        }
    }

    // Testosterone specific verification: C19H28O2 -> 21 heavy atoms
    let testo = find_preset_by_id("testosterone").expect("Testosterone must exist");
    let testo_mol = parse_smiles(testo.name, testo.smiles).expect("Testosterone parses");
    assert_eq!(testo_mol.atoms.len(), 21); // 19 Carbons + 2 Oxygens
}

#[test]
fn test_error_handling() {
    assert!(parse_smiles("Empty", "").is_err());
    assert!(parse_smiles("Whitespace", "   ").is_err());
    assert!(parse_smiles("InvalidChar", "CC$O").is_err());
    assert!(parse_smiles("InvalidSymbol", "C[Xz]C").is_err());
    assert!(parse_smiles("UnmatchedOpenParen", "CC(C").is_err());
    assert!(parse_smiles("UnmatchedCloseParen", "CC)C").is_err());
    assert!(parse_smiles("BranchAtStart", "(C)C").is_err());
    assert!(parse_smiles("UnclosedRing", "C1CC").is_err());
    assert!(parse_smiles("RingOnNoAtom", "1CCC").is_err());
    assert!(parse_smiles("UnclosedBracket", "[Na").is_err());
    assert!(parse_smiles("EmptyBracket", "[]").is_err());
}
