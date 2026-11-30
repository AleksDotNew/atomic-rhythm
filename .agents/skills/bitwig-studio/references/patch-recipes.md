# Bitwig Studio v5.3+ Stock Patch Recipes

Step-by-step blueprints for building generative instruments, sound design patches, and production devices using only Bitwig Studio stock tools.

---

## Recipe 1: Generative Euclidean / Molecular Note Generator (Note Grid)

**Goal:** Create a self-generating, evolving melodic/rhythmic sequence in a specified musical scale (e.g. D Dorian) with Euclidean distribution and velocity dynamics.

### Patch Architecture in Note Grid:
1. **Clock & Phase Base:**
   * Insert a **Phasor** module set to `1/16` notes.
   * Connect Phasor output to the phase input of a **Counter** module.
2. **Euclidean Gate Generation:**
   * Insert a **Probable** module (set probability to ~75%).
   * Route the Counter trigger output into the Gate input of **Probable**.
   * Take the gate output to a **Gate Out** module (or route into **Note Out** gate input).
3. **Pitched Melodic Generation:**
   * Insert a **Dice** or **Random** module triggered by the Counter.
   * Send the random value into a **Steps** module (8 or 16 steps) to give the melody a looping recognizable motif.
   * Connect the Steps output into a **Quantizer** module.
   * In the **Quantizer**, enable notes for your desired scale (e.g., `D, E, F, G, A, B, C` for D Dorian).
   * Route Quantizer pitch output to **Note Out** Pitch input.
4. **Velocity Dynamics:**
   * Connect an **AHD** envelope triggered by the gate into the Velocity input of **Note Out**.
   * Add a subtle **LFO** module modulating the AHD decay time so accents evolve over 4 bars.
5. **Downstream Usage:**
   * Place any instrument (e.g. **Polymer** or **Sampler**) directly after this **Note Grid** device on the track!

---

## Recipe 2: Monolithic Industrial Techno Kick & Sub-Rumble (Poly Grid)

**Goal:** Self-contained analog kick drum and rolling offbeat sub-rumble in a single Poly Grid instance, perfectly in phase and sub-frequency aligned.

### Patch Architecture in Poly Grid:
1. **The Kick Transient & Body:**
   * Add a **Sine** oscillator.
   * Insert an **AHD** envelope (Attack: 0 ms, Hold: 10 ms, Decay: 180 ms).
   * Route the AHD envelope to the **Pitch** input of the Sine oscillator with +36 semitones depth (this creates the punchy 808/909 pitch drop).
   * Insert a second **AHD** envelope for amplitude (Hold: 20 ms, Decay: 280 ms).
   * Route the Sine oscillator into a **Saturator** or **Wavefolder** module to add crunchy upper harmonics.
2. **The Offbeat Rumble Tail:**
   * Split the output of the Saturator.
   * Send one copy into a **Delay** module (set to 3/16 dotted eighth-note delay, Feedback: 45%).
   * Follow the Delay with an **SVF Lowpass Filter** (cutoff set to 120 Hz, slope 24 dB/oct).
   * Insert a **Multiply** (VCA) module on the rumble path.
   * Invert the Kick amplitude envelope and connect it to the Multiply module so the rumble cleanly ducks whenever the main kick strikes (instant zero-latency sidechain!).
3. **Master Output:**
   * Sum the dry kick and the ducked rumble into **Audio Out**.
   * Put an **Audio FX Tool** right after Poly Grid, set low-end mono width below 120 Hz to 100% Mono.

---

## Recipe 3: Resonant Acoustic Pluck / Modal Resonator (Poly Grid)

**Goal:** Physical modeling synthesis producing organic marimba, wooden kalimba, or metallic bells.

### Patch Architecture:
1. **Exciter (The Strike):**
   * Insert a **Noise** generator.
   * Gate the Noise with a micro-decay **AHD** envelope (Attack: 0 ms, Decay: 5 ms). This produces an acoustic impulse click.
2. **Resonator Body (The Cavity):**
   * Route the noise click into a **Comb Filter** module.
   * Connect incoming note pitch (**Pitch In**) to the Comb filter's pitch input so it tracks the keyboard with 1v/oct accuracy.
   * Set Comb resonance/feedback to ~92% (damping around 3.5 kHz to simulate wooden material).
3. **Harmonic Enrichment:**
   * Parallel the Comb filter into a **Resonator** module tuned to the 3rd and 5th harmonics.
4. **Stereo Dispersion:**
   * Connect a **Voice Index** module to a **Pan** module so successive polyphonic voices spread gently between Left and Right channels.

---

## Recipe 4: Dynamic Morphing Lead in Polymer + Modulators

**Goal:** Modern expressive solo/lead synth using Bitwig's Polymer and native modulators.

1. **Polymer Configuration:**
   * **Oscillator:** Select **Wavetable** (choose factory wavetable `Vocal Morph` or `Analog Dirt`).
   * **Filter:** Select **Sallen-Key** (set Drive to +6 dB, resonance to 35%).
   * **Envelope:** Set Attack: 5 ms, Decay: 350 ms, Sustain: 60%, Release: 200 ms.
2. **Modulator Layering:**
   * Add a **Curves (MSEG)** modulator to Polymer:
     * Draw an aggressive rhythmic curve.
     * Assign Curves modulation to the Wavetable **Position** parameter (+45%).
   * Add a **Parseq-8** modulator:
     * Set 8 alternating step values.
     * Assign Parseq-8 to Sallen-Key **Cutoff** frequency. Every time a new note is played, the filter cutoff hops to a new musical frequency.
   * Add a **Note Sidechain** modulator:
     * Map incoming **Velocity** to Polymer's Filter Drive and Reverb Send. Soft notes play clean; hard strikes distort aggressively.
3. **Chain Audio FX:**
   * Add **Delay+** (Color mode, ducking enabled).
   * Add **Reverb** with high damping.

---

## Recipe 5: Zero-Plugin Drum Machine with Operator Humanization

**Goal:** Hyper-realistic, non-repetitive drum rack using stock Drum Machine and Clip Operators.

1. **Drum Machine Setup:**
   * Pad 1 (C1): **E-Kick** (Snap: 70%, Decay: 250 ms).
   * Pad 2 (D1): **E-Snare** (Tone: 180 Hz, Snappy: 85%).
   * Pad 3 (F#1): **E-Hat** (Closed, Decay: 45 ms).
   * Pad 4 (A#1): **E-Hat** (Open, Choke group: 1).
2. **Clip Operator Programming:**
   * In a 2-bar MIDI clip:
     * Place 16th-note closed hi-hats across all steps.
     * Select odd 16th hats $\to$ set **Chance** to 65%.
     * Select hats on beat 4 of Bar 2 $\to$ set **Recurrence** to `2 of 2` and add **Ratcheting (3)** for an automatic triplet roll every second bar.
     * On the snare on Bar 2 Beat 4 $\to$ set Recurrence to `2 of 4` with an alternative ghost snare firing on `!2 of 4`.
3. **Audio FX Chain on Drum Machine:**
   * Add **Transient Split**:
     * In the **Transient** chain: add **Saturator** (drive +3 dB) and a gentle **EQ+** high shelf boost at 8 kHz.
     * In the **Tonal** chain: add **Dynamics** (compressor with 4:1 ratio) to glue the drum bodies together.
   * Add **Peak Limiter** on the output set to -0.3 dB True Peak.
