//! Run-length encoded (RLE) pattern import and export.
//!
//! Supports the standard 2-state format (`b`, `o`, `.`) used by Golly and
//! LifeWiki as well as the multi-state extension (`A`..`X` for states 1..=24).

use crate::core::Grid;
use crate::sim::MAX_GRID_SIDE;

/// Largest number of live cells a single *portable* document may decode to.
///
/// RLE is extremely compact — `2000000000o!` is a valid 13-byte document that
/// names two billion cells — so the parser must bound expansion. 8 Mi cells is
/// 96 MiB of `RlePattern` entries and far beyond any hand-drawn pattern.
pub const MAX_CELLS: usize = 8 * 1024 * 1024;

/// Largest number of live cells an *exact-state* document may decode to: one
/// full maximum-size grid. Exact-state RLE is written by the engine (never
/// pasted by a user), so it must be able to round-trip every supported grid,
/// including the densest `MAX_GRID_SIDE × MAX_GRID_SIDE` population.
pub const MAX_GRID_CELLS: usize = MAX_GRID_SIDE * MAX_GRID_SIDE;

/// Largest run length accepted for a single token.
///
/// Longer runs almost always mean a malformed or hostile document; clamping
/// keeps the per-token work bounded as well.
pub const MAX_RUN: u32 = 1_000_000;

/// A parsed RLE pattern.
#[derive(Debug, Default, Clone)]
pub struct RlePattern {
    /// `(x, y, state)` for every live cell.
    pub cells: Vec<(i32, i32, u8)>,
    pub width: usize,
    pub height: usize,
    pub rule: Option<String>,
    /// `true` when the document asked for more cells than [`MAX_CELLS`] and was
    /// truncated, so callers can warn instead of silently dropping content.
    pub truncated: bool,
    /// Advisory diagnostics for content that was ignored or looked malformed.
    ///
    /// The parser stays permissive so existing imports keep working, but
    /// callers can surface these instead of silently accepting anything.
    pub warnings: Vec<String>,
}

impl RlePattern {
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }
}

/// Parse an RLE document. Comments (`#`) and the `x = …, y = …, rule = …` header
/// are optional; whitespace inside the body is ignored.
pub fn parse(source: &str) -> RlePattern {
    parse_with_limit(source, MAX_CELLS)
}

