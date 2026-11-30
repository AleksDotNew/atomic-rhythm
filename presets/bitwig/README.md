# Atomic Rhythm — Bitwig Studio Presets & Demo Clips Guide

This directory contains factory companion presets (`.bwpreset`) and signature demo composition clips (`.mid`) engineered specifically for **Bitwig Studio v5.3+**.

---

## Directory Overview

```text
presets/bitwig/
├── Atomic_Polymer_Resonance.bwpreset   # Companion instrument preset for Bitwig Polymer
├── Atomic_The_Grid_Physical.bwpreset   # Companion modular patch for Bitwig Poly Grid
├── clips/                              # 8 Signature MPE demo composition MIDI clips
│   ├── Testosterone_Gojira_Meshuggah_19_16.mid
│   ├── MDMA_Prodigy_BigBeat.mid
│   ├── TNT_Hardcore_Gabber.mid
│   ├── Adrenaline_Industrial_Techno.mid
│   ├── LSD_Psytrance_Ergoline.mid
│   ├── Morphine_NIN_Industrial.mid
│   ├── Serotonin_Clockwork_Trance.mid
│   └── Glycine_Bonding.mid
└── README.md
```

---

## 1. Loading Atomic Rhythm in Bitwig Studio 5.3+

`Atomic Rhythm` is compiled as a native **CLAP Note FX** plugin (`AtomicRhythm.clap`).

### Installation Paths:
- **macOS:** `~/Library/Audio/Plug-Ins/CLAP/AtomicRhythm.clap`
- **Linux:** `~/.clap/AtomicRhythm.clap` or `/usr/lib/clap/AtomicRhythm.clap`
- **Windows:** `%COMMONPROGRAMFILES%\CLAP\AtomicRhythm.clap`

### Track Setup:
1. Create a new **Instrument Track** in Bitwig (`Ctrl+T` / `Cmd+T`).
2. Open the device browser (`+` icon in the bottom Device Panel).
3. Search for **`Atomic Rhythm`** under **Note FX** and insert it into the track.
4. Directly following `Atomic Rhythm` in the device chain, insert either **Polymer** or **Poly Grid** (or drag one of the included presets below).

```text
[Track / Clip Input]
        ↓
[Note FX Slot: Atomic Rhythm]
        ↓  (Sends MPE Note On/Off, PolyPressure, CC74 Timbre)
[Instrument Slot: Polymer / Poly Grid]
        ↓
[Audio FX Slot: Tool / FX Grid / Reverb]
        ↓
[Track Output / Master Bus]
```

---

## 2. Factory Companion Presets (`.bwpreset`)

### A. `Atomic_Polymer_Resonance.bwpreset`
A hybrid wavetable/subtractive synth patch optimized for chemical resonance and dynamic thermal responsiveness:
- **Oscillator:** Wavetable Oscillator scrubbed in real-time by incoming per-note **Timbre (CC 74)**.
- **Filter:** Zero-Delay Feedback Low-pass ladder filter.
- **Modulation:** Native **Expressions** modulator:
  - **Timbre:** Modulates Wavetable Position and Filter Cutoff (+24 semitones) reflecting atom valence and oxidation state.
  - **Pressure:** Modulates Filter Drive and Resonance (+15% to +40%) reflecting covalent bond strain and atomic mass.
- **Envelope:** Snappy percussive attack with exponential decay tuned for molecular Euclidean rhythms.

### B. `Atomic_The_Grid_Physical.bwpreset`
A modular physical modeling synthesizer patch built inside **Poly Grid**:
- **`Note In` Module Routing:**
  - **Pitch $\to$ blue cable:** Drives the 1v/oct pitch bus and physical resonance tune.
  - **Gate $\to$ orange cable:** Fires voice allocation and triggers transient exciter pulses.
  - **Pressure $\to$ yellow cable:** Modulates damping factor and physical body feedback intensity.
  - **Timbre $\to$ yellow cable:** Sweeps high-frequency excitation brightness and comb filter delay dispersion.
- **Resonance Core:** Stereo Comb Filter network paired with an SVF (State-Variable Filter) in Zero-Delay Feedback mode, preventing digital harshness during rapid multi-atom bursts.

