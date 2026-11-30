//! Native egui-based GUI editor for Atomic Rhythm Note FX plugin.
//!
//! Provides a Bitwig Studio-inspired interface featuring:
//! - Dark UI aesthetic with Bitwig orange (`#FF6600`) accents
//! - Molecule selector with canonical presets (0..=70) and chemical stats
//! - Custom SMILES editor with live syntax validation
//! - 16-step Euclidean LED matrix visualizer for active atoms and accents
//! - Bitwig automatable parameter controls
//! - Drag-and-drop / Export MIDI clip generation with full MPE data

use std::sync::Arc;

use atomic_rhythm_core::chem::{parse_smiles, Molecule, ParsedAtom, PRESETS};
use atomic_rhythm_core::midi::builder::build_standard_midi_file_with_excitation;
use atomic_rhythm_core::rhythm::{generate_molecular_rhythm, RhythmSequence};
use nih_plug::prelude::{Editor, ParamSetter};
use nih_plug_egui::create_egui_editor;
use nih_plug_egui::egui::{
    self, vec2, Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, Pos2,
    RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2,
};
use nih_plug_egui::resizable_window::ResizableWindow;
use nih_plug_egui::widgets::ParamSlider;

use crate::params::{AtomicRhythmParams, PlaybackMode, ScaleOption};
use crate::process::parse_active_molecule;

/// Well-known path for exported drag-and-drop MIDI clips.
pub const DRAG_MIDI_FILE_PATH: &str = "/tmp/atomic_rhythm_drag.mid";

/// Bitwig aesthetic color palette.
pub mod colors {
    use super::Color32;

    pub const BG_MAIN: Color32 = Color32::from_rgb(24, 24, 24);
    pub const BG_PANEL: Color32 = Color32::from_rgb(34, 34, 34);
    pub const BG_CARD: Color32 = Color32::from_rgb(28, 28, 28);
    pub const BG_INPUT: Color32 = Color32::from_rgb(18, 18, 18);
    pub const BORDER: Color32 = Color32::from_rgb(56, 56, 56);
    pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(44, 44, 44);

    pub const BITWIG_ORANGE: Color32 = Color32::from_rgb(255, 102, 0);
    pub const BITWIG_ORANGE_GLOW: Color32 = Color32::from_rgb(255, 136, 51);
    pub const BITWIG_ORANGE_DARK: Color32 = Color32::from_rgb(204, 82, 0);

    pub const LED_INACTIVE: Color32 = Color32::from_rgb(38, 38, 38);
    pub const LED_INACTIVE_DOWNBEAT: Color32 = Color32::from_rgb(48, 48, 48);
    pub const LED_ACTIVE: Color32 = Color32::from_rgb(255, 102, 0);
    pub const LED_ACCENT: Color32 = Color32::from_rgb(255, 170, 51);
    pub const LED_ACCENT_STROKE: Color32 = Color32::from_rgb(255, 220, 100);

    pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(240, 240, 240);
    pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(160, 160, 160);
    pub const TEXT_MUTED: Color32 = Color32::from_rgb(110, 110, 110);
    pub const SUCCESS_GREEN: Color32 = Color32::from_rgb(77, 255, 136);
    pub const ERROR_RED: Color32 = Color32::from_rgb(255, 80, 80);
}

/// Persistent UI state for the editor session.
#[derive(Default)]
pub struct EditorUiState {
    /// Custom SMILES text buffer for live input.
    pub smiles_input: String,
    /// Inline validation error message, if any.
    pub smiles_error: Option<String>,
    /// Status message displayed after MIDI export.
    pub export_status: Option<String>,
    /// Whether initial state has been synced with parameters.
    pub initialized: bool,
}

/// Retrieve the active `Molecule` from parameter state.
pub fn get_active_molecule(params: &AtomicRhythmParams) -> Molecule {
    parse_active_molecule(params)
}

/// Compute the current `(Molecule, RhythmSequence)` based on active parameters.
pub fn get_current_sequence(params: &AtomicRhythmParams) -> (Molecule, RhythmSequence) {
    let mol = get_active_molecule(params);
    let apb = match params.mode.value() {
        PlaybackMode::Sequential => params.atoms_per_bar.value() as usize,
        PlaybackMode::Overlay => mol.atoms.len().max(1),
    };
    let seq = generate_molecular_rhythm(
        &mol,
        apb,
        params.temperature.value(),
        params.excitation.value(),
        params.root_note.value() as u8,
        params.scale.value().notes(),
    );
    (mol, seq)
}

