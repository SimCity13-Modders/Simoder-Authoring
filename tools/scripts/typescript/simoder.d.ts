/** @noSelfInFile @summary Declarations for the Simoder Alpha 0.4 standalone JavaScript / QuickJS ES2020 script VM API (SDK 0.4.0, profile js-ts-beta-v1). Definition-only: do not import or require in mod scripts. */
/** @noSelf @summary Calls host functions without a Lua method receiver. */
/** @summary Frozen owner-bound renderer bridge API; enabled by the manifest renderer.shader capability. */
interface SimoderRendererApi {
    readonly version: 1;
    status(): unknown;
    packs(): unknown;
    programs(filter?: { offset?: number; limit?: number }): unknown;
    errors(): unknown;
    inspect(packId: string): unknown;
    select(packId?: string | null): unknown;
    reload(): unknown;
    refresh(): unknown;
}

/** @summary Frozen generic UI action channel; actions are generation-scoped and host-provided. */
interface SimoderUiActionsApi {
    readonly version: 1;
    set(actionId: string, enabled: boolean): void;
    get(actionId: string): boolean;
}

interface SimoderApi {
    readonly apiVersion: 1;
    readonly modId: string;
    /** @summary Appends a bounded message attributed to the current mod. */
    log(message: string): void;
    /** @summary Returns elapsed monotonic runtime seconds; it is not simulation time. */
    time(): number;
    /** @summary Tests an actually implemented host capability. */
    hasCapability(name: string): boolean;
    /** @summary Immutable generation snapshot for `ui/images/*.png` and `data|locs/*.toon`. */
    readonly assets: SimoderAssetsApi;
    /** @summary Scheduler-owned timers retired automatically on disable or reload. */
    readonly delayedCalls: SimoderDelayedCallsApi;
    /** @summary Subscribes to notifications provided by the running engine build. */
    readonly engine: SimoderEngine;
    /** @summary Cross-mod named event bus. */
    readonly events: SimoderEventsApi;
    /** @summary Synchronous cross-mod interface registry. */
    readonly interfaces: SimoderInterfacesApi;
    /** @summary Allocates a host-owned mutable cross-VM proxy table. */
    proxy(value: Record<string, any>): SimoderProxy;
    /** @summary Native seam hook registry v2 (simoder.hooks for JS/TS mods). */
    readonly hooks: SimoderHooksApi;
    /** @summary Canonical symbol dictionary v2. */
    readonly symbols: SimoderSymbolsApi;
    /** @summary Typed PROP operations and historical observations. */
    readonly props: SimoderProps;
    /** @summary Own-mod persisted settings document operations. */
    readonly settings: SimoderSettingsApi;
    /** @summary Owner-bound renderer bridge API (same table as global api.renderer). */
    readonly renderer: SimoderRendererApi;
    /** @summary Generic UI action channel (same table as global api.uiActions). */
    readonly uiActions: SimoderUiActionsApi;
}

/** @summary Standalone JS/TS entry module lifecycle exports. */
interface SimoderStandaloneLifecycle {
    onEnable?(): void;
    onTick?(deltaSeconds: number): void;
    onDisable?(): void;
}

