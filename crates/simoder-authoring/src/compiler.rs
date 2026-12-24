#![forbid(unsafe_code)]

//! Luau bytecode compiler, offline TypeScript-to-JavaScript (`TS -> JS`) pipeline runner,
//! cache generation publisher, and outside-game `--check` lifecycle verifier.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use mlua::{Lua, Table as LuaTable, chunk::Compiler as LuauCompiler};
use parking_lot::Mutex;
use rquickjs::{
    Context as JsContext, Function as JsFunction, Object as JsObject, Runtime as JsRuntime,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use walkdir::WalkDir;

use crate::project::{
    AuthoringError, MAX_SCRIPT_BYTES, SourceModProject, inspect_source_project, is_reparse,
};

/// Published cache generation metadata (`generation.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GenerationDescriptor {
    /// Descriptor schema version (`1`).
    #[serde(rename = "schemaVersion")]
    pub schema_version: u32,
    /// Deterministic source project fingerprint (`64` lowercase hex chars).
    #[serde(rename = "sourceFingerprint")]
    pub source_fingerprint: String,
    /// Script runtime language (`"luau"` or `"javascript"`).
    pub language: String,
    /// SHA-256 of `script.luau.bin` for Luau mods.
    #[serde(rename = "bytecodeSha256", skip_serializing_if = "Option::is_none")]
    pub bytecode_sha256: Option<String>,
    /// SHA-256 of `script.js` for TypeScript/JavaScript mods.
    #[serde(rename = "scriptSha256", skip_serializing_if = "Option::is_none")]
    pub script_sha256: Option<String>,
    /// SHA-256 of `script.js.map` V3 source map for TypeScript mods.
    #[serde(rename = "sourceMapSha256", skip_serializing_if = "Option::is_none")]
    pub source_map_sha256: Option<String>,
    /// Compiled Luau submodule payloads (`modules/<sha256>.bin`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modules: Vec<CompiledModuleEntry>,
}

/// One compiled Luau module entry inside `generation.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompiledModuleEntry {
    /// Canonical relative path (`scripts/...`).
    pub name: String,
    /// Relative payload path inside the generation directory (`modules/<sha256>.bin`).
    pub payload: String,
    /// SHA-256 digest of the compiled bytecode.
    pub sha256: String,
}

/// Build an immutable content-addressed mod generation into `<mods/cache>/<projectKey>/<fingerprint>`.
///
/// Never modifies the source mod directory and never downloads dependencies.
pub fn build_mod_generation(mod_dir: &Path, cache_dir: &Path) -> Result<PathBuf, AuthoringError> {
    let source = inspect_source_project(mod_dir)?;
    let parent_dir = source.directory.parent().ok_or_else(|| {
        AuthoringError::InvalidCachePath("source directory has no parent".to_string())
    })?;
    let expected_cache = parent_dir.join("cache");
    if normalize_case_path(cache_dir) != normalize_case_path(&expected_cache) {
        return Err(AuthoringError::InvalidCachePath(
            "Cache must be mods/cache outside source project".to_string(),
        ));
    }

    ensure_cache_directory(&expected_cache)?;
    let project_cache = expected_cache.join(&source.project_key);
    ensure_cache_directory(&project_cache)?;
    let generation_dir = project_cache.join(&source.fingerprint);
    if generation_dir.exists() {
        validate_cached_generation(&generation_dir, &source)?;
        return Ok(generation_dir);
    }

    let staging_temp = TempDir::new_in(&project_cache)?;
    let staging = staging_temp.path();

    let scripts = source.manifest.scripts.as_ref().ok_or_else(|| {
        AuthoringError::InvalidProject("mod has no [scripts] section to build".to_string())
    })?;

    let descriptor = match scripts.language.as_str() {
        "luau" => compile_luau_project(
            &source.directory,
            &scripts.entry,
            &source.fingerprint,
            staging,
        )?,
        "typescript" => compile_typescript_project(
            &source.directory,
            &scripts.entry,
            &source.fingerprint,
            staging,
            source.typescript_fingerprint.as_deref().ok_or_else(|| {
                AuthoringError::InvalidProject("TypeScript fingerprint missing".into())
            })?,
        )?,
        "javascript" => compile_javascript_project(
            &source.directory,
            &scripts.entry,
            &source.fingerprint,
            staging,
        )?,
        other => {
            return Err(AuthoringError::InvalidProject(format!(
                "unsupported language: {other}"
            )));
        }
    };

    if inspect_source_project(mod_dir)?.fingerprint != source.fingerprint {
        return Err(AuthoringError::CompilationFailed(
            "Source changed during build; publication cancelled".to_string(),
        ));
    }

    let descriptor_toml = toml::to_string(&descriptor)
        .map_err(|e| AuthoringError::CompilationFailed(e.to_string()))?;
    fs::write(staging.join("generation.toml"), descriptor_toml)?;

    let staging_owned = staging_temp.keep();
    match fs::rename(&staging_owned, &generation_dir) {
        Ok(()) => Ok(generation_dir),
        Err(err) => {
            let _ = fs::remove_dir_all(&staging_owned);
            if generation_dir.exists() {
                validate_cached_generation(&generation_dir, &source)?;
                Ok(generation_dir)
            } else {
                Err(AuthoringError::Io(err))
            }
        }
    }
}

