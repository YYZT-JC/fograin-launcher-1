//! Offline-name moderation.
//!
//! The launcher keeps an editable local word list under the data root. The
//! plain-text file is the user-facing source of truth; the JSON file is a
//! cache for the optional cloud updater. Both files are merged on every check
//! so a cloud refresh never wipes local additions.
//!
//! Cloud endpoints are intentionally simple HTTP contracts (documented in the
//! repository README) so an operator can host them on any static server or
//! small API service.

use std::{collections::BTreeSet, fs, path::Path};

use fg_core::{Error, ErrorKind, Result, write_atomic};
use serde::{Deserialize, Serialize};

use crate::offline::validate_name;

/// User-editable local word list (one word per line, `#` starts a comment).
pub const LOCAL_WORDS_FILE: &str = "sensitive_words.txt";
/// Optional JSON cache written by [`save_cloud_words`].
pub const CLOUD_WORDS_FILE: &str = "sensitive_words.json";

/// Built-in starter words written when the local list does not exist yet.
///
/// The file is created once and can then be edited freely; keeping a small
/// default means a fresh install still catches the most common cases.
pub const DEFAULT_WORDS: &[&str] = &["fuck", "shit", "bitch", "asshole", "傻逼", "操你妈"];

/// Cloud word-list payload.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CloudWordList {
    /// Monotonic version supplied by the cloud service. `0` means unknown.
    pub version: u32,
    /// Optional ISO-8601 update time supplied by the cloud service.
    pub updated_at: Option<String>,
    /// Replacement word entries.
    pub words: Vec<String>,
}

/// Result of checking one candidate name.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModerationResult {
    pub allowed: bool,
    pub matched: Vec<String>,
    pub files: Vec<String>,
    pub word_count: usize,
}

/// Creates the starter local word file when it is missing.
pub fn ensure_local_file(root: &Path) -> Result<()> {
    let path = root.join(LOCAL_WORDS_FILE);
    if path.is_file() {
        return Ok(());
    }
    let mut contents = String::from(
        "# Fograin offline-name sensitive words\n\
         # One word per line. Empty lines and lines starting with # are ignored.\n\
         # Matching is case-insensitive substring matching.\n",
    );
    for word in DEFAULT_WORDS {
        contents.push_str(word);
        contents.push('\n');
    }
    write_atomic(&path, contents.as_bytes())
}

/// Merges the local text file and the optional cloud JSON file.
fn load_words(root: &Path) -> Result<(Vec<String>, Vec<String>)> {
    ensure_local_file(root)?;
    let local_path = root.join(LOCAL_WORDS_FILE);
    let local = fs::read_to_string(&local_path).map_err(|error| {
        Error::with_detail(
            ErrorKind::Io,
            "error.auth.words_read",
            format!("{}: {error}", local_path.display()),
        )
    })?;

    let mut words = Vec::new();
    let mut files = vec![LOCAL_WORDS_FILE.to_string()];
    for line in local.lines() {
        let word = line.trim();
        if word.is_empty() || word.starts_with('#') {
            continue;
        }
        words.push(word.to_string());
    }

    let cloud_path = root.join(CLOUD_WORDS_FILE);
    if cloud_path.is_file() {
        let bytes = fs::read(&cloud_path).map_err(|error| {
            Error::with_detail(
                ErrorKind::Io,
                "error.auth.words_read",
                format!("{}: {error}", cloud_path.display()),
            )
        })?;
        let cloud: CloudWordList = serde_json::from_slice(&bytes).map_err(|error| {
            Error::with_detail(
                ErrorKind::Parse,
                "error.auth.words_parse",
                format!("{}: {error}", cloud_path.display()),
            )
        })?;
        words.extend(cloud.words);
        files.push(CLOUD_WORDS_FILE.to_string());
    }

    let mut seen = BTreeSet::new();
    words.retain(|word| {
        let key = word.to_lowercase();
        if key.is_empty() {
            false
        } else {
            seen.insert(key)
        }
    });
    Ok((words, files))
}

