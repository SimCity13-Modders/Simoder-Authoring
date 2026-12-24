-- @summary Luau editor declarations for the Simoder Alpha 0.4 host-built `api` table passed to
-- Base-hosted Luau mods in `onEnable(api)` (SDK 0.4.0, profile api-luau-alpha-v1).
-- Definition-only; do not require or include in mod scripts. Load together with
-- `Luau/simoder.d.luau`, which owns the shared PROP, symbol, settings, engine-event, renderer,
-- uiActions and value types referenced here, and is the single owner of the global `api`
-- declaration below. The host builds every table below; `api.ui`, `api.windows`,
-- `api.interfaces`, `api.devTools` and `api.i18n` are backed by Simoder-Base services.
-- Standalone Luau and JavaScript/TypeScript VMs receive the same frozen `api.renderer` and
-- `api.uiActions` tables as the global `api` object (and as `simoder.renderer`/`simoder.uiActions`
-- aliases); the other tables below remain Base-hosted only. JavaScript/TypeScript declarations
-- live in `TypeScript/simoder.d.ts`.

-- @summary UI node tree accepted by `api.ui` patches and standalone windows.
export type SimoderUiNode = {
    kind: string,
    id: string?,
    className: string?,
    label: string?,
    value: any,
    tone: string?,
    action: string?,
    children: { SimoderUiNode }?,
    [string]: any,
}

-- @summary Constructor options for `api.ui.kit`; every helper accepts a node options table.
export type SimoderUiNodeOptions = { [string]: any }

-- @summary One `api.ui.kit` node constructor.
export type SimoderUiConstructor = (opts: SimoderUiNodeOptions) -> SimoderUiNode

-- @summary Frozen Simoder-Base UiKit exposed as `api.ui.kit`.
export type SimoderUiKit = {
    Panel: SimoderUiConstructor,
    Text: SimoderUiConstructor,
    Button: SimoderUiConstructor,
    PrimaryButton: SimoderUiConstructor,
    DangerButton: SimoderUiConstructor,
    WarningButton: SimoderUiConstructor,
    ConfirmButton: SimoderUiConstructor,
    IconButton: SimoderUiConstructor,
    CloseButton: SimoderUiConstructor,
    MinimizeButton: SimoderUiConstructor,
    WindowControls: SimoderUiConstructor,
    Icon: SimoderUiConstructor,
    Image: SimoderUiConstructor,
    Row: SimoderUiConstructor,
    Card: SimoderUiConstructor,
    Modal: SimoderUiConstructor,
    Window: SimoderUiConstructor,
    Divider: SimoderUiConstructor,
    Badge: SimoderUiConstructor,
    Checkbox: SimoderUiConstructor,
    Toggle: SimoderUiConstructor,
    Input: SimoderUiConstructor,
    Select: SimoderUiConstructor,
    Slider: SimoderUiConstructor,
    Tabs: SimoderUiConstructor,
    Keybind: SimoderUiConstructor,
    TreeItem: SimoderUiConstructor,
    TreeFolder: SimoderUiConstructor,
    SplitView: SimoderUiConstructor,
    PreviewStage: SimoderUiConstructor,
    GameLayout: SimoderUiConstructor,
    ProgressBar: SimoderUiConstructor,
    ScrollPanel: SimoderUiConstructor,
    SectionTitle: SimoderUiConstructor,
    cx: (...any) -> string,
    cva: (...any) -> (...any),
    NativeClasses: { [string]: string },
    Tones: { [string]: string },
    Icons: { [string]: any },
    GameUi: { [string]: any },
    Custom: { [string]: any },
    [string]: any,
}

-- @summary Declarative UI patch descriptor passed to `api.ui.register`.
export type SimoderUiPatchDescriptor = {
    patchId: string?,
    id: string?,
    view: string?,
    slot: string?,
    op: ("append" | "prepend" | "insert_before" | "insert_after" | "replace_slot" | "replace" | "remove" | "modify_props")?,
    target: string?,
    priority: number?,
    node: SimoderUiNode?,
}

