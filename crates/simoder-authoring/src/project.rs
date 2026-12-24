#![forbid(unsafe_code)]

//! Source mod project manifest parsing, containment checks, and deterministic fingerprinting.

use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use thiserror::Error;
use walkdir::WalkDir;

/// Maximum byte size permitted for a single script source or compiled bundle (`8 MiB`).
pub const MAX_SCRIPT_BYTES: usize = 8 * 1024 * 1024;

/// Recognize links and Windows junctions in authoring paths.
pub(crate) fn is_reparse(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

/// Errors returned during source-mod inspection, compilation, or `--check` lifecycle verification.
#[derive(Debug, Error)]
pub enum AuthoringError {
    /// `mod.toml` or project directory structure is invalid.
    #[error("invalid source mod project: {0}")]
    InvalidProject(String),
    /// Cache directory path is not `<source-parent>/cache` outside the source project.
    #[error("invalid cache directory: {0}")]
    InvalidCachePath(String),
    /// TypeScript-to-JavaScript or Luau bytecode compilation failed.
    #[error("compilation failed: {0}")]
    CompilationFailed(String),
    /// Script lifecycle execution (`--check`) failed in Luau or QuickJS.
    #[error("lifecycle check failed: {0}")]
    LifecycleCheckFailed(String),
    /// Vendored SDK artifact is missing or drifted from `Simoder-SDK`.
    #[error("SDK integrity failure: {0}")]
    SdkIntegrityFailed(String),
    /// Underlying filesystem I/O failure.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// `[metadata]` section of an authoring `mod.toml` (`schemaVersion = 2`, `format = "simoder.authoring"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthoringMetadata {
    /// Canonical mod identifier (`[a-z0-9._-]+`).
    pub id: String,
    /// Display name.
    pub name: String,
    /// Mod author.
    pub author: String,
    /// Semantic version string.
    pub version: String,
    /// Optional human-readable summary.
    #[serde(default)]
    pub description: String,
}

/// `[scripts]` section of an authoring `mod.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthoringScripts {
    /// Script language (`"luau"`, `"typescript"`, or `"javascript"`).
    pub language: String,
    /// Relative entry script path under `scripts/` (e.g. `scripts/main.luau` or `scripts/main.ts`).
    pub entry: String,
    /// Declared VM memory limit in MiB (`2..=64`).
    #[serde(rename = "memoryMiB", default = "default_memory_mib")]
    pub memory_mib: u32,
    /// Declared per-callback execution budget in milliseconds (`1..=20`).
    #[serde(rename = "budgetMs", default = "default_budget_ms")]
    pub budget_ms: u32,
}

const fn default_memory_mib() -> u32 {
    8
}

const fn default_budget_ms() -> u32 {
    2
}

/// Top-level `mod.toml` authoring manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthoringManifest {
    /// Schema version (must be `2`).
    #[serde(rename = "schemaVersion")]
    pub schema_version: u32,
    /// Authoring format string (must be `"simoder.authoring"`).
    pub format: String,
    /// Mod identity metadata.
    pub metadata: AuthoringMetadata,
    /// Optional script configuration.
    pub scripts: Option<AuthoringScripts>,
}

/// Inspected source mod project with deterministic content fingerprint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceModProject {
    /// Canonical directory of the source mod.
    pub directory: PathBuf,
    /// Parsed `mod.toml` manifest.
    pub manifest: AuthoringManifest,
    /// Filesystem-safe project cache key (`<mod_id>-<dir_hash_prefix>`).
    pub project_key: String,
    /// Lowercase 64-hex SHA-256 fingerprint of `mod.toml` and all files under `scripts/`.
    pub fingerprint: String,
    /// Fingerprint of the exact TypeScript compiler inputs, when applicable.
    pub typescript_fingerprint: Option<String>,
}

