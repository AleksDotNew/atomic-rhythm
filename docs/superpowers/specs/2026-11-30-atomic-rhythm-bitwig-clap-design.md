# Architecture Specification: Atomic Rhythm CLAP Note FX for Bitwig Studio v5.3+

- **Date:** 2026-11-30
- **Status:** Approved / Spec
- **Target DAW:** Bitwig Studio v5.3+ (macOS Apple Silicon & Intel)
- **Plugin Format:** Native CLAP (CLever Audio Plug-in) Note FX
- **Language / Framework:** Rust 1.99+, `nih-plug`

---

## 1. Executive Summary & Goals

The goal of this subsystem is to bring **Atomic Rhythm** directly into **Bitwig Studio 5.3+** as a high-performance, native **CLAP Note FX** plugin. It operates simultaneously as:
1. **A Real-Time Generative Note FX:** Synchronized to Bitwig's master transport with sample accuracy, generating polyrhythmic MIDI notes and per-note MPE expressions into downstream instruments (Polymer, Phase-4, The Grid, Sampler, or third-party plugins).
2. **A Modulation-Ready Sound Laboratory:** Exposing physical and chemical parameters (Temperature, Excitation, Atoms Per Bar, Presets, Scale Quantization) to Bitwig's universal modulation system (LFOs, MSEGs, Parseq-8, Audio Rate).
3. **An Arrangement Drag-and-Drop Clip Generator:** Allowing users to drag the generated molecular rhythm directly from the plugin GUI onto Bitwig tracks as pre-rendered MIDI clips with full MPE automation lanes.
4. **A Deep Partner to The Grid:** Feeding Pitch, Gate, Velocity, Timbre, and Pressure directly into The Grid's `Note In` module, complemented by bundled stock `.bwpreset` templates.

---

## 2. Technical Architecture & Workspace Structure

The project will adopt a modular Cargo workspace within `crates/` to keep the core music/chemical logic independent from the CLAP audio harness:

```
atomic-rhythm/
├── crates/
│   ├── atomic-rhythm-core/          # Pure Rust chemical & rhythm generation engine
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── chem/                # SMILES parser, atom properties, 69 presets
│   │       ├── rhythm/              # Euclidean E(k,n,r), graph traversal, timing
│   │       ├── mpe/                 # Chemical to MPE mapping (Pressure & Timbre)
│   │       └── midi/                # Standard MIDI File 1.0 builder for drag-and-drop
│   │
│   └── atomic-rhythm-clap/          # CLAP plugin host wrapper & GUI
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs               # nih-plug ClapPlugin implementation
│           ├── params.rs            # Bitwig automatable parameters
│           ├── process.rs           # Real-time note scheduler & event emitter
│           └── editor.rs            # Native visualizer & Drag-and-Drop badge
│
├── presets/bitwig/                  # Stock Bitwig Studio presets (.bwpreset)
│   ├── Atomic_Polymer_Resonance.bwpreset
│   └── Atomic_The_Grid_Physical.bwpreset
│
└── docs/superpowers/specs/          # Architectural design specifications
```

---

## 3. Core Engine: Chemical & Rhythm Modules (`atomic-rhythm-core`)

### 3.1 Chemical Representation & SMILES Parsing
* **SMILES Parser:** Lightweight deterministic parser handling atom symbols (`C`, `N`, `O`, `H`, `P`, `S`, halogens, etc.), ring closures (`1`..`9`), branched bonds (`(...)`), and bond orders (`-`, `=`, `#`, `:`).
* **Element Database:** Comprehensive lookup table containing atomic number ($Z$), atomic mass ($A$), valence electrons, electronegativity ($\chi$), and ionization energy ($IE_1$) across elements 1 to 118.
* **Canonical Presets:** Port of all 69 curated molecules (Neurotransmitters: Serotonin, Dopamine; Hormones: Testosterone, Adrenaline; Psychedelics: LSD, Psilocybin; Explosives: TNT, Glycine).
* **Custom Molecule Input (Dynamic SMILES):**
  * The GUI provides a text input box allowing the user to paste or type *any* arbitrary SMILES formula (e.g. `CC(=O)OC1=CC=CC=C1C(=O)O` for Aspirin, or user-designed novel compounds).
  * Evaluates and validates valence, rings, and atoms on-the-fly, generating a new molecular rhythm in real-time.
  * **State Persistence:** Custom SMILES strings are saved via CLAP State (`clap_plugin_state`), ensuring custom molecules restore seamlessly when reopening Bitwig projects or saving `.bwpreset` files.
  * **User Library:** A "Save to User Presets" action persists user molecules to `~/.config/atomic-rhythm/user_presets.json`.

