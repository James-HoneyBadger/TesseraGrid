//! Guided, reproducible exercises for learning cellular automata.
//!
//! Each entry points at a built-in automaton and pattern (so it works entirely
//! offline), sets sensible evolution settings, and carries a short explanation
//! plus what to look for. Selecting an exercise in the GUI applies the
//! configuration; the simulation itself is unchanged.

use crate::core::BoundaryMode;

/// A guided exercise.
pub struct GuidedExercise {
    pub title: &'static str,
    pub mode: &'static str,
    pub pattern: &'static str,
    pub boundary: BoundaryMode,
    /// Wolfram code when the mode is Elementary 1D.
    pub elementary_rule: Option<u8>,
    /// Suggested number of generations to run.
    pub steps_hint: u64,
    pub description: &'static str,
    pub what_to_watch: &'static str,
}

/// The built-in exercises, in presentation order.
pub const GUIDED_EXERCISES: &[GuidedExercise] = &[
    GuidedExercise {
        title: "Discover a still life",
        mode: "Conway's Game of Life",
        pattern: "Block",
        boundary: BoundaryMode::Wrap,
        elementary_rule: None,
        steps_hint: 2,
        description:
            "A still life is a pattern that does not change from one generation to the next.",
        what_to_watch:
            "Step a few generations and confirm every cell stays exactly where it is.",
    },
    GuidedExercise {
        title: "Investigate an oscillator",
        mode: "Conway's Game of Life",
        pattern: "Blinker",
        boundary: BoundaryMode::Wrap,
        elementary_rule: None,
        steps_hint: 4,
        description:
            "An oscillator cycles through a small set of states and returns to where it started.",
        what_to_watch:
            "The blinker flips between a horizontal and a vertical bar every generation; the Statistics card reports cycle period 2.",
    },
    GuidedExercise {
        title: "Compare boundary conditions",
        mode: "Conway's Game of Life",
        pattern: "Glider",
        boundary: BoundaryMode::Wrap,
        elementary_rule: None,
        steps_hint: 40,
        description:
            "The same rule can behave very differently at the edges. Wrap joins the edges into a torus, Fixed treats the outside as dead, and Reflect mirrors the interior.",
        what_to_watch:
            "Run the glider under each boundary mode and watch what happens when it reaches the edge.",
    },
    GuidedExercise {
        title: "Watch a Methuselah",
        mode: "Conway's Game of Life",
        pattern: "R-Pentomino",
        boundary: BoundaryMode::Wrap,
        elementary_rule: None,
        steps_hint: 400,
        description:
            "A Methuselah is a tiny pattern that churns through a very long, unpredictable-looking history before stabilising.",
        what_to_watch:
            "Run a few hundred generations; the R-pentomino settles after 1103 generations. Watch population in the Statistics card.",
    },
    GuidedExercise {
        title: "Explore elementary rules",
        mode: "Elementary 1D",
        pattern: "Single Cell",
        boundary: BoundaryMode::Wrap,
        elementary_rule: Some(30),
        steps_hint: 79,
        description:
            "Wolfram's 256 elementary rules evolve a single row of two-state cells using the cell and its two neighbours. Rule 30 looks chaotic, rule 90 makes nested triangles, and rule 110 is Turing complete.",
        what_to_watch:
            "Draw a space-time diagram, then change the rule slider to 90 and 110 and compare the textures.",
    },
    GuidedExercise {
        title: "A HighLife replicator",
        mode: "High Life",
        pattern: "Replicator",
        boundary: BoundaryMode::Wrap,
        elementary_rule: None,
        steps_hint: 48,
        description:
            "HighLife (B36/S23) extends Conway's rules with birth on six neighbours, which lets a small pattern copy itself.",
        what_to_watch:
            "Run ~48 generations and watch the replicator duplicate along the diagonal.",
    },
    GuidedExercise {
        title: "A Wireworld clock",
        mode: "Wireworld",
        pattern: "Clock",
        boundary: BoundaryMode::Wrap,
        elementary_rule: None,
        steps_hint: 64,
        description:
            "Wireworld models logic circuits with four states: empty, conductor, electron head and electron tail. A diamond of conductor with one electron circulates forever.",
        what_to_watch:
            "One electron head travels one cell per generation around the diamond ring, returning to its starting position.",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::automata::Mode;

    #[test]
    fn every_exercise_points_at_valid_modes_and_patterns() {
        for exercise in GUIDED_EXERCISES {
            let mode = Mode::from_name(exercise.mode)
                .unwrap_or_else(|| panic!("unknown mode {}", exercise.mode));
            assert!(!exercise.title.is_empty());
            assert!(!exercise.description.is_empty());
            assert!(!exercise.what_to_watch.is_empty());
            assert!(exercise.steps_hint > 0);

            let automaton = mode.build(16, 16);
            assert!(
                automaton.available_patterns().contains(&exercise.pattern),
                "{}: pattern '{}' is not available for {}",
                exercise.title,
                exercise.pattern,
                exercise.mode
            );
            if mode == Mode::Elementary1D {
                assert!(
                    exercise.elementary_rule.is_some(),
                    "{} should set a Wolfram code",
                    exercise.title
                );
            } else {
                assert!(
                    exercise.elementary_rule.is_none(),
                    "{} sets an elementary rule for a non-elementary mode",
                    exercise.title
                );
            }
        }
    }

    #[test]
    fn exercises_cover_the_suggested_topics() {
        let titles: Vec<&str> = GUIDED_EXERCISES
            .iter()
            .map(|exercise| exercise.title)
            .collect();
        for topic in [
            "Discover a still life",
            "Investigate an oscillator",
            "Compare boundary conditions",
            "Watch a Methuselah",
            "Explore elementary rules",
            "A HighLife replicator",
            "A Wireworld clock",
        ] {
            assert!(titles.contains(&topic), "missing exercise '{topic}'");
        }
    }
}
