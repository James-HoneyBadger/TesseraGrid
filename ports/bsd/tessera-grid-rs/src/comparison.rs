//! Side-by-side comparison of two identically-sized simulations of the same
//! automaton under different rules or boundary conditions.
//!
//! The left side is an independent copy of the source; the right side is built
//! from an alternate evolution setting and restored to the same initial state.
//! Both step in lockstep so the working grid is never mutated.

use crate::core::analysis::{hamming_distance, shannon_entropy};
use crate::sim::{EvolutionSettings, Simulation};

/// One synchronized observation of a [`Comparison`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComparisonSample {
    pub generation: u64,
    pub left_population: u64,
    pub right_population: u64,
    pub left_entropy: f64,
    pub right_entropy: f64,
    /// `Some` when both sides use the same number of states and the same
    /// active-cell count, so the Hamming distance is meaningful.
    pub hamming_distance: Option<usize>,
    /// State-frequency counts (indexed by cell state) for each side.
    pub left_states: [u64; 256],
    pub right_states: [u64; 256],
}

/// A synchronized control/alternate pair.
pub struct Comparison {
    left: Simulation,
    right: Simulation,
}

impl std::fmt::Debug for Comparison {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Comparison")
            .field("mode", &self.left.mode())
            .field("rule", &self.right.rule_string())
            .finish_non_exhaustive()
    }
}

impl Comparison {
    /// Copy the exact source state and build the alternate side with
    /// `right_mode` and `right`. Cell states are clamped to the alternate
    /// side's maximum, and auxiliary state is copied only when the modes match
    /// (auxiliary-state semantics differ between modes).
    pub fn new(
        source: &Simulation,
        right_mode: &str,
        right: EvolutionSettings,
    ) -> Result<Self, String> {
        let left = source.fork()?;
        let mut right_sim = right.build(right_mode, source.width(), source.height())?;
        right_sim.record_timeline = false;
        right_sim.detect_cycles = true;
        right_sim.load_pattern("Empty");

        let mut cells = source.state_cells();
        let max_state = right_sim.max_state();
        for cell in &mut cells {
            *cell = (*cell).min(max_state);
        }
        let aux = if right_mode == source.mode() {
            source.aux_state()
        } else {
            Vec::new()
        };
        right_sim.restore_state(&cells, &aux, source.generation)?;
        Ok(Self {
            left,
            right: right_sim,
        })
    }

    /// Advance both sides one generation.
    pub fn step(&mut self) {
        self.left.step();
        self.right.step();
    }

    pub fn sample(&self) -> ComparisonSample {
        let left_cells = self.left.active_cells();
        let right_cells = self.right.active_cells();
        let mut left_states = [0u64; 256];
        let mut right_states = [0u64; 256];
        for &cell in left_cells {
            left_states[usize::from(cell)] += 1;
        }
        for &cell in right_cells {
            right_states[usize::from(cell)] += 1;
        }
        let hamming_distance = (self.left.max_state() == self.right.max_state()
            && left_cells.len() == right_cells.len())
        .then(|| hamming_distance(left_cells, right_cells));
        ComparisonSample {
            generation: self.left.generation,
            left_population: self.left.population(),
            right_population: self.right.population(),
            left_entropy: shannon_entropy(left_cells),
            right_entropy: shannon_entropy(right_cells),
            hamming_distance,
            left_states,
            right_states,
        }
    }

    pub fn left(&self) -> &Simulation {
        &self.left
    }

