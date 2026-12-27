// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Mr-Aurevo-X
//! Named text snippets kept in `snippets.json`, next to the app registry.
//! Errors are `err_*` keys, translated by the UI.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snippet {
    pub name: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub tags: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportResult {
    pub added: usize,
    pub skipped: usize,
    pub snippets: Vec<Snippet>,
}

pub fn snippets_path(registry_path: &Path) -> PathBuf {
    registry_path.with_file_name("snippets.json")
}

pub fn list(path: &Path) -> Result<Vec<Snippet>, String> {
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let data = std::fs::read_to_string(path).map_err(|err| err.to_string())?;
    // Never treat an unreadable file as empty: the next save would erase it.
    serde_json::from_str(&data).map_err(|_| "err_snippetsCorrupt".to_string())
}

pub fn put(path: &Path, snippet: Snippet) -> Result<Vec<Snippet>, String> {
    let name = snippet.name.trim().to_string();
    if name.is_empty() {
        return Err("err_snippetName".to_string());
    }
    let mut rows = list(path)?;
    rows.retain(|row| row.name != name);
    rows.push(Snippet {
        name,
        text: snippet.text,
        tags: snippet.tags.trim().to_string(),
    });
    save(path, rows)
}

pub fn delete(path: &Path, name: &str) -> Result<Vec<Snippet>, String> {
    let mut rows = list(path)?;
    rows.retain(|row| row.name != name);
    save(path, rows)
}

/// Adds the snippets of an exported file. A name already used keeps its current text.
pub fn import(path: &Path, payload: &str) -> Result<ImportResult, String> {
    let incoming: Vec<Snippet> = serde_json::from_str(payload.trim_start_matches('\u{feff}'))
        .map_err(|_| "err_snippetsImport".to_string())?;
    let mut rows = list(path)?;
    let total = incoming.len();
    let mut added = 0;
    for mut snippet in incoming {
        snippet.name = snippet.name.trim().to_string();
        if snippet.name.is_empty() || rows.iter().any(|row| row.name == snippet.name) {
            continue;
        }
        rows.push(snippet);
        added += 1;
    }
    Ok(ImportResult {
        added,
        skipped: total - added,
        snippets: save(path, rows)?,
    })
}

pub fn export(path: &Path) -> Result<String, String> {
    to_json(&list(path)?)
}

fn to_json(rows: &[Snippet]) -> Result<String, String> {
    serde_json::to_string_pretty(rows)
        .map(|text| text + "\n")
        .map_err(|err| err.to_string())
}

fn save(path: &Path, mut rows: Vec<Snippet>) -> Result<Vec<Snippet>, String> {
    rows.sort_by_key(|row| row.name.to_lowercase());
    let data = to_json(&rows)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    let partial = path.with_extension("json.tmp");
    std::fs::write(&partial, data).map_err(|err| err.to_string())?;
    std::fs::rename(&partial, path).map_err(|err| err.to_string())?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_file() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ld-snip-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("snippets.json")
    }

    fn snippet(name: &str, text: &str) -> Snippet {
        Snippet {
            name: name.into(),
            text: text.into(),
            tags: String::new(),
        }
    }

    #[test]
    fn put_replaces_sorts_and_delete_removes() {
        let path = temp_file();
        put(&path, snippet("b", "1")).unwrap();
        put(&path, snippet("A", "é\n")).unwrap();
        let rows = put(&path, snippet(" b ", "2")).unwrap();
        assert_eq!(rows, vec![snippet("A", "é\n"), snippet("b", "2")]);
        assert_eq!(list(&path).unwrap(), rows);
        assert_eq!(delete(&path, "A").unwrap(), vec![snippet("b", "2")]);
        assert_eq!(
            put(&path, snippet("  ", "")).unwrap_err(),
            "err_snippetName"
        );
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn import_keeps_existing_names_and_reads_linux_export() {
        let path = temp_file();
        put(&path, snippet("a", "mine")).unwrap();
        let payload =
            r#"[{"name":"a","text":"theirs","tags":""},{"name":"b","text":"x","tags":"t"}]"#;
        let result = import(&path, payload).unwrap();
        assert_eq!((result.added, result.skipped), (1, 1));
        assert_eq!(result.snippets[0].text, "mine");
        assert_eq!(import(&path, "{}").unwrap_err(), "err_snippetsImport");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn unreadable_file_is_never_overwritten() {
        let path = temp_file();
        std::fs::write(&path, "not json").unwrap();
        assert_eq!(
            put(&path, snippet("a", "")).unwrap_err(),
            "err_snippetsCorrupt"
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "not json");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