-- @summary Patch event delivered to a registered UI handler.
export type SimoderUiEvent = {
    patchId: string?,
    action: string?,
    [string]: any,
}

-- @summary Two mutually exclusive patch owners for one view/slot/target.
export type SimoderUiConflict = {
    view: string,
    slot: string,
    target: string,
    winnerPatchId: string,
    loserPatchId: string,
}

-- @summary Copied host UI observation returned by `api.ui.observeViews()`.
export type SimoderUiObservation = {
    phase: string,
    activeViews: { string },
    locale: string,
}

-- @summary Frozen `api.ui` manager bound to the calling mod generation.
export type SimoderUiManagerApi = {
    kit: SimoderUiKit,
    register: (descriptor: SimoderUiPatchDescriptor, handler: ((event: SimoderUiEvent) -> ())?) -> (number, string),
    update: (patchId: string, node: SimoderUiNode, priority: number?) -> number,
    remove: (patchId: string) -> boolean,
    observeViews: () -> SimoderUiObservation,
    listConflicts: () -> { SimoderUiConflict },
    listGameLayouts: () -> { [string]: any },
}

-- @summary Standalone native window specification. `id` is local to the mod; the host prefixes it.
export type SimoderWindowSpec = {
    id: string,
    node: SimoderUiNode,
    title: string?,
    width: number?,
    height: number?,
    minWidth: number?,
    minHeight: number?,
    frame: { [string]: any }?,
    inspection: boolean?,
}

-- @summary Window lifecycle event delivered to the window handler.
export type SimoderWindowEvent = {
    windowId: string?,
    action: string?,
    [string]: any,
}

-- @summary Bound window session returned by `api.windows.session`.
export type SimoderWindowSession = {
    show: () -> (),
    close: () -> boolean,
    toggle: () -> (),
    restore: () -> (),
}

-- @summary Frozen `api.windows` manager bound to the calling mod generation.
export type SimoderWindowManagerApi = {
    session: (spec: SimoderWindowSpec, handler: ((event: SimoderWindowEvent) -> ())?) -> SimoderWindowSession,
    supportsFrame: boolean,
    open: (spec: SimoderWindowSpec, handler: ((event: SimoderWindowEvent) -> ())?) -> string,
    close: (id: string) -> boolean,
    invokeDevUi: (id: string, modId: string, command: string) -> string,
    isOpen: (id: string) -> boolean,
    wasOpenBeforeReload: (id: string) -> boolean,
}

-- @summary Cross-mod interface proxy; exported methods receive a trailing caller-info argument.
export type SimoderBaseInterfaceProxy = {
    [string]: any,
}

-- @summary Frozen Base `api.interfaces` broker bound to the calling mod generation.
export type SimoderBaseInterfacesApi = {
    export: (methods: { [string]: (...any) -> ...any }) -> boolean,
    isAvailable: (targetModId: string) -> boolean,
    isInstalled: (targetModId: string) -> boolean,
    isEnabled: (targetModId: string) -> boolean,
    get: (targetModId: string) -> SimoderBaseInterfaceProxy?,
    whenAvailable: (targetModId: string, callback: (proxy: SimoderBaseInterfaceProxy) -> ()) -> (),
    onModRevoked: (callback: (modId: string) -> ()) -> (),
}

-- @summary Developer-tool card registered through `api.devTools.register`.
export type SimoderDevToolSpec = {
    id: string,
    title: string?,
    description: string?,
    buttonLabel: string?,
    badge: string?,
    onActivate: (() -> ())?,
}

-- @summary Frozen Base `api.devTools` registry bound to the calling mod generation.
export type SimoderDevToolsApi = {
    register: (spec: SimoderDevToolSpec, onActivate: (() -> ())?) -> string,
    unregister: (id: string) -> boolean,
}