/** @summary Closed PROP value kinds shared by the script VMs and api.props. */
type SimoderPropKind = "bool" | "int32" | "uint32" | "float" | "string8" | "string16" | "key" | "text" | "vector2" | "vector3" | "colorRgb" | "vector4" | "colorRgba" | "transform" | "bbox";
/** @summary Tagged PROP value accepted by setters and apply batches. */
interface SimoderPropValue {
    readonly kind: SimoderPropKind;
    readonly value: unknown;
    readonly array?: boolean;
}
/** @summary PROP scope selector accepted by get/set/clear options. */
interface SimoderPropScopeOptions {
    readonly instance?: string;
    readonly buildingRef?: string;
}
/** @summary Optional PROP call options; scope defaults to "definition". */
interface SimoderPropOptions {
    readonly scope?: "definition" | "instance" | SimoderPropScopeOptions;
    readonly instance?: string;
    readonly buildingRef?: string;
    readonly live?: boolean;
}
/** @summary Scope recorded on a PROP observation. */
type SimoderPropScope = "definition" | { readonly scope: "instance"; readonly instance: string };
/** @summary Copied PROP observation; historical is true when no live game status is reported. */
interface SimoderPropObservation {
    readonly kind?: SimoderPropKind;
    readonly value: unknown;
    readonly vanilla?: unknown;
    readonly live: boolean;
    readonly historical: boolean;
    readonly observedAtUnixMs: number;
    readonly generation: number;
    readonly instances: number;
    readonly status: "active" | "livePending" | "liveApplied" | "liveFailed";
    readonly scope: SimoderPropScope;
}
/** @summary One inspected PROP entry for a canonical resource. */
interface SimoderPropInspectionEntry {
    readonly hash: number;
    readonly symbol?: string;
    readonly propType: string;
    readonly isArray: boolean;
    readonly value: unknown;
}
/** @summary Result of inspect(resource); entries are sorted by property hash. */
interface SimoderPropInspection {
    readonly target: string;
    readonly entries: readonly SimoderPropInspectionEntry[];
}
/** @summary Copied live placed-building snapshot returned by instances(). */
interface SimoderBuildingInstance {
    readonly buildingRef: string;
    readonly unitId: number;
    readonly uid: number;
    readonly entryIndex: number;
    readonly target: string;
    readonly targetSymbol?: string;
    readonly position: { readonly x: number; readonly y: number; readonly z: number };
    readonly mapUv: { readonly x: number; readonly y: number };
}
/** @summary One atomic apply batch entry; set requires value and clear must omit it. */
interface SimoderPropBatchItem {
    readonly op: "set" | "clear";
    readonly target: string;
    readonly property: string | number;
    readonly value?: SimoderPropValue;
    readonly opts?: SimoderPropOptions;
}
/** @summary Standalone simoder.props surface; failures throw and absent observations return null. */
interface SimoderProps {
    get(resource: string, property: number | string, opts?: SimoderPropOptions): SimoderPropObservation | null;
    set(resource: string, property: number | string, value: SimoderPropValue, opts?: SimoderPropOptions): void;
    clear(resource: string, property: number | string, opts?: SimoderPropOptions): void;
    apply(batch: readonly SimoderPropBatchItem[]): void;
    inspect(resource: string): SimoderPropInspection | null;
    instances(): readonly SimoderBuildingInstance[];
    getFloat(resource: string, property: number | string, opts?: SimoderPropOptions): SimoderPropObservation | null;
    getInt32(resource: string, property: number | string, opts?: SimoderPropOptions): SimoderPropObservation | null;
    getUInt32(resource: string, property: number | string, opts?: SimoderPropOptions): SimoderPropObservation | null;
    getBool(resource: string, property: number | string, opts?: SimoderPropOptions): SimoderPropObservation | null;
    getString(resource: string, property: number | string, opts?: SimoderPropOptions): SimoderPropObservation | null;
    getKey(resource: string, property: number | string, opts?: SimoderPropOptions): SimoderPropObservation | null;
    getVector2(resource: string, property: number | string, opts?: SimoderPropOptions): SimoderPropObservation | null;
    getVector3(resource: string, property: number | string, opts?: SimoderPropOptions): SimoderPropObservation | null;
    getVector4(resource: string, property: number | string, opts?: SimoderPropOptions): SimoderPropObservation | null;
    getColorRgb(resource: string, property: number | string, opts?: SimoderPropOptions): SimoderPropObservation | null;
    getColorRgba(resource: string, property: number | string, opts?: SimoderPropOptions): SimoderPropObservation | null;
    setFloat(resource: string, property: number | string, value: number, opts?: SimoderPropOptions): void;
    setInt32(resource: string, property: number | string, value: number, opts?: SimoderPropOptions): void;
    setUInt32(resource: string, property: number | string, value: number, opts?: SimoderPropOptions): void;
    setBool(resource: string, property: number | string, value: boolean, opts?: SimoderPropOptions): void;
    setString(resource: string, property: number | string, value: string, opts?: SimoderPropOptions): void;
    setKey(resource: string, property: number | string, value: number, opts?: SimoderPropOptions): void;
    setVector2(resource: string, property: number | string, value: readonly number[], opts?: SimoderPropOptions): void;
    setVector3(resource: string, property: number | string, value: readonly number[], opts?: SimoderPropOptions): void;
    setVector4(resource: string, property: number | string, value: readonly number[], opts?: SimoderPropOptions): void;
    setColorRgb(resource: string, property: number | string, value: readonly number[], opts?: SimoderPropOptions): void;
    setColorRgba(resource: string, property: number | string, value: readonly number[], opts?: SimoderPropOptions): void;
    clearFloat(resource: string, property: number | string, opts?: SimoderPropOptions): void;
}

