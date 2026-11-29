//! Persistent local pattern library.
//!
//! User-created patterns are stored as RLE in a single JSON file next to the
//! application config, so they survive restarts and stay entirely local.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::automata::Mode;
use crate::core::{AppConfig, BoundaryMode};
use crate::rle;

/// Schema version for a single library entry.
///
/// v0 (the default for older files) stores *portable* RLE cropped to the
/// occupied bounding box, so its original offset was lost when it was saved.
/// v1 stores *exact-state* RLE that keeps absolute coordinates.
pub const LIBRARY_ENTRY_VERSION: u32 = 1;

/// A named, user-saved pattern.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryEntry {
    pub name: String,
    pub automaton: String,
    pub rule: String,
    #[serde(default)]
    pub boundary: BoundaryMode,
    pub width: usize,
    pub height: usize,
    /// Canonical starting state in RLE (no render markers).
    pub rle: String,
    /// Hex-encoded auxiliary state (ant position/heading, Elementary row).
    #[serde(default)]
    pub aux: String,
    /// Entry schema version; 0 is the legacy portable-RLE format.
    #[serde(default)]
    pub version: u32,
}

/// The local pattern library (loaded from and saved to disk).
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct PatternLibrary {
    entries: Vec<LibraryEntry>,
}

impl PatternLibrary {
    /// Load the library, returning an empty one when no file exists yet.
    pub fn load() -> Result<Self, String> {
        Self::load_from(&Self::path())
    }

    fn load_from(path: &Path) -> Result<Self, String> {
        match crate::persist::read_to_string_optional(path, crate::persist::MAX_LIBRARY_BYTES) {
            Ok(Some(data)) => serde_json::from_str(&data)
                .map_err(|err| format!("pattern library at {} is invalid ({err})", path.display())),
            Ok(None) => Ok(Self::default()),
            Err(err) => Err(err),
        }
    }