### 3.2 Rhythm IR & Euclidean Engine
* **Euclidean Bjorklund Generator $E(k, n, r)$:**
  * Computes equidistant pulses across $n$ steps.
  * Overflow velocity scaling: when hits $k > n$, velocity scales proportionately above base level.
* **Graph Traversal Modes:**
  * **Sequential Mode (Default):** Traverses atoms in molecular order; each atom occupies a segment of $\frac{16}{\text{atomsPerBar}}$ sixteenth notes.
  * **Overlay Mode:** Evaluates all atoms concurrently on a shared 16-step grid, taking maximum velocity on collisions.
* **Excitation & Temperature Engine:**
  * Temperature $T \in [0..100]$: Accelerates internal playback relative to host BPM when enabled, or drives ionization thresholds.
  * Valence Excitation: Electrons transition to higher quantum shells, triggering rapid drum fills on the final bar of 4-bar cycles.

---

## 4. CLAP Plugin Engine (`atomic-rhythm-clap`)

### 4.1 Plugin Descriptor & Host Interfacing
* **CLAP Features:** `[NoteEffect, Utility]`.
* **Transport Sync:**
  * Evaluates `nih_plug::prelude::Transport`.
  * Extracts:
    * `is_playing: bool`: Triggers or stops note scheduling.
    * `tempo: Option<f64>`: Master Bitwig project BPM.
    * `pos_beats: Option<f64>`: Current playhead beat position for phase-accurate synchronization.
    * `time_sig_numerator`, `time_sig_denominator`.
* **Sample-Accurate Note Scheduling:**
  * Tracks musical subdivision clock ticks ($1/16$ notes = $0.25$ beats).
  * On tick boundary:
    1. Sends `NoteEvent::NoteOff` for active sounding notes.
    2. Fetches events from `atomic-rhythm-core` for the current step.
    3. Emits `NoteEvent::NoteOn` with channel, key, and velocity.
    4. Immediately emits per-note MPE expressions (`NoteEvent::PolyPressure`, `NoteEvent::PolyVolume`, `NoteEvent::PolyTuning`).

---

## 5. MPE (MIDI Polyphonic Expression) Specification

CLAP natively supports per-note expressions without MIDI channel hackery. Each generated note carries dedicated per-note expressiveness derived from atomic physics:

| Expression Type | CLAP Event / ID | Chemical Formula / Source | Dynamic Range | Downstream Sound Impact in Bitwig |
|---|---|---|---|---|
| **Pressure (Aftertouch)** | `PolyPressure` | Atomic Mass $A$ & Electronegativity $\chi$:<br>$\text{press} = \text{clamp}(0.15 + 0.85 \times \frac{A}{60}, 0.15, 1.0)$ | $0.15 .. 1.0$ | Maps to Filter Drive, Wavefolder depth, or VCA punch in Polymer and The Grid. Heavy atoms punch harder. |
| **Timbre (Slide / Y-Axis)** | `PolyVolume` / CC74 / Brightness | Principal Quantum Shell $n \in \{1..7\}$ & Excitation:<br>$\text{timbre} = \text{clamp}(\frac{n}{7.0} + \text{excitation} \times 0.3, 0.0, 1.0)$ | $0.0 .. 1.0$ | Sweeps filter cutoff and wavetable position. Outer valence electrons produce brighter timbres. |
| **Micro-Pitch** | `PolyTuning` | Isotopic mass deviation or Scala microtonal retuning | $\pm 50\text{ cents}$ | Imparts subtle organic analog drift or microtonal pitch coloration. |

---

## 6. Automatable Parameters (Bitwig Modulation Targets)

All parameters implement `nih_plug::params::Params` and expose direct float/enum ranges to Bitwig Studio:

1. **`preset` (Int/Enum):** Selects active molecule from 0 to 68 (displays molecule name in Bitwig parameter display).
2. **`temperature` (FloatParam, $0.0 .. 100.0^\circ$):** Excitation and velocity boost.
3. **`excitation` (FloatParam, $0.0 .. 1.0$):** Probability of valence electron jumps to outer shells.
4. **`atoms_per_bar` (IntParam, $1 .. 8$):** Controls sequence subdivision density.
5. **`root_note` (IntParam, $24 .. 72$):** Base root MIDI pitch ($C_1$ to $C_5$).
6. **`scale` (EnumParam):** Quantization scale (Chromatic, Minor, Major, Dorian, Phrygian, Lydian, Pentatonic).
7. **`dynamic_range` (FloatParam, $0.0 .. 1.0$):** Ratio between ghost notes and accent peaks.
8. **`mode` (EnumParam):** Sequential traversal vs Overlay polyphony.