/// Format an empirical chemical formula in standard Hill notation from a list of atoms.
pub fn format_chemical_formula(atoms: &[ParsedAtom]) -> String {
    if atoms.is_empty() {
        return "Empty".to_string();
    }
    let mut counts = std::collections::BTreeMap::new();
    for a in atoms {
        *counts.entry(a.symbol.clone()).or_insert(0usize) += 1;
    }
    let mut result = String::new();
    // Hill system: Carbon first, Hydrogen second, then alphabetical
    if let Some(&c) = counts.get("C") {
        result.push('C');
        if c > 1 {
            result.push_str(&c.to_string());
        }
        counts.remove("C");
    }
    if let Some(&h) = counts.get("H") {
        result.push('H');
        if h > 1 {
            result.push_str(&h.to_string());
        }
        counts.remove("H");
    }
    for (sym, cnt) in counts {
        result.push_str(&sym);
        if cnt > 1 {
            result.push_str(&cnt.to_string());
        }
    }
    result
}

/// Export the current molecular rhythm as a Standard MIDI File (SMF 1.0) to `/tmp/atomic_rhythm_drag.mid`.
///
/// On macOS, copies the file path to pasteboard so user can paste or drag directly into Bitwig tracks.
pub fn export_drag_midi(params: &AtomicRhythmParams) -> Result<String, String> {
    let (mol, seq) = get_current_sequence(params);
    let midi_bytes =
        build_standard_midi_file_with_excitation(&seq, 120.0, &mol.name, params.excitation.value());
    std::fs::write(DRAG_MIDI_FILE_PATH, &midi_bytes)
        .map_err(|e| format!("Failed to write MIDI file to {DRAG_MIDI_FILE_PATH}: {e}"))?;

    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("pbcopy")
            .stdin(std::process::Stdio::piped())
            .spawn()
            .and_then(|mut child| {
                if let Some(mut stdin) = child.stdin.take() {
                    use std::io::Write;
                    let _ = stdin.write_all(DRAG_MIDI_FILE_PATH.as_bytes());
                }
                child.wait()
            });
    }

    Ok(format!("MIDI clip exported to {DRAG_MIDI_FILE_PATH}"))
}

/// Apply Bitwig dark theme aesthetics to the egui context.
fn apply_bitwig_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = colors::BG_MAIN;
    visuals.window_fill = colors::BG_MAIN;
    visuals.extreme_bg_color = colors::BG_INPUT;

    visuals.widgets.noninteractive.bg_fill = colors::BG_PANEL;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, colors::BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, colors::TEXT_PRIMARY);

    visuals.widgets.inactive.bg_fill = colors::BG_CARD;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, colors::BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, colors::TEXT_PRIMARY);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(46, 46, 46);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, colors::BITWIG_ORANGE);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);

    visuals.widgets.active.bg_fill = colors::BITWIG_ORANGE;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, colors::BITWIG_ORANGE_GLOW);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);

    visuals.selection.bg_fill = colors::BITWIG_ORANGE;
    visuals.selection.stroke = Stroke::new(1.0_f32, colors::BITWIG_ORANGE_GLOW);

    ctx.set_visuals(visuals);
}

/// Create an [`Editor`] instance using egui for the Atomic Rhythm plugin.
pub fn create_editor(params: Arc<AtomicRhythmParams>) -> Option<Box<dyn Editor>> {
    let editor_state = params.editor_state.clone();

    create_egui_editor(
        editor_state.clone(),
        EditorUiState::default(),
        |ctx, _state| {
            apply_bitwig_theme(ctx);
        },
        move |egui_ctx, setter, state| {
            apply_bitwig_theme(egui_ctx);

            // Sync SMILES input buffer from params on first load
            if !state.initialized {
                if let Some(ref custom) = *params.custom_smiles.read() {
                    state.smiles_input = custom.clone();
                }
                state.initialized = true;
            }

            ResizableWindow::new("atomic_rhythm_editor")
                .min_size(Vec2::new(540.0, 440.0))
                .show(egui_ctx, editor_state.as_ref(), |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            render_editor_content(ui, egui_ctx, &params, setter, state);
                        });
                });
        },
    )
}

