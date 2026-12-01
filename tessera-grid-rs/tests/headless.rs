//! End-to-end checks for the headless CLI.

use std::path::{Path, PathBuf};
use std::process::Command;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tessera-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_tessera"))
}

#[test]
fn exports_png_gif_and_rle() {
    let dir = temp_dir("exports");
    let png = dir.join("out.png");
    let gif = dir.join("out.gif");
    let rle = dir.join("out.rle");

    let status = bin()
        .arg("--headless")
        .args(["--mode", "High Life", "--pattern", "Replicator"])
        .args(["--width", "40", "--height", "30", "--steps", "6"])
        .arg("--png")
        .arg(&png)
        .arg("--gif")
        .arg(&gif)
        .arg("--rle")
        .arg(&rle)
        .status()
        .expect("run tessera");

    assert!(status.success(), "headless run failed");
    assert!(size(&png) > 0, "PNG should not be empty");
    assert!(size(&gif) > 0, "GIF should not be empty");
    let encoded = std::fs::read_to_string(&rle).expect("read rle");
    assert!(encoded.starts_with("x = "), "RLE header missing: {encoded}");
    assert!(
        encoded.contains("rule = B36/S23"),
        "RLE should use the High Life rule: {encoded}"
    );

    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn custom_rule_and_stats_work() {
    let output = bin()
        .args(["--rule", "B36/S23", "--steps", "3", "--stats"])
        .output()
        .expect("run tessera");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("mode: Custom Rules"), "{stdout}");
    assert!(stdout.contains("rule: B36/S23"), "{stdout}");
    assert!(stdout.contains("generation: 3"), "{stdout}");
}

#[test]
fn rejects_unknown_mode() {
    let output = bin()
        .args(["--mode", "Not A Mode", "--stats"])
        .output()
        .expect("run tessera");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("unknown mode"), "{stderr}");
}

#[test]
fn lists_all_modes() {
    let output = bin().arg("--list-modes").output().expect("run tessera");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.lines().count(), 11);
    assert!(stdout.contains("Elementary 1D"));
    assert!(stdout.contains("Langton's Ant"));
    assert!(stdout.contains("Custom Rules"));
}

#[test]
fn gif_requires_recorded_frames() {
    let dir = temp_dir("gif");
    let gif = dir.join("out.gif");
    let output = bin().arg("--gif").arg(&gif).output().expect("run tessera");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("at least one recorded step"));
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn gif_stride_samples_a_bounded_number_of_frames() {
    let dir = temp_dir("gif-stride");
    let gif = dir.join("out.gif");
    let output = bin()
        .args(["--mode", "Conway's Game of Life", "--pattern", "Glider"])
        .args(["--width", "32", "--height", "32"])
        .args(["--steps", "10", "--gif-stride", "3", "--gif-fps", "10"])
        .arg("--gif")
        .arg(&gif)
        .output()
        .expect("run tessera");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    // Sampled generations: 3, 6, 9 and the final 10.
    assert!(stdout.contains("frames: 4"), "{stdout}");
    assert!(
        stdout.contains("gif stride: every 3 generations"),
        "{stdout}"
    );
    assert!(size(&gif) > 0, "GIF should not be empty");

    // The stride must not be usable without --gif or beyond --steps.
    let missing_gif = bin()
        .args(["--steps", "4", "--gif-stride", "2", "--stats"])
        .output()
        .expect("run tessera");
    assert!(!missing_gif.status.success());
    assert!(String::from_utf8_lossy(&missing_gif.stderr).contains("--gif-stride requires --gif"));

    let too_large = bin()
        .args(["--steps", "4", "--gif-stride", "5", "--gif"])
        .arg(dir.join("too.gif"))
        .output()
        .expect("run tessera");
    assert!(!too_large.status.success());
    assert!(String::from_utf8_lossy(&too_large.stderr).contains("cannot exceed --steps"));

    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn elementary_rules_run_headless() {
    let output = bin()
        .args(["--rule", "W110", "--width", "40", "--height", "20"])
        .args(["--steps", "19", "--analyze"])
        .output()
        .expect("run tessera");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("mode: Elementary 1D"), "{stdout}");
    assert!(stdout.contains("rule: W110"), "{stdout}");
    assert!(stdout.contains("entropy:"), "{stdout}");
}

