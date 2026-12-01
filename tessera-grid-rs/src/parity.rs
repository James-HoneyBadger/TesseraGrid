//! Deterministic parity fingerprints shared by the native and WASM test runs.
//!
//! Both targets compile this module and must agree on every constant below.
//! A fingerprint hashes the engine's canonical state — mode, dimensions,
//! generation, canonical cells and auxiliary state — so native and browser
//! builds can prove they evolve the same engine identically, without a
//! JavaScript reimplementation of any automaton.
//!
//! The constants were produced by the native build and then verified by the
//! WASM run; they are stable as long as the engine's stepping semantics are.

use crate::sim::Simulation;

/// FNV-1a over an arbitrary byte stream.
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

/// Hash the engine state a parity check cares about.
///
/// This deliberately covers the canonical cell buffer and auxiliary state
/// rather than render-only decoration: the ant's marker is a view, not state,
/// and must never affect the fingerprint.
pub fn fingerprint(sim: &Simulation) -> u64 {
    let mut data: Vec<u8> = Vec::new();
    data.extend_from_slice(sim.mode().as_bytes());
    data.push(0);
    // Cast to u64 so the fingerprint is identical on 32-bit and 64-bit targets.
    data.extend_from_slice(&(sim.width() as u64).to_le_bytes());
    data.extend_from_slice(&(sim.height() as u64).to_le_bytes());
    data.extend_from_slice(&sim.generation.to_le_bytes());
    data.extend_from_slice(&sim.state_cells());
    data.push(0);
    data.extend_from_slice(&sim.aux_state());
    fnv1a(&data)
}

#[cfg(test)]
mod tests {
    use super::fingerprint;
    use crate::core::BoundaryMode;
    use crate::sim::{RuleSpec, Simulation};

    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test;

    fn sim(
        mode: &str,
        width: usize,
        height: usize,
        boundary: BoundaryMode,
        pattern: &str,
    ) -> Simulation {
        Simulation::new(
            mode,
            width,
            height,
            RuleSpec::new(boundary, &[3], &[2, 3]),
            pattern,
        )
    }

    fn digest(
        mode: &str,
        width: usize,
        height: usize,
        boundary: BoundaryMode,
        pattern: &str,
        steps: u64,
    ) -> u64 {
        let mut sim = sim(mode, width, height, boundary, pattern);
        sim.record_timeline = false;
        sim.run_steps(steps, || false);
        fingerprint(&sim)
    }

    // ── Conway: canonical cells, generation, several seeds/patterns, boundary ──

    fn check_conway_pattern_cases() {
        let cases: &[(&str, &str, u64, u64)] = &[
            ("Conway's Game of Life", "Glider", 1, 0xd3a648c6465bc26f),
            ("Conway's Game of Life", "Glider", 4, 0x930b71221dedc70e),
            (
                "Conway's Game of Life",
                "Glider Gun",
                30,
                0xb3bbd715a74fb54a,
            ),
            ("Conway's Game of Life", "Acorn", 100, 0x51b3c79689b74d3d),
            (
                "Conway's Game of Life",
                "R-Pentomino",
                120,
                0xfd078714f53f5aa9,
            ),
        ];
        for &(mode, pattern, steps, expected) in cases {
            assert_eq!(
                digest(mode, 64, 64, BoundaryMode::Wrap, pattern, steps),
                expected,
                "{mode} / {pattern} / {steps} steps"
            );
        }
    }

    fn check_conway_seed_cases() {
        // `randomize` is deterministic, so a seeded soup is reproducible on both
        // targets; `load_pattern("Random Soup")` is deliberately not used here.
        let cases: &[(u64, u64, u64)] = &[
            (1, 64, 0xb74f71fc2de36ec6),
            (42, 96, 0x00a1dea938194f2a),
            (9_876_543, 40, 0x6bdf8427a71ace5b),
        ];
        for &(seed, steps, expected) in cases {
            let mut sim = sim("Conway's Game of Life", 48, 48, BoundaryMode::Wrap, "Empty");
            sim.record_timeline = false;
            sim.randomize(seed);
            sim.run_steps(steps, || false);
            assert_eq!(fingerprint(&sim), expected, "seed {seed} / {steps} steps");
        }
    }

