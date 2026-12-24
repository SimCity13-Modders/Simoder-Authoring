import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";

const TOOLCHAIN_DIR = path.dirname(fileURLToPath(import.meta.url));

/** @summary Rejects paths outside an allowed subtree, including filesystem links. */
function contained(root, file) {
    const relative = path.relative(root, file);
    if (relative.startsWith("..") || path.isAbsolute(relative)) return false;
    let current = root;
    for (const part of relative.split(path.sep).filter(Boolean)) {
        current = path.join(current, part);
        if (!fs.existsSync(current) || fs.lstatSync(current).isSymbolicLink()) return false;
    }
    return true;
}

/** @summary Resolves the pinned offline TypeScript compiler from an explicit toolchain directory without network access. */
function loadPinnedTypeScript(toolchainDir = TOOLCHAIN_DIR) {
    const tsPackageJson = path.join(toolchainDir, "node_modules", "typescript", "package.json");
    const tsEntry = path.join(toolchainDir, "node_modules", "typescript", "lib", "typescript.js");
    if (!fs.existsSync(tsPackageJson) || !fs.existsSync(tsEntry)) {
        throw new Error(
            `Missing prepared TypeScript compiler in ${path.join(toolchainDir, "node_modules", "typescript")}; prepare pinned dependencies offline before building TypeScript mods (no download performed)`
        );
    }
    const req = createRequire(path.join(toolchainDir, "package.json"));
    return req(tsEntry);
}

