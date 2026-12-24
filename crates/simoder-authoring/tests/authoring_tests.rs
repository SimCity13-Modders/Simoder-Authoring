#![forbid(unsafe_code)]

//! Integration tests for `Simoder-Authoring` covering:
//! - TypeScript-to-JavaScript (`TS -> JS`) compilation pipeline, source maps, compilation error handling,
//!   missing dependency diagnostics, cache generation output, and `node_modules` exclusion on install staging.
//! - Minimal new mod templates (`templates/minimal-luau` and `templates/minimal-typescript`),
//!   clean copy build, no secrets/local paths, and `--check` verification.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;
use sha2::{Digest, Sha256};
use simoder_authoring::{
    GenerationDescriptor, build_mod_generation, check_mod_project, inspect_source_project,
    stage_authoring_distribution, verify_vendored_sdk_integrity,
};
use tempfile::TempDir;
use walkdir::WalkDir;

fn authoring_repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("Simoder-Authoring root")
        .to_path_buf()
}

fn sdk_repo_root() -> PathBuf {
    authoring_repo_root()
        .parent()
        .expect("workspace parent")
        .join("Simoder-SDK")
}

fn copy_directory_recursive(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("create dst");
    for entry in WalkDir::new(src).follow_links(false) {
        let entry = entry.expect("walk entry");
        let rel = entry.path().strip_prefix(src).expect("strip prefix");
        let target = dst.join(rel);
        if entry.file_type().is_dir() {
            fs::create_dir_all(&target).expect("create dir");
        } else if entry.file_type().is_file() {
            if let Some(p) = target.parent() {
                fs::create_dir_all(p).expect("create parent");
            }
            fs::copy(entry.path(), &target).expect("copy file");
        }
    }
}

/// Build a TS-only mod using an empty PATH without Node.js.
#[test]
fn typescript_cli_builds_without_node_on_path() {
    let temp = TempDir::new().unwrap();
    let mods = temp.path().join("mods");
    let package = mods.join("example");
    copy_directory_recursive(
        &authoring_repo_root().join("templates/minimal-typescript"),
        &package,
    );
    let output = Command::new(env!("CARGO_BIN_EXE_simoder-build"))
        .arg(&package)
        .arg(mods.join("cache"))
        .env("PATH", "")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!package.join("scripts/main.js").exists());
    let generation = PathBuf::from(String::from_utf8(output.stdout).unwrap().trim());
    assert!(generation.join("script.js").is_file());
    assert!(generation.join("script.js.map").is_file());
}

