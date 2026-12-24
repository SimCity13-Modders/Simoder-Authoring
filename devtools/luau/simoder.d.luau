-- @summary Luau editor declarations for the Simoder Alpha 0.4 standalone script VM API
-- (SDK 0.4.0, profile simoder-luau-v1). Definition-only; do not require or include in mod scripts.
-- The standalone Luau VM receives the read-only `simoder` global below. `simoder.engine` and
-- `simoder.hooks` are not installed in this VM; engine events are exposed through `simoder.events`.
-- Standalone VMs also receive a frozen global `api` table with `api.renderer` and `api.uiActions`
-- (also reachable as `simoder.renderer`/`simoder.uiActions`); Base-hosted Luau mods receive the
-- full host-built `api` table in `onEnable(api)`. This file owns the shared renderer and
-- uiActions types; the single global `api` declaration lives in `Luau/api.d.luau`, so load both
-- definition files together.

-- @summary Closed PROP value kinds shared by both script VMs and the Base `api.props` facade.
export type SimoderPropKind = "bool" | "int32" | "uint32" | "float" | "string8" | "string16" | "key" | "text" | "vector2" | "vector3" | "colorRgb" | "vector4" | "colorRgba" | "transform" | "bbox"

-- @summary Tagged PROP value accepted by `simoder.props.set` and `apply` batches.
export type SimoderPropValue = {
    kind: SimoderPropKind,
    value: any,
    array: boolean?,
}

-- @summary PROP scope selector accepted by `get`/`set`/`clear` options.
export type SimoderPropScopeOptions = {
    instance: string?,
    buildingRef: string?,
}

-- @summary Optional PROP call options; `scope` defaults to `"definition"`.
export type SimoderPropOptions = {
    scope: ("definition" | "instance" | SimoderPropScopeOptions)?,
    instance: string?,
    buildingRef: string?,
    live: boolean?,
}

-- @summary Scope recorded on a PROP observation: definition-level or one canonical building reference.
export type SimoderPropScope = "definition" | { scope: "instance", instance: string }

-- @summary Copied PROP observation; `historical` is true when no live game status is reported.
export type SimoderPropObservation = {
    kind: SimoderPropKind?,
    value: any,
    vanilla: any?,
    live: boolean,
    historical: boolean,
    observedAtUnixMs: number,
    generation: number,
    instances: number,
    status: "active" | "livePending" | "liveApplied" | "liveFailed",
    scope: SimoderPropScope,
}

-- @summary One inspected PROP entry for a canonical resource.
export type SimoderPropInspectionEntry = {
    hash: number,
    symbol: string?,
    propType: string,
    isArray: boolean,
    value: any,
}

-- @summary Result of `inspect(resource)`; `entries` is sorted by property hash.
export type SimoderPropInspection = {
    target: string,
    entries: { SimoderPropInspectionEntry },
}

-- @summary Copied live placed-building snapshot returned by `instances()`.
export type SimoderBuildingInstance = {
    buildingRef: string,
    unitId: number,
    uid: number,
    entryIndex: number,
    target: string,
    targetSymbol: string?,
    position: { x: number, y: number, z: number },
    mapUv: { x: number, y: number },
}

-- @summary One atomic `apply` batch entry; `set` requires `value`, `clear` must omit it.
export type SimoderPropBatchItem = {
    op: "set" | "clear",
    target: string,
    property: string | number,
    value: SimoderPropValue?,
    opts: SimoderPropOptions?,
}

-- @summary Host-observed stage of the active loading operation.
export type SimoderLoadingStage = "init" | "launcher-panels" | "launcher-data" | "waiting" | "region-terrain" | "finalizing" | "complete" | "error"

-- @summary Verified loading counts, or an indeterminate observation.
export type SimoderLoadingProgress = { kind: "determinate", completed: number, total: number } | { kind: "indeterminate" }

