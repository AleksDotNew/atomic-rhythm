# The Grid Modules Reference — Bitwig Studio v5.3+

The Grid is Bitwig Studio's fully modular sound design environment, available in three device variants:
* **Poly Grid:** Polyphonic modular instrument (synthesizer/sampler).
* **FX Grid:** Modular audio effect (stereo or multi-channel audio processor).
* **Note Grid:** Modular Note FX device (generative sequencer, arpeggiator, MIDI transformer).

---

## 1. Grid Signal Types & Color Codes

Every connection in The Grid is color-coded by its mathematical nature:

| Cable Color | Signal Type | Range / Semantics | Key Usage |
|---|---|---|---|
| **Yellow** | **Audio / Value** | Typically -1.0 to +1.0 (bipolar) or 0.0 to 1.0 (unipolar) | Audio signals, DC control voltages, filter audio in/out. |
| **Orange** | **Gate / Trigger** | 0.0 (Off) or 1.0 (On) | Note on/off gates, clock pulses, envelope triggers, reset events. |
| **Purple** | **Phase** | Continuous ramp from 0.0 to 1.0 per cycle/period | Drives oscillators, wavetables, sequencers, LFOs, and step counters. |
| **Blue** | **Pitch** | 0.1 per octave (standard Bitwig pitch scale: 0 = C3) | Oscillator 1v/oct pitch inputs, scale quantizers, key tracking. |
| **Green** | **Data / Logic** | Discrete integers or Boolean values | Multi-channel routing, index selection, step IDs. |

> **Pro Tip:** Signals can be freely converted. Plugging a Yellow audio signal into an Orange gate input creates a comparator (high when > 0.5). Plugging a Purple phase ramp into a Wavetable or Steps module scrubs its position.

---

## 2. Complete Module Catalogue by Category

### I/O & Hardware
* **Audio In / Audio Out:** Stereo audio connections to/from the host device chain.
* **Note In / Note Out:** Extracts Pitch, Gate, Velocity, Pressure (Aftertouch), Timbre (Slide/Y-axis MPE), and Release from incoming notes; outputs notes downstream.
* **CC In / CC Out:** MIDI Continuous Controller inputs and outputs.
* **HW CV In / Out:** Direct DC-coupled hardware CV/Gate interfacing with Eurorack modular gear.

### Oscillators & Generators
* **Sine, Triangle, Sawtooth, Pulse:** Fundamental analog-modeled oscillators with hard sync, pulse-width, and phase inputs.
* **Swarm:** Multi-oscillator supersaw/chorus cluster with density and detune spread.
* **Wavetable:** Dual-dimensional wavetable oscillator reading Bitwig's stock `.wt` files. Modulate the Phase or Position port for dynamic timbral sweeps.
* **Sampler:** Embedded multisample playback engine reading factory soundbanks. Supports loop points, root key mapping, and granular scrubbing.
* **Noise:** White, pink, and colored noise generators with sample-and-hold rate control.
* **Phase (Phasor):** Primary phase engine. Generates continuous 0..1 ramps synced to host tempo (e.g. 1/4, 1/8, 1/16, or Hertz).

### Envelopes & Modulators
* **ADSR:** Classic 4-stage amplitude and modulation envelope with curve controls.
* **AHD:** Attack-Hold-Decay envelope, essential for percussive transients (kicks, snares, plucks).
* **AR:** Attack-Release envelope with gate retriggering.
* **Segment:** Custom breakpoint envelope module with curvature control per stage.
* **Follower:** Audio envelope follower with adjustable attack/decay smoothing. Extracts dynamics from incoming drum audio.

### Filters (Zero-Delay Feedback)
* **SVF (State-Variable Filter):** Clean, versatile 12 dB/oct filter with simultaneous Low-pass, High-pass, and Band-pass outputs.
* **Ladder:** Moog-style 24 dB/oct resonant filter with warm saturation when driven hard.
* **Sallen-Key:** Korg MS-20 style aggressive, dirty filter with self-oscillating resonance.
* **Comb:** Resonant feedback delay line filter with damping; essential for physical modeling (strings, pipes, metallic hits).
* **XP (Extreme Pole):** Multi-mode analog-character filter with non-linear feedback and drive.
* **Resonator:** Tuned ringing bandpass filter bank for modal acoustic synthesis.

### Shapers, Saturation & Distortion
* **Saturator:** Smooth tube/tape soft-clipper.
* **Clipper:** Hard brickwall digital clipper for punchy transients.
* **Wavefolder:** West-Coast Buchla-style wave folding; folds signal peaks back on themselves, creating complex odd/even harmonics from simple sines.
* **Cheby (Chebyshev):** Polynomial shaper that generates precise harmonic overtones based on input level.
* **Bit-8:** Bit-depth and sample-rate reduction (bitcrusher) with anti-aliasing filter.
* **Rectifier:** Full-wave and half-wave rectification for octave-up frequency doubling and aggressive grit.

### Math & Signal Processing
* **Add / Subtract:** Sums or offsets signals.
* **Multiply:** Ring modulation / VCA / Amplitude modulation when multiplying two audio signals; attenuates when multiplying audio by control voltage.
* **Divide:** Scale reduction or frequency ratio division.
* **Min / Max:** Analog-logic diode simulation (Min = low-pass gate / logic AND; Max = logic OR).
* **Modulo (%):** Wraps signals back into range, creating stepped or metallic geometric wave shapes.
* **Abs:** Converts bipolar signals to unipolar absolute values.

### Logic, Clock & Phase Operations
* **Clock & Clock Dividers (/2, /4, /8):** Host-synchronized pulse trains.
* **Phasor:** Clock-synced phase ramp (frequency set by musical divisions like 1/16, 1/8t, 1/4).
* **Counter:** Steps through integers upon receiving clock triggers. Reset input allows creating arbitrary polyrhythmic step lengths (e.g., reset at 5 for a 5/16 loop).
* **Steps:** Step sequencer reading from phase or clock input. Can store pitch, velocity, or modulation values per step.
* **Probable / Dice:** Stochastic gates and random number generators with probability thresholds.
* **Latch (Sample & Hold):** Freezes the value on the data input whenever a trigger pulse hits the gate input.
* **Toggle (Flip-Flop):** Toggles output state (0 or 1) on each rising trigger edge.

### Delay & Space
* **Delay:** Sample-accurate delay with feedback and host sync. Can be modulated at audio-rate for chorus/flanger/karplus-strong synthesis.
* **Long Delay:** Multi-second delay buffer for ambient soundscapes and Frippertronics tape loops.
* **Pitch Delay:** Granular pitch-shifting delay line.

### Voice & Polyphony
* **Voice Index:** Outputs the number of the currently active voice (0, 1, 2, 3...). Ideal for round-robin pan/filter modulation across polyphonic chords.
* **Voice Stacking:** Spreads unison voices across stereo panorama, detuning, or filter cutoffs.
* **Transport:** Outputs host state: Playing (Gate), Tempo (BPM), Beat Phase, Bar Position.