    fn check_conway_boundary_cases() {
        // On a small grid the glider reaches the edge, so the three boundary
        // modes diverge; the golden values pin each one.
        let cases: &[(BoundaryMode, u64)] = &[
            (BoundaryMode::Wrap, 0x9687d61143044a38),
            (BoundaryMode::Fixed, 0xde6cb1819caea517),
            (BoundaryMode::Reflect, 0x62ed296a5b506b0f),
        ];
        for &(boundary, expected) in cases {
            assert_eq!(
                digest("Conway's Game of Life", 12, 12, boundary, "Glider", 40),
                expected,
                "boundary {}",
                boundary.as_str()
            );
        }
    }

    // ── Langton: canonical cells, auxiliary state, generation, marker ──

    fn check_ant_cases() {
        // Langton only supports wrap and ignores other boundary modes; the
        // auxiliary state (position + heading) is part of the fingerprint.
        let cases: &[(u64, u64)] = &[
            (1, 0x2a71222bcc8ac28b),
            (110, 0x528091643a12546b),
            (11_000, 0x667f4a4e70663e2b),
        ];
        for &(steps, expected) in cases {
            let mut sim = sim("Langton's Ant", 32, 32, BoundaryMode::Wrap, "Empty");
            sim.record_timeline = false;
            sim.run_steps(steps, || false);
            let aux = sim.aux_state();
            assert_eq!(aux.len(), 17, "ant auxiliary state is x, y and heading");
            assert_eq!(fingerprint(&sim), expected, "{steps} steps");
        }
    }

    fn check_ant_marker_stays_out_of_canonical_state() {
        let mut sim = sim("Langton's Ant", 16, 16, BoundaryMode::Wrap, "Empty");
        sim.record_timeline = false;
        for _ in 0..200 {
            sim.step();
            let canonical = sim.state_cells();
            assert!(
                canonical.iter().all(|&state| state <= 1),
                "canonical state must never contain the ant marker (state 2)"
            );
            let display = sim.display_cells();
            assert_eq!(
                display.iter().filter(|&&state| state == 2).count(),
                1,
                "exactly one cell carries the render-only marker"
            );
            assert_eq!(
                sim.grid().cells.iter().filter(|&&state| state == 2).count(),
                0,
                "the simulation grid itself must stay binary"
            );
        }
    }

    // ── Wireworld: canonical cells, aux state, patterns, boundary ──

    fn check_wireworld_pattern_cases() {
        let cases: &[(&str, u64, u64)] = &[
            ("Clock", 24, 0xe5350ca8cae1f863),
            ("Clock", 120, 0xd4d931718be6bac3),
            ("Junction", 20, 0x6f7fd919f6c927ef),
            ("Empty", 10, 0x102ec423443ad96a),
        ];
        for &(pattern, steps, expected) in cases {
            assert_eq!(
                digest("Wireworld", 32, 32, BoundaryMode::Wrap, pattern, steps),
                expected,
                "Wireworld / {pattern} / {steps} steps"
            );
        }
    }

    fn check_wireworld_seed_cases() {
        let cases: &[(u64, u64, u64)] =
            &[(7, 50, 0x695b9736d5cd741b), (2_222, 80, 0xed181aea0ce41627)];
        for &(seed, steps, expected) in cases {
            let mut sim = sim("Wireworld", 48, 48, BoundaryMode::Wrap, "Empty");
            sim.record_timeline = false;
            sim.randomize(seed);
            sim.run_steps(steps, || false);
            assert!(
                sim.aux_state().is_empty(),
                "Wireworld keeps no auxiliary state"
            );
            assert_eq!(fingerprint(&sim), expected, "seed {seed} / {steps} steps");
        }
    }

    fn check_wireworld_boundary_cases() {
        // A full-width conductor line along the top row carries one pulse to
        // the edge; under Wrap the pulse re-enters at x = 0, while the closed
        // boundaries let it die. This exercises the boundary code path that
        // Wireworld shares with the other neighbour-counting automata.
        let cases: &[(BoundaryMode, u64)] = &[
            (BoundaryMode::Wrap, 0x253e916ebd884d99),
            (BoundaryMode::Fixed, 0x7c866a6b0ef985ac),
            (BoundaryMode::Reflect, 0x7c866a6b0ef985ac),
        ];
        for &(boundary, expected) in cases {
            let mut sim = sim("Wireworld", 8, 8, boundary, "Empty");
            sim.record_timeline = false;
            for x in 0..8 {
                sim.paint(0, x, 3);
            }
            sim.paint(0, 1, 1);
            sim.paint(0, 0, 2);
            sim.run_steps(8, || false);
            assert_eq!(
                fingerprint(&sim),
                expected,
                "boundary {}",
                boundary.as_str()
            );
        }
    }

    // ── Bounds, malformed input, reset and repeated instantiation ──

