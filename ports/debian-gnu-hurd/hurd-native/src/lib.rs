//! Dependency-free Hurd port foundation; Honey Badger Universe LLC.
//!
//! The core is deliberately GUI-free and unchanged by the optional X11 front
//! end: grids, B/S rules, boundary handling and RLE codecs are independently
//! testable. Arithmetic is checked or saturating and every allocation is
//! bounded by [`MAX_CELLS`].

use std::fmt;

pub mod rle;

/// Largest supported grid, in cells (2048 × 2048).
pub const MAX_CELLS: usize = 4_194_304;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Boundary {
    #[default]
    Wrap,
    Fixed,
    Reflect,
}

impl Boundary {
    pub fn parse(s: &str) -> Result<Self, &'static str> {
        match s.trim().to_ascii_lowercase().as_str() {
            "wrap" | "toroidal" => Ok(Self::Wrap),
            "fixed" | "dead" => Ok(Self::Fixed),
            "reflect" | "mirror" => Ok(Self::Reflect),
            _ => Err("expected boundary wrap, fixed or reflect"),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Wrap => "wrap",
            Self::Fixed => "fixed",
            Self::Reflect => "reflect",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule {
    birth: u16,
    survival: u16,
}

impl Rule {
    pub fn new(birth: u16, survival: u16) -> Result<Self, &'static str> {
        if birth & !0x1ff != 0 || survival & !0x1ff != 0 {
            return Err("rule masks must fit neighbour counts 0..=8");
        }
        Ok(Self { birth, survival })
    }

    pub fn parse(s: &str) -> Result<Self, &'static str> {
        let s = s.trim();
        let alias = match s.to_ascii_lowercase().as_str() {
            "conway" | "life" => Some((0x008, 0x00c)),
            "highlife" | "high-life" => Some((0x048, 0x00c)),
            "seeds" => Some((0x004, 0x000)),
            "daynight" | "day-night" | "day & night" => Some((0x1c8, 0x1d8)),
            _ => None,
        };
        if let Some((birth, survival)) = alias {
            return Self::new(birth, survival);
        }
        let s = s.to_ascii_uppercase();
        let (b, v) = s.split_once('/').ok_or("expected B/S rule")?;
        fn mask(s: &str, prefix: u8) -> Result<u16, &'static str> {
            let (first, rest) = s.as_bytes().split_first().ok_or("empty rule section")?;
            if !first.eq_ignore_ascii_case(&prefix) {
                return Err("invalid rule prefix");
            }
            rest.iter().try_fold(0u16, |m, &n| {
                if (b'0'..=b'8').contains(&n) {
                    Ok(m | 1 << (n - b'0'))
                } else {
                    Err("invalid neighbor count")
                }
            })
        }
        Self::new(mask(b, b'B')?, mask(v, b'S')?)
    }

    pub fn birth(self) -> u16 {
        self.birth
    }

    pub fn survival(self) -> u16 {
        self.survival
    }

    pub fn notation(self) -> String {
        let mut out = String::from("B");
        for count in 0..=8u8 {
            if self.birth & (1 << count) != 0 {
                out.push((b'0' + count) as char);
            }
        }
        out.push_str("/S");
        for count in 0..=8u8 {
            if self.survival & (1 << count) != 0 {
                out.push((b'0' + count) as char);
            }
        }
        out
    }
}

impl Default for Rule {
    fn default() -> Self {
        Self {
            birth: 0x008,
            survival: 0x00c,
        }
    }
}

impl fmt::Display for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.notation())
    }
}

pub struct Grid {
    w: usize,
    h: usize,
    cells: Vec<u8>,
    next: Vec<u8>,
    pub generation: u64,
}

