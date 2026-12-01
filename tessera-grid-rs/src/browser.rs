//! Experimental bounded browser engine bridge, not the native GUI.
//!
//! This is a deliberately small, serial, single-threaded wrapper around the
//! same [`Simulation`] the native GUI and CLI drive. It never touches the
//! filesystem, processes, the clipboard or native dialogs, and it only exposes
//! modes and patterns the parity tests have validated.

use crate::core::BoundaryMode;
use crate::sim::{RuleSpec, Simulation};
use wasm_bindgen::prelude::*;

/// Grid side allowed in the browser preview. Small enough for a serial step on
/// the main thread, large enough to show the built-in patterns.
pub const BROWSER_MIN_SIDE: usize = 16;
pub const BROWSER_MAX_SIDE: usize = 128;

/// Steps a single `step` call may perform, bounding work per animation frame.
const MAX_STEPS_PER_CALL: u32 = 32;

/// Modes exposed to the browser. Each one is covered by the parity tests.
pub const BROWSER_MODES: &[&str] = &["Conway's Game of Life", "Langton's Ant", "Wireworld"];

#[wasm_bindgen]
pub struct BrowserSimulation {
    sim: Simulation,
}

#[wasm_bindgen]
impl BrowserSimulation {
    /// Build a bounded simulation for an allowed mode and pattern.
    #[wasm_bindgen(constructor)]
    pub fn new(
        mode: &str,
        width: usize,
        height: usize,
        pattern: &str,
    ) -> Result<BrowserSimulation, JsValue> {
        if !(BROWSER_MIN_SIDE..=BROWSER_MAX_SIDE).contains(&width)
            || !(BROWSER_MIN_SIDE..=BROWSER_MAX_SIDE).contains(&height)
        {
            return Err(JsValue::from_str(
                "Browser grids must be 16–128 cells per side",
            ));
        }
        if !BROWSER_MODES.contains(&mode) {
            return Err(JsValue::from_str("Mode unavailable in browser preview"));
        }
        let mut sim = Simulation::new(
            mode,
            width,
            height,
            RuleSpec::new(BoundaryMode::Wrap, &[3], &[2, 3]),
            "Empty",
        );
        sim.record_timeline = false;
        if !sim.available_patterns().contains(&pattern) {
            return Err(JsValue::from_str("Unknown pattern"));
        }
        sim.load_pattern(pattern);
        Ok(Self { sim })
    }

    /// The validated modes the browser can construct.
    pub fn available_modes() -> Vec<String> {
        BROWSER_MODES
            .iter()
            .map(|mode| (*mode).to_owned())
            .collect()
    }

    /// The validated patterns for the active mode.
    #[wasm_bindgen(getter)]
    pub fn available_patterns(&self) -> Vec<String> {
        self.sim
            .available_patterns()
            .iter()
            .map(|pattern| (*pattern).to_owned())
            .collect()
    }

    /// Advance up to `count` generations, bounded to `MAX_STEPS_PER_CALL`.
    pub fn step(&mut self, count: u32) {
        for _ in 0..count.min(MAX_STEPS_PER_CALL) {
            self.sim.step();
        }
    }

    /// Clear the grid back to generation 0, keeping mode and pattern list.
    pub fn reset(&mut self) {
        self.sim.reset();
    }

    /// Replace the grid with a validated pattern for the active mode.
    pub fn load_pattern(&mut self, pattern: &str) -> Result<(), JsValue> {
        if !self.sim.available_patterns().contains(&pattern) {
            return Err(JsValue::from_str("Unknown pattern"));
        }
        self.sim.load_pattern(pattern);
        Ok(())
    }

    #[wasm_bindgen(getter)]
    pub fn width(&self) -> usize {
        self.sim.width()
    }

    #[wasm_bindgen(getter)]
    pub fn height(&self) -> usize {
        self.sim.height()
    }

    #[wasm_bindgen(getter)]
    pub fn generation(&self) -> u64 {
        self.sim.generation
    }

    #[wasm_bindgen(getter)]
    pub fn mode(&self) -> String {
        self.sim.mode().to_owned()
    }

    /// Highest cell state the mode can draw (1 for Life and Ant, 3 for
    /// Wireworld), so the front end can map states to colours.
    #[wasm_bindgen(getter)]
    pub fn max_state(&self) -> u8 {
        self.sim.max_state()
    }

    /// Canonical display cells: the state the canvas draws, including the
    /// render-only Langton's Ant marker.
    pub fn cells(&self) -> Vec<u8> {
        self.sim.display_cells()
    }

    /// FNV-1a fingerprint of the canonical engine state.
    ///
    /// Mirrors [`crate::parity::fingerprint`] so a browser test can assert the
    /// exact value the native build produced, proving deterministic parity
    /// without reimplementing any automaton in JavaScript.
    pub fn fingerprint(&self) -> u64 {
        crate::parity::fingerprint(&self.sim)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::wasm_bindgen_test;

    #[wasm_bindgen_test]
    fn the_browser_bridge_bounds_grids_and_steps() {
        assert!(
            BrowserSimulation::new("Conway's Game of Life", 15, 16, "Glider").is_err(),
            "below the 16-cell minimum"
        );
        assert!(
            BrowserSimulation::new("Conway's Game of Life", 129, 16, "Glider").is_err(),
            "above the 128-cell maximum"
        );
        assert!(BrowserSimulation::new("Conway's Game of Life", 16, 16, "Glider").is_ok());

        let mut sim =
            BrowserSimulation::new("Conway's Game of Life", 16, 16, "Glider").expect("valid");
        assert_eq!(sim.generation(), 0);
        sim.step(1000);
        assert_eq!(
            sim.generation(),
            MAX_STEPS_PER_CALL as u64,
            "a single step call is bounded"
        );
    }

    #[wasm_bindgen_test]
    fn the_browser_bridge_rejects_unknown_modes_and_patterns() {
        assert!(BrowserSimulation::new("High Life", 16, 16, "Empty").is_err());
        assert!(BrowserSimulation::new("Conway's Game of Life", 16, 16, "Nope").is_err());

        let mut sim =
            BrowserSimulation::new("Conway's Game of Life", 16, 16, "Glider").expect("valid");
        assert!(sim.load_pattern("Nope").is_err());
        assert!(sim.load_pattern("Blinker").is_ok());
        assert_eq!(sim.generation(), 0);
    }

    #[wasm_bindgen_test]
    fn the_browser_bridge_resets_and_reinstantiates_independently() {
        let mut a = BrowserSimulation::new("Wireworld", 32, 32, "Clock").expect("valid");
        a.step(8);
        let stepped = a.cells();
        a.reset();
        assert_eq!(a.generation(), 0);

        // A fresh instance is independent of the first and starts at generation 0.
        let mut b = BrowserSimulation::new("Wireworld", 32, 32, "Clock").expect("valid");
        assert_eq!(b.generation(), 0);
        b.step(8);
        assert_eq!(
            b.cells(),
            stepped,
            "identical construction steps identically"
        );
    }

    #[wasm_bindgen_test]
    fn the_browser_bridge_exposes_only_validated_modes_and_patterns() {
        let modes = BrowserSimulation::available_modes();
        assert_eq!(
            modes,
            vec![
                "Conway's Game of Life".to_owned(),
                "Langton's Ant".to_owned(),
                "Wireworld".to_owned()
            ]
        );

        let conway = BrowserSimulation::new("Conway's Game of Life", 16, 16, "Glider").expect("ok");
        assert!(conway.available_patterns().contains(&"Glider".to_owned()));
        assert!(!conway.available_patterns().contains(&"Clock".to_owned()));
    }
}