/// Reject incomplete or modified cached generations before returning them to callers.
fn validate_cached_generation(
    path: &Path,
    source: &SourceModProject,
) -> Result<(), AuthoringError> {
    let fail = |message: &str| {
        AuthoringError::CompilationFailed(format!("invalid cached generation: {message}"))
    };
    let meta = fs::symlink_metadata(path).map_err(|error| fail(&error.to_string()))?;
    if !meta.is_dir() || is_reparse(&meta) {
        return Err(fail("generation is not an ordinary directory"));
    }
    let read = |relative: &Path, limit: u64| -> Result<Vec<u8>, AuthoringError> {
        if relative
            .components()
            .any(|component| !matches!(component, std::path::Component::Normal(_)))
        {
            return Err(fail("invalid cached artifact path"));
        }
        let mut full = path.to_path_buf();
        let mut components = relative.components().peekable();
        while let Some(component) = components.next() {
            full.push(component.as_os_str());
            let metadata = fs::symlink_metadata(&full).map_err(|error| fail(&error.to_string()))?;
            if is_reparse(&metadata) || (components.peek().is_some() && !metadata.is_dir()) {
                return Err(fail(
                    "cached artifact path contains a link or non-directory",
                ));
            }
            if components.peek().is_none() && (!metadata.is_file() || metadata.len() > limit) {
                return Err(fail("cached artifact is invalid or too large"));
            }
        }
        let mut bytes = Vec::new();
        fs::File::open(full)
            .and_then(|file| file.take(limit + 1).read_to_end(&mut bytes))
            .map_err(|error| fail(&error.to_string()))?;
        if bytes.len() as u64 > limit {
            return Err(fail("cached artifact is too large"));
        }
        Ok(bytes)
    };
    let descriptor = read(Path::new("generation.toml"), 256 * 1024)?;
    let descriptor: GenerationDescriptor = toml::from_str(
        std::str::from_utf8(&descriptor).map_err(|_| fail("descriptor is not UTF-8"))?,
    )
    .map_err(|error| fail(&error.to_string()))?;
    if descriptor.schema_version != 1 || descriptor.source_fingerprint != source.fingerprint {
        return Err(fail("descriptor fingerprint or schema mismatch"));
    }
    let check = |file: &Path, expected: Option<&str>, limit: u64| -> Result<(), AuthoringError> {
        let expected = expected.ok_or_else(|| fail("missing artifact hash"))?;
        let bytes = read(file, limit)?;
        if bytes.is_empty() || hex::encode(Sha256::digest(bytes)) != expected {
            return Err(fail("artifact hash mismatch"));
        }
        Ok(())
    };
    match (
        source
            .manifest
            .scripts
            .as_ref()
            .map(|script| script.language.as_str()),
        descriptor.language.as_str(),
    ) {
        (Some("typescript"), "javascript") => {
            check(
                Path::new("script.js"),
                descriptor.script_sha256.as_deref(),
                MAX_SCRIPT_BYTES as u64,
            )?;
            check(
                Path::new("script.js.map"),
                descriptor.source_map_sha256.as_deref(),
                (MAX_SCRIPT_BYTES * 4) as u64,
            )?;
            let script = source
                .manifest
                .scripts
                .as_ref()
                .ok_or_else(|| fail("script configuration missing"))?;
            let bundle = simoder_typescript::compile(&source.directory, &script.entry)
                .map_err(|error| fail(&error.to_string()))?;
            let source_map = source_map_for_script(&bundle.source_map)
                .map_err(|error| fail(&error.to_string()))?;
            if source.typescript_fingerprint.as_deref() != Some(bundle.fingerprint.as_str())
                || hex::encode(Sha256::digest(bundle.javascript.as_bytes()))
                    != descriptor.script_sha256.as_deref().unwrap_or_default()
                || hex::encode(Sha256::digest(source_map.as_bytes()))
                    != descriptor.source_map_sha256.as_deref().unwrap_or_default()
                || inspect_source_project(&source.directory)?.fingerprint != source.fingerprint
            {
                return Err(fail(
                    "cached TypeScript output does not match the current compiler inputs",
                ));
            }
        }
        (Some("javascript"), "javascript") => check(
            Path::new("script.js"),
            descriptor.script_sha256.as_deref(),
            MAX_SCRIPT_BYTES as u64,
        )?,
        (Some("luau"), "luau") => {
            check(
                Path::new("script.luau.bin"),
                descriptor.bytecode_sha256.as_deref(),
                MAX_SCRIPT_BYTES as u64,
            )?;
            for module in &descriptor.modules {
                let expected_path = format!("modules/{}.bin", module.sha256);
                if module.payload != expected_path {
                    return Err(fail("invalid module payload path"));
                }
                check(
                    Path::new(&module.payload),
                    Some(&module.sha256),
                    MAX_SCRIPT_BYTES as u64,
                )?;
            }
        }
        _ => return Err(fail("script language mismatch")),
    }
    Ok(())
}