/// Render the complete Atomic Rhythm editor interface within the scroll area.
fn render_editor_content(
    ui: &mut Ui,
    egui_ctx: &egui::Context,
    params: &Arc<AtomicRhythmParams>,
    setter: &ParamSetter,
    state: &mut EditorUiState,
) {
    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);

    // 1. Header Section
    render_header(ui);

    // 2. Molecule Selection & Stats Card
    let (mol, seq) = get_current_sequence(params);
    render_molecule_card(ui, params, setter, &mol);

    // 3. Custom SMILES Input Box
    render_smiles_panel(ui, params, state);

    // 4. 16-Step LED Matrix Visualizer
    render_led_matrix(ui, params, &mol, &seq);

    // 5. Automatable Parameters
    render_parameter_controls(ui, params, setter);

    // 6. Drag / Export MIDI Section
    render_midi_export_section(ui, egui_ctx, params, state);
}

/// Render the top banner with title, Note FX badge, and active status indicator.
fn render_header(ui: &mut Ui) {
    Frame::new()
        .fill(colors::BG_PANEL)
        .corner_radius(CornerRadius::same(4))
        .stroke(Stroke::new(1.0_f32, colors::BORDER))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("ATOMIC RHYTHM")
                        .color(colors::BITWIG_ORANGE)
                        .strong()
                        .size(16.0),
                );

                ui.label(RichText::new("v0.1.0").color(colors::TEXT_MUTED).size(11.0));

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    // Active status indicator
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("●").color(colors::SUCCESS_GREEN).size(12.0));
                        ui.label(
                            RichText::new("CLAP NOTE FX")
                                .color(colors::TEXT_SECONDARY)
                                .size(11.0)
                                .strong(),
                        );
                    });

                    // Bitwig badge
                    Frame::new()
                        .fill(Color32::from_rgb(20, 20, 20))
                        .corner_radius(CornerRadius::same(3))
                        .stroke(Stroke::new(1.0_f32, colors::BITWIG_ORANGE_DARK))
                        .inner_margin(Margin::symmetric(6, 2))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("BITWIG 5.3+")
                                    .color(colors::BITWIG_ORANGE)
                                    .size(10.0)
                                    .strong(),
                            );
                        });
                });
            });
        });
}

/// Render molecule preset selector, formula, atom count, and SMILES details.
fn render_molecule_card(
    ui: &mut Ui,
    params: &Arc<AtomicRhythmParams>,
    setter: &ParamSetter,
    mol: &Molecule,
) {
    Frame::new()
        .fill(colors::BG_PANEL)
        .corner_radius(CornerRadius::same(4))
        .stroke(Stroke::new(1.0_f32, colors::BORDER))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("CANONICAL PRESET:")
                            .color(colors::TEXT_SECONDARY)
                            .size(11.0)
                            .strong(),
                    );

                    let current_preset = params.preset.value();
                    let current_name = if (current_preset as usize) < PRESETS.len() {
                        PRESETS[current_preset as usize].name
                    } else {
                        "Custom"
                    };

                    egui::ComboBox::from_id_salt("preset_combo")
                        .selected_text(format!("{}: {}", current_preset, current_name))
                        .width(280.0)
                        .show_ui(ui, |ui| {
                            for (idx, preset) in PRESETS.iter().enumerate() {
                                let is_selected = current_preset == idx as i32;
                                if ui
                                    .selectable_label(
                                        is_selected,
                                        format!("{:02}: {}", idx, preset.name),
                                    )
                                    .clicked()
                                {
                                    setter.begin_set_parameter(&params.preset);
                                    setter.set_parameter(&params.preset, idx as i32);
                                    setter.end_set_parameter(&params.preset);
                                }
                            }
                        });

                    let has_custom = params.custom_smiles.read().is_some();
                    if has_custom {
                        Frame::new()
                            .fill(Color32::from_rgb(40, 25, 10))
                            .corner_radius(CornerRadius::same(3))
                            .stroke(Stroke::new(1.0_f32, colors::BITWIG_ORANGE))
                            .inner_margin(Margin::symmetric(6, 2))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("CUSTOM SMILES ACTIVE")
                                        .color(colors::BITWIG_ORANGE)
                                        .size(10.0)
                                        .strong(),
                                );
                            });
                    }
                });

                ui.add_space(4.0);

                // Molecule metadata row
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&mol.name)
                            .color(colors::TEXT_PRIMARY)
                            .strong()
                            .size(14.0),
                    );

                    ui.label(RichText::new("•").color(colors::TEXT_MUTED));

                    let formula = format_chemical_formula(&mol.atoms);
                    ui.label(
                        RichText::new(format!("Formula: {formula}"))
                            .color(colors::BITWIG_ORANGE_GLOW)
                            .size(12.0),
                    );

                    ui.label(RichText::new("•").color(colors::TEXT_MUTED));

                    ui.label(
                        RichText::new(format!("{} Atoms", mol.atoms.len()))
                            .color(colors::TEXT_SECONDARY)
                            .size(12.0),
                    );
                });

                // SMILES display
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("SMILES:")
                            .color(colors::TEXT_MUTED)
                            .size(10.0),
                    );
                    ui.label(
                        RichText::new(&mol.smiles)
                            .color(colors::TEXT_SECONDARY)
                            .monospace()
                            .size(10.0),
                    );
                });
            });
        });
}