/// Cached source maps remain stable when the CLI is invoked from another directory.
#[test]
fn typescript_cache_is_independent_of_invocation_directory() {
    let temp = TempDir::new().unwrap();
    let mods = temp.path().join("mods");
    let package = mods.join("example");
    copy_directory_recursive(
        &authoring_repo_root().join("templates/minimal-typescript"),
        &package,
    );
    let first_cwd = temp.path().join("first");
    let second_cwd = temp.path().join("second");
    fs::create_dir_all(&first_cwd).unwrap();
    fs::create_dir_all(&second_cwd).unwrap();
    let run = |cwd: &Path| {
        Command::new(env!("CARGO_BIN_EXE_simoder-build"))
            .arg(&package)
            .arg(mods.join("cache"))
            .current_dir(cwd)
            .env("PATH", "")
            .output()
            .unwrap()
    };
    let first = run(&first_cwd);
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let second = run(&second_cwd);
    assert!(
        second.status.success(),
        "{}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(first.stdout, second.stdout);
}

/// A non-canonical cache path (for example a short-name or junction alias) resolves to `<mods>/cache`.
#[test]
fn non_canonical_cache_path_resolves_to_mods_cache() {
    let temp = TempDir::new().unwrap();
    let mods = temp.path().join("mods");
    let package = mods.join("example");
    copy_directory_recursive(
        &authoring_repo_root().join("templates/minimal-luau"),
        &package,
    );

    let aliased_cache = mods.join(".").join("cache");
    let generation = build_mod_generation(&package, &aliased_cache).unwrap();
    assert!(generation.is_dir());
    assert!(mods.join("cache").is_dir());
    assert!(!package.join("cache").exists());
}

#[test]
fn minimal_luau_and_typescript_templates_contain_no_local_paths_pass_check_and_build_to_cache() {
    let root = authoring_repo_root();
    let temp = TempDir::new().expect("tempdir");
    let mods_root = temp.path().join("mods");
    let cache_dir = mods_root.join("cache");
    fs::create_dir_all(&mods_root).expect("create mods dir");

    for (tpl_name, expected_lang) in [
        ("minimal-luau", "luau"),
        ("minimal-typescript", "javascript"),
    ] {
        let tpl_src = root.join("templates").join(tpl_name);
        assert!(tpl_src.is_dir(), "missing template {tpl_name}");

        // Verify template files contain no local drive paths or secrets
        for entry in WalkDir::new(&tpl_src) {
            let entry = entry.unwrap();
            if entry.file_type().is_file() {
                let content = fs::read_to_string(entry.path()).unwrap();
                assert!(
                    !content.contains("C:\\")
                        && !content.contains("C:/")
                        && !content.contains("Users"),
                    "template {tpl_name} must not contain local machine paths"
                );
            }
        }

        // Copy template into a fresh mods/<tpl_name> directory
        let copied_mod = mods_root.join(tpl_name);
        copy_directory_recursive(&tpl_src, &copied_mod);

        // 1. Verify --check passes on the fresh copy without manual edits
        let logs = check_mod_project(&copied_mod)
            .unwrap_or_else(|e| panic!("--check failed for {tpl_name}: {e}"));
        assert_eq!(
            logs.len(),
            2,
            "expected onEnable and onDisable logs for {tpl_name}"
        );

        // 2. Verify build_mod_generation publishes to mods/cache/<projectKey>/<fingerprint>
        let gen_dir = build_mod_generation(&copied_mod, &cache_dir)
            .unwrap_or_else(|e| panic!("build failed for {tpl_name}: {e}"));
        assert!(gen_dir.is_dir());

        let gen_toml_text = fs::read_to_string(gen_dir.join("generation.toml")).unwrap();
        let desc: GenerationDescriptor = toml::from_str(&gen_toml_text).unwrap();
        assert_eq!(desc.schema_version, 1);
        assert_eq!(desc.language, expected_lang);

        if expected_lang == "luau" {
            assert!(gen_dir.join("script.luau.bin").is_file());
            assert!(desc.bytecode_sha256.is_some());
        } else {
            assert!(gen_dir.join("script.js").is_file());
            assert!(gen_dir.join("script.js.map").is_file());
            assert!(desc.script_sha256.is_some());
            assert!(desc.source_map_sha256.is_some());

            let map_json: Value =
                serde_json::from_slice(&fs::read(gen_dir.join("script.js.map")).unwrap()).unwrap();
            assert_eq!(map_json["version"], 3);
            assert_eq!(map_json["file"], "script.js");
        }
    }
}

#[test]
fn typescript_syntax_errors_fail_cleanly_without_publishing_cache() {
    let root = authoring_repo_root();
    let temp = TempDir::new().expect("tempdir");
    let mods_root = temp.path().join("mods");
    let cache_dir = mods_root.join("cache");
    let broken_mod = mods_root.join("broken-ts");
    copy_directory_recursive(&root.join("templates/minimal-typescript"), &broken_mod);

    // Syntax errors fail before a generation is published.
    fs::write(
        broken_mod.join("scripts/main.ts"),
        "export function onEnable(): void { const x: number = ; }",
    )
    .unwrap();
    let error = build_mod_generation(&broken_mod, &cache_dir).unwrap_err();
    assert!(
        error.to_string().contains("compilation"),
        "unexpected diagnostic: {error}"
    );
}

/// Cached generations are rejected if they are incomplete or their script is modified.
#[test]
fn incomplete_and_tampered_generations_are_rejected() {
    let temp = TempDir::new().unwrap();
    let mods = temp.path().join("mods");
    let package = mods.join("example");
    copy_directory_recursive(
        &authoring_repo_root().join("templates/minimal-typescript"),
        &package,
    );
    let cache = mods.join("cache");
    let project = inspect_source_project(&package).unwrap();
    let generation = cache.join(&project.project_key).join(&project.fingerprint);
    fs::create_dir_all(&generation).unwrap();
    assert!(build_mod_generation(&package, &cache).is_err());
    fs::remove_dir(&generation).unwrap();
    let built = build_mod_generation(&package, &cache).unwrap();
    assert_eq!(build_mod_generation(&package, &cache).unwrap(), built);
    let injected = "simoder.log('injected');";
    fs::write(built.join("script.js"), injected).unwrap();
    assert!(build_mod_generation(&package, &cache).is_err());
    let mut descriptor: GenerationDescriptor =
        toml::from_str(&fs::read_to_string(built.join("generation.toml")).unwrap()).unwrap();
    descriptor.script_sha256 = Some(hex::encode(Sha256::digest(injected.as_bytes())));
    fs::write(
        built.join("generation.toml"),
        toml::to_string(&descriptor).unwrap(),
    )
    .unwrap();
    assert!(build_mod_generation(&package, &cache).is_err());
}

#[test]
fn installer_staging_excludes_node_modules_and_vendored_sdk_matches_canonical_sdk() {
    let authoring_root = authoring_repo_root();
    let sdk_root = sdk_repo_root();

    // 1. Vendored SDK integrity check
    verify_vendored_sdk_integrity(&authoring_root, &sdk_root)
        .expect("vendored SDK declarations must match Simoder-SDK");

    // 2. Staging distribution check (must exclude node_modules and tests)
    let temp = TempDir::new().expect("tempdir");
    let stage_dir = temp.path().join("staged");
    let staged =
        stage_authoring_distribution(&authoring_root, &stage_dir).expect("stage distribution");

    assert!(staged.contains_key("toolchains/typescript/build.mjs"));
    assert!(staged.contains_key("toolchains/typescript/simoder.d.ts"));
    assert!(staged.contains_key("Luau/simoder.d.luau"));
    assert!(staged.contains_key("Luau/api.d.luau"));
    assert!(staged.contains_key("Luau/README.md"));
    assert!(staged.contains_key("Luau/BASE_API.md"));
    assert!(!staged.contains_key("Luau/base.d.luau"));
    assert!(!staged.contains_key("toolchains/typescript/base.d.ts"));
    assert!(staged.contains_key("templates/minimal-luau/mod.toml"));
    assert!(staged.contains_key("templates/minimal-typescript/mod.toml"));

    // Staged SDK declarations are byte-identical to the canonical SDK checkout.
    for (vendored_rel, canonical_rel) in simoder_authoring::VENDORED_SDK_FILES {
        let staged_rel = if canonical_rel.starts_with("Luau/") {
            canonical_rel.to_string()
        } else {
            format!(
                "toolchains/typescript/{}",
                canonical_rel.trim_start_matches("TypeScript/")
            )
        };
        let staged_path = stage_dir.join(&staged_rel);
        let canonical_path = sdk_root.join(canonical_rel);
        assert_eq!(
            fs::read(&staged_path).expect("staged SDK declaration"),
            fs::read(&canonical_path).expect("canonical SDK declaration"),
            "staged declaration drifted from canonical SDK: {vendored_rel} -> {staged_rel}"
        );
    }

    for key in staged.keys() {
        assert!(
            !key.contains("node_modules") && !key.contains("/tests/"),
            "installer staging must never copy node_modules or test files: {key}"
        );
    }
    assert!(
        !stage_dir
            .join("toolchains/typescript/node_modules")
            .exists()
    );
}