    /// Write the library atomically, creating the parent directory if needed.
    ///
    /// A failure leaves any previously saved library untouched, so an
    /// interrupted save cannot truncate the user's patterns.
    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::path())
    }

    fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|err| format!("cannot create {}: {err}", parent.display()))?;
        }
        let data = serde_json::to_string_pretty(self)
            .map_err(|err| format!("cannot serialise pattern library: {err}"))?;
        crate::persist::write_atomic(path, data.as_bytes())
    }

    pub fn entries(&self) -> &[LibraryEntry] {
        &self.entries
    }

    /// Add or replace an entry, validating its RLE and rejecting a blank name.
    pub fn upsert(&mut self, entry: LibraryEntry) -> Result<(), String> {
        if entry.name.trim().is_empty() {
            return Err("pattern name must not be empty".to_owned());
        }
        if Mode::from_name(&entry.automaton).is_none() {
            return Err(format!("unknown mode '{}'", entry.automaton));
        }
        if !entry.aux.is_empty() {
            crate::experiment::hex_decode(&entry.aux)
                .map_err(|_| "pattern auxiliary state is not valid hex".to_owned())?;
        }
        if entry.version >= LIBRARY_ENTRY_VERSION {
            // Exact-state RLE must be a clean, complete encoding of the grid.
            let max_state = Mode::from_name(&entry.automaton)
                .map(|mode| mode.build(1, 1).max_state())
                .unwrap_or(1);
            rle::parse_exact(&entry.rle, entry.width, entry.height, max_state)?;
        } else {
            // Legacy portable RLE keeps the historical tolerant bounds check.
            let pattern = rle::parse(&entry.rle);
            for &(x, y, _) in &pattern.cells {
                if x < 0 || y < 0 || x as usize >= entry.width || y as usize >= entry.height {
                    return Err(format!(
                        "pattern '{}' contains a cell outside its {}x{} grid",
                        entry.name, entry.width, entry.height
                    ));
                }
            }
        }
        match self
            .entries
            .iter_mut()
            .find(|existing| existing.name == entry.name)
        {
            Some(existing) => *existing = entry,
            None => self.entries.push(entry),
        }
        Ok(())
    }

    /// Remove an entry by name. Returns `true` when one was removed.
    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.entries.len();
        self.entries.retain(|entry| entry.name != name);
        self.entries.len() != before
    }

    fn path() -> PathBuf {
        AppConfig::config_path().with_file_name("patterns.json")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str) -> LibraryEntry {
        LibraryEntry {
            name: name.to_owned(),
            automaton: "Conway's Game of Life".to_owned(),
            rule: "B3/S23".to_owned(),
            boundary: BoundaryMode::Wrap,
            width: 8,
            height: 8,
            rle: "x = 8, y = 8, rule = B3/S23\n2o$2o!".to_owned(),
            aux: String::new(),
            version: 1,
        }
    }

    fn entry_grid(width: usize, height: usize, rle: &str) -> LibraryEntry {
        LibraryEntry {
            name: "Pattern".to_owned(),
            automaton: "Conway's Game of Life".to_owned(),
            rule: "B3/S23".to_owned(),
            boundary: BoundaryMode::Wrap,
            width,
            height,
            rle: rle.to_owned(),
            aux: String::new(),
            version: 1,
        }
    }

    #[test]
    fn upsert_adds_and_replaces_by_name() {
        let mut library = PatternLibrary::default();
        library.upsert(entry("Block")).unwrap();
        assert_eq!(library.entries().len(), 1);

        let mut renamed = entry_grid(9, 9, "x = 9, y = 9, rule = B3/S23\n2o$2o!");
        renamed.name = "Block".to_owned();
        library.upsert(renamed).unwrap();
        assert_eq!(library.entries().len(), 1, "same name replaces");
        assert_eq!(library.entries()[0].width, 9);
    }

    #[test]
    fn blank_names_are_rejected() {
        let mut library = PatternLibrary::default();
        let mut blank = entry("");
        blank.name = "  ".to_owned();
        assert!(library.upsert(blank).is_err());
    }

    #[test]
    fn out_of_bounds_rle_is_rejected() {
        let mut library = PatternLibrary::default();
        let mut bad = entry("Bad");
        bad.rle = "x = 1, y = 1\n3o$3o$3o!".to_owned(); // 3x3 in a 1x1 grid
        bad.width = 1;
        bad.height = 1;
        assert!(library.upsert(bad).is_err());
    }

    #[test]
    fn remove_drops_an_entry() {
        let mut library = PatternLibrary::default();
        library.upsert(entry("Block")).unwrap();
        assert!(library.remove("Block"));
        assert!(!library.remove("Block"));
        assert!(library.entries().is_empty());
    }

    fn scratch_library(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("tessera-library-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create scratch dir");
        dir.join("patterns.json")
    }

    #[test]
    fn a_library_round_trips_through_disk() {
        let path = scratch_library("roundtrip");
        let mut library = PatternLibrary::default();
        library.upsert(entry("Block")).unwrap();
        library.save_to(&path).unwrap();
        let loaded = PatternLibrary::load_from(&path).unwrap();
        assert_eq!(loaded.entries().len(), 1);
        assert_eq!(loaded.entries()[0].name, "Block");
        assert_eq!(loaded.entries()[0].rle, library.entries()[0].rle);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn replacing_an_existing_library_file_round_trips() {
        let path = scratch_library("replace");
        let mut library = PatternLibrary::default();
        library.upsert(entry("Block")).unwrap();
        library.save_to(&path).unwrap();

        let mut updated = library.clone();
        updated.upsert(entry("Glider")).unwrap();
        updated.save_to(&path).unwrap();

        let loaded = PatternLibrary::load_from(&path).unwrap();
        assert_eq!(loaded.entries().len(), 2);
        assert!(loaded.entries().iter().any(|entry| entry.name == "Glider"));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_missing_library_file_loads_as_empty() {
        let path = scratch_library("missing");
        assert!(PatternLibrary::load_from(&path)
            .unwrap()
            .entries()
            .is_empty());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_corrupt_library_file_is_reported_not_replaced_with_defaults() {
        let path = scratch_library("corrupt");
        let corrupt = b"{not valid json";
        std::fs::write(&path, corrupt).unwrap();
        assert!(PatternLibrary::load_from(&path).is_err());
        // The unparseable file is preserved so the user can repair it by hand.
        assert_eq!(std::fs::read(&path).unwrap(), corrupt);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn boundary_is_preserved_and_defaults_for_older_files() {
        let mut entry = entry("Reflect");
        entry.boundary = BoundaryMode::Reflect;
        let mut library = PatternLibrary::default();
        library.upsert(entry).unwrap();
        let json = serde_json::to_string(&library.entries()[0]).unwrap();
        assert!(json.contains("\"boundary\":\"Reflect\""), "{json}");
        assert!(json.contains("\"version\":1"), "{json}");
        let loaded: LibraryEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded.boundary, BoundaryMode::Reflect);
        assert_eq!(loaded.version, 1);

        // Older library files omit the field and fall back to Wrap and the
        // legacy portable-RLE version.
        let old = r#"{"name":"Block","automaton":"Conway's Game of Life","rule":"B3/S23","width":8,"height":8,"rle":"x = 2, y = 2, rule = B3/S23\n2o$2o!","aux":""}"#;
        let legacy: LibraryEntry = serde_json::from_str(old).unwrap();
        assert_eq!(legacy.boundary, BoundaryMode::Wrap);
        assert_eq!(legacy.version, 0);
    }

    #[test]
    fn exact_state_entries_reject_dimension_mismatches() {
        let mut library = PatternLibrary::default();
        // Header says 8x8 but the entry declares 9x9: exact-state entries must agree.
        let bad = entry_grid(9, 9, "x = 8, y = 8, rule = B3/S23\n2o$2o!");
        assert!(library.upsert(bad).is_err());
    }

    #[test]
    fn legacy_entries_keep_the_tolerant_bounds_check() {
        let mut library = PatternLibrary::default();
        let mut legacy = entry("Legacy");
        legacy.version = 0;
        legacy.rle = "x = 2, y = 2, rule = B3/S23\n2o$2o!".to_owned();
        legacy.width = 1;
        legacy.height = 1;
        assert!(
            library.upsert(legacy).is_err(),
            "legacy portable RLE still rejects out-of-grid cells"
        );
    }
}