/// Render the custom SMILES input box with syntax validation and reset button.
fn render_smiles_panel(ui: &mut Ui, params: &Arc<AtomicRhythmParams>, state: &mut EditorUiState) {
    Frame::new()
        .fill(colors::BG_PANEL)
        .corner_radius(CornerRadius::same(4))
        .stroke(Stroke::new(1.0_f32, colors::BORDER))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("CUSTOM SMILES FORMULA")
                        .color(colors::TEXT_SECONDARY)
                        .size(11.0)
                        .strong(),
                );

                ui.horizontal(|ui| {
                    let edit = TextEdit::singleline(&mut state.smiles_input)
                        .hint_text("Enter SMILES (e.g. CC(=O)Oc1ccccc1C(=O)O for Aspirin)...")
                        .font(egui::TextStyle::Monospace)
                        .desired_width(ui.available_width() - 210.0);
                    ui.add(edit);

                    // Apply Button
                    let apply_btn = egui::Button::new(
                        RichText::new("Apply SMILES")
                            .color(Color32::WHITE)
                            .size(11.0)
                            .strong(),
                    )
                    .fill(colors::BITWIG_ORANGE_DARK);

                    if ui.add(apply_btn).clicked() {
                        let trimmed = state.smiles_input.trim();
                        if trimmed.is_empty() {
                            *params.custom_smiles.write() = None;
                            state.smiles_error = None;
                        } else {
                            match parse_smiles("Custom", trimmed) {
                                Ok(_) => {
                                    *params.custom_smiles.write() = Some(trimmed.to_string());
                                    state.smiles_error = None;
                                }
                                Err(err) => {
                                    state.smiles_error = Some(format!("Parse error: {err}"));
                                }
                            }
                        }
                    }

                    // Reset Button
                    let reset_btn = egui::Button::new(
                        RichText::new("Reset")
                            .color(colors::TEXT_PRIMARY)
                            .size(11.0),
                    )
                    .fill(colors::BG_CARD);

                    if ui.add(reset_btn).clicked() {
                        *params.custom_smiles.write() = None;
                        state.smiles_input.clear();
                        state.smiles_error = None;
                    }
                });

                if let Some(ref err) = state.smiles_error {
                    ui.label(RichText::new(err).color(colors::ERROR_RED).size(11.0));
                }
            });
        });
}

