# Minimal TypeScript Mod Template

Starter project targeting **Simoder SDK 0.4.0** (`js-ts-beta-v1`, QuickJS ES2020 via the offline `TS -> JS` pipeline, `mod.toml` `schemaVersion = 2`, `format = "simoder.authoring"`).

Simoder compiles the source automatically without Node.js. Local imports under `scripts/` are supported. The compiler checks syntax and imports, but does not check TypeScript types.

## Validate & Build Offline

```powershell
simoder-build.exe --check <path-to-copied-mod>
simoder-build.exe <path-to-copied-mod> <path-to-mods/cache>
```