/** @summary Host-observed stage of the active loading operation. */
type SimoderLoadingStage = "init" | "launcher-panels" | "launcher-data" | "waiting" | "region-terrain" | "finalizing" | "complete" | "error";
/** @summary Verified counts for the current stage, or an indeterminate observation. */
type SimoderLoadingProgress =
    | { readonly kind: "determinate"; readonly completed: number; readonly total: number }
    | { readonly kind: "indeterminate" };
/** @summary Version 1 payloads keyed by semantic engine notification. */
interface SimoderEngineEvents {
    "engine.loading.stage": { readonly event: "loading-stage"; readonly stage: SimoderLoadingStage };
    "engine.loading.progress": { readonly event: "loading-progress"; readonly progress: SimoderLoadingProgress; readonly "remaining-items"?: number };
    "engine.game.loaded": { readonly event: "game-loaded" };
    "engine.city.ready": { readonly event: "city-ready"; readonly cityId: number; readonly cityUid: number; readonly regionId: number };
    "engine.region.updated": { readonly event: "region-updated" };
    "engine.simulation.beats": { readonly event: "simulation-beats"; readonly count: number };
    "engine.resources.overlay-mounted": { readonly event: "resource-overlay-mounted" };
    "engine.resources.overlay-unmounted": { readonly event: "resource-overlay-unmounted" };
    "engine.resources.overlay-uncertain": { readonly event: "resource-overlay-uncertain"; readonly operation: "register" | "unregister" };
}
/** @summary Deferred engine notifications owned by the active mod generation. */
interface SimoderEngine {
    readonly version: 1;
    /** @summary Return the events admitted by the current host capability. */
    events(): (keyof SimoderEngineEvents)[];
    /** @summary Register a callback and return its opaque generation-owned token. */
    subscribe<K extends keyof SimoderEngineEvents>(id: K, callback: (payload: SimoderEngineEvents[K]) => void): number;
    /** @summary Remove the callback and report whether this generation owned the token. */
    unsubscribe(token: number): boolean;
}

/** @summary Immutable generation asset snapshot; images return PNG data URLs and toon returns parsed data. */
interface SimoderAssetsApi {
    image(path: string): string | null;
    toon(path: string): unknown;
}
/** @summary Optional delayed-call clock and no-city policy. */
interface SimoderDelayedCallOptions {
    readonly clock?: "real" | "simulation";
    readonly onNoCity?: "pause" | "cancel-on-city-unload";
}
/** @summary Scheduler-owned delayed calls retired automatically on disable or reload. */
interface SimoderDelayedCallsApi {
    add(id: string, delaySeconds: number, callback: () => void, options?: SimoderDelayedCallOptions): void;
    remove(id: string): void;
}

/** @summary Optional per-mod settings document: a strict JSON object bounded by the host store. */
type SimoderSettingsTable = Record<string, unknown>;
/** @summary Standalone simoder.settings surface; failures throw host errors. */
interface SimoderSettingsApi {
    readonly version: 1;
    get(): SimoderSettingsTable;
    set(values: SimoderSettingsTable): void;
    patch(values: SimoderSettingsTable): SimoderSettingsTable;
    reset(): boolean;
}

/** @summary Cross-mod event registration options. */
interface SimoderEventOptions {
    readonly version?: number;
    readonly description?: string;
    readonly expectsReturn?: boolean;
}
/** @summary One synchronous subscriber response returned by events.emit. */
interface SimoderEventEmitResponse {
    readonly modId: string;
    readonly value: unknown;
}
/** @summary Result of events.emit: delivered count and ordered subscriber responses. */
interface SimoderEventEmitResult {
    readonly delivered: number;
    readonly responses: readonly SimoderEventEmitResponse[];
}
/** @summary Cross-mod named event bus. */
interface SimoderEventsApi {
    register(name: string, options?: SimoderEventOptions): string;
    subscribe(ownerModId: string, name: string, callback: (payload: unknown) => unknown): number;
    unsubscribe(token: number): void;
    emit(name: string, payload?: unknown): SimoderEventEmitResult;
}
/** @summary Resolved cross-mod interface object with metadata and dynamic methods. */
interface SimoderInterface {
    readonly __version: number;
    readonly __owner: string;
    [member: string]: any;
}
/** @summary Synchronous cross-mod interface registry. */
interface SimoderInterfacesApi {
    register(name: string, version: number, handlers: Record<string, (...args: any[]) => any>): void;
    has(ownerModId: string, name: string, minVersion?: number): boolean;
    get(ownerModId: string, name: string, minVersion?: number): SimoderInterface;
}
/** @summary Host-owned mutable cross-VM proxy table. */
type SimoderProxy = Record<string, any>;

