//! Two-state RLE import and export, compatible with the Golly/LifeWiki subset
//! that TesseraGrid 6.5.1 reads and writes.
//!
//! Supported documents may contain `#` comments, an `x = …, y = …, rule = …`
//! header and the usual `b`, `.`, `o`, `$` and `!` body tokens with run counts.
//! Multi-state tokens (`A`..`X`) are rejected; a bounded-grid suffix (`:T…`) is
//! ignored because this parser enforces its own dimension and cell limits.

use crate::{Grid, Rule, MAX_CELLS};

/// Largest run length accepted for a single token.
pub const MAX_RUN: usize = 1_000_000;

/// A parsed, validated RLE pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    pub width: usize,
    pub height: usize,
    pub rule: Option<Rule>,
    /// Live cells in row-major order, all inside `width` × `height`.
    pub cells: Vec<(usize, usize)>,
}

impl Pattern {
    /// Parse a portable RLE document.
    ///
    /// The header is optional; without one the dimensions are derived from the
    /// live cells. Documents that expand past [`MAX_CELLS`] or that contain
    /// unknown tokens are rejected instead of being silently truncated.
    pub fn parse(source: &str) -> Result<Self, &'static str> {
        let mut width: Option<usize> = None;
        let mut height: Option<usize> = None;
        let mut rule: Option<Rule> = None;
        let mut header_seen = false;
        let mut body = String::new();

