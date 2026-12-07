use std::fs;
use std::path::PathBuf;
use tesseragrid_hurd::rle::Pattern;
use tesseragrid_hurd::{Boundary, Grid, Rule};

const MAX_STEPS: u64 = 100_000;
const DEFAULT_SIZE: usize = 64;
const DEFAULT_DENSITY: u8 = 30;

const HELP: &str = "\
tesseragrid-hurd - headless TesseraGrid simulation

Usage: tesseragrid-hurd [STEPS] [OPTIONS]

Options:
  --steps N        Generations to simulate (default 10, max 100000)
  --width W        Grid width in cells (default 64)
  --height H       Grid height in cells (default 64)
  --rule R         Birth/survival rule, e.g. B3/S23, life, seeds
  --boundary MODE  wrap (default), fixed or reflect
  --seed N         Fill from a deterministic seed instead of the glider
  --density P      Live-cell percentage for --seed (default 30)
  --rle PATH       Import a two-state RLE pattern
  --export PATH    Write the final state as RLE
  --print          Print the final grid (# alive, . dead)
  -h, --help       Show this help
  -V, --version    Show the version
";

#[derive(Debug, Clone, PartialEq, Eq)]
struct Config {
    steps: u64,
    width: usize,
    height: usize,
    width_explicit: bool,
    height_explicit: bool,
    rule: Rule,
    rule_explicit: bool,
    boundary: Boundary,
    seed: Option<u64>,
    density: u8,
    density_explicit: bool,
    rle: Option<PathBuf>,
    export: Option<PathBuf>,
    print: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            steps: 10,
            width: DEFAULT_SIZE,
            height: DEFAULT_SIZE,
            width_explicit: false,
            height_explicit: false,
            rule: Rule::default(),
            rule_explicit: false,
            boundary: Boundary::default(),
            seed: None,
            density: DEFAULT_DENSITY,
            density_explicit: false,
            rle: None,
            export: None,
            print: false,
        }
    }
}

enum Parsed {
    Run(Config),
    Help,
    Version,
}

fn parse_args<I: Iterator<Item = String>>(args: I) -> Result<Parsed, String> {
    let mut cfg = Config::default();
    let mut args = args.peekable();
    let mut positional_seen = false;

    while let Some(arg) = args.next() {
        let (name, inline) = match arg.split_once('=') {
            Some((name, value)) => (name.to_owned(), Some(value.to_owned())),
            None => (arg, None),
        };
        let mut value = |option: &str| match inline.clone() {
            Some(value) => Ok(value),
            None => args
                .next()
                .ok_or_else(|| format!("{option} requires a value")),
        };
        match name.as_str() {
            "-h" | "--help" => return Ok(Parsed::Help),
            "-V" | "--version" => return Ok(Parsed::Version),
            "--print" => {
                if inline.is_some() {
                    return Err("--print takes no value".to_owned());
                }
                cfg.print = true;
            }
            "--steps" => {
                cfg.steps = value("--steps")?
                    .parse()
                    .map_err(|_| "invalid step count".to_owned())?;
                if cfg.steps > MAX_STEPS {
                    return Err(format!("step count exceeds {MAX_STEPS}"));
                }
            }
            "--width" => {
                cfg.width = value("--width")?
                    .parse()
                    .map_err(|_| "invalid grid width".to_owned())?;
                cfg.width_explicit = true;
            }
            "--height" => {
                cfg.height = value("--height")?
                    .parse()
                    .map_err(|_| "invalid grid height".to_owned())?;
                cfg.height_explicit = true;
            }
            "--rule" => {
                cfg.rule = Rule::parse(&value("--rule")?).map_err(str::to_owned)?;
                cfg.rule_explicit = true;
            }
            "--boundary" => {
                cfg.boundary = Boundary::parse(&value("--boundary")?).map_err(str::to_owned)?;
            }
            "--seed" => {
                cfg.seed = Some(
                    value("--seed")?
                        .parse()
                        .map_err(|_| "invalid seed".to_owned())?,
                );
            }
            "--density" => {
                cfg.density = value("--density")?
                    .parse()
                    .map_err(|_| "invalid density".to_owned())?;
                if cfg.density > 100 {
                    return Err("density must be 0..=100".to_owned());
                }
                cfg.density_explicit = true;
            }
            "--rle" => cfg.rle = Some(PathBuf::from(value("--rle")?)),
            "--export" => cfg.export = Some(PathBuf::from(value("--export")?)),
            other if !other.starts_with('-') => {
                if positional_seen {
                    return Err(format!("unexpected argument '{other}'"));
                }
                positional_seen = true;
                cfg.steps = other.parse().map_err(|_| "invalid step count".to_owned())?;
                if cfg.steps > MAX_STEPS {
                    return Err(format!("step count exceeds {MAX_STEPS}"));
                }
            }
            other => return Err(format!("unknown option '{other}' (try --help)")),
        }
    }

    if cfg.rle.is_some() && cfg.seed.is_some() {
        return Err("cannot combine --rle with --seed".to_owned());
    }
    if cfg.rle.is_some() && (cfg.width_explicit || cfg.height_explicit) {
        return Err("cannot combine --rle with --width or --height".to_owned());
    }
    if cfg.density_explicit && cfg.seed.is_none() {
        return Err("cannot use --density without --seed".to_owned());
    }
    Ok(Parsed::Run(cfg))
}

