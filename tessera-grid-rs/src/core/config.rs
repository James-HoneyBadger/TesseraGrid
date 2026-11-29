//! Persistent, versioned application configuration.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::sim::{MAX_GRID_SIDE, MIN_GRID_SIDE};
use crate::theme::Theme;

/// Current config schema version. Bump when a migration is required.
///
/// v2 added the `theme` field; `dark_mode` is kept for older builds.
pub const CONFIG_VERSION: u32 = 2;

/// Persistent application configuration (serialised to JSON).
///
/// Every field has an individual serde default so that older config files keep
/// loading even when a field is missing, instead of the whole file being
/// discarded as unparseable.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default = "default_config_version")]
    pub config_version: u32,
    #[serde(default = "default_grid_width")]
    pub grid_width: usize,
    #[serde(default = "default_grid_height")]
    pub grid_height: usize,
    #[serde(default = "default_cell_size")]
    pub cell_size: f32,
    #[serde(default = "default_speed")]
    pub speed: u32,
    #[serde(default = "default_show_grid")]
    pub show_grid: bool,
    #[serde(default = "default_automaton_mode")]
    pub automaton_mode: String,
    #[serde(default = "default_pattern")]
    pub pattern: String,
    #[serde(default = "default_boundary")]
    pub boundary: String,
    #[serde(default = "default_custom_birth")]
    pub custom_birth: Vec<u8>,
    #[serde(default = "default_custom_survival")]
    pub custom_survival: Vec<u8>,
    /// Legacy boolean theme flag, kept so older builds and configs interoperate.
    #[serde(default = "default_true")]
    pub dark_mode: bool,
    /// Theme name (see `Theme::all`). Empty in pre-v2 configs and resolved from
    /// `dark_mode` during sanitisation.
    #[serde(default)]
    pub theme: String,
    #[serde(default = "default_panel_width")]
    pub panel_width: f32,
    #[serde(default)]
    pub rounded_cells: bool,
    #[serde(default = "default_paint_state")]
    pub paint_state: u8,
    #[serde(default)]
    pub show_aging: bool,
    #[serde(default)]
    pub compact_mode: bool,
    /// `true` hides the advanced analysis and export cards, leaving a
    /// simplified Configure/Simulate workspace.
    #[serde(default)]
    pub simple_mode: bool,
    /// Multiplier applied to the interface scale (0.75–2.0).
    #[serde(default = "default_ui_scale")]
    pub ui_scale: f32,
    #[serde(default = "default_view_mode")]
    pub view_mode: String,
    #[serde(default = "default_tool_mode")]
    pub tool_mode: String,
    #[serde(default = "default_brush_size")]
    pub brush_size: u8,
    #[serde(default = "default_iso_height")]
    pub iso_height: f32,
    /// Wolfram code for the Elementary 1D mode.
    #[serde(default = "default_elementary_rule")]
    pub elementary_rule: u8,
    /// Seed used by the GUI's Randomize button, so a run can be reproduced.
    #[serde(default = "default_seed")]
    pub seed: u64,
}