/// Create a cache directory or reject an existing link or junction.
fn ensure_cache_directory(path: &Path) -> Result<(), AuthoringError> {
    match fs::create_dir(path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error.into()),
    }
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_dir() || is_reparse(&metadata) {
        return Err(AuthoringError::InvalidCachePath(
            "cache path must be an ordinary directory".into(),
        ));
    }
    Ok(())
}

/// Exercise a script-only mod's lifecycle (`onEnable`, `onTick(0.05)`, `onDisable`) outside the game.
///
/// Returns the log lines emitted via `simoder.log(...)`.
pub fn check_mod_project(mod_dir: &Path) -> Result<Vec<String>, AuthoringError> {
    let source = inspect_source_project(mod_dir)?;
    let scripts = source.manifest.scripts.as_ref().ok_or_else(|| {
        AuthoringError::LifecycleCheckFailed("--check executes only script-only mods".to_string())
    })?;

    match scripts.language.as_str() {
        "luau" => {
            let entry_code = fs::read_to_string(source.directory.join(&scripts.entry))?;
            run_luau_lifecycle_check(&source.manifest.metadata.id, &entry_code)
        }
        "typescript" => {
            let bundle = simoder_typescript::compile(&source.directory, &scripts.entry)
                .map_err(|error| AuthoringError::CompilationFailed(error.to_string()))?;
            run_quickjs_lifecycle_check(&source.manifest.metadata.id, &bundle.javascript)
        }
        "javascript" => {
            let js_code = fs::read_to_string(source.directory.join(&scripts.entry))?;
            run_quickjs_lifecycle_check(&source.manifest.metadata.id, &js_code)
        }
        other => Err(AuthoringError::LifecycleCheckFailed(format!(
            "unsupported script language: {other}"
        ))),
    }
}

/// Compile a Luau entry script into Luau 0.654 bytecode with debug symbols preserved.
pub fn compile_luau_source(source: &str) -> Result<Vec<u8>, AuthoringError> {
    let compiler = LuauCompiler::new()
        .set_optimization_level(1)
        .set_debug_level(1)
        .set_mutable_globals(["require".to_string()]);
    let bytecode = compiler
        .compile(source)
        .map_err(|e| AuthoringError::CompilationFailed(e.to_string()))?;
    if bytecode.is_empty() || bytecode.len() > MAX_SCRIPT_BYTES {
        return Err(AuthoringError::CompilationFailed(
            "Luau bytecode output out of bounds".to_string(),
        ));
    }
    Ok(bytecode)
}

