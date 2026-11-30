# Atomic Rhythm CLAP Note FX for Bitwig Studio v5.3+ Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a native CLAP Note FX plugin for Bitwig Studio v5.3+ in Rust with sample-accurate transport sync, real-time chemical polyrhythm generation, MPE (Pressure & Timbre) per-note expressions, native parameter modulation, custom SMILES input, and Drag-and-Drop MIDI arrangement clip export.

**Architecture:** A modular Cargo workspace with `atomic-rhythm-core` (pure Rust SMILES parser, element table, Euclidean Bjorklund engine, chemical MPE calculator, SMF MIDI writer) and `atomic-rhythm-clap` (`nih-plug` CLAP host wrapper, transport sync, note scheduler, and native `egui` interface with drag-and-drop). Complemented by stock `.bwpreset` templates and demo composition clips.

**Tech Stack:** Rust 1.99+, `nih-plug` (CLAP audio plugin framework), `nih_plug_egui` (GUI), `midly` or zero-dep SMF writer, Bitwig Studio 5.3+ CLAP host.

**Spec:** [docs/superpowers/specs/2026-11-30-atomic-rhythm-bitwig-clap-design.md](../../superpowers/specs/2026-11-30-atomic-rhythm-bitwig-clap-design.md)

## Global Constraints

- Must compile cleanly on macOS Apple Silicon and Intel with Rust 1.99+ (`cargo build --release`).
- CLAP plugin binary must install directly to `~/Library/Audio/Plug-Ins/CLAP/AtomicRhythm.clap`.
- Must produce sample-accurate Note On / Note Off and MPE events (`PolyPressure`, `PolyVolume`/CC74) matching Bitwig Studio 5.3 specifications.
- Existing web application code and tests (`npm run test`) must continue to pass 100% without modification or regression.
- No third-party VSTs or external samples required; strictly native Bitwig 5.3 stock compatibility.

---

### Task 1: Cargo Workspace & `atomic-rhythm-core` Scaffolding with Element Database

**Files:**
- Create: `Cargo.toml` (root workspace)
- Create: `crates/atomic-rhythm-core/Cargo.toml`
- Create: `crates/atomic-rhythm-core/src/lib.rs`
- Create: `crates/atomic-rhythm-core/src/chem/elements.rs`
- Test: `crates/atomic-rhythm-core/tests/elements_test.rs`

**Interfaces:**
- Produces:
  ```rust
  pub struct ElementInfo {
      pub symbol: &'static str,
      pub atomic_number: u8,
      pub atomic_mass: f32,
      pub valence_electrons: u8,
      pub electronegativity: f32,
      pub ionization_energy: f32,
      pub default_shell: u8,
  }
  pub fn get_element_info(symbol: &str) -> Option<&'static ElementInfo>;
  ```

- [ ] **Step 1: Create root Cargo.toml workspace and core crate**

```toml
# Cargo.toml
[workspace]
members = [
    "crates/atomic-rhythm-core",
    "crates/atomic-rhythm-clap",
]
resolver = "2"
```

```toml
# crates/atomic-rhythm-core/Cargo.toml
[package]
name = "atomic-rhythm-core"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

- [ ] **Step 2: Write failing test for element lookups**

Create `crates/atomic-rhythm-core/tests/elements_test.rs`:
```rust
use atomic_rhythm_core::chem::elements::get_element_info;

