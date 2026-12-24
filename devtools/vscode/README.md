# Simoder Mod Tools for VS Code

This declarative package supplies the existing TOML snippets (`floatpatch`,
`propertyalias`). Install a separate TOML syntax extension for highlighting and
Luau LSP for script language services.

For Luau LSP, configure `luau-lsp.platform.type` as `standard` and point
`luau-lsp.types.definitionFiles` at the installed `Luau/simoder.d.luau` and,
for Base-hosted `api` types, `Luau/api.d.luau`.
See [Luau SDK configuration](../luau/README.md). Definitions belong to the
separate Simoder-SDK repository; DevTools carries a verified pinned copy.
Definitions describe available APIs and grant no runtime capabilities.

The package runs no executable and provides no validation command, on-save
diagnostics, alias-completion provider or custom executable/game-directory settings.
`simoder-build.exe` remains a standalone authoring tool. IDE build/debugger
integration has not been implemented by this cleanup.
