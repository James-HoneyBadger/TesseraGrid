//! Guided-exercises dialog: pick an exercise, read the explanation, apply it.

use crate::app::*;
use crate::guided::GUIDED_EXERCISES;

impl TesseraGridApp {
    pub(crate) fn ui_guides(&mut self, ctx: &egui::Context) {
        if !self.show_guides {
            return;
        }
        let mut open = true;
        egui::Window::new("Guided exercises")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(460.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(
                        "Reproducible starting points for exploring cellular automata. \
                         Selecting one replaces the current grid.",
                    )
                    .weak(),
                );
                ui.add_space(4.0);

                egui::ScrollArea::vertical()
                    .max_height(420.0)
                    .show(ui, |ui| {
                        for exercise in GUIDED_EXERCISES {
                            ui.group(|ui| {
                                ui.strong(exercise.title);
                                ui.label(egui::RichText::new(exercise.description).small().weak());
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Try: {} · {} · {} boundary · ~{} steps",
                                        exercise.mode,
                                        exercise.pattern,
                                        exercise.boundary.as_str(),
                                        exercise.steps_hint
                                    ))
                                    .small(),
                                );
                                ui.label(format!("Watch: {}", exercise.what_to_watch));
                                if ui.button("Load").clicked() {
                                    self.apply_guided_exercise(exercise);
                                    self.show_guides = false;
                                    ui.close();
                                }
                            });
                            ui.add_space(4.0);
                        }
                    });

                ui.add_space(6.0);
                if ui.button("Close").clicked() {
                    self.show_guides = false;
                }
            });
        if !open {
            self.show_guides = false;
        }
    }

    fn apply_guided_exercise(&mut self, exercise: &crate::guided::GuidedExercise) {
        self.selected_mode = exercise.mode.to_owned();
        self.selected_pattern = exercise.pattern.to_owned();
        self.selected_boundary = exercise.boundary;
        if let Some(rule) = exercise.elementary_rule {
            self.elementary_rule = rule;
        }
        self.push_undo();
        self.rebuild_automaton();
        self.pending_fit = true;
        self.running = false;
        self.run_n_total = exercise.steps_hint;
        self.run_n_input = exercise.steps_hint.to_string();
        self.set_status(format!(
            "Loaded exercise: {} ({} · {})",
            exercise.title, exercise.mode, exercise.pattern
        ));
    }
}
