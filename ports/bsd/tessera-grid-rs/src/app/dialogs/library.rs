//! Persistent local pattern library: save the current grid under a name, and
//! load or delete saved patterns.

use crate::app::*;
use crate::library::LibraryEntry;

impl TesseraGridApp {
    pub(crate) fn ui_library(&mut self, ctx: &egui::Context) {
        if !self.show_library {
            return;
        }
        let mut open = true;
        egui::Window::new("Pattern library")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(480.0)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                let entries: Vec<LibraryEntry> = self.library.entries().to_vec();
                if entries.is_empty() {
                    ui.label("No saved patterns yet. Save one from the File menu.");
                } else {
                    egui::ScrollArea::vertical()
                        .max_height(380.0)
                        .show(ui, |ui| {
                            for entry in &entries {
                                ui.group(|ui| {
                                    ui.horizontal(|ui| {
                                        ui.strong(&entry.name);
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{} · {}×{} · {}",
                                                entry.automaton,
                                                entry.width,
                                                entry.height,
                                                entry.rule
                                            ))
                                            .small()
                                            .weak(),
                                        );
                                    });
                                    ui.horizontal(|ui| {
                                        if ui.button("Load").clicked() {
                                            let entry = entry.clone();
                                            self.load_library_entry(&entry);
                                            ui.close();
                                        }
                                        if ui.button("Delete").clicked() {
                                            let name = entry.name.clone();
                                            // Mutate a copy and persist it first, so a
                                            // failed write leaves both memory and disk
                                            // unchanged instead of deleting only in memory.
                                            let mut updated = self.library.clone();
                                            updated.remove(&name);
                                            match updated.save() {
                                                Ok(()) => {
                                                    self.library = updated;
                                                    self.set_status(format!("Deleted '{name}'"));
                                                }
                                                Err(err) => {
                                                    self.set_status(format!(
                                                        "Library save failed: {err}"
                                                    ));
                                                }
                                            }
                                        }
                                    });
                                });
                                ui.add_space(2.0);
                            }
                        });
                }
                ui.add_space(6.0);
                if ui.button("Close").clicked() {
                    self.show_library = false;
                }
            });
        if !open {
            self.show_library = false;
        }
    }

    pub(crate) fn ui_library_save(&mut self, ctx: &egui::Context) {
        if !self.show_library_save {
            return;
        }
        let mut open = true;
        egui::Window::new("Save pattern to library")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label("Name:");
                ui.text_edit_singleline(&mut self.library_name_input);
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() {
                        match self.capture_library_entry() {
                            Ok(mut entry) => {
                                entry.name = self.library_name_input.trim().to_owned();
                                // Mutate a copy and persist it before swapping it in,
                                // so a failed write cannot desynchronise memory from disk.
                                let mut updated = self.library.clone();
                                match updated.upsert(entry) {
                                    Ok(()) => match updated.save() {
                                        Ok(()) => {
                                            self.library = updated;
                                            self.set_status(format!(
                                                "Saved '{}' to the pattern library",
                                                self.library_name_input.trim()
                                            ));
                                            self.show_library_save = false;
                                            ui.close();
                                        }
                                        Err(err) => {
                                            self.set_status(format!("Library save failed: {err}"));
                                        }
                                    },
                                    Err(err) => self.set_status(format!("Save failed: {err}")),
                                }
                            }
                            Err(err) => self.set_status(format!("Save failed: {err}")),
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        self.show_library_save = false;
                        ui.close();
                    }
                });
            });
        if !open {
            self.show_library_save = false;
        }
    }

    fn capture_library_entry(&self) -> Result<LibraryEntry, String> {
        let canonical = self.sim.state_cells();
        let grid = crate::core::Grid {
            cells: canonical,
            width: self.sim.width(),
            height: self.sim.height(),
        };
        Ok(LibraryEntry {
            name: String::new(),
            automaton: self.sim.mode().to_owned(),
            rule: self.sim.rule_string(),
            boundary: self.sim.boundary(),
            width: self.sim.width(),
            height: self.sim.height(),
            rle: crate::rle::encode_exact(&grid, &self.sim.rule_string()),
            aux: crate::experiment::hex_encode(&self.sim.aux_state()),
            version: crate::library::LIBRARY_ENTRY_VERSION,
        })
    }

    fn load_library_entry(&mut self, entry: &LibraryEntry) {
        match (crate::sim::EvolutionSettings {
            boundary: entry.boundary,
            rule: entry.rule.clone(),
        })
        .build(&entry.automaton, entry.width, entry.height)
        {
            Ok(mut sim) => {
                if let Err(err) = Self::apply_entry_rle(&mut sim, entry) {
                    self.set_status(format!("Load failed: {err}"));
                    return;
                }
                self.push_undo();
                self.sim = sim;
                self.selected_mode = entry.automaton.clone();
                self.selected_boundary = self.sim.boundary();
                self.selected_pattern = "Empty".to_owned();
                if self.selected_mode == "Custom Rules" {
                    self.custom_rule_str = self.sim.rule_string();
                    (self.custom_birth, self.custom_survival) =
                        crate::automata::LifeLike::try_parse_bs(&self.custom_rule_str)
                            .expect("validated saved rule");
                } else if self.selected_mode == "Elementary 1D" {
                    self.elementary_rule = self.sim.rule_string()[1..]
                        .parse()
                        .expect("validated Wolfram rule");
                }
                self.running = false;
                self.selection = None;
                self.selection_anchor = None;
                self.pending_fit = true;
                self.iso_cache = None;
                self.metrics_cache = None;
                self.set_status(format!("Loaded '{}' from the library", entry.name));
            }
            Err(err) => self.set_status(format!("Load failed: {err}")),
        }
    }

    fn apply_entry_rle(
        sim: &mut crate::sim::Simulation,
        entry: &LibraryEntry,
    ) -> Result<(), String> {
        let aux = if entry.aux.is_empty() {
            Vec::new()
        } else {
            crate::experiment::hex_decode(&entry.aux)
                .map_err(|_| "pattern auxiliary state is not valid hex".to_owned())?
        };
        let mut cells = vec![0u8; entry.width * entry.height];
        if entry.version >= crate::library::LIBRARY_ENTRY_VERSION {
            let pattern =
                crate::rle::parse_exact(&entry.rle, entry.width, entry.height, sim.max_state())?;
            for &(x, y, state) in &pattern.cells {
                cells[y as usize * entry.width + x as usize] = state;
            }
        } else {
            // Legacy portable RLE: cells were cropped when saved, so they keep
            // the historical top-left placement.
            let pattern = crate::rle::parse(&entry.rle);
            for &(x, y, state) in &pattern.cells {
                if x >= 0 && y >= 0 && (x as usize) < entry.width && (y as usize) < entry.height {
                    cells[y as usize * entry.width + x as usize] = state;
                }
            }
        }
        sim.restore_state(&cells, &aux, 0)
    }
}