-- @summary Keybind descriptor passed to `api.keybinds.register`.
export type SimoderKeybindSpec = {
    id: string,
    title: string,
    description: string?,
    context: string?,
    defaultKey: string?,
}

-- @summary Frozen `api.keybinds` registration surface; the handler receives no arguments.
export type SimoderKeybindsApi = {
    register: (spec: SimoderKeybindSpec, handler: (() -> ())?) -> string,
}

-- @summary Localization parameters interpolated by `api.i18n.t`.
export type SimoderI18nParams = { [string]: any }

-- @summary Frozen `api.i18n` service bound to the calling mod's localization catalog.
export type SimoderI18nApi = {
    t: (key: string, params: SimoderI18nParams?) -> string,
    locale: () -> string,
    onLocaleChanged: (callback: (locale: string) -> ()) -> (() -> ()),
}

-- @summary Host-built `api.engine` events plus region-environment selection for Base mods.
export type SimoderBaseEngineApi = {
    version: number,
    events: () -> { SimoderEngineEventId },
    subscribe: (id: SimoderEngineEventId, callback: (payload: SimoderEngineEventPayload) -> ()) -> number,
    unsubscribe: (token: number) -> boolean,
    registerRegionEnvironment: (environmentId: number, sideMeters: number, ecoSide: number, f0Side: number, physicsFace: number, controlRtSide: number) -> boolean,
    activateRegionEnvironment: (environmentId: number) -> { [string]: any },
    clearRegionEnvironment: () -> (),
    getRegionEnvironment: (environmentId: number?) -> { [string]: any }?,
}

-- @summary Hook participation kind (loader base and patch records appear in `list`/`inspect`).
export type SimoderHookKind = "pre" | "post" | "override" | "data" | "patch" | "base"

-- @summary Hook owner origin; only script/native owners can be created by a mod.
export type SimoderHookOrigin = "loader" | "base" | "script" | "native"

-- @summary Lifecycle state of one hook registration.
export type SimoderHookState = "declared" | "installed" | "bootstrap"

-- @summary Read-only record projected by `api.hooks.list`/`inspect`.
export type SimoderHookRecord = {
    id: number,
    seam: string,
    target: string?,
    kind: SimoderHookKind,
    key: string,
    priority: number,
    order: number,
    owner: string,
    generation: number,
    origin: SimoderHookOrigin,
    state: SimoderHookState,
    active: boolean,
}

-- @summary One argument descriptor in a hook target signature.
export type SimoderHookArg = {
    name: string,
    type: string,
    access: string,
    rePending: boolean,
}

-- @summary One field layout entry in a hook target descriptor.
export type SimoderHookField = {
    name: string,
    offset: number,
    type: string,
    access: "ro" | "rw",
}

-- @summary ABI and layout metadata for one hookable target.
export type SimoderHookTarget = {
    id: string,
    aliases: { string },
    domain: string,
    class: string?,
    method: string,
    seam: string,
    installKind: string,
    availability: string,
    basePolicy: string,
    convention: string,
    allowBlock: boolean,
    return: string,
    stackPop: number,
    note: string,
    args: { SimoderHookArg },
    fields: { SimoderHookField }?,
    layoutClass: string?,
}

-- @summary Ordered chain view returned by `api.hooks.inspect(target)`.
export type SimoderHookInspection = {
    target: string,
    winner: number?,
    pre: { SimoderHookRecord },
    post: { SimoderHookRecord },
    overrides: { SimoderHookRecord },
    data: { SimoderHookRecord },
    base: SimoderHookRecord?,
}

-- @summary v1-compatible declaration form accepted by `api.hooks.install`.
export type SimoderHookInstallSpec = {
    seam: string?,
    target: string?,
    kind: "pre" | "post" | "override" | "data",
    handler: ((...any) -> ...any)?,
    key: string?,
    priority: number?,
}