#[test]
fn test_fundamental_elements_lookup() {
    let carbon = get_element_info("C").expect("Carbon must exist");
    assert_eq!(carbon.atomic_number, 6);
    assert!((carbon.atomic_mass - 12.011).abs() < 0.01);
    assert_eq!(carbon.valence_electrons, 4);

    let hydrogen = get_element_info("H").expect("Hydrogen must exist");
    assert_eq!(hydrogen.atomic_number, 1);
    assert_eq!(hydrogen.valence_electrons, 1);

    let oxygen = get_element_info("O").expect("Oxygen must exist");
    assert_eq!(oxygen.atomic_number, 8);
    assert_eq!(oxygen.valence_electrons, 6);
}
```

- [ ] **Step 3: Run test to verify it fails**

Run: `cargo test -p atomic-rhythm-core --test elements_test`
Expected: FAIL (module/function not found)

- [ ] **Step 4: Implement element database in `crates/atomic-rhythm-core/src/chem/elements.rs`**

Implement `ElementInfo` struct and lookup table for all key elements (H, C, N, O, P, S, Cl, Br, F, I, Na, K, Ca, Fe, etc.). Expose `get_element_info(symbol: &str)`.

- [ ] **Step 5: Run test to verify it passes**

Run: `cargo test -p atomic-rhythm-core --test elements_test`
Expected: PASS

- [ ] **Step 6: Commit**

```bash
git add Cargo.toml crates/atomic-rhythm-core
git commit -m "feat(core): scaffold cargo workspace and element database"
```

---

### Task 2: SMILES Parser & Canonical Presets (with Custom Molecule Support)

**Files:**
- Create: `crates/atomic-rhythm-core/src/chem/smiles.rs`
- Create: `crates/atomic-rhythm-core/src/chem/presets.rs`
- Modify: `crates/atomic-rhythm-core/src/lib.rs`
- Test: `crates/atomic-rhythm-core/tests/smiles_test.rs`

**Interfaces:**
- Consumes: `chem::elements::get_element_info`
- Produces:
  ```rust
  #[derive(Clone, Debug, PartialEq)]
  pub struct ParsedAtom {
      pub symbol: String,
      pub atomic_number: u8,
      pub valence: u8,
      pub connections: Vec<usize>,
  }

  #[derive(Clone, Debug)]
  pub struct Molecule {
      pub name: String,
      pub smiles: String,
      pub atoms: Vec<ParsedAtom>,
  }

  pub fn parse_smiles(name: &str, smiles: &str) -> Result<Molecule, String>;
  pub fn get_canonical_presets() -> &'static [(&'static str, &'static str)];
  ```

- [ ] **Step 1: Write failing test for SMILES parsing and presets**

Create `crates/atomic-rhythm-core/tests/smiles_test.rs`:
```rust
use atomic_rhythm_core::chem::smiles::parse_smiles;
use atomic_rhythm_core::chem::presets::get_canonical_presets;