fn default_config_version() -> u32 {
    CONFIG_VERSION
}
fn default_true() -> bool {
    true
}
fn default_grid_width() -> usize {
    100
}
fn default_grid_height() -> usize {
    100
}
fn default_cell_size() -> f32 {
    8.0
}
fn default_speed() -> u32 {
    10
}
fn default_show_grid() -> bool {
    true
}
fn default_automaton_mode() -> String {
    "Conway's Game of Life".to_owned()
}
fn default_pattern() -> String {
    "Glider".to_owned()
}
fn default_boundary() -> String {
    "Wrap".to_owned()
}
fn default_custom_birth() -> Vec<u8> {
    vec![3]
}
fn default_custom_survival() -> Vec<u8> {
    vec![2, 3]
}
fn default_ui_scale() -> f32 {
    1.0
}
fn default_panel_width() -> f32 {
    220.0
}
fn default_paint_state() -> u8 {
    1
}
fn default_view_mode() -> String {
    "Flat".to_owned()
}
fn default_tool_mode() -> String {
    "Paint".to_owned()
}
fn default_brush_size() -> u8 {
    1
}
fn default_iso_height() -> f32 {
    1.0
}
fn default_elementary_rule() -> u8 {
    crate::automata::elementary::DEFAULT_RULE
}
fn default_seed() -> u64 {
    1
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            config_version: CONFIG_VERSION,
            grid_width: 100,
            grid_height: 100,
            cell_size: 8.0,
            speed: 10,
            show_grid: true,
            automaton_mode: "Conway's Game of Life".into(),
            pattern: "Glider".into(),
            boundary: "Wrap".into(),
            custom_birth: vec![3],
            custom_survival: vec![2, 3],
            dark_mode: false,
            theme: "Contemporary Classic".to_owned(),
            panel_width: 220.0,
            rounded_cells: false,
            paint_state: 1,
            show_aging: false,
            compact_mode: false,
            simple_mode: false,
            ui_scale: 1.0,
            view_mode: "Flat".into(),
            tool_mode: "Paint".into(),
            brush_size: 1,
            iso_height: 1.0,
            elementary_rule: default_elementary_rule(),
            seed: default_seed(),
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        config_dir().join("config.json")
    }

    /// Location of the pre-rename LifeGrid config, used for a one-time import.
    pub fn legacy_config_path() -> PathBuf {
        if let Some(dir) = std::env::var_os("LIFEGRID_CONFIG_DIR") {
            return PathBuf::from(dir).join("lifegrid_config.json");
        }
        default_config_dir("lifegrid").join("lifegrid_config.json")
    }

    /// Load the config, importing the legacy LifeGrid config when the new one
    /// does not exist yet. Returns a warning when a file could not be parsed.
    pub fn try_load() -> (Self, Option<String>) {
        let path = Self::config_path();
        match crate::persist::read_to_string_optional(&path, crate::persist::MAX_CONFIG_BYTES) {
            Ok(Some(data)) => {
                return match Self::parse(&data) {
                    Ok(mut cfg) => {
                        cfg.sanitize();
                        (cfg, None)
                    }
                    Err(err) => {
                        // Keep the unparseable file: the next save would otherwise
                        // overwrite settings the user could still repair by hand.
                        let backup = path.with_extension("json.bak");
                        let note = match std::fs::copy(&path, &backup) {
                            Ok(_) => format!(" (saved a copy to {})", backup.display()),
                            Err(_) => String::new(),
                        };
                        (
                            Self::default(),
                            Some(format!(
                                "Config at {} is unusable ({err}); using defaults{note}",
                                path.display()
                            )),
                        )
                    }
                };
            }
            Ok(None) => {}
            Err(err) => {
                // A config that exists but cannot be read (permissions, size)
                // is reported rather than silently replaced with defaults.
                return (
                    Self::default(),
                    Some(format!("Cannot read {}: {err}", path.display())),
                );
            }
        }

        let legacy = Self::legacy_config_path();
        if legacy != path {
            match crate::persist::read_to_string_optional(&legacy, crate::persist::MAX_CONFIG_BYTES)
            {
                Ok(Some(data)) => {
                    if let Ok(mut cfg) = Self::parse(&data) {
                        cfg.sanitize();
                        let _ = cfg.save();
                        return (
                            cfg,
                            Some(format!("Imported settings from {}", legacy.display())),
                        );
                    }
                }
                Ok(None) => {}
                Err(_) => {}
            }
        }

        (Self::default(), None)
    }

    /// Deserialize a config document and reject one written by a newer build.
    ///
    /// A future version may add fields or change meanings; silently loading it
    /// and clamping `config_version` down would reinterpret those fields, so it
    /// is refused the same way a newer `.tessera` file is refused.
    pub fn parse(data: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(data).map_err(|err| err.to_string())?;
        cfg.check_future_version()?;
        Ok(cfg)
    }

    /// Error when the document was written by a build newer than this one.
    pub fn check_future_version(&self) -> Result<(), String> {
        if self.config_version > CONFIG_VERSION {
            return Err(format!(
                "config version {} is newer than this build understands ({CONFIG_VERSION})",
                self.config_version
            ));
        }
        Ok(())
    }

    /// Clamp values into the ranges the UI supports.
    pub fn sanitize(&mut self) {
        self.grid_width = self.grid_width.clamp(MIN_GRID_SIDE, MAX_GRID_SIDE);
        self.grid_height = self.grid_height.clamp(MIN_GRID_SIDE, MAX_GRID_SIDE);
        self.cell_size = self.cell_size.clamp(1.0, 64.0);
        self.speed = self.speed.clamp(1, 200);
        self.panel_width = self.panel_width.clamp(160.0, 420.0);
        self.paint_state = self.paint_state.clamp(1, 24);
        self.brush_size = self.brush_size.clamp(1, 8);
        self.iso_height = self.iso_height.clamp(0.25, 4.0);
        self.ui_scale = self.ui_scale.clamp(0.75, 2.0);

        let theme = Theme::from_name(&self.theme).unwrap_or(if self.dark_mode {
            Theme::Dark
        } else {
            Theme::Light
        });
        self.theme = theme.name().to_owned();
        self.dark_mode = theme.is_dark();

        self.config_version = CONFIG_VERSION;
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Cannot create {}: {e}", parent.display()))?;
        }
        let data = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Cannot serialise config: {e}"))?;
        crate::persist::write_atomic(&path, data.as_bytes())
    }
}