-- @summary Registration options accepted by `api.hooks.pre`/`post`/`override`.
export type SimoderHookOptions = {
    key: string?,
    priority: number?,
}

-- @summary Frozen `api.hooks` v2 capability; Luau-only (JS/TS use `simoder.hooks`).
export type SimoderHooksApi = {
    version: number,
    install: (spec: SimoderHookInstallSpec) -> SimoderHookRecord,
    pre: (target: string, ...any) -> SimoderHookRecord,
    post: (target: string, ...any) -> SimoderHookRecord,
    override: (target: string, ...any) -> SimoderHookRecord,
    PreHook: (target: string, ...any) -> SimoderHookRecord,
    PostHook: (target: string, ...any) -> SimoderHookRecord,
    OverrideFunction: (target: string, ...any) -> SimoderHookRecord,
    remove: (id: number) -> (),
    list: (target: string?) -> { SimoderHookRecord },
    inspect: (target: string) -> SimoderHookInspection,
    targets: () -> { string },
    describe: (target: string) -> SimoderHookTarget,
    isReady: (targetOrSeam: string) -> boolean,
    read: (id: number) -> number,
    write: (id: number, value: number) -> (),
    ensure: (id: number) -> boolean,
    getReturn: () -> any,
    setReturn: (value: any) -> (),
    GetReturn: () -> any,
    getArg: (key: string | number) -> any,
    setArg: (key: string | number, value: any) -> (),
    GetArg: (key: string | number) -> any,
    SetArg: (key: string | number, value: any) -> (),
    block: (fallback: any?) -> (),
    Block: (fallback: any?) -> (),
    next: () -> any,
    Next: () -> any,
    getFunction: (target: string) -> ((...any) -> ...any),
    GetFunction: (target: string) -> ((...any) -> ...any),
}

-- @summary Frozen `api.time` wall-clock and monotonic host time capability.
export type SimoderTimeApi = {
    version: number,
    unixSeconds: () -> number,
    monotonicSeconds: () -> number,
}

-- @summary Frozen Base `api.settings`; every method returns `(value, nil)` or `(nil, reason)`.
export type SimoderBaseSettingsApi = {
    version: number,
    get: () -> (SimoderSettingsTable?, string?),
    set: (values: SimoderSettingsTable) -> (boolean?, string?),
    patch: (values: SimoderSettingsTable) -> (SimoderSettingsTable?, string?),
    reset: () -> (boolean?, string?),
}

-- @summary Capability flags returned by `api.props.capabilities()`.
export type SimoderPropCapabilities = {
    read: boolean,
    write: boolean,
    scope: { definition: boolean, instance: boolean },
}