/** @summary Compiles a fixed, plugin-free TypeScript/TSX mod project into a standalone QuickJS ES2020 JavaScript bundle (or ES5 IIFE when `optionsOverride.es5Iife` is set) and V3 source map. */
export function build(project, entry, output, optionsOverride = {}) {
    const toolchainDir = optionsOverride.toolchainDir
        ? path.resolve(optionsOverride.toolchainDir)
        : TOOLCHAIN_DIR;
    const ts = loadPinnedTypeScript(toolchainDir);

    if (!fs.existsSync(project) || fs.lstatSync(project).isSymbolicLink()) {
        throw new Error("Project root must be an existing ordinary directory");
    }
    const realProject = fs.realpathSync(project);
    const scripts = path.join(realProject, optionsOverride.sourceRoot || "scripts");
    const source = path.resolve(realProject, entry);
    const sdk = path.join(toolchainDir, "simoder.d.ts");
    const library = path.dirname(ts.getDefaultLibFilePath({}));

    if (!contained(scripts, source) || (!source.endsWith(".ts") && !source.endsWith(".tsx"))) {
        throw new Error("Entry must be a plain .ts or .tsx file inside source root");
    }

    const es5Iife = optionsOverride.es5Iife === true;
    const compilerOptions = {
        strict: true,
        target: es5Iife ? ts.ScriptTarget.ES5 : ts.ScriptTarget.ES2020,
        ignoreDeprecations: es5Iife ? "6.0" : undefined,
        module: ts.ModuleKind.CommonJS,
        moduleResolution: ts.ModuleResolutionKind.Bundler,
        jsx: ts.JsxEmit.ReactJSX,
        jsxImportSource: "simoder-base/ui",
        types: [],
        lib: es5Iife ? ["lib.es5.d.ts", "lib.dom.d.ts"] : ["lib.es2022.d.ts"],
        skipLibCheck: false,
        noEmitOnError: true,
        rootDir: scripts,
        outDir: path.dirname(path.resolve(output)),
        sourceMap: true,
        inlineSources: true,
    };

    const host = ts.createCompilerHost(compilerOptions);
    const read = host.readFile.bind(host);
    const exists = host.fileExists.bind(host);
    const cssModules = new Map();

    /** @summary Allows only local TS/TSX source under sourceRoot, CSS assets (in es5Iife), the shipped SDK, and TypeScript standard declarations. */
    const allowed = file => {
        const resolved = path.resolve(file);
        return (
            resolved === sdk ||
            (es5Iife && resolved.endsWith(".css") && contained(scripts, resolved)) ||
            ((resolved.endsWith(".ts") || resolved.endsWith(".tsx")) && !resolved.endsWith(".d.ts") && contained(scripts, resolved)) ||
            (resolved.endsWith(".d.ts") && (contained(library, resolved) || contained(scripts, resolved)))
        );
    };

    host.readFile = file => {
        const resolved = path.resolve(file);
        if (es5Iife && resolved.endsWith(".css") && contained(scripts, resolved)) {
            const cssText = read(file);
            if (cssText !== undefined) {
                cssModules.set(resolved, cssText.replace(/\s+/g, " ").trim());
                return "declare const css: string;\nexport default css;\n";
            }
        }
        return allowed(file) ? read(file) : undefined;
    };
    host.fileExists = file => allowed(file) && exists(file);
    host.getSourceFile = (file, languageVersion) => {
        const text = host.readFile(file);
        return text === undefined ? undefined : ts.createSourceFile(file, text, languageVersion, true);
    };

    const entryInputs = es5Iife ? [source] : [source, sdk];
    const program = ts.createProgram(entryInputs, compilerOptions, host);
    if (program.getSourceFiles().some(file => !allowed(file.fileName))) {
        throw new Error("Unexpected compiler input outside allowed sources");
    }

    const emittedJs = new Map();
    const emittedMaps = new Map();
    const emitResult = program.emit(undefined, (fileName, text) => {
        const resolved = path.resolve(fileName);
        if (resolved.endsWith(".js")) {
            emittedJs.set(resolved, text);
        } else if (resolved.endsWith(".js.map")) {
            emittedMaps.set(resolved, text);
        }
    });

    const diagnostics = ts.getPreEmitDiagnostics(program).concat(emitResult.diagnostics);
    if (diagnostics.some(item => item.category === ts.DiagnosticCategory.Error)) {
        throw new Error(
            ts.formatDiagnosticsWithColorAndContext(diagnostics, {
                getCanonicalFileName: file => file,
                getCurrentDirectory: () => realProject,
                getNewLine: () => "\n",
            })
        );
    }

    if (emittedJs.size === 0) {
        throw new Error("TypeScript compiler produced no JavaScript output");
    }

    const outDir = path.dirname(path.resolve(output));
    const entryRelNoExt = path
        .relative(scripts, source)
        .replace(/\\/g, "/")
        .replace(/\.ts$/, "");

    const modulesEntries = [];
    const combinedSources = [];
    const combinedSourcesContent = [];
    const combinedMappings = [];

    const sortedJsPaths = Array.from(emittedJs.keys()).sort();
    for (const jsPath of sortedJsPaths) {
        const relModId = path
            .relative(outDir, jsPath)
            .replace(/\\/g, "/")
            .replace(/\.js$/, "");
        const rawCode = emittedJs.get(jsPath).replace(/\/\/# sourceMappingURL=.*$/gm, "").trim();
        modulesEntries.push(
            `  ${JSON.stringify("./" + relModId)}: function(exports, module, require) {\n${rawCode}\n  }`
        );

        const mapText = emittedMaps.get(jsPath + ".map");
        if (mapText) {
            const parsedMap = JSON.parse(mapText);
            for (let i = 0; i < (parsedMap.sources || []).length; i++) {
                combinedSources.push(relModId + ".ts");
                combinedSourcesContent.push(
                    (parsedMap.sourcesContent && parsedMap.sourcesContent[i]) || ""
                );
            }
            if (parsedMap.mappings) {
                combinedMappings.push(parsedMap.mappings);
            }
        }
    }

    if (es5Iife) {
        const stack = [scripts];
        while (stack.length > 0) {
            const dir = stack.pop();
            for (const entryName of fs.readdirSync(dir)) {
                const full = path.join(dir, entryName);
                const st = fs.lstatSync(full);
                if (st.isSymbolicLink()) continue;
                if (st.isDirectory()) stack.push(full);
                else if (entryName.endsWith(".css")) {
                    const cssText = fs.readFileSync(full, "utf8").replace(/\s+/g, " ").trim();
                    const relCssId = path.relative(scripts, full).replace(/\\/g, "/");
                    modulesEntries.push(
                        `  ${JSON.stringify("./" + relCssId)}: function(exports, module) { module.exports = { __esModule: true, default: ${JSON.stringify(cssText)} }; }`
                    );
                }
            }
        }
    }

    const mapFileName = path.basename(output) + ".map";
    const bundleCode = es5Iife
        ? [
              `(function(packetText) {`,
              `  "use strict";`,
              `  var __modules = {`,
              modulesEntries.join(",\n"),
              `  };`,
              `  var __cache = {};`,
              `  function __normalize(baseId, request) {`,
              `    if (request.indexOf(".") !== 0) return request;`,
              `    var baseParts = baseId.split("/").slice(0, -1);`,
              `    var reqParts = request.split("/");`,
              `    for (var i = 0; i < reqParts.length; i += 1) {`,
              `      var part = reqParts[i];`,
              `      if (!part || part === ".") continue;`,
              `      if (part === "..") baseParts.pop();`,
              `      else baseParts.push(part);`,
              `    }`,
              `    return "./" + baseParts.slice(1).join("/");`,
              `  }`,
              `  function __require(fromId, request) {`,
              `    var id = __normalize(fromId, request).replace(/\\.(ts|tsx|js)$/, "");`,
              `    if (__cache[id]) return __cache[id].exports;`,
              `    var factory = __modules[id];`,
              `    if (!factory) throw new Error("Cannot find bundled module: " + id);`,
              `    var mod = { exports: {} };`,
              `    __cache[id] = mod;`,
              `    factory(mod.exports, mod, function(req) { return __require(id, req); });`,
              `    return mod.exports;`,
              `  }`,
              `  var __entry = __require("./__root__", ${JSON.stringify("./" + entryRelNoExt)});`,
              `  return __entry.default(packetText);`,
              `})`,
              ``,
          ].join("\n")
        : [
              `"use strict";`,
              `(function(globalScope) {`,
              `  const __modules = {`,
              modulesEntries.join(",\n"),
              `  };`,
              `  const __cache = Object.create(null);`,
              `  function __normalize(baseId, request) {`,
              `    if (!request.startsWith(".")) return request;`,
              `    const baseParts = baseId.split("/").slice(0, -1);`,
              `    for (const part of request.split("/")) {`,
              `      if (!part || part === ".") continue;`,
              `      if (part === "..") baseParts.pop();`,
              `      else baseParts.push(part);`,
              `    }`,
              `    return "./" + baseParts.slice(1).join("/");`,
              `  }`,
              `  function __require(fromId, request) {`,
              `    const id = __normalize(fromId, request).replace(/\\.(ts|tsx|js)$/, "");`,
              `    if (__cache[id]) return __cache[id].exports;`,
              `    const factory = __modules[id];`,
              `    if (!factory) throw new Error("Cannot find bundled module: " + id);`,
              `    const mod = { exports: {} };`,
              `    __cache[id] = mod;`,
              `    factory(mod.exports, mod, function(req) { return __require(id, req); });`,
              `    return mod.exports;`,
              `  }`,
              `  const __entry = __require("./__root__", ${JSON.stringify("./" + entryRelNoExt)});`,
              `  if (typeof __entry.onEnable === "function") globalScope.onEnable = __entry.onEnable;`,
              `  if (typeof __entry.onTick === "function") globalScope.onTick = __entry.onTick;`,
              `  if (typeof __entry.onDisable === "function") globalScope.onDisable = __entry.onDisable;`,
              `  if (typeof exports === "object" && exports !== null) Object.assign(exports, __entry);`,
              `  return __entry;`,
              `})(typeof globalThis !== "undefined" ? globalThis : this);`,
              `//# sourceMappingURL=${mapFileName}`,
              ``,
          ].join("\n");

    const bundleMap = {
        version: 3,
        file: path.basename(output),
        sources: combinedSources,
        sourcesContent: combinedSourcesContent,
        names: [],
        mappings: combinedMappings.join(";"),
    };

    fs.mkdirSync(path.dirname(path.resolve(output)), { recursive: true });
    fs.writeFileSync(output, bundleCode, "utf8");
    fs.writeFileSync(output + ".map", JSON.stringify(bundleMap, null, 2) + "\n", "utf8");
}

/** @summary Invokes the tool without reading or executing mod-owned compiler configuration or plugins. */
if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
    try {
        if (process.argv.length !== 5) {
            throw new Error("Usage: node build.mjs <mod-directory> <scripts/entry.ts> <output.js>");
        }
        build(...process.argv.slice(2));
    } catch (error) {
        process.stderr.write(String(error.message) + "\n");
        process.exitCode = 1;
    }
}