#[test]
fn out_of_range_wolfram_rules_are_rejected() {
    let output = bin()
        .args(["--rule", "W300", "--stats"])
        .output()
        .expect("run tessera");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("out of range"), "{stderr}");
}

#[test]
fn analysis_csv_and_cycle_detection_work() {
    let dir = temp_dir("analysis");
    let csv = dir.join("metrics.csv");

    let output = bin()
        .args(["--pattern", "Blinker", "--steps", "6", "--analyze"])
        .arg("--analysis-csv")
        .arg(&csv)
        .output()
        .expect("run tessera");
    assert!(output.status.success());

    let text = std::fs::read_to_string(&csv).expect("read csv");
    assert!(
        text.starts_with("generation,population,density,entropy"),
        "{text}"
    );
    assert_eq!(
        text.lines().count(),
        8,
        "one header plus generations zero through six"
    );
    let rows: Vec<_> = text
        .lines()
        .map(|line| line.split(',').collect::<Vec<_>>())
        .collect();
    assert_eq!(rows[1][0], "0");
    assert_eq!(rows[1][1], "3");
    assert_eq!(rows[3][6], "2");
    assert_eq!(rows[3][7], "0");
    assert_eq!(rows[3][8], "detected");
    assert!(text.contains(&format!(
        "\"Blinker\",,{},active_cells",
        env!("CARGO_PKG_VERSION")
    )));
    assert!(rows.iter().all(|row| row.len() == rows[0].len()));

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("cycle: period 2"), "{stdout}");
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn divergence_reports_a_growth_rate() {
    let output = bin()
        .args(["--pattern", "Random Soup", "--steps", "0"])
        .args(["--divergence", "30", "--seed", "1"])
        .output()
        .expect("run tessera");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("# divergence:"), "{stdout}");
    assert!(stdout.contains("# log separation rate:"), "{stdout}");
    assert!(
        stdout.contains("0,1,"),
        "generation zero is included: {stdout}"
    );
}

