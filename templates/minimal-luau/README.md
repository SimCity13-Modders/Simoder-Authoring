# Minimal Luau Mod Template

Starter project targeting **Simoder SDK 0.4.0** (`simoder-luau-v1`, `mod.toml` `schemaVersion = 2`, `format = "simoder.authoring"`). Base-hosted Luau mods receive the host-built `api` table documented by SDK profile `api-luau-alpha-v1`.

## Validate & Build Offline

```powershell
simoder-build.exe --check <path-to-copied-mod>
simoder-build.exe <path-to-copied-mod> <path-to-mods/cache>
```