fn compile_luau_project(
    mod_dir: &Path,
    entry_rel: &str,
    fingerprint: &str,
    staging: &Path,
) -> Result<GenerationDescriptor, AuthoringError> {
    let entry_text = fs::read_to_string(mod_dir.join(entry_rel))?;
    let entry_bytecode = compile_luau_source(&entry_text)?;
    fs::write(staging.join("script.luau.bin"), &entry_bytecode)?;
    let entry_sha = hex::encode(Sha256::digest(&entry_bytecode));

    let modules_dir = staging.join("modules");
    fs::create_dir_all(&modules_dir)?;
    let mut total_bytes = entry_bytecode.len();
    let mut modules = Vec::new();

    for item in WalkDir::new(mod_dir.join("scripts")).follow_links(false) {
        let item = item.map_err(|e| AuthoringError::CompilationFailed(e.to_string()))?;
        if !item.file_type().is_file() {
            continue;
        }
        if item.path().extension().and_then(|s| s.to_str()) != Some("luau") {
            continue;
        }
        let rel = item
            .path()
            .strip_prefix(mod_dir)
            .map_err(|e| AuthoringError::CompilationFailed(e.to_string()))?
            .to_string_lossy()
            .replace('\\', "/");
        let text = fs::read_to_string(item.path())?;
        let compiled = compile_luau_source(&text)?;
        total_bytes += compiled.len();
        if total_bytes > MAX_SCRIPT_BYTES {
            return Err(AuthoringError::CompilationFailed(
                "Compiled scripts exceed 8 MiB".to_string(),
            ));
        }
        let name_hash = hex::encode(Sha256::digest(rel.as_bytes()));
        let payload = format!("modules/{name_hash}.bin");
        fs::write(staging.join(&payload), &compiled)?;
        modules.push(CompiledModuleEntry {
            name: rel,
            payload,
            sha256: hex::encode(Sha256::digest(&compiled)),
        });
    }
    modules.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(GenerationDescriptor {
        schema_version: 1,
        source_fingerprint: fingerprint.to_string(),
        language: "luau".to_string(),
        bytecode_sha256: Some(entry_sha),
        script_sha256: None,
        source_map_sha256: None,
        modules,
    })
}

fn compile_typescript_project(
    mod_dir: &Path,
    entry_rel: &str,
    fingerprint: &str,
    staging: &Path,
    expected: &str,
) -> Result<GenerationDescriptor, AuthoringError> {
    let out_js = staging.join("script.js");
    let out_map = staging.join("script.js.map");
    let bundle = simoder_typescript::compile(mod_dir, entry_rel)
        .map_err(|error| AuthoringError::CompilationFailed(error.to_string()))?;
    if bundle.fingerprint != expected {
        return Err(AuthoringError::CompilationFailed(
            "TypeScript inputs changed during build".into(),
        ));
    }
    let source_map = source_map_for_script(&bundle.source_map)?;
    fs::write(&out_js, bundle.javascript)?;
    fs::write(&out_map, source_map)?;

    let js_bytes = fs::read(&out_js).map_err(|_| {
        AuthoringError::CompilationFailed("TS->JS compiler did not produce script.js".to_string())
    })?;
    let map_bytes = fs::read(&out_map).map_err(|_| {
        AuthoringError::CompilationFailed(
            "TS->JS compiler did not produce script.js.map".to_string(),
        )
    })?;
    if js_bytes.is_empty() || js_bytes.len() > MAX_SCRIPT_BYTES {
        return Err(AuthoringError::CompilationFailed(
            "Compiled script.js size out of bounds".to_string(),
        ));
    }

    let js_text = std::str::from_utf8(&js_bytes)
        .map_err(|_| AuthoringError::CompilationFailed("script.js is not UTF-8".to_string()))?;
    // Verify QuickJS can parse and evaluate the bundle
    run_quickjs_syntax_check(js_text)?;

    Ok(GenerationDescriptor {
        schema_version: 1,
        source_fingerprint: fingerprint.to_string(),
        language: "javascript".to_string(),
        bytecode_sha256: None,
        script_sha256: Some(hex::encode(Sha256::digest(&js_bytes))),
        source_map_sha256: Some(hex::encode(Sha256::digest(&map_bytes))),
        modules: Vec::new(),
    })
}