/// Render the 16-step Euclidean LED matrix visualizer for active atoms.
fn render_led_matrix(
    ui: &mut Ui,
    params: &Arc<AtomicRhythmParams>,
    mol: &Molecule,
    seq: &RhythmSequence,
) {
    Frame::new()
        .fill(colors::BG_PANEL)
        .corner_radius(CornerRadius::same(4))
        .stroke(Stroke::new(1.0_f32, colors::BORDER))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("16-STEP EUCLIDEAN LED MATRIX")
                            .color(colors::BITWIG_ORANGE)
                            .size(11.0)
                            .strong(),
                    );

                    ui.label(
                        RichText::new("(BAR 1 PATTERN)")
                            .color(colors::TEXT_MUTED)
                            .size(10.0),
                    );

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        // Legend
                        ui.horizontal(|ui| {
                            draw_legend_led(ui, colors::LED_ACCENT, true, "Accent (High χ)");
                            ui.add_space(6.0);
                            draw_legend_led(ui, colors::LED_ACTIVE, false, "Euclid Hit");
                            ui.add_space(6.0);
                            draw_legend_led(ui, colors::LED_INACTIVE, false, "Rest");
                        });
                    });
                });

                ui.add_space(6.0);

                // Step header numbers (1..16)
                ui.horizontal(|ui| {
                    // Spacer for atom label column
                    ui.allocate_space(vec2(90.0, 14.0));

                    for step in 0..16 {
                        let is_downbeat = step % 4 == 0;
                        let text_color = if is_downbeat {
                            colors::BITWIG_ORANGE
                        } else {
                            colors::TEXT_MUTED
                        };
                        let (rect, _) = ui.allocate_exact_size(vec2(22.0, 14.0), Sense::hover());
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            format!("{}", step + 1),
                            FontId::monospace(10.0),
                            text_color,
                        );
                    }
                });

                // Display rows for active atoms in Bar 0
                let mode = params.mode.value();
                let atoms_to_show = match mode {
                    PlaybackMode::Sequential => {
                        let apb = (params.atoms_per_bar.value() as usize).min(mol.atoms.len());
                        &mol.atoms[..apb]
                    }
                    PlaybackMode::Overlay => {
                        let count = mol.atoms.len().min(8);
                        &mol.atoms[..count]
                    }
                };

                for (row_idx, atom) in atoms_to_show.iter().enumerate() {
                    ui.horizontal(|ui| {
                        // Atom label
                        let label_rect = ui.allocate_exact_size(vec2(90.0, 20.0), Sense::hover()).0;
                        let atom_label = format!(
                            "#{} {} (Z={})",
                            row_idx + 1,
                            atom.symbol,
                            atom.atomic_number
                        );
                        ui.painter().text(
                            Pos2::new(label_rect.left(), label_rect.center().y),
                            Align2::LEFT_CENTER,
                            atom_label,
                            FontId::proportional(11.0),
                            colors::TEXT_PRIMARY,
                        );

                        // 16 LED cells
                        for step in 0..16 {
                            let (cell_rect, _) =
                                ui.allocate_exact_size(vec2(22.0, 18.0), Sense::hover());

                            // Check if hit matches this atom at step in bar 0
                            let hit = seq.hits.iter().find(|h| {
                                h.bar_index == 0 && h.atom_index == row_idx && h.step_in_bar == step
                            });

                            let is_downbeat = step % 4 == 0;
                            let (fill, stroke) = match hit {
                                Some(h) if h.is_accent => (
                                    colors::LED_ACCENT,
                                    Stroke::new(1.5_f32, colors::LED_ACCENT_STROKE),
                                ),
                                Some(_) => (
                                    colors::LED_ACTIVE,
                                    Stroke::new(1.0_f32, colors::BITWIG_ORANGE_GLOW),
                                ),
                                None => {
                                    let bg = if is_downbeat {
                                        colors::LED_INACTIVE_DOWNBEAT
                                    } else {
                                        colors::LED_INACTIVE
                                    };
                                    (bg, Stroke::new(1.0_f32, colors::BORDER_SUBTLE))
                                }
                            };

                            let cr = CornerRadius::same(3);
                            ui.painter().rect_filled(cell_rect, cr, fill);
                            ui.painter()
                                .rect_stroke(cell_rect, cr, stroke, StrokeKind::Inside);
                        }
                    });
                }
            });
        });
}

/// Draw a small circular LED for visualizer legend.
fn draw_legend_led(ui: &mut Ui, fill: Color32, accent: bool, label: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
    let stroke = if accent {
        Stroke::new(1.0_f32, colors::LED_ACCENT_STROKE)
    } else {
        Stroke::new(1.0_f32, colors::BORDER)
    };
    ui.painter().circle(rect.center(), 4.0, fill, stroke);
    ui.label(
        RichText::new(label)
            .color(colors::TEXT_SECONDARY)
            .size(10.0),
    );
}

