import fs from "node:fs";
import path from "node:path";
import os from "node:os";
import test from "node:test";
import assert from "node:assert/strict";
import { build } from "../build.mjs";

/** @summary Tests bundled TS->JS modules, source maps, host SDK calls and plugin-free compilation using synthetic source only. */
test("bundles local TypeScript modules into ES2020 JavaScript with source map and ignores mod-owned plugins", () => {
    const root = fs.mkdtempSync(path.join(os.tmpdir(), "simoder-ts-"));
    try {
        fs.mkdirSync(path.join(root, "scripts"));
        fs.writeFileSync(path.join(root, "scripts/util.ts"), "export const label: string = 'hello-beta-js';");
        fs.writeFileSync(
            path.join(root, "scripts/main.ts"),
            "import { label } from './util';\nexport function onEnable(): void {\n  simoder.log(label);\n  simoder.props.setFloat('00B1B104:61EFC000:719436BD', 0x09AE19D7, 345);\n  const symbol = simoder.symbols.resolve('building.sanitizer');\n  const settings = simoder.settings.get();\n  if (symbol && settings) { simoder.log(symbol.symbol); }\n}\n"
        );
        fs.writeFileSync(
            path.join(root, "tsconfig.json"),
            JSON.stringify({ compilerOptions: { plugins: [{ name: "must-never-execute" }] } })
        );
        const output = path.join(root, "main.js");
        build(root, "scripts/main.ts", output);

        assert.equal(fs.existsSync(output), true);
        assert.equal(fs.existsSync(output + ".map"), true);

        const jsText = fs.readFileSync(output, "utf8");
        assert.match(jsText, /simoder\.log\(/);
        assert.match(jsText, /simoder\.props\.setFloat\(/);
        assert.match(jsText, /simoder\.symbols\.resolve\(/);
        assert.match(jsText, /simoder\.settings\.get\(/);
        assert.match(jsText, /hello-beta-js/);
        assert.match(jsText, /\/\/# sourceMappingURL=main\.js\.map/);

        const mapJson = JSON.parse(fs.readFileSync(output + ".map", "utf8"));
        assert.equal(mapJson.version, 3);
        assert.equal(mapJson.file, "main.js");
        assert.ok(Array.isArray(mapJson.sources));
        assert.ok(mapJson.sources.includes("main.ts"));
        assert.ok(mapJson.sources.includes("util.ts"));
        assert.ok(typeof mapJson.mappings === "string" && mapJson.mappings.length > 0);
    } finally {
        fs.rmSync(root, { recursive: true, force: true });
    }
});

/** @summary Rejects imports outside scripts and type errors before producing executable JS or source map output. */
test("rejects invalid TypeScript, type errors, and source traversal", () => {
    const root = fs.mkdtempSync(path.join(os.tmpdir(), "simoder-ts-"));
    try {
        fs.mkdirSync(path.join(root, "scripts"));
        fs.writeFileSync(path.join(root, "secret.ts"), "export const value = 1;");
        fs.writeFileSync(
            path.join(root, "scripts/main.ts"),
            "import { value } from '../secret'; export function onEnable() { simoder.log(String(value)); }"
        );
        const output = path.join(root, "main.js");
        assert.throws(() => build(root, "scripts/main.ts", output));
        assert.equal(fs.existsSync(output), false);
        assert.equal(fs.existsSync(output + ".map"), false);
        assert.throws(() => build(root, "../secret.ts", output));

        // Type error check
        fs.writeFileSync(
            path.join(root, "scripts/main.ts"),
            "export function onEnable() { const bad: number = 'not-a-number'; simoder.log(String(bad)); }"
        );
        assert.throws(() => build(root, "scripts/main.ts", output), /TS2322/);
        assert.equal(fs.existsSync(output), false);
    } finally {
        fs.rmSync(root, { recursive: true, force: true });
    }
});

/** @summary Emits a clear offline error when prepared TypeScript dependencies are missing. */
test("reports clear actionable error when prepared TypeScript node_modules are missing", () => {
    const root = fs.mkdtempSync(path.join(os.tmpdir(), "simoder-ts-missing-"));
    try {
        fs.mkdirSync(path.join(root, "scripts"));
        fs.writeFileSync(path.join(root, "scripts/main.ts"), "export function onEnable() {}");
        const emptyToolchain = path.join(root, "empty-toolchain");
        fs.mkdirSync(emptyToolchain);
        const output = path.join(root, "main.js");
        assert.throws(
            () => build(root, "scripts/main.ts", output, { toolchainDir: emptyToolchain }),
            /Missing prepared TypeScript compiler/
        );
    } finally {
        fs.rmSync(root, { recursive: true, force: true });
    }
});