-- @summary Semantic engine notification IDs recognized by payload contract version 1.
export type SimoderEngineEventId = "engine.loading.stage" | "engine.loading.progress" | "engine.game.loaded" | "engine.city.ready" | "engine.region.updated" | "engine.simulation.beats" | "engine.resources.overlay-mounted" | "engine.resources.overlay-unmounted" | "engine.resources.overlay-uncertain"

-- @summary Version 1 engine notification payloads delivered to subscribers.
export type SimoderEngineEventPayload =
    { event: "loading-stage", stage: SimoderLoadingStage }
    | { event: "loading-progress", progress: SimoderLoadingProgress, [string]: any }
    | { event: "game-loaded" }
    | { event: "city-ready", cityId: number, cityUid: number, regionId: number }
    | { event: "region-updated" }
    | { event: "simulation-beats", count: number }
    | { event: "resource-overlay-mounted" }
    | { event: "resource-overlay-unmounted" }
    | { event: "resource-overlay-uncertain", operation: "register" | "unregister" }

-- @summary Optional per-mod settings document: a strict object tree bounded by the host store.
export type SimoderSettingsTable = { [string]: any }

-- @summary Frozen script-VM settings methods; failures throw host errors.
export type SimoderSettingsApi = {
    version: number,
    get: () -> SimoderSettingsTable,
    set: (values: SimoderSettingsTable) -> (),
    patch: (values: SimoderSettingsTable) -> SimoderSettingsTable,
    reset: () -> boolean,
}

-- @summary Optional `programs` filter for `api.renderer.programs`.
export type SimoderRendererProgramFilter = {
    offset: number?,
    limit: number?,
}

-- @summary Frozen renderer bridge API (host-built; requires manifest renderer.shader capability).
-- Every method is present and fallible methods return `(value, nil)` or `(nil, reason)`.
export type SimoderRendererApi = {
    version: number,
    status: () -> ({ [string]: any }?, string?),
    packs: () -> ({ packs: { [string]: any } }?, string?),
    programs: (filter: SimoderRendererProgramFilter?) -> ({ total: number, offset: number, limit: number, programs: { [string]: any }, activePack: any }?, string?),
    errors: () -> ({ errors: { [string]: any } }?, string?),
    inspect: (packId: string) -> ({ [string]: any }?, string?),
    select: (packId: string?) -> ({ [string]: any }?, string?),
    reload: () -> ({ [string]: any }?, string?),
    refresh: () -> ({ [string]: any }?, string?),
}

-- @summary Frozen generic UI action channel (host-built; generation-scoped).
export type SimoderUiActionsApi = {
    version: number,
    set: (actionId: string, enabled: boolean) -> (),
    get: (actionId: string) -> boolean,
}

-- @summary Cross-mod event registration options.
export type SimoderEventOptions = {
    version: number?,
    description: string?,
    expectsReturn: boolean?,
}

-- @summary One synchronous subscriber response returned by `events.emit`.
export type SimoderEventEmitResponse = {
    modId: string,
    value: any,
}

-- @summary Result of `events.emit`: delivered count and ordered subscriber responses.
export type SimoderEventEmitResult = {
    delivered: number,
    responses: { SimoderEventEmitResponse },
}

-- @summary Cross-mod named event bus.
export type SimoderEventsApi = {
    register: (name: string, opts: SimoderEventOptions?) -> string,
    subscribe: (ownerModId: string, name: string, callback: (payload: any) -> any) -> number,
    unsubscribe: (token: number) -> (),
    emit: (name: string, payload: any?) -> SimoderEventEmitResult,
}

-- @summary Resolved cross-mod interface table with version/owner metadata and dynamic methods.
export type SimoderInterface = {
    __version: number,
    __owner: string,
    [string]: any,
}

-- @summary Synchronous cross-mod interface registry.
export type SimoderInterfacesApi = {
    register: (name: string, version: number, handlers: { [string]: (...any) -> ...any }) -> (),
    has: (ownerModId: string, name: string, minVersion: number?) -> boolean,
    get: (ownerModId: string, name: string, minVersion: number?) -> SimoderInterface,
}

-- @summary Host-owned mutable cross-VM proxy table.
export type SimoderProxy = { [string]: any }

