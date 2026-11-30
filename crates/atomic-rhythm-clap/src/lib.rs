//! Atomic Rhythm CLAP Note FX Plugin.
//!
//! A real-time molecular polyrhythmic MIDI generator and per-note MPE
//! expression engine designed for Bitwig Studio 5.3+ and The Grid.

pub mod editor;
pub mod params;
pub mod process;

use std::sync::Arc;

use nih_plug::prelude::*;
use params::AtomicRhythmParams;
use process::{NoteScheduler, TransportSnapshot};

/// Atomic Rhythm CLAP Note FX plugin instance.
pub struct AtomicRhythmPlugin {
    /// Bitwig automatable parameters.
    pub params: Arc<AtomicRhythmParams>,
    /// Sample-accurate transport-synchronized note scheduler.
    pub scheduler: NoteScheduler,
}

impl Default for AtomicRhythmPlugin {
    fn default() -> Self {
        Self::with_params(Arc::new(AtomicRhythmParams::default()))
    }
}

impl AtomicRhythmPlugin {
    /// Create a new plugin instance with the specified parameter set.
    pub fn with_params(params: Arc<AtomicRhythmParams>) -> Self {
        Self {
            params,
            scheduler: NoteScheduler::new(),
        }
    }
}

impl Plugin for AtomicRhythmPlugin {
    const NAME: &'static str = "Atomic Rhythm";
    const VENDOR: &'static str = "Atomic Rhythm Project";
    const URL: &'static str = "https://github.com/atomic-rhythm";
    const EMAIL: &'static str = "info@atomic-rhythm.audio";

    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    // Pure Note FX plugin without audio processing ports
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[];

    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;
    const MIDI_OUTPUT: MidiConfig = MidiConfig::MidiCCs;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        editor::create_editor(self.params.clone())
    }

    fn reset(&mut self) {
        self.scheduler.reset();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let num_samples = buffer.samples();
        let transport = TransportSnapshot::from_transport(context.transport());

        self.scheduler
            .process_block(&transport, num_samples, &self.params, |event| {
                context.send_event(event)
            });

        ProcessStatus::Normal
    }
}

impl ClapPlugin for AtomicRhythmPlugin {
    const CLAP_ID: &'static str = "com.atomic-rhythm.note-fx";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Molecular Polyrhythmic Note FX & The Grid Companion");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::NoteEffect, ClapFeature::Utility];
}

nih_export_clap!(AtomicRhythmPlugin);
