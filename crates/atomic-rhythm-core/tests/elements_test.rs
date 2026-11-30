use atomic_rhythm_core::chem::elements::get_element_info;

#[test]
fn test_fundamental_elements_lookup() {
    let carbon = get_element_info("C").expect("Carbon must exist");
    assert_eq!(carbon.symbol, "C");
    assert_eq!(carbon.atomic_number, 6);
    assert!((carbon.atomic_mass - 12.011).abs() < 0.01);
    assert_eq!(carbon.valence_electrons, 4);
    assert_eq!(carbon.default_shell, 2);
    assert!((carbon.electronegativity - 2.55).abs() < 0.01);

    let hydrogen = get_element_info("H").expect("Hydrogen must exist");
    assert_eq!(hydrogen.symbol, "H");
    assert_eq!(hydrogen.atomic_number, 1);
    assert_eq!(hydrogen.valence_electrons, 1);
    assert_eq!(hydrogen.default_shell, 1);
    assert!((hydrogen.electronegativity - 2.20).abs() < 0.01);

    let oxygen = get_element_info("O").expect("Oxygen must exist");
    assert_eq!(oxygen.symbol, "O");
    assert_eq!(oxygen.atomic_number, 8);
    assert_eq!(oxygen.valence_electrons, 6);
    assert_eq!(oxygen.default_shell, 2);
    assert!((oxygen.electronegativity - 3.44).abs() < 0.01);
}

#[test]
fn test_extended_elements_lookup() {
    let nitrogen = get_element_info("N").expect("Nitrogen must exist");
    assert_eq!(nitrogen.atomic_number, 7);
    assert_eq!(nitrogen.valence_electrons, 5);
    assert_eq!(nitrogen.default_shell, 2);

    let phosphorus = get_element_info("P").expect("Phosphorus must exist");
    assert_eq!(phosphorus.atomic_number, 15);
    assert_eq!(phosphorus.valence_electrons, 5);
    assert_eq!(phosphorus.default_shell, 3);

    let sulfur = get_element_info("S").expect("Sulfur must exist");
    assert_eq!(sulfur.atomic_number, 16);
    assert_eq!(sulfur.valence_electrons, 6);
    assert_eq!(sulfur.default_shell, 3);

    let chlorine = get_element_info("Cl").expect("Chlorine must exist");
    assert_eq!(chlorine.atomic_number, 17);
    assert_eq!(chlorine.valence_electrons, 7);
    assert_eq!(chlorine.default_shell, 3);

    let iron = get_element_info("Fe").expect("Iron must exist");
    assert_eq!(iron.atomic_number, 26);
    assert_eq!(iron.default_shell, 4);

    let sodium = get_element_info("Na").expect("Sodium must exist");
    assert_eq!(sodium.atomic_number, 11);
    assert_eq!(sodium.valence_electrons, 1);
    assert_eq!(sodium.default_shell, 3);

    let potassium = get_element_info("K").expect("Potassium must exist");
    assert_eq!(potassium.atomic_number, 19);
    assert_eq!(potassium.valence_electrons, 1);
    assert_eq!(potassium.default_shell, 4);

    let calcium = get_element_info("Ca").expect("Calcium must exist");
    assert_eq!(calcium.atomic_number, 20);
    assert_eq!(calcium.valence_electrons, 2);
    assert_eq!(calcium.default_shell, 4);
}

#[test]
fn test_unknown_element_lookup() {
    assert!(get_element_info("Xz").is_none());
    assert!(get_element_info("").is_none());
    assert!(get_element_info("Unknown").is_none());
}
