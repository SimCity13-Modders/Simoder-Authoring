# Simoder Base-hosted Luau API (`api`)

SDK **0.4.0**, profile **api-luau-alpha-v1**, describes the frozen `api` table that the
Simoder Alpha 0.4 host passes to a Base-hosted Luau mod's `onEnable(api)`. The SDK
declarations live in [`api.d.luau`](api.d.luau) (load it with
[`simoder.d.luau`](simoder.d.luau) for shared PROP, symbol, settings and engine-event
types). These declarations are editor types, not an executable module or a permission
issuer.

```luau
local M = {}

function M.onEnable(api)
    if api.settings.version ~= 1 then
        return
    end
    local values, err = api.settings.get()
    if values == nil then
        print('settings unavailable: ' .. tostring(err))
        return
    end
    print(values.volume)
end

return M
```

## Ownership

The host builds every table on `api`; only the JSON data and behavior differ by owner.

| `api` member | Owner of behavior | Declaration |
| --- | --- | --- |
| `api.assets` | Simoder host (immutable generation asset snapshot) | `api-luau-alpha-v1` |
| `api.ui`, `api.windows`, `api.interfaces`, `api.devTools`, `api.i18n` | Simoder-Base services exposed by the host | `api-luau-alpha-v1` |
| `api.keybinds`, `api.uiActions`, `api.engine`, `api.hooks`, `api.time`, `api.renderer`, `api.settings`, `api.props`, `api.symbols` | Simoder host | `api-luau-alpha-v1` |

The legacy `base` facade (`permissions`, `values`, `request`, `run`, `snapshot`,
`subscribe`, `descriptors`) is not installed as a mod-facing global by the Alpha 0.4
host and is no longer declared by this SDK. JavaScript/TypeScript mods use the
standalone `simoder` global declared in [`TypeScript/simoder.d.ts`](../TypeScript/simoder.d.ts);
they receive only the standalone `api.renderer`/`api.uiActions` parity tables and `simoder.*`, not the Base-hosted `api` or `base`. Base-hosted mod scripts are Luau-only in Alpha 0.4;
TSX/JSX UI runtime types belong to Simoder-Base's `ui/jsx-runtime.d.ts`.

## Lifecycle and identity

`onEnable(api)` runs once per mod enable and once per Base Lua generation after a Base
reload. `onTick(deltaSeconds)` receives wall-clock seconds since that host's previous
mod tick, and `onDisable()` runs before the mod's capabilities are revoked. Every table
is frozen and bound to the owning mod generation; a retained table from a replaced or
disabled generation fails with a stale/inactive error instead of acting for the new
generation. Hot-reload candidates stage mutations and publish atomically.

## Error conventions

- Host tables built on the `__simoder_base` result convention (`api.renderer`,
  `api.settings`, `api.props`) return `value, nil` on success and `nil, reason` on
  failure. `api.props.get`/`inspect` return `nil, nil` when no observation or resource
  exists.
- Base service-backed tables (`ui`, `windows`, `interfaces`, `devTools`, `i18n`) return
  their value directly and raise named Luau errors on invalid use or retired
  generation.
- `api.keybinds`, `api.uiActions`, `api.engine`, `api.hooks`, `api.time`, `api.symbols` and
  `api.assets` return values directly; invalid arguments, stale owners, unknown targets
  or malformed symbol IDs raise errors. `api.symbols` returns `nil` for a valid but
  unmapped symbol/TGI/property ID. `api.engine.getRegionEnvironment` returns `nil` when
  no profile exists; `api.assets` returns `nil` for a missing path.

## Table summaries

### Base service-backed tables

- **`api.ui`** (`version` not exposed): `kit` (Simoder-Base UiKit node constructors),
  `register(descriptor, handler?) -> revision, fullId`, `update(patchId, node, priority?) -> revision`,
  `remove(patchId) -> boolean`, `observeViews() -> { phase, activeViews, locale }`,
  `listConflicts() -> { { view, slot, target, winnerPatchId, loserPatchId } }`, and
  `listGameLayouts() -> table`. Patch `op` values are `append`, `prepend`,
  `insert_before`, `insert_after`, `replace_slot`, `replace`, `remove` and
  `modify_props`.
- **`api.windows`**: `session(spec, handler?) -> { show, close, toggle, restore }`,
  `supportsFrame`, `open(spec, handler?) -> windowId`, `close(id) -> boolean`,
  `invokeDevUi(id, modId, command) -> status`, `isOpen(id)`, and
  `wasOpenBeforeReload(id)`.
- **`api.interfaces`**: `export(methods)`, `isAvailable(targetModId)`,
  `isInstalled(targetModId)`, `isEnabled(targetModId)`, `get(targetModId) -> proxy|nil`,
  `whenAvailable(targetModId, callback)`, and `onModRevoked(callback)` (callback receives
  the revoked `modId`). Exported methods receive a trailing caller-info table.
- **`api.devTools`**: `register(spec, onActivate?) -> fullId` and
  `unregister(id) -> boolean`.