fn config_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("TESSERA_CONFIG_DIR") {
        return PathBuf::from(dir);
    }
    // Honour the pre-rename variable so existing setups keep working.
    if let Some(dir) = std::env::var_os("LIFEGRID_CONFIG_DIR") {
        return PathBuf::from(dir);
    }
    default_config_dir("tessera-grid")
}

fn default_config_dir(app: &str) -> PathBuf {
    #[cfg(target_os = "windows")]
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata).join(app);
    }

    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join(app);
        }
    }

    if let Some(home) = std::env::var_os("HOME") {
        let home = PathBuf::from(home);
        #[cfg(target_os = "macos")]
        {
            return home.join("Library").join("Application Support").join(app);
        }
        #[cfg(not(target_os = "macos"))]
        {
            return home.join(".config").join(app);
        }
    }

    PathBuf::from(".config").join(app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_use_defaults() {
        let cfg: AppConfig =
            serde_json::from_str(r#"{"grid_width":10,"grid_height":10,"cell_size":4.0,"speed":5,"show_grid":true,"automaton_mode":"High Life","pattern":"Random Soup","boundary":"Wrap","custom_birth":[3],"custom_survival":[2,3]}"#)
                .expect("deserialize");
        assert_eq!(cfg.config_version, CONFIG_VERSION);
        assert_eq!(cfg.brush_size, 1);
        assert_eq!(cfg.view_mode, "Flat");
        assert!(cfg.dark_mode);
        assert!(cfg.theme.is_empty(), "old configs omit the theme");
    }

    #[test]
    fn an_empty_config_uses_every_default() {
        let cfg: AppConfig = serde_json::from_str("{}").expect("deserialize");
        assert_eq!(cfg.config_version, CONFIG_VERSION);
        assert_eq!(cfg.grid_width, 100);
        assert_eq!(cfg.grid_height, 100);
        assert_eq!(cfg.cell_size, 8.0);
        assert_eq!(cfg.speed, 10);
        assert!(cfg.show_grid);
        assert_eq!(cfg.automaton_mode, "Conway's Game of Life");
        assert_eq!(cfg.pattern, "Glider");
        assert_eq!(cfg.boundary, "Wrap");
        assert_eq!(cfg.custom_birth, vec![3]);
        assert_eq!(cfg.custom_survival, vec![2, 3]);
        assert!(
            cfg.theme.is_empty(),
            "serde default is empty; resolved in sanitize"
        );
        assert!(!cfg.simple_mode);
        assert_eq!(cfg.ui_scale, 1.0);
    }

    #[test]
    fn fresh_installs_default_to_contemporary_classic() {
        let cfg = AppConfig::default();
        assert_eq!(cfg.theme, "Contemporary Classic");
        assert!(!cfg.dark_mode);
        assert_eq!(cfg.ui_scale, 1.0);
        assert!(!cfg.simple_mode);
    }

    #[test]
    fn a_partial_config_keeps_the_fields_it_has() {
        let cfg: AppConfig =
            serde_json::from_str(r#"{"grid_width":7,"speed":3,"custom_survival":[2]}"#)
                .expect("deserialize");
        assert_eq!(cfg.grid_width, 7);
        assert_eq!(cfg.speed, 3);
        assert_eq!(cfg.custom_survival, vec![2]);
        assert_eq!(cfg.grid_height, 100, "missing fields fall back");
        assert_eq!(cfg.custom_birth, vec![3], "missing fields fall back");
    }

    #[test]
    fn a_future_config_version_is_rejected() {
        let err = AppConfig::parse(r#"{"config_version":999}"#).expect_err("must refuse");
        assert!(err.contains("newer"), "{err}");
    }

    #[test]
    fn a_current_or_older_config_version_is_accepted() {
        assert!(AppConfig::parse("{}").is_ok());
        assert!(AppConfig::parse(r#"{"config_version":2}"#).is_ok());
        assert!(AppConfig::parse(r#"{"config_version":1}"#).is_ok());
    }

    #[test]
    fn the_random_seed_round_trips() {
        let cfg = AppConfig {
            seed: 987_654_321,
            ..AppConfig::default()
        };
        let text = serde_json::to_string(&cfg).expect("serialise");
        let loaded: AppConfig = serde_json::from_str(&text).expect("deserialise");
        assert_eq!(loaded.seed, 987_654_321);

        // Older configs have no seed and fall back to the documented default.
        let old: AppConfig = serde_json::from_str(
            r#"{"grid_width":10,"grid_height":10,"cell_size":4.0,"speed":5,"show_grid":true,"automaton_mode":"High Life","pattern":"Random Soup","boundary":"Wrap","custom_birth":[3],"custom_survival":[2,3]}"#,
        )
        .expect("deserialise");
        assert_eq!(old.seed, 1);
    }

    #[test]
    fn config_paths_use_the_new_names() {
        assert_eq!(
            AppConfig::config_path()
                .file_name()
                .and_then(|n| n.to_str()),
            Some("config.json")
        );
        assert_eq!(
            AppConfig::legacy_config_path()
                .file_name()
                .and_then(|n| n.to_str()),
            Some("lifegrid_config.json")
        );
    }

    #[test]
    fn theme_migrates_from_legacy_dark_mode() {
        let mut cfg: AppConfig = serde_json::from_str(
            r#"{"grid_width":10,"grid_height":10,"cell_size":4.0,"speed":5,"show_grid":true,"automaton_mode":"High Life","pattern":"Random Soup","boundary":"Wrap","custom_birth":[3],"custom_survival":[2,3],"dark_mode":false}"#,
        )
        .expect("deserialize");
        cfg.sanitize();
        assert_eq!(cfg.theme, "Light");
        assert!(!cfg.dark_mode);
    }

    #[test]
    fn explicit_theme_wins_and_is_normalised() {
        let mut cfg = AppConfig {
            theme: "  nord ".to_owned(),
            dark_mode: false,
            ..AppConfig::default()
        };
        cfg.sanitize();
        assert_eq!(cfg.theme, "Nord");
        assert!(cfg.dark_mode);

        cfg.theme = "not-a-theme".to_owned();
        cfg.sanitize();
        assert_eq!(cfg.theme, "Dark", "invalid names fall back to dark_mode");
    }

    #[test]
    fn sanitize_clamps_out_of_range_values() {
        let mut cfg = AppConfig {
            grid_width: 0,
            grid_height: 99_999,
            speed: 9_999,
            brush_size: 200,
            panel_width: 5.0,
            ui_scale: 99.0,
            ..AppConfig::default()
        };
        cfg.sanitize();
        assert_eq!(cfg.grid_width, MIN_GRID_SIDE);
        assert_eq!(cfg.grid_height, MAX_GRID_SIDE);
        assert_eq!(cfg.speed, 200);
        assert_eq!(cfg.brush_size, 8);
        assert_eq!(cfg.panel_width, 160.0);
        assert_eq!(cfg.ui_scale, 2.0);
    }
}