impl Grid {
    pub fn new(w: usize, h: usize) -> Result<Self, &'static str> {
        let n = w
            .checked_mul(h)
            .filter(|&n| n > 0 && n <= MAX_CELLS)
            .ok_or("grid exceeds limits")?;
        Ok(Self {
            w,
            h,
            cells: vec![0; n],
            next: vec![0; n],
            generation: 0,
        })
    }

    pub fn width(&self) -> usize {
        self.w
    }

    pub fn height(&self) -> usize {
        self.h
    }

    /// Fill every cell from a reproducible pseudo-random stream.
    ///
    /// Uses SplitMix64 over a single `u64` seed, so a given seed and density
    /// produce the same grid on every target, including 32-bit Hurd.
    pub fn fill_random(&mut self, seed: u64, density_percent: u8) -> Result<(), &'static str> {
        if density_percent > 100 {
            return Err("density must be 0..=100");
        }
        let mut state = seed;
        for cell in &mut self.cells {
            *cell = u8::from(splitmix64(&mut state) % 100 < u64::from(density_percent));
        }
        Ok(())
    }

    pub fn clear(&mut self) {
        self.cells.fill(0);
        self.generation = 0;
    }

    pub fn set(&mut self, x: usize, y: usize, alive: bool) -> Result<(), &'static str> {
        if x >= self.w || y >= self.h {
            return Err("cell outside grid");
        }
        self.cells[y * self.w + x] = u8::from(alive);
        Ok(())
    }
    pub fn alive(&self, x: usize, y: usize) -> bool {
        x < self.w && y < self.h && self.cells[y * self.w + x] != 0
    }
    pub fn population(&self) -> usize {
        self.cells.iter().map(|&c| c as usize).sum()
    }
    pub fn step(&mut self, rule: Rule, boundary: Boundary) {
        fn axis(i: isize, n: usize, b: Boundary) -> Option<usize> {
            let n = n as isize;
            match b {
                Boundary::Wrap => Some(i.rem_euclid(n) as usize),
                Boundary::Fixed => (i >= 0 && i < n).then_some(i as usize),
                Boundary::Reflect => Some(if i < 0 {
                    0
                } else if i >= n {
                    n as usize - 1
                } else {
                    i as usize
                }),
            }
        }
        for y in 0..self.h {
            for x in 0..self.w {
                let mut count = 0;
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        if let (Some(nx), Some(ny)) = (
                            axis(x as isize + dx, self.w, boundary),
                            axis(y as isize + dy, self.h, boundary),
                        ) {
                            count += self.cells[ny * self.w + nx];
                        }
                    }
                }
                let i = y * self.w + x;
                let mask = if self.cells[i] == 0 {
                    rule.birth
                } else {
                    rule.survival
                };
                self.next[i] = u8::from(mask & (1 << count) != 0);
            }
        }
        std::mem::swap(&mut self.cells, &mut self.next);
        self.generation = self.generation.saturating_add(1);
    }
}

