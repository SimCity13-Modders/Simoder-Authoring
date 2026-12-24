/** @summary Minimal starter TypeScript mod for Simoder SDK 0.4.0 (js-ts-beta-v1). */

/** @summary Called once when the mod generation is activated. */
export function onEnable(): void {
    simoder.log("minimal-typescript enabled for " + simoder.modId);
}

/** @summary Called on each scheduled script turn. */
export function onTick(dt: number): void {
    if (dt < 0) {
        simoder.log("unexpected negative delta");
    }
}

/** @summary Called once before the mod generation is retired. */
export function onDisable(): void {
    simoder.log("minimal-typescript disabled");
}