-- @summary Frozen Base `api.props`; every method returns `(value, nil)` or `(nil, reason)`.
export type SimoderBasePropsApi = {
    version: number,
    capabilities: () -> (SimoderPropCapabilities?, string?),
    get: (resource: string, property: string | number, opts: SimoderPropOptions?) -> (SimoderPropObservation?, string?),
    inspect: (resource: string) -> (SimoderPropInspection?, string?),
    instances: () -> ({ SimoderBuildingInstance }?, string?),
    set: (resource: string, property: string | number, value: SimoderPropValue, opts: SimoderPropOptions?) -> (boolean?, string?),
    clear: (resource: string, property: string | number, opts: SimoderPropOptions?) -> (boolean?, string?),
    apply: (batch: { SimoderPropBatchItem }) -> (boolean?, string?),
    getFloat: (resource: string, property: string | number, opts: SimoderPropOptions?) -> (SimoderPropObservation?, string?),
    getInt32: (resource: string, property: string | number, opts: SimoderPropOptions?) -> (SimoderPropObservation?, string?),
    getUInt32: (resource: string, property: string | number, opts: SimoderPropOptions?) -> (SimoderPropObservation?, string?),
    getBool: (resource: string, property: string | number, opts: SimoderPropOptions?) -> (SimoderPropObservation?, string?),
    getString: (resource: string, property: string | number, opts: SimoderPropOptions?) -> (SimoderPropObservation?, string?),
    getKey: (resource: string, property: string | number, opts: SimoderPropOptions?) -> (SimoderPropObservation?, string?),
    getVector2: (resource: string, property: string | number, opts: SimoderPropOptions?) -> (SimoderPropObservation?, string?),
    getVector3: (resource: string, property: string | number, opts: SimoderPropOptions?) -> (SimoderPropObservation?, string?),
    getVector4: (resource: string, property: string | number, opts: SimoderPropOptions?) -> (SimoderPropObservation?, string?),
    getColorRgb: (resource: string, property: string | number, opts: SimoderPropOptions?) -> (SimoderPropObservation?, string?),
    getColorRgba: (resource: string, property: string | number, opts: SimoderPropOptions?) -> (SimoderPropObservation?, string?),
    setFloat: (resource: string, property: string | number, value: number, opts: SimoderPropOptions?) -> (boolean?, string?),
    setInt32: (resource: string, property: string | number, value: number, opts: SimoderPropOptions?) -> (boolean?, string?),
    setUInt32: (resource: string, property: string | number, value: number, opts: SimoderPropOptions?) -> (boolean?, string?),
    setBool: (resource: string, property: string | number, value: boolean, opts: SimoderPropOptions?) -> (boolean?, string?),
    setString: (resource: string, property: string | number, value: string, opts: SimoderPropOptions?) -> (boolean?, string?),
    setKey: (resource: string, property: string | number, value: number, opts: SimoderPropOptions?) -> (boolean?, string?),
    setVector2: (resource: string, property: string | number, value: { number }, opts: SimoderPropOptions?) -> (boolean?, string?),
    setVector3: (resource: string, property: string | number, value: { number }, opts: SimoderPropOptions?) -> (boolean?, string?),
    setVector4: (resource: string, property: string | number, value: { number }, opts: SimoderPropOptions?) -> (boolean?, string?),
    setColorRgb: (resource: string, property: string | number, value: { number }, opts: SimoderPropOptions?) -> (boolean?, string?),
    setColorRgba: (resource: string, property: string | number, value: { number }, opts: SimoderPropOptions?) -> (boolean?, string?),
    clearFloat: (resource: string, property: string | number, opts: SimoderPropOptions?) -> (boolean?, string?),
}

-- @summary Immutable generation asset snapshot; image lookups return PNG data URLs.
export type SimoderAssetsApi = {
    image: (path: string) -> string?,
    toon: (path: string) -> any?,
}

-- @summary Frozen host-built API table passed to a Base-hosted Luau mod's `onEnable(api)`.
export type SimoderBaseApi = {
    assets: SimoderAssetsApi,
    ui: SimoderUiManagerApi,
    interfaces: SimoderBaseInterfacesApi,
    windows: SimoderWindowManagerApi,
    devTools: SimoderDevToolsApi,
    keybinds: SimoderKeybindsApi,
    i18n: SimoderI18nApi,
    uiActions: SimoderUiActionsApi,
    engine: SimoderBaseEngineApi,
    hooks: SimoderHooksApi,
    time: SimoderTimeApi,
    renderer: SimoderRendererApi,
    settings: SimoderBaseSettingsApi,
    props: SimoderBasePropsApi,
    symbols: SimoderSymbolsApi,
}

-- @summary Entry module contract for Base-hosted Luau mods; `onEnable` receives the frozen table.
export type SimoderBaseModEntry = {
    onEnable: ((api: SimoderBaseApi) -> ())?,
    onTick: ((deltaSeconds: number) -> ())?,
    onDisable: (() -> ())?,
}

-- @summary Editor hint for the `api` parameter of `onEnable(api)`; not a mod global.
declare api: SimoderBaseApi