/// SplitMix64: tiny, deterministic PRNG with no external crate.
///
/// Wrapping arithmetic is part of the algorithm, so 32-bit and 64-bit targets
/// derive identical streams from the same seed.
fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(grid: &mut Grid, cells: &[(usize, usize)], ox: usize, oy: usize) {
        for &(x, y) in cells {
            grid.set(x + ox, y + oy, true).unwrap();
        }
    }

    fn live_cells(grid: &Grid) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for y in 0..grid.height() {
            for x in 0..grid.width() {
                if grid.alive(x, y) {
                    out.push((x, y));
                }
            }
        }
        out
    }

    const GLIDER: [(usize, usize); 5] = [(2, 1), (3, 2), (1, 3), (2, 3), (3, 3)];

    #[test]
    fn blinker() {
        let mut g = Grid::new(5, 5).unwrap();
        for x in 1..=3 {
            g.set(x, 2, true).unwrap();
        }
        let r = Rule::parse("B3/S23").unwrap();
        g.step(r, Boundary::Fixed);
        assert_eq!(g.population(), 3);
        for y in 1..=3 {
            assert!(g.alive(2, y));
        }
        g.step(r, Boundary::Fixed);
        for x in 1..=3 {
            assert!(g.alive(x, 2));
        }
        assert_eq!(g.generation, 2);
    }

    #[test]
    fn glider() {
        let mut g = Grid::new(10, 10).unwrap();
        place(&mut g, &GLIDER, 0, 0);
        for _ in 0..4 {
            g.step(Rule::parse("B3/S23").unwrap(), Boundary::Fixed);
        }
        assert_eq!(g.population(), 5);
        for &(x, y) in &GLIDER {
            assert!(g.alive(x + 1, y + 1));
        }
    }

    #[test]
    fn boundaries_change_edge_behaviour() {
        let rule = Rule::parse("B3/S23").unwrap();
        for boundary in [Boundary::Wrap, Boundary::Fixed] {
            let mut g = Grid::new(5, 5).unwrap();
            g.set(0, 0, true).unwrap();
            g.step(rule, boundary);
            assert_eq!(g.population(), 0, "{} boundary", boundary.name());
        }

        // Reflect duplicates the corner cell into its own neighbourhood, so the
        // isolated cell sees three neighbours and survives.
        let mut g = Grid::new(5, 5).unwrap();
        g.set(0, 0, true).unwrap();
        g.step(rule, Boundary::Reflect);
        assert_eq!(live_cells(&g), vec![(0, 0)]);
    }

    #[test]
    fn glider_wraps_across_both_seams() {
        let mut g = Grid::new(10, 10).unwrap();
        place(&mut g, &GLIDER, 6, 6);
        for _ in 0..4 {
            g.step(Rule::parse("B3/S23").unwrap(), Boundary::Wrap);
        }
        assert_eq!(g.population(), 5);
        let expected = vec![(0, 0), (8, 0), (9, 0), (9, 8), (0, 9)];
        assert_eq!(live_cells(&g), expected);
    }

    #[test]
    fn still_lifes_are_stable() {
        let rule = Rule::parse("B3/S23").unwrap();
        let lifes: [&[(usize, usize)]; 3] = [
            &[(1, 1), (1, 2), (2, 1), (2, 2)],
            &[(1, 1), (2, 1), (0, 2), (3, 2), (1, 3), (2, 3)],
            &[(1, 1), (2, 1), (0, 2), (3, 2), (1, 3), (3, 3), (2, 4)],
        ];
        for cells in lifes {
            let mut g = Grid::new(8, 8).unwrap();
            place(&mut g, cells, 1, 1);
            let before = live_cells(&g);
            g.step(rule, Boundary::Fixed);
            assert_eq!(live_cells(&g), before, "still life changed");
        }
    }

    #[test]
    fn toad_has_period_two() {
        let rule = Rule::parse("B3/S23").unwrap();
        let cells = [(1, 1), (2, 1), (3, 1), (0, 2), (1, 2), (2, 2)];
        let mut g = Grid::new(6, 6).unwrap();
        place(&mut g, &cells, 1, 1);
        let before = live_cells(&g);
        g.step(rule, Boundary::Fixed);
        assert_eq!(g.population(), 6);
        assert_ne!(live_cells(&g), before);
        g.step(rule, Boundary::Fixed);
        assert_eq!(live_cells(&g), before);
    }

    #[test]
    fn block() {
        let mut g = Grid::new(4, 4).unwrap();
        for (x, y) in [(1, 1), (1, 2), (2, 1), (2, 2)] {
            g.set(x, y, true).unwrap();
        }
        g.step(Rule::parse("B3/S23").unwrap(), Boundary::Wrap);
        assert_eq!(g.population(), 4);
        assert!(g.alive(1, 1) && g.alive(2, 2));
    }

    #[test]
    fn empty_and_single_cell_grids_step_safely() {
        let rule = Rule::parse("B3/S23").unwrap();
        let mut empty = Grid::new(1, 1).unwrap();
        empty.step(rule, Boundary::Wrap);
        assert_eq!(empty.population(), 0);
        assert_eq!(empty.generation, 1);

        let mut single = Grid::new(1, 1).unwrap();
        single.set(0, 0, true).unwrap();
        single.step(Rule::parse("B8/S8").unwrap(), Boundary::Reflect);
        assert_eq!(single.population(), 1, "reflect counts the cell 8 times");
    }

    #[test]
    fn seeded_fill_is_reproducible() {
        let mut a = Grid::new(32, 32).unwrap();
        let mut b = Grid::new(32, 32).unwrap();
        a.fill_random(42, 30).unwrap();
        b.fill_random(42, 30).unwrap();
        assert_eq!(live_cells(&a), live_cells(&b));
        assert!(a.population() > 0);

        let mut c = Grid::new(32, 32).unwrap();
        c.fill_random(43, 30).unwrap();
        assert_ne!(live_cells(&a), live_cells(&c));

        a.step(Rule::default(), Boundary::Wrap);
        b.step(Rule::default(), Boundary::Wrap);
        assert_eq!(live_cells(&a), live_cells(&b));
    }

    #[test]
    fn seeded_fill_honours_density_extremes() {
        let mut empty = Grid::new(8, 8).unwrap();
        empty.fill_random(7, 0).unwrap();
        assert_eq!(empty.population(), 0);

        let mut full = Grid::new(8, 8).unwrap();
        full.fill_random(7, 100).unwrap();
        assert_eq!(full.population(), 64);
        assert!(full.fill_random(7, 101).is_err());
    }

    #[test]
    fn bounds_and_rules() {
        assert!(Grid::new(0, 1).is_err());
        assert!(Grid::new(1, 0).is_err());
        assert!(Grid::new(usize::MAX, 2).is_err());
        assert!(Grid::new(2049, 2048).is_err());
        assert!(Grid::new(2048, 2048).is_ok());

        let mut g = Grid::new(4, 4).unwrap();
        assert!(g.set(4, 0, true).is_err());
        assert!(g.set(0, 4, true).is_err());
        assert_eq!(g.population(), 0);
        g.set(3, 3, true).unwrap();
        assert_eq!(g.population(), 1);
        g.clear();
        assert_eq!(g.population(), 0);
        assert_eq!(g.generation, 0);

        assert!(Rule::parse("B9/S23").is_err());
        assert!(Rule::parse("B3/S29").is_err());
        assert!(Rule::parse("B3S23").is_err());
        assert!(Rule::parse("/S23").is_err());
        assert!(Rule::parse("B3/S2x").is_err());
        assert!(Rule::parse("B3/S23").is_ok());
        assert!(Rule::new(0x200, 0).is_err());
    }

    #[test]
    fn rule_notation_aliases_and_display() {
        let conway = Rule::parse("b3/s23").unwrap();
        assert_eq!(conway.notation(), "B3/S23");
        assert_eq!(conway.to_string(), "B3/S23");
        assert_eq!(conway.birth(), 0x08);
        assert_eq!(conway.survival(), 0x0c);
        assert_eq!(conway, Rule::default());
        assert_eq!(Rule::parse("life").unwrap(), conway);
        assert_eq!(Rule::parse("conway").unwrap(), conway);
        assert_eq!(Rule::parse("highlife").unwrap().notation(), "B36/S23");
        assert_eq!(Rule::parse("seeds").unwrap().notation(), "B2/S");
        assert_eq!(Rule::parse("day-night").unwrap().notation(), "B3678/S34678");
    }

    #[test]
    fn boundary_names_and_aliases() {
        assert_eq!(Boundary::default(), Boundary::Wrap);
        assert_eq!(Boundary::parse("WRAP").unwrap(), Boundary::Wrap);
        assert_eq!(Boundary::parse("toroidal").unwrap(), Boundary::Wrap);
        assert_eq!(Boundary::parse("fixed").unwrap(), Boundary::Fixed);
        assert_eq!(Boundary::parse("dead").unwrap(), Boundary::Fixed);
        assert_eq!(Boundary::parse("reflect").unwrap(), Boundary::Reflect);
        assert_eq!(Boundary::parse("mirror").unwrap(), Boundary::Reflect);
        assert!(Boundary::parse("open").is_err());
        assert_eq!(Boundary::Reflect.name(), "reflect");
    }

    #[test]
    fn maximum_grid_can_be_allocated_and_edited() {
        let mut g = Grid::new(2048, 2048).unwrap();
        g.set(0, 0, true).unwrap();
        g.set(2047, 2047, true).unwrap();
        assert_eq!(g.population(), 2);
    }
}