/** @summary Hook participation kind. */
type SimoderHookKind = "pre" | "post" | "override" | "data" | "patch" | "base";
/** @summary Hook owner origin. */
type SimoderHookOrigin = "loader" | "base" | "script" | "native";
/** @summary Lifecycle state of one hook registration. */
type SimoderHookState = "declared" | "installed" | "bootstrap";
/** @summary Read-only record projected by simoder.hooks.list/inspect. */
interface SimoderHookRecord {
    readonly id: number;
    readonly target: string | null;
    readonly seam: string;
    readonly kind: SimoderHookKind;
    readonly key: string;
    readonly priority: number;
    readonly order: number;
    readonly owner: string;
    readonly generation: number;
    readonly origin: SimoderHookOrigin;
    readonly state: SimoderHookState;
    readonly active: boolean;
}
/** @summary One argument descriptor in a hook target signature. */
interface SimoderHookArg {
    readonly name: string;
    readonly type: string;
    readonly access: string;
    readonly rePending: boolean;
}
/** @summary One field layout entry in a hook target descriptor. */
interface SimoderHookField {
    readonly name: string;
    readonly offset: number;
    readonly type: string;
    readonly access: "ro" | "rw";
}
/** @summary ABI and layout metadata for one hookable target (JS view includes implicit-this/return flags). */
interface SimoderHookTarget {
    readonly id: string;
    readonly aliases: readonly string[];
    readonly domain: string;
    readonly class: string | null;
    readonly method: string;
    readonly seam: string;
    readonly installKind: string;
    readonly availability: string;
    readonly basePolicy: string;
    readonly convention: string;
    readonly allowBlock: boolean;
    readonly hasImplicitThis: boolean;
    readonly return: string;
    readonly returnsValue: boolean;
    readonly stackPop: number;
    readonly note: string;
    readonly args: readonly SimoderHookArg[];
    readonly fields: readonly SimoderHookField[] | null;
    readonly layoutClass: string | null;
}
/** @summary Ordered chain view returned by simoder.hooks.inspect(target). */
interface SimoderHookInspection {
    readonly target: string;
    readonly winner: number | null;
    readonly pre: readonly SimoderHookRecord[];
    readonly post: readonly SimoderHookRecord[];
    readonly overrides: readonly SimoderHookRecord[];
    readonly data: readonly SimoderHookRecord[];
    readonly base: SimoderHookRecord | null;
}
/** @summary Registration options accepted by pre/post/override. */
interface SimoderHookOptions {
    readonly priority?: number;
    readonly key?: string;
}
/** @summary Hook callback handler. */
type SimoderHookHandler = (...args: any[]) => any;
/** @summary Native seam hook registry v2 exposed as simoder.hooks to JS/TS mods. */
interface SimoderHooksApi {
    readonly version: 2;
    targets(): string[];
    describe(target: string): SimoderHookTarget;
    isReady(targetOrSeam: string): boolean;
    pre(target: string, ...args: unknown[]): SimoderHookRecord;
    post(target: string, ...args: unknown[]): SimoderHookRecord;
    override(target: string, ...args: unknown[]): SimoderHookRecord;
    PreHook(target: string, ...args: unknown[]): SimoderHookRecord;
    PostHook(target: string, ...args: unknown[]): SimoderHookRecord;
    OverrideFunction(target: string, ...args: unknown[]): SimoderHookRecord;
    remove(id: number): void;
    list(target?: string): SimoderHookRecord[];
    inspect(target: string): SimoderHookInspection;
    getReturn(): any;
    setReturn(value: any): void;
    GetReturn(): any;
    getArg(key: string | number): any;
    setArg(key: string | number, value: any): void;
    GetArg(key: string | number): any;
    SetArg(key: string | number, value: any): void;
    block(fallback?: any): void;
    Block(fallback?: any): void;
    next(): any;
    Next(): any;
    getFunction(target: string): (...args: any[]) => any;
    GetFunction(target: string): (...args: any[]) => any;
}

/** @summary Canonical symbol dictionary v2 declarations generated from Simoder's
 * `simoder_formats::symbol_dictionary` renderer. Keep this block synchronized
 * with the pinned Simoder revision documented in CONTRACTS.md. */

// Simoder canonical symbol dictionary v2 declarations (generated from simoder_formats::symbol_dictionary; do not edit).