/// Checks a candidate name against the merged local and cloud word lists.
pub fn check(root: &Path, name: &str) -> Result<ModerationResult> {
    let (words, files) = load_words(root)?;
    let lower = name.to_lowercase();
    let matched: Vec<String> = words
        .iter()
        .filter(|word| {
            let needle = word.to_lowercase();
            !needle.is_empty() && lower.contains(&needle)
        })
        .cloned()
        .collect();
    Ok(ModerationResult {
        allowed: matched.is_empty(),
        matched,
        files,
        word_count: words.len(),
    })
}

/// Validates a Minecraft name and rejects entries found in the word list.
///
/// This is the single entry point used before persisting an offline account or
/// resolving an offline launch name.
///
/// # Errors
///
/// Returns an [`ErrorKind::InvalidInput`] error with
/// `error.auth.name_sensitive` when a word matches.
pub fn validate_game_name(root: &Path, name: &str) -> Result<()> {
    validate_name(name)?;
    let result = check(root, name)?;
    if result.allowed {
        Ok(())
    } else {
        Err(Error::with_detail(
            ErrorKind::InvalidInput,
            "error.auth.name_sensitive",
            result.matched.join(", "),
        ))
    }
}

/// Persists a cloud word list to the JSON cache under the data root.
pub fn save_cloud_words(root: &Path, list: &CloudWordList) -> Result<()> {
    if list.version == 0 && list.words.is_empty() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "error.auth.words_empty",
        ));
    }
    let bytes = serde_json::to_vec_pretty(list).map_err(|error| {
        Error::with_detail(
            ErrorKind::Parse,
            "error.auth.words_serialize",
            error.to_string(),
        )
    })?;
    write_atomic(&root.join(CLOUD_WORDS_FILE), &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_file_is_created_and_filters_names() {
        let directory = tempfile::tempdir().expect("tempdir");
        let result = check(directory.path(), "not_a_bad_name").expect("check");
        assert!(result.allowed);
        assert!(directory.path().join(LOCAL_WORDS_FILE).is_file());

        fs::write(
            directory.path().join(LOCAL_WORDS_FILE),
            "# comment\nBadWord\n另一个敏感词\n",
        )
        .expect("write local list");
        let bad = check(directory.path(), "xxbadwordyy").expect("check");
        assert!(!bad.allowed);
        assert_eq!(bad.matched, vec!["BadWord".to_string()]);
    }

    #[test]
    fn cloud_cache_is_merged_with_local_entries() {
        let directory = tempfile::tempdir().expect("tempdir");
        fs::write(directory.path().join(LOCAL_WORDS_FILE), "localbad\n").expect("write local");
        save_cloud_words(
            directory.path(),
            &CloudWordList {
                version: 3,
                updated_at: Some("2026-12-19T00:00:00Z".to_string()),
                words: vec!["cloudbad".to_string(), "LocalBad".to_string()],
            },
        )
        .expect("save cloud");
        let result = check(directory.path(), "ThisCloudBadName").expect("check");
        assert!(!result.allowed);
        assert!(result.matched.iter().any(|word| word == "cloudbad"));
        assert!(result.files.iter().any(|file| file == CLOUD_WORDS_FILE));
    }

    #[test]
    fn validation_keeps_minecraft_rules_and_adds_filtering() {
        let directory = tempfile::tempdir().expect("tempdir");
        assert!(validate_game_name(directory.path(), "Steve").is_ok());
        assert_eq!(
            validate_game_name(directory.path(), "ab")
                .expect_err("too short")
                .message_key,
            "error.auth.name_length"
        );
        fs::write(directory.path().join(LOCAL_WORDS_FILE), "steve\n").expect("write");
        assert_eq!(
            validate_game_name(directory.path(), "Steve")
                .expect_err("filtered")
                .message_key,
            "error.auth.name_sensitive"
        );
    }
}
