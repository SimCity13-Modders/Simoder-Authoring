#![forbid(unsafe_code)]

//! Vendored `Simoder-SDK` declaration verifier and clean distribution stager
//! (ensuring `node_modules` and `tests` are never copied by the installer).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::Deserialize;
use sha2::{Digest, Sha256};
use walkdir::WalkDir;

use crate::project::AuthoringError;

/// Mapping from vendored path in `Simoder-Authoring` to canonical path in `Simoder-SDK`.
pub const VENDORED_SDK_FILES: &[(&str, &str)] = &[
    ("devtools/luau/simoder.d.luau", "Luau/simoder.d.luau"),
    ("devtools/luau/api.d.luau", "Luau/api.d.luau"),
    ("devtools/luau/README.md", "Luau/README.md"),
    ("devtools/luau/BASE_API.md", "Luau/BASE_API.md"),
    (
        "tools/scripts/typescript/simoder.d.ts",
        "TypeScript/simoder.d.ts",
    ),
];

/// Canonical `Simoder-SDK` package version whose declarations this repository vendors.
pub const VENDORED_SDK_VERSION: &str = "0.4.0";

#[derive(Debug, Deserialize)]
struct SdkManifestSubset {
    version: String,
    files: BTreeMap<String, String>,
}

/// Verify that all vendored SDK declaration files in `Simoder-Authoring`
/// exist and match the exact SHA-256 digests in `Simoder-SDK/sdk-manifest.json`.
pub fn verify_vendored_sdk_integrity(
    authoring_root: &Path,
    sdk_root: &Path,
) -> Result<(), AuthoringError> {
    let manifest_raw = fs::read_to_string(sdk_root.join("sdk-manifest.json"))
        .map_err(|e| AuthoringError::SdkIntegrityFailed(format!("missing SDK manifest: {e}")))?;
    let manifest: SdkManifestSubset = serde_json::from_str(&manifest_raw).map_err(|e| {
        AuthoringError::SdkIntegrityFailed(format!("invalid SDK manifest JSON: {e}"))
    })?;
    if manifest.version != VENDORED_SDK_VERSION {
        return Err(AuthoringError::SdkIntegrityFailed(format!(
            "unexpected SDK version: {}",
            manifest.version
        )));
    }

    for (vendored_rel, canonical_rel) in VENDORED_SDK_FILES {
        let vendored_path = authoring_root.join(vendored_rel);
        if !vendored_path.is_file() {
            return Err(AuthoringError::SdkIntegrityFailed(format!(
                "Missing pinned SDK artifact: {vendored_rel}"
            )));
        }
        let canonical_path = sdk_root.join(canonical_rel);
        if !canonical_path.is_file() {
            return Err(AuthoringError::SdkIntegrityFailed(format!(
                "Missing canonical SDK artifact: {canonical_rel}"
            )));
        }
        let vendored_bytes = fs::read(&vendored_path)?;
        let canonical_bytes = fs::read(&canonical_path)?;
        let vendored_sha = hex::encode(Sha256::digest(&vendored_bytes));
        let expected_sha = manifest.files.get(*canonical_rel).ok_or_else(|| {
            AuthoringError::SdkIntegrityFailed(format!(
                "SDK manifest missing entry for {canonical_rel}"
            ))
        })?;
        if vendored_bytes != canonical_bytes || !vendored_sha.eq_ignore_ascii_case(expected_sha) {
            return Err(AuthoringError::SdkIntegrityFailed(format!(
                "Modified pinned SDK artifact: {vendored_rel}"
            )));
        }
    }

    Ok(())
}

/// Stage the distributable Authoring package into `stage_dir`, explicitly excluding
/// `node_modules` and `tests` from `toolchains/typescript`.
pub fn stage_authoring_distribution(
    authoring_root: &Path,
    stage_dir: &Path,
) -> Result<BTreeMap<String, String>, AuthoringError> {
    fs::create_dir_all(stage_dir)?;
    let mut staged_hashes = BTreeMap::new();

    // 1. Luau declarations
    for (local, canonical) in VENDORED_SDK_FILES {
        if canonical.starts_with("Luau/") {
            copy_and_record(
                authoring_root.join(local),
                stage_dir,
                canonical,
                &mut staged_hashes,
            )?;
        }
    }

    // 2. VSCode snippets
    for file in ["package.json", "snippets.json", "README.md"] {
        let rel = format!("VSCode/{file}");
        copy_and_record(
            authoring_root.join("devtools/vscode").join(file),
            stage_dir,
            &rel,
            &mut staged_hashes,
        )?;
    }
    copy_and_record(
        authoring_root.join("LICENSE"),
        stage_dir,
        "VSCode/LICENSE",
        &mut staged_hashes,
    )?;

    // 3. Licenses
    for file in ["LICENSE", "THIRD_PARTY_NOTICES.md"] {
        let rel = format!("licenses/{file}");
        copy_and_record(
            authoring_root.join(file),
            stage_dir,
            &rel,
            &mut staged_hashes,
        )?;
    }

    // 4. TypeScript toolchain (explicitly excluding node_modules and tests)
    let ts_root = authoring_root.join("tools/scripts/typescript");
    for entry in WalkDir::new(&ts_root).follow_links(false) {
        let entry = entry.map_err(|e| AuthoringError::InvalidProject(e.to_string()))?;
        if !entry.file_type().is_file() {
            continue;
        }
        let rel_to_ts = entry
            .path()
            .strip_prefix(&ts_root)
            .map_err(|e| AuthoringError::InvalidProject(e.to_string()))?;
        if rel_to_ts
            .components()
            .any(|c| matches!(c.as_os_str().to_str(), Some("node_modules" | "tests")))
        {
            continue;
        }
        let target_rel = format!(
            "toolchains/typescript/{}",
            rel_to_ts.to_string_lossy().replace('\\', "/")
        );
        copy_and_record(
            entry.path().to_path_buf(),
            stage_dir,
            &target_rel,
            &mut staged_hashes,
        )?;
    }

    // 5. Starter mod templates
    let templates_root = authoring_root.join("templates");
    if templates_root.is_dir() {
        for entry in WalkDir::new(&templates_root).follow_links(false) {
            let entry = entry.map_err(|e| AuthoringError::InvalidProject(e.to_string()))?;
            if !entry.file_type().is_file() {
                continue;
            }
            let rel_to_tpl = entry
                .path()
                .strip_prefix(&templates_root)
                .map_err(|e| AuthoringError::InvalidProject(e.to_string()))?;
            let target_rel = format!(
                "templates/{}",
                rel_to_tpl.to_string_lossy().replace('\\', "/")
            );
            copy_and_record(
                entry.path().to_path_buf(),
                stage_dir,
                &target_rel,
                &mut staged_hashes,
            )?;
        }
    }

    Ok(staged_hashes)
}

fn copy_and_record(
    src: std::path::PathBuf,
    stage_dir: &Path,
    target_rel: &str,
    hashes: &mut BTreeMap<String, String>,
) -> Result<(), AuthoringError> {
    let dst = stage_dir.join(target_rel);
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    let bytes = fs::read(&src)?;
    fs::write(&dst, &bytes)?;
    hashes.insert(target_rel.to_string(), hex::encode(Sha256::digest(&bytes)));
    Ok(())
}
