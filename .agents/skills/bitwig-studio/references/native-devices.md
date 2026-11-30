# Bitwig Studio v5.3+ Native Devices & Modulation Reference

Bitwig Studio 5.3 includes a self-contained production ecosystem. No third-party VSTs or external plugins are required to achieve professional, cutting-edge sound design, synthesis, mixing, and generative sequencing.

---

## 1. Native Instruments

| Device | Type | Core Strengths & Sound Design Tips |
|---|---|---|
| **Polymer** | Modular Hybrid Synth | Choose any Oscillator (Wavetable, Swarm, Pulse, Phase, etc.) + Filter (Ladder, Sallen-Key, SVF, Comb) + Envelope. Fastest way to design production-grade bass, leads, and plucks with pristine zero-delay feedback filters. |
| **Phase-4** | 4-Operator Phase Synth | Combines Yamaha-style Phase Modulation (FM) and Casio-style Phase Distortion. Exceptional for metallic chimes, complex evolving pads, Reese basses, and hyper-modern bell leads. |
| **Polysynth** | Subtractive Poly Synth | Classic dual-oscillator subtractive architecture with sub-oscillator, noise, and flexible unision. Great for vintage analog brass, warm strings, and 80s synthwave pads. |
| **Sampler** | Advanced Multisampler | Five playback modes: Classic, Texture (Granular timestretching), Cycles (Wavetable resynthesis), 1-Shot, and Ping-Pong. Right-click slices samples directly into Drum Machine pads. |
| **Drum Machine** | Pad Container | 16-pad drum container. Each pad is its own independent sub-chain (can host Polymer, Sampler, E-Drums, and per-pad Audio FX). Supports choke groups and multi-out routing. |
| **FM-4** | 4-Operator FM Synth | Pure frequency modulation with 8 algorithms, feedback loops, and individual operator envelopes. Classic punchy DX7 bass, hollow electric pianos, and digital percussion. |
| **E-Drums** | Dedicated Drum Synths | `E-Kick`, `E-Snare`, `E-Hat`, `E-Clap`, `E-Tom`, `E-Cowbell`. Algorithmic analog drum modeling with direct pitch envelopes and snap/body controls. |
| **Organ** | Tonewheel Organ | 9 drawbars, percussion, scanner vibrato, and Leslie speaker modeling. Perfect for soulful gospel, jazz, and rock hammond tones. |

---

## 2. Native Note FX (MIDI Processing & Generation)

Note FX devices process note streams before they hit an instrument:

* **Note Grid:** Full modular Note FX environment. Generates and manipulates pitches, gates, and polyphonic MPE data mathematically.
* **Arpeggiator:** Far beyond a standard arp: includes independent step velocity, humanization, strumming timing, skip probability, and polyrhythmic octave patterns.
* **Micro-pitch:** Real-time microtonal retuning supporting `.scl` Scala files, just intonation, Bohlen-Pierce, and custom micro-intervals.
* **Note Pitch Shifter:** Shifts pitch by semitones and fine cents with scale-quantization lock.
* **Strum:** Offsets chord notes in time to simulate guitar picking, fingerstyle harps, or flamenco flourishes.
* **Chords & Multi-note:** Generates polyphonic harmonic chords from single key triggers with inversions and spread.
* **Velocity Curve & Humanize:** Shapes velocity dynamics and injects microtiming/pitch jitter for natural live feel.
* **Note Length:** Forces fixed gate times, latches notes, or creates rhythmic staccato chops.
* **Drum-to-Notes:** Converts drum trigger pads into pitched melodic sequences.

---

## 3. Native Audio FX

### Dynamics & Gain Staging
* **Dynamics:** Precision compressor/expander with upward and downward compression, lookahead, and external sidechain filter.
* **Transient Split:** Splits incoming audio into **Transient** (clicks, attacks) and **Tonal** (body, sustain) components. Allows compressing or saturating the snap of a drum without affecting the tail!
* **Peak Limiter:** Transparent brickwall master limiter with true-peak oversampling.
* **Gate:** Noise gate with hysteresis and sidechain frequency detection.