/// Inspect and validate a source mod directory, computing its deterministic content fingerprint.
pub fn inspect_source_project(mod_dir: &Path) -> Result<SourceModProject, AuthoringError> {
    if !mod_dir.exists() {
        return Err(AuthoringError::InvalidProject(format!(
            "mod directory does not exist: {}",
            mod_dir.display()
        )));
    }
    let meta = fs::symlink_metadata(mod_dir)?;
    if is_reparse(&meta) || !meta.is_dir() {
        return Err(AuthoringError::InvalidProject(
            "mod directory must be an ordinary non-symlink directory".to_string(),
        ));
    }
    let canonical_dir = fs::canonicalize(mod_dir)?;
    let mod_toml_path = canonical_dir.join("mod.toml");
    let mod_toml_meta = fs::symlink_metadata(&mod_toml_path).map_err(|_| {
        AuthoringError::InvalidProject("missing mod.toml in source mod directory".to_string())
    })?;
    if is_reparse(&mod_toml_meta) || !mod_toml_meta.is_file() {
        return Err(AuthoringError::InvalidProject(
            "mod.toml must be an ordinary file".to_string(),
        ));
    }

    let mod_toml_bytes = fs::read(&mod_toml_path)?;
    let mod_toml_text = std::str::from_utf8(&mod_toml_bytes)
        .map_err(|_| AuthoringError::InvalidProject("mod.toml is not valid UTF-8".to_string()))?;
    let manifest: AuthoringManifest = toml::from_str(mod_toml_text)
        .map_err(|e| AuthoringError::InvalidProject(format!("invalid mod.toml: {e}")))?;

    if manifest.schema_version != 2 || manifest.format != "simoder.authoring" {
        return Err(AuthoringError::InvalidProject(
            "mod.toml requires schemaVersion = 2 and format = \"simoder.authoring\"".to_string(),
        ));
    }
    if manifest.metadata.id.is_empty()
        || !manifest
            .metadata
            .id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | '-'))
    {
        return Err(AuthoringError::InvalidProject(format!(
            "invalid metadata.id: {}",
            manifest.metadata.id
        )));
    }

    let mut file_digests: BTreeMap<String, String> = BTreeMap::new();
    file_digests.insert(
        "mod.toml".to_string(),
        hex::encode(Sha256::digest(&mod_toml_bytes)),
    );

    if let Some(scripts) = &manifest.scripts {
        if !matches!(
            scripts.language.as_str(),
            "luau" | "typescript" | "javascript"
        ) {
            return Err(AuthoringError::InvalidProject(format!(
                "unsupported scripts.language: {}",
                scripts.language
            )));
        }
        validate_relative_script_path(&scripts.entry)?;
        if !scripts.entry.starts_with("scripts/") {
            return Err(AuthoringError::InvalidProject(
                "scripts.entry must reside under scripts/".to_string(),
            ));
        }
        let expected_ext = match scripts.language.as_str() {
            "luau" => ".luau",
            "typescript" => ".ts",
            "javascript" => ".js",
            _ => unreachable!(),
        };
        if !scripts.entry.ends_with(expected_ext)
            && !(scripts.language == "typescript" && scripts.entry.ends_with(".tsx"))
        {
            return Err(AuthoringError::InvalidProject(format!(
                "scripts.entry '{}' must end with '{expected_ext}' for language '{}'",
                scripts.entry, scripts.language
            )));
        }

        let entry_full = canonical_dir.join(&scripts.entry);
        if !entry_full.is_file() {
            return Err(AuthoringError::InvalidProject(format!(
                "missing entry script: {}",
                scripts.entry
            )));
        }

        let scripts_dir = canonical_dir.join("scripts");
        let entries = WalkDir::new(&scripts_dir)
            .follow_links(false)
            .into_iter()
            .filter_entry(|entry| {
                if entry.depth() == 0 {
                    return true;
                }
                entry.file_name().to_str().is_none_or(|name| {
                    if cfg!(windows) {
                        !name.eq_ignore_ascii_case(".git")
                            && !name.eq_ignore_ascii_case("node_modules")
                    } else {
                        !matches!(name, ".git" | "node_modules")
                    }
                })
            });
        for entry in entries {
            let entry =
                entry.map_err(|e| AuthoringError::InvalidProject(format!("walk error: {e}")))?;
            if is_reparse(&fs::symlink_metadata(entry.path())?) {
                return Err(AuthoringError::InvalidProject(
                    "symlinks inside scripts/ are refused".to_string(),
                ));
            }
            if entry.file_type().is_file() {
                let rel = entry
                    .path()
                    .strip_prefix(&canonical_dir)
                    .map_err(|_| {
                        AuthoringError::InvalidProject("path outside mod root".to_string())
                    })?
                    .to_string_lossy()
                    .replace('\\', "/");
                validate_relative_script_path(&rel)?;
                let metadata = fs::symlink_metadata(entry.path())?;
                if !metadata.is_file() || metadata.len() > MAX_SCRIPT_BYTES as u64 {
                    return Err(AuthoringError::InvalidProject(format!(
                        "script file exceeds 8 MiB or is not ordinary: {rel}"
                    )));
                }
                let mut data = Vec::new();
                fs::File::open(entry.path())?
                    .take(MAX_SCRIPT_BYTES as u64 + 1)
                    .read_to_end(&mut data)?;
                if data.len() > MAX_SCRIPT_BYTES {
                    return Err(AuthoringError::InvalidProject(format!(
                        "script file exceeds 8 MiB: {rel}"
                    )));
                }
                file_digests.insert(rel, hex::encode(Sha256::digest(&data)));
            }
        }
    }

    let mut hasher = Sha256::new();
    let typescript_fingerprint = if let Some(script) = manifest
        .scripts
        .as_ref()
        .filter(|script| script.language == "typescript")
    {
        let fingerprint = simoder_typescript::source_fingerprint(&canonical_dir, &script.entry)
            .map_err(|error| AuthoringError::InvalidProject(error.to_string()))?;
        hasher.update(fingerprint.as_bytes());
        hasher.update(b"\0");
        Some(fingerprint)
    } else {
        None
    };
    for (rel, sha) in &file_digests {
        hasher.update(rel.as_bytes());
        hasher.update(b"\0");
        hasher.update(sha.as_bytes());
        hasher.update(b"\n");
    }
    let fingerprint = hex::encode(hasher.finalize());
    let dir_hash = hex::encode(Sha256::digest(
        canonical_dir
            .to_string_lossy()
            .to_ascii_lowercase()
            .as_bytes(),
    ));
    let project_key = format!("{}-{}", manifest.metadata.id, &dir_hash[..12]);

    Ok(SourceModProject {
        directory: canonical_dir,
        manifest,
        project_key,
        fingerprint,
        typescript_fingerprint,
    })
}

/// Ensure a relative script path contains no `..`, `.`, leading slash, or Windows special characters.
pub fn validate_relative_script_path(rel: &str) -> Result<(), AuthoringError> {
    if rel.is_empty() || rel.starts_with('/') || rel.starts_with('\\') || rel.contains('\\') {
        return Err(AuthoringError::InvalidProject(format!(
            "noncanonical relative path: {rel}"
        )));
    }
    for comp in Path::new(rel).components() {
        if !matches!(comp, Component::Normal(_)) {
            return Err(AuthoringError::InvalidProject(format!(
                "path traversal component refused: {rel}"
            )));
        }
    }
    Ok(())
}