### Installing and Loading Presets:
1. Copy `Atomic_Polymer_Resonance.bwpreset` and `Atomic_The_Grid_Physical.bwpreset` into your Bitwig Studio user presets folder:
   - **macOS:** `~/Documents/Bitwig Studio/Library/Presets/`
   - **Windows:** `Documents\Bitwig Studio\Library\Presets\`
   - **Linux:** `~/Bitwig Studio/Library/Presets/`
2. Or drag the `.bwpreset` file directly from your operating system file manager onto an empty instrument slot in Bitwig's Device Panel.

---

## 3. MPE Expression Mapping Architecture

Atomic Rhythm outputs high-resolution per-note MPE (MIDI Polyphonic Expression) on MIDI Channel 1:

| MIDI Event / Parameter | Chemical Source Parameter | Bitwig Target / `Note In` Module |
|---|---|---|
| **Note Pitch (0..127)** | Quantum shell octave + scale quantization | `Pitch` (blue) $\to$ Oscillator frequency |
| **Velocity (0..127)** | Pauling Electronegativity (attack boost) | `Velocity` $\to$ Envelope amplitude & punch |
| **PolyPressure (`0xA0`)** | Atomic Mass & Bond Density | `Pressure` $\to$ Comb feedback & filter drive |
| **Timbre / CC 74 (`0xB0 74`)** | Valence electrons + Thermal Excitation | `Timbre` $\to$ Wavetable position & filter cutoff |

---

## 4. Using the Signature Demo Clips (`presets/bitwig/clips/`)

The 8 bundled `.mid` clips are standard Type 0 SMF MIDI files containing full note timing, velocities, MPE PolyPressure, and CC 74 curves generated from real molecular graphs:

| Clip File | Molecule | BPM | Root Note | Excitation | Musical Style |
|---|---|---|---|---|---|
| `Testosterone_Gojira_Meshuggah_19_16.mid` | Testosterone ($C_{19}H_{28}O_2$) | 125 | 37 ($C\sharp 1$) | 0.8 | 19/16 Djent polymeter with heavy MPE accents |
| `MDMA_Prodigy_BigBeat.mid` | MDMA ($C_{11}H_{15}NO_2$) | 136 | 48 ($C 2$) | 0.5 | Rolling Big Beat groove with methylenedioxy swing |
| `TNT_Hardcore_Gabber.mid` | TNT ($C_7H_5N_3O_6$) | 175 | 36 ($C 1$) | 0.9 | High-velocity nitro-group gabber assault |
| `Adrenaline_Industrial_Techno.mid` | Adrenaline ($C_9H_{13}NO_3$) | 140 | 45 ($A 1$) | 0.4 | Driving catecholamine industrial techno |
| `LSD_Psytrance_Ergoline.mid` | LSD-25 ($C_{20}H_{25}N_3O$) | 145 | 48 ($C 2$) | 0.6 | Indole ring hypnotic psytrance sequence |
| `Morphine_NIN_Industrial.mid` | Morphine ($C_{17}H_{19}NO_3$) | 90 | 38 ($D 1$) | 0.2 | Heavy, sluggish downtempo industrial rhythm |
| `Serotonin_Clockwork_Trance.mid` | Serotonin ($C_{10}H_{12}N_2O$) | 138 | 50 ($D 2$) | 0.3 | Ethereal melodic clockwork trance ostinato |
| `Glycine_Bonding.mid` | Glycine ($C_2H_5NO_2$) | 115 | 60 ($C 3$) | 0.0 | Pure ground-state fundamental peptide bonding |

### How to Import Clips into Bitwig:
1. **Drag-and-Drop:** Drag any `.mid` file from `presets/bitwig/clips/` into:
   - An **Arrangement Track** lane to place it at the desired bar.
   - A **Clip Launcher** slot to trigger it scene-by-scene or loop dynamically.
2. **Inspect Expressions:**
   - Double-click the imported clip in Bitwig to open the Note Editor (`Tab` or double-click).
   - In the Expression Selector at the bottom of the Note Editor, switch between **Velocity**, **Pressure**, and **Timbre**.
   - Notice the distinct per-note curve elevations corresponding to chemical bond strengths and atomic properties.
3. **Clip Operators (Generative Variation):**
   - In Bitwig's Inspector panel for the clip, try adjusting **Chance** (e.g. 75% on secondary valence hits) or **Recurrence** (e.g. `!4 of 4` for periodic fill substitutions).
