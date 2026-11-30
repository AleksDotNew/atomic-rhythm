use std::sync::Arc;

use atomic_rhythm_clap::params::{AtomicRhythmParams, PlaybackMode, ScaleOption};
use atomic_rhythm_clap::AtomicRhythmPlugin;
use nih_plug::prelude::*;

/// Mirror struct matching the private memory layout of `nih_plug::context::process::Transport`.
#[allow(dead_code)]
#[derive(Debug, Clone)]
struct MockTransportLayout {
    playing: bool,
    recording: bool,
    preroll_active: Option<bool>,
    sample_rate: f32,
    tempo: Option<f64>,
    time_sig_numerator: Option<i32>,
    time_sig_denominator: Option<i32>,
    pos_samples: Option<i64>,
    pos_seconds: Option<f64>,
    pos_beats: Option<f64>,
    bar_start_pos_beats: Option<f64>,
    bar_number: Option<i32>,
    loop_range_samples: Option<(i64, i64)>,
    loop_range_seconds: Option<(f64, f64)>,
    loop_range_beats: Option<(f64, f64)>,
}

fn create_mock_transport(playing: bool, sample_rate: f32, tempo: f64, pos_beats: f64) -> Transport {
    assert_eq!(
        std::mem::size_of::<MockTransportLayout>(),
        std::mem::size_of::<Transport>(),
        "MockTransportLayout size must match Transport size"
    );
    assert_eq!(
        std::mem::align_of::<MockTransportLayout>(),
        std::mem::align_of::<Transport>(),
        "MockTransportLayout align must match Transport align"
    );

    let layout = MockTransportLayout {
        playing,
        recording: false,
        preroll_active: None,
        sample_rate,
        tempo: Some(tempo),
        time_sig_numerator: Some(4),
        time_sig_denominator: Some(4),
        pos_samples: Some((pos_beats / tempo * 60.0 * sample_rate as f64) as i64),
        pos_seconds: Some(pos_beats / tempo * 60.0),
        pos_beats: Some(pos_beats),
        bar_start_pos_beats: Some((pos_beats / 4.0).floor() * 4.0),
        bar_number: Some((pos_beats / 4.0).floor() as i32),
        loop_range_samples: None,
        loop_range_seconds: None,
        loop_range_beats: None,
    };

    unsafe { std::mem::transmute::<MockTransportLayout, Transport>(layout) }
}

struct MockProcessContext {
    transport: Transport,
    events_in: Vec<NoteEvent<()>>,
    events_out: Vec<NoteEvent<()>>,
}

impl MockProcessContext {
    fn new(transport: Transport) -> Self {
        Self {
            transport,
            events_in: Vec::new(),
            events_out: Vec::new(),
        }
    }
}

impl ProcessContext<AtomicRhythmPlugin> for MockProcessContext {
    fn plugin_api(&self) -> PluginApi {
        PluginApi::Clap
    }

    fn execute_background(&self, _task: ()) {}
    fn execute_gui(&self, _task: ()) {}

    fn transport(&self) -> &Transport {
        &self.transport
    }

    fn next_event(&mut self) -> Option<NoteEvent<()>> {
        if self.events_in.is_empty() {
            None
        } else {
            Some(self.events_in.remove(0))
        }
    }

    fn send_event(&mut self, event: NoteEvent<()>) {
        self.events_out.push(event);
    }

    fn set_latency_samples(&self, _samples: u32) {}
    fn set_current_voice_capacity(&self, _capacity: u32) {}
}

fn create_test_buffer<'a>(channel: &'a mut [f32]) -> Buffer<'a> {
    let num_samples = channel.len();
    let mut buffer = Buffer::default();
    unsafe {
        buffer.set_slices(num_samples, |output_slices| {
            *output_slices = vec![channel];
        });
    }
    buffer
}