/// Render the automatable parameters: sliders and scale/mode selectors.
fn render_parameter_controls(ui: &mut Ui, params: &Arc<AtomicRhythmParams>, setter: &ParamSetter) {
    Frame::new()
        .fill(colors::BG_PANEL)
        .corner_radius(CornerRadius::same(4))
        .stroke(Stroke::new(1.0_f32, colors::BORDER))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("AUTOMATABLE CONTROLS")
                        .color(colors::TEXT_SECONDARY)
                        .size(11.0)
                        .strong(),
                );

                ui.add_space(4.0);

                ui.columns(2, |columns| {
                    // Column 1
                    columns[0].vertical(|ui| {
                        ui.label(
                            RichText::new("Temperature (°C)")
                                .color(colors::TEXT_PRIMARY)
                                .size(11.0),
                        );
                        ui.add(ParamSlider::for_param(&params.temperature, setter));

                        ui.add_space(2.0);

                        ui.label(
                            RichText::new("Excitation (Fill %)")
                                .color(colors::TEXT_PRIMARY)
                                .size(11.0),
                        );
                        ui.add(ParamSlider::for_param(&params.excitation, setter));

                        ui.add_space(2.0);

                        ui.label(
                            RichText::new("Atoms Per Bar (1..8)")
                                .color(colors::TEXT_PRIMARY)
                                .size(11.0),
                        );
                        ui.add(ParamSlider::for_param(&params.atoms_per_bar, setter));

                        ui.add_space(2.0);

                        ui.label(
                            RichText::new("Dynamic Range (%)")
                                .color(colors::TEXT_PRIMARY)
                                .size(11.0),
                        );
                        ui.add(ParamSlider::for_param(&params.dynamic_range, setter));
                    });

                    // Column 2
                    columns[1].vertical(|ui| {
                        ui.label(
                            RichText::new("Root Note (Pitch)")
                                .color(colors::TEXT_PRIMARY)
                                .size(11.0),
                        );
                        ui.add(ParamSlider::for_param(&params.root_note, setter));

                        ui.add_space(2.0);

                        ui.label(
                            RichText::new("Scale Quantization")
                                .color(colors::TEXT_PRIMARY)
                                .size(11.0),
                        );
                        let current_scale = params.scale.value();
                        egui::ComboBox::from_id_salt("scale_combo")
                            .selected_text(format!("{:?}", current_scale))
                            .width(ui.available_width().max(160.0))
                            .show_ui(ui, |ui| {
                                for &opt in &[
                                    ScaleOption::Chromatic,
                                    ScaleOption::NaturalMinor,
                                    ScaleOption::Major,
                                    ScaleOption::Dorian,
                                    ScaleOption::Phrygian,
                                    ScaleOption::Lydian,
                                    ScaleOption::Pentatonic,
                                ] {
                                    let is_selected = current_scale == opt;
                                    if ui
                                        .selectable_label(is_selected, format!("{opt:?}"))
                                        .clicked()
                                    {
                                        setter.begin_set_parameter(&params.scale);
                                        setter.set_parameter(&params.scale, opt);
                                        setter.end_set_parameter(&params.scale);
                                    }
                                }
                            });

                        ui.add_space(4.0);

                        ui.label(
                            RichText::new("Playback Mode")
                                .color(colors::TEXT_PRIMARY)
                                .size(11.0),
                        );
                        ui.horizontal(|ui| {
                            let mode = params.mode.value();
                            let is_seq = mode == PlaybackMode::Sequential;
                            let is_overlay = mode == PlaybackMode::Overlay;

                            if ui.selectable_label(is_seq, "Sequential").clicked() {
                                setter.begin_set_parameter(&params.mode);
                                setter.set_parameter(&params.mode, PlaybackMode::Sequential);
                                setter.end_set_parameter(&params.mode);
                            }

                            if ui.selectable_label(is_overlay, "Overlay").clicked() {
                                setter.begin_set_parameter(&params.mode);
                                setter.set_parameter(&params.mode, PlaybackMode::Overlay);
                                setter.end_set_parameter(&params.mode);
                            }
                        });
                    });
                });
            });
        });
}

/// Render the Drag / Export MIDI section with export trigger button and status label.
fn render_midi_export_section(
    ui: &mut Ui,
    egui_ctx: &egui::Context,
    params: &Arc<AtomicRhythmParams>,
    state: &mut EditorUiState,
) {
    Frame::new()
        .fill(colors::BG_PANEL)
        .corner_radius(CornerRadius::same(4))
        .stroke(Stroke::new(1.0_f32, colors::BORDER))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let btn = egui::Button::new(
                    RichText::new("📥 DRAG / EXPORT MIDI")
                        .color(Color32::WHITE)
                        .size(12.0)
                        .strong(),
                )
                .fill(colors::BITWIG_ORANGE)
                .min_size(vec2(180.0, 30.0));

                let response = ui.add(btn);
                if response.clicked() || response.drag_started() {
                    match export_drag_midi(params) {
                        Ok(msg) => {
                            state.export_status = Some(msg);
                            egui_ctx.copy_text(DRAG_MIDI_FILE_PATH.to_string());
                        }
                        Err(err) => {
                            state.export_status = Some(err);
                        }
                    }
                }

                ui.vertical(|ui| {
                    if let Some(ref status) = state.export_status {
                        ui.label(
                            RichText::new(status)
                                .color(colors::SUCCESS_GREEN)
                                .size(11.0)
                                .strong(),
                        );
                    } else {
                        ui.label(
                            RichText::new(
                                "Exports SMF 1.0 MIDI file with full MPE per-note expressions.",
                            )
                            .color(colors::TEXT_MUTED)
                            .size(10.0),
                        );
                    }
                });
            });
        });
}