/// Parse an RLE document with an explicit cell-expansion cap.
fn parse_with_limit(source: &str, max_cells: usize) -> RlePattern {
    let mut width = None;
    let mut height = None;
    let mut rule = None;
    let mut body = String::new();
    let mut warnings = Vec::new();
    let mut warn = |message: String| {
        if warnings.len() < 8 {
            warnings.push(message);
        }
    };

    for line in source.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if (line.starts_with('x') || line.starts_with('X')) && line.contains('=') {
            for field in line.split(',') {
                let Some((key, value)) = field.split_once('=') else {
                    warn(format!("ignoring malformed header field '{field}'"));
                    continue;
                };
                let value = value.trim();
                match key.trim().to_ascii_lowercase().as_str() {
                    "x" => match value.parse() {
                        Ok(parsed) => width = Some(parsed),
                        Err(_) => warn(format!("ignoring unparseable x header '{value}'")),
                    },
                    "y" => match value.parse() {
                        Ok(parsed) => height = Some(parsed),
                        Err(_) => warn(format!("ignoring unparseable y header '{value}'")),
                    },
                    "rule" if !value.is_empty() => rule = Some(value.to_owned()),
                    "rule" => warn("ignoring empty rule header".to_owned()),
                    other => warn(format!("ignoring unknown header field '{other}'")),
                }
            }
            continue;
        }
        body.push_str(line);
    }

    let mut cells = Vec::new();
    let mut x = 0i32;
    let mut y = 0i32;
    let mut count = 0u32;
    let mut has_count = false;
    let mut truncated = false;
    let mut ignored_tokens = 0usize;

    'document: for ch in body.chars() {
        match ch {
            '0'..='9' => {
                count = count
                    .saturating_mul(10)
                    .saturating_add(ch as u32 - '0' as u32);
                has_count = true;
            }
            'b' | '.' => {
                let run = take_count(&mut count, &mut has_count);
                if run > MAX_RUN {
                    truncated = true;
                    break 'document;
                }
                x = x.saturating_add(run as i32);
            }
            'o' | 'A'..='X' => {
                let run = take_count(&mut count, &mut has_count);
                if run > MAX_RUN {
                    truncated = true;
                    break 'document;
                }
                let state = if ch == 'o' { 1 } else { ch as u8 - b'A' + 1 };
                for _ in 0..run {
                    if cells.len() >= max_cells {
                        truncated = true;
                        break 'document;
                    }
                    cells.push((x, y, state));
                    x = x.saturating_add(1);
                }
            }
            '$' => {
                let run = take_count(&mut count, &mut has_count);
                if run > MAX_RUN {
                    truncated = true;
                    break 'document;
                }
                y = y.saturating_add(run as i32);
                x = 0;
            }
            '!' => break,
            _ => {
                ignored_tokens += 1;
                count = 0;
                has_count = false;
            }
        }
    }
    if ignored_tokens > 0 {
        warn(format!(
            "ignored {ignored_tokens} unknown character{} in the pattern body",
            if ignored_tokens == 1 { "" } else { "s" }
        ));
    }

    let computed_w = cells
        .iter()
        .map(|&(x, _, _)| x.saturating_add(1))
        .max()
        .unwrap_or(0) as usize;
    let computed_h = cells
        .iter()
        .map(|&(_, y, _)| y.saturating_add(1))
        .max()
        .unwrap_or(0) as usize;
    if let Some(declared) = width {
        if declared < computed_w {
            warn(format!(
                "declared width {declared} is smaller than the {computed_w} columns the body uses"
            ));
        }
    }
    if let Some(declared) = height {
        if declared < computed_h {
            warn(format!(
                "declared height {declared} is smaller than the {computed_h} rows the body uses"
            ));
        }
    }

    RlePattern {
        cells,
        width: width.unwrap_or(computed_w),
        height: height.unwrap_or(computed_h),
        rule,
        truncated,
        warnings,
    }
}

/// Parse an *exact-state* RLE document and reject anything that is not a clean,
/// complete encoding of the declared grid.
///
/// Portable imports stay permissive so existing LifeWiki/Golly files keep
/// loading; experiment and pattern-library restore must be strict instead. Any
/// truncation, parser warning, header/dimension mismatch, out-of-grid cell or
/// out-of-range state is an error rather than a silently altered grid.
pub fn parse_exact(
    source: &str,
    width: usize,
    height: usize,
    max_state: u8,
) -> Result<RlePattern, String> {
    let pattern = parse_with_limit(source, MAX_GRID_CELLS);
    if pattern.truncated {
        return Err(format!(
            "RLE is truncated or exceeds the {MAX_GRID_CELLS}-cell exact-state limit"
        ));
    }
    if !pattern.warnings.is_empty() {
        return Err(format!(
            "invalid exact-state RLE: {}",
            pattern.warnings.join("; ")
        ));
    }
    if pattern.width != width || pattern.height != height {
        return Err(format!(
            "RLE declares {}x{} but the grid is {width}x{height}",
            pattern.width, pattern.height
        ));
    }
    for &(x, y, state) in &pattern.cells {
        if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
            return Err(format!(
                "RLE cell at ({x}, {y}) is outside the {width}x{height} grid"
            ));
        }
        if state > max_state {
            return Err(format!(
                "RLE cell state {state} exceeds the {max_state}-state automaton"
            ));
        }
    }
    Ok(pattern)
}

/// Consume the pending run length.
///
/// Returns the raw count so callers can reject a run longer than [`MAX_RUN`].
/// A previous version cast it straight to `i32`, so a large count either
/// exploded the cell list or (past `i32::MAX`) wrapped negative.
fn take_count(count: &mut u32, has_count: &mut bool) -> u32 {
    let n = if *has_count { *count } else { 1 };
    *count = 0;
    *has_count = false;
    n.max(1)
}