#[test]
fn test_plugin_metadata() {
    assert_eq!(AtomicRhythmPlugin::NAME, "Atomic Rhythm");
    assert_eq!(AtomicRhythmPlugin::VENDOR, "Atomic Rhythm Project");
    assert_eq!(AtomicRhythmPlugin::URL, "https://github.com/atomic-rhythm");
    assert_eq!(AtomicRhythmPlugin::EMAIL, "info@atomic-rhythm.audio");
    assert_eq!(AtomicRhythmPlugin::AUDIO_IO_LAYOUTS.len(), 0);
    assert_eq!(AtomicRhythmPlugin::MIDI_INPUT, MidiConfig::MidiCCs);
    assert_eq!(AtomicRhythmPlugin::MIDI_OUTPUT, MidiConfig::MidiCCs);
    assert_eq!(AtomicRhythmPlugin::CLAP_ID, "com.atomic-rhythm.note-fx");
    assert_eq!(
        AtomicRhythmPlugin::CLAP_DESCRIPTION,
        Some("Molecular Polyrhythmic Note FX & The Grid Companion")
    );
    assert!(AtomicRhythmPlugin::CLAP_FEATURES.contains(&ClapFeature::NoteEffect));
    assert!(AtomicRhythmPlugin::CLAP_FEATURES.contains(&ClapFeature::Utility));
}

#[test]
fn test_parameters_defaults_and_ranges() {
    let plugin = AtomicRhythmPlugin::default();
    let params = &plugin.params;

    // Preset
    assert!(params.preset.value() >= 0 && params.preset.value() <= 70);

    // Temperature (0..100, default 20)
    assert_eq!(params.temperature.value(), 20.0);

    // Excitation (0..1, default 0)
    assert_eq!(params.excitation.value(), 0.0);

    // Atoms per bar (1..8, default 2)
    assert_eq!(params.atoms_per_bar.value(), 2);

    // Root note (24..72, default 36)
    assert_eq!(params.root_note.value(), 36);

    // Scale default
    assert_eq!(params.scale.value(), ScaleOption::NaturalMinor);

    // Dynamic range (0..1, default 0.8)
    assert!((params.dynamic_range.value() - 0.8).abs() < 1e-4);

    // Mode default
    assert_eq!(params.mode.value(), PlaybackMode::Sequential);
}

#[test]
fn test_process_cycle_playing_emits_notes_and_mpe() {
    let mut plugin = AtomicRhythmPlugin::default();

    let mut channel = vec![0.0f32; 256];
    let mut buffer = create_test_buffer(&mut channel);
    let mut aux = AuxiliaryBuffers {
        inputs: &mut [],
        outputs: &mut [],
    };

    // Transport at 120 BPM, 44100 Hz, starting at beat 0.0 (covers sample block of 256 samples)
    let transport = create_mock_transport(true, 44100.0, 120.0, 0.0);
    let mut context = MockProcessContext::new(transport);

    let status = plugin.process(&mut buffer, &mut aux, &mut context);
    assert_eq!(status, ProcessStatus::Normal);

    // We should have emitted events for tick 0 (beat 0.0)
    let note_ons: Vec<_> = context
        .events_out
        .iter()
        .filter(|e| matches!(e, NoteEvent::NoteOn { .. }))
        .collect();

    assert!(!note_ons.is_empty(), "Expected NoteOn events at beat 0");

    // Check MPE expressions: PolyPressure and PolyVolume emitted
    let poly_pressures: Vec<_> = context
        .events_out
        .iter()
        .filter(|e| matches!(e, NoteEvent::PolyPressure { .. }))
        .collect();
    let poly_volumes: Vec<_> = context
        .events_out
        .iter()
        .filter(|e| matches!(e, NoteEvent::PolyVolume { .. }))
        .collect();

    assert_eq!(
        poly_pressures.len(),
        note_ons.len(),
        "Each NoteOn must have an accompanying PolyPressure"
    );
    assert_eq!(
        poly_volumes.len(),
        note_ons.len(),
        "Each NoteOn must have an accompanying PolyVolume"
    );

    // Verify bounds of MPE values
    if let NoteEvent::PolyPressure { pressure, .. } = poly_pressures[0] {
        assert!(*pressure >= 0.15 && *pressure <= 1.0);
    }
    if let NoteEvent::PolyVolume { gain, .. } = poly_volumes[0] {
        assert!(*gain >= 0.0 && *gain <= 1.0);
    }
}