-- @summary Standalone `simoder.props` methods; errors throw and absent observations return nil.
export type SimoderPropsApi = {
    get: (resource: string, property: string | number, opts: SimoderPropOptions?) -> SimoderPropObservation?,
    set: (resource: string, property: string | number, value: SimoderPropValue, opts: SimoderPropOptions?) -> (),
    clear: (resource: string, property: string | number, opts: SimoderPropOptions?) -> (),
    apply: (batch: { SimoderPropBatchItem }) -> (),
    inspect: (resource: string) -> SimoderPropInspection?,
    instances: () -> { SimoderBuildingInstance },
    getFloat: (resource: string, property: string | number, opts: SimoderPropOptions?) -> SimoderPropObservation?,
    getInt32: (resource: string, property: string | number, opts: SimoderPropOptions?) -> SimoderPropObservation?,
    getUInt32: (resource: string, property: string | number, opts: SimoderPropOptions?) -> SimoderPropObservation?,
    getBool: (resource: string, property: string | number, opts: SimoderPropOptions?) -> SimoderPropObservation?,
    getString: (resource: string, property: string | number, opts: SimoderPropOptions?) -> SimoderPropObservation?,
    getKey: (resource: string, property: string | number, opts: SimoderPropOptions?) -> SimoderPropObservation?,
    getVector2: (resource: string, property: string | number, opts: SimoderPropOptions?) -> SimoderPropObservation?,
    getVector3: (resource: string, property: string | number, opts: SimoderPropOptions?) -> SimoderPropObservation?,
    getVector4: (resource: string, property: string | number, opts: SimoderPropOptions?) -> SimoderPropObservation?,
    getColorRgb: (resource: string, property: string | number, opts: SimoderPropOptions?) -> SimoderPropObservation?,
    getColorRgba: (resource: string, property: string | number, opts: SimoderPropOptions?) -> SimoderPropObservation?,
    setFloat: (resource: string, property: string | number, value: number, opts: SimoderPropOptions?) -> (),
    setInt32: (resource: string, property: string | number, value: number, opts: SimoderPropOptions?) -> (),
    setUInt32: (resource: string, property: string | number, value: number, opts: SimoderPropOptions?) -> (),
    setBool: (resource: string, property: string | number, value: boolean, opts: SimoderPropOptions?) -> (),
    setString: (resource: string, property: string | number, value: string, opts: SimoderPropOptions?) -> (),
    setKey: (resource: string, property: string | number, value: number, opts: SimoderPropOptions?) -> (),
    setVector2: (resource: string, property: string | number, value: { number }, opts: SimoderPropOptions?) -> (),
    setVector3: (resource: string, property: string | number, value: { number }, opts: SimoderPropOptions?) -> (),
    setVector4: (resource: string, property: string | number, value: { number }, opts: SimoderPropOptions?) -> (),
    setColorRgb: (resource: string, property: string | number, value: { number }, opts: SimoderPropOptions?) -> (),
    setColorRgba: (resource: string, property: string | number, value: { number }, opts: SimoderPropOptions?) -> (),
    clearFloat: (resource: string, property: string | number, opts: SimoderPropOptions?) -> (),
}

-- @summary Read-only canonical symbol dictionary declarations generated from Simoder's
-- `simoder_formats::symbol_dictionary` renderer (dictionary v2). Keep this block synchronized
-- with the pinned Simoder revision documented in CONTRACTS.md.

-- Simoder canonical symbol dictionary v2 declarations (generated from simoder_formats::symbol_dictionary; do not edit).

