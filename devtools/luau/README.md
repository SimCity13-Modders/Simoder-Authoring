# Simoder Luau editor types

Configure Luau LSP definition files from the installed SDK. These files are editor
declarations only: do not require them or copy them into mod scripts. Disable
Roblox-specific types for this standalone host and use `.luau` sources.

```json
{
  "luau-lsp.platform.type": "standard",
  "luau-lsp.types.definitionFiles": [
    "${workspaceFolder}/vendor/Simoder-SDK/Luau/simoder.d.luau",
    "${workspaceFolder}/vendor/Simoder-SDK/Luau/api.d.luau"
  ]
}
```

This is opt-in guidance, not an installer that changes IDE settings. Check the
installed LSP's settings for other editors. Runtime capabilities remain native.

## Declaration files (SDK 0.4.0)

- **`simoder.d.luau`** — the standalone Luau script VM's frozen `simoder` global
  (`apiVersion`, `modId`, `log`, `time`, `hasCapability`, `props`, `symbols`,
  `settings`, `events`, `interfaces`, `proxy`, `renderer`, `uiActions`). Standalone Luau
  does not install `simoder.engine`, `simoder.hooks` or `simoder.assets`; engine events and hooks
  are available through the Base-hosted `api` table below. Standalone Luau and JS/TS VMs also
  receive a frozen global `api` object with `api.renderer` and `api.uiActions`.
- **`api.d.luau`** — the frozen host-built `api` table passed to a Base-hosted Luau
  mod's `onEnable(api)`: `api.assets`, `api.keybinds`, `api.uiActions`,
  `api.engine`, `api.hooks`, `api.time`, `api.renderer`, `api.settings`,
  `api.props`, `api.symbols`, `api.ui`, `api.interfaces`, `api.windows`,
  `api.devTools` and `api.i18n`. Load both definition files together.

The host builds the `api` table. `api.ui`, `api.windows`, `api.interfaces`,
`api.devTools` and `api.i18n` are backed by Simoder-Base services; the remaining
tables are host-owned. The legacy `base` facade is not part of the Alpha 0.4 host
surface and is no longer declared by this SDK.

JavaScript/TypeScript mods use `TypeScript/simoder.d.ts`, which declares the
standalone `simoder` global including `assets`, `delayedCalls`, `engine`, `events`,
`interfaces`, `proxy`, `hooks`, `symbols`, `props` and `settings`. Base-hosted mod
scripts are Luau-only in Alpha 0.4; TSX/JSX UI type definitions for Base's runtime
live in Simoder-Base (`ui/jsx-runtime.d.ts`), not in this package.

[Base and host API guide](BASE_API.md) documents the `api` profile
`api-luau-alpha-v1`, ownership of each table, dot calls, and failure conventions.
Parsing definitions does not prove analyzer inference, editor UI or gameplay.