#[test]
fn test_transport_stop_flushes_active_notes_with_note_off() {
    let mut plugin = AtomicRhythmPlugin::default();

    let mut channel = vec![0.0f32; 256];
    let mut aux = AuxiliaryBuffers {
        inputs: &mut [],
        outputs: &mut [],
    };

    // 1. Play first block to start notes
    let mut buffer = create_test_buffer(&mut channel);
    let transport_play = create_mock_transport(true, 44100.0, 120.0, 0.0);
    let mut context_play = MockProcessContext::new(transport_play);
    plugin.process(&mut buffer, &mut aux, &mut context_play);

    let note_ons_count = context_play
        .events_out
        .iter()
        .filter(|e| matches!(e, NoteEvent::NoteOn { .. }))
        .count();
    assert!(note_ons_count > 0, "Expected notes to be playing");

    // 2. Next block: transport stopped
    let mut buffer2 = create_test_buffer(&mut channel);
    let transport_stop = create_mock_transport(false, 44100.0, 120.0, 0.05);
    let mut context_stop = MockProcessContext::new(transport_stop);
    plugin.process(&mut buffer2, &mut aux, &mut context_stop);

    let note_offs_count = context_stop
        .events_out
        .iter()
        .filter(|e| matches!(e, NoteEvent::NoteOff { .. }))
        .count();
    assert_eq!(
        note_offs_count, note_ons_count,
        "Stopping transport must flush all sounding notes with NoteOff"
    );

    // 3. Third block: still stopped -> 0 events
    let mut buffer3 = create_test_buffer(&mut channel);
    let transport_still_stopped = create_mock_transport(false, 44100.0, 120.0, 0.05);
    let mut context_still_stopped = MockProcessContext::new(transport_still_stopped);
    plugin.process(&mut buffer3, &mut aux, &mut context_still_stopped);
    assert_eq!(
        context_still_stopped.events_out.len(),
        0,
        "No events should be sent when already stopped"
    );
}

#[test]
fn test_preset_formatter_and_parser() {
    let plugin = AtomicRhythmPlugin::default();
    let preset_param = &plugin.params.preset;

    // Test formatter on 0
    let h_str = preset_param.to_string();
    assert_eq!(h_str, "Hydrogen (Protium)");

    // Test string parser
    let parsed = preset_param.string_to_normalized_value("Hydrogen (Protium)");
    assert!(parsed.is_some());

    // Test find by molecule id / name
    let parsed_testo = preset_param.string_to_normalized_value("testosterone");
    assert!(parsed_testo.is_some());
}

#[test]
fn test_overlay_vs_sequential_mode() {
    let mut channel = vec![0.0f32; 256];
    let mut aux = AuxiliaryBuffers {
        inputs: &mut [],
        outputs: &mut [],
    };

    // Sequential mode plugin
    let params_seq = Arc::new(AtomicRhythmParams::new(
        44, // Testosterone
        20.0,
        0.0,
        2,
        36,
        ScaleOption::NaturalMinor,
        0.8,
        PlaybackMode::Sequential,
    ));
    let mut plugin_seq = AtomicRhythmPlugin::with_params(params_seq);
    let mut buffer1 = create_test_buffer(&mut channel);
    let transport1 = create_mock_transport(true, 44100.0, 120.0, 0.0);
    let mut context1 = MockProcessContext::new(transport1);
    plugin_seq.process(&mut buffer1, &mut aux, &mut context1);

    // Overlay mode plugin
    let params_overlay = Arc::new(AtomicRhythmParams::new(
        44, // Testosterone
        20.0,
        0.0,
        2,
        36,
        ScaleOption::NaturalMinor,
        0.8,
        PlaybackMode::Overlay,
    ));
    let mut plugin_overlay = AtomicRhythmPlugin::with_params(params_overlay);
    let mut buffer2 = create_test_buffer(&mut channel);
    let transport2 = create_mock_transport(true, 44100.0, 120.0, 0.0);
    let mut context2 = MockProcessContext::new(transport2);
    plugin_overlay.process(&mut buffer2, &mut aux, &mut context2);

    assert_eq!(plugin_seq.params.mode.value(), PlaybackMode::Sequential);
    assert_eq!(plugin_overlay.params.mode.value(), PlaybackMode::Overlay);
    assert!(!context1.events_out.is_empty());
    assert!(!context2.events_out.is_empty());
}

#[test]
fn test_custom_smiles_molecule_override() {
    let plugin = AtomicRhythmPlugin::default();

    // Set custom SMILES for Aspirin
    {
        let mut custom = plugin.params.custom_smiles.write();
        *custom = Some("CC(=O)Oc1ccccc1C(=O)O".to_string());
    }

    let mut channel = vec![0.0f32; 256];
    let mut buffer = create_test_buffer(&mut channel);
    let mut aux = AuxiliaryBuffers {
        inputs: &mut [],
        outputs: &mut [],
    };

    let mut plugin_mut = plugin;
    let transport = create_mock_transport(true, 44100.0, 120.0, 0.0);
    let mut context = MockProcessContext::new(transport);

    let status = plugin_mut.process(&mut buffer, &mut aux, &mut context);
    assert_eq!(status, ProcessStatus::Normal);
    assert!(
        !context.events_out.is_empty(),
        "Custom SMILES molecule should generate notes"
    );
}

