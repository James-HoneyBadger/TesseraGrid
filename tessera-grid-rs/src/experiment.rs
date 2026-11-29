//! Versioned, portable experiment definitions.
//!
//! An experiment captures everything needed to reproduce a run: automaton,
//! rule, geometry, boundary, the exact initial state (as RLE plus auxiliary
//! state), the number of generations, the initialization description, the seed
//! and the software version. Loading it re-runs the same engine the GUI and
//! CLI share.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::automata::Mode;
use crate::core::{BoundaryMode, Grid};
use crate::rle;
use crate::sim::{EvolutionSettings, Simulation, MAX_GRID_SIDE, MIN_GRID_SIDE};

/// Current experiment schema version.
///
/// v1 stored the exact initial state as *portable* RLE (cropped to the
/// occupied bounding box), so restoring it lost the original spatial offset.
/// v2 stores *exact-state* RLE that keeps absolute coordinates. v1 definitions
/// still load with the legacy top-left placement; their lost offset cannot be
/// recovered, so they are documented rather than silently shifted.
pub const EXPERIMENT_VERSION: u32 = 2;

fn experiment_version() -> u32 {
    EXPERIMENT_VERSION
}

/// A reproducible experiment definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Experiment {
    #[serde(default = "experiment_version")]
    pub version: u32,
    pub automaton: String,
    pub rule: String,
    pub width: usize,
    pub height: usize,
    pub boundary: BoundaryMode,
    /// Generations to run after the initial state is restored.
    pub steps: u64,
    /// Human-readable initialization description ("Random Soup", a pattern
    /// name, or "Custom state").
    pub initialization: String,
    /// Seed used when the initialization randomizes the grid.
    #[serde(default)]
    pub seed: Option<u64>,
    /// Exact starting state as RLE (canonical cells, no render markers).
    #[serde(default)]
    pub initial_rle: Option<String>,
    /// Hex-encoded auxiliary state (ant position/heading, Elementary row).
    #[serde(default)]
    pub initial_aux: Option<String>,
    /// Metrics reported when the experiment runs.
    #[serde(default = "default_metrics")]
    pub metrics: Vec<String>,
    /// Tessera Grid version that wrote the definition.
    pub app_version: String,
}

fn default_metrics() -> Vec<String> {
    ["population", "density", "entropy", "cycle", "bounds"]
        .into_iter()
        .map(str::to_owned)
        .collect()
}

impl Experiment {
    /// Capture the exact current state of a simulation as a definition.
    ///
    /// `initialization` and `seed` describe how the state was produced; the
    /// RLE and auxiliary state capture the state itself, so replay is exact
    /// even for hand-painted grids.
    pub fn capture(sim: &Simulation, initialization: &str, seed: Option<u64>, steps: u64) -> Self {
        let canonical = sim.state_cells();
        let grid = Grid {
            cells: canonical,
            width: sim.width(),
            height: sim.height(),
        };
        Self {
            version: EXPERIMENT_VERSION,
            automaton: sim.mode().to_owned(),
            rule: sim.rule_string(),
            width: sim.width(),
            height: sim.height(),
            boundary: sim.boundary(),
            steps,
            initialization: initialization.to_owned(),
            seed,
            initial_rle: Some(rle::encode_exact(&grid, &sim.rule_string())),
            initial_aux: Some(hex_encode(&sim.aux_state())),
            metrics: default_metrics(),
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
        }
    }