type CanonicalResourceSymbol = "building.water_tower" | "building.sanitizer" | "prop.resource.region_descriptor" | "prop.resource.region_environment" | "prop.resource.region_water_bounds" | "prop.resource.cape_trinity.ore_brushes" | "prop.resource.cape_trinity.forest_brushes" | "prop.resource.cape_trinity.terrain_editor" | "prop.resource.cape_trinity.soil_brushes" | "prop.resource.cape_trinity.desirability_brushes" | "prop.resource.cape_trinity.tessendorf_water" | "prop.resource.cape_trinity.heightmap_brushes" | "prop.resource.cape_trinity.region_descriptor" | "prop.resource.cape_trinity.forest_map_min_max" | "prop.resource.cape_trinity.desirability_two_brushes" | "prop.resource.cape_trinity.oil_brushes" | "prop.resource.cape_trinity.coal_brushes" | "prop.resource.cape_trinity.water_table_brushes" | "prop.resource.cape_trinity.grass";
type CanonicalPropertySymbol = "prop.upkeep_cost" | "prop.water.min_output" | "prop.water.production" | "prop.region.numeric_id" | "prop.region.visible_size" | "prop.region.water_bounds" | "prop.region_environment.name" | "prop.region_environment.region_flag" | "prop.environment.descriptor_key" | "prop.city_environment.value" | "prop.city_list.uids" | "prop.city_list.environments" | "prop.city_list.constant_key" | "prop.city_list.zero_float" | "prop.city_list.positions" | "prop.binding.routes" | "prop.binding.state_keys" | "prop.binding.city_uids" | "prop.binding.template_metadata" | "prop.binding.sentinel_key" | "prop.region_brush.effect_keys" | "prop.region_brush.effect_transforms" | "prop.region_brush.effect_time" | "prop.region_brush.effect_seed" | "prop.region_brush.effect_intensity" | "prop.region_brush.target_heightmap" | "prop.region_brush.resolution" | "prop.region_brush.map_type" | "prop.region.height_half_range" | "prop.region.sea_level" | "prop.region.full_extent" | "prop.region.forest_map_min_max";
type CanonicalDepositSymbol = "deposit.coal" | "deposit.ore" | "deposit.oil" | "deposit.water";
type CanonicalFileTypeSymbol = "type.prop" | "type.png" | "type.json" | "type.rw4" | "type.raster" | "type.raster8" | "type.raster16" | "type.raster32" | "type.javascript" | "type.er2" | "type.egb_state" | "type.routes" | "type.cpp";
type Schema4RoleSymbol = "terrain.height" | "terrain.water" | "terrain.pollution" | "city.deposits.coal" | "city.deposits.ore" | "city.deposits.oil" | "city.deposits.water" | "ui.thumb" | "ui.isometricMap" | "ui.loadingBackdrop" | "ui.browseSellSheet";
type CanonicalSymbolName = CanonicalResourceSymbol | CanonicalPropertySymbol | CanonicalDepositSymbol | CanonicalFileTypeSymbol | Schema4RoleSymbol;
type SimoderSymbolCategory = "resource" | "property" | "file_type" | "deposit" | "schema4_role";

interface SimoderSymbolDescriptor {
    readonly symbol: CanonicalSymbolName;
    readonly category: SimoderSymbolCategory;
    readonly tgi?: string;
    readonly propertyId?: number;
    readonly typeId?: number;
    readonly instance?: number;
    readonly propType?: string;
    readonly provenance: string;
    readonly description: string;
}