### EQ & Filters
* **EQ+:** 8-band surgical parametric EQ with integrated spectrum analyzer, dynamic EQ modes, and high/low resonant cuts.
* **Filter+:** Compact filter container featuring all Grid filter algorithms (Ladder, Sallen-Key, SVF) with built-in waveshaping drive.
* **Sweep:** Dual-filter multi-mode morphing processor with interactive LFO routing.
* **Resonator Bank:** 6 tuned bandpass resonators with stereo spread, turning noise or drum transients into tuned acoustic resonances.

### Time, Space & Modulation
* **Delay+:** Dual-mode delay (Color / Digital) with ducking, saturation, flutter, and stereo cross-feed.
* **Reverb:** Algorithmic hall/room/plate reverb with early reflection dispersion and damping.
* **Convolution:** Impulse-response reverb and cabinet simulator reading factory or custom IR WAV files.
* **Flanger+, Chorus+, Phaser+:** High-density, rich modulation effects with BBD and digital modes.
* **Rotary:** Leslie rotating horn/drum speaker emulator with drive and stereo horn separation.

### Distortion & Character
* **Saturator:** Multi-stage soft clipper with pre/post-EQ and warm odd/even harmonic coloration.
* **Bit-8:** Gritty bitcrusher and downsampler with anti-aliasing filter.
* **Distort:** Hard wave-shaping distortion for industrial kicks and screaming synth leads.

### Routing & Container Devices (Bitwig Superpowers)
* **Tool:** Utility device for gain adjustment, phase inversion (L/R), stereo panning, and mid/side width control. Always put this on buses!
* **FX Layer / Chain:** Splits incoming audio in parallel across multiple processing chains.
* **Mid-Side Split:** Splits audio into Mid (mono center) and Side (stereo width) chains for surgical M/S mastering.
* **Multiband Split:** 3-band crossover splitting audio into Low, Mid, and High processing chains.
* **Frequency Split:** 4-band frequency crossover for multi-stage distortion and spatialization.

---

## 4. Modulators (The Universal Modulation Engine)

Any parameter on any Bitwig device (or any VST/CLAP parameter) can be modulated by Bitwig's 40+ native modulators. Click the blue modulation indicator, select a target, and drag the depth.

### Rhythmic & Time-Synced Modulators
* **LFO:** Sine, triangle, saw, pulse, or random shapes synced to musical intervals (1/16, 1/8, 1/4, 1 bar).
* **Steps:** 16-step modulation sequencer with variable loop length and swing.
* **Parseq-8:** 8-stage sequencer that advances on each incoming note or trigger.
* **Segments (MSEG):** Multi-stage envelope generator with customizable curves, looping zones, and freehand drawing.
* **Curves (MSEG):** Dual-curve MSEG with speed multipliers.

### Dynamic & Sidechain Modulators
* **Sidechain:** Follows the volume envelope of any track, bus, or instrument in the project.
* **Audio Rate:** Modulates any parameter directly with raw audio frequencies for cross-modulation.
* **Note Sidechain:** Uses MIDI velocity, pitch, timbre, or gate from any track to modulate effects.

### Math, Logic & Randomness
* **Random:** Outputs a new random stepped value on every incoming note.
* **Chaos:** Strange attractor chaotic trajectory modulation (Lorenz/Rossler models).
* **Math:** Performs real-time math ($A+B$, $A \times B$, $\min(A,B)$, $\max(A,B)$) between two modulator inputs.
* **Voice Control:** Modulates parameters based on which polyphonic voice is triggered.

---

## 5. Operators & Clip Launching (Bitwig 5.3)

Operators add non-linear, probabilistic behavior to MIDI clips without external plugins:

1. **Chance:** Sets a 0–100% trigger probability per note.
2. **Recurrence:** Controls which cycles the note fires on:
   * `1 of 2`: Plays on bar 1, silences on bar 2.
   * `4 of 4`: Fires only on the 4th bar (automatic fill generator!).
3. **Occurrence:**
   * `First`: Plays only when the clip starts looping.
   * `!First`: Plays on every repeat *except* the first.
   * `Prev`: Plays only if the previous note fired.
   * `!Prev`: Plays only if the previous note did *not* fire.
4. **Ratcheting (Subdivisions):** Divides a note into 2, 3, 4, 6, or 8 rapid sub-hits with velocity fades.