    /// Validate the definition without running it.
    pub fn validate(&self) -> Result<(), String> {
        if self.version > EXPERIMENT_VERSION {
            return Err(format!(
                "experiment version {} is newer than this build understands ({EXPERIMENT_VERSION})",
                self.version
            ));
        }
        if self.version == 0 {
            return Err("unsupported experiment version 0".to_owned());
        }
        if Mode::from_name(&self.automaton).is_none() {
            return Err(format!("unknown mode '{}'", self.automaton));
        }
        if !(MIN_GRID_SIDE..=MAX_GRID_SIDE).contains(&self.width)
            || !(MIN_GRID_SIDE..=MAX_GRID_SIDE).contains(&self.height)
        {
            return Err(format!(
                "grid size {}x{} is outside {MIN_GRID_SIDE}-{MAX_GRID_SIDE}",
                self.width, self.height
            ));
        }
        // The rule/boundary combination must build a real automaton.
        let built = EvolutionSettings {
            boundary: self.boundary,
            rule: self.rule.clone(),
        }
        .build(&self.automaton, self.width, self.height)?;
        if let Some(rle_text) = &self.initial_rle {
            if self.version >= 2 {
                rle::parse_exact(rle_text, self.width, self.height, built.max_state())?;
            } else {
                let pattern = rle::parse(rle_text);
                for &(x, y, _) in &pattern.cells {
                    if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
                        return Err(format!(
                            "initial RLE contains a cell at ({x}, {y}) outside the grid"
                        ));
                    }
                }
            }
        }
        if let Some(aux) = &self.initial_aux {
            hex_decode(aux).map_err(|_| "initial auxiliary state is not valid hex".to_owned())?;
        }
        Ok(())
    }

    /// Build the simulation, restore the exact initial state and run `steps`
    /// generations. Cycle detection is enabled and timeline recording is off.
    pub fn run(&self) -> Result<Simulation, String> {
        let mut sim = self.build_initial()?;
        sim.run_steps(self.steps, || false);
        Ok(sim)
    }

    /// Build the simulation and restore the exact initial state without
    /// stepping. Callers that need per-generation samples can step manually.
    pub fn build_initial(&self) -> Result<Simulation, String> {
        self.validate()?;
        let settings = EvolutionSettings {
            boundary: self.boundary,
            rule: self.rule.clone(),
        };
        let mut sim = settings.build(&self.automaton, self.width, self.height)?;
        sim.record_timeline = false;
        sim.detect_cycles = true;
        sim.load_pattern("Empty");

        if let Some(rle_text) = &self.initial_rle {
            let aux = match &self.initial_aux {
                Some(encoded) => hex_decode(encoded)
                    .map_err(|_| "initial auxiliary state is not valid hex".to_owned())?,
                None => Vec::new(),
            };
            let mut cells = vec![0u8; self.width * self.height];
            if self.version >= 2 {
                let pattern = rle::parse_exact(rle_text, self.width, self.height, sim.max_state())?;
                for &(x, y, state) in &pattern.cells {
                    cells[y as usize * self.width + x as usize] = state;
                }
            } else {
                // Legacy v1 definitions stored portable (cropped) RLE, so their
                // original offset was already lost when they were written. They
                // keep the historical top-left placement.
                let pattern = rle::parse(rle_text);
                for &(x, y, state) in &pattern.cells {
                    if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
                        cells[y as usize * self.width + x as usize] = state;
                    }
                }
            }
            sim.restore_state(&cells, &aux, 0)?;
        } else if self.initialization == "Random Soup" {
            if self.automaton == Mode::Ant.name() {
                return Err("Langton's Ant has no randomized initializer".to_owned());
            }
            sim.randomize(self.seed.unwrap_or(1));
        } else {
            sim.load_pattern(&self.initialization);
        }

        Ok(sim)
    }

    /// Metadata attached to every metrics row written for this experiment.
    pub fn analysis_metadata(&self) -> crate::core::analysis::AnalysisMetadata {
        crate::core::analysis::AnalysisMetadata {
            mode: self.automaton.clone(),
            rule: self.rule.clone(),
            boundary: self.boundary,
            width: self.width,
            height: self.height,
            initialization: self.initialization.clone(),
            seed: self.seed,
        }
    }

    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|err| err.to_string())
    }

    pub fn from_json(data: &str) -> Result<Self, String> {
        serde_json::from_str(data).map_err(|err| err.to_string())
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        crate::persist::write_atomic(path, self.to_json()?.as_bytes())
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let data =
            crate::persist::read_to_string_limited(path, crate::persist::MAX_EXPERIMENT_BYTES)?;
        Self::from_json(&data)
    }
}