fn simulate(cfg: &Config) -> Result<(Grid, Rule), String> {
    let (mut grid, rule) = if let Some(path) = &cfg.rle {
        let text = fs::read_to_string(path)
            .map_err(|err| format!("cannot read {}: {err}", path.display()))?;
        let pattern = Pattern::parse(&text).map_err(str::to_owned)?;
        let rule = if cfg.rule_explicit {
            cfg.rule
        } else {
            pattern.rule.unwrap_or(cfg.rule)
        };
        (pattern.to_grid().map_err(str::to_owned)?, rule)
    } else {
        let mut grid = Grid::new(cfg.width, cfg.height).map_err(str::to_owned)?;
        if let Some(seed) = cfg.seed {
            grid.fill_random(seed, cfg.density).map_err(str::to_owned)?;
        } else {
            if cfg.width < 4 || cfg.height < 4 {
                return Err("grid must be at least 4x4 for the built-in glider".to_owned());
            }
            for (x, y) in [(2, 1), (3, 2), (1, 3), (2, 3), (3, 3)] {
                grid.set(x, y, true).map_err(str::to_owned)?;
            }
        }
        (grid, cfg.rule)
    };

    for _ in 0..cfg.steps {
        grid.step(rule, cfg.boundary);
    }
    Ok((grid, rule))
}

fn run(cfg: &Config) -> Result<(), String> {
    let (grid, rule) = simulate(cfg)?;
    println!(
        "generation={} population={}",
        grid.generation,
        grid.population()
    );
    if cfg.print {
        for y in 0..grid.height() {
            let mut line = String::with_capacity(grid.width());
            for x in 0..grid.width() {
                line.push(if grid.alive(x, y) { '#' } else { '.' });
            }
            println!("{line}");
        }
    }
    if let Some(path) = &cfg.export {
        let encoded = Pattern::from_grid(&grid).to_rle(rule);
        fs::write(path, encoded)
            .map_err(|err| format!("cannot write {}: {err}", path.display()))?;
        println!("wrote {}", path.display());
    }
    Ok(())
}