export type CanonicalResourceSymbol = "building.water_tower" | "building.sanitizer" | "prop.resource.region_descriptor" | "prop.resource.region_environment" | "prop.resource.region_water_bounds" | "prop.resource.cape_trinity.ore_brushes" | "prop.resource.cape_trinity.forest_brushes" | "prop.resource.cape_trinity.terrain_editor" | "prop.resource.cape_trinity.soil_brushes" | "prop.resource.cape_trinity.desirability_brushes" | "prop.resource.cape_trinity.tessendorf_water" | "prop.resource.cape_trinity.heightmap_brushes" | "prop.resource.cape_trinity.region_descriptor" | "prop.resource.cape_trinity.forest_map_min_max" | "prop.resource.cape_trinity.desirability_two_brushes" | "prop.resource.cape_trinity.oil_brushes" | "prop.resource.cape_trinity.coal_brushes" | "prop.resource.cape_trinity.water_table_brushes" | "prop.resource.cape_trinity.grass"
export type CanonicalPropertySymbol = "prop.upkeep_cost" | "prop.water.min_output" | "prop.water.production" | "prop.region.numeric_id" | "prop.region.visible_size" | "prop.region.water_bounds" | "prop.region_environment.name" | "prop.region_environment.region_flag" | "prop.environment.descriptor_key" | "prop.city_environment.value" | "prop.city_list.uids" | "prop.city_list.environments" | "prop.city_list.constant_key" | "prop.city_list.zero_float" | "prop.city_list.positions" | "prop.binding.routes" | "prop.binding.state_keys" | "prop.binding.city_uids" | "prop.binding.template_metadata" | "prop.binding.sentinel_key" | "prop.region_brush.effect_keys" | "prop.region_brush.effect_transforms" | "prop.region_brush.effect_time" | "prop.region_brush.effect_seed" | "prop.region_brush.effect_intensity" | "prop.region_brush.target_heightmap" | "prop.region_brush.resolution" | "prop.region_brush.map_type" | "prop.region.height_half_range" | "prop.region.sea_level" | "prop.region.full_extent" | "prop.region.forest_map_min_max"
export type CanonicalDepositSymbol = "deposit.coal" | "deposit.ore" | "deposit.oil" | "deposit.water"
export type CanonicalFileTypeSymbol = "type.prop" | "type.png" | "type.json" | "type.rw4" | "type.raster" | "type.raster8" | "type.raster16" | "type.raster32" | "type.javascript" | "type.er2" | "type.egb_state" | "type.routes" | "type.cpp"
export type Schema4RoleSymbol = "terrain.height" | "terrain.water" | "terrain.pollution" | "city.deposits.coal" | "city.deposits.ore" | "city.deposits.oil" | "city.deposits.water" | "ui.thumb" | "ui.isometricMap" | "ui.loadingBackdrop" | "ui.browseSellSheet"
export type CanonicalSymbolName = CanonicalResourceSymbol | CanonicalPropertySymbol | CanonicalDepositSymbol | CanonicalFileTypeSymbol | Schema4RoleSymbol
export type SimoderSymbolCategory = "resource" | "property" | "file_type" | "deposit" | "schema4_role"

export type SimoderSymbolDescriptor = {
    symbol: CanonicalSymbolName,
    category: SimoderSymbolCategory,
    tgi: string?,
    propertyId: number?,
    typeId: number?,
    instance: number?,
    propType: string?,
    provenance: string,
    description: string,
}