pub(crate) fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

pub(crate) fn hex_decode(text: &str) -> Result<Vec<u8>, ()> {
    let text = text.trim();
    if !text.len().is_multiple_of(2) || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(());
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).map_err(|_| ()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_experiment_round_trips_and_reproduces_a_run() {
        let settings = EvolutionSettings {
            boundary: BoundaryMode::Wrap,
            rule: "B3/S23".to_owned(),
        };
        let mut original = settings.build("Conway's Game of Life", 40, 30).unwrap();
        original.randomize(7);
        original.run_steps(25, || false);

        // Capture from the *initial* state: build the same soup, capture, then
        // run the experiment and compare against stepping the original.
        let mut fresh = settings.build("Conway's Game of Life", 40, 30).unwrap();
        fresh.randomize(7);
        let experiment = Experiment::capture(&fresh, "Random Soup", Some(7), 25);
        let json = experiment.to_json().unwrap();
        let loaded = Experiment::from_json(&json).unwrap();
        loaded.validate().unwrap();

        let replayed = loaded.run().unwrap();
        assert_eq!(replayed.generation, 25);
        assert_eq!(replayed.state_cells(), original.state_cells());
        assert_eq!(replayed.aux_state(), original.aux_state());
        assert_eq!(replayed.rule_string(), original.rule_string());
    }

    #[test]
    fn an_experiment_can_capture_a_hand_painted_state() {
        let mut sim = Simulation::new(
            "Conway's Game of Life",
            8,
            8,
            crate::sim::RuleSpec::new(BoundaryMode::Fixed, &[3], &[2, 3]),
            "Empty",
        );
        sim.paint(3, 3, 1);
        sim.paint(4, 3, 1);
        sim.paint(3, 4, 1);
        sim.paint(4, 4, 1);
        let experiment = Experiment::capture(&sim, "Custom state", None, 10);
        assert_eq!(experiment.version, EXPERIMENT_VERSION);
        let replayed = experiment.run().unwrap();
        assert_eq!(replayed.generation, 10);
        // The block is a still life; after 10 steps the four cells remain,
        // and — critically — they stay exactly where they were painted.
        assert_eq!(replayed.population(), 4);
        let mut expected = vec![0u8; 8 * 8];
        for &(x, y) in &[(3, 3), (4, 3), (3, 4), (4, 4)] {
            expected[y * 8 + x] = 1;
        }
        assert_eq!(
            replayed.state_cells(),
            expected,
            "spatial identity is exact"
        );
    }

    #[test]
    fn an_off_center_still_life_survives_serialization_cell_for_cell() {
        let mut sim = Simulation::new(
            "Conway's Game of Life",
            30,
            20,
            crate::sim::RuleSpec::new(BoundaryMode::Wrap, &[3], &[2, 3]),
            "Empty",
        );
        // A 2x2 block pushed into the lower-right corner.
        for &(x, y) in &[(24, 16), (25, 16), (24, 17), (25, 17)] {
            sim.paint(y, x, 1);
        }
        let experiment = Experiment::capture(&sim, "Custom state", None, 12);
        let json = experiment.to_json().unwrap();
        let loaded = Experiment::from_json(&json).unwrap();
        let mut replayed = loaded.build_initial().unwrap();
        assert_eq!(
            replayed.state_cells(),
            sim.state_cells(),
            "initial cells equal"
        );
        assert_eq!(replayed.aux_state(), sim.aux_state());

        // Identical subsequent evolution after restoration.
        for _ in 0..12 {
            sim.step();
            replayed.step();
            assert_eq!(replayed.state_cells(), sim.state_cells());
        }
    }

    #[test]
    fn sparse_grids_with_large_empty_margins_keep_their_offset() {
        let mut sim = Simulation::new(
            "Conway's Game of Life",
            40,
            40,
            crate::sim::RuleSpec::new(BoundaryMode::Wrap, &[3], &[2, 3]),
            "Empty",
        );
        // A single glider near the bottom edge, far from the origin.
        for &(x, y) in &[(1, 37), (2, 38), (0, 39), (1, 39), (2, 39)] {
            sim.paint(y, x, 1);
        }
        let experiment = Experiment::capture(&sim, "Custom state", None, 20);
        let mut replayed = experiment.build_initial().unwrap();
        assert_eq!(replayed.state_cells(), sim.state_cells());
        for _ in 0..20 {
            sim.step();
            replayed.step();
            assert_eq!(replayed.state_cells(), sim.state_cells());
        }
    }

    #[test]
    fn an_empty_grid_experiment_round_trips() {
        let sim = Simulation::new(
            "Conway's Game of Life",
            10,
            10,
            crate::sim::RuleSpec::new(BoundaryMode::Wrap, &[3], &[2, 3]),
            "Empty",
        );
        let experiment = Experiment::capture(&sim, "Empty", None, 0);
        let replayed = experiment.run().unwrap();
        assert_eq!(replayed.state_cells(), vec![0u8; 100]);
        assert_eq!(replayed.population(), 0);
    }

    #[test]
    fn a_multistate_automaton_round_trips_exactly() {
        let mut sim = Simulation::new(
            "Wireworld",
            12,
            12,
            crate::sim::RuleSpec::new(BoundaryMode::Wrap, &[3], &[2, 3]),
            "Empty",
        );
        for &(x, y, state) in &[(2, 2, 1), (3, 2, 2), (4, 2, 3), (2, 3, 3)] {
            sim.paint(y, x, state);
        }
        let experiment = Experiment::capture(&sim, "Custom state", None, 15);
        let mut replayed = experiment.build_initial().unwrap();
        assert_eq!(replayed.state_cells(), sim.state_cells());
        for _ in 0..15 {
            sim.step();
            replayed.step();
            assert_eq!(replayed.state_cells(), sim.state_cells());
        }
    }

    #[test]
    fn langtons_ant_position_and_heading_round_trip_exactly() {
        let mut sim = Simulation::new(
            "Langton's Ant",
            16,
            16,
            crate::sim::RuleSpec::new(BoundaryMode::Wrap, &[3], &[2, 3]),
            "Empty",
        );
        sim.run_steps(7, || false);
        let experiment = Experiment::capture(&sim, "Custom state", None, 20);
        let mut replayed = experiment.build_initial().unwrap();
        assert_eq!(replayed.aux_state(), sim.aux_state(), "ant aux state");
        assert_eq!(replayed.state_cells(), sim.state_cells());
        for _ in 0..20 {
            sim.step();
            replayed.step();
            assert_eq!(replayed.state_cells(), sim.state_cells());
            assert_eq!(replayed.aux_state(), sim.aux_state());
        }
    }

    #[test]
    fn elementary_history_and_active_row_round_trip_exactly() {
        let mut sim = Simulation::new(
            "Elementary 1D",
            21,
            8,
            crate::sim::RuleSpec::new(BoundaryMode::Wrap, &[3], &[2, 3]).with_elementary(110),
            "Single Cell",
        );
        sim.run_steps(5, || false);
        let experiment = Experiment::capture(&sim, "Custom state", None, 12);
        let mut replayed = experiment.build_initial().unwrap();
        assert_eq!(replayed.state_cells(), sim.state_cells(), "history matches");
        assert_eq!(replayed.aux_state(), sim.aux_state(), "row cursor matches");
        for _ in 0..12 {
            sim.step();
            replayed.step();
            assert_eq!(replayed.state_cells(), sim.state_cells());
            assert_eq!(replayed.aux_state(), sim.aux_state());
        }
    }

    #[test]
    fn exact_state_loading_rejects_malformed_rle() {
        let mut experiment = Experiment::capture(
            &Simulation::new(
                "Conway's Game of Life",
                8,
                8,
                crate::sim::RuleSpec::new(BoundaryMode::Wrap, &[3], &[2, 3]),
                "Empty",
            ),
            "Custom state",
            None,
            0,
        );
        // Truncated / oversized document.
        experiment.initial_rle = Some("x = 8, y = 8, rule = B3/S23\n2000000000o!".to_owned());
        assert!(experiment.validate().is_err());

        // Unknown body characters.
        experiment.initial_rle = Some("x = 8, y = 8, rule = B3/S23\nboZ$2bo$3o!".to_owned());
        assert!(experiment.validate().is_err());

        // Dimension mismatch.
        experiment.initial_rle = Some("x = 3, y = 3, rule = B3/S23\nbo$2bo$3o!".to_owned());
        assert!(experiment.validate().is_err());
    }

    #[test]
    fn legacy_v1_experiments_keep_the_documented_top_left_placement() {
        // A v1 definition has no `version` marker distinguishing offset; its RLE
        // was cropped, so restoration places cells from the top-left corner.
        let json = r#"{
            "version": 1,
            "automaton": "Conway's Game of Life",
            "rule": "B3/S23",
            "width": 8,
            "height": 8,
            "boundary": "Wrap",
            "steps": 0,
            "initialization": "Custom state",
            "initial_rle": "x = 2, y = 2, rule = B3/S23\n2o$2o!",
            "initial_aux": "",
            "metrics": [],
            "app_version": "6.5.0"
        }"#;
        let experiment = Experiment::from_json(json).unwrap();
        let replayed = experiment.build_initial().unwrap();
        let mut expected = vec![0u8; 64];
        expected[0] = 1;
        expected[1] = 1;
        expected[8] = 1;
        expected[9] = 1;
        assert_eq!(replayed.state_cells(), expected);
    }

    #[test]
    fn newer_versions_are_rejected() {
        let mut experiment = Experiment::capture(
            &Simulation::new(
                "Conway's Game of Life",
                4,
                4,
                crate::sim::RuleSpec::new(BoundaryMode::Wrap, &[3], &[2, 3]),
                "Empty",
            ),
            "Empty",
            None,
            0,
        );
        experiment.version = EXPERIMENT_VERSION + 1;
        assert!(experiment.validate().is_err());
    }

    #[test]
    fn hex_round_trips() {
        assert_eq!(
            hex_decode(&hex_encode(&[0, 1, 255, 16])).unwrap(),
            vec![0, 1, 255, 16]
        );
        assert!(hex_decode("0").is_err());
        assert!(hex_decode("zz").is_err());
    }

    #[test]
    fn experiments_save_and_load_atomically_from_disk() {
        let dir = std::env::temp_dir().join("tessera-experiment-persist");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("run.json");

        let sim = Simulation::new(
            "Conway's Game of Life",
            6,
            6,
            crate::sim::RuleSpec::new(BoundaryMode::Wrap, &[3], &[2, 3]),
            "Empty",
        );
        let experiment = Experiment::capture(&sim, "Empty", None, 4);
        experiment.save(&path).unwrap();
        let loaded = Experiment::load(&path).unwrap();
        assert_eq!(loaded.to_json().unwrap(), experiment.to_json().unwrap());

        // Replacing the file works and keeps the newest content.
        let mut stepped = sim;
        stepped.step();
        let second = Experiment::capture(&stepped, "Empty", None, 4);
        second.save(&path).unwrap();
        let reloaded = Experiment::load(&path).unwrap();
        assert_eq!(reloaded.initial_rle, second.initial_rle);

        // A missing parent directory is an error, not a silent success.
        let bad = dir.join("no-such-dir").join("run.json");
        assert!(experiment.save(&bad).is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn experiment_load_rejects_oversized_files() {
        let dir = std::env::temp_dir().join("tessera-experiment-oversize");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("huge.json");
        // A JSON document with a single very long string that would be valid
        // JSON but far exceeds the experiment size cap.
        let mut huge = String::from("{\"version\": 2, \"initial_rle\": \"");
        huge.extend(std::iter::repeat_n('x', 1024 * 1024));
        huge.push_str("\"}");
        std::fs::write(&path, huge).unwrap();
        assert!(Experiment::load(&path).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