        for line in source.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if (line.starts_with('x') || line.starts_with('X')) && line.contains('=') {
                if header_seen {
                    return Err("duplicate RLE header");
                }
                header_seen = true;
                let mut remaining: Option<&str> = Some(line);
                while let Some(text) = remaining {
                    let (field, rest) = match text.split_once(',') {
                        Some((field, rest)) => (field, Some(rest)),
                        None => (text, None),
                    };
                    let (key, value) = field.split_once('=').ok_or("malformed RLE header field")?;
                    let value = value.trim();
                    match key.trim().to_ascii_lowercase().as_str() {
                        "x" => width = Some(value.parse().map_err(|_| "invalid RLE width")?),
                        "y" => height = Some(value.parse().map_err(|_| "invalid RLE height")?),
                        "rule" => {
                            // A bounded-grid suffix (`:T100,100`) contains
                            // commas, so the rule consumes the rest of the line.
                            let full = match rest {
                                Some(rest) => format!("{value},{rest}"),
                                None => value.to_owned(),
                            };
                            let notation = full.split(':').next().unwrap_or("").trim();
                            if notation.is_empty() {
                                return Err("empty RLE rule");
                            }
                            rule = Some(Rule::parse(notation)?);
                            remaining = None;
                            continue;
                        }
                        _ => return Err("unknown RLE header field"),
                    }
                    remaining = rest;
                }
                continue;
            }
            body.push_str(line);
        }

        if header_seen && (width.is_none() || height.is_none()) {
            return Err("RLE header requires both x and y");
        }
        let declared = match (width, height) {
            (Some(w), Some(h)) => {
                if w.checked_mul(h).is_none_or(|n| n > MAX_CELLS) {
                    return Err("RLE dimensions exceed the grid limit");
                }
                Some((w, h))
            }
            _ => None,
        };

        let mut cells = Vec::new();
        let mut x = 0usize;
        let mut y = 0usize;
        let mut count: Option<usize> = None;
        let mut finished = false;
        let bytes = body.as_bytes();

        for &byte in bytes {
            if finished {
                if !byte.is_ascii_whitespace() {
                    return Err("trailing data after RLE terminator");
                }
                continue;
            }
            match byte {
                b'0'..=b'9' => {
                    let digit = usize::from(byte - b'0');
                    count = Some(
                        count
                            .unwrap_or(0)
                            .checked_mul(10)
                            .and_then(|n| n.checked_add(digit))
                            .ok_or("RLE run length overflows")?,
                    );
                }
                b'b' | b'.' => {
                    let run = take_run(&mut count)?;
                    x = x.checked_add(run).ok_or("RLE column overflows")?;
                    if declared.is_some_and(|(declared_width, _)| x > declared_width) {
                        return Err("RLE body exceeds declared width");
                    }
                    if x > MAX_CELLS {
                        return Err("RLE column exceeds the grid limit");
                    }
                }
                b'o' => {
                    let run = take_run(&mut count)?;
                    if let Some((declared_width, _)) = declared {
                        if x.checked_add(run).is_none_or(|end| end > declared_width) {
                            return Err("RLE body exceeds declared width");
                        }
                    }
                    for _ in 0..run {
                        if cells.len() >= MAX_CELLS {
                            return Err("RLE exceeds the live-cell limit");
                        }
                        if declared.is_some_and(|(_, declared_height)| y >= declared_height) {
                            return Err("RLE body exceeds declared height");
                        }
                        cells.push((x, y));
                        x += 1;
                    }
                }
                b'$' => {
                    let run = take_run(&mut count)?;
                    y = y.checked_add(run).ok_or("RLE row overflows")?;
                    x = 0;
                    if declared.is_some_and(|(_, declared_height)| y > declared_height) {
                        return Err("RLE body exceeds declared height");
                    }
                    if y > MAX_CELLS {
                        return Err("RLE row exceeds the grid limit");
                    }
                }
                b'!' => {
                    if count.is_some() {
                        return Err("dangling RLE run count");
                    }
                    finished = true;
                }
                _ => return Err("invalid character in RLE body"),
            }
        }
        if count.is_some() {
            return Err("dangling RLE run count");
        }

        let (width, height) = if let Some(dimensions) = declared {
            dimensions
        } else {
            let mut max_x = 0usize;
            let mut max_y = 0usize;
            for &(cx, cy) in &cells {
                max_x = max_x.max(cx + 1);
                max_y = max_y.max(cy + 1);
            }
            if max_x.checked_mul(max_y).is_none_or(|n| n > MAX_CELLS) {
                return Err("RLE dimensions exceed the grid limit");
            }
            (max_x, max_y)
        };

        Ok(Self {
            width,
            height,
            rule,
            cells,
        })
    }

    /// Crop a grid to its live-cell bounding box.
    pub fn from_grid(grid: &Grid) -> Self {
        let mut cells = Vec::new();
        let mut max_x = 0usize;
        let mut max_y = 0usize;
        for y in 0..grid.height() {
            for x in 0..grid.width() {
                if grid.alive(x, y) {
                    cells.push((x, y));
                    max_x = max_x.max(x + 1);
                    max_y = max_y.max(y + 1);
                }
            }
        }
        Self {
            width: max_x,
            height: max_y,
            rule: None,
            cells,
        }
    }

    /// Materialise the pattern into a fresh grid.
    pub fn to_grid(&self) -> Result<Grid, &'static str> {
        if self.width == 0 || self.height == 0 {
            return Err("RLE pattern is empty");
        }
        let mut grid = Grid::new(self.width, self.height)?;
        for &(x, y) in &self.cells {
            grid.set(x, y, true)?;
        }
        Ok(grid)
    }

    /// Encode the pattern as portable RLE with `rule` in the header.
    ///
    /// Output matches the inherited exporter: patterns are cropped to their
    /// bounding box, empty patterns become `x = 0, y = 0`, and body lines wrap
    /// at 70 characters.
    pub fn to_rle(&self, rule: Rule) -> String {
        let mut header = format!("x = {}, y = {}, rule = {}\n", self.width, self.height, rule);
        let mut tokens: Vec<String> = Vec::new();
        let mut pending_empty_rows = 0usize;

        let area = self
            .width
            .checked_mul(self.height)
            .filter(|&n| n <= MAX_CELLS)
            .unwrap_or(0);
        if area == 0 {
            return format!("x = 0, y = 0, rule = {rule}\n!");
        }
        let mut live = vec![false; area];
        for &(x, y) in &self.cells {
            if x < self.width && y < self.height {
                live[y * self.width + x] = true;
            }
        }

        for y in 0..self.height {
            let mut runs: Vec<(bool, usize)> = Vec::new();
            for x in 0..self.width {
                let alive = live.get(y * self.width + x).copied().unwrap_or(false);
                match runs.last_mut() {
                    Some((last, count)) if *last == alive => *count += 1,
                    _ => runs.push((alive, 1)),
                }
            }
            while matches!(runs.last(), Some((false, _))) {
                runs.pop();
            }
            if runs.is_empty() {
                pending_empty_rows += 1;
                continue;
            }
            if pending_empty_rows > 0 {
                tokens.push(if pending_empty_rows == 1 {
                    "$".to_owned()
                } else {
                    format!("{pending_empty_rows}$")
                });
                pending_empty_rows = 0;
            }
            for (alive, count) in runs {
                let symbol = if alive { "o" } else { "b" };
                tokens.push(if count > 1 {
                    format!("{count}{symbol}")
                } else {
                    symbol.to_owned()
                });
            }
            tokens.push("$".to_owned());
        }
        if tokens.last().is_some_and(|token| token == "$") {
            tokens.pop();
        }

        let mut line_len = 0usize;
        for token in tokens {
            if line_len + token.len() > 70 {
                header.push('\n');
                line_len = 0;
            }
            header.push_str(&token);
            line_len += token.len();
        }
        header.push('!');
        header
    }
}