#[test]
fn test_parse_simple_and_ring_smiles() {
    // Ethanol CCO
    let ethanol = parse_smiles("Ethanol", "CCO").unwrap();
    assert_eq!(ethanol.atoms.len(), 3);
    assert_eq!(ethanol.atoms[0].symbol, "C");
    assert_eq!(ethanol.atoms[1].symbol, "C");
    assert_eq!(ethanol.atoms[2].symbol, "O");

    // Benzene c1ccccc1
    let benzene = parse_smiles("Benzene", "C1=CC=CC=C1").unwrap();
    assert_eq!(benzene.atoms.len(), 6);

    // Testosterone check in presets
    let presets = get_canonical_presets();
    assert!(presets.len() >= 69);
    let testo = presets.iter().find(|(name, _)| *name == "Testosterone").expect("Testosterone must be present");
    let testo_mol = parse_smiles(testo.0, testo.1).unwrap();
    assert!(testo_mol.atoms.len() >= 21); // 19 Carbons + 2 Oxygens
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p atomic-rhythm-core --test smiles_test`
Expected: FAIL (modules not found)

- [ ] **Step 3: Implement SMILES parser & preset catalogue**

Implement deterministic SMILES parsing in `crates/atomic-rhythm-core/src/chem/smiles.rs` handling atoms, branches `()`, double bonds `=`, and ring markers `1`..`9`. Add all 69 presets in `crates/atomic-rhythm-core/src/chem/presets.rs`.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p atomic-rhythm-core --test smiles_test`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add crates/atomic-rhythm-core/src/chem/
git commit -m "feat(core): implement SMILES parser and canonical presets"
```

---

### Task 3: Euclidean Engine & Molecular Rhythm IR Generator

**Files:**
- Create: `crates/atomic-rhythm-core/src/rhythm/euclid.rs`
- Create: `crates/atomic-rhythm-core/src/rhythm/pattern.rs`
- Modify: `crates/atomic-rhythm-core/src/lib.rs`
- Test: `crates/atomic-rhythm-core/tests/rhythm_test.rs`

**Interfaces:**
- Consumes: `Molecule`, `ParsedAtom`, `get_element_info`
- Produces:
  ```rust
  #[derive(Clone, Debug, PartialEq)]
  pub struct RhythmHit {
      pub atom_index: usize,
      pub symbol: String,
      pub pitch: u8,
      pub velocity: f32, // 0.0 .. 1.0
      pub step_in_bar: usize, // 0 .. 15
      pub bar_index: usize,
      pub mass: f32,
      pub shell: u8,
      pub is_accent: bool,
  }

  #[derive(Clone, Debug)]
  pub struct RhythmSequence {
      pub total_bars: usize,
      pub hits: Vec<RhythmHit>,
  }

  pub fn generate_euclidean(hits: usize, steps: usize, rotation: usize) -> Vec<bool>;
  pub fn generate_molecular_rhythm(
      mol: &Molecule,
      atoms_per_bar: usize,
      temperature: f32,
      excitation: f32,
      root_pitch: u8,
      scale_notes: &[u8],
  ) -> RhythmSequence;
  ```

- [ ] **Step 1: Write failing test for Euclidean math and molecular sequence generation**

Create `crates/atomic-rhythm-core/tests/rhythm_test.rs`:
```rust
use atomic_rhythm_core::chem::smiles::parse_smiles;
use atomic_rhythm_core::rhythm::euclid::generate_euclidean;
use atomic_rhythm_core::rhythm::pattern::generate_molecular_rhythm;

#[test]
fn test_euclidean_tresillo() {
    // E(3, 8) = [1, 0, 0, 1, 0, 0, 1, 0]
    let tresillo = generate_euclidean(3, 8, 0);
    assert_eq!(tresillo, vec![true, false, false, true, false, false, true, false]);
}

#[test]
fn test_molecular_rhythm_generation() {
    let glycine = parse_smiles("Glycine", "NCC(=O)O").unwrap();
    let seq = generate_molecular_rhythm(&glycine, 2, 0.0, 0.0, 36, &[0, 2, 3, 5, 7, 8, 10]);
    assert!(seq.total_bars >= 2);
    assert!(!seq.hits.is_empty());
    // Verify all hits are within valid MIDI ranges and velocities
    for hit in &seq.hits {
        assert!(hit.pitch >= 24 && hit.pitch <= 108);
        assert!(hit.velocity > 0.0 && hit.velocity <= 1.0);
    }
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p atomic-rhythm-core --test rhythm_test`
Expected: FAIL

- [ ] **Step 3: Implement Euclidean generator and molecular sequencing logic**

Implement `generate_euclidean` using Bjorklund's algorithm. Implement `generate_molecular_rhythm` mapping atom valence, protons, and bonds into 16th-note step positions per bar.

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p atomic-rhythm-core --test rhythm_test`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add crates/atomic-rhythm-core/src/rhythm/
git commit -m "feat(core): implement euclidean rhythm engine and molecular sequencer"
```

---

### Task 4: MPE Mapping & SMF 1.0 MIDI Clip Builder

**Files:**
- Create: `crates/atomic-rhythm-core/src/mpe/mod.rs`
- Create: `crates/atomic-rhythm-core/src/midi/builder.rs`
- Modify: `crates/atomic-rhythm-core/src/lib.rs`
- Test: `crates/atomic-rhythm-core/tests/midi_mpe_test.rs`

**Interfaces:**
- Consumes: `RhythmSequence`, `RhythmHit`
- Produces:
  ```rust
  pub struct MpeValues {
      pub pressure: f32, // 0.0 .. 1.0
      pub timbre: f32,   // 0.0 .. 1.0
  }
  pub fn compute_mpe(hit: &RhythmHit, excitation: f32) -> MpeValues;
  pub fn build_standard_midi_file(seq: &RhythmSequence, bpm: f32) -> Vec<u8>;
  ```

- [ ] **Step 1: Write failing test for MPE computation and MIDI file generation**

Create `crates/atomic-rhythm-core/tests/midi_mpe_test.rs`:
```rust
use atomic_rhythm_core::chem::smiles::parse_smiles;
use atomic_rhythm_core::rhythm::pattern::generate_molecular_rhythm;
use atomic_rhythm_core::mpe::compute_mpe;
use atomic_rhythm_core::midi::builder::build_standard_midi_file;

#[test]
fn test_mpe_values_and_smf_export() {
    let mol = parse_smiles("Ethanol", "CCO").unwrap();
    let seq = generate_molecular_rhythm(&mol, 2, 20.0, 0.5, 36, &[0, 2, 4, 5, 7, 9, 11]);
    
    // Check MPE
    let first_hit = &seq.hits[0];
    let mpe = compute_mpe(first_hit, 0.5);
    assert!(mpe.pressure >= 0.15 && mpe.pressure <= 1.0);
    assert!(mpe.timbre >= 0.0 && mpe.timbre <= 1.0);

    // Build SMF bytes
    let smf_bytes = build_standard_midi_file(&seq, 120.0);
    assert!(smf_bytes.starts_with(b"MThd")); // Standard MIDI header
    assert!(smf_bytes.len() > 64);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p atomic-rhythm-core --test midi_mpe_test`
Expected: FAIL

- [ ] **Step 3: Implement MPE mapping and pure-Rust SMF binary builder**

Implement `compute_mpe` with the spec formulas ($A$ and $\chi$ for Pressure; shell $n$ and excitation for Timbre). Implement `build_standard_midi_file` creating SMF Format 0 with Note On/Off, PolyPressure, and CC74 (Timbre).

- [ ] **Step 4: Run test to verify it passes**

Run: `cargo test -p atomic-rhythm-core --test midi_mpe_test`
Expected: PASS

- [ ] **Step 5: Commit**

```bash
git add crates/atomic-rhythm-core/src/mpe/ crates/atomic-rhythm-core/src/midi/
git commit -m "feat(core): implement MPE per-note expressions and SMF MIDI builder"
```

---

### Task 5: CLAP Plugin Host Engine (`atomic-rhythm-clap`) with Transport Sync

**Files:**
- Create: `crates/atomic-rhythm-clap/Cargo.toml`
- Create: `crates/atomic-rhythm-clap/src/lib.rs`
- Create: `crates/atomic-rhythm-clap/src/params.rs`
- Create: `crates/atomic-rhythm-clap/src/process.rs`
- Test: `crates/atomic-rhythm-clap/tests/plugin_test.rs`

**Interfaces:**
- Consumes: `atomic_rhythm_core::*`, `nih_plug::prelude::*`
- Produces:
  ```rust
  pub struct AtomicRhythmPlugin { ... }
  impl ClapPlugin for AtomicRhythmPlugin { ... }
  ```

- [ ] **Step 1: Setup `atomic-rhythm-clap` Cargo.toml**

```toml
[package]
name = "atomic-rhythm-clap"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
atomic-rhythm-core = { path = "../atomic-rhythm-core" }
nih_plug = { git = "https://github.com/robbert-vdh/nih-plug.git", default-features = false, features = ["clap", "standalone"] }
nih_plug_egui = { git = "https://github.com/robbert-vdh/nih-plug.git" }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

- [ ] **Step 2: Implement parameters with Bitwig automation in `params.rs`**

Expose `preset` (Int/Enum), `temperature` (0..100), `excitation` (0..1), `atoms_per_bar` (1..8), `root_note` (24..72), `scale` (Enum), `dynamic_range` (0..1), `mode` (Enum).

- [ ] **Step 3: Implement real-time transport scheduler in `process.rs`**

Track `pos_beats` from `Transport`. Quantize to $1/16$ notes ($0.25$ beats). When playhead crosses a 16th-note boundary, terminate prior notes with `NoteEvent::NoteOff`, fetch current active hits, emit `NoteEvent::NoteOn`, and emit `NoteEvent::PolyPressure` and `NoteEvent::PolyVolume`.

- [ ] **Step 4: Implement `ClapPlugin` descriptor and state handling in `lib.rs`**

Implement `clap_id: "com.atomic-rhythm.note-fx"`, features: `[NoteEffect, Utility]`. Implement state serialization to persist custom SMILES strings across project reload.

- [ ] **Step 5: Write unit/headless integration test**

Verify plugin instantiates and initial process cycle produces zero panics.
Run: `cargo test -p atomic-rhythm-clap`
Expected: PASS

- [ ] **Step 6: Commit**

```bash
git add crates/atomic-rhythm-clap/
git commit -m "feat(clap): implement CLAP Note FX plugin with sample-accurate transport sync"
```

---

### Task 6: Native GUI with Molecule Canvas & Drag-and-Drop MIDI

**Files:**
- Create: `crates/atomic-rhythm-clap/src/editor.rs`
- Modify: `crates/atomic-rhythm-clap/src/lib.rs`
- Test: manual headless / visual build test

**Interfaces:**
- Consumes: `atomic_rhythm_core`, `nih_plug_egui`
- Produces: Interactive editor window with parameter sliders, live step visualizer, custom SMILES input, and "DRAG MIDI" button.

- [ ] **Step 1: Implement `editor.rs` with `nih_plug_egui`**

Build a clean dark-themed UI matching Bitwig Studio's aesthetics:
- Molecule header displaying name, formula ($C_xH_yO_z$), and active preset selector.
- Custom SMILES text entry field with live "Apply & Compile" button.
- 16-step visual LED track matrix indicating active atomic pulses.
- Parameter sliders for Temperature, Excitation, and Atoms Per Bar.

- [ ] **Step 2: Implement Drag-and-Drop handler for macOS Bitwig Studio**

When clicking and dragging the "DRAG MIDI" pill:
1. Export current sequence to `/tmp/atomic_rhythm_drag.mid`.
2. Write file URL to macOS `NSPasteboard` (`filenamesPboardType`).
3. Set cursor to drag copy icon.

- [ ] **Step 3: Build and test GUI compilation**

Run: `cargo check -p atomic-rhythm-clap`
Expected: PASS

- [ ] **Step 4: Commit**

```bash
git add crates/atomic-rhythm-clap/src/editor.rs
git commit -m "feat(gui): implement egui interface with live visualizer and drag-and-drop MIDI"
```

---

### Task 7: Factory Presets for The Grid & Bitwig Demo Clips

**Files:**
- Create: `presets/bitwig/clips/` directory
- Create: `presets/bitwig/Atomic_Polymer_Resonance.bwpreset`
- Create: `presets/bitwig/Atomic_The_Grid_Physical.bwpreset`
- Script: Generate the 8 signature demo MIDI files into `presets/bitwig/clips/`

- [ ] **Step 1: Export signature demo compositions to SMF MIDI files**

Generate:
- `Testosterone_Gojira_Meshuggah_19_16.mid`
- `MDMA_Prodigy_BigBeat.mid`
- `TNT_Hardcore_Gabber.mid`
- `Adrenaline_Industrial_Techno.mid`
- `LSD_Psytrance_Ergoline.mid`
- `Morphine_NIN_Industrial.mid`
- `Serotonin_Clockwork_Trance.mid`
- `Glycine_Bonding.mid`

- [ ] **Step 2: Create companion Bitwig `.bwpreset` templates**

Package `.bwpreset` files for Poly Grid and Polymer mapped to receive MPE Timbre and Pressure from Atomic Rhythm.

- [ ] **Step 3: Commit**

```bash
git add presets/bitwig/
git commit -m "feat(bitwig): add stock presets and signature demo composition clips"
```

---

### Task 8: End-to-End Build, Installation & Verification

**Files:**
- Create: `scripts/build_clap.sh` (Convenience compilation and installation script)
- Modify: `README.md` (Add Bitwig Studio CLAP plugin documentation)

- [ ] **Step 1: Create automated build and installation script**

```bash
#!/usr/bin/env bash
set -e
cargo build --release -p atomic-rhythm-clap
mkdir -p ~/Library/Audio/Plug-Ins/CLAP/
cp target/release/libatomic_rhythm_clap.dylib ~/Library/Audio/Plug-Ins/CLAP/AtomicRhythm.clap
echo "✅ AtomicRhythm.clap installed to ~/Library/Audio/Plug-Ins/CLAP/"
```

- [ ] **Step 2: Run full Rust test suite**

Run: `cargo test --workspace`
Expected: PASS (100% of core and plugin tests pass)

- [ ] **Step 3: Run web application test suite to verify zero regressions**

Run: `npm run test`
Expected: PASS (All 118 existing Vitest tests pass)

- [ ] **Step 4: Build and install plugin**

Run: `bash scripts/build_clap.sh`
Expected: Successful compile and install to `~/Library/Audio/Plug-Ins/CLAP/AtomicRhythm.clap`.

- [ ] **Step 5: Commit & Push**

```bash
git add scripts/ README.md
git commit -m "feat(build): add clap build script and documentation"
git push origin main
```