fn main() {
    let parsed = match parse_args(std::env::args().skip(1)) {
        Ok(parsed) => parsed,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(2);
        }
    };
    let result = match parsed {
        Parsed::Help => {
            print!("{HELP}");
            Ok(())
        }
        Parsed::Version => {
            println!("tesseragrid-hurd {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Parsed::Run(cfg) => run(&cfg),
    };
    if let Err(err) = result {
        eprintln!("{err}");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Parsed, String> {
        parse_args(args.iter().map(|arg| (*arg).to_owned()))
    }

    fn config(args: &[&str]) -> Config {
        match parse(args).unwrap() {
            Parsed::Run(cfg) => cfg,
            _ => panic!("expected a runnable configuration"),
        }
    }

    #[test]
    fn defaults_match_the_legacy_cli() {
        let cfg = config(&[]);
        assert_eq!(cfg.steps, 10);
        assert_eq!((cfg.width, cfg.height), (64, 64));
        assert_eq!(cfg.boundary, Boundary::Wrap);
        assert_eq!(cfg.rule.notation(), "B3/S23");
        let (grid, _) = simulate(&cfg).unwrap();
        assert_eq!(grid.generation, 10);
        assert_eq!(grid.population(), 5);
    }

    #[test]
    fn parses_all_options_with_spaces_and_equals() {
        let cfg = config(&[
            "--steps=5",
            "--width",
            "16",
            "--height=12",
            "--rule",
            "highlife",
            "--boundary=fixed",
            "--seed=7",
            "--density",
            "25",
            "--export",
            "out.rle",
            "--print",
        ]);
        assert_eq!(cfg.steps, 5);
        assert_eq!((cfg.width, cfg.height), (16, 12));
        assert_eq!(cfg.rule.notation(), "B36/S23");
        assert_eq!(cfg.boundary, Boundary::Fixed);
        assert_eq!(cfg.seed, Some(7));
        assert_eq!(cfg.density, 25);
        assert_eq!(cfg.export.as_deref(), Some(std::path::Path::new("out.rle")));
        assert!(cfg.print);
    }

    #[test]
    fn seeded_simulation_is_reproducible() {
        let cfg = config(&[
            "--width", "24", "--height", "24", "--seed", "99", "--steps", "0",
        ]);
        let (first, _) = simulate(&cfg).unwrap();
        let (second, _) = simulate(&cfg).unwrap();
        assert_eq!(first.population(), second.population());
        assert!(first.population() > 0);
    }

    #[test]
    fn accepts_rle_without_layout_options() {
        let cfg = config(&["--rle", "pattern.rle", "--steps", "3"]);
        assert_eq!(
            cfg.rle.as_deref(),
            Some(std::path::Path::new("pattern.rle"))
        );
        assert_eq!(cfg.steps, 3);
    }

    #[test]
    fn rejects_invalid_configurations() {
        assert!(parse(&["--steps", "100001"]).is_err());
        assert!(parse(&["--steps", "many"]).is_err());
        assert!(parse(&["--steps"]).is_err());
        assert!(parse(&["--width", "0"]).is_ok());
        assert!(parse(&["--rule", "B9/S23"]).is_err());
        assert!(parse(&["--boundary", "open"]).is_err());
        assert!(parse(&["--density", "30"]).is_err());
        assert!(parse(&["--seed", "1", "--density", "101"]).is_err());
        assert!(parse(&["--rle", "a.rle", "--seed", "1"]).is_err());
        assert!(parse(&["--rle", "a.rle", "--width", "8"]).is_err());
        assert!(parse(&["--print=yes"]).is_err());
        assert!(parse(&["--unknown"]).is_err());
    }

    #[test]
    fn rejects_tiny_grids_for_the_built_in_glider() {
        let cfg = config(&["--width", "3", "--height", "3"]);
        assert_eq!(
            simulate(&cfg).err().as_deref(),
            Some("grid must be at least 4x4 for the built-in glider")
        );
        let cfg = config(&["--width", "0", "--height", "4"]);
        assert_eq!(simulate(&cfg).err().as_deref(), Some("grid exceeds limits"));
    }

    #[test]
    fn accepts_legacy_positional_steps() {
        assert_eq!(config(&["10"]).steps, 10);
        assert_eq!(config(&["--steps", "3", "20"]).steps, 20);
        assert!(parse(&["10", "20"]).is_err());
        assert!(parse(&["lots"]).is_err());
    }

    #[test]
    fn help_and_version_are_recognised() {
        assert!(matches!(parse(&["--help"]), Ok(Parsed::Help)));
        assert!(matches!(parse(&["-h"]), Ok(Parsed::Help)));
        assert!(matches!(parse(&["--version"]), Ok(Parsed::Version)));
        assert!(matches!(parse(&["-V"]), Ok(Parsed::Version)));
    }
}