export type SimoderSymbolsApi = {
    version: number,
    resolve: (name: string) -> SimoderSymbolDescriptor?,
    describeTgi: (tgi: string) -> SimoderSymbolDescriptor?,
    describeProperty: (id: string | number) -> SimoderSymbolDescriptor?,
    list: (category: SimoderSymbolCategory?) -> { CanonicalSymbolName },
    buildings: { sanitizer: "building.sanitizer", water_tower: "building.water_tower" },
    resources: { cape_trinity: { coal_brushes: "prop.resource.cape_trinity.coal_brushes", desirability_brushes: "prop.resource.cape_trinity.desirability_brushes", desirability_two_brushes: "prop.resource.cape_trinity.desirability_two_brushes", forest_brushes: "prop.resource.cape_trinity.forest_brushes", forest_map_min_max: "prop.resource.cape_trinity.forest_map_min_max", grass: "prop.resource.cape_trinity.grass", heightmap_brushes: "prop.resource.cape_trinity.heightmap_brushes", oil_brushes: "prop.resource.cape_trinity.oil_brushes", ore_brushes: "prop.resource.cape_trinity.ore_brushes", region_descriptor: "prop.resource.cape_trinity.region_descriptor", soil_brushes: "prop.resource.cape_trinity.soil_brushes", terrain_editor: "prop.resource.cape_trinity.terrain_editor", tessendorf_water: "prop.resource.cape_trinity.tessendorf_water", water_table_brushes: "prop.resource.cape_trinity.water_table_brushes" }, region_descriptor: "prop.resource.region_descriptor", region_environment: "prop.resource.region_environment", region_water_bounds: "prop.resource.region_water_bounds" },
    props: { binding: { city_uids: "prop.binding.city_uids", routes: "prop.binding.routes", sentinel_key: "prop.binding.sentinel_key", state_keys: "prop.binding.state_keys", template_metadata: "prop.binding.template_metadata" }, city_environment: { value: "prop.city_environment.value" }, city_list: { constant_key: "prop.city_list.constant_key", environments: "prop.city_list.environments", positions: "prop.city_list.positions", uids: "prop.city_list.uids", zero_float: "prop.city_list.zero_float" }, environment: { descriptor_key: "prop.environment.descriptor_key" }, region: { forest_map_min_max: "prop.region.forest_map_min_max", full_extent: "prop.region.full_extent", height_half_range: "prop.region.height_half_range", numeric_id: "prop.region.numeric_id", sea_level: "prop.region.sea_level", visible_size: "prop.region.visible_size", water_bounds: "prop.region.water_bounds" }, region_brush: { effect_intensity: "prop.region_brush.effect_intensity", effect_keys: "prop.region_brush.effect_keys", effect_seed: "prop.region_brush.effect_seed", effect_time: "prop.region_brush.effect_time", effect_transforms: "prop.region_brush.effect_transforms", map_type: "prop.region_brush.map_type", resolution: "prop.region_brush.resolution", target_heightmap: "prop.region_brush.target_heightmap" }, region_environment: { name: "prop.region_environment.name", region_flag: "prop.region_environment.region_flag" }, upkeep_cost: "prop.upkeep_cost", water: { min_output: "prop.water.min_output", production: "prop.water.production" } },
    deposits: { coal: "deposit.coal", oil: "deposit.oil", ore: "deposit.ore", water: "deposit.water" },
    types: { cpp: "type.cpp", egb_state: "type.egb_state", er2: "type.er2", javascript: "type.javascript", json: "type.json", png: "type.png", prop: "type.prop", raster: "type.raster", raster16: "type.raster16", raster32: "type.raster32", raster8: "type.raster8", routes: "type.routes", rw4: "type.rw4" },
    schema4: { city: { deposits: { coal: "city.deposits.coal", oil: "city.deposits.oil", ore: "city.deposits.ore", water: "city.deposits.water" } }, terrain: { height: "terrain.height", pollution: "terrain.pollution", water: "terrain.water" }, ui: { browseSellSheet: "ui.browseSellSheet", isometricMap: "ui.isometricMap", loadingBackdrop: "ui.loadingBackdrop", thumb: "ui.thumb" } },
}

-- @summary Standalone Luau entry module contract: Lua 5.4/Luau mods return this table.
export type SimoderStandaloneLifecycle = {
    onEnable: (() -> ())?,
    onTick: ((deltaSeconds: number) -> ())?,
    onDisable: (() -> ())?,
}

-- @summary Frozen host API installed as the standalone Luau VM global `simoder`.
declare simoder: {
    apiVersion: number,
    modId: string,
    log: (message: string) -> (),
    time: () -> number,
    hasCapability: (name: string) -> boolean,
    props: SimoderPropsApi,
    symbols: SimoderSymbolsApi,
    settings: SimoderSettingsApi,
    events: SimoderEventsApi,
    interfaces: SimoderInterfacesApi,
    proxy: (value: { [string]: any }) -> SimoderProxy,
    renderer: SimoderRendererApi,
    uiActions: SimoderUiActionsApi,
}