/// Bind a shared-compiler V3 source map to the published `script.js` artifact.
///
/// The shared Rust compiler emits V3 maps without a generated `file` field;
/// the authoring package publishes every TypeScript bundle as `script.js`, so
/// it records that name before hashing and writing `script.js.map`.
fn source_map_for_script(source_map: &str) -> Result<String, AuthoringError> {
    let mut map: serde_json::Value = serde_json::from_str(source_map).map_err(|error| {
        AuthoringError::CompilationFailed(format!("invalid TypeScript source map: {error}"))
    })?;
    let object = map.as_object_mut().ok_or_else(|| {
        AuthoringError::CompilationFailed("TypeScript source map must be a JSON object".to_string())
    })?;
    if object.get("version").and_then(serde_json::Value::as_u64) != Some(3) {
        return Err(AuthoringError::CompilationFailed(
            "TypeScript compiler did not emit a V3 source map".to_string(),
        ));
    }
    object.insert(
        "file".to_string(),
        serde_json::Value::String("script.js".to_string()),
    );
    serde_json::to_string(&map).map_err(|error| {
        AuthoringError::CompilationFailed(format!("cannot encode TypeScript source map: {error}"))
    })
}

fn compile_javascript_project(
    mod_dir: &Path,
    entry_rel: &str,
    fingerprint: &str,
    staging: &Path,
) -> Result<GenerationDescriptor, AuthoringError> {
    let js_bytes = fs::read(mod_dir.join(entry_rel))?;
    if js_bytes.is_empty() || js_bytes.len() > MAX_SCRIPT_BYTES {
        return Err(AuthoringError::CompilationFailed(
            "JavaScript entry size out of bounds".to_string(),
        ));
    }
    let js_text = std::str::from_utf8(&js_bytes)
        .map_err(|_| AuthoringError::CompilationFailed("entry is not UTF-8".to_string()))?;
    run_quickjs_syntax_check(js_text)?;
    fs::write(staging.join("script.js"), &js_bytes)?;

    Ok(GenerationDescriptor {
        schema_version: 1,
        source_fingerprint: fingerprint.to_string(),
        language: "javascript".to_string(),
        bytecode_sha256: None,
        script_sha256: Some(hex::encode(Sha256::digest(&js_bytes))),
        source_map_sha256: None,
        modules: Vec::new(),
    })
}

fn run_luau_lifecycle_check(
    mod_id: &str,
    source_code: &str,
) -> Result<Vec<String>, AuthoringError> {
    let lua = Lua::new();
    let logs: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let logs_clone = Arc::clone(&logs);

    let simoder = lua
        .create_table()
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
    simoder
        .set("apiVersion", 1)
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
    simoder
        .set("modId", mod_id)
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;

    let log_fn = lua
        .create_function(move |_, msg: String| {
            logs_clone.lock().push(msg);
            Ok(())
        })
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
    simoder
        .set("log", log_fn)
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;

    let time_fn = lua
        .create_function(|_, ()| Ok(0.05f64))
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
    simoder
        .set("time", time_fn)
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;

    let cap_fn = lua
        .create_function(|_, _cap: String| Ok(false))
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
    simoder
        .set("hasCapability", cap_fn)
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;

    let props = lua
        .create_table()
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
    props
        .set(
            "getFloat",
            lua.create_function(|_, (_res, _prop): (String, mlua::Value)| Ok(mlua::Value::Nil))
                .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?,
        )
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
    props
        .set(
            "setFloat",
            lua.create_function(|_, (_res, _prop, _val): (String, mlua::Value, f64)| Ok(()))
                .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?,
        )
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
    props
        .set(
            "clearFloat",
            lua.create_function(|_, (_res, _prop): (String, mlua::Value)| Ok(()))
                .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?,
        )
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
    simoder
        .set("props", props)
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;

    lua.globals()
        .set("simoder", simoder)
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
    lua.sandbox(true)
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;

    let exports: LuaTable = lua
        .load(source_code)
        .eval()
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;

    if let Ok(on_enable) = exports.get::<mlua::Function>("onEnable") {
        on_enable
            .call::<()>(())
            .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
    }
    if let Ok(on_tick) = exports.get::<mlua::Function>("onTick") {
        on_tick
            .call::<()>(0.05f64)
            .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
    }
    if let Ok(on_disable) = exports.get::<mlua::Function>("onDisable") {
        on_disable
            .call::<()>(())
            .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
    }

    let captured = logs.lock().clone();
    Ok(captured)
}

