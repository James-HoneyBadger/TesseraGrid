//! Persistent local pattern library.
//!
//! User-created patterns are stored as RLE in a single JSON file next to the
//! application config, so they survive restarts and stay entirely local.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::core::{AppConfig, BoundaryMode};
use crate::rle;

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
}

/// The local pattern library (loaded from and saved to disk).
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct PatternLibrary {
    entries: Vec<LibraryEntry>,
}

impl PatternLibrary {
    /// Load the library, returning an empty one when no file exists yet.
    pub fn load() -> Result<Self, String> {
        let path = Self::path();
        match std::fs::read_to_string(&path) {
            Ok(data) => serde_json::from_str(&data)
                .map_err(|err| format!("pattern library at {} is invalid ({err})", path.display())),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(err) => Err(format!("cannot read {}: {err}", path.display())),
        }
    }

    /// Write the library, creating the parent directory if needed.
    pub fn save(&self) -> Result<(), String> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|err| format!("cannot create {}: {err}", parent.display()))?;
        }
        let data = serde_json::to_string_pretty(self)
            .map_err(|err| format!("cannot serialise pattern library: {err}"))?;
        std::fs::write(&path, data).map_err(|err| format!("cannot write {}: {err}", path.display()))
    }

    pub fn entries(&self) -> &[LibraryEntry] {
        &self.entries
    }

    /// Add or replace an entry, validating its RLE and rejecting a blank name.
    pub fn upsert(&mut self, entry: LibraryEntry) -> Result<(), String> {
        if entry.name.trim().is_empty() {
            return Err("pattern name must not be empty".to_owned());
        }
        if !entry.aux.is_empty() {
            crate::experiment::hex_decode(&entry.aux)
                .map_err(|_| "pattern auxiliary state is not valid hex".to_owned())?;
        }
        let pattern = rle::parse(&entry.rle);
        for &(x, y, _) in &pattern.cells {
            if x < 0 || y < 0 || x as usize >= entry.width || y as usize >= entry.height {
                return Err(format!(
                    "pattern '{}' contains a cell outside its {}x{} grid",
                    entry.name, entry.width, entry.height
                ));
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
            rle: "x = 2, y = 2, rule = B3/S23\n2o$2o!".to_owned(),
            aux: String::new(),
        }
    }

    #[test]
    fn upsert_adds_and_replaces_by_name() {
        let mut library = PatternLibrary::default();
        library.upsert(entry("Block")).unwrap();
        assert_eq!(library.entries().len(), 1);

        let mut renamed = entry("Block");
        renamed.width = 9;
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

    #[test]
    fn boundary_is_preserved_and_defaults_for_older_files() {
        let mut entry = entry("Reflect");
        entry.boundary = BoundaryMode::Reflect;
        let mut library = PatternLibrary::default();
        library.upsert(entry).unwrap();
        let json = serde_json::to_string(&library.entries()[0]).unwrap();
        assert!(json.contains("\"boundary\":\"Reflect\""), "{json}");
        let loaded: LibraryEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded.boundary, BoundaryMode::Reflect);

        // Older library files omit the field and fall back to Wrap.
        let old = r#"{"name":"Block","automaton":"Conway's Game of Life","rule":"B3/S23","width":8,"height":8,"rle":"x = 2, y = 2, rule = B3/S23\n2o$2o!","aux":""}"#;
        let legacy: LibraryEntry = serde_json::from_str(old).unwrap();
        assert_eq!(legacy.boundary, BoundaryMode::Wrap);
    }
}
