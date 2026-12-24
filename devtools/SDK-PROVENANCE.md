# Script SDK compatibility artifacts

`Simoder-SDK` is the authoritative source for existing script declarations.
The canonical package version, manifest and payload hashes are recorded in
`Simoder-SDK/sdk-manifest.json`, and
`crates/simoder-authoring/src/sdk_guard.rs` compares the vendored copies against
it. This is local source integrity and provenance, not publisher authentication
or a native-mod security boundary.

| Vendored path | Canonical SDK path |
| --- | --- |
| `devtools/luau/simoder.d.luau` | `Luau/simoder.d.luau` |
| `devtools/luau/api.d.luau` | `Luau/api.d.luau` |
| `devtools/luau/README.md` | `Luau/README.md` |
| `devtools/luau/BASE_API.md` | `Luau/BASE_API.md` |
| `tools/scripts/typescript/simoder.d.ts` | `TypeScript/simoder.d.ts` |

These byte-identical distribution artifacts remain tracked to preserve direct
source-checkout editor discovery and the compiler's adjacent declaration
contract. They are not independent edit locations. Change declarations in SDK
first, review compatibility, select an exact clean SDK revision, copy its five
files byte-for-byte and update consumer pins together. Run regression and
independent audit before accepting the refresh. Do not alter runtime API
semantics as a side effect of an SDK refresh.

Because the vendored copies must stay byte-identical, SDK-relative links inside
them (for example `../TypeScript/simoder.d.ts` in `devtools/luau/BASE_API.md`,
which resolves in the canonical SDK checkout) are not rewritten for this
repository's layout.

`crates/simoder-authoring/src/sdk_guard.rs` always checks the vendored payload
hashes against the sibling `Simoder-SDK` checkout and fails for a missing or
modified artifact, an unexpected SDK version or a missing manifest entry. No
implicit checkout discovery or network download occurs. Builds reuse existing
prepared copies offline; they do not regenerate files in source trees.
Standalone Authoring installs the four Luau files under `Luau/` and TypeScript
under `toolchains/typescript`. The enclosing DevTools composition separately owns
`mods/simoder.devtools/Tools/toolchains/typescript`.

SDK 0.4.0 declares the standalone `simoder` global for Luau (`simoder.d.luau`)
and JavaScript/TypeScript (`TypeScript/simoder.d.ts`) plus the host-built `api`
table for Base-hosted Luau (`api.d.luau`, profile `api-luau-alpha-v1`). The
legacy Beta `base` facade declarations (`Luau/base.d.luau`, `TypeScript/base.d.ts`)
were removed in SDK 0.4.0 and are no longer vendored. The canonical Luau README
describes opt-in editor types; no active editor settings are changed. The SDK
also owns Native contracts, which are outside this script consumer's five-file
delivery. Internal `Simoder::Core` remains a separate implementation dependency.
Authoring owns external compiler coordination; it does not deliver a JavaScript
runtime or imply a production Base cutover.

The `installer_staging_excludes_node_modules_and_vendored_sdk_matches_canonical_sdk`
integration test runs that verifier against the sibling SDK checkout and stages the
actual configured consumer into a fresh temporary directory, comparing the complete
file set and bytes, including compiler payload and licenses. It preserves evidence
in fresh build directories; an existing fixture directory requires a new build/work
path. The remaining authoring integration tests (template build, cache independence,
tamper rejection) remain required. Package and source checks do not establish
game/runtime acceptance.