fn take_run(count: &mut Option<usize>) -> Result<usize, &'static str> {
    let run = count.take().unwrap_or(1);
    if run == 0 {
        return Err("RLE run length must be positive");
    }
    if run > MAX_RUN {
        return Err("RLE run length exceeds the limit");
    }
    Ok(run)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glider_source() -> &'static str {
        "#N Glider\nx = 3, y = 3, rule = B3/S23\nbo$2bo$3o!"
    }

    #[test]
    fn parses_glider_fixture() {
        let pattern = Pattern::parse(glider_source()).unwrap();
        assert_eq!((pattern.width, pattern.height), (3, 3));
        assert_eq!(pattern.rule, Some(Rule::parse("B3/S23").unwrap()));
        assert_eq!(pattern.cells, vec![(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)]);
    }

    #[test]
    fn parses_rows_dead_runs_and_open_terminator() {
        let pattern = Pattern::parse("x = 4, y = 4\n2$2.o$b2o").unwrap();
        assert_eq!((pattern.width, pattern.height), (4, 4));
        assert_eq!(pattern.cells, vec![(2, 2), (1, 3), (2, 3)]);
    }

    #[test]
    fn derives_bounds_without_header() {
        let pattern = Pattern::parse("bo$2bo$3o!").unwrap();
        assert_eq!((pattern.width, pattern.height), (3, 3));
        assert_eq!(pattern.cells.len(), 5);
    }

    #[test]
    fn accepts_bounded_grid_rule_suffix() {
        let pattern = Pattern::parse("x = 3, y = 3, rule = B3/S23:T100,100\nbo$2bo$3o!").unwrap();
        assert_eq!(pattern.rule, Some(Rule::parse("B3/S23").unwrap()));
    }

    #[test]
    fn glider_round_trips_like_the_inherited_exporter() {
        let mut grid = Grid::new(3, 3).unwrap();
        for (x, y) in [(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)] {
            grid.set(x, y, true).unwrap();
        }
        let encoded = Pattern::from_grid(&grid).to_rle(Rule::parse("B3/S23").unwrap());
        assert_eq!(encoded, "x = 3, y = 3, rule = B3/S23\nbo$2bo$3o!");
        let reparsed = Pattern::parse(&encoded).unwrap();
        assert_eq!(reparsed.cells, Pattern::from_grid(&grid).cells);
    }

    #[test]
    fn empty_grid_matches_inherited_encoding() {
        let grid = Grid::new(5, 5).unwrap();
        let pattern = Pattern::from_grid(&grid);
        assert_eq!((pattern.width, pattern.height), (0, 0));
        assert_eq!(
            pattern.to_rle(Rule::parse("B3/S23").unwrap()),
            "x = 0, y = 0, rule = B3/S23\n!"
        );
        assert_eq!(pattern.to_grid().err(), Some("RLE pattern is empty"));
    }

    #[test]
    fn rejects_malformed_documents() {
        assert_eq!(
            Pattern::parse("x = 3, y = 3\nbo$2bo$9o!").unwrap_err(),
            "RLE body exceeds declared width"
        );
        assert_eq!(
            Pattern::parse("x = 3, y = 2\no$o$o$o!").unwrap_err(),
            "RLE body exceeds declared height"
        );
        assert_eq!(
            Pattern::parse("x = 3, y = 3\nbo$2bo$3q!").unwrap_err(),
            "invalid character in RLE body"
        );
        assert_eq!(
            Pattern::parse("x = 3, y = 3, rule = B9/S23\no!").unwrap_err(),
            "invalid neighbor count"
        );
        assert_eq!(
            Pattern::parse("x = 3\nbo!").unwrap_err(),
            "RLE header requires both x and y"
        );
        assert_eq!(
            Pattern::parse("x = 3, y = 3, nope = 1\no!").unwrap_err(),
            "unknown RLE header field"
        );
        assert_eq!(
            Pattern::parse("0o!").unwrap_err(),
            "RLE run length must be positive"
        );
        assert_eq!(Pattern::parse("2!").unwrap_err(), "dangling RLE run count");
        assert_eq!(
            Pattern::parse("o!extra").unwrap_err(),
            "trailing data after RLE terminator"
        );
        assert_eq!(
            Pattern::parse("x = 65536, y = 65536\no!").unwrap_err(),
            "RLE dimensions exceed the grid limit"
        );
    }

    #[test]
    fn rejects_multi_state_tokens() {
        assert_eq!(
            Pattern::parse("x = 2, y = 1\nA!").unwrap_err(),
            "invalid character in RLE body"
        );
    }

    #[test]
    fn wrapped_lines_are_accepted() {
        let source = "x = 20, y = 3\n10o10b$\n10b10o$\n5o10b5o!";
        let pattern = Pattern::parse(source).unwrap();
        assert_eq!(pattern.cells.len(), 30);
    }
}