fn run_quickjs_syntax_check(js_code: &str) -> Result<(), AuthoringError> {
    let runtime =
        JsRuntime::new().map_err(|error| AuthoringError::CompilationFailed(error.to_string()))?;
    runtime.set_memory_limit(128 * 1024 * 1024);
    let context = JsContext::full(&runtime)
        .map_err(|error| AuthoringError::CompilationFailed(error.to_string()))?;
    context.with(|ctx| {
        use rquickjs::function::Constructor;
        let constructor: Constructor<'_> = ctx
            .globals()
            .get("Function")
            .map_err(|error| AuthoringError::CompilationFailed(error.to_string()))?;
        let _: JsFunction<'_> = constructor
            .construct(("exports", "require", "module", js_code))
            .map_err(|error| AuthoringError::CompilationFailed(error.to_string()))?;
        Ok(())
    })
}

fn run_quickjs_lifecycle_check(mod_id: &str, js_code: &str) -> Result<Vec<String>, AuthoringError> {
    let rt = JsRuntime::new().map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
    rt.set_memory_limit(8 * 1024 * 1024);
    let ctx =
        JsContext::full(&rt).map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
    let logs: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let logs_clone = Arc::clone(&logs);
    let mod_id_owned = mod_id.to_string();

    ctx.with(|ctx| -> Result<(), AuthoringError> {
        let globals = ctx.globals();
        let simoder = JsObject::new(ctx.clone())
            .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
        simoder
            .set("apiVersion", 1)
            .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
        simoder
            .set("modId", mod_id_owned)
            .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;

        let log_fn = JsFunction::new(ctx.clone(), move |msg: String| {
            logs_clone.lock().push(msg);
        })
        .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
        simoder
            .set("log", log_fn)
            .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
        simoder
            .set(
                "time",
                JsFunction::new(ctx.clone(), || 0.05f64)
                    .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?,
            )
            .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
        simoder
            .set(
                "hasCapability",
                JsFunction::new(ctx.clone(), |_cap: String| false)
                    .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?,
            )
            .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;

        let props = JsObject::new(ctx.clone())
            .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
        props
            .set(
                "getFloat",
                JsFunction::new(ctx.clone(), |_res: String| Option::<f64>::None)
                    .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?,
            )
            .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
        props
            .set(
                "setFloat",
                JsFunction::new(
                    ctx.clone(),
                    |_res: String, _prop: rquickjs::Value<'_>, _val: f64| {},
                )
                .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?,
            )
            .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
        props
            .set(
                "clearFloat",
                JsFunction::new(ctx.clone(), |_res: String, _prop: rquickjs::Value<'_>| {})
                    .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?,
            )
            .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
        simoder
            .set("props", props)
            .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;

        globals
            .set("simoder", simoder)
            .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;

        ctx.eval::<(), _>(js_code)
            .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;

        if let Ok(on_enable) = globals.get::<_, JsFunction<'_>>("onEnable") {
            on_enable
                .call::<_, ()>(())
                .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
        }
        if let Ok(on_tick) = globals.get::<_, JsFunction<'_>>("onTick") {
            on_tick
                .call::<_, ()>((0.05f64,))
                .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
        }
        if let Ok(on_disable) = globals.get::<_, JsFunction<'_>>("onDisable") {
            on_disable
                .call::<_, ()>(())
                .map_err(|e| AuthoringError::LifecycleCheckFailed(e.to_string()))?;
        }
        Ok(())
    })?;

    let captured = logs.lock().clone();
    Ok(captured)
}

/// Normalize a path for case-insensitive cache-location comparison.
///
/// Resolves the longest existing ancestor so a cache directory that has not been
/// created yet still compares equal through short-name or junction aliases.
fn normalize_case_path(path: &Path) -> String {
    canonicalize_existing_ancestor(path)
        .to_string_lossy()
        .replace('/', "\\")
        .trim_start_matches(r"\\?\")
        .trim_end_matches('\\')
        .to_ascii_lowercase()
}

/// Canonicalize the longest existing prefix of `path` and append missing trailing components.
fn canonicalize_existing_ancestor(path: &Path) -> PathBuf {
    let mut existing = path.to_path_buf();
    let mut missing: Vec<PathBuf> = Vec::new();
    loop {
        if let Ok(mut canonical) = fs::canonicalize(&existing) {
            for component in missing.iter().rev() {
                canonical.push(component);
            }
            return canonical;
        }
        match (existing.file_name(), existing.parent()) {
            (Some(name), Some(parent)) => {
                missing.push(PathBuf::from(name));
                existing = parent.to_path_buf();
            }
            _ => return path.to_path_buf(),
        }
    }
}
