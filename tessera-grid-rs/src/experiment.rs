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
pub const EXPERIMENT_VERSION: u32 = 1;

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
            initial_rle: Some(rle::encode(&grid, &sim.rule_string())),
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
        EvolutionSettings {
            boundary: self.boundary,
            rule: self.rule.clone(),
        }
        .build(&self.automaton, self.width, self.height)?;
        if let Some(rle_text) = &self.initial_rle {
            let pattern = rle::parse(rle_text);
            for &(x, y, _) in &pattern.cells {
                if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
                    return Err(format!(
                        "initial RLE contains a cell at ({x}, {y}) outside the grid"
                    ));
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
            let pattern = rle::parse(rle_text);
            let mut cells = vec![0u8; self.width * self.height];
            for &(x, y, state) in &pattern.cells {
                if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
                    cells[y as usize * self.width + x as usize] = state;
                }
            }
            let aux = match &self.initial_aux {
                Some(encoded) => hex_decode(encoded)
                    .map_err(|_| "initial auxiliary state is not valid hex".to_owned())?,
                None => Vec::new(),
            };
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
        std::fs::write(path, self.to_json()?)
            .map_err(|err| format!("cannot write {}: {err}", path.display()))
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let data = std::fs::read_to_string(path)
            .map_err(|err| format!("cannot read {}: {err}", path.display()))?;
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
        let replayed = experiment.run().unwrap();
        assert_eq!(replayed.generation, 10);
        // The block is a still life; after 10 steps the four cells remain.
        assert_eq!(replayed.population(), 4);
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
}