---

## 7. Drag-and-Drop MIDI Mechanism

To bridge live generation into permanent arrangement clips:
1. Whenever the user modifies any parameter or selects a molecule, `atomic-rhythm-core::midi` updates an in-memory Standard MIDI File (SMF Format 0/1).
2. The SMF contains:
   * Track name = Molecule Name.
   * Standard Note On / Note Off events.
   * Channel Pressure / Poly Pressure events.
   * CC74 (MPE Timbre) automation lanes.
3. The GUI displays a prominent **"DRAG MIDI"** pill.
4. On mouse drag initiation:
   * Writes the SMF to `/tmp/atomic_rhythm_<preset_name>.mid`.
   * Pushes the file URL to the macOS Pasteboard (`NSPasteboard` type `NSFilenamesPboardType` / `public.file-url`).
   * Bitwig Studio intercepts the drag and creates a native Note Clip at the drop target.

---

## 8. Integration with The Grid & Stock Presets

1. **Direct Connection:**
   Placing `Atomic Rhythm.clap` directly before **Poly Grid** automatically feeds the Grid's `Note In` module.
   * `Note In: Gate` $\leftarrow$ Note On/Off
   * `Note In: Pitch` $\leftarrow$ Quantized Pitch
   * `Note In: Pressure` $\leftarrow$ Atomic Mass pressure
   * `Note In: Timbre` $\leftarrow$ Electron shell timbre
2. **Bundled Factory Presets (`presets/bitwig/`):**
   * **`Atomic_The_Grid_Physical.bwpreset`:** A native Poly Grid patch utilizing Comb filters and Sallen-Key zero-delay feedback filters driven by incoming Timbre and Pressure.
   * **`Atomic_Polymer_Resonance.bwpreset`:** A Polymer wavetable synthesizer preset with Timbre mapped to wavetable position and Pressure to drive.
3. **Packaged Demo Composition Clips (`presets/bitwig/clips/`):**
   Multi-bar pre-rendered MIDI clips derived from the project's signature master compositions, accessible directly in an "Arrangement Demos" tab in the plugin GUI (with drag-and-drop support) and as standalone clips in the Bitwig Browser:
   * **`Testosterone_Gojira_Meshuggah_19_16.mid`:** 125 BPM Drop C# 19/16 Meshuggah polymeter riff with herta double-bass and MPE accents.
   * **`MDMA_Prodigy_BigBeat.mid`:** 136 BPM energetic Prodigy-style big beat groove.
   * **`TNT_Hardcore_Gabber.mid`:** 175 BPM industrial hardcore gabber assault.
   * **`Adrenaline_Industrial_Techno.mid`:** 140 BPM Berlin warehouse techno rolling bass.
   * **`LSD_Psytrance_Ergoline.mid`:** 145 BPM driving psychedelic triplet bassline.
   * **`Morphine_NIN_Industrial.mid`:** 90 BPM syncopated half-time industrial doom.
   * **`Serotonin_Clockwork_Trance.mid`:** 138 BPM melodic polyphonic trance arpeggio.
   * **`Glycine_Bonding.mid`:** Acoustic progressive polyphony.

---

## 9. Verification & Testing Strategy

1. **Unit Testing (`cargo test`):**
   * SMILES parser validation against benchmark molecules.
   * Euclidean distribution math verified against known Bjorklund sequences.
   * SMF binary encoding validated against standard MIDI parsers.
2. **Host Integration Testing in Bitwig Studio 5.3.13:**
   * Install compiled `.clap` bundle into `~/Library/Audio/Plug-Ins/CLAP/`.
   * Verify discovery in Bitwig Studio under "Note FX".
   * Test real-time transport sync: Play, Pause, Tempo changes (120 $\to$ 160 BPM).
   * Verify modulation: assign Bitwig LFO to `temperature` and verify audible acceleration.
   * Verify Drag-and-Drop: drag onto an empty Instrument Track and confirm Bitwig renders notes and MPE automation lanes.
3. **Regression Safety:**
   * Ensure TypeScript codebase and Vitest suite (`npm run test`) continue to pass 100% without interference.