- **`api.i18n`**: `t(key, params?) -> string`, `locale() -> string`, and
  `onLocaleChanged(callback) -> unsubscribe`. `params` interpolates `{name}` placeholders
  with resolved localization text.

### Host-built tables

- **`api.assets`**: `image(path) -> PNG data URL or nil`; `toon(path) -> parsed table or nil`.
  Paths are relative to the mod root (`ui/images/*.png`, `data/*.toon`, `locs/*.toon`).
- **`api.keybinds`**: `register({ id, title, description?, context?, defaultKey? }, handler?)`
  returns the canonical `<modId>.<actionId>` identifier; the handler receives no arguments.
- **Standalone parity**: standalone Luau and JS/TS VMs also receive frozen `api.renderer` and `api.uiActions` tables (plus `simoder.renderer`/`simoder.uiActions` aliases); the remaining `api.*` tables are Base-hosted only.
- **`api.uiActions`**: `version = 1`; `set(actionId, enabled)` (owner-bound, hot-reload staged, allowlisted id) and `get(actionId) -> boolean`. Base consumes the requested UI action (for example `intro.skip`) and owns the presentation/behavior.
- **`api.engine`**: `version = 1`; `events()`, `subscribe(id, callback) -> token`,
  `unsubscribe(token) -> boolean`, plus region-environment controls
  `registerRegionEnvironment(environmentId, sideMeters, ecoSide, f0Side, physicsFace, controlRtSide)`,
  `activateRegionEnvironment(environmentId)`, `clearRegionEnvironment()` and
  `getRegionEnvironment(environmentId?)`.
- **`api.hooks`**: `version = 2`; `install(spec)`, `pre/post/override(target, ...)`,
  SuperBLT aliases `PreHook`/`PostHook`/`OverrideFunction`/`GetReturn`/`GetFunction`/
  `GetArg`/`SetArg`/`Next`/`Block`, `remove(id)`, `list(target?)`, `inspect(target)`,
  `targets()`, `describe(target)`, `isReady(targetOrSeam)`, data-slot `read/write/ensure`,
  and callback-frame helpers `getReturn/setReturn/getArg/setArg/block/next/getFunction`.
  Records are frozen tables `{ id, seam, target, kind, key, priority, order, owner,
  generation, origin, state, active }`.
- **`api.time`**: `version = 1`; `unixSeconds()` and `monotonicSeconds()`.
- **`api.renderer`**: `version = 1`; `status()`, `packs()`, `programs({ offset?, limit? }?)`,
  `inspect(packId)`, `errors()`, `select(packId?)`, `reload()` and `refresh()`. Requires
  the manifest capability `renderer.shader`; mutations are owner-bound. All methods
  return `(value, nil)` or `(nil, reason)`.
- **`api.settings`**: `version = 1`; `get()`, `set(values)`, `patch(values)` and `reset()`.
  Strictly own-mod persisted settings (`<installation>/simoder/mod-settings/<modId>/settings.toon`);
  no `modId` argument and no cross-mod API. `get`/`patch` return the settings object,
  `set`/`reset` return a boolean, each paired with `nil` or a reason. The store enforces a
  64 KiB document, depth 16 and 256 keys.
- **`api.props`**: `version = 1`; `capabilities()` returns `{ read, write, scope = { definition = true, instance = true } }`;
  `get(resource, property, opts?)`, `inspect(resource)`, `instances()`, `set`,
  `clear`, `apply(batch)`, the eleven typed `get*` helpers and eleven typed `set*` helpers,
  plus `clearFloat`. Definition and per-instance scopes share the authoritative host PROP
  codec; `opts` accepts `{ scope, instance?, buildingRef?, live? }`.
- **`api.symbols`**: canonical symbol dictionary v2 with `version`, `resolve(name)`,
  `describeTgi(tgi)`, `describeProperty(id)`, `list(category?)` and frozen nested constant
  namespaces (`buildings`, `resources`, `props`, `deposits`, `types`, `schema4`). The
  declaration block in `simoder.d.luau` is generated from `simoder_formats::symbol_dictionary`.

## Verification and limits

Declaration parsing validates grammar and shape, not static analysis or editor inference.
`simoder-sdk-verifier` checks manifest integrity, the formal contract matrix, the Base
`mod.toml` version pin against the matrix when `SIMODER_BASE_ROOT` is set, and the host
API member declarations against the pinned Simoder source when `SIMODER_ROOT` is set. It
does not execute the host API builder or Base services; runtime/game qualification remains
a separate check, and no game qualification is implied by package tests.

## Pinned baseline

- SDK `0.4.0` (`Cargo.toml` and `sdk-manifest.json`).
- Simoder `0.4.0` at commit `1e89185c3338c9cc0c748e4a7085242506fe890a` (`alpha-v0.4.0`),
  where every build publishes semantic table v7 and the automation host is unconditional.
- Simoder-Base `alpha-v0.4.0` at commit `fe4c1bd4e522c960b9594009e7d5c7eb2c454ef8`, whose
  `mod.toml` reports version `0.4.0`.