    pub fn right(&self) -> &Simulation {
        &self.right
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::BoundaryMode;
    use crate::sim::RuleSpec;

    #[test]
    fn different_rules_diverge_from_the_same_initial_state() {
        let mut source = Simulation::new(
            "Custom Rules",
            40,
            40,
            RuleSpec::new(BoundaryMode::Wrap, &[3], &[2, 3]),
            "Random Soup",
        );
        source.randomize(7);
        let mut comparison = Comparison::new(
            &source,
            "Custom Rules",
            EvolutionSettings {
                boundary: BoundaryMode::Wrap,
                rule: "B2/S".to_owned(), // Seeds
            },
        )
        .unwrap();

        let initial = comparison.sample();
        assert_eq!(initial.generation, 0);
        assert_eq!(initial.left_population, initial.right_population);
        assert_eq!(initial.hamming_distance, Some(0));
        assert_eq!(initial.left_entropy, initial.right_entropy);

        for _ in 0..5 {
            comparison.step();
        }
        let diverged = comparison.sample();
        assert_eq!(diverged.generation, 5);
        assert!(
            diverged.hamming_distance.unwrap() > 0,
            "Seeds and Life must diverge from a random soup"
        );
    }

    #[test]
    fn boundary_changes_diverge_a_glider() {
        let mut sim = Simulation::new(
            "Conway's Game of Life",
            16,
            16,
            RuleSpec::new(BoundaryMode::Wrap, &[3], &[2, 3]),
            "Glider",
        );
        sim.load_pattern("Glider");
        let mut comparison = Comparison::new(
            &sim,
            "Conway's Game of Life",
            EvolutionSettings {
                boundary: BoundaryMode::Fixed,
                rule: "B3/S23".to_owned(),
            },
        )
        .unwrap();
        for _ in 0..60 {
            comparison.step();
        }
        let sample = comparison.sample();
        assert!(sample.hamming_distance.is_some());
        assert!(
            sample.hamming_distance.unwrap() > 0,
            "wrap and fixed edges differ once the glider reaches an edge"
        );
    }

    #[test]
    fn the_working_source_is_never_mutated() {
        let mut sim = Simulation::new(
            "Conway's Game of Life",
            20,
            20,
            RuleSpec::new(BoundaryMode::Wrap, &[3], &[2, 3]),
            "Random Soup",
        );
        sim.randomize(5);
        let cells = sim.state_cells();
        let aux = sim.aux_state();
        let generation = sim.generation;
        let mut comparison = Comparison::new(
            &sim,
            "Conway's Game of Life",
            EvolutionSettings {
                boundary: BoundaryMode::Reflect,
                rule: "B3/S23".to_owned(),
            },
        )
        .unwrap();
        for _ in 0..10 {
            comparison.step();
        }
        assert_eq!(sim.state_cells(), cells);
        assert_eq!(sim.aux_state(), aux);
        assert_eq!(sim.generation, generation);
    }

    #[test]
    fn incompatible_rules_are_rejected() {
        let sim = Simulation::new(
            "Conway's Game of Life",
            20,
            20,
            RuleSpec::new(BoundaryMode::Wrap, &[3], &[2, 3]),
            "Empty",
        );
        let err = Comparison::new(
            &sim,
            "Conway's Game of Life",
            EvolutionSettings {
                boundary: BoundaryMode::Wrap,
                rule: "W110".to_owned(),
            },
        )
        .expect_err("an elementary rule cannot drive Conway");
        assert!(err.contains("rule"), "{err}");
    }

    #[test]
    fn cross_mode_comparison_clamps_cells_to_the_right_states() {
        // Conway (max state 1) against Wireworld (max state 4): cells clamp,
        // and the Hamming distance is suppressed because state semantics
        // differ.
        let mut sim = Simulation::new(
            "Conway's Game of Life",
            12,
            12,
            RuleSpec::new(BoundaryMode::Wrap, &[3], &[2, 3]),
            "Random Soup",
        );
        sim.randomize(9);
        let comparison = Comparison::new(
            &sim,
            "Wireworld",
            EvolutionSettings {
                boundary: BoundaryMode::Wrap,
                rule: "WireWorld".to_owned(),
            },
        )
        .unwrap();
        let sample = comparison.sample();
        assert_eq!(
            sample.hamming_distance, None,
            "cross-mode distance is suppressed"
        );
        assert_eq!(
            sample.left_population, sample.right_population,
            "the same live cells are copied"
        );
    }
}