    fn check_grid_bounds_and_repeated_instantiation() {
        // The engine clamps every constructor to the documented range.
        let clamped = sim("Conway's Game of Life", 1, 1, BoundaryMode::Wrap, "Empty");
        assert_eq!((clamped.width(), clamped.height()), (1, 1));

        let large = sim(
            "Conway's Game of Life",
            100_000,
            100_000,
            BoundaryMode::Wrap,
            "Empty",
        );
        assert_eq!(
            (large.width(), large.height()),
            (crate::sim::MAX_GRID_SIDE, crate::sim::MAX_GRID_SIDE)
        );

        // Repeated instantiation must not share or corrupt state.
        let a = sim(
            "Conway's Game of Life",
            20,
            20,
            BoundaryMode::Wrap,
            "Glider",
        );
        let b = sim(
            "Conway's Game of Life",
            20,
            20,
            BoundaryMode::Wrap,
            "Glider",
        );
        assert_eq!(a.state_cells(), b.state_cells());
    }

    fn check_reset_and_step_bounds() {
        let mut sim = sim(
            "Conway's Game of Life",
            24,
            24,
            BoundaryMode::Wrap,
            "Glider",
        );
        sim.record_timeline = false;
        sim.run_steps(5, || false);
        assert_eq!(sim.generation, 5);
        sim.reset();
        assert_eq!(sim.generation, 0);
        assert_eq!(sim.state_cells(), vec![0; 24 * 24]);

        // Step bounds: run_steps is exact and never overshoots.
        sim.load_pattern("Glider");
        assert_eq!(sim.run_steps(0, || false), 0);
        assert_eq!(sim.generation, 0);
        assert_eq!(sim.run_steps(1000, || false), 1000);
        assert_eq!(sim.generation, 1000);
    }

    fn check_malformed_input_is_rejected() {
        // Unknown modes resolve to Conway rather than panicking.
        let fallback = sim("Not a Real Mode", 16, 16, BoundaryMode::Wrap, "Empty");
        assert_eq!(fallback.mode(), "Conway's Game of Life");

        // Unknown patterns leave the grid empty without panicking.
        let unknown = sim(
            "Conway's Game of Life",
            16,
            16,
            BoundaryMode::Wrap,
            "Not a Pattern",
        );
        assert_eq!(unknown.state_cells(), vec![0; 16 * 16]);
    }

    // ── Native / WASM wrappers ───────────────────────────────────────────────

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn conway_pattern_cases() {
        check_conway_pattern_cases();
    }
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn conway_seed_cases() {
        check_conway_seed_cases();
    }
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn conway_boundary_cases() {
        check_conway_boundary_cases();
    }
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn ant_cases() {
        check_ant_cases();
    }
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn ant_marker_stays_out_of_canonical_state() {
        check_ant_marker_stays_out_of_canonical_state();
    }
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn wireworld_pattern_cases() {
        check_wireworld_pattern_cases();
    }
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn wireworld_seed_cases() {
        check_wireworld_seed_cases();
    }
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn wireworld_boundary_cases() {
        check_wireworld_boundary_cases();
    }
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn grid_bounds_and_repeated_instantiation() {
        check_grid_bounds_and_repeated_instantiation();
    }
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn reset_and_step_bounds() {
        check_reset_and_step_bounds();
    }
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn malformed_input_is_rejected() {
        check_malformed_input_is_rejected();
    }

    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn conway_pattern_cases_wasm() {
        check_conway_pattern_cases();
    }
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn conway_seed_cases_wasm() {
        check_conway_seed_cases();
    }
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn conway_boundary_cases_wasm() {
        check_conway_boundary_cases();
    }
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn ant_cases_wasm() {
        check_ant_cases();
    }
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn ant_marker_stays_out_of_canonical_state_wasm() {
        check_ant_marker_stays_out_of_canonical_state();
    }
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn wireworld_pattern_cases_wasm() {
        check_wireworld_pattern_cases();
    }
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn wireworld_seed_cases_wasm() {
        check_wireworld_seed_cases();
    }
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn wireworld_boundary_cases_wasm() {
        check_wireworld_boundary_cases();
    }
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn grid_bounds_and_repeated_instantiation_wasm() {
        check_grid_bounds_and_repeated_instantiation();
    }
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn reset_and_step_bounds_wasm() {
        check_reset_and_step_bounds();
    }
    #[cfg(target_arch = "wasm32")]
    #[wasm_bindgen_test]
    fn malformed_input_is_rejected_wasm() {
        check_malformed_input_is_rejected();
    }
}