/// Encode the grid as *portable* RLE using `rule` in the header.
///
/// The pattern is cropped to the occupied bounding box, matching the Golly /
/// LifeWiki convention where `x`/`y` describe the pattern rather than its
/// placement. Empty grids encode as `x = 0, y = 0`.
pub fn encode(grid: &Grid, rule: &str) -> String {
    match bounds(grid) {
        Some((x0, y0, x1, y1)) => encode_region(grid, rule, x0, y0, x1 - x0 + 1, y1 - y0 + 1),
        None => format!("x = 0, y = 0, rule = {rule}\n!"),
    }
}

/// Encode the grid as *exact-state* RLE using `rule` in the header.
///
/// Unlike [`encode`], every cell keeps its absolute grid coordinate: the
/// document spans the full grid (including empty margins), so decoding the
/// cells back into a grid of the declared dimensions reproduces the original
/// state cell-for-cell without losing the spatial offset.
pub fn encode_exact(grid: &Grid, rule: &str) -> String {
    encode_region(grid, rule, 0, 0, grid.width, grid.height)
}

fn encode_region(
    grid: &Grid,
    rule: &str,
    x0: usize,
    y0: usize,
    width: usize,
    height: usize,
) -> String {
    let (x1, y1) = (x0 + width, y0 + height);
    let mut tokens: Vec<String> = Vec::new();
    let mut pending_empty_rows = 0usize;

    for y in y0..y1 {
        let mut runs: Vec<(u8, u32)> = Vec::new();
        for x in x0..x1 {
            let state = grid.get(y, x);
            match runs.last_mut() {
                Some((last_state, count)) if *last_state == state => *count += 1,
                _ => runs.push((state, 1)),
            }
        }
        while matches!(runs.last(), Some((0, _))) {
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
        for (state, count) in runs {
            let ch = state_char(state);
            tokens.push(if count > 1 {
                format!("{count}{ch}")
            } else {
                ch.to_string()
            });
        }
        tokens.push("$".to_owned());
    }

    // Trailing empty rows carry no cells and every encoded cell already has an
    // absolute coordinate, so dropping them never moves a pattern.
    if tokens.last().is_some_and(|token| token == "$") {
        tokens.pop();
    }

    let mut out = format!("x = {width}, y = {height}, rule = {rule}\n");
    let mut line_len = 0usize;
    for token in tokens {
        if line_len + token.len() > 70 {
            out.push('\n');
            line_len = 0;
        }
        out.push_str(&token);
        line_len += token.len();
    }
    out.push('!');
    out
}

fn bounds(grid: &Grid) -> Option<(usize, usize, usize, usize)> {
    let mut found = false;
    let (mut x0, mut y0, mut x1, mut y1) = (grid.width, grid.height, 0, 0);
    for y in 0..grid.height {
        for x in 0..grid.width {
            if grid.get(y, x) != 0 {
                found = true;
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    found.then_some((x0, y0, x1, y1))
}

fn state_char(state: u8) -> char {
    match state {
        0 => 'b',
        1 => 'o',
        2..=24 => (b'A' + (state - 1)) as char,
        _ => 'X',
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_header_counts_and_rule() {
        let pattern = parse("#N Glider\nx = 3, y = 3, rule = B3/S23\nbo$2bo$3o!");
        assert_eq!(pattern.width, 3);
        assert_eq!(pattern.height, 3);
        assert_eq!(pattern.rule.as_deref(), Some("B3/S23"));
        assert_eq!(
            pattern.cells,
            vec![(1, 0, 1), (2, 1, 1), (0, 2, 1), (1, 2, 1), (2, 2, 1)]
        );
    }

    #[test]
    fn parses_row_runs_and_multistate() {
        let pattern = parse("x = 4, y = 4, rule = B3/S23\n2$2.A$B2.!");
        assert_eq!(pattern.cells, vec![(2, 2, 1), (0, 3, 2)]);
    }

    #[test]
    fn encodes_glider_round_trip() {
        let mut grid = Grid::new(3, 3);
        for &(x, y, state) in &[(0, 0, 1), (1, 1, 1), (2, 2, 1), (1, 2, 1), (0, 2, 1)] {
            grid.set(y, x, state);
        }
        let encoded = encode(&grid, "B3/S23");
        assert!(encoded.starts_with("x = 3, y = 3, rule = B3/S23\n"));
        let parsed = parse(&encoded);
        assert_eq!(parsed.cells.len(), 5);
        assert_eq!(parsed.width, 3);
        assert_eq!(parsed.height, 3);
    }

    #[test]
    fn encodes_empty_grid() {
        let grid = Grid::new(5, 5);
        assert_eq!(encode(&grid, "B3/S23"), "x = 0, y = 0, rule = B3/S23\n!");
    }

    #[test]
    fn exact_encoding_preserves_absolute_coordinates() {
        let mut grid = Grid::new(8, 6);
        // An off-center block: rows 2-3, columns 3-4.
        for &(x, y) in &[(3, 2), (4, 2), (3, 3), (4, 3)] {
            grid.set(y, x, 1);
        }
        let encoded = encode_exact(&grid, "B3/S23");
        assert!(
            encoded.starts_with("x = 8, y = 6, rule = B3/S23\n"),
            "{encoded}"
        );
        let parsed = parse_exact(&encoded, 8, 6, 1).expect("exact parse");
        assert_eq!(parsed.width, 8);
        assert_eq!(parsed.height, 6);
        let mut cells = vec![0u8; 8 * 6];
        for &(x, y, state) in &parsed.cells {
            cells[y as usize * 8 + x as usize] = state;
        }
        assert_eq!(cells, grid.cells, "cell-for-cell equality");
    }

    #[test]
    fn exact_encoding_round_trips_an_empty_grid() {
        let grid = Grid::new(7, 4);
        let encoded = encode_exact(&grid, "B3/S23");
        assert!(encoded.starts_with("x = 7, y = 4"), "{encoded}");
        let parsed = parse_exact(&encoded, 7, 4, 1).expect("exact parse");
        assert!(parsed.cells.is_empty());
    }

    #[test]
    fn portable_encoding_still_crops_to_the_bounding_box() {
        let mut grid = Grid::new(8, 6);
        grid.set(2, 3, 1);
        let encoded = encode(&grid, "B3/S23");
        assert!(encoded.starts_with("x = 1, y = 1"), "{encoded}");
    }

    #[test]
    fn exact_parsing_rejects_truncated_documents() {
        let truncated = "x = 4, y = 4, rule = B3/S23\n2000000000o!";
        let err = parse_exact(truncated, 4, 4, 1).expect_err("truncation must fail");
        assert!(err.contains("truncated"), "{err}");
    }

    #[test]
    fn exact_parsing_rejects_header_dimension_mismatches() {
        let bad = "x = 3, y = 3, rule = B3/S23\nbo$2bo$3o!";
        let err = parse_exact(bad, 8, 6, 1).expect_err("dimension mismatch must fail");
        assert!(err.contains("declares 3x3"), "{err}");
    }

    #[test]
    fn exact_parsing_rejects_out_of_grid_cells() {
        // Declared 2x2 but the body spans three rows: the parser flags the
        // undersized declaration, and exact-state loading turns that into an
        // error instead of silently dropping the overflow.
        let bad = "x = 2, y = 2, rule = B3/S23\n3o$3o$3o!";
        let err = parse_exact(bad, 2, 2, 1).expect_err("out-of-grid cell must fail");
        assert!(err.contains("declared width"), "{err}");
    }

    #[test]
    fn exact_parsing_rejects_states_above_the_automaton_maximum() {
        let bad = "x = 1, y = 1, rule = B3/S23\nB!";
        let err = parse_exact(bad, 1, 1, 1).expect_err("state range must fail");
        assert!(err.contains("state 2 exceeds"), "{err}");
    }

    #[test]
    fn exact_parsing_reports_parser_warnings_as_errors() {
        let bad = "x = 3, y = 3\nboZ$2bo$3o!";
        let err = parse_exact(bad, 3, 3, 1).expect_err("unknown character must fail");
        assert!(err.contains("unknown character"), "{err}");
    }

    #[test]
    fn huge_run_lengths_are_capped() {
        let pattern = parse("x = 1, y = 1, rule = B3/S23\n2000000000o!");
        assert!(
            pattern.cells.len() <= MAX_CELLS,
            "expanded to {} cells",
            pattern.cells.len()
        );
        assert!(pattern.truncated, "an oversized run must be reported");
    }

    #[test]
    fn run_lengths_that_would_wrap_negative_are_capped() {
        // A count beyond i32::MAX used to wrap to a negative run length.
        let pattern = parse("10000000000o!");
        assert!(pattern.truncated);
        assert!(pattern.cells.len() <= MAX_CELLS);
    }

    #[test]
    fn rows_longer_than_the_run_cap_are_truncated() {
        let pattern = parse("9999999999$o!");
        assert!(pattern.truncated);
    }

    #[test]
    fn saturated_coordinate_accumulation_does_not_overflow() {
        // Thousands of maximum-size dead runs push the x cursor to i32::MAX
        // via saturating addition. The computed extent must not add one past
        // that value and wrap; it used to panic in debug builds.
        let mut document = String::new();
        for _ in 0..2148 {
            document.push_str("1000000b");
        }
        document.push_str("o!");
        let pattern = parse(&document);
        assert!(!pattern.cells.is_empty());
        assert_eq!(pattern.cells[0].0, i32::MAX);
        assert_eq!(pattern.width, i32::MAX as usize, "extent is saturated");
    }

    #[test]
    fn many_legal_runs_still_cannot_exceed_the_cell_cap() {
        // Nine runs of MAX_RUN live cells each: legal individually, 9M in total.
        let run = format!("{MAX_RUN}o");
        let document = format!("{}{}", run.repeat(9), "!");
        let pattern = parse(&document);
        assert!(pattern.truncated);
        assert_eq!(pattern.cells.len(), MAX_CELLS);
    }

    #[test]
    fn normal_documents_are_not_marked_truncated() {
        let pattern = parse("x = 3, y = 3, rule = B3/S23\nbo$2bo$3o!");
        assert!(!pattern.truncated);
        assert_eq!(pattern.cells.len(), 5);
        assert!(pattern.warnings.is_empty(), "{:?}", pattern.warnings);
    }

    #[test]
    fn unknown_body_characters_are_reported_but_do_not_break_import() {
        let pattern = parse("x = 3, y = 3\nboZ$2bo$3o!");
        assert_eq!(pattern.cells.len(), 5, "valid cells still parse");
        assert_eq!(pattern.warnings.len(), 1);
        assert!(
            pattern.warnings[0].contains("unknown character"),
            "{:?}",
            pattern.warnings
        );
    }

    #[test]
    fn malformed_header_fields_are_reported() {
        let pattern = parse("x = nope, y = 3, frobnicate = 2\nbo$2bo$3o!");
        assert_eq!(pattern.width, 3, "x falls back to the computed width");
        assert!(
            pattern.warnings.iter().any(|w| w.contains("unparseable x")),
            "{:?}",
            pattern.warnings
        );
        assert!(
            pattern
                .warnings
                .iter()
                .any(|w| w.contains("unknown header field 'frobnicate'")),
            "{:?}",
            pattern.warnings
        );
    }

    #[test]
    fn declared_dimensions_smaller_than_the_body_are_reported() {
        let pattern = parse("x = 1, y = 3\n3o$2bo$3o!");
        assert!(
            pattern
                .warnings
                .iter()
                .any(|w| w.contains("declared width 1")),
            "{:?}",
            pattern.warnings
        );
        assert_eq!(pattern.cells.len(), 7);
    }
}
