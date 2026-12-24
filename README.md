# Simoder-Authoring

[Simoder-Authoring](https://github.com/SimCity13-Modders/Simoder-Authoring) is the authoring toolchain for [Simoder](https://github.com/SimCity13-Modders/Simoder) mods: a pure-Rust mod compiler (`simoder-build.exe`), an offline TypeScript-to-JavaScript (`TS -> JS`, QuickJS ES2020) pipeline coordinator, a script lifecycle checker (`--check`), starter mod templates (`templates/minimal-luau` and `templates/minimal-typescript`), vendored SDK 0.4.0 declarations, and VS Code snippets for Simoder Alpha 0.4.

## Repository Layout

Clone this repository as `Simoder-Authoring` beside the public `Simoder` and `Simoder-SDK` repositories. The Cargo path dependency `../../../Simoder/crates/simoder-typescript` and the SDK integrity check against `../Simoder-SDK/sdk-manifest.json` resolve from that sibling layout:

```text
workspace/
  Simoder/
  Simoder-SDK/
  Simoder-Authoring/
```

The public repository name is `Simoder-Authoring`; the crate, binary and module names (`simoder-authoring`, `simoder-build`) are unchanged. The `SIMODER_AUTHORING_ROOT` environment variable consumed by `Simoder-Base` points at this `Simoder-Authoring` checkout.

## Offline Build & Verification

The TypeScript mod compiler is built into the Rust binaries and does not require Node.js. The sibling `Simoder` checkout provides the shared `simoder-typescript` crate when building this repository, and the sibling `Simoder-SDK` checkout provides the SDK 0.4.0 manifest and canonical declarations when testing it. Prepare Cargo dependencies before using `--offline`; the compiler never downloads tools or dependencies at runtime.

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo test --workspace --offline
cargo build --release -p simoder-authoring --offline
```

The same gates, plus the Node.js TypeScript worker tests, run on Windows in [`.github/workflows/ci.yml`](.github/workflows/ci.yml) for pushes to `main` and pull requests.

## Usage

- **Compile an immutable mod generation into `mods/cache`**:
  ```powershell
  simoder-build.exe <source-mod-directory> <mods/cache-directory>
  ```
  - For `language = "luau"`, compiles `entry` and `scripts/**/*.luau` into Luau 0.654 bytecode (`script.luau.bin` + `modules/<sha256>.bin`) and writes `generation.toml`.
  - For `language = "typescript"`, compiles local TS/TSX modules into a standalone ES2020 JavaScript bundle (`script.js`) and V3 source map (`script.js.map`), validates syntax in QuickJS, and writes `generation.toml`. TSX requires the installed `simoder.base/ui/jsx-runtime.js`. Syntax and imports are checked; TypeScript types are not checked. Dynamic `import()` and nonliteral `require()` are rejected.
- **Run outside-game script lifecycle verification (`onEnable`, `onTick`, `onDisable`)**:
  ```powershell
  simoder-build.exe --check <source-mod-directory>
  ```
- **Stage the distributable authoring package (excludes `node_modules` and `tests`)**:
  ```powershell
  simoder-build.exe --stage <install-prefix>
  ```

## Minimal Starter Templates

Copy either [`templates/minimal-luau`](templates/minimal-luau/README.md) or [`templates/minimal-typescript`](templates/minimal-typescript/README.md) into a mod workspace to start a new project targeting **Simoder SDK 0.4.0** (`schemaVersion = 2`, `format = "simoder.authoring"`).

## Base UI TypeScript Worker

`tools/scripts/typescript/build.mjs` remains the pinned offline TS/TSX worker used by
`Simoder-Base`'s ES5 IIFE UI build (`SIMODER_AUTHORING_ROOT` points at the
`Simoder-Authoring` checkout). It requires Node.js and the prepared TypeScript compiler under
`tools/scripts/typescript/node_modules`; `simoder-build.exe` does not invoke it.
Run its regression suite with `node --test tools/scripts/typescript/tests/compiler.test.mjs`.