#[test]
fn test_note_duration_expiration_over_blocks() {
    let mut plugin = AtomicRhythmPlugin::default();
    let mut channel = vec![0.0f32; 256];
    let mut aux = AuxiliaryBuffers {
        inputs: &mut [],
        outputs: &mut [],
    };

    // Hydrogen note duration is 12 ticks = 0.125 beats
    // At 120 BPM, 44100 Hz: 1 beat = 22050 samples.
    // 0.125 beats = 2756.25 samples.
    // Let's run block 1 at beat 0.0 (samples 0..256 -> beats 0.0..0.0116)
    let mut buffer1 = create_test_buffer(&mut channel);
    let transport1 = create_mock_transport(true, 44100.0, 120.0, 0.0);
    let mut context1 = MockProcessContext::new(transport1);
    plugin.process(&mut buffer1, &mut aux, &mut context1);

    assert!(context1
        .events_out
        .iter()
        .any(|e| matches!(e, NoteEvent::NoteOn { .. })));
    assert!(!context1
        .events_out
        .iter()
        .any(|e| matches!(e, NoteEvent::NoteOff { .. })));

    // Now run block at beat 0.120 (covers beat 0.120 to ~0.131, which crosses 0.125 expiration!)
    let mut buffer2 = create_test_buffer(&mut channel);
    let transport2 = create_mock_transport(true, 44100.0, 120.0, 0.120);
    let mut context2 = MockProcessContext::new(transport2);
    plugin.process(&mut buffer2, &mut aux, &mut context2);

    let note_offs: Vec<_> = context2
        .events_out
        .iter()
        .filter(|e| matches!(e, NoteEvent::NoteOff { .. }))
        .collect();
    assert_eq!(
        note_offs.len(),
        1,
        "Note must expire and emit NoteOff when duration ends"
    );
}

#[test]
fn test_invalid_custom_smiles_graceful_fallback() {
    let plugin = AtomicRhythmPlugin::default();

    {
        let mut custom = plugin.params.custom_smiles.write();
        *custom = Some("INVALID_SYNTAX_(((".to_string());
    }

    let mut channel = vec![0.0f32; 256];
    let mut buffer = create_test_buffer(&mut channel);
    let mut aux = AuxiliaryBuffers {
        inputs: &mut [],
        outputs: &mut [],
    };

    let mut plugin_mut = plugin;
    let transport = create_mock_transport(true, 44100.0, 120.0, 0.0);
    let mut context = MockProcessContext::new(transport);

    // Must not panic on invalid SMILES syntax; gracefully fall back to preset
    let status = plugin_mut.process(&mut buffer, &mut aux, &mut context);
    assert_eq!(status, ProcessStatus::Normal);
    assert!(!context.events_out.is_empty());
}

#[test]
fn test_transport_seek_flushes_notes() {
    let mut plugin = AtomicRhythmPlugin::default();
    let mut channel = vec![0.0f32; 256];
    let mut aux = AuxiliaryBuffers {
        inputs: &mut [],
        outputs: &mut [],
    };

    // 1. Play at beat 0.0 (triggers hit on step 0)
    let mut buffer1 = create_test_buffer(&mut channel);
    let transport1 = create_mock_transport(true, 44100.0, 120.0, 0.0);
    let mut context1 = MockProcessContext::new(transport1);
    plugin.process(&mut buffer1, &mut aux, &mut context1);

    let note_ons = context1
        .events_out
        .iter()
        .filter(|e| matches!(e, NoteEvent::NoteOn { .. }))
        .count();
    assert!(note_ons > 0, "Beat 0.0 must trigger NoteOn");

    // 2. Playhead jumps to beat 4.0 (transport jump / seek)
    let mut buffer2 = create_test_buffer(&mut channel);
    let transport2 = create_mock_transport(true, 44100.0, 120.0, 4.0);
    let mut context2 = MockProcessContext::new(transport2);
    plugin.process(&mut buffer2, &mut aux, &mut context2);

    // Should have sent NoteOff for the active notes from beat 0.0
    let note_offs = context2
        .events_out
        .iter()
        .filter(|e| matches!(e, NoteEvent::NoteOff { .. }))
        .count();
    assert!(note_offs > 0, "Transport seek must flush old active notes");
}