interface SimoderSymbolsApi {
    readonly version: number;
    resolve(name: string): SimoderSymbolDescriptor | null;
    describeTgi(tgi: string): SimoderSymbolDescriptor | null;
    describeProperty(id: string | number): SimoderSymbolDescriptor | null;
    list(category?: SimoderSymbolCategory): readonly CanonicalSymbolName[];
    readonly buildings: { readonly sanitizer: "building.sanitizer"; readonly water_tower: "building.water_tower"; };
    readonly resources: { readonly cape_trinity: { readonly coal_brushes: "prop.resource.cape_trinity.coal_brushes"; readonly desirability_brushes: "prop.resource.cape_trinity.desirability_brushes"; readonly desirability_two_brushes: "prop.resource.cape_trinity.desirability_two_brushes"; readonly forest_brushes: "prop.resource.cape_trinity.forest_brushes"; readonly forest_map_min_max: "prop.resource.cape_trinity.forest_map_min_max"; readonly grass: "prop.resource.cape_trinity.grass"; readonly heightmap_brushes: "prop.resource.cape_trinity.heightmap_brushes"; readonly oil_brushes: "prop.resource.cape_trinity.oil_brushes"; readonly ore_brushes: "prop.resource.cape_trinity.ore_brushes"; readonly region_descriptor: "prop.resource.cape_trinity.region_descriptor"; readonly soil_brushes: "prop.resource.cape_trinity.soil_brushes"; readonly terrain_editor: "prop.resource.cape_trinity.terrain_editor"; readonly tessendorf_water: "prop.resource.cape_trinity.tessendorf_water"; readonly water_table_brushes: "prop.resource.cape_trinity.water_table_brushes"; }; readonly region_descriptor: "prop.resource.region_descriptor"; readonly region_environment: "prop.resource.region_environment"; readonly region_water_bounds: "prop.resource.region_water_bounds"; };
    readonly props: { readonly binding: { readonly city_uids: "prop.binding.city_uids"; readonly routes: "prop.binding.routes"; readonly sentinel_key: "prop.binding.sentinel_key"; readonly state_keys: "prop.binding.state_keys"; readonly template_metadata: "prop.binding.template_metadata"; }; readonly city_environment: { readonly value: "prop.city_environment.value"; }; readonly city_list: { readonly constant_key: "prop.city_list.constant_key"; readonly environments: "prop.city_list.environments"; readonly positions: "prop.city_list.positions"; readonly uids: "prop.city_list.uids"; readonly zero_float: "prop.city_list.zero_float"; }; readonly environment: { readonly descriptor_key: "prop.environment.descriptor_key"; }; readonly region: { readonly forest_map_min_max: "prop.region.forest_map_min_max"; readonly full_extent: "prop.region.full_extent"; readonly height_half_range: "prop.region.height_half_range"; readonly numeric_id: "prop.region.numeric_id"; readonly sea_level: "prop.region.sea_level"; readonly visible_size: "prop.region.visible_size"; readonly water_bounds: "prop.region.water_bounds"; }; readonly region_brush: { readonly effect_intensity: "prop.region_brush.effect_intensity"; readonly effect_keys: "prop.region_brush.effect_keys"; readonly effect_seed: "prop.region_brush.effect_seed"; readonly effect_time: "prop.region_brush.effect_time"; readonly effect_transforms: "prop.region_brush.effect_transforms"; readonly map_type: "prop.region_brush.map_type"; readonly resolution: "prop.region_brush.resolution"; readonly target_heightmap: "prop.region_brush.target_heightmap"; }; readonly region_environment: { readonly name: "prop.region_environment.name"; readonly region_flag: "prop.region_environment.region_flag"; }; readonly upkeep_cost: "prop.upkeep_cost"; readonly water: { readonly min_output: "prop.water.min_output"; readonly production: "prop.water.production"; }; };
    readonly deposits: { readonly coal: "deposit.coal"; readonly oil: "deposit.oil"; readonly ore: "deposit.ore"; readonly water: "deposit.water"; };
    readonly types: { readonly cpp: "type.cpp"; readonly egb_state: "type.egb_state"; readonly er2: "type.er2"; readonly javascript: "type.javascript"; readonly json: "type.json"; readonly png: "type.png"; readonly prop: "type.prop"; readonly raster: "type.raster"; readonly raster16: "type.raster16"; readonly raster32: "type.raster32"; readonly raster8: "type.raster8"; readonly routes: "type.routes"; readonly rw4: "type.rw4"; };
    readonly schema4: { readonly city: { readonly deposits: { readonly coal: "city.deposits.coal"; readonly oil: "city.deposits.oil"; readonly ore: "city.deposits.ore"; readonly water: "city.deposits.water"; }; }; readonly terrain: { readonly height: "terrain.height"; readonly pollution: "terrain.pollution"; readonly water: "terrain.water"; }; readonly ui: { readonly browseSellSheet: "ui.browseSellSheet"; readonly isometricMap: "ui.isometricMap"; readonly loadingBackdrop: "ui.loadingBackdrop"; readonly thumb: "ui.thumb"; }; };
}

/** @summary Exposes the frozen host API table as the standalone script VM global `simoder`. */
declare var simoder: SimoderApi;
/** @summary Standalone VM global api object; exposes the same renderer and uiActions tables as simoder. */
declare var api: {
    readonly renderer: SimoderRendererApi;
    readonly uiActions: SimoderUiActionsApi;
};