#[test]
fn the_elementary_sweep_covers_every_rule() {
    let dir = temp_dir("sweep");
    let csv = dir.join("sweep.csv");

    let output = bin()
        .args(["--sweep-elementary", "--width", "64", "--height", "48"])
        .args(["--steps", "40", "--analysis-csv"])
        .arg(&csv)
        .output()
        .expect("run tessera");
    assert!(output.status.success());

    let text = std::fs::read_to_string(&csv).expect("read sweep");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 257, "header plus 256 rules");
    assert!(
        lines[0].starts_with("generation,population,"),
        "{}",
        lines[0]
    );
    assert!(lines[1].contains("\"W0\""), "rule 0 comes first");
    assert!(lines[256].contains("\"W255\""), "rule 255 comes last");

    // Rule 0 clears the grid and is a fixed point from the first generation.
    let rule_zero: Vec<&str> = lines[1].split(',').collect();
    assert_eq!(rule_zero[6], "1", "rule 0 reaches a period-1 cycle");
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn a_closed_stdout_does_not_panic() {
    use std::process::Stdio;

    let mut child = bin()
        .args(["--sweep-elementary", "--width", "96", "--height", "72"])
        .args(["--steps", "60"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn tessera");
    // Close the read end so the child's writes fail with EPIPE.
    drop(child.stdout.take());
    let output = child.wait_with_output().expect("wait for tessera");
    assert!(
        output.status.success(),
        "a closed pipe must not abort the CLI: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn replicates_report_mean_and_spread() {
    let dir = temp_dir("replicates");
    let csv = dir.join("replicates.csv");

    let output = bin()
        .args(["--replicates", "4", "--steps", "5", "--seed", "1"])
        .arg("--analysis-csv")
        .arg(&csv)
        .output()
        .expect("run tessera");
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("replicates: 4 (seeds 1..4)"), "{stdout}");
    assert!(stdout.contains("population: mean"), "{stdout}");
    assert!(stdout.contains("entropy:"), "{stdout}");

    let text = std::fs::read_to_string(&csv).expect("read csv");
    assert!(text.starts_with("generation,population,density,entropy,"));
    assert_eq!(text.lines().count(), 5, "header plus four replicates");
    for (index, line) in text.lines().skip(1).enumerate() {
        let fields: Vec<_> = line.split(',').collect();
        assert_eq!(fields[0], "5");
        assert_eq!(fields[15], (index + 1).to_string());
    }
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn replicates_without_steps_is_an_error() {
    let output = bin()
        .args(["--replicates", "2"])
        .output()
        .expect("run tessera");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("--steps"), "{stderr}");
}

#[test]
fn invalid_or_bypassed_options_are_errors_not_successful_partial_runs() {
    for args in [
        vec!["--replicates", "0", "--steps", "2"],
        vec!["--replicates", "10001", "--steps", "2"],
        vec!["--replicates", "1", "--steps", "2", "--png", "ignored.png"],
        vec!["--replicates", "1", "--steps", "2", "--pattern", "Unknown"],
        vec![
            "--replicates",
            "2",
            "--steps",
            "2",
            "--seed",
            "18446744073709551615",
        ],
        vec!["--sweep-elementary", "--steps", "0"],
        vec!["--sweep-elementary", "--steps", "2", "--seed", "1"],
        vec!["--sweep-elementary", "--steps", "2", "--replicates", "1"],
        vec!["--divergence", "0"],
        vec!["--width", "0"],
        vec!["--height", "4097"],
        vec!["--cell-size", "65"],
        vec!["--gif-fps", "0"],
        vec!["--mode", "Wireworld", "--rule", "W110"],
        vec!["--list-modes", "--steps", "2"],
        vec!["--png", "same", "--analysis-csv", "same"],
        vec!["--mode", "Langton's Ant", "--boundary", "fixed"],
    ] {
        let output = bin().args(&args).output().expect("run tessera");
        assert!(
            !output.status.success(),
            "accepted invalid options: {args:?}"
        );
        assert!(!output.stderr.is_empty(), "missing diagnostic for {args:?}");
    }
}

#[test]
fn divergence_honors_patterns_and_uses_the_initial_not_final_state() {
    let damage = |pattern: &str, steps: &str| {
        let output = bin()
            .args([
                "--pattern",
                pattern,
                "--width",
                "20",
                "--height",
                "20",
                "--steps",
                steps,
                "--divergence",
                "4",
            ])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        stdout[stdout.find("# divergence:").unwrap()..].to_owned()
    };
    let empty = damage("Empty", "0");
    assert!(empty.contains("\n1,0,0.000000000,"));
    let blinker = damage("Blinker", "0");
    assert_ne!(empty, blinker);
    assert_eq!(blinker, damage("Blinker", "3"));
}

#[test]
fn elementary_damage_and_metrics_use_only_the_active_row() {
    let output = bin()
        .args([
            "--rule",
            "W204",
            "--width",
            "8",
            "--height",
            "8",
            "--steps",
            "3",
            "--analyze",
            "--divergence",
            "4",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("population: 1"), "{stdout}");
    assert!(stdout.contains("bounds: 1x1"), "{stdout}");
    assert!(
        stdout.contains("cycle: period 1 (first retained occurrence at generation 0)"),
        "{stdout}"
    );
    for generation in 0..=4 {
        assert!(
            stdout.contains(&format!("\n{generation},1,0.125000000,")),
            "{stdout}"
        );
    }
}

#[test]
fn experiment_definitions_save_and_rerun_reproducibly() {
    let dir = temp_dir("experiment");
    let experiment = dir.join("run.json");

    let save = bin()
        .args(["--rule", "B36/S23", "--randomize", "--seed", "42"])
        .args(["--steps", "20", "--save-experiment"])
        .arg(&experiment)
        .output()
        .unwrap();
    assert!(
        save.status.success(),
        "{}",
        String::from_utf8_lossy(&save.stderr)
    );

    let text = std::fs::read_to_string(&experiment).unwrap();
    assert!(text.contains("\"version\": 2"), "{text}");
    assert!(text.contains("\"automaton\": \"Custom Rules\""), "{text}");
    assert!(text.contains("\"initial_rle\""), "{text}");

    let first = bin().arg("--experiment").arg(&experiment).output().unwrap();
    let second = bin().arg("--experiment").arg(&experiment).output().unwrap();
    assert!(first.status.success());
    assert!(second.status.success());
    let first_out = String::from_utf8_lossy(&first.stdout);
    let second_out = String::from_utf8_lossy(&second.stdout);
    assert!(first_out.contains("population:"), "{first_out}");
    assert_eq!(first_out, second_out, "reruns must be identical");

    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn experiment_flags_conflict_with_run_options() {
    for args in [
        vec!["--experiment", "x", "--mode", "Conway's Game of Life"],
        vec!["--experiment", "x", "--steps", "5"],
        vec!["--experiment", "x", "--save-experiment", "y"],
        vec!["--save-experiment", "x", "--list-modes"],
        vec![
            "--save-experiment",
            "x",
            "--replicates",
            "2",
            "--steps",
            "2",
        ],
    ] {
        let output = bin().args(&args).output().unwrap();
        assert!(
            !output.status.success(),
            "accepted invalid options: {args:?}"
        );
        assert!(!output.stderr.is_empty(), "missing diagnostic for {args:?}");
    }
}

#[test]
fn generated_seeds_are_reported_and_csv_is_reproducible() {
    let dir = temp_dir("reproducible");
    let csv = dir.join("first.csv");
    let repeated = dir.join("second.csv");
    let output = bin()
        .args(["--rule", "W30", "--randomize", "--steps", "4"])
        .arg("--analysis-csv")
        .arg(&csv)
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    let seed = stdout
        .lines()
        .find_map(|line| line.strip_prefix("seed: "))
        .unwrap();
    let output = bin()
        .args(["--rule", "W30", "--seed", seed, "--steps", "4"])
        .arg("--analysis-csv")
        .arg(&repeated)
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        std::fs::read(&csv).unwrap(),
        std::fs::read(&repeated).unwrap()
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn replicate_maximum_seed_does_not_wrap_or_overflow() {
    let output = bin()
        .args([
            "--replicates",
            "1",
            "--steps",
            "1",
            "--seed",
            "18446744073709551615",
            "--width",
            "8",
            "--height",
            "8",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn zero_step_csv_contains_the_initial_state() {
    let dir = temp_dir("zero-step");
    let csv = dir.join("initial.csv");
    let output = bin()
        .args(["--pattern", "Empty", "--steps", "0"])
        .arg("--analysis-csv")
        .arg(&csv)
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = std::fs::read_to_string(csv).unwrap();
    assert_eq!(text.lines().count(), 2);
    assert!(text.lines().nth(1).unwrap().starts_with("0,0,"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn non_pipe_stdout_and_csv_errors_fail_the_command() {
    use std::fs::OpenOptions;
    let full = || OpenOptions::new().write(true).open("/dev/full").unwrap();
    let output = bin().arg("--list-modes").stdout(full()).output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("stdout"));
    let output = bin()
        .args([
            "--pattern",
            "Empty",
            "--steps",
            "1",
            "--analysis-csv",
            "/dev/full",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("CSV"));
}

fn size(path: &Path) -> u64 {
    std::fs::metadata(path).map(|meta| meta.len()).unwrap_or(0)
}
