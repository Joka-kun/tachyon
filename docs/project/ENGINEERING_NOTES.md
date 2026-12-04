## Update: WDTT/CSQTT parser extraction and scan optimization — 2026-12-04

- PR #87 current head `0d256bbcff7eddfca4b342121300e857657b4b9a` is a generated PO/POT timestamp-only `[skip ci]` child of code-bearing `cc2ebada8baac39aebafeb60269920bb4d3c6b9b`.
- The extracted WDTT/CSQTT parser moved 972 lines from `config_gen.rs` to `src/config_gen/wdtt.rs`; the moved 31,790-character block was compared byte-for-byte after visibility-only adjustments. No dependency or public API added.
- Follow-up commit `7b21a2a` changes `parse_csqtt_v2_pairs` to lowercase the query once and borrow suffix slices instead of repeatedly lowercasing each suffix. This removes repeated suffix allocations and quadratic-style scanning work; it is a source-level complexity argument, not a measured benchmark. Three tests cover ampersand pairs, concatenated case-insensitive keys and UTF-8 byte offsets.
- CI run `47371629764` was cancelled after its Rust formatting step found one extra blank line; fixed in `cc2ebada`. Replacement run `47371924064` is IN PROGRESS on exact code-bearing parent `cc2ebada`: ShellCheck/Packager SUCCESS, Rust Clippy and Frontend CI running. No qualification claim until completion.

## Source-backed audit — geo country detection allocation reduction

### Baseline and call sites

- Source base: `qualification/product-upstream-masque-module-20261204`, exact SHA `474badac6ce8da9f2d997a36170398a32a27931a` (PR #48 head; includes the geo module introduced in the #39 stack).
- In that source, `detect_country_code` appears at 39 call sites in `src/config_gen.rs` and one call site in `src/store.rs`. This is a static call-site count, not a runtime invocation count.
- The previous implementation created `label.to_lowercase()` for every non-flag label and called `token.to_ascii_uppercase()` for every token considered during standalone ISO detection.

### Implemented change

- PR #89: `qualification/product-upstream-geo-allocation-20261204`, commit `2d0c58efc1852191d5f040cb3c950573f88ffc46`.
- ASCII labels now use byte-window ASCII-insensitive matching, avoiding a temporary lowercase String. Non-ASCII labels retain Unicode `to_lowercase()` so Russian aliases preserve their behavior.
- Standalone ISO tokens are classified by two ASCII bytes and a match table; no temporary uppercase String is created per token.
- Existing priority is preserved: flag emoji → Russian/English country/city aliases → standalone ISO token. The `UK` alias still normalizes to `GB`.
- Added mixed-case regression cases for standalone tokens and English aliases.
- No dependency, public API, config schema, routing, package, Tachyon Core or router changes.

### Verification boundary

- Code-bearing commit: `2d0c58efc1852191d5f040cb3c950573f88ffc46`. Frontend CI then committed only four generated PO/POT timestamp updates; current branch HEAD is `1e658d7a1ae3171b4cc34ce756123a222487bd4b`. CI run `47371848455` is associated with the code-bearing SHA: ShellCheck/Packager and Frontend SUCCESS; Rust cross-target checks were still in progress at the last observation.
- Do not mark the change qualified until the exact run completes successfully.
- The change proves fewer temporary heap allocations for ASCII labels/tokens by source inspection. It does not yet prove lower CPU time, latency, RAM use or end-to-end throughput. No benchmark result is claimed.

### Existing work not to duplicate

- #39 → #48 → #87 is an existing stacked architecture sequence (geo/sync primitives, MASQUE parser, WDTT/CSQTT parser).
- #89 is a separate child of #48 and changes only `src/geo.rs`; it does not duplicate the WDTT parser extraction.
- #80 and #82 already contain cleanup candidates with exact CI success. #83 targets the legacy `main` branch and is not part of the current Rust 2.0 line.
- #87 run `47369259449` was cancelled. The prior current-head documentation must not continue to describe it as in progress or passed.

### Safety

No merge, release, product promotion, install, deployment, router operation or Tachyon Core modification occurred.

## Source-backed architecture audit — 2026-12-04 15:55 UTC

## First-principles architecture review — source-backed findings and ready-made alternatives (2026-12-04)

### Baseline and ownership

- Reviewed `Joka-kun/tachyon` on `qualification/product-upstream-20261204` (`3820165767c77011d4fcd39957b8ed8322f09f80`), not the default branch. GitHub compare confirms `2.0` → qualification is 90 commits ahead, 0 behind, and changes exactly 12 paths: CI workflow; frontend dashboard render/test and update controller; generated locale files and built UI assets; Python package builder and two packaging/service-state tests. No Rust `src/*.rs` path differs from upstream in this comparison.
- `main` has no common ancestor with `2.0`. `product` is diverged from `2.0` (79 ahead / 143 behind). The current qualification branch is therefore the only sound baseline for this reassessment. Keep the upstream mirror and historical product branch intact until a deliberate release/default-branch decision.
- Observed repository coordination load: 42 open PRs and 142 branches (100 on page 1, 42 on page 2). Current exact-head CI: #88 run 47370522160 in progress; #84 run 47366985635 success; #82 run 47365236027 success; no run returned for #87's inspected head. Do not infer success from a parent or sibling commit.
- The source hotspot counts below describe code shared with upstream, not fork-owned divergence. They are evidence for upstream-level investigation only; no fork-only refactor is justified by file length.

### Actual system shape

- One Rust executable, with `src/main.rs` declaring 24 private modules and starting the Tokio HTTP listener. `Cargo.toml` has 9 direct Rust dependencies, `full`/`light` feature sets, and a size-oriented release profile; the inspected `Cargo.lock` has 56 packages.
- Frontend is a TypeScript/LuCI SPA. `fe-app-tachyon/package.json` has no runtime dependencies, 12 direct development dependencies and 2 optional platform bindings; the lockfile resolves 319 packages.
- Largest shared Rust files on the qualification ref: `config_gen.rs` 38,910 lines; `ubus_bridge.rs` 23,542; `store.rs` 16,531; `diagnostics.rs` 13,246; `core_mgr.rs` 12,133; `net_stack.rs` 10,770; `updater.rs` 7,416; `api.rs` 6,203. The 13 largest inspected Rust modules together account for 136,294 lines. This is not a reason to fork and reformat upstream code.
- `api.rs` is the actual HTTP listener/handler: raw Tokio TCP, request/header/body parsing, authentication, CORS, REST routes and the MCP POST endpoint. It delegates LuCI/ubus/UCI/CGI compatibility operations to `ubus_bridge.rs`; that module is a handler/compatibility layer, not a second HTTP listener. The bridge also serves LuCI shell/assets/translations and CLI operations.
- HTTP framing needs a focused protocol test pass: the current `api.rs` request path was observed reading headers and a `Content-Length` body, with no `Transfer-Encoding` handling found in the inspected path. Treat chunked requests, conflicting lengths, oversized bodies, connection reuse and timeout behavior as compatibility/fuzzing questions; this is not a demonstrated vulnerability.
- `mcp.rs` is 617 lines with 2 tests; it implements custom JSON-RPC handling for tools/resources and stdio, while `api.rs` routes POST requests to `/mcp` and `/api/agent/v1/mcp`. The current HTTP path is not evidence of full Streamable HTTP conformance; verify against the exact MCP specification before claiming compatibility.
- Packaging has two separate outputs: `build.sh` invokes `tools/build_openwrt_pkg.py` for IPK/APK and `tools/build_entware_pkg.py` for the Entware tarball. The latter is a separate 240-line deterministic tar.gz packager with its own 210-line verification script and firmware hooks; OpenWrt `ipkg-build`/`apk mkpkg` experiments do not replace this Entware path.
- Platform service integration is already differentiated: `openwrt/tachyon.init` (60 lines) uses `procd` for respawn, logging and reload triggers; Entware uses `entware/S99tachyon` (367 lines) plus Keenetic NDM and Merlin hooks. Keep these native boundaries; do not add another service supervisor.

### Current architecture diagram

The following is the observed logical flow on the qualification baseline, not a proposal to split the system into services:

```mermaid
flowchart TD
    UI[Browser / LuCI TypeScript SPA] --> API[api.rs — Tokio HTTP, auth, REST]
    API --> UB[ubus_bridge.rs — LuCI / ubus / UCI / CGI / CLI compatibility]
    API --> MCP[mcp.rs — MCP tools, resources, stdio]
    API --> TX[transaction.rs — checked config changes / LKG]
    UB --> STORE[store.rs — application state and models]
    TX --> STORE
    TX --> GEN[config_gen.rs — tachyon-core config compiler]
    GEN --> CFG[/tachyon-core config file/]
    CORE[core_mgr.rs — process lifecycle and core API] --> PROC[tachyon-core process]
    CFG --> PROC
    CORE --> DIAG[diagnostics.rs / watchdog.rs]
    NET[net_stack.rs + iptables backend] --> KERNEL[Kernel routes, firewall, DNS integration]
    PLATFORM[platform.rs + OpenWrt / Entware hooks] --> NET
    UPDATE[updater.rs — component and binary update lifecycle] --> PROC

    subgraph Build and distribution
      BUILD[build.sh] --> RUST[Cargo: Rust binary]
      BUILD --> FRONT[npm: TypeScript / LuCI assets]
      BUILD --> OPKG[build_openwrt_pkg.py]
      BUILD --> ENT[build_entware_pkg.py]
      RUST --> OPKG
      RUST --> ENT
      FRONT --> OPKG
      FRONT --> ENT
      OPKG --> OPENWRT[IPK / APK]
      ENT --> ENTWARE[Entware tar.gz]
    end
```

### State ownership, stale snapshots and apply receipts

All counts and code observations below are from the read-only source scan of `qualification/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`. Counts are lexical call-site counts, not runtime invocation counts.

#### Current ownership model

- `AppState` owns `RouterStoreData` behind a Tokio `RwLock`; the persisted primary store is `tachyon.json`. `store_generation` exists and is incremented by transaction commits, but the baseline `commit_transaction` API accepts a whole candidate without an expected revision and does not reject a stale snapshot.
- The UCI/LuCI compatibility path has a second mutable representation: `JSON_SECTIONS_STORE`, guarded by `PURE_UCI_LOCK`, with `LAST_UCI_MTIME_NS` and `PENDING_CORE_RELOAD`. UCI edits are persisted to `config_sections.json` and `/etc/config/tachyon`, then synchronized into `RouterStoreData`. This may be required to preserve LuCI batch set/apply/confirm/revert semantics; it must be modeled as an explicit staging/compatibility adapter, not casually deleted as a duplicate.
- `transaction::commit_transaction` validates and persists the candidate and generated core configuration. Runtime activation/verification through `CoreManager::apply_or_reload` is performed separately by callers. The "8-phase" transaction description therefore spans multiple modules and call sites rather than one end-to-end operation boundary.

#### Error propagation gaps in the baseline

- `api.rs` contains 31 direct `let _ = core.apply_or_reload().await` call sites. Several follow a successful commit/sync path. These require endpoint-by-endpoint classification; any mutating endpoint that returns success while apply failed is a false-success contract.
- `ubus_bridge.rs` contains 13 `let _ = sync_uci_to_rust_store_inner(...)` call sites.
- `persist_json_sections` returns no result and discards the results of JSON and UCI file writes. The static scan found 25 textual occurrences including its definition (24 call sites).
- These counts are not proof that every ignored result is user-visible failure; background/best-effort paths may be intentional. The required correction is to make the distinction explicit and test every mutation path, not to replace all `let _ =` mechanically.

#### Existing work — do not duplicate

- PR #57 (`qualification/product-stale-candidate-regression-20261204`, head `a2e9131a6e6863451b2bc1729ec40a59591e73ec`) supplies a regression test for two independent edits from the same old snapshot; the test demonstrates the stale-candidate loss scenario.
- PR #60 (`qualification/product-upstream-checked-subscription-20261204`, head `f895202f05c76268261fb9a576fb68f20dc35dc3`) introduces `ExpectedStore`: generation plus serialized snapshot comparison, checked before compilation and again before publication. This is a compare-and-swap guard, but it is not yet a universal mutation boundary.
- PR #66 (`qualification/product-upstream-checked-rest-settings-20261204`, head `6feeccf200f6a53bf38b45f03d6839d0f60fcbc9`) applies checked commits to 27 partial REST mutation/merge paths. Full replacement and restore paths remain intentionally distinct and need explicit revision/overwrite semantics.
- PR #73 (`qualification/product-upstream-source-parse-snapshot-20261204`, head `ae3e46b465e882fae12fd12aa0715357bfc74516`) captures the expected source before asynchronous parsing so a later commit cannot silently overwrite a concurrent edit.
- PR #79 (`qualification/product-upstream-compat-write-receipts-20261204`, head `6349771359b7dc84176bd169305bd380541a04b7`) makes compatibility persistence distinguish a failed write from a successful write. Its stated scope does not yet solve all caller propagation/reconciliation or stale post-commit mirror publication.
- These PRs are Draft/open and stacked on different bases. Their code must not be described as integrated into the qualification baseline until the stack is reconciled and exact-head CI passes.

#### Recommended target contract

Use one internal configuration operation coordinator (not another daemon or database):

1. Capture an expected revision/snapshot for partial edits; require explicit overwrite semantics for full replacement/import/restore.
2. Validate and normalize the candidate without holding broad state locks across I/O.
3. Persist the canonical store with an explicit receipt.
4. Generate the derived core configuration from the committed revision.
5. Apply Core and network changes, then verify health.
6. Finalize Last Known Good only after verification; otherwise restore or report an explicit recovery-required state.
7. Return a typed receipt that distinguishes `committed`, `applied`, `verified`, `rolled_back` and `recovery_required`. Preserve existing external JSON contracts through adapters until clients migrate.

Treat `tachyon.json`/ `RouterStoreData` as the candidate canonical state, Core configuration as derived output, and UCI/JSON sections as a versioned compatibility/staging view. Before implementation, prove external UCI edit detection, LuCI batch semantics, rollback, restart recovery and migration behavior.

#### Independent acceptance tests

- Two concurrent partial edits from one revision either both survive through merge semantics or the second receives a conflict; no silent lost update.
- Injected failure at each write/apply/verify stage never returns a false success and never advances Last Known Good prematurely.
- A successful disk commit with failed runtime apply reports `committed=true`, `applied=false`, and either a verified rollback or `recovery_required=true`.
- UCI set/add/delete/changes/apply/confirm/revert behavior matches the supported LuCI client contract.
- Restart the daemon after each transaction phase and prove deterministic recovery from persisted state and journal/receipt.
- Full replacement, import and restore routes have explicit revision checks or explicit operator-confirmed overwrite behavior.

### Ready-made alternatives — initial comparison, no adoption decision

| Area | Existing implementation | Mature/native alternative | Assessment and required proof |
|---|---|---|---|
| OpenWrt service supervision | OpenWrt init script + Entware init script | OpenWrt `procd` | Already adopted for OpenWrt. It provides process respawn, triggers and service watchdog hooks. Retain the Entware fallback because those firmware families do not share the OpenWrt service manager. |
| OpenWrt HTTP/ubus/UCI | Embedded Tokio HTTP + custom ubus/UCI compatibility bridge | `uhttpd`, `uhttpd-mod-ubus`, `rpcd`, `uci` | Native OpenWrt stack offers HTTP-to-ubus, session/ACL and UCI services. It could remove duplicated compatibility code on OpenWrt, but it does not cover Keenetic/Merlin/Padavan/generic Entware. Evaluate only as an optional adapter if it does not create two divergent product implementations. |
| HTTP protocol | Hand-written HTTP/1 framing and routing in `api.rs` | Hyper (low-level HTTP); Axum (routing/extractors/Tower middleware) | Hyper is the closer minimal replacement for protocol parsing; Axum provides more structure but brings Tower and more abstraction. Keep the current server until target binary/RSS and endpoint/auth regression benchmarks prove a net benefit. |
| MCP | Custom JSON-RPC 2.0 tools/resources + stdio | Official Rust `rmcp` SDK | Strong candidate: official SDK offers server, stdio and Streamable HTTP transport behind feature flags. Prototype only required features; verify current protocol version, notification/session behavior, tool/resource schemas, HTTP transport, target compilation and dependency footprint. Keep business tool handlers independent from the SDK. |
| Generic JSON-RPC | Custom ubus-compatible dispatcher | `jsonrpsee` | Not a drop-in replacement: ubus uses its own `call` envelope, session token, object/method dispatch and ACL contract. On OpenWrt prefer native rpcd where feasible; preserve the compatibility bridge for portable Entware mode unless a measured alternative exists. |
| Package archive creation | `tools/build_openwrt_pkg.py` (1,095 lines, Python stdlib) | OpenWrt `ipkg-build` for IPK and `apk mkpkg` for APK | High-value prototype. OpenWrt's own package rules use these native builders. The Python script also owns pre/post migration scripts, sysupgrade keep paths, metadata, deterministic archive behavior and ELF/target-triple/ARM ABI validation (`validate_binary_arch`, `validate_arm_abi`). A native packer may replace only archive assembly; retain the binary/ABI gate and package lifecycle contract unless an equivalent is independently tested. |

Primary external references: [official RMCP SDK](https://rust.sdk.modelcontextprotocol.io/), [Hyper](https://docs.rs/hyper/latest/hyper/), [Axum](https://docs.rs/axum/latest/axum/), [jsonrpsee](https://github.com/paritytech/jsonrpsee), [OpenWrt package packing rules](https://github.com/openwrt/openwrt/blob/main/include/package-pack.mk), [OpenWrt uHTTPd package](https://git.openwrt.org/openwrt/openwrt/tree/?path=package%2Fnetwork%2Fservices%2Fuhttpd%2FMakefile), [rpcd package](https://github.com/openwrt/openwrt/blob/main/package/system/rpcd/Makefile), [procd service manager](https://git.openwrt.org/project/procd/tree/README.md), [UCI reference](https://openwrt.org/docs/guide-user/base-system/uci), [LuCI JSON-RPC guide](https://git.openwrt.org/project/luci/tree/docs/JsonRpcHowTo.md).

### MCP protocol/transport conformance audit — 2026-12-04

#### Source facts at integration base `3820165767c77011d4fcd39957b8ed8322f09f80`

- `src/mcp.rs` is 617 lines. Its `initialize` response hardcodes `2024-11-05` and does not inspect the client's requested protocol version. The dispatcher implements `resources/list`, `resources/read`, `tools/list`, `tools/call` and notifications; there is no `server/discover`, `prompts/list`, or `ping` handler.
- `run_stdio_mcp` reads and writes newline-delimited JSON-RPC and suppresses responses to notifications. This matches the standard stdio framing requirement; retain stderr-only diagnostics.
- `api.rs` exposes `POST /mcp` and `POST /api/agent/v1/mcp`. The request path already applies Origin/CORS validation and authentication before dispatch; preserve both. For notifications it returns HTTP 202 with a JSON `{}` body.
- The HTTP handler does not parse `MCP-Protocol-Version`, `Mcp-Session-Id`, `Accept` or `text/event-stream`; it has no MCP `server/discover`/per-request `_meta` support and no Streamable HTTP response stream. Therefore this is a custom authenticated JSON-RPC POST adapter, not a conformant Streamable HTTP transport. Do not describe it as standard remote MCP HTTP until interoperability tests prove otherwise.

#### Protocol comparison

- MCP `2024-11-05` defined the legacy HTTP+SSE transport with a GET event stream and a separate POST message endpoint. The current `/mcp` endpoint does not implement that transport.
- MCP `2025-11-25` uses Streamable HTTP: one endpoint with POST and GET, the required Accept headers, and protocol-version metadata. A notification accepted over HTTP returns 202 with no body.
- MCP `2026-07-28` removes protocol-level sessions and the standalone GET stream. It is stateless, uses `server/discover` and per-request metadata, and still requires the Streamable HTTP request/response contract. A POST-only route by itself is not sufficient for conformance.

#### Ready-made SDK trade-off

- The official Rust `rmcp` SDK is currently published as 3.12.1 and supports the 2026-07-28 protocol while remaining compatible with 2025-11-25 and earlier revisions. It provides server/tool support, stdio and Streamable HTTP transports.
- The SDK is not a zero-cost drop-in. Its default features include `base64`, `chrono`, `macros` and `server`; the server feature brings additional schema/macro/UUID dependencies. Enabling `transport-streamable-http-server` brings an HTTP/Tower stack including `http`, `http-body`, `http-body-util`, `bytes`, `sse-stream`, `tokio-stream`, `rand`, `tower` and `uuid`. Some overlap with existing crates is possible; the exact delta must be measured with `cargo tree`.
- The current HTTP host is a hand-written Tokio TCP server, not a Tower service. Using `rmcp`'s Streamable HTTP service therefore needs a deliberate adapter or an HTTP-host change. Do not add a second listener or Axum solely to satisfy a diagram.

#### Decision and proof required

1. Keep tool business logic, redaction and authorization independent from any MCP SDK.
2. Do not replace the current implementation wholesale yet. Prototype `rmcp` behind the existing optional `mcp` feature, with default features disabled and only the required server/transport features.
3. Compare stdio first, then Streamable HTTP separately. Run the official protocol conformance suite and test compatibility with the actual ChatGPT connector and at least one independent MCP client.
4. Measure dependency-tree delta, Full/Light build, release binary size, cold start, peak/idle RSS, and ARMv6/ARMv7/MIPS32/musl compilation. Preserve current Origin/auth checks and the existing endpoint as a compatibility adapter until the replacement passes.
5. If the measured dependency and image-size cost outweighs the protocol benefit for the supported clients, retain the small custom stdio/HTTP adapter but explicitly document its custom transport and supported protocol subset.

Primary references: [official RMCP SDK](https://docs.rs/rmcp/latest/rmcp/), [RMCP feature/dependency manifest](https://github.com/modelcontextprotocol/rust-sdk/blob/main/crates/rmcp/Cargo.toml), [MCP 2024-11-05 transport](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/docs/specification/2024-11-05/basic/transports.mdx), [MCP 2025-11-25 transport](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/docs/specification/2025-11-25/basic/transports.mdx), [MCP 2026-07-28 Streamable HTTP](https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/docs/specification/2026-07-28/basic/transports/streamable-http.mdx).

### Preliminary target direction

- Preserve upstream Rust core as the stable base; keep the fork's product delta small and reviewable.
- Retain one deployable binary and one frontend. Do not split into microservices or add a new framework merely to make diagrams look cleaner.
- Keep platform-specific service hooks thin: `procd` on OpenWrt, existing Entware/firmware hooks elsewhere.
- Investigate native package builders first because the boundary is host-side and well specified. Next prototype RMCP. Defer HTTP-server replacement until the endpoint and auth contract is mapped. Treat native OpenWrt HTTP/RPC as a capability-specific option, not a universal target.
- Do not add a crate, package, service, compatibility layer or new documentation file until a measurable benefit is established. Use this existing engineering record rather than creating a parallel architecture report.

### Verification still required

1. Produce a complete 12-path overlay map with callers, runtime side effects, package inclusion and upstream ownership.
2. Compare native IPK/APK builders against current artifacts: file list, ownership/mode, symlinks, control metadata, pre/post scripts, conffiles/keep paths, checksums, timestamps, reproducibility and upgrade/rollback behavior. Keep the existing ELF/target-triple/ARM ABI validation (10 current packager tests cover target selection, ABI and payload contracts) or replace it with an equally strong independent gate.
3. Run MCP protocol conformance tests against the current implementation and a minimal RMCP prototype; compare target build size and peak/idle memory.
4. Benchmark current Tokio HTTP versus Hyper/Axum on the smallest supported router, while replaying auth, CORS, static assets, LuCI ubus, UCI, REST, MCP, streaming/download and graceful-shutdown tests.
5. Validate installation, upgrade, rollback and service recovery on OpenWrt plus each supported Entware family. Measure real device RAM/flash and cold-start behavior; do not substitute desktop measurements.
6. Fuzz/replay the HTTP request parser and verify Content-Length, Transfer-Encoding/chunked, malformed/conflicting headers, body limits, keep-alive and timeout behavior; retain all auth/CORS/LuCI/REST/MCP regressions.
7. Reconcile active PR stacks on one qualification base before branch cleanup. Never delete an open-PR branch or a branch with unreviewed work.

No source code, package artifact, release, router, firmware or Tachyon Core state was changed in this review.



## Source-backed architecture inventory — 2026-12-04

### Evidence boundary

All counts below were measured from GitHub source at `qualification/product-upstream-20261204` commit `3820165767c77011d4fcd39957b8ed8322f09f80`. This branch compares to upstream `2.0` at 90 ahead / 0 behind, with no Rust source paths in the 12-file delta. These metrics describe the upstream-derived baseline, not every unmerged feature branch.

### Dependency footprint

- `Cargo.toml` and `Cargo.lock` are byte-identical to upstream `2.0`.
- Direct dependencies: 9 (`anyhow`, `base64`, `num-bigint`, `rand`, `serde`, `serde_json`, `sha2`, `tokio`, `x25519-dalek`).
- Lockfile: 56 package entries.
- Conclusion: dependency sprawl is not the first optimization target. Do not introduce a framework, database or replacement runtime without a demonstrated requirement and benchmark.

### Module concentration

| Module | Lines | Function definitions | Test attributes |
|---|---:|---:|---:|
| `config_gen.rs` | 38,910 | 550 | 161 |
| `ubus_bridge.rs` | 23,542 | 420 | 90 |
| `store.rs` | 16,531 | 318 | 64 |
| `diagnostics.rs` | 13,246 | 206 | 49 |
| `core_mgr.rs` | 12,133 | 295 | 54 |
| `net_stack.rs` | 10,770 | 272 | 60 |
| `updater.rs` | 7,416 | 214 | 42 |
| `api.rs` | 6,203 | 105 | 27 |

Counts are source-text heuristics; function counts include test helpers and methods, and are not cyclomatic-complexity or runtime-performance measurements.

### `config_gen.rs` — first decomposition target

- 38,910 lines and 1,471,893 characters at the qualification baseline; 39 `parse_*`, 48 `build_*`, 20 `normalize_*`, 20 `resolve_*` and 10 `compile_*` function names were found by source scan.
- The file combines protocol URI parsing, source/subscription normalization, outbound construction, routing/DNS rule generation and inline test modules. Three test modules begin at lines 26,042, 26,761 and 26,905; the final module extends to EOF. This confirms that simple file size alone is not the issue: several distinct responsibilities and a large test body share one compilation unit.
- Existing extraction work: [#48 MASQUE module](https://github.com/Joka-kun/tachyon/pull/48) and [#87 WDTT/CSQTT module](https://github.com/Joka-kun/tachyon/pull/87). #87 changes six files (+1,002/-985), adds no dependency, and moves the WDTT parser block into a submodule. The PR discussion records a byte-for-byte comparison of the 31,790-character moved block after visibility-only adjustments. Follow-up commit `7b21a2a` changes `parse_csqtt_v2_pairs` to lowercase the whole query once and borrow suffix slices instead of allocating/lowercasing each suffix; this removes repeated O(n²)-style suffix work in favor of one O(n) normalization pass plus the scan. Three tests cover ampersand pairs, concatenated case-insensitive keys and UTF-8 byte offsets. This is an algorithmic complexity improvement, not a measured benchmark result. Run `47371629764` on 7b21a2 failed only `cargo fmt --all --check` because of one extra blank line; fixed in `cc2ebada8baac39aebafeb60269920bb4d3c6b9b`. Replacement run `47371924064` is IN PROGRESS on the exact corrected HEAD (ShellCheck/Packager SUCCESS; Rust Clippy and Frontend CI running); do not claim qualification until it completes.
- Do not count module extraction as simplification by itself. For the next change, build a call/reference map first; identify shared helpers and visibility needs; preserve URI fixtures, normalized JSON, ordering and Full/Light behavior. Candidate boundaries to validate are protocol parsing, subscription import/normalization and routing/rule compilation. Move tests with the owning code only when they remain able to exercise private behavior without widening production APIs.

### Other large boundaries

- `ubus_bridge.rs` is the next major integration hotspot (23,542 lines, 420 function definitions, 90 test attributes). Prior work on checked UBUS mutations and compatibility JSON/UCI write receipts must be reconciled before extracting a second persistence owner.
- `store.rs` (16,531 lines) should be reviewed after the UBUS write path is mapped; separate schema/serialization from transaction ownership only where the current call graph supports it.
- `core_mgr.rs` and `updater.rs` must retain one owner for component lifecycle, backups, binary operations and rollback. PR #88 is still under CI; do not promote its rollback semantics before checking commit/apply/restart failure paths.

### Immediate method

1. Use source references and call-site inventory to establish module boundaries before moving code.
2. Keep the public crate/API surface stable; prefer `pub(super)` or private submodule access over broad `pub`.
3. Compare behavior using existing parser/config fixtures and exact serialized output; do not rewrite parsers during a mechanical extraction.
4. Run the repository's existing Full/Light, Clippy, formatting, package and architecture gates on the exact candidate SHA.
5. Measure binary/package size and runtime resources only after a reproducible baseline and matching target hardware are available.

### Исходный срез

Проверен GitHub source tree на exact PR #87 HEAD `d2e719273fcca6a105f17e17a30f6b3ec9fe7164`. Это чтение исходников и структуры, не локальный build и не независимый runtime benchmark.

| Файл | Строк | Символов | Наблюдаемая зона ответственности |
|---|---:|---:|---|
| `config_gen.rs` | 37 286 | 1 419 927 | URI parsing, JSON/YAML subscription normalization, outbound construction, desync/Tailscale helpers, inbound share URI |
| `ubus_bridge.rs` | 23 542 | 910 322 | JSON/UCI compatibility mirror, static UI/locales, UBUS RPC, file operations, CLI dispatch, status и exit-country |
| `store.rs` | 16 450 | 649 075 | domain models, settings/defaults, normalization, runtime IPv6 state |
| `diagnostics.rs` | 13 246 | 474 763 | отдельный большой diagnostics subsystem |
| `core_mgr.rs` | 12 133 | 483 322 | tachyon-core process lifecycle, config validation/quarantine, telemetry и service control |
| `net_stack.rs` | 10 770 | 395 150 | network-stack implementation |
| `updater.rs` | 7 416 | 257 415 | update and component lifecycle |
| `api.rs` | 6 203 | 249 438 | HTTP/API handlers |
| `main.rs` | 877 | 34 103 | composition root и module declarations |

В `Cargo.toml` 9 прямых dependencies. Новые зависимости для текущих extraction PR не требуются. Эти размеры — индикаторы для аудита, не доказательство coupling сами по себе.

### Подтверждённые границы и риски

1. **config_gen — первый кандидат на системную декомпозицию.** На текущем HEAD файл объявляет `mod masque` и `mod wdtt`, но остаётся 37 286 строк. Внутри видны разные кластеры: URI parser (включая FPTN/VMess/Amnezia/Mieru), Xray/sing-box JSON normalization, Clash YAML normalization, source/outbound builder, desync settings, Tailscale endpoint construction и inbound share URI generation. Следующий шаг — построить symbol/call graph и проверить, какие helpers действительно разделяемы. Не создавать модули только по названиям протоколов.
2. **ubus_bridge — второй кандидат.** В одном файле соседствуют static login/LuCI shell/translations, UBUS dispatch, safe file read/write/exec, pure-Rust CLI и exit-country/status. Потенциальные границы: UI/static assets, RPC handlers, filesystem bridge, CLI adapter, status/diagnostics. Разделять только после проверки shared state, lock order и публичных интерфейсов.
3. **store — центральный контракт данных.** Здесь находятся `GlobalSettings`, `RoutingSection`, `TrafficCondition`, `ParsedProxyNode`, `OutboundSource`, defaults и runtime IPv6 probing. Не дробить schema без анализа serde compatibility, serialization, defaults и migration paths.
4. **core_mgr — lifecycle boundary.** Process control, config validation, safe fallback/quarantine и telemetry тесно взаимодействуют. Не переносить код в `updater` или `transaction` без проверки ownership и lock ordering.
5. Размер `diagnostics` и `net_stack` также требует отдельной инвентаризации, но не должен отвлекать от доказуемых границ первых двух модулей.

### Оценка текущих extraction PR

- **#87 WDTT/CSQTT:** exact HEAD `d2e719273fcca6a105f17e17a30f6b3ec9fe7164`, Draft, base #48. Новый `src/config_gen/wdtt.rs` — 984 строки; `masque.rs` — 526 строк. PR description сообщает о нормализованном совпадении перемещённого блока (31 790 символов после снятия visibility qualifiers), но это утверждение пока не заменяет exact-head CI и review. GitHub не вернул workflow run/status для этого HEAD. Не расширять extraction до получения CI и проверки diff.
- **#88 manual rollback receipts:** exact HEAD `2ce53732463564c163570483ec02c67694a2f383`, Draft. Run `47370522160` выполняется: Rust tests in progress; ShellCheck/Packager и Frontend/Locale уже SUCCESS. Изменения находятся в Tachyon manager code (`src/core_mgr.rs` и связанные файлы); это не изменение отдельного Tachyon Core проекта. Требуется полный Full/Light, Clippy, musl и ARM package qualification.
- **#78/#84:** четыре job каждого exact-head workflow завершились SUCCESS. PR остаются Draft и не объединены. #85 закрыт без merge; его PASS не означает, что удаление попало в product branch.

### Решение по следующему архитектурному шагу

Не делать массовый split и не удалять файлы по размеру. Следующая работа:
1. Для `config_gen` составить список top-level symbols, imports, callsites и feature gates; выделить strongly connected clusters и shared helpers.
2. Сопоставить тесты с production clusters; определить golden/round-trip fixtures для URI и JSON/YAML imports.
3. Сформулировать один минимальный extraction с узкой фасадной поверхностью; сохранить текущие public/internal callers.
4. Проверить exact behavior parity: existing unit tests, Full/Light, formatting, Clippy, Pure-Rust, musl, MIPS32, ARMv6/ARMv7 и package artifact identity.
5. Только после этого переходить к `ubus_bridge`.

### Документационная нагрузка

На момент проверки три канонических файла содержали суммарно 5 494 строки и 927 822 символа:
- ROADMAP — 1 995 строк / 367 345 символов;
- PROJECT_STATUS — 1 646 строк / 271 593 символа;
- ENGINEERING_NOTES — 1 853 строки / 288 884 символа.

Верхние checkpoints исторически дублировались между файлами. Следующая документационная оптимизация должна оставить ROADMAP коротким планом, PROJECT_STATUS — компактным live snapshot, а ENGINEERING_NOTES — единственным местом для подробных source-backed доказательств. Уникальную историю и доказательства сохранять; не удалять записи без проверки.

### Ограничения

Никакого merge, release, promotion, install/deployment, router changes или изменений отдельного Tachyon Core. Никаких performance claims без воспроизводимых измерений.

---

# Engineering Notes --- Tachyon optimization

## Current checkpoint — 2026-12-04 15:57 UTC

## Source-backed audit — manual rollback receipts and WDTT parser boundary

### PR #88: LKG rollback response contract

- Exact failing run: [47369480178](https://github.com/Joka-kun/tachyon/actions/runs/47369480178), Rust job `145168179037`. Formatting and Clippy passed; unit tests reported 789 passed / 1 failed. Failure: `core_mgr::core_mgr_tests::lkg_rollback_response_rejects_apply_failure_after_commit`, `src/core_mgr.rs:9052`, actual JSON field was `null` while the test required `true`.
- Source inspection found both committed-but-not-applied branches (`Some(Err(_))` and `None`) omitted `changed`. This contradicted the documented receipt contract: once the configuration commit succeeds, persistent state has changed even when runtime application fails or was not started. `applied=false` must remain explicit; it must not be presented as a successful runtime rollback.
- Updated `src/core_mgr.rs` on the existing PR branch. Commit: `2ce53732463564c163570483ec02c67694a2f383`. Added `"changed": true` to both branches and strengthened `lkg_rollback_response_rejects_missing_apply_receipt` with the same assertion. No other production module, dependency, Core binary, configuration format or router state changed.
- Exact-head CI [47370522160](https://github.com/Joka-kun/tachyon/actions/runs/47370522160) is active. At this checkpoint ShellCheck/Packager is SUCCESS; Rust and Frontend/Locale are still in progress. The fix is implemented but not yet CI-qualified.

### PR #87: WDTT/CSQTT parser extraction

- Base is PR #48 head `474badac6ce8da9f2d997a36170398a32a27931a`; PR #87 head is `d2e719273fcca6a105f17e17a30f6b3ec9fe7164`.
- The extracted parser block moves 972 lines into `src/config_gen/wdtt.rs`; `config_gen.rs` retains the dispatch point and private facade imports. The normalized moved implementation was compared byte-for-byte (31,790 characters) after stripping only visibility qualifiers. Helper access is limited to existing functions; no new Cargo dependency, unsafe block, JSON/API contract, routing semantics or Core protocol change is described by the diff.
- The current head's last commit changes only the four generated PO/POT timestamp headers; the source-bearing code was tested by run [47369259449](https://github.com/Joka-kun/tachyon/actions/runs/47369259449). At observation Frontend/Locale and ShellCheck/Packager passed; Rust remained in progress. Do not claim unit-test or package qualification until the run completes and the exact stack is reviewed.

### Evidence limits

- PR #84's four-job CI and #82's four-job CI are exact-candidate results; neither authorizes merge or deployment.
- #82's Full ARM64 APK/IPK payload identity was independently checked against build metadata. This does not generalize to other commits or artifacts.
- The current documentation branch is PR #42, `docs/project-source-of-truth-20261204`; PR #42 remains open and unmerged. Keep this branch as the single working documentation source until the migration is accepted.
- No merge, product promotion, release, package installation, router operation or Tachyon Core modification occurred in this checkpoint.


## Update: #85 passed Rust and ARMv6/ARMv7 gates — 2026-12-04

- #85 run 47364931873: Frontend PASS, ShellCheck/Packager PASS, Rust Check/Test/Pure-Rust Audit SUCCESS; ARMv6/ARMv7 release package build completed; Qualified product ARM64 package step now building. This is exact #78 commit 0d6221e plus only deletion of assets/readme/divider_stream.svg, so it provides combined source qualification for #78 plus cleanup through ARMv6/ARMv7. Do not equate this with final ARM64 artifact receipt until step and artifact checks finish.
- #78 own run 47363207451 attempt 2 still reports ARMv6/ARMv7 package step in progress, but #85 equivalent source has passed that job. Keep both records.
- #84 current head b28bed71c90557eb6f46eb22fac7cddfc37dfc7b, latest run 47366985635 in Clippy; no final result yet.
- #73 remains separate and in progress.

## Update: DNS dispatch detection consolidated — 2026-12-04

- #84 latest source head b28bed71c90557eb6f46eb22fac7cddfc37dfc7b (main.rs; prior commits 375eb32, de22fd0, 5e0f54d, 50cbc306). Added dns_selftest_options_start to centralize command recognition and argument offsets; main match now uses one guarded arm. Tests assert direct and nested aliases resolve to offsets 1 and 2, unrelated dns speed-test is not captured, and both dns-selftest/dns are local commands. Corrected earlier Rustfmt and E0308 Arc type issues. Latest CI 47366985635 queued at observation; no PASS claim.
- #78 run 47363207451 attempt 2: latest job 145152341575 has formatting, Clippy, Full/Light tests, service-probe fixture, Pure-Rust audit, MIPS32 atomic audit and six musl checks all SUCCESS. ARMv6/ARMv7 package build is running since 15:32:40 UTC. First attempt's single MASQUE rename test failure did not reproduce on attempt 2; no code change or test suppression.
- #85 cleanup deletion and #73 checked source parsing still building ARMv6/ARMv7 package after preceding checks; no full CI claim. Next promote only after these complete and independent package identity is rechecked.

## Checkpoint: CI повторной сборки и cleanup/CLI PR — 2026-12-04

- #78 run 47363207451 attempt 2 latest Rust job 145152341575: formatting, Clippy, Full/Light unit tests, service-probe fixture compile, Pure-Rust audit, MIPS32 atomic audit and all musl target checks SUCCESS. ARMv6/ARMv7 release package build is the only remaining Rust-job step in progress. First attempt had one Light MASQUE rename test failure (776 Full PASS, 608 Light PASS/1 fail); attempt 2 passed all tests without code changes. Treat first result as non-reproducible at current evidence, do not suppress test. #78 product ARM64 qualification job awaits Rust job completion.
- #84 current head 5e0f54dd6f574611ad5213fd841cf6b1dd66a7e5, src/main.rs only; latest commit fixes type mismatch by accepting &Arc<AppState> in shared DNS selftest runner. Initial CI 47364685887 rustfmt-only failure was corrected by generated style commit de22fd029bd38dfd0c8a90ec77dd7d12edaf9de7; new run 47366284989 is in progress. Earlier latest compile found E0308 expected &Arc<AppState>, fixed in 5e0f54d. Do not claim PASS until new CI.
- #85 exact one-file deletion remains in progress: run 47364931873, ShellCheck/Packager and Frontend PASS, Rust checks and ARMv6/ARMv7 package build in progress. Only verified unreferenced assets/readme/divider_stream.svg removed. No other candidate files deleted.
- #73 rustfmt correction was followed by generated locale commit; latest branch head ae3e46b465e882fae12fd12aa0715357bfc74516 and run 47365315311 in progress; Rust reached ARMv6/ARMv7 packaging, frontend PASS. No final qualification yet.
- Docs cleanup audit added: docs/project/CLEANUP_AUDIT.md commit abe7a29eca25d9f851755a50c7b4d2ab6ae55fb1; ROADMAP ccbb573dedcf07b3355baaa03c85ad12d73620f1; PROJECT_STATUS effafe56cb3ad7895317ce7c9387ea8364fb35dc; ENGINEERING_NOTES d0174b3714449e9184abcaf1b88516ca8db23160. Beads hl4252bdf-bgp and hl4252bdf-0fvm updated.
- Next: wait #78 ARMv6/ARMv7 build and product ARM64 job; qualify #84/#85; only then combine #78/#84/#85 into one product candidate. Continue only evidence-backed cleanup. No merge/release/deploy/router/Core/upstream changes, no runtime performance claim.


## Checkpoint: безопасная очистка и устранение дублирования CLI — 2026-12-04

- #78 Draft candidate commit 0d6221e95f59684df4cc1efeb8fafbc35589a487: ShellCheck/Packager and Frontend/Locale CI SUCCESS. First Rust attempt had 776 Full tests pass, Light suite 608 pass / 1 fail at unrelated-to-diff existing ubus_bridge::tests::masque_node_rename_persists_active_selected_tag_across_save_and_apply_sync, expect("Main") src/ubus_bridge.rs:22307. Run 47363207451 attempt 2 currently rerunning Rust; no qualification claim until complete. Do not mask test or assume flake; investigate only if repeat.
- New Draft #84 on #78, branch qualification/product-upstream-cli-dns-selftest-dedup-20261204, commit 375eb32e4a5e84f047a7c0de8f91d7a08d098422, only src/main.rs. Removed duplicated direct/nested DNS selftest option parser into one helper; corrected args offsets because args already excludes executable: direct options start 1, nested 'dns selftest' check args[1], options start 2. Existing implementation skipped first option and nested alias guard checked wrong index. Added tests for aliases and invalid seconds fallback. CI 47364685887 in_progress. No Core/config/runtime changes.
- New Draft #85 on #78, branch qualification/product-upstream-remove-unused-readme-divider-20261204, delete only assets/readme/divider_stream.svg (blob 9d5a8be5cd73257f1a1b8097c9a22e6aa5d6a164, 202 bytes), current tree had no reference in README.md/README.en.md, all RU/EN chapter markdown, mkdocs.yml or docs/overrides/main.html. 13 remaining README SVG assets referenced. CI 47364931873 in_progress. Exact deletion commit 5634e37f837308be366bef167f8c36ca30543b1c.
- Cleanup audit at #78 base: all 36 docs screenshots (18 EN/18 RU) referenced by corresponding chapter/README; duplicate gettext POT/PO blob pairs retained because canonical frontend locale and LuCI packaging paths both consume them; all tracked Rust src/*.rs modules are declared by main.rs (feature-gated modules included); tools scripts have explicit build/CI/manual roles; fixture service_probe_tls_socks.py is compiled by CI. No other safe orphan deletion established. Do not delete vendor LuCI/EntWare resources or generated package assets based on duplicate content alone.
- #73 formatting failure fixed in commit fc3a9ad2ada0d0f92a5e83a02bc1b2f780b39623, new run 47364189629 in progress. #79 compatibility JSON/UCI writes and other PRs remain independent; do not duplicate.
- Beads hl4252bdf-bgp and hl4252bdf-0fvm updated. Next: finish #78 Rust retry; qualify #84/#85, then combine only after base candidate success. Continue audit direct writers and single JSON/UCI owner; no merge/release/deploy/router/Core/upstream changes, no performance claim.


## 2026-12-04 — tracked-file cleanup evidence

Exact recursive tree #78 0d6221e95f59684df4cc1efeb8fafbc35589a487 nontruncated: 635 blobs, 29,695,967 bytes, no empty files, two byte-identical pairs: fe-app-tachyon/locales/tachyon.pot and luci-app-tachyon/po/templates/tachyon.pot (513254 each); tachyon.ru.po and ru/tachyon.po (706968 each). distribute-locales.js creates these copies, npm locales:actualize invokes it, build.sh supports SKIP_FE_BUILD=1 prebuilt Full views, hence keep all until verified generation/packaging redesign. docs/en|ru README vs index serve GitHub and MkDocs respectively; exclude_docs and docs/hooks.py explicitly bridge paths, not redundant garbage. #80 be12d3d tree no compiled legacy LMO, 634 blobs, 29,331,679 bytes, exact PO/POT SHA retained; review active CI before promotion.

Legacy SFTP template .env.example blob 790c88c93fe70881a6462c137350100aa9589338 (397 bytes) refers to absent tachyon/files/usr/bin and usr/lib. Exact #78 sources checked for env keys/dotenv/sftp: README.md, README.en.md, both CLI docs, build/install/uninstall, package.json/lock, build-views/light, tsup, ci/build workflows, pre-push, capture_docs_screenshots.mjs (16), no matches. Default branch search zero, not exhaustive branch grep. Existing #81 branch collision; concurrent 841274b26f6b4d67fc0a8a23d688cb22254c083b removed file before attempted deletion, read-back confirmed compare from 50fea3d only 16-line deletion and tree absent divider_stream.svg and env. Comment 7415782784. #80+#81 separate candidate removals 365003 raw bytes; cannot claim combined tree or runtime improvement. Local cleanup inspect CURRENT_MANIFEST_HOLD; project HOLD_INVALID_INDEX_RECEIPT. No local mutation.

#77 raw fmt failure job 145145621532 corrected exactly three hunks, commit eb1f5c77968913b14a9f06336062cc74f6aae1bf (+9/-3), only test formatting; run 47363729540 unit tests step SUCCESS, frontend/packager SUCCESS, cross-target in progress. #78/#79/#80/#81 CI not complete. No deployment.


## JSON/UCI independent write outcomes — 2026-12-04

PR #79 exact base #71 a069a01c99b18d1fcb9de5bcc76fdaa0e7a6b54d, commit 8da9d08f5f91c8ecfcff3dc4e12e6b1863ff94fe, ubus_bridge.rs blob 6b221d0598645c89d9e1856317eda1f551d4172f. Readback one file +101/-14, two hunks. Existing persist_json_sections ignored both writer Results, unconditionally updated legacy mtime and cloned Map into Value::Object. New private persist_json_sections_at(map,json_path,legacy_path,last_uci_mtime) -> (Result<bool>, Option<Result<bool>>) calls existing write_json_if_changed and write_file_if_changed, both independent, only successful UCI outcome records mtime. Existing crypto_gen write_bytes_with_mode_if_changed creates parent and atomically renames; no duplicate mkdir required. Wrapper logs each error separately, retains void contract because native commit may already be durable. No new dependency or alternate writer. Test uses local receipt sentinel u64::MAX and isolated directory destinations; verifies individual failures, both failures, unchanged-byte suppression, no legacy path, exact serializer bytes. No test run locally; CI 47363229381 running. Source-level fix only pending CI, not a fully consistent two-file transaction. Bootstrap/reload paths and poisoned locks untouched; global cache still updated before persistence; external file race and postcommit stale mirrors remain. Do not equate stderr with caller error propagation. Follow up explicit degraded state/reconciliation, deterministic stale publication fixture, lock order audit; move owner once eh3 prerequisites qualified. No production/router/Core/upstream changes or merge.


## Checkpoint: единый кандидат сборочной системы #78 — 2026-12-04

- Published Draft [#78](https://github.com/Joka-kun/tachyon/pull/78), qualification/product-upstream-build-consolidated-20261204, commit 0d6221e95f59684df4cc1efeb8fafbc35589a487, tree ddd02389133c35f9ec031430fa4a0b85b5295e3b. Exact parent #50 e37b12a18783f98a2229b205a94f0a80e504d780, already includes #47 22a14801cf7836d035084f6a327c310b3546d3f8 (ahead14/behind0 verified). Transplanted six exact #51 locale blobs after verifying base unchanged vs 3820165; exact #53 release workflow blob and applied its test hunks together with #55 fresh-output guard and test on existing #50 test suite. Only unreachable if false block removed from CI, fail-closed dirty/untracked checks and payload lineage retained. Exact GitHub readback 10 files +298/-14, build.sh mode 100755 retained. No new dependency. CI [47363207451](https://github.com/Joka-kun/tachyon/actions/runs/47363207451) queued; no local test or combined PASS claim. Prior tool call limit recovered by publishing blobs in smaller batches; no partial branch mutation. Original PRs left unchanged; no duplicate implementation.
- Qualification requirements: all Full/Light Rust/Node/packager tests, no date-only drift on repeat generation, fresh directory and SOURCE_DATE_EPOCH fixtures, exact APK/IPK payload receipt independent of workflow; confirm current #50 ancestry remains applicable and reconcile concurrent changes. Independent receipts for earlier #47/#50 remain valid only for their exact artifacts. Beads hl4252bdf-bgp updated.
- Parallel work now includes #69 client-ticket import, #71 checked UBUS Telegram, #72 restore side-effects diagnostic (do not merge), #73 async source parsing, #74 HTTPS probes, #75 backup guard, #76 panel auth, #77 client bypass, #79 JSON/UCI persistence. No duplicates or unsupported PASS claims. Next: qualify #78 and consolidate other already-tested stacks, keep explicit replacement separate from checked edits; review #79 mirror write ordering/failure semantics before further extraction. No merge, release, deploy, router/Core/upstream changes or performance measurement.


## 2026-12-04 — checked client bypass UBUS

Source on #71 exact a069a01c99b18d1fcb9de5bcc76fdaa0e7a6b54d ubus_bridge.rs:14400ff toggle_client_bypass used d.clone() (detached CLI snapshot) then commit_transaction_boxed, potentially overwriting concurrent edits. New #77 commit b79251e309e0dc2768794ef0dc4d4188905de1fe, only ubus_bridge.rs +92/-45, blob ebc1c54879e3b443f105ee0f87e45b24da25fa35. commit_client_bypass_edit captures expected/candidate in same read guard, reuses checked engine, preserves original first-condition and enable/disable/toggle behavior including no-op semantics; no silent retry. Handler mirrors current state and schedules reload only on Ok; same JSON result/error shape. No new lock/dependency; existing mirror read-lock/I/O behavior retained, not a general mirror fix. Added test_client_bypass_edit_validation_failure_keeps_store, isolated temp store + invalid disable_quic_mode, verifies unchanged bypass list, generation, persisted bytes, no LKG or Core file; no actual network operations. Read-back verifies fresh checked helper, call, no d.clone in handler, success-only mirror placement and test existence. CI 47363106470 pending/in progress; no test execution claim. Parent #71 47362401953 tests PASS, cross target active; #60 47359602326 Rust job SUCCESS, ARM64 active. #74 overlaps UBUS file, reconcile at integration, no duplicate extraction. No performance measurement.


## Independent ARM64 archive verification and compatibility publication boundary — 2026-12-04

Actual downloaded ZIPs 15854139068 (#47) and 15855287203 (#50), Python zipfile/tarfile/hashlib plus readelf inspected raw bytes (no package execution). ZIP digests 5d29a6bea8e0217166b07813e7f1dd80419318517055bdfe21cf87de73522c35 and 159405bdc511888bd23f62aa013b84f04a23ec9e944e6912bd79d2ec8a62c736 match GitHub metadata; CRC OK, manifests 6/6 each, regular payload map 25/25 each path/mode/hash/size identical. Binary SHA256 respectively 77e59f7dacffe025262745929b7036c52e0e316d87e4e18450cdddce9aac5c62 and e09e443f057bea0392f5d0b7f7f6d5c36f80a149a833846737502ddfa2e1b9e2, 5140216 bytes each mode 0755, matches both package formats and build-info. Independent ELF64 AArch64 EXEC no PT_INTERP. Tested->packaged source 93ae6a903bccde941fba9de3df57c5804c608438 -> 22a14801cf7836d035084f6a327c310b3546d3f8 and d248544440c466c6518aaf9ec0b9969aa857f437 -> 4f14ee0caaa5b6b26d175bc0f9e03f1592a7b47d: compare ahead 1 behind 0; actual four PO/POT patches date-only. Raw successful ARM64 jobs 145137609986/145137182036 show checkout SHA assertion, direct parent check, cmp actual APK/IPK/target, metadata derived from payload. Full artifacts only; no separate Light package verification or install. Beads bgp updated.

Source audit on #66 6feeccf200f6a53bf38b45f03d6839d0f60fcbc9: api.rs sync_committed_store clones under read guard and publishes after release (765–769); UBUS sync_from_store_to_json_and_cache (18427ff) reads map then serializes then sets map under separate lock, allowing a source-observed stale publication window. persist_json_sections at 201–219 ignores directory creation, JSON and UCI write failures; cache already changed at 228–233; mtime recorded after attempted write. 23 json_sections_store().write() sites counted, several adjacent async calls; adjacency does not prove a lock across await. Before changing lock lifetime audit lexical scope and inverse data/map lock order. Derived section-cache (6480ff) builds PreparedSources and balancer caches + disk I/O, not same authority as JSON/UCI mirror; avoid holding read guard throughout that expensive work without benchmark. Proposed deterministic fixtures: stale mirror A after B, JSON destination directory and UCI destination directory separately, no false successful receipt; native commit may already be durable, so distinguish postcommit mirror failure from transaction rollback. Single owner eh3 remains gated. No defect reproduction for mirror, no production edit or new dependencies. #66 27/27 checked partial calls confirmed, fmt/Clippy/unit test steps PASS but overall CI incomplete. No merge or deploy.


## 2026-12-04 — UBUS Telegram failure handling and compatibility ownership

Exact #66 base 6feeccf200f6a53bf38b45f03d6839d0f60fcbc9, src/ubus_bridge.rs:14500–14560: telegram_set_lang/start/stop ignored transaction Result, then published detached tg_copy; start/stop runtime override and wakeup preceded persistence. Candidate #71 be5887e883e31381acbc105a94aa2afc087bbba9 only ubus_bridge.rs +108/-45; helper commit_telegram_cli_edit reads current state, short circuits no-op, captures ExpectedStore under same read lock, commits via existing checked API. Both callers return success=false/ok=false/error on failure, only on success mirror current telegram under read guard, then notification/override (start/stop still wakes on no-op). Preserves specialized mapper and feature gate. Test test_telegram_cli_edit_noop_and_validation_failure uses temp store with invalid disable_quic_mode, verifies no-op and failed edit leave live Telegram, generation, store bytes, LKG and Core file unchanged; no global mirror or router operation in fixture. Static readback only, not CLI integration test. First CI 47362255724 failed fmt hunk :14222; exact formatting fix 16fc0378702f75ca32b22930bb53973d9f545b4c, blob 93cbae8607ccac957bdf2eba0e423ebb85bd4e11; run 47362401953 pending. PR comment 7415529276. Need endpoint error fixture and concurrent override ordering test.

Compatibility source audit: store.rs:9130–9245 generic struct serializer produces scalar arrays, omits empty strings, preserves unknown keys; :9385–9409 Telegram generic Full mapping excludes managed_routers, Light passthrough. ubus_bridge.rs:236–327 specialized mapper emits admin_ids CSV, includes empty string values, removes allowed_chat_ids/admin_id/polling_interval. Existing sync_telegram_section_skips_unchanged_and_roundtrips test expects CSV and no-op. REST api.rs:1903–1905 still general mirror plus separate saved_tg publication; do not delete duplicate call without canonical representation migration and stale publication tests. persist_json_sections:201–219 ignores JSON/UCI errors; #71 does not fix that. #68 installer synchronous core hashing/rename after stop, while self uses spawn_blocking; defer offload until #70 cancellation/owner contract reviewed. No performance benchmark.


## Checkpoint: независимая проверка APK/IPK и Full/Light assets — 2026-12-04

- #47 run 47357803615 all 4 jobs SUCCESS, tested 93ae6a903bccde941fba9de3df57c5804c608438, built 22a14801cf7836d035084f6a327c310b3546d3f8. Downloaded actual artifact 15854139068 (8352294 bytes), independently computed ZIP SHA256 5d29a6bea8e0217166b07813e7f1dd80419318517055bdfe21cf87de73522c35 matches API metadata. Python zipfile/tarfile/gzip/hashlib/struct read archive without execution: SHA256SUMS 6/6 PASS, extract usr/bin/tachyon from APK and IPK, byte-identical 5140216 bytes, SHA256 77e59f7dacffe025262745929b7036c52e0e316d87e4e18450cdddce9aac5c62 matches build-info, ELF64 LE machine=183 AArch64. Artifact identity defect independently resolved for this exact candidate, not deployment approval.
- #50 run 47357617354 all 4 SUCCESS, tested d248544440c466c6518aaf9ec0b9969aa857f437, built 4f14ee0caaa5b6b26d175bc0f9e03f1592a7b47d. Artifact 15855287203 (8352142 bytes), actual ZIP SHA256 159405bdc511888bd23f62aa013b84f04a23ec9e944e6912bd79d2ec8a62c736, manifest 6/6, APK/IPK payload byte-identical 5140216 bytes, SHA256 e09e443f057bea0392f5d0b7f7f6d5c36f80a149a833846737502ddfa2e1b9e2 matches build-info, actual ELF64 LE AArch64, no PT_INTERP/PT_DYNAMIC. Both build-info tested/built lineage independently compared via GitHub: one direct child, exactly four PO/POT date-only +2/-2 each; no other file changed. Cargo.lock SHA256 c30fbb37c2733cec026f228b4fd84b169c6cc179119dbf8ac165d73534771e27 recorded in both metadata, not independently recomputed from source.
- #50 UI artifact 15853771258 downloaded; actual ZIP SHA256 768d8438126600846571ab62c2fb566222ecddc3e5dfddc886b1c25c56eddf76 matches API. Full 17 files, Light 14; server.js, parental.js, fonts/TwemojiCountryFlags.woff2 Full-only; main.js and tachyon.js bytes differ between editions. All 17 generated Full files match both downloaded ARM64 APK/IPK exactly. Initial whole-directory comparison found additional launcher.js; traced to explicit --launcher-js default openwrt/launcher.js in packager lines 953,1035,1051. Both package launcher bytes match exact source Git blob 6a6e903f930782b918723a2fa38d2152bc0728c7. No independent downloadable Light ARM64 package inspected. No runtime execution, release reproducibility or performance claim.
- Stack caveat: #50 current head ahead12/behind2 #47, common ancestor b16c6ca86b41e18d3c86a385bef5dc4082a4b68c. Reverse compare shows #47-only workflow status step and dead if false branch; reconcile before joint CI, remove unreachable block in integration without weakening guards, retain #51 idempotence. Independent PASS does not prove combined stack. Beads hl4252bdf-bgp updated with both payload and UI receipts. No new source commit during this evidence stage; no duplicate implementation.
- #66 run 47361240018 frontend/packager SUCCESS, Rust in progress at observation; current head 6feeccf200f6a53bf38b45f03d6839d0f60fcbc9. #60 combined run 47359602326 still in progress. #62 corrected run 47361027116 in_progress. #68 new streamed binary install stacked #67, do not duplicate. Next P0 consolidate #47/#50/#51/#53/#55 with exact tested commit and repeat independent verification, #60→#66 full CI; #52→#56→#58→#64→#67→#68 updater and #59→#63 install safety; UCI ownership/direct writes after consolidated base. No merge, release, deploy, router/Core/upstream changes.


## Checkpoint: 27/27 checked REST dispatch calls — 2026-12-04

- #66 latest inspected parent 2d2175073b51ec10f74392d67fd209ebc23e779c contained 25 checked / 5 unchecked dispatch calls. New production commit ba3678d73d49e75e431b860e2d6c9154fb226337, api.rs blob 25b0c410ef8d82a282fabb6f53e07dcb96eb1c54, exact diff +4/-4. Migrate /api/telegram/save and /api/system/import-legacy to same capture_partial_edit and commit_and_sync_checked (existing ? style, success-only reload/mirror/notification preserved). Source audit store.rs import_from_blocks_impl at 5308ff: rebuilds several collections in detached candidate but preserves omitted settings, hence snapshot-dependent edit, not unconditional replacement. Readback verifies 27/30 checked, remaining 3 calls are full-store/wizard shared arm and two restore paths; 27/27 classified partial/merge calls migrated in candidate only. Direct writers and other transaction entry points not covered. CI 47361240018 pending; no local Rust execution. Beads hl4252bdf-0fvm updated.
- #66 prior run 47360286620 failed rustfmt in new test (multiline LKG assert), parallel 0c2c358e328957688eeddf894e6a0c8f5149efad already corrected and widened partial route coverage. #62 run 47360082098 failed solely formatting catchall predicate, concurrent a34c6457985edd8bce55e5c32209443070cd2e33 corrected exact hunk. Attempted same correction received 409, re-read confirmed fix, no duplicate write. No PASS claimed.
- #47 run 47357803615 and #50 47357617354 Rust/frontend/packager SUCCESS, ARM64 in progress at observation; no accepted package bytes yet. #60 combined run 47359602326 frontend/packager SUCCESS, Rust still running. #65 probe ownership and #67 binary operation in-process owner open. #67 guard uses AtomicBool and RAII; it is in-process only and does not prove exclusion across CLI/daemon processes. Separate review necessary, no new lock framework proposed. #51/#48 Ready, #56 source 4/4 PASS.
- Next: qualify exact #60→#66 full/light tests and package, audit direct writers UBUS/Telegram/watchdog and whole-store external revision/restore contracts separately. Keep mirror race/error and UCI ownership eh3 separate; #62 native policy fixture CI, #65 probes, #52→#56→#58→#64→#67 and #59→#63 safety stack, #47/#50 payload qualification. No merge/release/deployment or router/Core/upstream changes, no measured performance win.


## Full-only REST checked migration — 2026-12-04

PR #66 commit 2d2175073b51ec10f74392d67fd209ebc23e779c, parent snapshot 95a91b79e2dfe9c415a7b8ecdbc12b2c118c2add; api.rs exact blob e354ce02ab02a7dcfb0175813c40e492cc274a19. Seven hunks +14/-14 only: server-inbounds save/delete and parental profiles save/delete, schedules save/delete, guest-mode/save. Same read-lock capture, boxed candidate, checked commit; existing business logic, 400 envelope, success-only reload and Full/Light cfg preserved. 25/27 partial arms protected by opt-in API, not qualification or all-writer correctness. Remaining unchecked dispatches: PUT/store/wizard and two restore replacement branches (intentional), telegram/save and legacy import (partial). CI 47361109423 pending. No local test run. Concurrent route-domain/sources/balancers/groups migration already present; no duplicated edits.

Remaining source review on exact commit: api.rs:1886–1920 telegram/save computes proxy_changed and saved_tg then after success separately calls sync_telegram_section_to_json(&saved_tg), optional reload, resets override, wakes bot. ubus_bridge.rs:320–326 separately persists map, 18427–18435 generic sync already persists whole map/cache. Need determine whether telegram-specific serialization fields preserved by generic sync and avoid stale post-commit mirror publication; do not casually drop existing call. store.rs blob 4c34e4e62997f2b123c6795fb2ae6c934ef93d1b: legacy import 5155–5194 reads primary/fallback UCI, imports via cache and marks migration; import_from_blocks_impl 5316–8395 direct fs scan sees selector reads, no direct fs writes, transitive helpers require review. Keep full replacement and external input semantics explicit. Existing API conflict HTTP 400 retained pending client compatibility review; no blind retries. No new dependency, no runtime deployment, Core/router untouched.


## 2026-12-04 — checked routing and source-group REST operations

Commit 95a91b79e2dfe9c415a7b8ecdbc12b2c118c2add on #66 exact base 0c2c358e328957688eeddf894e6a0c8f5149efad: only api.rs +56/-14, blob 088295da7682887f0b64e1413d190a6e951f6536. Migrate seven route arms (route-domain, sources save/delete, balancers save/delete, groups save/delete) to existing capture_partial_edit and commit_and_sync_checked. Parsing source links remains before capture, no new lock across awaits; reference cleanup and subscription refresh/reload logic preserved. Static read-back: each arm has capture, checked commit, reload text after commit, no unchecked commit (28/28); executable tests not yet verified. No auto retry; HTTP400 envelope retained. Snapshot check protects server-side preparation, not stale external payload for same entity. Concurrent 2d217507 adds seven Full arms; 25 checked and 5 unchecked total. Full capture .await? differs from explicit error JSON, assess contract before consolidation. Telegram save uses candidate-derived saved_tg for subsequent mirror; legacy import invokes import_legacy_router_files, audit external side effects. These two not migrated in this pass. Keep three full replacements unchanged. #60 unit test step SUCCESS; raw log BlobNotFound, no exact test totals. Latest #66 CI 47361109423 pending. Comments 7415340778 and 7415359339. No runtime or Core change.


## Checkpoint: REST conflict contract и диагностика native policy tests — 2026-12-04

- #66 checked REST reviewed exact 4d2989fa367422fafcf7cab304672d1f2500ce38, stacked on #60: settings/save + agent/config/set alias, sections save/delete/reorder/toggle, conditions save/delete; one capture_partial_edit/commit_and_sync_checked reuses ExpectedStore, preserves source=save and HTTP400/error envelope, no blind retry. Whole-store restore/import and other partial routes unchanged. Compatibility mirror race/error separate. Test-only follow-up 4f8abcf2c3726f7927a66399f2e2588d2d9254ff, src/api.rs blob af81a3598579fc309e5b419af0a0bda77a75945b, +7/-2 exact diff: strict initial/final disk reads (old .ok() could accept two failures), assert LKG absent before and after stale conflict. No production code change; CI 47360286620 pending, no local Rust execution. Beads hl4252bdf-0fvm updated.
- #62 source run 47358532223 Rust job 145129459734: 777 PASS / 2 FAIL; priority widening characterization PASS, group isolation expected NodeA got [], ads block before catchall assertion failed. Source review at 56cee102368d3ed42b63ae8b78e817b1a4929e8a: prefix_matches_tag matches source id/name/node_prefix or delimited prefixes, not exact bare NodeA; route compiler reorders bypass/block before first catchall at 16521–16544 and emits bare catchall at 17401ff, original test picked first any FixtureNode outbound (may be diagnostic route). Concurrent d044e4b72c914c329783c3ed84288e04c7965022 corrects fixture to anchored regex ^NodeA$ and ^NoMatch$, requires actual unconditional catchall (outbound/action only), includes rules on failure. Verified exact diff, did not duplicate or mask failure. Run 47360082098 in_progress at observation, no PASS or production routing defect/fix claim; actual Yandex policy still not imported. Continue strict opt-in group leaf membership qualification, not global semantic change.
- #60 consolidated code run 47359602326 on 2051a7a6a29cb392d13941d151ae294b21aca19c frontend/packager SUCCESS, Rust in progress at observation; head f895202f05c76268261fb9a576fb68f20dc35dc3. #61 remains independent reference, do not integrate duplicate primitive. #65 new native URL probe refactor, #64 verified rollback, #63 TLS stacked on #59; avoid duplication. #47/#50 current runs 47357803615/47357617354 frontend/packager PASS, Rust in progress. #51 and #48 Ready, #56 source 4/4 PASS; no combined or artifact identity claim.
- Next: qualify #60→#66 and validate direct-writer/late publication, then migrate remaining partial edit routes with explicit replacement distinction. #62 baseline CI before native filter migration, coordinate #65 probe ownership. P0 #47/#50 provenance, #53/#55 output/epoch, #52→#56→#58→#64 and #59→#63 safety qualification. UCI owner extraction remains blocked; no merge/release/deployment or router/Core/upstream changes, no measured performance win.


## 2026-12-04 — checked section and condition REST edits

On existing #66 branch qualification/product-upstream-checked-rest-settings-20261204, concurrent head moved from 64f6d805c0a6900900ffd01c14ebfc2905e4b2ad to 2f721d32b14966d3a9f431caab502296a636bf4b. Initial write refused; compare/read-back confirms four intended routes still unchecked and consolidated #60 changes preserved. Commit 4d2989fa367422fafcf7cab304672d1f2500ce38 adds only api.rs (+32/-8), blob e9f40cdfbf9d3015253441f142398c0538070c52. POST /api/sections/reorder, /api/agent/v1/section/toggle, /api/conditions/save, /api/conditions/delete capture expected and candidate under same read lock via existing helper, use commit_and_sync_checked; preserve operation logic (condition deletion also removes references), response envelope and source=save; no auto retry of non-idempotent toggle/reorder. Existing commit_and_sync_checked mirrors only after successful transaction, reload remains success arm. Static read-back: each route contains capture and checked commit, no unchecked commit, reload text after commit (16 structural assertions); no compiled/endpoint execution claimed. Earlier three arms unchanged. Full import/restore/select-node unchanged. Mirror race remains separate. CI 47360166459 pending; PR review comment 7415219691. #60 CI 47359602326 Rust tests running, frontend/packager PASS; #61 cross ARMv6/v7 active. No merge/deploy. 


## Checked transaction consolidation staging — 2026-12-04

Source-backed overlap #60/#61: shared ExpectedStore generation + exact serialized bytes, double guards. #61 capture feature gate not suitable for Light subscriptions. Canonical base #60 c29a27167e8f893325ae576043d93b2fe2bcf8bd. Staging branch staging/checked-transaction-consolidation-20261204: fc8235cc485bd240dc80b15cd13a10654eae41c3 ports exact smart_detect.rs blob 8079c1134739b2da81c3f8a05c747a29b4cc0a29 from #61 4047cf12bf31a0d47c8743aa43d95ac1c29ffc0a. b575058c115810ad731c58472d35fdc99f7ee355 transaction tests blob cbd45399e02aef31c31499c2a0b48e427b072135; readback confirmed transaction production section unchanged vs base, single ExpectedStore, capture unconditional, one stale regression test now checked A+B plus fresh retry preserving both edits in memory and disk. Added unique nested map and unversioned direct writer/no LKG/history/ABA tests from #61. No auto retry; no new dependencies. #60 run 47359210948 failed fmt only (raw job 145131960578 core_mgr.rs expected.ensure_current line wrap). Parallel head 2051a7a6a29cb392d13941d151ae294b21aca19c contains exact formatting fix, run 47359602326 in progress. Staging head 8187e1beba892f810014ef9b02cca28496b3d84e mirrors that exact format-only core_mgr blob 517c653117724618b353d2e917a18de8a0126a38. No active PR branch edits, no duplicate PR. Stage not qualified; no CI run for staging, no local Rust compiler. After parent CI, reconcile staging to final #60 and run combined tests before replacing #61. Remaining API/UBUS/Telegram/watchdog partial mutations and UCI mirror failure/order are not fixed. No runtime/router/Core changes.


## 2026-12-04 — checked edits and strict policy admission review

#60 run 47358607633 failed Clippy (job 145129724337): AppState::load_or_create(&tmp_dir.join("store.json")), needless_borrows_for_generic_args. Parallel 626d3b1 fixed borrow; read-back verified. Run 47358944767 cancelled, current c29a27167e8f893325ae576043d93b2fe2bcf8bd changes core_mgr.rs (+2/-1), run 47359210948 active. Do not overwrite or restart. #61 run 47358048035 job 145127811895 step API confirms fmt, Full/Light Clippy and unit tests, service prerequisites, Pure-Rust, MIPS32 and musl SUCCESS; ARMv6/v7 packaging in progress. This is not combined qualification.

Native policy review on #62 exact head 56cee102368d3ed42b63ae8b78e817b1a4929e8a: config_gen.rs:23245–23373 dashboard filter retains candidate set when empty, section_target_tag_hint uses direct on cycle/depth limit; :23388–23417 balancer spec and explicit pool each retain previous candidates on empty; :21888–21986 priority tiers accept direct/nested balancers, pool resolution expands to filtered/all pool if no intersection; :23430+ fallback can append another outbound. Legacy semantics may be intentional. Google strict section/group policy must be explicit and enforce admitted leaf-node set through final routing/priority resolution, incl nested tiers and explicit direct/fallback, without changing ordinary balancers. Yandex Ads uses native block section/rule_set, verify emitted matched route and disabled case. PR #62 comment 7415083001. Existing three synthetic tests characterize, not prove strict enforcement or real Core behavior. No runtime policy changes or new dependency. #54 closed unmerged; retain single #56 candidate. No production code change this pass.


## Checkpoint: Clippy #60 и нативные policy seams — 2026-12-04

- #60 run 47358607633 job 145129724337: actual log cargo fmt PASS, Clippy FAIL only needless_borrows_for_generic_args at transaction.rs:1145 in test_expected_store_detects_unversioned_mutation; tests not reached. Exact one-line fix 626d3b1de95bc31877b4a0aaee743a039a362117, blob df281f6c3762ad232aaef8156be34dba7ef066cc, GitHub commit diff +1/-1 only transaction.rs, no lint suppression or production change. New run 47358944767 in_progress. Beads hl4252bdf-0fvm updated. #61 sibling run 47358048035 frontend/packager PASS, Rust in progress; reuse single ExpectedStore from #60, preserve additional #61 tests, do not integrate duplicate primitive.
- #62 native Google Filter/Yandex Ads characterization reviewed at head 56cee102368d3ed42b63ae8b78e817b1a4929e8a, config_gen.rs blob 55e471b31f9197dfaf5606967d03107d46cde802. Existing tests isolate OutboundGroup membership, characterize unrelated priority pool widening, and native rule_set/block before catchall and disabled section (synthetic only). Actual source lines 21888–21986: resolve_pool_tags intersects pool with candidate_set, but if no match falls back to filtered/full pool; direct and nested balancer tags also bypass intersection. At 23430ff explicit fallback_section appended. This is native behavior, not a bug in ordinary mode; strict opt-in admission requires leaf membership across priority/nested selector/fallback, explicit empty/unknown policy, no global behavior change. Preserve raw cached nodes and other groups. Native Yandex ads rule_set/block in Full/Light; actual router list/allow exceptions not exported, no invented rules; no new daemon or scheduler. #62 run 47358532223 frontend/packager PASS, Rust in progress; no test result claimed yet. Existing tasks hl4252bdf-fqh/w4q/tkmf track work.
- #56 source run 47354939688 4/4 SUCCESS including ARM64 (code 80c04acf, head generated locale child 564da599); #54 no longer open in current PR listing. #51 Ready, exact 4/4 SUCCESS; #48 prior 4/4 SUCCESS. #47 run 47357803615 and #50 47357617354 frontend/packager PASS, Rust in progress. #63 installer TLS, #59 SHA256 and #58 required backup open; no duplicate PR. Prior CI artifacts still require payload/lineage evidence from #47.
- Next: qualify #60 and #61, consolidate single checked transaction primitive before other callsites; verify #62 baseline tests and then design opt-in admission and native block policy without broad changes. P0 #47/#50 artifact qualification, #51/#53/#55 build review; #52→#56→#58 and #59→#63 safety qualification. UCI extraction remains blocked. No merge, release, deployment, Core/upstream/router/config writes. No performance measurements.


## Checkpoint 2026-12-04 — единый checked transaction и CI #60

- Independent raw log #57 run 47357465368 job 145125708921 rechecked: accepted=true, live_label="baseline label", live_quic="all", persisted_label="baseline label", persisted_quic="all", core_unchanged=false; 780 PASS/1 intended FAIL. Lost update confirmed in live and persisted state; Core config bytes changed in isolated fixture, not actual router.
- #60 run 47358202126 Rust job 145128468057 stopped at cargo fmt --all --check: only reported formatting diff transaction.rs:1147, chained expect("unchanged"). Frontend/packager SUCCESS. Current branch had advanced to 166ab3f65ed65971c2ef81aa2bb86c654b6f78da via four locale changes. Fixed exact rustfmt hunk in existing #60, commit 7f02a4a7987b908f9944d5675423476a969d065d, blob af5fad4107fd0ed39fb515afae030c81721fdba7, compare +3/-1 only transaction.rs; no logic change. Replacement CI 47358607633 in_progress. No local Rust toolchain, no full PASS claim.
- Compared exact transaction.rs #60 b7d77934463fce9e96c5e718cbc136340c35be63 and #61 4047cf12bf31a0d47c8743aa43d95ac1c29ffc0a: common ExpectedStore, generation+serialized bytes, precompile and final publication guards; #61 capture cfg(smart-detect/test), #60 needed unconditionally for subscriptions incl Light. Canonical combined plan: one primitive with #60 availability, preserve non-overlapping tests from #61, port only Smart Detect callsites; no double implementation. PR #61 review comment 7414997782. #61 run 47358048035 frontend/packager SUCCESS, Rust in progress at observation. Both still opt-in; unchecked API/UBUS and other writers remain. Need deterministic mutation after precheck/before final publication, conflict side-effect checks and post-commit mirror race tests. Do not retry stale candidate.
- #56 run 47354939688 all four jobs SUCCESS, code-bearing 80c04acf218ce0eb02139bdb924c388417a200f3; compare to current 564da599c87c96dcc2870be4d8e2bf481f173c47 shows only four locale files (+2/-2 each), no Rust change. Older packaging workflow still provisional: no accepted payload identity claim. Prefer #56 over overlapping #54 after parent #52 qualification. #58 required backup and #59 mandatory checksum reviewed diff; existing backup condition is_file can conflate inaccessible/absent path, and checksum contract excludes old releases without manifest; retain as review gates, no duplicate PR or runtime changes.
- P0: complete #60/#61 combined checked edit qualification, #47/#50 package provenance, #51/#53/#55 build review; P1 checked API/UBUS migration and UCI compatibility ownership after combined base, #52→#56→#58 and #59 safety review. No merge, release, deploy, router/Core/upstream mutation or measured performance improvement. Home Lab admission HOLD per prior checkpoint.


## Confirmed stale-store overwrite / historical checked transaction reuse — 2026-12-04

Evidence: #57 run 47354593425 raw job 145115643418 fails exactly at line 1159 (780 passed, 1 failed, actual baseline label). Follow-up a2e9131a6e6863451b2bc1729ec40a59591e73ec run 47357465368 raw job 145125708921 emitted `STALE_CANDIDATE_EVIDENCE accepted=true live_label="baseline label" live_quic="all" persisted_label="baseline label" persisted_quic="all" core_unchanged=false`. No incident on production router claimed. Diagnostic branch remains RED and separate.

Reused exact historical transaction.rs ExpectedStore implementation from fork 5f8069f9b1e617e18cbf4624d8c58b5abb0ec8ac; task asj documents earlier implementation. Port preserves newer analyze_config_plan_with_compiled optimization; no duplicate compilation introduced. ExpectedStore captures compact serde_json bytes and generation under caller read lock; compares before spawn_blocking and under publication write lock. Existing commit_transaction_boxed_in_history_dir delegates to checked internal implementation with None for legacy full replacement behavior; only Smart Detect batch/add and removal/exclude are migrated now. Do not equate opt-in protection with all-writer correctness. Direct-writer generation gaps caught by exact serialization of visible serializable store; map order may cause conservative conflict. Memory cost and latency unmeasured; later optimize only from fixtures. No new database, dependency, lock or daemon. No automatic retry added; explicit rejection may need caller handling.

PR #61 head b48d60536fd3ed0ac9f1f4b1b92389288e7e4aee, parent source commit 29117dececed43214004a51774774ee528fee21e, base 0c3c692ccdfecd57941c09895a49e2955e0d82de. Two source paths only, +279/-4. Transaction tests ported: #57 two-candidate fixture now expects explicit conflict preserving memory/disk/Core; earlier nested map and unversioned direct writer/ABA tests. CI 47358048035 running; not yet compiled/tested locally. Need deterministic post-compile conflict fixture, Full/Light, integration with #44/#45 and eh3. Compatibility mirror remains non-atomic and postcommit race remains; separate failure injection and design. Beads 0fvm updated, coordinate asj/eh3. No router/Core/runtime changes or merge.


## Checkpoint: persisted lost update и проверка ExpectedStore — 2026-12-04

- #57 diagnostic a2e9131a6e6863451b2bc1729ec40a59591e73ec, run 47357465368, Rust job 145125708921: actual log STALE_CANDIDATE_EVIDENCE accepted=true live_label="baseline label" live_quic="all" persisted_label="baseline label" persisted_quic="all" core_unchanged=false; 780 PASS / 1 expected FAIL. Confirms lost first edit both live and persisted and changed Core config in isolated fixture, not router. Keep diagnostic branch unmerged.
- #60 checked subscription candidate reviewed on c9d9faf74c6724bee8e1e9f10f96b702318111a7. Existing commit_lock + ExpectedStore generation and serialized bytes checked before compilation and under data write lock before publication; only subscription path migrated; unchecked paths remain. Source inspection RouterStoreData (store.rs:3914–3959) shows device_registry HashMap and conditional Full/Light fields; serde(skip) seen at 11235/11242 belongs to live state, not RouterStoreData itself. Exact serialized order may reject equivalent maps, conservative conflict; do not claim exhaustive writer/serde coverage. Snapshot serialization cost not measured. No new dependency.
- #60 test-only follow-up b7d77934463fce9e96c5e718cbc136340c35be63 on live branch after generated locale child f71b05f8df1fa8ae769bdd6f654b44a89512dbfe. Only transaction.rs blob 7da64e9c40205fa36feba86a099faedccb8b5c73; test_expected_store_detects_unversioned_mutation checks unchanged state, changed field without generation bump, restored bytes, and generation-only conflict. Readback verified; CI 47358202126 pending; no local Rust execution, no PASS claim. This new push may supersede old run 47357858220. Beads hl4252bdf-0fvm updated.
- #51 run 47353517308 all 4 jobs SUCCESS including ARM64; exact head 858a5979f745cf042b7e3ce555d1a9dc2c799b2d, no generated-only commit, earlier logs confirm 3/3 Node tests. #48 run 47352624272 4/4 SUCCESS on earlier source; #56 run 47354939688 Rust/frontend/packager SUCCESS, ARM64 still running at observation. Older workflow evidence not substitute for #47 package payload validation. #58/#59 open; do not duplicate.
- Next: qualify #60 and test fresh retry/intentional replacement and actual subscription race; then migrate partial edit callsites with explicit scope. Keep UCI mirror failure separate, eh3 blocked by consolidated base. P0 #47/#50 package identity + #53/#55 output/epoch, #58/#59 safety review; no merge/release/deployment or router/Core/upstream changes. No RAM/CPU measurement.


## Checkpoint 2026-12-04 — lost-update воспроизведён, границы исправления

- PR #57 diagnostic exact source 4f0c5935509ae970f3527ff5ca1d6ed3f951ff4f, run 47354593425, Rust job 145115643418 log: 780 PASS / 1 FAIL, target test test_stale_candidate_cannot_silently_erase_committed_edit, src/transaction.rs:1159, actual "baseline label", expected "first committed edit". Confirmed in-memory lost update; persisted and Core assertions after first panic not reached. Frontend log job 145115643693: 1711/1711 tests and both builds PASS, final guard FAIL due render.ts formatting, separate issue. Packager PASS, ARM64 skipped. Diagnostic RED remains valid and must not merge.
- Concurrent #57 head a2e9131a6e6863451b2bc1729ec40a59591e73ec added 11 lines reporting accepted, live/persisted fields and core_unchanged before assertion; inspected exact source. Run 47357465368 queued. Do not duplicate or mask RED. PR comment 7414851442 records source audit and proposed fix.
- Source audit on exact 4f0c593: transaction.rs:799 acquires commit lock after candidate built; :824–830 swaps entire store under data write lock. Smart Detect :817/:825 and :1159, CoreManager :5917/:6015, API :757–763 have detached candidates. API /api/restore :2505–2533 explicitly imports/replaces store; snapshot/reset paths require separate semantics. Textual scan of 9 source files (not complete call graph): api.rs 31 commit_and_sync occurrences including definition; core_mgr.rs 8 transaction-call occurrences, 3 data.write and 2 save calls; smart_detect.rs 2 commits; ubus_bridge.rs 8 transaction calls, 4 data.write and 4 save; snapshots.rs 4 commits. Counts may include non-production code preceding test modules, not a proof of all writers. Store generation at store.rs:11768–11772, save_locked :12164–12172 bumps on persisted bytes; core_mgr.rs:6063 memory-only bump after releasing write guard. Thus existing generation is not yet a strict CAS and blind guard/retry is not sufficient. No generic JSON merging or lock held over network awaits.
- Recommended architecture: explicit full replacement versus checked edit, capture baseline and revision under same read lock; revalidate under data write lock immediately before swap and before compatibility/IO side effects, ensure all writers invalidate revision atomically or use exact baseline comparison in a bounded initial candidate. For rejection test ensure no store/Core/compat/history writes, retry only by rebuilding a typed edit from fresh state; preserve intentional restore and rollback. Validate two independent edits, same-field conflicts, no-op, memory-only writer, disk reload, cancellation and full/light. Scope review with Beads hl4252bdf-0fvm/asj/eh3; do not claim implemented. UCI owner extraction remains blocked.
- #47 latest observed source head 81b99ae9afdc850d3b723734d3df0c2162b4cb24 run 47357317923 ShellCheck PASS, Rust/frontend in progress. Older 47354132407 frontend/packager PASS but Rust/ARM64 cancelled. #56 latest documented head 80c04acf218ce0eb02139bdb924c388417a200f3 with CI 47354939688 pending at previous checkpoint; old run 47354254145 rustfmt FAIL. No new accepted artifact. Preserve #47/#50/#51/#53/#55 combined build qualification and #52→single #56 review; no duplicate PR. No production source changes in this checkpoint, no merge/promotion/deploy/Core/upstream/router changes. Home Lab admission HOLD per prior checkpoint.


## Checkpoint: воспроизведён stale candidate lost update — 2026-12-04

- #57 diagnostic exact code 4f0c5935509ae970f3527ff5ca1d6ed3f951ff4f, run 47354593425, Rust job 145115643418: actual logs 780 PASS / 1 FAIL. test_stale_candidate_cannot_silently_erase_committed_edit failed at transaction.rs:1159, expected "first committed edit", actual "baseline label". This is a reproduced lost edit in memory, not a production-router incident. Persisted store / Core assertions after the failure were not reached. Frontend separately failed because existing dashboard/render.ts formatting drift; not related to Rust RED.
- Diagnostic-only follow-up on existing #57: a2e9131a6e6863451b2bc1729ec40a59591e73ec, transaction.rs blob 7c9adc6c6301dc0742a8094cfad74f0c7169f8e6. STALE_CANDIDATE_EVIDENCE prints second transaction accepted bool, live and persisted synthetic label/QUIC and Core equality before intentional RED assertion. Readback verified; run 47357465368 queued. No production fix yet; do not merge diagnostic branch. Beads hl4252bdf-0fvm updated.
- Minimal target architecture: existing commit_lock + data lock + generation, capture generation under same read lock as clone; verify again under write lock immediately before swap/LKG/persistence after spawn_blocking compilation. Explicit checked edits vs intentional whole-store replacements; audit every writer incl memory-only generation bump and direct changes; no new lock/DB/worker. Return conflict without changing store/Core/history; test explicit retry/rebuild, rejected stale edit and intentional restore. Keep UCI mirror errors separate. Do not blanket-enable generation checks on unclassified paths.
- Fresh CI: #48 run 47352624272 all 4 jobs SUCCESS (source run, generated-only child needs exact comparison); #51 run 47353517308 Rust/frontend/packager SUCCESS, ARM64 in progress. #56 earlier test run 47354730455 cancelled by follow-ups; use consolidated current head 564da599c87c96dcc2870be4d8e2bf481f173c47, verify actual run. #47/#50/#45 recent workflow runs 47356893401/47356908805/47356921335 failure with zero jobs returned by jobs API; no conclusion of source/test failure, inspect workflow syntax/annotations, coordinate in existing PRs rather than duplicate. #54/#56 still overlapping, prefer one only.
- P0: resolve workflow admission and package provenance, #51 ARM64, #53/#55 build contract. P1: use confirmed #57 evidence to implement minimal checked transaction on isolated production candidate only after writer/callsite inventory; #52→#56, #39/#44/#45/#48 coordinated integration. UCI extraction remains blocked. No Core/upstream/router edits, merge, deployment, or performance claim.


## Checkpoint: единый atomic writer и подтверждение локализации — 2026-12-04

- #51 exact source 858a5979f745cf042b7e3ce555d1a9dc2c799b2d, CI 47353517308, frontend job 145112022673: прочитан полный журнал; node:test 3/3 PASS, including real locale scripts, # fail 0; Generated frontend assets already match source. Frontend and ShellCheck/Packager SUCCESS; Rust in progress at observation, ARM64 not yet qualified. This proves generator/distribution fixture plus real CI no-op, not two full release builds. Beads hl4252bdf-vbl0 updated.
- #54 and #56 are duplicate sibling implementations on #52 (both edit same platform.rs writer and snapshots.rs stream_copy_executable; same atomic sibling create_new/fsync/rename/hash/size/chmod design, different helper names). #56 has extra failed-rename fixture. Prefer #56 subject to review/CI, do not integrate both; do not close or merge automatically. Beads hl4252bdf-f4dh and hl4252bdf-8u92 updated.
- #56 new commit 1848248d36abf90a1986fea55afc4635431bfc4e, only src/platform.rs blob 5ef62dfa90694b4997f60ff93a73772ef52a0c6e: test_durable_writer_callback_failure_never_publishes_partial_file. Direct generic writer fixture injects failure after partial write with absent/existing destination, checks old bytes remain visible during callback, verifies cleanup, successful write only published after callback returns. No production code change, no dependency. Read-back confirmed. CI 47354730455 in_progress; Rust test not executed locally, no PASS claim. Parent fsync remains best effort; pair binary/meta.json crash atomicity and concurrent same-target backup are separate questions.
- #57 is test-only stale candidate reproduction on #39 (head changed in parallel to 4f0c5935509ae970f3527ff5ca1d6ed3f951ff4f); do not claim lost update reproduced until actual Rust result. #47 latest parallel head a411a83e6fb1cd7037729cc8ce23c02e14049f50. #50/#53/#55 share build/packager area, require combined CI; #54/#56 overlap, choose one. No duplicate PR created.
- Next: P0 exact-head #47/#50 provenance and artifact verification, #51 Rust/ARM64, #53/#55 reproducibility/output isolation; P1 #52 → one of #54/#56, #57 diagnostic result before any semantics fix, #39/#44/#45/#48 consolidation with explicit merge approval. UCI extraction remains blocked. No Core/upstream/router changes, merge, release or deployment. No measured RAM/CPU win.


## Checkpoint 2026-12-04 — диагностический CI транзакций и устранение дублирования

- #47 run 47354132407: frontend SUCCESS, ShellCheck/Packager SUCCESS; Rust unit tests running, ARM64 not started at observation. Do not edit #47 during this run unless failure requires it. No accepted new package.
- #57 stale candidate regression (Beads hl4252bdf-0fvm): source test on f9beb8677bde3d6cf420e1a179366785692cd621 creates two candidates from one baseline, A changes section label, B disable_quic_mode; asserts first edit survives and checks persisted store / Core config on rejection. No production changes. Found no push/pull_request runs because qualification/product-stale-candidate-regression-20261204 mismatches push filter and its base is outside PR filter. Added exact branch trigger in existing #57, commit 4f0c5935509ae970f3527ff5ca1d6ed3f951ff4f, only ci.yml +2/-0. Run 47354593425 started. Product ARM64 predicate unchanged, so no release candidate. PR comment 7414433032 records acceptance: RED only at target assertion proves stale overwrite, fixture/build failure does not. Diagnostic branch must not merge; remove temporary trigger from any later production fix. No actual defect reproduction yet.
- #54 e0d8c4f02888c9876da8b85fe1554d25aab2bb24 and #56 93f15c2889fbbb3377dcb1df9b394ed8d7b6ee57 are overlapping siblings from #52. Both extract same platform durable writer, validate streamed bytes hash/size, set 0755 before sync, remove non-atomic fallback; #56 additionally tests rename failure with existing directory. #56 exact push run 47354254145 in progress; #54 exact head no push run observed (generated locale child possible). Recommend #56 as single candidate pending CI and final diff reconciliation; comment 7414438068 on #56. Do not merge both or discard other work prematurely. No new PR. #55 fresh release output guard is separate but overlaps #50 build.sh/#53 tests; combine review and re-run.
- P0 sequence: finish #47 and independent payload verification, #50/#51/#53/#55 consolidated CI/build contract; P1 #52→one of #54/#56, #39/#44/#45/#48 coordinated integration; #57 diagnostic result informs minimal transaction fix, uci_compat remains blocked until qualified stack. No merge, release, deployment, router or Core changes. Home Lab source admission HOLD per prior checkpoint.


## Regression fixture for stale configuration candidate — 2026-12-04

PR #57 https://github.com/Joka-kun/tachyon/pull/57; Beads hl4252bdf-0fvm; base #39 head 0c3c692ccdfecd57941c09895a49e2955e0d82de; code commit f9beb8677bde3d6cf420e1a179366785692cd621. Source transaction.rs previous blob 57aae0e85762f9a286622708afaf8fe2cba8a70b -> e99bf7563f4a8f0cf5fc702dd21faae56de43aac. GitHub diff one file +87/-0. `test_stale_candidate_cannot_silently_erase_committed_edit` reuses existing clone_store_boxed and commit_transaction_boxed_in_history_dir. Setup commits known baseline with valid TUN/FakeIP ranges and temp paths, then clones two candidates from same data lock. A changes label, B changes disable_quic_mode off -> all. The test deliberately accepts either coherent merged edit or explicit rejection preserving A and previous Core bytes; verifies memory/persisted JSON agreement. Test-only diagnostic Draft, expected possible red CI on first-label assertion; no production fix. No local Rust compiler, first workflow query returned empty, no pass or reproduction claim. Confirm exact failing assertion before selecting repair. Existing API accepts whole candidate and includes intentional full replacement semantics; do not automatically reject all historical candidates or change rollback/import behavior. Generation currently not a complete mutation revision without auditing writer paths. No new dependencies. Separate compatibility persistence errors require fault-injection follow-up. No router/Core/production changes.


## Checkpoint 2026-12-04 — строгая проверка frontend source, координация параллельных PR

- Run 47353603256 on f9863bf: frontend and ShellCheck SUCCESS, Rust/ARM64 cancelled. Concurrent #47 commit 5b66667c1c8b85e4b939904d1c198ce80bfefd0e changed CI (+14/-1) to ignore whitespace diffs and restore frontend source; run 47353874639 was in progress at review. This approach can conceal semantic changes.
- Independent temporary Git fixture actually executed: changing TypeScript string "A  B" to "A B" is accepted by git diff --ignore-space-change --quiet, but rejected by strict git diff --quiet; unchanged tree accepted. This proves the guard's limitation, not an actual change to Tachyon production strings.
- Corrected canonical #47 after checking live head: commit 6e4ccfeeb82fd31a286fe3443c9b80cb1b6f8d02, only .github/workflows/ci.yml (+1/-8), add npm exec -- prettier --check src before frontend tests/generation, remove whitespace bypass and source restore, retain fail-closed tracked/untracked checks and immutable package checkout. Read-back 5/5 static assertions passed. New run 47354132407 pending. No claim that full CI passed; no new accepted package. Next failure: repair source rather than widening allowlist; consider replacing mutating npm ci script formatter in coordinated #51 follow-up, not in overlapping PR.
- Open PR inventory: #47 provenance; #50 Full/Light assets and Cargo.lock (stacked on #47); #51 locale idempotence; #53 SOURCE_DATE_EPOCH release reproducibility; #52 backup binary integrity; #48 MASQUE parser extraction; #39/#44/#45 architecture, #43 local UI reference, #42 docs. All these branches have parallel work: compare exact heads before writes; avoid duplicate PRs and reconcile CI overlap. #53 fixes release workflow only; apply consistent epoch to qualification only after combined review.
- UCI/transaction: existing Beads hl4252bdf-eh3 and hl4252bdf-0fvm already cover ownership and stale candidate/fault injection, do not duplicate. Baseline transaction.rs blob 57aae0e85762f9a286622708afaf8fe2cba8a70b: lock acquired at 799 after caller builds candidate; store.rs generation APIs at 11830–11834 and bumps 12208/12230. Confirmed source locations, not runtime reproduction. Keep UCI extraction blocked by consolidated qualified base. Universal update card code at initController.ts 2434–2437 has hardcoded two IDs; preserve DOM ownership and test absent/duplicate/foreign-parent cases before generalizing, no model-specific backend deployment.
- P0: verify #47 exact CI and bytes, coordinate #50/#51/#53, then combined #39/#44/#45 qualification. No merge, promotion, release, Core/upstream changes or router writes. Home Lab source admission HOLD remains per prior checkpoint.


## Checkpoint: сквозная проверка локализации и CI drift — 2026-12-04

- PR #51: параллельный commit 1e49080686bb24a1a1d888452bee1e0337f13b23 добавил copyLocaleIfChanged и тест зеркалирования. Новый commit 858a5979f745cf042b7e3ce555d1a9dc2c799b2d расширяет существующий Node test: реальный generate-pot.js / generate-po.js / distribute-locales.js на изолированном fixture calls.json; старые header dates и фиксированные mtime, затем повторная генерация, equality четырёх файлов, новый перевод, ENOENT negative cases. Не запускает extract-calls/Babel и не утверждает полный end-to-end UI build. GitHub read-back blob 52c79b690e024cbe369938a1d01803a547d7610b подтверждён. CI 47353517308 pending при проверке; новый тест локально не исполнялся. Предыдущий run 47353042421 frontend/shellcheck PASS, не покрывает новый тест. Beads hl4252bdf-vbl0.
- PR #47 run 47352929806: frontend job 145110002997 failure именно в Commit generated frontend assets, после успешного frontend test/build. Лог: Unexpected changes outside the generated frontend commit: M fe-app-tachyon/src/tachyon/tabs/dashboard/render.ts. npm run ci вызывает prettier --write; не ослаблять fail-closed guard. Рекомендация: отдельно коммитить форматирование и проверить переход CI на prettier --check. Параллельный новый HEAD f9863bf59ab208be86eb7689af210cd605fff397: fix(frontend): нормализовать форматирование TorrServer dashboard slot; проверка нового CI обязательна. Beads hl4252bdf-bgp обновлён.
- Параллельная работа #50 (full/light packaging, Cargo.lock), #48 (MASQUE), #52 (backup binary integrity) продолжается. Не дублировать и не начинать пересекающиеся извлечения. #39/#44/#45 historical 4/4 green, сейчас draft; combined CI и новая package evidence обязательны. Старые CI #51/#47 отменены новыми commits.
- P0: завершить #47/#50 и проверить bytes/lineage артефактов, #51 exact-head test/CI. P1: review #48/#52, согласованная интеграция #39/#44/#45 и combined CI. P2: uci_compat после gate. No merge, promotion, deployment; Core, upstream и роутер не изменялись. Новых зависимостей нет.


## 2026-12-04 — JSON/UCI compatibility ownership, CI failure analysis

Source baseline qualification/product-upstream-20261204. ubus_bridge.rs (blob 8fae52c7af83f43adfc7d92be3a7e309128ffd1f, 23542 lines) has 33 textual json_sections_store references and 25 persist_json_sections references (counts include definitions/comments). Lines 123–231: OnceLock RwLock cache, legacy UCI import/mtime refresh, JSON and UCI persistence. Lines 348–380: Smart Detect helpers; smart_detect.rs lines 825–834 and 1158–1172 commit before compatibility sync before Core reload. Lines 15873–16042: UCI import/transaction/reload; 18427–18434: store-to-compat sync + section cache. API, main and core_mgr also use compatibility facade; keep existing API paths. Move existing state once, do not add another cache or global lock. Keep Telegram mapping and transport behavior; do not combine persistence behavior changes with extraction. file_mtime_ns in store uses saturating conversion, bridge uses as u64; do not silently change semantics during extraction. transaction.rs 799–865 takes commit_lock after caller candidate creation, then swaps under data lock and persists/rolls back; possible stale-candidate race remains a hypothesis, requires disjoint-writer fixture. persist_json_sections ignores I/O errors; fault-injection test needed separately. Acceptance: full/light CI, roundtrip JSON/UCI, no-op writes, import fallback, Entware, feature gates, existing transaction order. Beads hl4252bdf-eh3.

CI #47 run 47352929806 frontend job 145110002997: 1711/1711 tests, full/light builds succeeded; guard blocked modified dashboard/render.ts. Source showed misindented comments at TorrServer slot and Widget 6. Corrected only these two lines in f9863bf59ab208be86eb7689af210cd605fff397; new run 47353603256 pending. Do not allow arbitrary source changes in generated commit. Independently executed 6 temporary Git fixtures, all passed: timestamp-only no-op, semantic locale + direct child, tracked drift rejected, untracked drift rejected, second descendant rejected, exact event accepted. These are shell/Git checks, not Rust/frontend CI. ARM64 independently verifying allowed changed paths is an additional review gate; lineage alone is not proof of content. No production changes.


## Transaction candidate freshness / independent locale test — 2026-12-04

Source baseline #39: transaction.rs blob `57aae0e85762f9a286622708afaf8fe2cba8a70b` lines 799,824–856: global commit mutex serializes compilation and publication, but candidate originates before lock. smart_detect.rs blob `879e14a92b74a4308ce3ef1b59cf0f6d2904ba46` lines 819,825,1110,1159; api.rs blob `884d5c4948ec9ffff3c9ec648f158e4c1a8cad78` line 761; store.rs blob `4c34e4e62997f2b123c6795fb2ae6c934ef93d1b` lines 11768–11774,12146,12168. core_mgr.rs lines 6015–6063: subscription checks original request in memory-only branch, bumps generation after dropping write guard. Source-backed risk: stale full replacement and generation gap. No claim of observed data loss. Existing commit/LKG/serde/std/Tokio enough; consider mutation under existing serialization or checked optimistic commit after accounting for all writers. Deterministic two-candidate fixture before fix, check both disk files and history, no side effects on rejected candidate. Separate fault-injection for compatibility JSON/UCI ignored write results. Beads 0fvm P1 created; coordinate asj and eh3. No Rust test run: cargo/rustc unavailable in local isolated environment.

Independent Node test of #51 exact blobs `bd84c598ab08394b49feb34116d7ff0b7ee7d7e6` and `f4340a8e767cf1e0cbd6e2fcbf16f283da06e2ab`; verified git hash-object; Node v22.16.0 `node --test locales-utils.node-check.js` TAP: tests 1 pass 1 fail 0. Real test (not full frontend CI): preserve bytes/mtime on date-only regeneration, retain changes in message body and translations, reject read error. No new dependencies. PR #51 still Draft; no source writes or merge.


## PR #51 — идемпотентность локализации — 2026-12-04

Code SHA e0934b322cae8a1c6066866c717e6bbb4aa7f636, [Draft PR #51](https://github.com/Joka-kun/tachyon/pull/51), Beads hl4252bdf-vbl0. Source: generate-pot.js/generate-po.js used current time on every write; four PO/POT timestamp-only changes caused [skip ci] commits. Shared writeLocaleIfChanged masks exactly POT-Creation-Date/PO-Revision-Date in first header block and preserves original bytes and mtime when otherwise identical; real changes persist, non-ENOENT errors propagate, POT error now exits nonzero. Built-in Node test excluded from Vitest discovery via locales-utils.node-check.js, no new dependencies. Node 22.16.0 independently passed exact helper/test Git blobs (bd84c598ab08394b49feb34116d7ff0b7ee7d7e6 / f4340a8e767cf1e0cbd6e2fcbf16f283da06e2ab), 1/1 test. CI 47352749811 still running; verify actual generator idempotence and combined qualification. #47 already has parallel immutable frontend SHA handoff; avoid duplicate PR. No router/Core/upstream changes, no merge.


## Checkpoint 2026-12-04 — строгая цепочка source → frontend → package

- CI #44 run 47348826446 и #45 run 47348663102: все четыре jobs SUCCESS, проверено через Actions jobs API. Старые ARM64 receipts не считать доказательством payload identity до переноса #47. #39 ранее 4/4 SUCCESS. #46 closed, #41 superseded.
- PR #47: после коммита 4c5e377e3ad0997e3a6b0aa1baccc57d21a8831f CI создал e0af432c17c5bd322cf170c686ad003c14c00548, compare показывает четыре locale files и неизменный workflow blob. Run 47352267611: frontend/shellcheck SUCCESS, Rust in progress на момент аудита. Новый коммит supersedes этот run для acceptance.
- Source review: fe-app-tachyon/package.json npm ci script generates RPC contract, formats TS, lints/tests/builds; build:light output ignored by root .gitignore. Старый frontend workflow stage-ит 4 locale files + LuCI view directory, но не проверяет остаточный tracked/untracked drift. Timestamp-only locale changes порождали лишние bot commits.
- Реализовано в PR #47, commit f4a228e1f210cca720e540e75644af1190eb4be9: timestamp-only locale normalization перед artifact capture; fail closed on unstaged tracked or nonignored untracked changes после allowlisted staging; ARM64 fetch-depth 2 and lineage check (exact tested event SHA or direct single child); build-info adds tested_source_commit. Сохранены full-only build, exact frontend SHA, byte equality APK/IPK/target and package SHA. Новых зависимостей нет.
- Независимая локальная проверка на временных Git fixtures: 5/5 PASS (timestamp-only no-op, semantic locale change + child, tracked source drift rejected, unexpected untracked file rejected, second descendant rejected). Это проверка shell/Git semantics, не полный проектный CI. Read-back source assertions 6/6 PASS. Новый Actions run 47352929806 pending; полный artifact validation HOLD.
- P0 next: finish #47 exact-head CI and inspect final artifact bytes, source lineage and package metadata. Then port proven CI to current architecture branches before qualification/promotion. Do not start overlapping UCI/UI refactors until consolidated base. Continue source-only review of UCI cache ownership and universal cards. No router/Core/runtime writes, merge or deployment; local Home Lab source admission HOLD unchanged.


## Source-backed review: MASQUE module boundary — 2026-12-04 14:26 UTC

### Baseline and extraction

- Baseline is PR #39 branch `qualification/product-upstream-portable-atomic-20261204`, commit `0c3c692ccdfecd57941c09895a49e2955e0d82de`.
- Baseline `src/config_gen.rs` blob: `29d9daa5f52ac5059d503bce2e1d9c37eb755bfe`, 38,759 lines.
- A contiguous 516-line MASQUE implementation block, from `normalize_masque_key_b64` through `build_masque_config_entry_outbound`, was moved to `src/config_gen/masque.rs`.
- The parent `config_gen.rs` remains the compiler/URI orchestration module and retains `parse_proxy_uri`, source compilation and all existing call sites. After extraction it is 38,252 lines; the child module is 522 lines including its module header/imports.
- The child module depends only on existing `serde_json`, Base64, the parent `OutboundSource` type and parent `split_host_port` helper. No crate dependency, public API, protocol JSON contract or Core behavior was changed.
- Six narrow helpers are visible to the parent via `pub(super)`. The two key-validation helpers used directly by the existing unit tests are imported only under `cfg(test)`. Existing MASQUE regression tests remain in the parent test module and were not rewritten.
- Exact PR diff is two code-bearing source paths (`src/config_gen.rs` and `src/config_gen/masque.rs`, +530/-515) plus four generated PO/POT files. Their only changes are `POT-Creation-Date` and `PO-Revision-Date` header timestamps (13:30 to 14:19 UTC); message/catalog content is unchanged. Source-bearing commit is `eba8aee7bf6af98f790f90b64cf2e35970d2cde0`; generated-only follow-up is `474badac6ce8da9f2d997a36170398a32a27931a`.

### CI evidence and correction

- First run `47352239237` failed at `cargo fmt --all --check`; the only reported diff wrapped the signature of `convert_usque_config_to_masque_outbound`. Frontend/Locale and ShellCheck/Packager jobs passed; Rust Clippy/tests and target checks were skipped, and ARM64 was skipped by dependency.
- Corrected only the rustfmt line wrapping in commit `eba8aee7bf6af98f790f90b64cf2e35970d2cde0`.
- Rerun `47352624272` is in progress at this checkpoint. Rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit, MIPS32 and musl target checks have passed. ARMv6/ARMv7 release package build is still running; qualified ARM64 has not yet started. Do not mark the PR ready until all four workflow jobs complete successfully.
- Keep PR #48 Draft until exact-head CI and a final diff review pass.

### Architectural judgment

This is a responsibility boundary, not a performance optimization. The extracted code has one coherent concern: MASQUE key normalization, DER TLV/EC validation, CIDR checks and JSON-to-outbound conversion. Keeping it as a private child module avoids a new generic parser abstraction or public surface. Next, inspect the remaining protocol parser groups and their call graph before selecting any further split; file size alone is not sufficient justification.

### Preliminary WDTT boundary audit

Do not treat the current WDTT parser block as a standalone contiguous extraction. `WdttParams` and `WdttUriOverrides` are consumed by `parse_wdtt_uri` and also by later source-compilation/config-building paths (`build_source_outbounds` / `compile_core_config`). `build_wdtt_outbound_value` and `apply_wdtt_uri_overrides` also have external callers. Conversely, `decode_b64_flex`, `parse_json_u16`, `strip_ipv6_brackets`, `url_decode` and `url_decode_percent` have callers in other protocol families and must not be copied into a WDTT module. If WDTT becomes the next target, move the WDTT-specific structs/builders/overrides together, keep shared helpers in their existing owner, and add tests for both URI parsing and source-generated outbounds. This is a future candidate only; do not begin it while #48 CI is unresolved.

No benchmark, router runtime test or Core test was performed in this checkpoint. Tachyon Core, router configuration, DNS, WireGuard, firewall and routing were not changed.


## JSON/UCI ownership and extraction review — 2026-12-04

Source baseline: PR #39 head 0c3c692ccdfecd57941c09895a49e2955e0d82de. `ubus_bridge.rs` 8fae52c7af83f43adfc7d92be3a7e309128ffd1f lines 31–33 owns PURE_UCI_LOCK, JSON_SECTIONS_STORE, LAST_UCI_MTIME_NS; 123–219 cache load/mtime/persist; 221–231 snapshot; 348–382 Smart Detect sync; 384ff serialization; 6480ff runtime UI section-cache; 15873–16050 transaction/reload orchestration. `smart_detect.rs` 879e14a92b74a4308ce3ef1b59cf0f6d2904ba46 lines 825–835 and 1159–1171 commit, sync, then reload. `transaction.rs` 57aae0e85762f9a286622708afaf8fe2cba8a70b lines 790–920 acquires commit lock, plans/compiles in spawn_blocking, swaps store, saves and rolls back on Core config write error; live observation after commit. Preserve that boundary. Existing Beads eh3 already specifies extraction; no duplicate implementation.

Separation: compatibility adapter owns exactly one existing JSON map and mtime marker, path detection, read/serialize/persist and targeted edits. Bridge retains transport/mutation serialization/rollback orchestration, runtime section-cache remains derived UI materialization, transaction remains authoritative for commit. Existing facade re-exports must compile Full/Light. Do not add a database, worker, framework, second mutex or dependency. Existing `serde_json` + standard Rust sync are sufficient for behavior-preserving extraction.

Review: #44 bridge patch replaces two helper callsites (old 2998–3004 and 9887–9893); #45 moves old 3271–3912. No intersecting old-side hunks. #45 extracted body comparison: 636 removed source lines normalized for whitespace/visibility vs new module after imports; only one wrapped type alias differs. All substantive normalized lines match. This does not replace combined build/test or artifact provenance. CI jobs #39 and #45 4/4 success, #44 3/4 with ARM64 in progress. #47 packager patch binds full-edition artifact payload to target bin via cmp, validates ELF from APK, records checkout SHA; remaining check: immutable checkout source, negative fixture, artifact bytes. 

New risk hypotheses for follow-up (not behavior changes): persist_json_sections ignores both write results; UCI mtime recorded even after attempted write; test failure paths for JSON-only and legacy-only disk failures, preserve preexisting behavior in extraction and fix separately if confirmed. Transaction serializes commit, but candidate snapshots may be built before acquiring commit lock (Smart Detect and bridge); concurrent stale candidate risk requires generation/lock test rather than assertion of an existing bug. Test deterministic concurrent edits to disjoint fields, verify no lost update and coherent persisted store/core config. No runtime experimentation on router.


## Checkpoint 2026-12-04 — fork delta и immutable ARM64 source

- Cross-repo compare `2.0...Dushnilin:main`: identical, SHA `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`. Qualification `qualification/product-upstream-20261204`: ahead 90/behind 0, 12 files; product: ahead 79/behind 143 (diverged). Не продвигать старый product автоматически.
- Inventory of 12 files (base qualification, not stacked PRs): CI (1); generated locale/LuCI files (5); dashboard TorrServer render + test (2); update controller (1); OpenWrt packager (1); package + service state tests (2). Keep separate categories; avoid rewriting generated artifacts manually. Preserve service state, opt-in v1 migration and architecture metadata; assess upstream adoption. Generalize local cards only after API/UI contract fixtures; keep router-specific imports out of runtime.
- P0 PR #47: source review found ARM64 checkout followed mutable branch HEAD despite earlier Rust/frontend/shellcheck jobs. Extended existing PR (no duplicate) in commit `4c5e377e3ad0997e3a6b0aa1baccc57d21a8831f`: frontend exports exact post-generation commit SHA; ARM64 checks out that SHA, validates 40-hex and identity, frontend checks event SHA before generation commit. Retained full edition, APK/IPK payload byte equality and exact artifact naming. Diff one file +16/-5; 7 static source assertions PASS; push CI `47352267611` pending. This does not yet certify artifact or deployment. Review generated commit allowlist and independent payload validation before release.
- PR #45 run `47348663102`: all 4 jobs SUCCESS; #44 `47348826446`: 3 jobs SUCCESS, ARM64 in progress. #46 closed unmerged because prerequisite #44/#45 not integrated; don't resurrect unchanged. #41 superseded by #45. Previous ARM64 artifact receipts need requalification with #47 because binary metadata binding was incorrect; green CI alone is insufficient.
- Next: qualify #47 and independently inspect package metadata/payload SHA, integrate corrected qualification workflow into architecture stack before product promotion. Preserve prior source admission HOLD. No merge, Core change, router writes, release or deployment.


## Architecture reassessment: build vs adopt — 2026-12-04

### Evidence
- `Cargo.toml` blob `a05f8b0b9da882dc652159ed5a9cee0a329af37f`: nine direct Rust dependencies, Full default + eleven feature flags; release opt-level=z, LTO, strip. `src/main.rs` blob `8f2624472c2234384151d8d73adeb8ab7ef70d9b`: feature-gated modules, CLI forwarded to local daemon via HTTP/JSON-RPC `/ubus`, local token; no separate services needed for interface consolidation by default.
- `src/sync_primitives.rs` blob `7c1c1d7660e45295dc2340f7ca57da675c286837`: native u64 atomics or Mutex fallback, load/store/fetch_add, existing single-threaded wraparound test. `src/platform.rs` blob `cf57f6f2514f76c179a7b32cbe1b6f0e4708af25`: OpenWrt/Entware detection, paths, nftables/iptables selection; reuse this boundary, avoid NC-1012-specific platform logic.

### Alternatives and decision (provisional)
A: upstream-oriented single binary, minimal patches, existing Full/Light and platform adapters; preferred pending qualification. B: use mature libraries only for demonstrably costly/problematic custom primitives; `portable-atomic` supports targets with CAS (https://docs.rs/portable-atomic/latest/portable_atomic/), Rust std documents lack of AtomicU64 on 32-bit MIPS (https://doc.rust-lang.org/std/sync/atomic/index.html). Current 3-operation wrapper is small; adoption not yet justified, compare concurrency semantics, cross-target builds, binary footprint and lock contention first. C: native OpenWrt service lifecycle via existing procd/ubus (https://github.com/openwrt/procd); compare current watchdog with procd supervision before removal: network health, LKG and rollback are distinct from process supervision. Keep Entware compatibility; do not make new mandatory FFI/runtime dependencies or move traffic/DNS outside Tachyon Core. No custom microservices, no second routing engine. Evaluate existing UI/update mechanisms before copying local #43 assets into production.

### Verification
Inspect committed source/diffs, package contents, actual dependency graph (`cargo tree --locked -e features`), compile all feature/target combinations supported by CI, compare configuration/API contracts and reproducible install/upgrade/rollback fixtures, measure RSS/PSS/CPU, binary/package size and independent component updates. Current inspection is partial; no benchmark or runtime test executed here. Do not equate module extraction with measurable performance gain.


**Обновлено:** 2026-12-04 14:27 UTC — latest package-provenance checkpoint

## 1. Общий подход

-   Не удалять `.clone()` механически.
-   Для каждой функции определить фактический read-set, helper
    dependencies, fallback paths и временную семантику.
-   Выбирать narrow immutable snapshot, borrowed read guard для
    синхронной короткой операции или сериализацию/DTO под lock.
-   Сравнивать старый/новый результат на одинаковых fixtures.
-   Не заявлять численное ускорение без benchmark.

## 2. Locking rules

-   Не удерживать Tokio RwLock guard через `await`.
-   Store и live locks брать последовательно, если одновременное
    удержание не доказано необходимым.
-   Borrowed guard может уменьшить копирование, но увеличить время
    блокировки writer, если под ним выполняется тяжёлая синхронная
    обработка.
-   Всегда проверять fallback/helper calls внутри guard.
-   Если helper может строить большие структуры, измерить lock duration
    или вынести вычисление на detached narrow input.

## 3. Текущий PR #680 --- Ubus leak check

Upstream base: `c0d973c241e6af00df0004d8241825c6b8c1558b`\
Fork branch: `codex/ubus-leakcheck-narrow-snapshot`\
Latest head: `07fc7e76cc607c1485a7253d7865563aef38b4ea`\
PR: `https://github.com/Dushnilin/tachyon/pull/680`

### Что изменено

-   `LeakCheckSettingsSnapshot` содержит только `fakeip_inet4_range`,
    `fakeip_enabled`, `lang`, `dns_type`, первый `dns_server`.
-   Полный `LiveTelemetry` clone заменён чтением `core_running`.
-   Full DNS `addresses` clone заменён чтением первого элемента.
-   `base_report` object перемещается в итоговую Map, без deep clone.
-   `resolve_clash_group_for_target` вызывается один раз с текущим Clash
    map или `None`; helper и source compilation не переписывались.
-   Добавлен тест Main route store-leaf fallback через `proxy_links`.

### CI

-   `47291532350`: failed Clippy `too_many_arguments`; fixed.
-   `47292130000`: failed rustfmt in fallback test; fixed.
-   `47292283322`: failed Clippy `field_reassign_with_default`; fixed.
-   `47292743849`: formatting PASS, Clippy PASS, Frontend/Locale PASS,
    ShellCheck/Packager PASS; Rust unit tests in progress at last check.
    Pure-Rust audit, musl/MIPS, ARMv6/ARMv7 package build pending.

### Риски и временная семантика

-   `resolve_clash_group_for_target` может при rare store-leaf fallback
    вызывать `collect_store_section_leaf_tags` →
    `config_gen::build_all_source_outbounds`. Теперь этот синхронный
    fallback выполняется под store read guard. Это потенциально
    увеличивает writer lock hold time; проверить по review и при
    необходимости выделить отдельную оптимизацию.
-   Store/settings теперь читаются после WAN/DNS/Clash probes, а не до
    них. Для одинаковых входных значений итоговый JSON остаётся тем же,
    но время выборки state смещено. Это явно описано в PR.
-   Benchmark не проводился.

## 4. Следующие оптимизации

### CLI DNS benchmark / fuzzer dispatch --- `hl4252bdf-htx`

`execute_pure_rust_tachyon_cli` клонирует полный `RouterStoreData` и
`LiveTelemetry` до вызова `execute_cli_part_dns_fuzzer_boxed`. Этот
handler получает только method/rest/state/core и не принимает snapshots.
Match arms для DNS benchmark, DNS speed test, fuzzer, desync scoreboard,
speedtest, MTU auto scan и client ticket не пересекаются с
early/components handlers. Перенос dispatch перед clone должен устранить
лишние snapshots для этих команд. До реализации добавить tests на
representative command routing.

### Core telemetry metadata snapshot --- `hl4252bdf-7lr`

`build_pure_rust_core_telemetry` клонирует полный `RouterStoreData`
перед девятью параллельными Core telemetry запросами.

Tag display/failover consumers используют ограниченные метаданные: -
sections: id, label, enabled, outbound_source_refs, balancer_refs; -
balancers: id, name, enabled, type, mode и pool counts; - sources: id,
name, source_type, custom_json; - servers: id, label при feature
`server-inbounds`.

Feature `adguard-hosts` также получает полный store для ingestion. В PR
#675 (`hl4252bdf-wiv`) есть private `InlineRulesInputSnapshot` и
`_with_inputs` helpers. Задача `hl4252bdf-7lr` зависит от #675: после
его интеграции сделать narrow `TelemetryDisplaySnapshot` и crate-local
ingestion API. Сохранять tag resolution, failover ordering и telemetry
payload.

## 5. OpenSpec / Beads

-   Beads `hl4252bdf-kua` сопровождает PR #680.
-   OpenSpec change `ubus-leak-check-narrow-snapshot` валиден
    (`spec_validate` PASS).
-   Beads `hl4252bdf-htx` --- следующий CLI dispatch optimization.
-   Beads `hl4252bdf-7lr` --- telemetry metadata snapshot, dependency на
    `hl4252bdf-wiv`.
-   При каждом продолжении обновлять task notes, OpenSpec tasks,
    PROJECT_STATUS и ROADMAP.

## 6. Home Lab source admission

-   Home Lab project `VPN`: `p-cb0339c829a50019eb33`.
-   `source_index_status` freshness `HOLD_INVALID_INDEX_RECEIPT`.
-   `git_audit` сообщает `CANDIDATE_ROOT_REVIEW_REQUIRED`; локальное
    дерево имеет tracked/untracked изменения и не является чистым
    допущенным checkout Tachyon.
-   Не выполнять локальные source writes/index refresh через этот root
    до review/admission.
-   Текущий Tachyon PR создавался в GitHub fork branch, отдельно от
    локального source root.

## 7. Runtime safety

-   PR/исходники не дают разрешения на установку на роутер.
-   Не менять текущий Tachyon/Tachyon Core runtime.
-   Никаких альтернативных ядер.
-   Никаких DNS, WireGuard, маршрутизации, production config writes или
    service restarts в рамках optimization-only прохода.

## 8. Task sequencing

-   `hl4252bdf-htx` (DNS benchmark/fuzzer dispatch) is blocked by
    `hl4252bdf-kua` (PR #680) because both touch `src/ubus_bridge.rs`.
    Finish CI/review for #680 before implementing #681.
-   `hl4252bdf-7lr` (Core telemetry metadata snapshot) is blocked by
    `hl4252bdf-wiv` / PR #675 because it should reuse the AdGuard narrow
    input snapshot API after integration.

## 9. CI checkpoint --- 2026-12-04 07:59 UTC

PR #680 run `47292743849`: formatting, Clippy, unit tests, service-probe
prerequisites, Pure-Rust audit, MIPS32 compatibility, musl
cross-compilation, Frontend/Locale and ShellCheck/Packager all PASS.
ARMv6/ARMv7 release package build is the only remaining active job.


## 10. PR #681 — финальная проверка после удаления root-документов

- PR: https://github.com/Dushnilin/tachyon/pull/681
- HEAD: `de2de59a6f25eea79ef7110a42215f0dbde8ed50`.
- Final diff: `src/config_gen.rs`, `src/geo.rs`, `src/main.rs`, `src/store.rs`.
- `ARCHITECTURE.md` и `ROADMAP.md` удалены из PR по запросу пользователя; root docs в репозитории не создаются. Проектные документы хранятся отдельно в `/VPN/Tachyon/`.
- CI run `47300497805` — SUCCESS: formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit, MIPS32, musl, ARMv6/ARMv7, Frontend/Locale, ShellCheck/Packager.
- Review threads отсутствуют; PR переведён в Ready for review. Не слит.
- Upstream main `2a4e07610d7a6a27d358c7d1fbb3a45c4748110a`; PR ahead 17 / behind 6; GitHub mergeable=true.

## 11. Source audit — `PortableAtomicU64` neutral module

Источник аудита: GitHub fork branch `codex/modular-architecture-geo-boundary`, HEAD `de2de59a6f25eea79ef7110a42215f0dbde8ed50`. Это read-only анализ; код для следующей задачи ещё не изменялся.

### Подтверждённые места

- `src/store.rs` lines 32–94: `FallbackAtomicU64`, `PortableAtomicU64`, `new/load/store/fetch_add`.
- `src/store.rs` lines 11806–11828: `AppState` хранит несколько `PortableAtomicU64`; методы используют `Ordering::Acquire/Release/AcqRel`. `store.rs` также использует `Ordering` для `AtomicBool`, поэтому импорт `Ordering` нужно сохранить после extraction.
- `src/store.rs` lines 13220–13235: `test_portable_and_fallback_atomic_u64`, который сейчас тестирует wrapper и private fallback; перенести его в tests нового модуля, чтобы не расширять видимость fallback-типа.
- `src/platform.rs` lines 694–703: единственное использование в platform — `DURABLE_TMP_SEQ` для durable temp-file name; `Ordering::Relaxed` уже импортирован и должен остаться.
- `.github/workflows/ci.yml` lines 80–85: MIPS32 guard сейчас разрешает прямой `std::sync::atomic::AtomicU64` только внутри `src/store.rs`. После extraction изменить исключение на `src/sync_primitives.rs` и обновить diagnostic message.

### Совместимость callers

Остальные consumers могут оставить старый путь без массовой миграции: `tg_bot.rs`, `fuzzer.rs`, `switch_history.rs`, `crypto_gen.rs`, `tg_bot/transport.rs`, `tg_bot/tests.rs`. `store.rs` должен добавить `pub use crate::sync_primitives::PortableAtomicU64;`. Только `platform.rs` переключается напрямую на `crate::sync_primitives::PortableAtomicU64`.

### Целевой узкий diff

- Добавить `src/sync_primitives.rs` с точной текущей реализацией и unit tests.
- Добавить `mod sync_primitives;` в `src/main.rs`.
- Удалить локальные определения из `store.rs`, оставить compatibility re-export и существующий `Ordering` import для `AtomicBool`.
- Перевести `platform.rs` на neutral module.
- Обновить MIPS32 guard в `.github/workflows/ci.yml`, разрешая прямой 64-bit atomic только в новом модуле.
- Проверить full/light, Clippy, unit tests, MIPS32, musl и ARMv6/ARMv7. Никаких новых dependencies/unsafe.

Beads: `hl4252bdf-yfv`; OpenSpec: `portable-atomic-neutral-module`. Задача зависит от `hl4252bdf-6eu`; не создавать повторный geo diff и не выполнять локальные source writes до снятия Home Lab admission HOLD.

## 12. CI / PR checkpoint — 2026-12-04

- PR #680: CI `47292743849` SUCCESS; `src/ubus_bridge.rs`; open/Ready for review, not merged, mergeable=true.
- PR #675: CI `47285339947` SUCCESS; `src/adguard_hosts.rs`; open/Ready for review, not merged, mergeable=true.
- PR #678: CI `47284764152` SUCCESS; `src/smart_detect.rs`; open/Ready for review, not merged, mergeable=true.
- Эти три ветки требуют повторной CI qualification на актуальном `main` перед merge; автоматическое слияние не выполнялось.



## 13. `PortableAtomicU64` — implementation staged, CI pending

- Branch: `codex/portable-atomic-neutral-module`.
- Base #681 HEAD: `de2de59a6f25eea79ef7110a42215f0dbde8ed50`.
- Current HEAD: `f22466489e1c910a2a8f52dab0daf596f9242644`; 5 sequential commits.
- Changed files: `.github/workflows/ci.yml`, `src/main.rs`, `src/platform.rs`, `src/store.rs`, new `src/sync_primitives.rs`; compare reports +99/-84.

### Implemented on branch

- Moved the existing wrapper and private `FallbackAtomicU64` unchanged to `sync_primitives.rs`.
- Moved `test_portable_and_fallback_atomic_u64` into the new module's test module.
- Added `mod sync_primitives;`.
- Added `pub use crate::sync_primitives::PortableAtomicU64;` in store; all existing store-path callers remain compatible.
- Changed the two platform references to `crate::sync_primitives::PortableAtomicU64`; `Ordering::Relaxed` remains unchanged.
- Updated the MIPS32 grep exception and diagnostic text to allow direct `AtomicU64` only in `src/sync_primitives.rs`.

### Static verification

- Full `store.rs` scan: zero direct `AtomicU64`, zero `FallbackAtomicU64`, zero old fallback test; compatibility re-export present; `Ordering` import retained for `AtomicBool`.
- `platform.rs`: zero `crate::store::PortableAtomicU64` references, two neutral-module references.
- `main.rs`: exactly one `mod sync_primitives;` declaration.
- CI: old `src/store.rs` exception absent; new `src/sync_primitives.rs` exception and message present.
- Rust compiler is not available in the working container; no rustfmt, cargo, or unit tests were run. GitHub Actions has no run for this branch because no PR has been opened.

Do not mark the task complete yet. Wait for `hl4252bdf-6eu` / PR #681 to be integrated, then verify the branch against current upstream `main`, run full/light CI and open the focused PR. Do not merge without approval.


## 14. Smart Detect / UCI compatibility — source-backed design audit

Источник: GitHub fork branch `codex/modular-architecture-geo-boundary`, HEAD `de2de59a6f25eea79ef7110a42215f0dbde8ed50`. Только чтение; source files не изменялись.

### Подтверждённая связь

- `src/smart_detect.rs` импортирует `crate::ubus_bridge` и использует его только в трёх местах: batch `sync_section_user_domains_to_json` (около строки 827), single/removal path того же helper (около 1161), `sync_smart_detect_exclude_to_json` (около 1169).
- В `src/ubus_bridge.rs` нет вызовов или импортов `smart_detect`; зависимость однонаправленная.
- Поэтому цель — убрать transport adapter из Smart Detect и оставить ему application/compatibility port.

### Реальный владелец состояния

`ubus_bridge.rs` сейчас содержит:
- `JSON_SECTIONS_STORE: OnceLock<RwLock<Map<String, Value>>>` и `LAST_UCI_MTIME_NS` — строки 32–33;
- `file_mtime_ns` — строка 75; используется также для статической revision `main.js` около 1055–1063;
- `json_sections_path` — строка 111, с поддержкой `TACHYON_DATA_DIR`;
- `json_sections_store` — строка 123; инициализирует JSON cache, legacy `/etc/config/tachyon` и backup fallback;
- `persist_json_sections` — строка 201; использует `write_json_if_changed` и `write_file_if_changed`, обновляет UCI mtime;
- `get_json_sections_snapshot` / `set_json_sections_snapshot` — строки 221–231;
- Smart Detect sync helpers — строки 346–382;
- `serialize_json_sections_to_uci` — строка 384.

Внутри `ubus_bridge` найдено 33 упоминания `json_sections_store` и 25 `persist_json_sections`; поэтому перенос cache/persistence должен сохранить прежние имена через re-export, а не переписывать все UCI handlers. `PURE_UCI_LOCK` используется UCI CLI и остаётся в `ubus_bridge`.

### Целевая граница

Новый `src/uci_compat.rs` становится единственным владельцем `JSON_SECTIONS_STORE`, `LAST_UCI_MTIME_NS`, JSON/UCI path/load/persist/serialize helpers и Smart Detect sync helpers. Он может зависеть от `store`, `platform` и `crypto_gen`, но не должен импортировать `ubus_bridge`.

`ubus_bridge.rs` делает compatibility re-export прежних путей (`get_json_sections_snapshot`, `set_json_sections_snapshot`, `sync_section_user_domains_to_json`, `sync_smart_detect_exclude_to_json` и crate-private helpers для внутренних UCI handlers). `file_mtime_ns` тоже re-export, поскольку используется для static resource revision. `sync_telegram_section_to_json` пока остаётся в `ubus_bridge`, используя общий cache через adapter API.

`smart_detect.rs` импортирует `crate::uci_compat` напрямую. В `main.rs` добавляется один модуль `uci_compat`; модуль unconditional, так как JSON/UCI cache используется и без Smart Detect, а сами Smart Detect functions feature-gated.

### Поведение, которое нельзя менять

- Сохранить `TACHYON_DATA_DIR` override, initial JSON read, legacy UCI import/backup fallback и mtime detection.
- Сохранить единственный static cache/lock; не создавать второй cache или независимый writer.
- Сохранить `write_json_if_changed` / `write_file_if_changed` и no-op write suppression.
- `user_domains`: пустой список удаляет поле; непустой записывает JSON array; linked condition обновляется только при наличии обоих linked id и domains.
- `smart_detect_exclude`: сохраняется JSON array строк; identical value не вызывает persist.
- Сохранить Smart Detect порядок: `commit_transaction_with_source` → compatibility JSON/UCI sync → `core.apply_or_reload`.
- Не менять sync lock на async и не переносить file I/O из lock в рамках этого extraction.

### Тестовый план

Выделить pure map helpers, чтобы тестировать без глобального `OnceLock` и реального filesystem:
- section `user_domains` insertion/update/removal/no-op;
- linked condition update и отсутствие изменений при missing id/data;
- `smart_detect_exclude` string-array и no-op suppression.

Beads: `hl4252bdf-eh3`; зависимости: `hl4252bdf-6eu` и `hl4252bdf-yfv`. Реализация не начата.

## 15. Fork integration and qualification — 2026-12-04 11:19 UTC

### Branch topology

- Fork mirror `2.0` is fast-forwarded to upstream Tachyon `2a4e07610d7a6a27d358c7d1fbb3a45c4748110a` (2.0.0). It remains the clean upstream mirror.
- `integration/product-upstream-20261204` contains a true two-parent merge commit `679a964f842281887dcb17a6cb7ced9f1c695d01`: first parent upstream 2.0.0, second parent existing `product` head `20d8ddb73cae127b2b1bc0b3d2be6f2437f849d5`.
- PR #35 was recognized as merged. The broad/dirty direct-sync PRs #33 and #34 were closed as superseded.
- `qualification/product-upstream-20261204` is the validation branch. `product` has deliberately not been promoted yet.

### Product changes ported to the current upstream structure

- Retained the independent TorrServer dashboard slot and its regression test, adapting insertion to the current dashboard layout.
- Retained local TorrServer/OpenWrt update cards across native update-panel refreshes, adapting the old `allCards` hook to current `allBlocks` rendering.
- Extended the OpenWrt sysupgrade keep list with `/opt/torrserver/` and `/opt/torrserver-silo/` and added APK/IPK payload assertions. The package still does not ship TorrServer binaries/data.
- Carried the product CI candidate workflow onto the current upstream workflow.
- Generated LuCI/frontend/locale assets are rebuilt in CI. On qualification branches only, CI commits generated outputs with `[skip ci]`; pull-request and product-branch generated-file checks remain strict.

### Qualification checkpoint

- CI run `47323314083` (run 176): ShellCheck/package/service-hook checks PASS; frontend CI PASS; Rust unit tests PASS; musl cross-target check was still running at this checkpoint; ARM64 candidate waits for dependencies.
- Qualification branch generated-assets commit: `e29c8b9132481e779b37ffd5607857b7fc6442ed`.
- Router is unchanged: Tachyon `2.0.0-rc.5`, Core running, architecture `aarch64`.
- No router package has been installed and no router config, Core, DNS, WireGuard, routing, firewall or TorrServer data has been changed.

### Deployment gate

Beads task `hl4252bdf-n6v` tracks a model-agnostic OpenWrt package installer and deployment. The canonical VPN source tree is not admitted for new writes: tracked `openwrt/ROADMAP.md` and `openwrt/STATUS.md` are dirty, 17 untracked files exist, and `workflow_history_status` returned `HOLD_DELETION_NOT_TRACKED`. No installer was written and no source-admission gate was bypassed. The existing admin scripts are not a suitable generic Tachyon package installer. Continue only after reconciling/admitting the exact new script path; then use the SHA-pinned OpenWrt admin runner.

### Router read-only preflight — 2026-12-04 11:24 UTC

- Release probe: Tachyon `2.0.0-rc.5`; `core_running=true`; Core PID 4355.
- Architecture: `aarch64`.
- RAM: 494,912 KiB total; 257,624 KiB available.
- `/overlay`: 190,608 KiB total, 155,520 KiB used, 30,248 KiB available (84%).
- `/tmp`: 247,456 KiB total, 53,604 KiB used, 193,852 KiB available (22%).
- Process inventory includes `tachyon-core`, `tachyon` and `torrserver-on-d`.
- No package manager was reported by the read-only diagnostics; the installer must detect `apk` versus `opkg` at runtime. Stage the package in `/tmp` (tmpfs), not `/overlay`, and abort if the measured unpacked size plus safety margin exceeds free overlay space.
- No configuration, package, service, DNS, WireGuard, routing, firewall or TorrServer data was changed. A separate router health probe returned an error, so it is not treated as positive evidence; the release probe and OS/memory diagnostics are the usable read-only evidence.

### Router-local UI preservation audit — 2026-12-04 11:52 UTC

Executed the existing read-only `openwrt_admin_universal_audit.sh` (SHA256 `398071e38df77c13ce23c24b2ca43c7ebd26e507c7a7657ba0e5969160efb301`); exit 0 / `RESULT=PASS`.

- Device identity reported by the router: board `netcraze,nc-1012`, target `mediatek/filogic`.
- The model-neutral local UI layer is present: `/etc/tachyon-local-ui/torrserver.js`, `/etc/tachyon-local-ui/main.stock.js`, `/www/luci-static/resources/view/tachyon/main.js`, `/www/luci-static/resources/view/tachyon/settings.js`, `/etc/tachyon-local-release/upgrade.sh`, `/etc/apk/commit_hooks.d/95-tachyon-local-ui`, and `/etc/tachyon-local-ui/openwrt-build-history.json`.
- Retry logic, exact board+target catalog matching, upgrade compatibility checks and model-neutral executable checks PASS.
- The APK commit hook is present. Deployment must use the APK package path so this hook can reapply the local `main.js` overlay after the package commit; do not use the IPK path on this router.
- Audit confirms `TACHYON_CORE=UNCHANGED`, `NETWORK_CONFIG=UNCHANGED`, `OTHER_HOOK_ASSETS=UNCHANGED`, `SERVICE_RESTARTS=NONE`, `REBOOT=NONE`; firmware flashing remains blocked.
- The local UI overlay is not embedded in the Tachyon package. It remains a separate router-local overlay managed by the Home Lab VPN project. The package does not ship or overwrite its source files; APK commit-hook reapplication is the preservation mechanism. A later source-consolidation task may import this overlay into the fork, but do not duplicate or replace it during this package upgrade.


## 15. Current fork architecture — geo boundary extraction

### Current source baseline

- Upstream: `Dushnilin/tachyon`.
- Latest observed upstream commit: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Fork mirror `Joka-kun/tachyon:2.0` matches that exact SHA.
- Product qualification is based on current `2.0`; keep the mirror clean and isolate product changes in qualification.
- Fork `main` has no common ancestor with `2.0`; do not use it as the target for Tachyon 2.0 changes without a separate history migration.

### First boundary: pure geo metadata

The former production dependency cycle was:

`store -> config_gen -> store`

`store.rs` needed `config_gen` only for country/flag classification, while
`config_gen` depends on store models and configuration types.

The new boundary is:

`store -> geo`
`config_gen -> geo`
`config_gen -> store`

Implementation:
- Move country/flag classification into pure `src/geo.rs`.
- `store.rs` calls `crate::geo::detect_country_code` directly.
- `config_gen.rs` re-exports `detect_country_code` and
  `extract_flag_emoji_country_code` to preserve existing callers.
- Parse flag regional indicators in one pass instead of allocating an
  intermediate `Vec<char>`.
- Keep the single-binary layout; no new dependencies, no unsafe code,
  no JSON/API/Ubus/MCP/CLI/Core contract changes.

### Fork qualification PR

- Branch: `qualification/product-upstream-architecture-20261204`.
- PR: https://github.com/Joka-kun/tachyon/pull/37 (Draft).
- HEAD: `62ffbc231ff40f88094e6c120c502767884e44e7`.
- Base: `qualification/product-upstream-20261204`.
- Changed files: `src/config_gen.rs`, `src/geo.rs`, `src/main.rs`,
  `src/store.rs` (+197/-155).
- CI run `47338054728`: ShellCheck/Packager PASS; Rust Check/Test and
  Frontend/Locale were in progress at the last observation.
- No merge, promotion, package build installation or router mutation.

### Next architecture sequence

1. Complete CI and review PR #37.
2. After integration, reapply `hl4252bdf-yfv` on the current qualification
   head: move `PortableAtomicU64` to `sync_primitives.rs`, retain
   `store::PortableAtomicU64` re-export, switch only platform's import,
   and update the MIPS32 guard. The old staged branch is 7 commits behind
   and must not be reused as-is.
3. Then address `hl4252bdf-eh3`: make `uci_compat.rs` the single owner
   of JSON/UCI compatibility state and remove Smart Detect's direct
   dependency on `ubus_bridge`, preserving transaction/sync/Core reload
   ordering.

No performance improvement is claimed until measured on reproducible
fixtures. Router, Tachyon Core, DNS, WireGuard, firewall, routing and
services remain untouched.

## 2026-12-04 — PR #37: повторная проверка

GitHub review state:
- PR #37 открыт, Draft, mergeable; не слит.
- Нет review submissions, inline review threads или issue comments.
- Base branch `qualification/product-upstream-20261204`; head branch `qualification/product-upstream-architecture-20261204`.
- Head после CI-generated locale metadata commit: `a4c70edd3d38c9c5a25a0e0ea3259a01a353f62f`.

CI run `47338054728`:
- PASS: `cargo fmt --all --check`.
- PASS: Clippy full/light.
- PASS: unit tests full/light.
- PASS: service-probe integration prerequisites.
- PASS: Pure-Rust dependency audit for musl targets.
- PASS: MIPS32 64-bit atomic compatibility guard.
- PASS: musl cross-compilation checks.
- PASS: ShellCheck, package service hooks and packager tests.
- PASS: Frontend CI and locale sync.
- ARMv6/ARMv7 release package build was still running at last observation; overall workflow therefore remains in progress.

Frontend qualification auto-committed four locale metadata files. Their only diff is the POT/PO generation timestamps; no translation msgid/msgstr content changed. PR description was corrected to explain 4 Rust source files + 4 generated metadata files.

Architecture follow-up:
- `hl4252bdf-yfv` must be reapplied on top of the current qualification branch after #37 integration. The old `codex/portable-atomic-neutral-module` branch is stale and must not be used as a whole-tree source.
- Keep `Ordering` in `store.rs` for `AtomicBool`; re-export `store::PortableAtomicU64` for all existing callers; move only the primitive implementation and fallback tests; update MIPS32 allowlist to `src/sync_primitives.rs`.
- Do not change runtime semantics, add dependencies or unsafe code.

No router, Tachyon Core, DNS, WireGuard, firewall, routing or service changes. No merge, package promotion or deployment.

## 16. PortableAtomicU64 — текущая qualification-ветка и PR #39 (2026-12-04 13:12 UTC)

### Реализация

- Основа: актуальная qualification-ветка с geo extraction, PR #37 HEAD `a4c70edd3d38c9c5a25a0e0ea3259a01a353f62f`; не использовалась устаревшая ветка `codex/portable-atomic-neutral-module` как готовая основа.
- Новая ветка: `qualification/product-upstream-portable-atomic-20261204`.
- HEAD: `650c7f4e9b94f61b5f7dec4a8b11b606ddb30a62`.
- PR #39: https://github.com/Joka-kun/tachyon/pull/39; Draft, stacked поверх PR #37, base = `qualification/product-upstream-architecture-20261204`.
- Diff: 5 файлов, +99/-85: `.github/workflows/ci.yml`, `src/main.rs`, `src/platform.rs`, `src/store.rs`, новый `src/sync_primitives.rs`.

### Изменения

- `PortableAtomicU64` и private `FallbackAtomicU64` перенесены в `sync_primitives.rs`; native 64-bit atomic path и Mutex fallback оставлены семантически прежними.
- Тест `test_portable_and_fallback_atomic_u64` перемещён в новый модуль; проверяет load/store/fetch_add, memory ordering и wrapping на u64.
- `store.rs` сохраняет `pub use crate::sync_primitives::PortableAtomicU64`, чтобы существующие callers не менять; `Ordering` остаётся из-за `AtomicBool`.
- `platform.rs` использует neutral module напрямую: обратная зависимость `platform -> store` удалена.
- `main.rs` регистрирует `mod sync_primitives;`.
- MIPS32 CI guard разрешает прямой `std::sync::atomic::AtomicU64` только в `src/sync_primitives.rs`.

### Static verification

- Store: re-export присутствует; wrapper/fallback и тест удалены; прямых AtomicU64/FallbackAtomicU64 ссылок нет; Ordering сохранён.
- Platform: ссылок на `crate::store::PortableAtomicU64` нет; ровно две ссылки на `crate::sync_primitives::PortableAtomicU64`.
- Main: ровно одно объявление `mod sync_primitives;`.
- CI: старый allowlist для `src/store.rs` отсутствует, новый allowlist присутствует.
- PR #39 mergeable=true, Draft, не слит.

### CI checkpoint

- Push workflow run `47341290129` для HEAD `650c7f4e9b94f61b5f7dec4a8b11b606ddb30a62` создан и на последней проверке находится в pending; job details ещё не опубликованы.
- PR #37 run `47338054728`: Rust/Clippy/tests/MIPS32/musl/ARMv6/ARMv7 PASS; ShellCheck/Packager PASS; Frontend/Locale PASS; отдельная qualification job ARM64 ещё выполняется.
- PR #39 оставлен Draft до полного CI PASS. Не объединять отдельно от #37; после интеграции #37 перенести base #39 на общую qualification branch и перепроверить diff.
- Никаких router/Core/runtime/config/network изменений не выполнялось.

> **Канонический источник:** этот документ поддерживается в GitHub, каталог `docs/project/`, ветка Tachyon qualification/product. 
> **Архив:** одноимённая копия в ChatGPT Library `/VPN/Tachyon/` сохранена как снимок на дату миграции и больше не является рабочим источником.
> **История:** старые записи и checkpoint-ы ниже сохранены; самый новый checkpoint в конце документа имеет приоритет над более ранними статусами.


---

## GitHub source-of-truth migration — 2026-12-04

- Engineering documentation is being moved from the Library-only workflow into this repository under `docs/project/`.
- The active Tachyon 2.0 work base is `qualification/product-upstream-20261204`; repository default branch `main` has a separate history and is not a valid base for this work.
- Upstream `Dushnilin/tachyon` HEAD and fork mirror `Joka-kun/tachyon:2.0` are both `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Qualification compares to `2.0` as 90 commits ahead / 0 behind.
- PR #37 (geo boundary): open Draft, head `a4c70edd3d38c9c5a25a0e0ea3259a01a353f62f`, base `qualification/product-upstream-20261204`; not merged.
- PR #39 (PortableAtomicU64): open Draft, head `0d621397bb48c320729c2c2425e6456169ffbb9b`, base `qualification/product-upstream-architecture-20261204`; not merged.
- GitHub Actions run/status data for those exact current heads was not returned by the connected GitHub interface at this checkpoint. Treat CI for the exact current heads as **unverified**; older CI results do not qualify newer commits.
- No merge, product promotion, release, deployment, router change, Tachyon Core runtime change, DNS/WireGuard/firewall/routing change was performed as part of this documentation migration.


## Documentation ownership and update protocol

- `docs/project/ROADMAP.md`: ordered work, dependencies, acceptance criteria, next steps.
- `docs/project/PROJECT_STATUS.md`: current verified branch/PR/CI/runtime state; distinguish verified facts from pending/unverified items.
- `docs/project/ENGINEERING_NOTES.md`: source-backed audits, module boundaries, invariants, trade-offs, test plans and decisions.
- Update ROADMAP and PROJECT_STATUS on every project continuation; update ENGINEERING_NOTES when a new audit, architectural decision, or implementation detail is produced.
- Record exact branch names, full commit SHAs, PR numbers, CI run IDs and outcomes. Never transfer an old CI PASS to a new HEAD.
- Keep upstream mirror `2.0` clean. Product and engineering work stays on qualification branches until reviewed.
- Do not merge, promote, release, deploy, or modify router/Core runtime without explicit approval.
- Do not store API keys, credentials, private tunnel IDs, or sensitive router configuration in these documents.
- The Library copies under `/VPN/Tachyon/` are retained as a migration snapshot, not maintained in parallel.


## Documentation migration PR #42 — 2026-12-04

- PR: https://github.com/Joka-kun/tachyon/pull/42
- Branch: `docs/project-source-of-truth-20261204`.
- Base: `qualification/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`.
- Scope: four new files under `docs/project/` and engineering-documentation links in root `README.md`.
- GitHub reports PR open, not merged, not Draft, and mergeable. Use the PR metadata for the live head SHA and current diff; those values change as these self-updating documents are revised.
- No runtime or router files changed. Do not merge automatically; merge remains a separate approval gate.

---

## 17. Source-backed audit — UBUS exit-country extraction and CI repair (2026-12-04 13:32 UTC)

### PR #41 — exit-country module boundary

- Current branch: `qualification/product-upstream-20261204-ubus-exit-country`, HEAD `2f3d7043a74b5cac2edb0d0190250ee1ac28c021`.
- New module: `src/ubus_bridge/exit_country.rs` (652 lines); `src/ubus_bridge.rs` remains 22,911 lines after extraction.
- Parent bridge keeps `pub(crate) use exit_country::get_exit_country`; existing API/CLI callers continue to use the bridge path. The HTTP `GET /api/exit-country` contract and JSON result fields are preserved.
- The extracted workflow retains active exit-node resolution, Clash exit probe, Cloudflare trace fallback, IPWhoIs fallback, local mixed-proxy selection and the per-node cache.
- Cache invariants: TTL 120 seconds, maximum 256 entries, key by active node, and validity tied to store generation plus Clash credential epoch. Only successful results are inserted.
- Curl probe retains a 4-second curl max-time and a 6-second Tokio timeout with kill-on-drop.
- Existing regression tests remain in the parent bridge test module and cover cache TTL/refresh/node isolation/eviction, explicit-node behavior and Clash probe parsing.
- The only notable shared helpers are the existing parent Clash group resolver and store URL-component encoder; do not duplicate them.
- No Tachyon Core, router runtime, DNS, WireGuard, firewall, routing or production configuration changes.

### PR #41 CI checkpoint

Run `47342819973` is still in progress. Frontend/Locale Sync and ShellCheck/Packager jobs passed. In Rust Check/Test/Pure-Rust Audit, formatting, Clippy, unit tests, service-probe prerequisites, musl dependency checks, MIPS32 atomic guard and musl target checks passed. Only the ARMv6/ARMv7 release package build step was still running at the last inspection. Keep PR #41 Draft until the complete run and final diff review pass.

### PR #39 — rustfmt-only repair

- Previous run `47341290129` failed at `cargo fmt --all --check` on old code commit `650c7f4e9b94f61b5f7dec4a8b11b606ddb30a62`.
- The log showed exactly two formatting issues: `mod sync_primitives` appeared before cfg-gated `mod switch_history` in `src/main.rs`, and one extra blank line remained in `src/store.rs`.
- Corrected only those two preimages in commit `a2ef3eadc942437035d60bbf3b34c5da9d38cfb9`; no behavior, public interface, algorithm or dependency changes.
- CI run `47344422726` is running on that code commit. Formatting, Clippy, unit tests, service-probe prerequisites, musl dependency checks and MIPS32 guard passed; ARMv6/ARMv7 packaging was still running.
- Current branch HEAD `0c3c692ccdfecd57941c09895a49e2955e0d82de` is an automated `[skip ci]` locale metadata commit whose parent is the code commit above; its diff changes only the four PO/POT timestamp headers.

### Next safe extraction — UI/static assets

The UBUS architecture map identifies UI/static assets/translations as the next small boundary after exit-country. Before editing, map the external call sites in `api.rs` and test references for login page, LuCI shell, subview sanitization, translation caching/ETags, asset lookup and MIME detection. Move existing implementation to `src/ubus_bridge/ui.rs`; preserve bridge entrypoints via explicit re-exports. Do not combine this with RPC, file operations or behavior changes. Start only after #41 completes CI and its diff is reviewed.

### Documentation and tooling invariants

- Canonical working docs are under `docs/project/` on PR #42's branch; Library copies are frozen migration snapshots.
- PR #38/#41 root `ROADMAP.md` copies are duplicates of `docs/project/ROADMAP.md`; reconcile before code merges.
- Home Lab AI-Dev project `VPN` currently has `HOLD_INVALID_INDEX_RECEIPT` and `CANDIDATE_ROOT_REVIEW_REQUIRED`; no local source writes were made through that workspace.
- No merge, product promotion, release, router deployment or Tachyon Core modification was performed.

### 2026-12-04 — architecture branch audit and PR consolidation

- Rejected `qualification/product-upstream-20261204-architecture`: its 609-line `geo.rs` also contains XHTTP transport/parser helpers, crossing unrelated module boundaries.
- Rejected `qualification/product-upstream-20261204-architecture-clean`: it duplicates the chosen work, uses an intermediate `Vec<char>` for flag parsing, and adds a root roadmap duplicate.
- Selected the iterator-based geo extraction and portable atomic module from the combined PR #39 candidate.
- PR #39 now targets `qualification/product-upstream-20261204` and contains both dependency-boundary extractions. PR #37 and #38 were closed as duplicates; their source work is represented in #39.
- PR #41 remains an independent exit-country follow-up, but its base branch is now superseded. Do not merge it until only its exit-country changes are reapplied/rebased on the current qualification base after #39.
- Canonical roadmap and status are kept under `docs/project/`; root `ROADMAP.md` copies are not carried into the consolidated architecture PR.
- CI run `47344422726`: all checks except the ARMv6/ARMv7 package step had passed at the last inspection; keep #39 Draft until the complete run passes.
- No router, Tachyon Core, runtime, DNS, WireGuard, firewall, routing or production configuration changes; no merge or deployment.

### CI run 47344422726 — latest observation

The ShellCheck/Packager, Frontend/Locale and complete Rust Check/Test/Pure-Rust Audit jobs have now finished successfully. The Rust job includes passing formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 guard, musl checks and ARMv6/ARMv7 package builds. The separate `Qualified product ARM64 package` job is still running its packager step; package/ELF evidence binding and artifact upload remain pending. Do not mark PR #39 Ready until this final ARM64 qualification and exact diff review complete.

---

## 19. Detailed UBUS UI/static extraction call graph (2026-12-04 13:50 UTC)

### API consumers

`src/api.rs` calls the UI surface at these exact locations:

- Line 427 — `ubus_bridge::serve_login_page(&ui_lang, &auth_mode)`.
- Line 430 — `ubus_bridge::serve_luci_shell(sub, &ui_lang)`.
- Line 447 — `ubus_bridge::TACHYON_FAVICON_SVG`.
- Line 459 — `ubus_bridge::resolve_static_asset("resources/view/tachyon/i18n_ru.js")`.
- Lines 473 and 478 — `ubus_bridge::translations_etag(lang)` and `serve_translations_js(lang)`.
- Line 580 — `ubus_bridge::resolve_static_asset(rel)` for `/luci-static/*`.

### UI-owned definitions and shared dependencies

In current `src/ubus_bridge.rs`:

- `TRANSLATIONS_RU_JS` / `TRANSLATIONS_RU_ETAG`: lines 29–30.
- `file_mtime_ns`: line 75; shared helper used outside the UI block. Keep it in the parent and call it from the child rather than cloning it.
- `TACHYON_FAVICON_SVG`: line 449.
- `sanitize_luci_subview` / `sanitize_luci_subview_segments`: lines 453 / 462.
- `serve_login_page`: line 675.
- `serve_luci_shell`: line 1032; calls parent `file_mtime_ns`, `platform::paths()` and `store::TACHYON_VERSION`.
- `load_tachyon_ru_po_from_disk`: around line 1405.
- `translations_etag` / `serve_translations_js`: lines 1423 / 1442; translation generation uses the existing PO parser, SHA-256 and `crypto_gen::bytes_to_hex`.
- `resolve_static_asset_in_roots` / `resolve_static_asset`: lines 1577 / 1612.
- `guess_mime_type`: line 1625.

### Extraction contract

1. Move rendering, favicon, sanitization, translation caches/PO parsing, asset lookup and MIME mapping to `src/ubus_bridge/ui.rs`.
2. Preserve API-visible bridge names with narrow `pub(crate) use ui::{...}` re-exports.
3. Keep HTTP request parsing, response status, Cache-Control, conditional ETag/304 handling and `stream_static_file` in `api.rs`.
4. Keep `file_mtime_ns` in the parent bridge; it is shared beyond UI and used for asset revision calculation.
5. The existing parent tests call `sanitize_luci_subview` and `resolve_static_asset_in_roots`; keep test-only/parent-only visibility narrow or move those tests with the module.
6. Move translation OnceLocks into the UI module. Keep current fallback search paths for share, Entware, `/www`, `/tmp/tachyon-rs` and source-tree assets.
7. Do not add dependencies, services, runtimes or new transport abstractions.

### Current gates

- PR #41 CI run `47342819973` fully passed on its current head, including ARM64 package.
- PR #39 CI run `47344422726` passed Rust/Clippy/tests, MIPS32, musl, Frontend/Locale and ShellCheck/Packager. Qualified ARM64 package build remains in progress.
- PR #41 remains based on the closed #38 branch. Do not stack another extraction until #39 passes ARM64 and #41 has been reapplied to the consolidated base.



---

## Source-backed audit — router-local source import (2026-12-04 13:56 UTC)

### Provenance and package boundary
- PR #43 carries the exact exported router bundle and SHA256 manifest. The snapshot identifies OpenWrt `netcraze,nc-1012`, target `mediatek/filogic`, revision `r38526-9a290a36d8`.
- `openwrt/router-local/README.md` marks the import audit-only, not included in package and not intended for installation.
- Read-through of `build.sh` and `tools/build_openwrt_pkg.py` found no reference to `openwrt/router-local`; the package builder collects the configured LuCI view directory, not this archive. Keep the import outside APK/IPK until a separate port is reviewed and tested.

### Model-neutral OpenWrt firmware card
- `openwrt/router-local/ui/torrserver.js` obtains identity through LuCI RPC `system.board`, reads `release.target` and `board_name`, validates target syntax, and selects catalog data by exact `board + target`.
- No `NC-1012`, `netcraze` or `mediatek/filogic` literals were found in executable UI source. The catalog contains only the one board/target with evidence; missing data means unsupported/unqualified, never cross-board fallback.
- Firmware install function returns before the firmware-upgrade request. This is a disabled UI gate, not evidence that the backend is safe to package.
- Reference backend `tachyon-torrserver-manager.sh` has an active `firmware-upgrade` handler/worker and hardcodes `192.168.2.1` for panel/TorrServer checks. Keep backend, init and legacy hook reference-only.
- LuCI launcher/menu snapshots assume panel port `1680`; resolve/configure this during the future port rather than assuming it is universal.

### TorrServer integration boundary
- Imported UI derives the TorrServer host from `window.location.hostname`, but calls `/cgi-bin/tachyon-torrserver-manager?action=...` for status, releases and install. The matching backend is reference-only and not in APK/IPK; the UI cannot be shipped independently.
- `installTorrServer()` calls the custom manager's `install` action, which can replace the TorrServer binary/data and restart its service. Keep it separate from Tachyon Core and qualify independently.
- The extension publishes notifications through `window.tachyonLocalRefreshComponentNotifications` and mounts a dashboard card into `#dashboard-widget-inbounds .tachyon-inbounds-chip-grid`. Current upstream `main.js` lacks the old dashboard projection and notification-counter anchors. The legacy hook also contains a native Core version-picker patch. Do not copy the hook wholesale.
- Upstream `fe-app-tachyon/src/tachyon/types.ts` and diagnostic defaults contain `torrserver_installed`, `torrserver_version`, `torrserver_running`, and `torrserver_direct_*` fields. `src/updater.rs` has an allowlist entry for `torrserver_direct`. Repository search did not identify a confirmed backend producer or a complete native TorrServer manager UI for the generic status fields. Treat these as schema footprints until producer/consumer call graph is proven.
- `torrserver_direct` is the DIRECT routing component, not the TorrServer server binary lifecycle. Do not conflate them or create a parallel manager without first checking the native contract.

### Settings source and generated assets
- PR #43's source of truth is `fe-app-tachyon/src/views/settings.ts`; it defines four independently configurable visibility items.
- Generated LuCI `settings.js` now contains the same four entries (blob SHA `5f0a490e5b97b1a0bc6533cdbb4b68ef44edc8b1`). The frontend workflow passed and generated output was committed. The source regression test reads TypeScript, not a manually edited bundle.
- Visibility toggles affect UI display only; they do not stop/start Tachyon or Tachyon Core.

### Integration decision and tests still required
Keep PR #43 as an audit/source-import PR. After its full CI passes, create a separate narrow port:
1. map current upstream LuCI source entrypoints and DOM contracts;
2. identify any usable native status/API producer before adding another backend;
3. isolate TorrServer service management from OpenWrt firmware lifecycle;
4. keep firmware update-check read-only, exact board/target match, and flashing disabled;
5. add repo-level fixtures for missing/failed `system.board`, transient RPC retry, exact catalog match/no cross-board fallback, disabled firmware action and package exclusion;
6. verify package payload excludes reference snapshots and host-specific backend code.

### Home Lab and release gates
The separate Home Lab AI-Dev project `VPN` still reports `HOLD_INVALID_INDEX_RECEIPT`; the local worktree is dirty. No local source mutation was made. No router, Tachyon Core, network configuration or production service was changed.


## 15. Dependency cleanup — diagnostics boundary / PR #44

### Источник аудита и точные файлы

- Base candidate: `qualification/product-upstream-portable-atomic-20261204`, HEAD `0c3c692ccdfecd57941c09895a49e2955e0d82de`.
- Working branch: `qualification/product-upstream-diagnostics-boundary-20261204`, latest observed HEAD `a7dd56fd2fcec7706262a60d407f662321284043`.
- PR: https://github.com/Joka-kun/tachyon/pull/44, Draft, stacked on #39.
- Current source blobs: `core_mgr.rs` `84c63ad71673304decdf2ceb688b9a2ef7ebdee2`; `updater.rs` `89e6517b0fb37090a514bd11775a6c4f5a0cb96f`; `ubus_bridge.rs` `74f702e4204acfe8c0b9b2ba6708746bc5925395`; `diagnostics.rs` `1a9e19b50645a16f25320d679baf3b754a680fe2`; `dns_packet.rs` `7340e4f831faf18e556c5c8b762d7e53ad3e7280`; `main.rs` `733725dcdc886630169a4835d24e1388059f13c0`.

### Подтверждённый call graph до переноса

- `core_mgr.rs` обращался к diagnostics за DNS query encoder, DNS FakeIP response parser, `effective_rulesets_dir` и thin wrapper `tick_list_updates_if_due`; два DNS вызова также использовались в core_mgr tests.
- `updater.rs` использовал `diagnostics::effective_rulesets_dir` в двух list-update paths.
- Дополнительный аудит PR #44 выявил два caller-а в `ubus_bridge.rs`: ruleset extraction и single UDP DNS query. Они также переключены на владельцев helper-функций.
- `diagnostics.rs` остаётся потребителем `CoreManager`, но теперь это односторонняя зависимость; реальный diagnostics API в `ubus_bridge.rs` сохраняется.

### Реализация на PR #44

- Добавлен `src/dns_packet.rs`: `skip_dns_name`, IPv4/IPv6 CIDR checks, DNS A/AAAA parser, FakeIP response parser и query encoder перемещены без переписывания алгоритмов. IPv6 CIDR parsing использует существующий `store::parse_ipv6_cidr`; новая dependency не добавлена.
- `effective_rulesets_dir` перемещён в `updater.rs`, поскольку path policy принадлежит list-update workflow. Отдельный `ruleset_paths.rs` не создаётся — это более минимальная граница.
- `core_mgr` вызывает `updater::run_list_updates_if_due` напрямую; diagnostics wrapper удалён.
- `core_mgr`, `diagnostics` и `ubus_bridge` используют `dns_packet`; ruleset callers используют `updater::effective_rulesets_dir`.
- Static scan на HEAD `a7dd56f`: `core_mgr.rs` — 0 diagnostics refs; `updater.rs` — 0 diagnostics refs; `ubus_bridge.rs` сохраняет другие legitimate diagnostics API refs, но старые helper paths удалены.
- Существующие A/AAAA, malformed/truncated packet, RCODE/noerror, FakeIP CIDR и ruleset path tests перенаправлены на новые owners. Изменения не меняют DNS policy или runtime.

### CI и текущий статус

- Run `47347961706` на раннем HEAD завершился failure в formatting gate.
- Run `47348428419` на HEAD `c5846507f409c789ed3c5f4ccbdc36b66ecab8ce` завершился failure в Rust job: `cargo fmt --all --check` внутри Clippy-stage показал форматирование в `core_mgr.rs` и `diagnostics.rs`.
- Latest observed HEAD `a7dd56fd2fcec7706262a60d407f662321284043` включает ещё два caller updates в `ubus_bridge.rs`.
- Run `47348826446` выполняется на этом HEAD: ShellCheck/Packager PASS; Rust job на Clippy; Frontend/Locale ещё выполняется; ARMv6/ARMv7/ARM64 jobs не завершены. Не считать CI PASS до полного завершения.
- PR #44 остаётся Draft; review threads отсутствуют. Не сливать до интеграции #39 и полного CI PASS на точном code HEAD.

### Инварианты

- No new crates, no unsafe, no new runtime process.
- DNS wire bytes, parser bounds, FakeIP CIDR checks, RCODE handling, list-update cadence and ruleset path semantics unchanged.
- No JSON/API/Core protocol, DNS policy, WireGuard, firewall, routing or router config changes.


### PR #43 CI progression — 2026-12-04 13:59 UTC
Run `47346915545` now has Rust Check/Test/Pure-Rust Audit, Frontend CI & Locale Sync, and ShellCheck & Packager Check all SUCCESS. Qualified product ARM64 package job has started; source identity and native architecture checks passed; package build is running, with exact package/ELF evidence binding and artifact upload still pending. The ARM64 job checks out the current branch ref `8902bb3e51350f11107d47da24e9086e2fe02248`; the Rust job ran on code commit `114c5bf8b911cc572961aed65faefb3728a33e49`. Keep PR #43 Draft until the package artifact and exact diff are verified.


## Source audit and design — CoreManager / Diagnostics boundary (2026-12-04)

### Confirmed ownership problems

On the current PR #39 code base, `core_mgr.rs` called diagnostics for `build_dns_query_packet`, `parse_dns_fakeip_response`, `effective_rulesets_dir` and the `tick_list_updates_if_due` wrapper. `updater.rs` also called diagnostics for `effective_rulesets_dir`. This made diagnostics a provider of core runtime/list-update infrastructure while diagnostics itself depends on CoreManager.

### Implemented boundary

- Move the pure DNS wire query builder, compressed-name parser, IPv4/IPv6 CIDR checks and A/AAAA FakeIP response parser into `src/dns_packet.rs`.
- Move `effective_rulesets_dir` into `updater.rs`, next to list synchronization/update behavior.
- Replace CoreManager's wrapper call with the existing `updater::run_list_updates_if_due` call at the same scheduler cadence.
- Update remaining consumers in `diagnostics.rs` and `ubus_bridge.rs` to call the new owners. Do not retain duplicate helper implementations or diagnostics compatibility re-exports.

### Invariants

- DNS query encoding and parser algorithms are moved unchanged; preserve label validation, compression pointer bounds, A/AAAA handling, FakeIP CIDR checks, RCODE and truncated-packet behavior.
- Ruleset path selection remains unchanged for lite mode, empty path and explicit custom path.
- Periodic list update trigger conditions and cadence remain unchanged.
- No JSON/API, Core protocol, DNS policy, firewall, routing, WireGuard or runtime behavior changes.

### CI-driven correction

- First PR #44 Rust CI found two stale consumers in `ubus_bridge.rs`: `diagnostics::effective_rulesets_dir` and `diagnostics::build_dns_query_packet`. Both were redirected to `updater` / `dns_packet` in commit `a7dd56f`.
- Earlier CI failures are not passes. Latest run `47348826446` had ShellCheck/Packager and Frontend/Locale PASS; Rust tests were still running at the last observation.
- PR #44 is intentionally stacked on PR #39 and remains Draft until full CI is green.

### Follow-up architecture boundary

The next existing extraction is `ubus_bridge/exit_country.rs` from PR #41. Reapply it to the current consolidated branch after #44 is qualified; keep the HTTP API entry point through narrow re-exports. The later UI/static assets extraction (`hl4252bdf-mee`) depends on both `hl4252bdf-yfv` and `hl4252bdf-gxe`, and remains blocked until PR #41 is requalified.

---

## CI correction and exact-head checkpoint — 2026-12-04 14:02 UTC

- PR #44 branch HEAD is `53a645bb5ef660abc680cc0b9676683fb37580c9`; this commit changes only four generated PO/POT timestamp headers. Functional code parent is `a7dd56fd2fcec7706262a60d407f662321284043`.
- Correction to the earlier log summary: run `47347961706` failed at `cargo fmt --all --check`. Run `47348428419` passed formatting and failed during Clippy compilation because `ubus_bridge.rs` still referenced the moved `diagnostics::effective_rulesets_dir` and `diagnostics::build_dns_query_packet`. Both references were fixed in `a7dd56f`.
- Run `47348826446` is still in progress on code commit `a7dd56f`: ShellCheck/Packager and Frontend/Locale are SUCCESS. Rust has passed Clippy, unit tests, service prerequisites, Pure-Rust dependency audit, MIPS32 guard and musl checks; ARMv6/ARMv7 package build remains in progress. Qualified ARM64 package job is gated on completion of the Rust job.
- PR #44 stays Draft until all jobs, exact artifact/ELF evidence and final diff review pass.
- Source scan covered all 35 Rust files and identified only the two stale bridge callers above. Commit `a7dd56f` updates both. Other legitimate diagnostics API calls in `ubus_bridge.rs` remain untouched.
- Layering note: `dns_packet.rs` currently reuses `store::parse_ipv6_cidr`. This is not a dependency cycle and avoids code duplication; extracting the generic IPv6 parser to a neutral IP utility is a separate optional follow-up, not part of PR #44.



---

## 16. Exit-country reapplication on consolidated qualification base — PR #45

### Branch and scope
- PR #41 contained the original exit-country extraction and passed CI, but was stacked on the now-closed duplicate branch from PR #38.
- PR #45 reapplies only the required extraction on top of consolidated PR #39: branch `qualification/product-upstream-20261204-ubus-exit-country-v2`, HEAD `0cdb2421a4accf828c6aadf9db2a1a063c2125b4`, base `qualification/product-upstream-portable-atomic-20261204` at `0c3c692ccdfecd57941c09895a49e2955e0d82de`.
- PR: https://github.com/Joka-kun/tachyon/pull/45. Open Draft, mergeable, not merged.
- Changed-file set is intentionally limited to `.github/workflows/ci.yml`, `docs/ubus-bridge-architecture.md`, `src/ubus_bridge.rs` and new `src/ubus_bridge/exit_country.rs`. No root ROADMAP duplicate is included.
- The CI workflow ignores timestamp-only POT/PO metadata changes when deciding whether generated frontend assets need a commit; real content changes remain checked.

### Preserved contract and cache invariants
- Facade path `ubus_bridge::get_exit_country` remains available.
- HTTP route `GET /api/exit-country` and JSON response contract are unchanged.
- Exit workflow retains active-node resolution, Clash probe, Cloudflare trace fallback, IPWhoIs fallback, local mixed-proxy handling and per-node result cache.
- Cache invariants remain TTL 120 seconds, max 256 entries, key by active node, store generation + Clash credential epoch validation, and successful-result insertion only.
- Existing regression tests remain associated with the bridge test module; helper visibility stays narrow.
- No new dependencies and no change to Tachyon Core, router runtime, DNS policy, WireGuard, firewall, routing or production configuration.

### CI status
- New qualification run `47348663102` is in progress on the exact PR #45 head.
- ShellCheck/Packager and Frontend/Locale jobs are SUCCESS.
- Rust Check/Test/Pure-Rust Audit has passed earlier gates and is currently building ARMv6/ARMv7 release packages. Qualified ARM64 package and evidence binding remain pending.
- The old PR #41 run `47342819973` is historical only; it cannot substitute for the new base's CI.

### Sequencing
- Beads task `hl4252bdf-vd2` tracks this reapplication and depends on `hl4252bdf-gxe` (PR #44), which depends on `hl4252bdf-yfv` (PR #39).
- The old PR #41 remains open Draft and must not be merged. Mark it superseded/close only after PR #45 passes full CI and final diff review.
- UI/static extraction task `hl4252bdf-mee` depends on this task `hl4252bdf-vd2`, which depends on PR #44 task `hl4252bdf-gxe`, which in turn depends on PR #39 task `hl4252bdf-yfv`.

## 17. Diagnostics boundary — PR #44 exact-head CI update

- PR #44 remains open Draft on the PR #39 branch.
- Current branch HEAD `53a645bb5ef660abc680cc0b9676683fb37580c9` is an automated timestamp-only PO/POT commit; code parent `a7dd56fd2fcec7706262a60d407f662321284043`.
- Latest run `47348826446`: ShellCheck/Packager and Frontend/Locale SUCCESS. Rust formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit, MIPS32 guard and musl checks passed; ARMv6/ARMv7 package build is in progress. Qualified ARM64 package is gated on Rust job completion.
- Two earlier failures were corrected: formatting in the early branch; then two stale UBUS Bridge call sites in `ubus_bridge.rs` were updated in `a7dd56f` to use `updater::effective_rulesets_dir` and `dns_packet::build_dns_query_packet`.
- Do not mark PR #44 Ready or close Beads `hl4252bdf-gxe` until the full run and artifact qualification pass on the final code head.


### Follow-up checkpoint — 2026-12-04 14:07 UTC

- PR #44 latest CI run `47348826446`: formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit and MIPS32 checks have passed; ShellCheck/Packager and Frontend/Locale passed. ARMv6/ARMv7 package build is still in progress. ARM64 qualification/artifact for PR #44 is not yet confirmed. Keep Draft.
- Existing Beads task `hl4252bdf-vd2` tracks PR #45, an exit-country reapplication on the consolidated PR #39 base. PR #45 is a sibling of PR #44, not stacked on it.
- Dependency graph: `hl4252bdf-yfv` (consolidated PR #39) is the parent for two sibling PRs: `hl4252bdf-gxe` (PR #44) and `hl4252bdf-vd2` (PR #45). UBUS UI/static assets task `hl4252bdf-mee` depends on both.
- PR #41's old branch is based on closed #38; its earlier CI success is not a qualification of the reapplication. Reapply only the source module extraction and timestamp-only locale CI fix after PR #44 CI is green. Do not copy root ROADMAP.md or docs/ubus-bridge-architecture.md into the PR; keep engineering documentation under docs/project/.
- No merges, release promotion, deployment, router or Tachyon Core runtime/config/network changes.


## 16. Следующая граница — Smart Detect / Ubus compatibility state

### Source-backed audit

- Current source branch: `qualification/product-upstream-diagnostics-boundary-20261204`.
- `src/smart_detect.rs` blob: `879e14a92b74a4308ce3ef1b59cf0f6d2904ba46`.
- `src/ubus_bridge.rs` blob after PR #44 caller updates: `74f702e4204acfe8c0b9b2ba6708746bc5925395`.
- `smart_detect.rs` imports `ubus_bridge` only for three compatibility-sync callsites: `sync_section_user_domains_to_json` at lines 827 and 1161, and `sync_smart_detect_exclude_to_json` at line 1169. This is a one-way dependency, not a reciprocal cycle.
- Shared JSON/UCI compatibility state is owned by `ubus_bridge.rs`: `JSON_SECTIONS_STORE`, `LAST_UCI_MTIME_NS`, `json_sections_path`, `json_sections_store`, `persist_json_sections`, `serialize_json_sections_to_uci`, `file_mtime_ns`, get/set snapshot functions and Smart Detect sync helpers.
- `file_mtime_ns` is also used for static resource revision; `PURE_UCI_LOCK`, UCI CLI dispatcher, `sync_uci_to_rust_store_inner` and transport handlers must remain in `ubus_bridge`.

### Minimal design for Beads `hl4252bdf-eh3`

- Create one `uci_compat.rs` owner for the shared JSON/UCI compatibility state and pure sync/persistence helpers.
- `smart_detect.rs` calls `crate::uci_compat::{sync_section_user_domains_to_json, sync_smart_detect_exclude_to_json}` directly.
- `ubus_bridge.rs` re-exports old helper paths for remaining callers; do not duplicate cache, lock or persistence.
- Keep `sync_telegram_section_to_json` in `ubus_bridge`, using the compatibility re-exports.
- Preserve exact transaction order: `commit_transaction` → compatibility cache/JSON/UCI sync → `core.apply_or_reload`.
- Preserve `TACHYON_DATA_DIR`, legacy UCI import/backup fallback, mtime detection, no-op write suppression and byte/semantic output.
- Task now depends on `hl4252bdf-6eu`, `hl4252bdf-yfv` and `hl4252bdf-gxe`; the last dependency was added to serialize edits to `ubus_bridge.rs`. No source changes have started for this task.

### Avoiding duplicate work

Beads tasks `hl4252bdf-olr`, `hl4252bdf-evi` and `hl4252bdf-3xk` are marked superseded because their narrow API discovery, Telegram status and LiveTelemetry snapshot changes were integrated upstream. Do not reopen them blindly. Remaining `.clone()` sites in `api.rs`, `tg_bot.rs` and `ubus_bridge.rs` belong to other call paths (commit/sync, route trace, event observer, leak check and CLI); each needs a fresh read-set/lock-duration audit before changing it.

### Sequencing

1. Finish PR #44 CI and PR #39 review/integration.
2. Reapply exit-country extraction from PR #41 on the current qualification base; avoid a direct retarget from its obsolete #38 branch.
3. Only then begin `uci_compat.rs` extraction under `hl4252bdf-eh3`.


### Correction — PR #45 already exists (2026-12-04 14:10 UTC)

- Canonical exit-country reapplication is Beads `hl4252bdf-vd2` / PR #45, not a new task. PR #45 is open Draft/mergeable, head `0cdb2421a4accf828c6aadf9db2a1a063c2125b4`, based on PR #39 head `0c3c692ccdfecd57941c09895a49e2955e0d82de`.
- PR #45 diff: `.github/workflows/ci.yml`, `docs/ubus-bridge-architecture.md`, `src/ubus_bridge.rs`, `src/ubus_bridge/exit_country.rs`; +749/-638. CI run `47348663102`: ShellCheck/Packager and Frontend/Locale PASS; Rust job at ARMv6/ARMv7 packaging at last check; ARM64 pending.
- PR #45 is a sibling of PR #44; both target PR #39. PR #41 remains the old-base predecessor and must not be merged.
- `hl4252bdf-mee` depends on both `hl4252bdf-gxe` and `hl4252bdf-vd2`. Accidental duplicate `hl4252bdf-hot` was closed and removed from the dependency graph.


## Архитектурная ревизия с нуля — 2026-12-04 (после checkpoint 14:10 UTC)

Проверено непосредственно через GitHub API: upstream main и зеркало 2.0 совпадают на `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`. Fork main = `dc2f08a1e26bd716f75df4baad090f338a276c05`; compare upstream main...fork main возвращает 404 No common ancestor. Не считать README старого main описанием Rust 2.0. Источник ревизии — qualification ветки с exact SHA.

- PR #39: open/ready/mergeable, head `0c3c692ccdfecd57941c09895a49e2955e0d82de`, run 47344422726 completed SUCCESS на code commit `a2ef3eadc942437035d60bbf3b34c5da9d38cfb9`.
- PR #44: open Draft, run 47348826446 in_progress на `a7dd56fd2fcec7706262a60d407f662321284043`; #45 open Draft, run 47348663102 in_progress на `0cdb2421a4accf828c6aadf9db2a1a063c2125b4`. Оба остаются sibling branches.
- PR #43 run 47346915545 **completed SUCCESS** на `114c5bf8b911cc572961aed65faefb3728a33e49`; PR body содержит SHA256 и описание инспекции APK/IPK. Снимки router-local — reference-only; не активировать backend.
- PR #46 CLOSED без merge: UI extraction преждевременна; не использовать закрытый draft как основание. #41 остаётся старым predecessor #45.
- Home Lab VPN index: HOLD_INVALID_INDEX_RECEIPT; не обходить admission gate.

### Целевая гипотеза и решение build/adopt

Сохранить оригинальный Tachyon Core и один Rust-бинарник оркестратора. На квалифицированной ветке #39 прочитаны Cargo.toml и src/sync_primitives.rs: 9 прямых зависимостей, full/light feature set, 3 операции PortableAtomicU64 (load/store/fetch_add), std AtomicU64 и Mutex fallback с тестом wraparound. Сравнить готовый portable-atomic (https://docs.rs/portable-atomic/latest/portable_atomic/) с существующим небольшим std-only wrapper. Предварительное решение: оставить wrapper в нейтральном модуле, пока реальный MIPS32 build, размер бинарника, семантика памяти и benchmark не докажут преимущество новой зависимости. Не вводить новый runtime ради модульности.

Три варианты: A — минимальный upstream delta и внутренние модули (рекомендован для проверки); B — замена конкретных вторичных механизмов штатными OpenWrt procd/ubus/UCI и APK/IPK (только после проверки контрактов); C — отдельные процессы для UI/диагностики/обновлений (отклонён по умолчанию: больше IPC, памяти и lifecycle, выгода не измерена). Источник штатного service lifecycle: https://github.com/openwrt/procd/blob/main/README.md. Не заменять Core или сетевые алгоритмы.


Полный план и критерии: ROADMAP.md, текущая архитектурная ревизия.


2026-12-04 14:13 UTC: Beads canonical-task reconciliation: `hl4252bdf-vd2` is the canonical task for PR #45 and depends on `hl4252bdf-gxe`; `hl4252bdf-hot` is closed as its duplicate. UI task `hl4252bdf-mee` remains blocked by `vd2` (transitively by `gxe` and `yfv`).


### Архитектурный checkpoint — 2026-12-04 14:13 UTC

- Проверены GitHub refs: upstream main = fork 2.0 = 0d3109340aad4ccbbce6602b6c9bac3f1a555e13; integration/product-upstream-20261204 = 3820165767c77011d4fcd39957b8ed8322f09f80 (90 ahead / 0 behind, 12 изменённых файлов по compare). Fork main dc2f08a1e26bd716f75df4baad090f338a276c05 содержит legacy ucode; cross-fork compare вернул No common ancestor. Не использовать main как Rust baseline и не переписывать историю.
- CI PR #43 run 47346915545, source head 114c5bf8b911cc572961aed65faefb3728a33e49: completed SUCCESS; все четыре jobs (Rust, Frontend, ShellCheck, Qualified product ARM64 package) SUCCESS. Проверка содержимого артефакта и привязка ELF/metadata ещё нужны. PR #44 run 47348826446 и PR #45 run 47348663102 всё ещё in_progress на момент проверки.
- Новый Beads hl4252bdf-2is8: проверить Full/Light asset identity и locked builds. Координировать с hl4252bdf-bgp; не менять production. Основной архитектурный путь #39 → #44/#45 → hl4252bdf-mee остаётся прежним.

#### Source-backed architecture reassessment

Проверены Cargo.toml, src/main.rs:1–180, build.sh:1–130, tools/build_openwrt_pkg.py:1–160 на 3820165767c77011d4fcd39957b8ed8322f09f80. Cargo задаёт 9 прямых зависимостей и 11 feature flags Full; часть модулей уже исключается через cfg. Повторно изобретать plugin runtime, микросервисы или собственный менеджер зависимостей не требуется. Размер исходных blobs (не RAM и не размер бинарника): config_gen.rs 1473417 bytes, ubus_bridge.rs 912405, store.rs 651825, diagnostics.rs 488574, core_mgr.rs 486394. Размер сам по себе не доказывает лишнюю сложность. Приоритет — сокращать coupling и дублирование, а не количество строк. Варианты: A — существующий единый Rust-процесс + точечные границы (предпочтительно); B — штатный OpenWrt SDK/packaging вместо части custom packager (эксперимент, сравнить APK/IPK lifecycle и reproducibility); C — отдельные процессы для optional components (отложить: дополнительный IPC/RAM/service lifecycle без подтверждённой выгоды). Tachyon Core остаётся официальным неизменённым бинарником. Full — функциональная baseline, Light — опциональная редакция, не замена без тестов.

build.sh допускает fallback Light на FULL_VIEWS_DIR при отсутствии LIGHT_VIEWS_DIR; риск несоответствия UI/feature contract, не доказанный дефект пакета. В показанной команде cargo build нет явного --locked; проверить CI/extra args до изменения. Использовать cargo tree -e features, cargo metadata --locked и cargo build --locked с точными Full/Light flags и чистыми target dirs. Сравнить payload, SHA, размер бинарника, PSS/RSS/CPU и API feature contract; native upgrade/rollback в изолированной среде. Источники: https://doc.rust-lang.org/cargo/commands/cargo-tree.html ; https://doc.rust-lang.org/cargo/commands/cargo-build.html ; https://git.openwrt.org/openwrt/openwrt/tree/package/Makefile . Не вводить SDK в обязательную сборку до проверки стоимости и parity.


---

## 20. UBUS UI/static extraction candidate — dependency gate and CI correction (2026-12-04)

### Source-backed boundary
- На PR #39 qualification head `0c3c692ccdfecd57941c09895a49e2955e0d82de` исходный `src/ubus_bridge.rs` содержит около 23,5 тыс. строк; UI/static block — примерно 1,2 тыс. строк.
- В связный UI-контур входят `serve_login_page`, `serve_luci_shell`, subview sanitization, theme bootstrap, translations (`translations_etag`, `serve_translations_js`) и static assets (`resolve_static_asset`, `resolve_static_asset_in_roots`, MIME resolver).
- Внешние consumers находятся в `api.rs`: login shell, LuCI shell, favicon, asset resolution и translation routes. Безопасный будущий перенос должен сохранить фасадные re-exports в `ubus_bridge`; API/HTTP routes и response contracts не менять.
- UI block использует `crate::store::TACHYON_VERSION`, `crate::platform::paths`, `crate::crypto_gen::bytes_to_hex` и общий `file_mtime_ns`. Последний остаётся в родительском bridge, поскольку его также использует UCI snapshot/persistence; не дублировать и не создавать отдельный filesystem module ради одной функции.

### Преждевременный PR #46 — закрыт без merge
- Черновая ветка: `qualification/product-upstream-ui-boundary-20261204`; исходный code commit `091519a90aa22fdd9678d1c0f5668e343b56fb38`.
- PR #46: https://github.com/Joka-kun/tachyon/pull/46. Он был создан до выполнения явных зависимостей Beads `hl4252bdf-gxe` (PR #44) и `hl4252bdf-vd2` (PR #45); закрыт unmerged. Beads `hl4252bdf-mee` остаётся open/blocked.
- CI `47350660899` завершился failure на `cargo fmt --all --check`: `src/ubus_bridge/ui.rs:1212`, `expected item after doc comment`. Причина: extraction boundary остановилась перед `pub async fn handle_ubus_post`, но оставила непосредственно предшествующий `/// Handle POST /ubus...` doc comment в конце `ui.rs`.
- Исправление при будущей reapplication: резать source block до doc comment, чтобы он оставался с `handle_ubus_post`; повторно проверить все facade imports, test-only helpers и compilation. PR #46 и его branch не являются qualified implementation.

### Current CI / sequencing
- PR #44 run `47348826446`: formatting, Clippy, tests, service prerequisites, Pure-Rust, MIPS32, musl, ShellCheck/Packager и Frontend/Locale прошли; ARMv6/ARMv7 packaging прошёл; qualified ARM64 package job ещё выполняется на последней проверке.
- PR #45 run `47348663102`: те же ранние Rust и ancillary gates прошли; ARMv6/ARMv7 packaging прошёл; qualified ARM64 package job ещё выполняется на последней проверке.
- PR #44 и #45 — sibling branches от PR #39, изменения друг друга не содержат. UI extraction остаётся заблокированным обеими задачами.
- Не создавать новый UI PR, не переносить scratch branch и не делать merge до завершения exact-head CI и review #44/#45. После разблокировки выполнить новый source audit и reapply только минимальный UI block на актуальной базе.

### Safety
- Никаких изменений Tachyon Core, router runtime, production config, DNS, WireGuard, firewall, routing или services.
- Нет deployment, release, package promotion или merge.


---

## 2026-12-04 — Architecture reassessment: evidence and adoption gates

Baseline `3820165767c77011d4fcd39957b8ed8322f09f80` (current upstream mirror `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`). Source: Cargo.toml (9 direct runtime dependencies, compile-time full/light features), src/main.rs (single daemon, CLI IPC), src/platform.rs (explicit platform paths/firewall backend), openwrt/tachyon.init (procd), tools/build_openwrt_pkg.py (1095 lines on PR #43), tools/test_openwrt_pkg.py (334 lines). Do not use legacy main as 2.0 baseline.

Decision: retain single binary + separate official Core. Compare standard OpenWrt package recipe/SDK against custom packager in isolated CI, not as immediate rewrite. Existing builder has explicit ELF validation, manual APK/IPK serialization, lifecycle/legacy migration and explicit payload enumeration. A candidate must preserve these behaviors and pass real clean-install, disabled-service upgrade, rollback and payload parity tests (Beads hl4252bdf-jtiy). Source https://github.com/openwrt/openwrt/blob/main/package/Makefile ; SDK wiki direct access denied. Do not equate archive validity or CI build success with on-device lifecycle verification.

Firmware: prefer supported OpenWrt ASU/owut capability detection rather than custom flashing service (https://github.com/openwrt/asu). PR #43 all four jobs passed but imported router-local assets are reference-only. Current package keep-list includes local UI and TorrServer paths; preserving paths across sysupgrade is distinct from including their contents in payload. Verify clean/upgrade behavior before any package promotion. Do not modify router.

Atomic portability: #39 src/sync_primitives.rs has 93 lines (native AtomicU64, Mutex fallback for MIPS32, wrapping and basic fallback tests); candidate portable-atomic crate (https://docs.rs/portable-atomic/latest/portable_atomic/) is mature but not adopted without evidence of better target coverage/semantics/cost. No new dependency required by extraction.

Next verification: exact source/CI receipt review #44/#45/#43, combined regression gate after approved integration, then UI boundary task. No runtime, Core, router, DNS or routing changes. No merge or release.


---

## ARM64 package provenance defect and correction (2026-12-04 14:14 UTC)

### Reproduced mismatch
Artifact `15849572187` was downloaded and independently inspected:
- APK and IPK both contain the same `usr/bin/tachyon` (5,140,216 bytes; SHA256 `40a84b3097896bce596db9aaec6234409ed97c8e007bc9698dde96ccf7a3cdfb`).
- `build-info.binary_sha256` is `08e7ab9073ce8569cb75d440e7154aba46e1c3da8e53d580cd3c2fe0b7094187`.
- The artifact name identifies `114c5bf8...`, while `build-info.source_commit` identifies `8902bb3e...`.
- Package ZIP checksums pass, but the internal binary/source binding does not. Do not use this artifact for deployment.

### Exact cause
`build.sh` line 51 defaults `TACHYON_EDITIONS` to `full light`. It loops through both editions using the same `target/<triple>/release/tachyon` path. The full APK/IPK are created from the full binary; the subsequent light build overwrites the target path. The ARM64 workflow then hashes and runs readelf on that final path, not on the binary extracted from the package. Thus `build-info`/ELF evidence describe light while the published packages contain full. Separately, artifact naming used `github.sha` from the triggering push even though the job checks out the latest branch HEAD after generated frontend sync.

### PR #47 correction
- Branch `qualification/product-upstream-arm64-package-payload-binding-20261204`, PR https://github.com/Joka-kun/tachyon/pull/47, current HEAD `720f2648c7f9d13722ba48c46922a749d28fa7b7`.
- Set `TACHYON_EDITIONS=full`.
- Capture exact checkout SHA as a step output; use it for artifact name and build metadata.
- Extract `usr/bin/tachyon` from APK and IPK data archive.
- Require byte equality: APK payload == IPK payload == source target binary.
- Compute `binary_sha256`, `elf.txt` and `program-headers.txt` from the extracted package binary.
- CI run `47351639659`: ShellCheck/Packager PASS; Rust and Frontend jobs in progress; ARM64 job awaits dependencies.

The tar extraction pipeline was tested against the existing artifact and produced identical APK/IPK payload binaries. PR #47 must now pass its own ARM64 build and produce a new artifact whose `build-info.binary_sha256` matches the payload. PR #43's old artifact is held. No runtime, Core or router changes.


## 2026-12-04 — следующий архитектурный checkpoint: неизменяемый CI source

- PR #45 run [47348663102](https://github.com/Joka-kun/tachyon/actions/runs/47348663102) completed SUCCESS, все 4 jobs; source `0cdb2421a4accf828c6aadf9db2a1a063c2125b4`. Это подтверждает workflow, но не заменяет проверку корректности payload metadata после обнаружения #47.
- PR #44 run 47348826446 in_progress на последней проверке; #39 ready/unmerged; #43 artifact metadata требует повторной qualification после #47.
- PR #47 / Beads `hl4252bdf-bgp`: fixes full/light payload hash and immutable package source. Canonical head на последней проверке `4c5e377e3ad0997e3a6b0aa1baccc57d21a8831f`. Frontend validates original GITHUB_SHA, stages explicit generated assets, exports exact commit as job output; ARM64 job checks out that SHA, not mutable branch HEAD. Full CI и независимая проверка APK/IPK evidence обязательны.
- В этом проходе независимо реализован вариант PR #49 (`19df79026ee1deea03cfc5a877be0ce8fa0db5ae`) с дополнительной проверкой direct parent и allowlist. Локальный изолированный Git fixture 5/5 PASS: exact source, generated direct child, rejection of second generation, rejection of Rust source changes, pinned SHA unaffected by later branch commits. Параллельно #47 получил основное исправление; #49 CLOSED without merge как дубликат, не интегрировать. Дополнительный guard оценивать после #47 CI, не вводить лишнее.
- PR #48 — отдельный draft MASQUE extraction на базе #39; не дублировать. Проверить Rust/API compatibility и отсутствие новых зависимостей по exact source.
- Следующие gates: #47 полный CI, извлечь usr/bin/tachyon из обоих пакетов и сравнить с metadata и SHA имени artifact, затем перенести canonical fix на актуальные qualification ветки с повторным CI. Не считать старые artifact hashes пригодными для установки без проверки. После интеграции #39/#44/#45 вернуться к единственному UCI/JSON state owner и UI extraction; не создавать параллельный bridge diff.
- Beads hl4252bdf-bgp обновлён. No merge, no deployment, no production router/Core changes.


## 17. Current stack checkpoint — PR #39 / #44 / #45

### Ready for review (none merged)

- PR #39: qualification base `qualification/product-upstream-20261204`, head `0c3c692ccdfecd57941c09895a49e2955e0d82de`; CI `47344422726` SUCCESS. ARM64 artifact ID `15848391345`, exact code source `a2ef3eadc942437035d60bbf3b34c5da9d38cfb9`.
- PR #44: stacked on #39; source-bearing code `a7dd56fd2fcec7706262a60d407f662321284043`; current head `53a645bb5ef660abc680cc0b9676683fb37580c9` differs only in PO/POT timestamps. CI `47348826446` SUCCESS across all four jobs. ARM64 artifact ID `15850599819`, size 8,351,478 bytes, ZIP SHA-256 `bfea6ba909772d68fb3cf3b4f879b72405176f7a85dff4da77ee4a7c1a876607`.
- PR #45: sibling on #39; exact head `0cdb2421a4accf828c6aadf9db2a1a063c2125b4`; CI `47348663102` SUCCESS across all four jobs. ARM64 artifact ID `15850616830`, size 8,351,684 bytes. Source identity, AArch64 ELF, static binary, package checksums and artifact upload all passed.
- PR #44 and #45 both have zero review threads and are Ready for review. Neither is merged.

### Exit-country PR cleanup

- PR #41 is closed unmerged as superseded by #45. It was based on the obsolete PR #38 branch and must not be reopened.
- PR #45 is the canonical exit-country extraction; Beads task `hl4252bdf-vd2` tracks it.
- Duplicate Beads task `hl4252bdf-hot` is closed; do not use it.

### Ordered integration gate

1. User approval/review for base PR #39; do not merge autonomously.
2. After #39 integration, rebase #44 onto current qualification base, rerun full CI and integrate.
3. Rebase #45 after #44, rerun full CI and integrate; its `ubus_bridge.rs` extraction is a separate functional region.
4. Start `hl4252bdf-eh3` / `uci_compat.rs` only after both #44 and #45; Beads dependencies on `hl4252bdf-gxe` and `hl4252bdf-vd2` enforce serial edits.
5. Keep `hl4252bdf-mee` (UI/static assets extraction) blocked until the preceding stack is integrated; PR #46 was closed as an unqualified scratch candidate.

No merge, promotion, release, deployment or router/Core runtime/config/network change was performed in this checkpoint.


### 2026-12-04 14:19 UTC — Full/Light build contract

- PR #44 CI 47348826446 on a7dd56fd2fcec7706262a60d407f662321284043 and PR #45 CI 47348663102 on 0cdb2421a4accf828c6aadf9db2a1a063c2125b4: completed SUCCESS, all four jobs. This does not resolve the earlier package provenance issue; requalify exact artifacts after #47.
- PR #47 latest observed run 47352267611 on 4c5e377e3ad0997e3a6b0aa1baccc57d21a8831f in progress; parent branch subsequently advanced. Earlier 47351639659 cancelled. Keep old #43 artifact HOLD.
- Beads hl4252bdf-2is8: new Draft PR #50 https://github.com/Joka-kun/tachyon/pull/50, source 8ed7b5125b6d9d99b53a10e27a6019f1489341f5, stacked on #47. Changes only build.sh, .github/workflows/ci.yml, tools/test_openwrt_pkg.py. build.sh now validates selected edition assets before Cargo, rejects missing Light or server.js/parental.js in Light, removes fallback to Full, requires --locked. CI Rust job consumes frontend artifact generated once by existing frontend job; scheduling now serializes Rust behind frontend, trade-off to revisit if CI latency matters. No new dependencies/services.
- Regression tests use fake Cargo: missing Light and stale Full-only files fail before compilation; valid Full/Light pass correct feature arguments and --locked. CI 47352386818 ShellCheck & Packager Check SUCCESS, including Python package tests; frontend in progress at last observation. Current branch observed 01a06a20c365b4eb67b0694b80b596a3436e6024. Additional duplicate --locked guard attempted but GitHub returned GraphQL error; inspect branch before retrying. Actual package Full/Light parity, merged-stack CI, metadata and resource benchmarks remain pending. #47 parent advanced, reconcile before integration; no PR merge or deployment.
- Existing architecture work remains #39 then #44/#45, UI extraction hl4252bdf-mee after prerequisites. No Core, router, DNS, firewall or production changes. Update this checkpoint in next request.


### Native IPK smoke test — independent fixture, 2026-12-04

Exact upstream source: https://github.com/openwrt/openwrt/blob/openwrt-24.10/scripts/ipkg-build (blob 6abcc588322dca15ad4070af1aea7b4a4e022c42, verified with git hash-object). This was a non-installing host-side experiment, not an OpenWrt VM. Build fixture: /bin/true copied into usr/bin/tachyon, no-op init/postinst executable, /etc/tachyon/ keep.d entry; CONTROL/control declares tachyon-fixture, version 2.0.0-1, architecture x86_64. Run twice with SOURCE_DATE_EPOCH=1700000000, fakeroot and -m /usr/bin/tachyon:root:root:0755. Compare complete IPKs with cmp and inspect nested data/control archives. PASS: both SHA256 0ac69cdfee9d126cadbb17450c4ac94865b290a4538546ca201ac455baacb667; binary SHA256 b381cc8c55ec524b9fa92897f0882e855357468b4a763519cec47e05994d61ff matches source; uid/gid=0, 0755, CONTROL not in data, executable postinst. Native Installed-Size=51200 (uncompressed archive), versus fork's sum of payload byte lengths. Hashes are evidence of this fixture only, not a released package.

Adoption gate: official package-pack.mk uses RSTRIP, default lifecycle wrappers, package metadata and signing, native apk mkpkg. Do not equate packaging success with lifecycle parity. For an SDK candidate preserve byte identity after stripping (or deliberately establish the post-strip artifact as the validated input), and use format-aware inspection for APK v3/ADB; the current tar-based CI proof applies to existing legacy archives only. Explicitly test offline installation and package dependency policy, service enabled/disabled/running state, JSON config and migration, uninstall and rollback on disposable target. No SDK/native apk execution in this sandbox (no apk/opkg/Docker, network DNS unavailable). No application/source changes or production deployment. Task hl4252bdf-jtiy remains open.


## 2026-12-04 — Backup/Rollback integrity checkpoint

- New Draft PR [#52](https://github.com/Joka-kun/tachyon/pull/52), Beads `hl4252bdf-40ze`, depends on `hl4252bdf-yfv` (#39). Code SHA `5b8170e0a74e4d71ea1d5bfdd2478d9b3bff7a11`, base `0c3c692ccdfecd57941c09895a49e2955e0d82de`. GitHub compare confirms only src/snapshots.rs (+21/-3).
- Root cause: backup_binary skipped copying on matching meta.json hash/size without validating stored binary. rollback_binary did validate actual bytes, so same-length corruption could persist undetected until rollback.
- Introduced one binary_matches helper over existing streaming SHA256, shared by backup/rollback. Cache hit now requires verified bytes and length; damaged copy is rebuilt via existing path. No new dependencies, storage format, service or full-file heap allocation. Cost: one additional sequential hash read on metadata hit; no performance gain claimed.
- Regression fixture extends existing Rust test: corrupt same-length backup, rollback rejects without overwriting target, backup repairs it, subsequent rollback succeeds. Static review complete; Rust toolchain unavailable in local sandbox, no local Rust execution. CI [47353153447](https://github.com/Joka-kun/tachyon/actions/runs/47353153447) in progress at observation, PR open Draft/mergeable. Do not mark accepted before full CI and final exact diff.
- Further source-backed durability audit: platform.rs has sibling create_new temporary file, file sync, rename and best-effort parent fsync; snapshots.rs stream_copy_executable uses PID-only temporary filename, File::create, and non-atomic fallback copy if rename fails. Investigate shared streaming durable replace with explicit permission, cleanup and concurrent writer behavior, source mutation/TOCTOU and power-loss fixtures; do not claim atomicity in #52. Separate task after review of #52; no full-binary RAM allocations.
- #44 run 47348826446 and #45 run 47348663102 completed SUCCESS; #39/#44/#45 remain unmerged. Earlier package evidence still needs canonical #47 fix. #47 run 47352267611 pending at observation; #48 MASQUE run 47352624272 pending after earlier failure; #50 Full/Light assets run 47352386818 pending; #51 locale idempotence run 47352749811 pending. Existing PRs cover these areas; avoid duplicates. #52 independent from bridge and config_gen edits.
- Next: qualify #47/#50/#51 and #52; recheck all stacked CI and artifacts after authorized integration; then evaluate shared durable file primitive, UCI/JSON state ownership and bridge/UI boundaries. No merge, router changes, Core changes, release or deployment.


### 2026-12-04 14:23 UTC — build contract follow-up and UBUS boundary audit

- Beads hl4252bdf-2is8 / PR #50: published e8721de0c65f6051b45e4908351e47e2b14e3b94 via non-force expected-SHA branch update, modifying build.sh and tools/test_openwrt_pkg.py only. Cargo --locked now inserted in extra args only if absent, so existing caller-supplied --locked is not repeated; fake Cargo test checks exactly one flag. Initial CI 47352386818 cancelled after new commit (previous ShellCheck/Frontend had passed). New run 47353108633 on e8721de0: ShellCheck & Packager Check and Frontend CI SUCCESS; Rust job in_progress. Latest observed PR head 30a1ac878dc55cda52db6aaa2be96ed605601a25; compare before accepting generated follow-up. PR #50 Draft, mergeable=false; reconcile with #47 (parent now includes immutable frontend-qualified source SHA) after parent stabilizes, then repeat full qualification. No merge or force-push.
- PR #47 run 47352929806 cancelled; 47352267611 observed in_progress. Existing #39/#44/#45 CI green is insufficient for package acceptance: Beads yfv records confirmed #39 payload mismatch too (artifact 15848391345, metadata 8d5da8c9... vs payload da2956ad...). All old provenance-affected artifacts remain HOLD. PR #51 locale idempotence and #48 MASQUE are already open; do not duplicate them.
- Read-only audit for Beads hl4252bdf-mee on PR #45 head 0cdb2421a4accf828c6aadf9db2a1a063c2125b4 / src/ubus_bridge.rs blob 428101282e14cc3b37059d9f91e602d9ea2e34e5: UI block lines 448–1645 inclusive (1198 lines), plus TRANSLATIONS_RU_JS and TRANSLATIONS_RU_ETAG OnceLocks. Preserve the doc comment for handle_ubus_post in parent; previous closed scratch #46 failed for orphaned doc comment. Move TACHYON_FAVICON_SVG, serve_login_page, serve_luci_shell, translations_etag, serve_translations_js, resolve_static_asset_in_roots, resolve_static_asset with narrow re-exports; tests can remain on facade or move with private sanitizer. Only shared dependencies: platform paths, store version, crypto_gen hex and shared file_mtime_ns. HTTP response/streaming/cache-control/304/auth remain in api.rs. Keep single owner of file_mtime_ns (uci_compat prerequisite), unchanged root order/ETag/MIME/locale fallback. Existing tests: EN/RU shell, mobile viewport, sanitizer, Entware asset roots, path traversal and nested subviews. Build-time PO parser in build-views.js and Rust runtime fallback are duplicate implementations; evaluate eliminating runtime fallback only after package/legacy/offline translation parity is measured, not in extraction. No new dependencies. 
- Beads hl4252bdf-mee actual graph returned five prerequisites including eh3 (single JSON/UCI owner), gxe, yfv and both hot/vd2 exit-country tasks despite older notes claiming duplicate closed. Reconcile canonical task before dependency mutations; no parallel source writes while blocked. Both tasks hl4252bdf-2is8 and hl4252bdf-mee updated with evidence. Next: finish #47 and independent artifact inspection, reconcile #50 exact source stack, qualify #39/#44/#45 on corrected workflow, resolve eh3 then UI. No changes to production/router/Tachyon Core.


### Release packaging source epoch — 2026-12-04, PR #53

Source audit at 3820165767c77011d4fcd39957b8ed8322f09f80: tools/build_openwrt_pkg.py and tools/build_entware_pkg.py both honor SOURCE_DATE_EPOCH, otherwise time.time(); .github/workflows/build.yml did not provide an epoch. Reuse this established interface instead of custom timestamp logic in packagers. PR #53 (173d2bc92a5c8e1a0a016b4264ca5e54598d152a) verifies checkout HEAD against TACHYON_BUILD_COMMIT, derives git show -s --format=%ct HEAD, validates numeric epoch, exports it for existing build.sh. One workflow changed (+9/-1). Local inert Git/bash fixture syntax PASS, same-input gzip archive bytes equal across wall-clock change, wrong SHA rejected. Fixture hash e37ca56c03f60b93db29e26dc161bc6a3f32b4a7f8cdbe2a45c1a2285ade94f3. Full release matrix, cross-toolchain/Rust/frontend reproducibility and actual package equality remain unverified. Run 47353566583 is CI, not a Release Build run; no publish. Keep task hl4252bdf-ahyf open pending review and nonpublishing real package test.


### 2026-12-04 — reconcile #50 with canonical #47

- Published non-force branch synchronization commit [add0773](https://github.com/Joka-kun/tachyon/commit/add0773e450440c6f176b1e2e858d76fc9d2129f) on PR #50. Parents: 30a1ac878dc55cda52db6aaa2be96ed605601a25 (#50) and 5b66667c1c8b85e4b939904d1c198ce80bfefd0e (#47). This is an internal branch merge commit, not a PR merge or integration into product. The exact parent tree preserves immutable source SHA/direct-parent checks, tested_source_commit metadata, APK/IPK payload checks, timestamp normalization and dashboard comment-only formatting; child build.sh and regression tests retained by exact blob SHA. No force-push. GitHub compare vs #47 shows 0 behind and precisely three changed files: .github/workflows/ci.yml +17/-0, build.sh +22/-5, tools/test_openwrt_pkg.py +57/-0. GitHub PR #50 mergeable=true, clean, Draft at observation.
- CI workflow now uploads both editions' assets only after the parent frontend verification steps, then Rust package test job downloads them. This avoids duplicate npm builds and prevents bypassing #47 provenance controls. Cost remains frontend->Rust scheduling dependency; performance not measured. No new dependencies or services. New run [47354065081](https://github.com/Joka-kun/tachyon/actions/runs/47354065081) on add0773: ShellCheck in_progress, frontend queued. Parent run [47353874639](https://github.com/Joka-kun/tachyon/actions/runs/47353874639) in progress, ShellCheck passed. Older runs do not qualify the new source. Parent may advance; recheck refs before accepting. Beads hl4252bdf-2is8 updated, remains open.
- New active PRs already present: #52 backup integrity and #53 SOURCE_DATE_EPOCH; do not duplicate. #51 locale idempotence may overlap #47 timestamp handling, compare before combining. #39/#44/#45 old package provenance HOLD; no artifacts accepted until exact payload/metadata verification. Next gate: finish #47 and #50 CI, independently inspect APK/IPK and Full/Light assets, then reconcile #51/#53 with release workflow. Blocked application work: single JSON/UCI compatibility owner eh3 then UBUS UI mee. No router, Tachyon Core, production config, release, or deployment changes.


## 2026-12-04 — shared durable writer checkpoint

- New Draft [PR #54](https://github.com/Joka-kun/tachyon/pull/54), code commit `a993ae894226236aeaf0e8ee94c06a4de75b244c`, base #52 head `7d0a1ec8a0b071cea300e948e9c3248187d77761`. Beads `hl4252bdf-f4dh` depends on `hl4252bdf-40ze`. GitHub compare exactly platform.rs +13/-2 and snapshots.rs +60/-21.
- Extracted existing platform::replace_file_durable(path, FnOnce(&mut File) -> io::Result<()>), shared by unchanged-byte-aware config writer and streaming executable copy. Existing create_new + unique sequence + sync_all + rename + cleanup + best-effort parent fsync preserved. Removed PID-only temp name, ignored chmod, and non-atomic fallback overwrite from snapshots.rs.
- SHA256 and length checked on the actual copied stream before rename against expected hash/size; executable permissions 0755 set before file sync, failures propagated. 64 KiB buffer retained. No new dependency, service, format or whole binary allocation.
- New regression test: expected hash from original source, replace source with equal-length changed bytes, copy rejects and preserves destination, no leftover temp files, subsequent valid copy succeeds with 0755. Existing #52 corrupt-backup regression retained. No local Rust compiler/cargo available (checked); test implementation not yet executed. CI [47354117360](https://github.com/Joka-kun/tachyon/actions/runs/47354117360) in_progress at observation, no full PASS.
- Limitations: parent fsync is best-effort, as before; individual atomic file replace is not atomic transaction of binary + meta.json, and does not serialize concurrent backup/rollback. Next design audit: identify all callers and locking scope, decide whether native package-manager rollback or one per-component serialized transaction is sufficient; avoid changing metadata layout unless demonstrated necessary. Verify failure before rename, power interruption between binary/meta, concurrency, disk exhaustion and valid cache-hit no writes on fixtures. No performance claim.
- Other work: #52 run 47353153447 still in_progress when checked; #53 separate Draft SOURCE_DATE_EPOCH reproducibility, #51 locale idempotence, #50 edition asset separation, #47 artifact binding, #48 MASQUE. Do not duplicate or integrate pending stack automatically. #44/#45 full CI previously passed, older ARM64 evidence still subject to #47 requalification. #39 unmerged.
- Next: qualify #52/#54 exact code heads, review formatting/compile/tests and update artifacts on authorized integrated base. Continue source-backed atomicity/caller audit and UCI/JSON boundary after prerequisites. No merge, Core, router, release, or deployment changes.


---

## 21. ARM64 package payload provenance — confirmed mismatch and workflow correction (2026-12-04)

### Confirmed evidence
Three previously successful ARM64 CI artifacts contain APK/IPK binaries that are byte-identical to each other but do not match build-info.binary_sha256:
- PR #39 artifact 15848391345: metadata 8d5da8c94cc7f7a21668ccbba2d984915015ef0a88e894d653f19163c1856993; actual APK/IPK payload da2956ad264a33838412941d002159d19b93e3aec5b17ebc68a7265f300f2d17 (5,140,200 bytes).
- PR #43 artifact 15849572187: metadata 08e7ab9073ce8569cb75d440e7154aba46e1c3da8e53d580cd3c2fe0b7094187; actual APK/IPK payload 40a84b3097896bce596db9aaec6234409ed97c8e007bc9698dde96ccf7a3cdfb.
- PR #45 artifact 15850616830: metadata 69407e5704558e764a261d266bc6ebb0bd43f8f4a78f4904397020a15c7d3c81; actual APK/IPK payload c5bddb7d164c0c5b6125d8a0e622ec54c780921fba85f17bd76da4e5ec70610d.
- PR #44 artifact 15850599819 was produced by the same old workflow but has not yet been independently extracted; treat it as provisional, not as qualified deployment evidence.

### Root cause
- build.sh defaults to building both full and light editions for one Rust target. The Full APK/IPK are packaged, but the shared target/.../release/tachyon path is overwritten by the Light build.
- The old workflow hashed that last target binary while copying Full packages into the artifact.
- The artifact name used github.sha, while generated-frontend sync can create a new exact source commit after the workflow trigger SHA.

### PR #47 correction
- PR: https://github.com/Joka-kun/tachyon/pull/47; Beads hl4252bdf-bgp; branch qualification/product-upstream-arm64-package-payload-binding-20261204.
- Force TACHYON_EDITIONS=full; frontend job exports immutable package_source_sha; ARM64 job checks out that SHA and validates it is the direct generated-frontend child of the tested trigger SHA.
- Extract usr/bin/tachyon from APK and IPK, compare APK == IPK == source target, and compute binary_sha256, ELF and program-header evidence from the extracted package payload.
- Record source_commit and tested_source_commit separately; use exact package source SHA in artifact name.
- Current HEAD 5b66667c1c8b85e4b939904d1c198ce80bfefd0e; run 47353874639 is in progress. ShellCheck/Packager PASS; Rust formatting PASS, Clippy/unit tests and Frontend still running; no ARM64 artifact yet.
- Previous run 47352929806 failed the generated-commit guard because npm run ci invokes npm run format (prettier --write src) and changed fe-app-tachyon/src/tachyon/tabs/dashboard/render.ts. The guard correctly refused to commit unrelated source churn. Commit 5b66667 now ignores formatter-only whitespace changes for detection and restores fe-app-tachyon/src before the generated-only commit. Review this guard after CI; do not widen the allowlist to include incidental render.ts formatting.
- No package artifact from run 47353874639 exists yet. Do not mark the task complete until the exact artifact is downloaded/inspected and all source/APK/IPK/metadata hashes match.

### Impact on architecture PRs
- PR #39 code tests passed but its previous ARM64 artifact is not accepted; PR #39 is Draft.
- PR #44 and #45 full CI jobs passed, but their old-workflow artifacts are not deployment evidence; both remain Draft.
- PR #43 remains router-local reference-only and its ARM64 artifact is also invalid.
- After #47 passes, require a new package qualification on the exact code-bearing #39/#44/#45 heads (or the final combined head). Do not reuse the previous artifacts.
- UI extraction hl4252bdf-mee remains blocked by #44 and #45.

### Safety
No Tachyon Core, router runtime/configuration, DNS policy, WireGuard, firewall or routing changes. No merge, promotion, release, install or deployment.


### Shared streamed atomic replacement — 2026-12-04, PR #56

Reviewed exact parent #52 7d0a1ec8a0b071cea300e948e9c3248187d77761. Existing platform::write_file_if_changed_durable already provided create_new collision retries, sibling temp, sync_all, rename, cleanup, best-effort parent fsync. snapshots::stream_copy_executable independently used PID-only temp, ignored chmod errors and direct non-atomic fallback after rename failure. Reused the existing writer via write_file_durable_with(path, FnOnce(&mut File) -> io::Result<()>). For streamed binary input compute SHA256 and length over the same bytes written into temp; reject a mismatch before rename, set executable permissions on the open staged file before sync. No new dependencies, preserve 64 KiB buffer and metadata format. Source commit 93f15c2889fbbb3377dcb1df9b394ed8d7b6ee57, two files +82/-23; PR https://github.com/Joka-kun/tachyon/pull/56. New regression test covers same-length input mutation after prehash, old destination preservation, verified success, 0755, failed rename and temp cleanup. Rust tests unexecuted locally (toolchain absent); CI 47354254145 pending. Existing parent fsync is best-effort; neither multi-file transaction atomicity nor concurrent backup ordering is solved. Do not claim performance gains or deployment readiness. Beads hl4252bdf-8u92 blocked on hl4252bdf-40ze (#52). No merge/deploy/Core/router modifications.


## ARM64 provenance HOLD for PR #48 — 2026-12-04 14:30 UTC

On PR #48 branch, `.github/workflows/ci.yml` blob `4fd9de5ddf804967a825ca092258c75bd508a7f8` defines `product_arm64` with checkout `ref: ${{ github.ref_name }}`, then records `git rev-parse HEAD` in build metadata while the artifact name uses `github.sha`. The Frontend job for run `47352624272` has already committed generated-only branch head `474badac6ce8da9f2d997a36170398a32a27931a` after source-bearing commit `eba8aee7bf6af98f790f90b64cf2e35970d2cde0`. Because ARM64 waits for Frontend, this run can build from the later branch HEAD while naming the artifact with the earlier event SHA. A green ARM64 job in this run is therefore not sufficient exact-source provenance evidence.

PR #47 carries the immutable `needs.frontend.outputs.package_source_sha` handoff, direct-parent lineage check, full-edition packaging and APK/IPK payload-byte binding. Its current run `47354132407` is in progress on head `6e4ccfeeb82fd31a286fe3443c9b80cb1b6f8d02`. Do not duplicate the CI implementation. Integrate/rebase the #47 correction into the qualification stack and rerun combined CI before accepting ARM64 artifact evidence for #48.

### 2026-12-04 — eliminate overlapping implementations and validate locale guard

- Independent local Git fixture (temporary repo, no project/router writes) tested exact CI `git diff -I "POT-Creation-Date" -I "PO-Revision-Date" --quiet`. Header-only change ignored as intended; substantive PO body change from `"POT-Creation-Date: original\\n"` to `"POT-Creation-Date: substantive translation change\\n"` also returned zero: confirmed false negative. #47 exact head a411a83e6fb1cd7037729cc8ce23c02e14049f50 still has both broad -I guards. Review comment https://github.com/Joka-kun/tachyon/pull/47#issuecomment-7414461791. #51 source-level header normalization explicitly tests body changes, retains bytes/mtime, mirrors canonical files. Its run 47353517308 ShellCheck and Frontend PASS, Rust in progress. After #51 full qualification, remove broad -I/restore from combined CI (also review #45) and rely on exact diff; do not introduce a second parser. No changes to locale code in this pass.
- Compared competing #54 and #56, both based on #52 7d0a1ec8a0b071cea300e948e9c3248187d77761. Same production design: one existing platform durable writer, streamed SHA256/size, permissions before fsync, no fallback overwrite. #56 includes destination-directory rename failure plus platform writer tests. #54 run 47354117360 failed Rust formatting; frontend/ShellCheck passed, ARM64 skipped. #56 head 1848248d36abf90a1986fea55afc4635431bfc4e run 47354730455 pending, ShellCheck PASS. Prefer #56 as single candidate subject to full CI; do not integrate both; keep both Draft until qualification and then mark duplicate superseded. Reviews: https://github.com/Joka-kun/tachyon/pull/54#issuecomment-7414473551 and https://github.com/Joka-kun/tachyon/pull/56#issuecomment-7414482942. Beads f4dh and 8u92 updated.
- #55 release caller audit: build.yml on qualification base invokes build.sh once per isolated architecture runner, dist/release-final, uploads only package globs; separate publish job downloads pkg-* into release-assets and computes manifest. Fresh output requirement compatible with these observed callers; local reused directories must change, concurrent writer race remains outside guard. No real release executed. Beads vh6j updated.
- #47 parent continues moving: latest observed a411a83e6fb1cd7037729cc8ce23c02e14049f50 run 47354763600 in_progress; 47354132407 cancelled. #50 add0773e450440c6f176b1e2e858d76fc9d2129f run 47354065081 ShellCheck and Frontend PASS, Rust pending at observation; prior reconciliation was exact for #47 5b66667c, not latest. Avoid repeatedly cancelling CI by syncing on every parent advance; re-sync once #47 is stable and qualified. #57 stale-candidate test active; no duplicate UCI implementation. Beads bgp updated. Next gates: complete #47/#50/#51, resolve duplicate #54/#56, qualify #55/#53 nonpublishing, then UCI owner and UI extraction. No source commits this pass, no merge, release, deployment, router or Core changes.


## 2026-12-04 — upstream/fork performance baseline (Beads hl4252bdf-deyn)

- Exact upstream Dushnilin/tachyon main `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`, fork qualification `3820165767c77011d4fcd39957b8ed8322f09f80`: 90 ahead/0 behind; net diff 12 files, no Rust source changes. Verified Git tree identity: src `ce3c22fadb44d3a7cf80bd4ea463c2a931e26c08`, Cargo.toml `a05f8b0b9da882dc652159ed5a9cee0a329af37f`, Cargo.lock `ff3f8fc6e8b180a8c91dca94054a41285debf305`, build.sh `93c9236625878aa5926f0c1755ef346b548a00e2`, identical openwrt tree and install.sh. Differences are CI/UI/package/test assets. No measured throughput/RAM improvement can be attributed to current integration branch. Draft PRs not merged; product old divergent branch is not comparison baseline.
- Read-only router snapshot via Home Lab: version 2.0.0-rc.5, Core running, MemTotal 494912 kB, MemAvailable 258716 kB, overlay available 30248 kB; per-process listing without explicit column headers. Native health probe failed. No exact live Git SHA established, no matched upstream sample, no A/B result.
- Acceptance: same exact Tachyon Core hash, configuration, Full/Light edition, hardware/firmware, toolchain, rules and controlled local traffic. Validate packaged payload binding first (#47/#50); record package/unpacked binary size, startup, idle/load per-process RSS/PSS/CPU, throughput/latency, DNS p50/p95, configuration compile/reload and UI. Multiple repetitions, report dispersion and baseline/candidate SHA; no live switching without approval. Use staging first. No performance gain asserted, no deployment.


## Independent ARM64 payload audit — 2026-12-04

The four pre-fix ARM64 artifacts were downloaded from GitHub Actions and inspected from their actual package payloads, not just ZIP checksums or `elf.txt` metadata:

| PR / artifact | build-info binary SHA-256 | Extracted APK `usr/bin/tachyon` SHA-256 | Extracted IPK `usr/bin/tachyon` SHA-256 | Result |
|---|---|---|---|---|
| #39 / 15848391345 | `8d5da8c94cc7f7a21668ccbba2d984915015ef0a88e894d653f19163c1856993` | `da2956ad264a33838412941d002159d19b93e3aec5b17ebc68a7265f300f2d17` | same as APK | mismatch |
| #43 / 15849572187 | `08e7ab9073ce8569cb75d440e7154aba46e1c3da8e53d580cd3c2fe0b7094187` | `40a84b3097896bce596db9aaec6234409ed97c8e007bc9698dde96ccf7a3cdfb` | same as APK | mismatch |
| #44 / 15850599819 | `d3a2aa40bdcbb5f28e6f905d1f9dc99e04a1f5ed9a0ac4c6cc04eee167472126` | `085a232e2e28ae43301c1d0bffecf64a79fcc99252fe518f8b71b0dde5740ea0` | same as APK | mismatch |
| #45 / 15850616830 | `69407e5704558e764a261d266bc6ebb0bd43f8f4a78f4904397020a15c7d3c81` | `c5bddb7d164c0c5b6125d8a0e622ec54c780921fba85f17bd76da4e5ec70610d` | same as APK | mismatch |

APK and IPK payloads match byte-for-byte in every artifact, but neither matches the recorded `binary_sha256`. This is a provenance failure even though the corresponding CI runs are green. All four artifacts are quarantined; their embedded `QUALIFIED_FOR_OWNER_DEPLOYMENT` status is not authoritative. Top-level PR comments 7414228506, 7414229202, 7414230091 and 7414231468 record the findings.

Root cause: `build.sh` builds `full light` into one target path; the light build overwrites the path after full APK/IPK packaging. The old ARM64 workflow hashes the final target path rather than the packaged binary. It also names artifacts from `github.sha` while checking out the post-frontend-sync branch HEAD. PR #47 corrects this by selecting `TACHYON_EDITIONS=full`, handing off the exact frontend-qualified source SHA, checking the direct-child generated commit lineage, extracting package binaries from APK and IPK, comparing both with each other and the full target binary, and deriving metadata/ELF evidence from the package payload.

Current PR #47 head is `a411a83e6fb1cd7037729cc8ce23c02e14049f50`; run `47354763600` is active on that head, with Frontend, Rust and ShellCheck/Packager jobs started and ARM64 still gated. The branch's `render.ts` change is whitespace-only relative to qualification base; the frontend preflight checks formatting before running the existing CI script. Keep PR #47 Draft until complete CI and independent payload verification pass. PRs #39/#44/#45 are Draft again pending artifact requalification; do not merge or deploy old artifacts.

Beads chain updated: `yfv -> gxe -> vd2 -> bgp -> eh3 -> mee`; `bgp` depends on #39 and #45, and future UCI/UI package candidates depend on #47. No router, Tachyon Core, DNS, WireGuard, firewall, routing or production configuration changes.

## PR #47 latest exact-head CI correction — 2026-12-04

## PR #47 — latest exact-head CI correction (2026-12-04)

- Current branch/PR head: `346afae3eba0182bdca6320629ff01f08a94805f`; PR remains Draft and mergeable.
- Latest exact-head run: [47355151541](https://github.com/Joka-kun/tachyon/actions/runs/47355151541). ShellCheck/Packager SUCCESS; Frontend CI & Locale Sync and Rust Check/Test are IN_PROGRESS; ARM64 package qualification remains gated. No new ARM64 artifact is available.
- Earlier run `47354763600` on prior head `a411a83e6fb1cd7037729cc8ce23c02e14049f50` was cancelled after the branch advanced; do not use it as qualification evidence.
- The current workflow checks Prettier before and after the existing frontend CI script. The `render.ts` delta is whitespace-only relative to qualification base and is not part of the generated-frontend auto-commit.
- Keep #47 Draft until run `47355151541` (or a newer exact-head run) passes all jobs and a new artifact independently proves source identity, APK/IPK payload equality, package binary SHA and ELF metadata.


### 2026-12-04 14:34 UTC — current PR #47 review notes
- Current PR #47 HEAD `346afae3eba0182bdca6320629ff01f08a94805f`, run `47355151541`: ShellCheck PASS, Frontend CI in progress, Rust unit tests in progress, ARM64 pending.
- `fe-app-tachyon/src/tachyon/tabs/dashboard/render.ts` is source, not generated output. Prettier had only changed two comment indentations; a formatting-only source commit is retained, and `prettier --check src` is now enforced. The file is deliberately excluded from generated.patch and generated-asset commit allowlist; source drift must fail closed.
- The broad CI `git diff -I POT-Creation-Date / PO-Revision-Date` locale guard has a demonstrated false-negative for a substantive body change in the local fixture. PR #51's `withoutLocaleDates` / `writeLocaleIfChanged` and regression tests are the precise fix. After #51 qualifies and is stacked, remove the broad `-I` guard and rely on exact content comparison; do not add another parser.
- PR #50 is stacked on #47 and adds full/light frontend preflight plus `--locked` to build.sh; PR #53 pins `SOURCE_DATE_EPOCH`. Reconcile these before a combined final ARM64 artifact run.
- Keep all pre-fix artifacts quarantined. No router, Tachyon Core or production configuration changes.




## 22. Correction: PR #44 artifact was independently inspected

The earlier note in section 21 that PR #44 artifact `15850599819` had not yet been extracted is superseded. It was downloaded and unpacked from the exact run `47348826446`.

- Artifact name source SHA: `a7dd56fd2fcec7706262a60d407f662321284043`.
- `build-info.source_commit`: `53a645bb5ef660abc680cc0b9676683fb37580c9`.
- Extracted APK and IPK payload SHA-256: `085a232e2e28ae43301c1d0bffecf64a79fcc99252fe518f8b71b0dde5740ea0`.
- `build-info.binary_sha256`: `d3a2aa40bdcbb5f28e6f905d1f9dc99e04a1f5ed9a0ac4c6cc04eee167472126`.
- APK and IPK payloads are byte-identical to each other, but not to the recorded hash. Source identity also differs between artifact name and build-info.

The four-artifact audit is now complete for #39/#43/#44/#45. All four artifacts fail payload-to-metadata binding. Top-level PR comments were added: #39 comment 7414468431, #43 comment 7414469367, #44 comment 7414470295, #45 comment 7414471254. Do not rely on the CI's `QUALIFIED_FOR_OWNER_DEPLOYMENT` string until PR #47 is integrated and a fresh artifact passes independent extraction.

## 23. PR #47 current workflow and locale guard follow-up

- Current PR #47 HEAD `346afae3eba0182bdca6320629ff01f08a94805f`; run `47355151541`: Frontend/Locale and ShellCheck/Packager SUCCESS; Rust Check/Test/Pure-Rust Audit is at musl cross-compilation; ARM64 qualification is gated.
- `render.ts` was normalized in separate source commit `f9863bf59ab208be86eb7689af210cd605fff397`. It is not a generated asset; current workflow correctly keeps it out of generated.patch and the generated-only commit allowlist. The exact-head frontend job passes.
- The earlier run `47352929806` failed because the source file was not yet normalized; `47353874639` and `47354763600` were cancelled during workflow iteration. Do not count those as current-head qualification.
- Separate local Git fixture exposed a false negative in `git diff -I "POT-Creation-Date" -I "PO-Revision-Date" --quiet`: a substantive PO body change was also ignored. PR #51 implements byte-preserving exact header normalization and tests body-change propagation. Remove the broad `-I`/restore guard from the combined workflow after #51 passes; do not weaken the strict unexpected-change guard.
- PR #51 run `47353517308`: Frontend/Locale and ShellCheck/Packager SUCCESS; Rust at ARMv6/ARMv7 package build. PR #50 run `47354065081`: Frontend and ShellCheck SUCCESS; Rust at ARMv6/ARMv7. PR #55 run `47354136039`: Frontend and ShellCheck SUCCESS; Rust at ARMv6/ARMv7. All remain Draft; exact-head recheck required after parent synchronization.


## 2026-12-04 — native Google service filter and Yandex Ads integration

Design only; source baseline 3820165767c77011d4fcd39957b8ed8322f09f80. Read-only router inventory confirmed LastDep Google subscription, auto-refresh 12h, full_tunnel, native DNS pass, running Tachyon; LEGACY_ADS_ACTION=block, LEGACY_ADS_CONDITION=cond_ads_light, option names enabled/name/rule_set/community_subnets. Exact ads entries not yet exported; local openwrt text search did not locate them. No claim of exact migration or coverage.

- Google service compatibility / admission (Beads hl4252bdf-fqh): integrate reusable opt-in service profile at OutboundSource subscription / BalancerConfig membership. Historical generic adapter PR #1 (53ae666) not integrated in current qualification. Preserve raw nodes and other groups; use identity-bound results, last-known-good and explicit unknown state, timestamp only full nonempty checks. Reuse existing subscription refresh scheduling, bounded async checks outside store lock, verify identities before transactional commit. Avoid duplicating scheduler or hardcoding LastDep/account/router. No claims of account eligibility. Prefer reuse of existing native probe primitives; audit adapter before port.
- Google domain routing (hl4252bdf-w4q): existing TrafficCondition and RoutingSection, community/local .trs, routed DNS. Separate AI, identity and ordinary Google; do not blindly import generic clients6.google.com or auto-expand google_services. Preserve owner-configured choices, test actual compiled route/DNS order. Current Google reported working; no live changes.
- Yandex Ads (new Beads hl4252bdf-tkmf): existing block section/cond_ads_light, exact rule_set/community_subnets inventory and exceptions required first. Native routing block is baseline for Full/Light; Full supports adguard-hosts, Light does not (Cargo.toml). Optional DNS NXDOMAIN via existing adguard_hosts compiler only when needed and derived from same canonical list, not a separately maintained list or extra daemon. Check DNS exceptions vs route block precedence and shared domains; no blanket Yandex domain blocking or HTTPS interception. DNS cannot distinguish ads from content on same host.
- UI: subscription/service filter settings and existing routing/conditions; status only on dashboard, no separate app. Existing updater/transaction/config compiler; no additional permanently running process. Acceptance: idempotent migration, positive/negative domain fixtures, DNS A/AAAA, IPv4/IPv6, cached IP/direct route, Google partial/empty/stale results, no changes to Global group, Full/Light and disabled. Measure CPU/RSS and DNS latency. Preserve original Tachyon Core, no router/merge/deployment changes.


---

## 24. Transaction lost-update reproduction and compatibility persistence audit (2026-12-04)

### Confirmed regression
- Diagnostic PR #57, run 47354593425: Rust 780 passed / 1 failed. Test test_stale_candidate_cannot_silently_erase_committed_edit failed at src/transaction.rs:1159; expected "first committed edit", actual "baseline label".
- Two candidates were cloned from the same baseline. Candidate A changed a section label and committed. Candidate B changed disable_quic_mode and was then accepted, restoring the baseline label. This proves a lost update in live RouterStore state.
- The test's persisted-store and Core-config assertions occur after the first failed assertion and were not reached. Add separate checks or reorder assertions before claiming disk/Core divergence. Frontend job failure on dashboard/render.ts formatting/generated-file drift is unrelated; no ARM64/package job. PR #57 remains Draft and must not be merged.

### Transaction and generation ownership
- transaction::commit_transaction_boxed_in_history_dir acquires the global commit lock only after callers have constructed raw RouterStoreData candidates. It has no expected-generation check, so serialized commits still accept stale snapshots.
- AppState::save_locked increments store_generation when persisted bytes change. reload_from_disk bumps while holding the data write lock. CoreManager's memory-only section update calls sync_from_store_to_json_and_cache while holding the data write lock, drops the lock, and only then bumps generation. Move the bump into the same write-lock critical section; otherwise a cache lookup can observe changed state with the old generation.
- Candidate partial-edit callers include API CRUD/settings/sections/conditions/sources/balancers/groups/servers/profiles/schedules/guest mode/Telegram; Smart Detect batch/remove; CoreManager subscription refresh, select_section_node, register_warp_source and set_device_rate_limit; UBUS CLI route save, Telegram settings, watchdog and UCI-to-Rust import. Full replacement paths include explicit config import, known-good restore, config-history rollback and UCI rollback; preserve their intentional replacement semantics.
- Some callers already propagate transaction errors (API helper, Smart Detect, subscription refresh, UCI HTTP sync); others ignore them: CoreManager component_action and known-good restore, UBUS Telegram commits, watchdog commit and UCI rollback. Review each caller before changing semantics.

### JSON/UCI compatibility persistence
- persist_json_sections is a void helper. It ignores create_dir_all, JSON write and legacy UCI write failures; it updates LAST_UCI_MTIME_NS after the attempted UCI write even if the write failed.
- set_json_sections_snapshot, sync_from_store_to_json_and_cache, sync_section_user_domains_to_json and sync_smart_detect_exclude_to_json have no error channel. Cache setters/getters silently ignore/convert poisoned RwLock state. API commit_and_sync and Smart Detect post-commit mirror sync therefore cannot report compatibility persistence failures.
- UCI import returns an error for transaction commit failures, but several pure-Rust UCI mutation paths discard sync_uci_to_rust_store_inner errors. Other paths explicitly return an error; preserve that distinction while making failure reporting consistent.
- CoreManager language save and UBUS language/lite-mode/Telegram/watchdog paths include ignored save or mirror persistence results. A failed disk write can leave in-memory state changed while disk/cache/mmtime bookkeeping is stale.

### Minimal correction direction — not implemented
1. Add a consistent store snapshot API that clones RouterStoreData and captures store_generation while the same read lock is held.
2. Add a checked commit/edit path that verifies the expected generation under the data write lock after acquiring the existing commit lock and before publishing Core/store changes. On conflict, return a typed stale-snapshot error; do not write Core config or persistent store.
3. Migrate partial-edit callers to checked snapshots or a mutation closure over the latest state. Keep explicit full-replacement/import/rollback semantics in a clearly named API; do not silently make every raw replacement a merge.
4. Move every generation bump into the same data write-lock critical section as the mutation. Direct writers that fail persistence must either roll back the in-memory mutation or surface a partial-persistence state and bump/invalidate generation consistently.
5. Make JSON/UCI persistence return structured, observable outcomes. Fault-inject JSON and legacy UCI destinations separately; test partial success, failure, recovery/retry, and ensure LAST_UCI_MTIME_NS/cache receipts advance only after the relevant write succeeds.
6. Coordinate with Beads hl4252bdf-asj and blocked hl4252bdf-eh3. No production edits until the full caller inventory and intentional replacement semantics are reviewed.

No production code, Core, router, DNS, WireGuard, firewall, routing or deployment changes were made in this audit.


## 2026-12-04 — Google/Yandex deeper integration seam review

Exact baseline 3820165767c77011d4fcd39957b8ed8322f09f80. This supersedes earlier recommendation to own Google membership in BalancerConfig. Design only, no source or router change.

- Google membership belongs to existing OutboundGroup (store.rs:3229+) rather than OutboundSource (raw nodes) or BalancerConfig (selection algorithm). Native seam config_gen.rs:22288 build_outbound_group_map_with_outbounds, after existing apply_server_filter_spec before map.insert. Callers: PreparedSources::build 15480, compile_core_config_with_rt_dir 16062, build_all_section_balancer_caches_with_prepared 23253. Candidate map must share exact identity resolution across raw and effective graph (tag dedup and context changes); no tag/name-only authorization. Optional profile ref/identity state, keep feature off by default, avoid exposing raw identity inputs or credentials. Prefer no persistent duplicate regex list. Keep Global/manual groups untouched.
- Strict semantics require additional audit of resolve_section_outbound 22386+: dashboard narrowed-empty ignored at 22466; balancer filtered-empty returns original candidates 22733, pool-empty fallback 22751; priority tiers can reference other groups, fallback_section can append members, selector unions candidates and balancer members. Empty candidates can become direct at 22687-22690/22900-22907 unless explicit fail policy. is_fail_closed_section removes direct but does not establish that every nested member is admitted. UI cache mirrors fallback 23398/23416; resolve_section_allowed_member_tags_with_prepared 15544 and final Core graph must agree. Require explicit managed section references, fail policy and end-to-end closed membership through selector/priority/fallback; use last-known-good only for unchanged identity and bounded freshness; distinguish unknown/empty/reject. Do not blanket-change default behavior.
- Reuse existing Core probe first: ubus_bridge.rs:18290 handle_probe_outbound_url_batch uses /tachyon/delay-batch (chunks 24), fallback GET /proxies/{tag}/delay; delay only, not service semantics. core_mgr.rs:5000 probe_single_node_rtt falls back to TCP connect to node endpoint, unsuitable as compatibility proof. ubus_bridge.rs:17141 service_http_outcome + 17229 service_probe_curl_args + 17459 probe_service_target provide strict HTTPS completion and explicit proxy/no direct fallback; reusable after extraction if necessary, presently IPv4-only and section/proxy-based, not proof of exact leaf identity. BalancerConfig has testing_urls/multi_url_strategy/health_urls, but build_balancer_outbound 22993 emits single testing_url; multi-url fields appear in cache, not established native behavior. First characterize real Core API with exact binary fixtures; avoid new runner if sufficient. If semantic checking required, reuse HTTPS probe via bounded isolated per-leaf path; no credentials/account eligibility assertions. Reuse subscription refresh scheduling/transaction after fetch, not blocking store locks or compile. 
- Historical provider_admission.rs at 53ae666 (PR #1) restricts identity to independent VLESS without detour, binds resolver/direct context, computes regex list and post-mutates specific AUTO/selector tags, launches external helper. Preserve proven state/partial-results semantics, do not port whole adapter blindly; native group seam avoids two membership sources. Need exact identity canonicalization incl transport/resolver/detour, scoped snapshot and stale-response rejection. 
- Yandex: TrafficCondition store.rs:2288 has rule_set, domains, exclude_domains, user_subnets, exclude_subnets. Existing cond_ads_light / action block inventory known; exact local rule bytes and exceptions still unavailable (desktop VPN tree search 56 files no cond_ads_light match). Use this native condition + RoutingSection block, before catchall as compiled/tested; no new backend. Full AdGuard optional same canonical domain list with explicit precedence (static hosts, DNS exceptions, A/AAAA, FakeIP) and no duplicates; Light lacks adguard-hosts. DNS cannot distinguish same-host content/ads; no blanket domain/IP/CIDR block. Verify imported entries, exact/suffix semantics, user overrides, ordinary Yandex services, cached IP and IPv6, no accidental DNS bootstrap denial.
- Acceptance: Core check exact generated config; fixture groups disabled, all pass/reject, partial/unknown, duplicate tags, same name changed credentials/endpoint, expiry, user edit during probe, empty group, priority/fallback/selector, unaffected Global and dashboard parity. Native API proof of per-leaf path and service outcome; DNS/route fixture positive/negative domain matrix Full/Light; A/B RSS/CPU/DNS p95 and count of processes/reloads. No live switch; router/Core untouched. Beads hl4252bdf-fqh, hl4252bdf-w4q, hl4252bdf-tkmf. Next: read-only export of exact legacy ads policy and offline native Core capability qualification, then minimal isolated PR. 


### 2026-12-04 — recover malformed CI and synchronize edition branch

- Exact failed runs #47 47356893401 and #50 47356908805 completed failure with zero jobs. Source inspection revealed malformed duplicated YAML, not a Rust regression: #47 at 3671fd1557b59010270f2f1756b19c0165ea3c93 contained 1076 split lines and five copies of product_arm64, #50 at 43f7e48784625d5fa2176377d03cc83a2bc313cb contained 1177 split lines and five copies. Restored first complete intended #47 workflow, removed malformed trailing duplicates (729 lines), verified one each of rust/frontend/shellcheck/product_arm64 and retained exact source/lineage, tested_source_commit, APK/IPK byte identity and package SHA/ELF guards. No broad git diff -I remains. Non-force expected-SHA commit b16c6ca86b41e18d3c86a385bef5dc4082a4b68c, 347 split lines. New exact run [47357540720](https://github.com/Joka-kun/tachyon/actions/runs/47357540720) has real jobs: ShellCheck & Packager SUCCESS, Rust/Frontend in_progress. GitHub accepted workflow, complete CI/artifact proof pending. Do not equate removed duplicated YAML with runtime size reduction.
- #50 concurrently advanced to d1b5821c30d6543427a953d8046e743f940b83d8. Published non-force two-parent branch sync d248544440c466c6518aaf9ec0b9969aa857f437 from exact repaired #47 tree plus existing child build.sh/test blob SHAs and 17 added workflow lines. Compare against repaired parent: 0 behind, exactly ci.yml +17/-0, build.sh +22/-5, tools/test_openwrt_pkg.py +57/-0. Both PRs mergeable=true, Draft. New [47357617354](https://github.com/Joka-kun/tachyon/actions/runs/47357617354) pending at observation; not yet qualified. No PR merge into product, no force push.
- #51 source head 858a5979f745cf042b7e3ce555d1a9dc2c799b2d run [47353517308](https://github.com/Joka-kun/tachyon/actions/runs/47353517308) completed SUCCESS all four jobs. Its source-level exact locale normalization is not yet incorporated into #47; old package provenance remains HOLD. Strict nonqualification diff on #47 may reject timestamp churn until #51 is incorporated. Integrate exact reviewed locale scripts in the combined qualification branch after #47 stabilizes; avoid reintroducing broad line ignore or cancelling active CI repeatedly. #52 code run 47353153447 SUCCESS; #56 run 47354939688 Rust/Frontend/ShellCheck SUCCESS, ARM64 still running; #54 duplicate formatting failure. #57 lost-update regression confirmed, not merged; prioritize checked snapshot/edit API after inventory and coordinate asj/0fvm. Beads bgp and 2is8 updated. No Core, router, deployment, release or production changes.


### 2026-12-04 14:48 UTC — обязательная резервная копия перед обновлением

- Draft PR [#58](https://github.com/Joka-kun/tachyon/pull/58), Beads hl4252bdf-cehc depends on hl4252bdf-8u92 (#56). Code e9649a49814f1d03963c67a62443e0dc78f25038, parent 564da599c87c96dcc2870be4d8e2bf481f173c47. Exact compare only src/updater.rs +69/-14; no dependencies.
- Audited snapshots, platform, core_mgr, updater, ubus_bridge and api source at parent. Both updater install paths discarded nested spawn_blocking backup result. Shared create_required_backup now propagates JoinError and backup error, cleans staging and returns existing component_error_payload before service stop/binary swap. Retain backup-enabled + existing regular file condition, first install and disabled semantics. Tokio fixture tests failure on data_dir regular file for both components, source unchanged, recovery succeeds. Fixture unexecuted locally (no Rust toolchain); CI [47357597291](https://github.com/Joka-kun/tachyon/actions/runs/47357597291) active. End-to-end install fault injection still required.
- Separate source findings: updater automatic rollback discards result, writes old version marker and reports rollback even on failure; edition marker/pkg DB can disagree after rollback. core_mgr component_action also pre-backs-up before dispatch and ignores result; map actual entrypoints before eliminating duplicate work. read_backup_meta checks presence only, not integrity. Failed meta.json write after binary rename can invalidate old backup; simultaneous callers can interleave metadata and binary. Single-file atomicity is not a transaction. Evaluate existing component-job ownership/serialization and content-addressed staged backup with one durable manifest pointer only after storage/migration/compatibility audit. No extra DB or service. Check inaccessible path vs absent (is_file suppresses errors).
- #54/#56 overlap, prefer #56 subject to qualification; do not integrate both. #47/#50/#45 runs 47356893401/47356908805/47356921335 failed; later heads advanced, recheck exact-head CI. #57 diagnostic lost-update reproduction remains P0 state-owner work.
- Next: verify current provenance CI and quarantine gates, qualify backup stack #52/#56/#58, then fix truthful rollback outcomes with tests and investigate concurrent backup publication/metadata recovery. Continue #57 generation-checked transaction design separately. No merges, actual Core changes, router modification, release or installation.


## 2026-12-04 — native policy characterization PR #62

- New Draft [PR #62](https://github.com/Joka-kun/tachyon/pull/62), exact source `e0864534c6b97c8dc5a2b104c95b73c3a647e29c`, base `3820165767c77011d4fcd39957b8ed8322f09f80`. GitHub compare exactly src/config_gen.rs +144/-0; test-only.
- Three synthetic fixtures: native OutboundGroup membership isolation and empty-result preservation of raw/global groups; characterization of existing resolve_priority_balancer_named_tiers widening via unrelated priority pool; local ads ruleset registration/block before catchall and disabled section. No production rules or subscription credentials. The priority test documents baseline behavior, not desired strict admission semantics; future opt-in path must reject expansion outside eligible identities.
- CI [47358532223](https://github.com/Joka-kun/tachyon/actions/runs/47358532223) in_progress at observation, no passed tests claimed. Require full/light Rust qualification and exact generated graph parity. Local toolchain unavailable in earlier work; no local Rust run this pass.
- Parallel #60 checked subscription transaction and #61 Smart Detect transaction changes now open; avoid competing refresh merge implementation. Integrate future qualification result via checked transaction path after review. Exact native Core per-leaf semantics, identity mapping and fresh approved policy export remain prerequisites. Existing ads rule bytes still missing; synthetic fixture is not migration.
- Next: qualify #62; if baseline assumptions fail, correct fixture from observed generated config. Then opt-in OutboundGroup membership state, strict section/priority/fallback/selector intersection and UI parity, using existing native probe if proven sufficient. Keep original Core and router untouched. Beads hl4252bdf-fqh, hl4252bdf-w4q, hl4252bdf-tkmf. No production changes, merge or deployment.


### 2026-12-04 — canonical durable writer and shared checked transaction review

- #56 run [47354939688](https://github.com/Joka-kun/tachyon/actions/runs/47354939688) completed SUCCESS all four jobs, source 80c04acf218ce0eb02139bdb924c388417a200f3. Compared exact source to current head 564da599c87c96dcc2870be4d8e2bf481f173c47: only four PO/POT timestamp header updates. Canonical durable streaming writer with rename-failure and platform tests. Verified no open PR used #54 branch as base; closed duplicate [#54](https://github.com/Joka-kun/tachyon/pull/54) without merge, review comment 7414981467, preserved branch/history. #56 remains Draft, integrated-stack CI and corrected package provenance still HOLD. Beads f4dh/8u92 updated; #58 depends on #56, its prior run 47357597291 failed Rust formatting, Frontend/Packager passed. No source or runtime writes.
- Reviewed #60 subscription (observed head b7d77934463fce9e96c5e718cbc136340c35be63) and #61 Smart Detect (4047cf12bf31a0d47c8743aa43d95ac1c29ffc0a). Both duplicate ExpectedStore generation+exact compact JSON bytes and commit_transaction_checked in transaction.rs. Use a single shared implementation after #60 formatting/qualification; #61 should retain only Smart Detect callsites and unique nested unversioned mutation/ABA regressions. capture must be available in Light for subscriptions (do not retain Smart Detect-only cfg). Both verify before compile and under data write lock before publication; #60 also moves memory-only generation bump under lock and updates accepted attempt timestamps. #61 still syncs precomputed sync_list after commit, so postcommit mirror race and ignored persistence errors remain separate eh3 work. Need complete partial-writer migration, explicit full replacements, measured serialization/lock/RSS cost. No global lost-update fix claim. #60 run 47358202126 formatting failure at observation. Review posted https://github.com/Joka-kun/tachyon/pull/61#issuecomment-7414987042; Beads 0fvm updated. No second shared API or new PR created.
- #47 head observed 22a14801cf7836d035084f6a327c310b3546d3f8, run 47357803615 on 93ae6a903bccde941fba9de3df57c5804c608438 ShellCheck/Frontend PASS, Rust pending. #50 observed head 4f14ee0caaa5b6b26d175bc0f9e03f1592a7b47d, run 47357617354 on d248544440c466c6518aaf9ec0b9969aa857f437 ShellCheck/Frontend PASS, Rust pending; parent moved again, PR mergeable=false. Do not repeatedly cancel CI; reconcile stable exact heads. #51 all4 PASS, ready for review, source helper still must be reconciled with provenance stack. #52 all4 PASS, old package evidence HOLD. Next: finish package provenance proof, review/qualify #58 and #60/#61 common API, then JSON/UCI owner and UI, no merge into product, release, install, deployment or router/Core changes.



## 24. Extended artifact audit: PR #51, #55, #56 and #50

### PR #51 — locale idempotence
- Run `47353517308`, artifact `15853627056`.
- Extracted APK/IPK payload SHA-256: `138d61f5b3c9707e259dea569e27a3463bd1bcc55606d4afe67b47da5cd76fa4`.
- `build-info.binary_sha256`: `e824e3d8e5a9692062df9c40c615860e832835121fd58ae268bf8e2ddd81dbcb`.
- Mismatch. Source-code CI passed, package provenance did not. PR comment: `7415026141`.

### PR #55 — fresh output-directory isolation
- Run `47354136039`, artifact `15853538184`.
- Extracted APK/IPK payload SHA-256: `bf99802ff837e29491a683afcf27677be757f2c1bddf426e12ebce483fce642e`.
- `build-info.binary_sha256`: `b591595ef3cf99a0194e0e4f5b361c7346017d5b1ba2eb2bb5244dcab9b90b89`.
- Mismatch. Source-code CI passed, package provenance did not. PR comment: `7415026957`.
- Release workflow compatibility reviewed: each architecture matrix job runs on a fresh runner and invokes `build.sh` once, with a fresh `dist/release-final`; the guard does not break the current release workflow contract.

### PR #56 — shared durable atomic writer
- Run `47354939688`, artifact `15851709330`.
- Extracted APK/IPK payload SHA-256: `dd236f43460fdcc505cb72ca4533d2e358729aa101f12d33938ef05fda4d59cf`.
- `build-info.binary_sha256`: `fbc3633f88dedd52569a36511ed8aed3425de9ff8c1fea8913fe9ed64f0a5a28`.
- Mismatch; artifact name source SHA `80c04acf...` differs from `build-info.source_commit` `564da599...`. Source-code CI passed, package provenance did not. PR comment: `7415027778`.
- Code review: helper writes to a unique sibling temporary file, hashes during stream copy, applies executable permissions before sync, calls `sync_all`, atomically renames and best-effort syncs the parent directory. No new dependencies; regression tests cover partial-write failure and changed source. Earlier formatting failure on `93f15c2` was fixed by `7f9ed9d9`; later run `47354939688` passed all jobs.

### PR #50 — full/light identity and locked builds
- Run `47354065081`, artifact `15852233188`, exact run source `add0773e450440c6f176b1e2e858d76fc9d2129f`.
- Extracted APK/IPK payload SHA-256 and `build-info.binary_sha256` both equal `501e7a48a4d9b2df4e30b3d29c147c79b75b60000228dcb40d835e3dfbfb308e`; artifact-name source SHA and `build-info.source_commit` also match.
- This is a valid artifact for `add0773e` only. PR #50 has since advanced to `4f14ee0caaa5b6b26d175bc0f9e03f1592a7b47d` after parent synchronization and generated locale metadata updates; it is not current-head qualification. PR comment: `7415028650`.

## 25. PR #47 workflow recovery and current qualification

- Duplicate YAML job blocks caused several runs to fail before any jobs were provisioned. Commit `b16c6ca86b41e18d3c86a385bef5dc4082a4b68c` removed the duplicated blocks and restored a single valid workflow structure.
- Current source workflow commit `93ae6a903bccde941fba9de3df57c5804c608438`; generated frontend commit `22a14801cf7836d035084f6a327c310b3546d3f8`.
- Run `47357803615`: Frontend/Locale and ShellCheck/Packager SUCCESS; Rust job at musl cross-compilation; ARM64 package job pending.
- The workflow no longer uses `git diff -I` to suppress locale changes. Timestamp metadata changes are explicit and cannot hide body translations. The prior broad-filter false-negative finding is superseded by this removal.
- The dashboard `render.ts` formatting normalization is committed separately at `f9863bf59ab208be86eb7689af210cd605fff397`; it is not treated as generated output.
- PR #51's exact locale-header normalization remains a useful idempotence improvement to reduce timestamp-only churn, but is no longer a prerequisite for the PR #47 safety guard.

## 26. PR #55 / #56 design review

- PR #55 fresh-output guard is compatible with the current release workflow: matrix jobs use isolated runners and one `build.sh` invocation per target. It intentionally rejects stale reserved release artifacts rather than silently mixing them with new output.
- PR #56 consolidates durable atomic writes rather than adding a second snapshot-specific temp-file implementation. It reuses one helper, verifies bytes while streaming, preserves executable mode, syncs and renames atomically, and has no new dependencies.
- Both source-code PRs passed all CI jobs in their recorded runs, but their old-workflow ARM64 artifacts remain quarantined as documented above.


### 2026-12-04 14:56 UTC — verified automatic rollback bound to current backup

- New Draft PR [#64](https://github.com/Joka-kun/tachyon/pull/64), Beads hl4252bdf-9scp depends on hl4252bdf-cehc (#58). Initial source bdb315367cb77ca04cede9b61ff078464678ef7c; corrected/synchronized head c88ab0c595d243f9a0742765f16308b8fc6af252 on exact latest observed #58 parent ff7c83686228c696e34ef5e476b8cf623a6a5b12. Non-force expected-SHA branch sync preserved parent generated locale assets. Compare: 0 behind, two files only src/snapshots.rs +36/-2, src/updater.rs +89/-38. No dependency or service.
- Source issue: install_core_binary_release ignored rollback result, unconditionally wrote old version marker and ignored restart result. It also read mutable backup metadata at rollback time, potentially restoring unrelated prior backup. create_required_backup now returns existing BinaryBackupMeta; automatic rollback uses captured receipt (SHA256/size), shares rollback_binary_from_meta with manual path. No new copy algorithm. No automatic rollback without a receipt from this update (including backup disabled/first install). If backup is overwritten with another binary, reject before publishing destination. Old version marker written only after verified restoration; errors logged. Separate rollback_status values not_attempted, failed, binary_restored_restart_failed, binary_restored_started; success remains false for failed update, latest_version is target, changed reflects binary replacement only. Do not equate start Ok with complete network health.
- Regression fixture: create backup v1, overwrite backup with same-length v2, v1 receipt rejects and leaves target intact, v2 receipt restores exact bytes. Static source reviewed; Rust toolchain unavailable locally, fixture not executed. Initial CI 47358790784 ShellCheck/Packager SUCCESS; Rust failed rustfmt (job 145130370960), no Clippy/unit tests; corrected exact formatting and inherited parent formatting fix. Run [47358987943](https://github.com/Joka-kun/tachyon/actions/runs/47358987943) pending at observation. Keep Draft pending full CI and staged update/restart fault injection.
- Limits: APK DB, edition markers, installed-build manifest, runtime version cache and actual Core health are not a single transaction. Current rollback receipt protects bytes, not concurrent ownership of the entire update. Existing backup binary+meta pair remains non-atomic across crash. Next audit shared component job lock and state/metadata publication, verify exact version/edition identity and package manager behavior before consolidating duplicate pre-backup calls. No extra DB or services; retain manual rollback compatibility.
- Queue: #60 subscription checked transaction, #61 Smart Detect checked transaction, #62 native Google/Yandex integration fixtures, #63 installer TLS verification are already open; do not duplicate. #51 ready, run 47353517308 SUCCESS per previous verified checkpoint. #47/#50 moving heads still require final provenance/combined CI; old artifacts HOLD. #54/#56 duplicate alternatives; #52/#56/#58/#64 stacked backup path. No merge into product, release, actual Tachyon Core changes or router deployment.


## 2026-12-04 — reusable native URL probe boundary PR #65

- New Draft [PR #65](https://github.com/Joka-kun/tachyon/pull/65), code `b25ad7fe84f18bc991140ff79468367f8630ddf3`, base `3820165767c77011d4fcd39957b8ed8322f09f80`. GitHub compare exactly core_mgr.rs +62/-0, ubus_bridge.rs +3/-50. No new dependency.
- Extracted existing handle_probe_outbound_url_batch transport block into CoreManager::probe_outbound_url_delays(self: &Arc<Self>, targets, target_url, timeout_ms). UBUS still owns target collection, display metadata, sorting and response schema. Preserved 24-target chunks, timeout clamp 1000..10000, native POST /tachyon/delay-batch, individual GET /proxies/{tag}/delay fallback only if batch response unavailable, missing/zero result handling. No direct TCP fallback or telemetry mutation. Do not equate positive delay with Google service/account eligibility. This is a preparatory boundary, not a feature implementation or proven improvement in throughput.
- [CI 47359231337](https://github.com/Joka-kun/tachyon/actions/runs/47359231337) in_progress at observation, no local Rust execution. #62 baseline run 47358532223 still in_progress; ShellCheck & Packager and Frontend jobs success, Rust running when checked. No test PASS claim beyond completed jobs.
- Integration sequencing: #44/#45 modify diagnostics/bridge and #60 subscription transaction; recheck diff/rebase and exact-source CI after authorized integration. Do not duplicate #60 checked transaction. Next qualify native Core URL API response semantics and per-leaf path, then implement identity-bound opt-in OutboundGroup membership with strict nested priority/fallback/selector intersection and dashboard parity. Exact Yandex ads rules remain unavailable; no fabricated list or live export bypass. See tasks hl4252bdf-fqh, hl4252bdf-w4q, hl4252bdf-tkmf.
- Core, upstream, working router unchanged; no merge, release or deployment.


### 2026-12-04 — checked REST settings/sections candidate (#66)

- Source inventory on #60 exact source c29a27167e8f893325ae576043d93b2fe2bcf8bd: src/api.rs contains 30 dispatch calls to commit_and_sync (including 3 full replacement calls: PUT/store or wizard, profile restore and raw restore; 27 partial or legacy-import calls). Do not apply snapshot CAS indiscriminately to explicit replacement paths. Restore currently changes compatibility snapshot/certificates before transaction validation and ignores pre-restore snapshot error; requires separate staging/rollback design. No claim of restore fix.
- New Draft [PR #66](https://github.com/Joka-kun/tachyon/pull/66), source [3b33951](https://github.com/Joka-kun/tachyon/commit/3b33951bc54d994e9492be0ad8b178d9969a37cf), parent c29a27167e8f893325ae576043d93b2fe2bcf8bd (#60). Exact compare only src/api.rs +75/-6. Reuses existing ExpectedStore/commit_transaction_checked; one capture_partial_edit under a data read lock returns expected plus boxed candidate, one checked helper retains source=save and calls shared sync_committed_store after successful commit. Migrate settings/save (+agent/v1/config/set alias), sections/save, sections/delete. Keep existing HTTP 400/error envelope and no blind retry; 24 partial/import calls and 3 replacement calls remain unchanged. Preserve launcher/reload success behavior. Mirror clone/sync race and ignored persistence errors remain separate eh3; no full concurrency or REST contract qualification claim. Regression test changes independent section label and generation after capturing candidate, asserts conflict, live label survives, persisted bytes unchanged. No local Rust execution; CI [47359521696](https://github.com/Joka-kun/tachyon/actions/runs/47359521696) active. Parent #60 advanced to 94b26b17728123585d1dce94c75e6f2b21d05624; compare exact parent changes only four PO/POT date headers, PR #66 mergeable=true, Draft. Beads 0fvm updated. 
- #47 run 47357803615 Frontend/ShellCheck PASS, Rust pending at observation; head 22a14801 differs from tested 93ae6a9 only four date headers. #50 run 47357617354 Frontend/ShellCheck PASS, Rust pending; parent conflict remains after advance, wait for stable exact CI before branch reconciliation. #51 source helper not merged into #47. #60 and #61 active CI; shared primitive consolidation pending, do not port duplicate transaction.rs. #64 automatic rollback and #65 native CoreManager URL probe already active; no duplicate implementation. Prior #54 closed unmerged, #56 canonical. Next: qualify #60 and #66, migrate remaining partial callers in batches, preserve explicit full replacement semantics, measure serializer/lock costs, coordinate #61 and eh3. No production/router/Core change, merge, release or deployment.



## 27. PR #47 generated-frontend artifact contents

Artifact `15852478243` from run `47357803615` was downloaded and inspected. Its SHA256SUMS file validates. `source-commit.txt` is `93ae6a903bccde941fba9de3df57c5804c608438`; `generated.patch` changes only `POT-Creation-Date` and `PO-Revision-Date` in four PO/POT files (frontend POT, Russian PO, LuCI Russian PO and LuCI POT). No translation body, contract or built frontend bundle changed. The frontend job's exact package-source output is `22a14801cf7836d035084f6a327c310b3546d3f8`.

The current workflow deliberately keeps these metadata changes explicit instead of suppressing diff hunks, so substantive translations cannot be hidden. The cost is timestamp-only generated commits; PR #51's idempotence helper is a useful follow-up to remove that churn. At 14:58 UTC, run `47357803615` remains in Rust ARMv6/ARMv7 build; no ARM64 package artifact is available yet.



## 28. PR #53 release timestamp review

PR #53 changes only the existing release build step: it verifies `git rev-parse HEAD == TACHYON_BUILD_COMMIT`, derives `SOURCE_DATE_EPOCH` from the commit's committer timestamp, validates it as numeric and exports it before invoking the existing `build.sh`. Both `tools/build_openwrt_pkg.py` and `tools/build_entware_pkg.py` already consume `SOURCE_DATE_EPOCH`; no new packaging implementation or dependency is added.

- OpenWrt regression test rebuilds after changing source-file mtime and expects identical APK/IPK bytes; changing epoch must change package metadata; restoring epoch restores original bytes.
- Existing Entware tests already fix `SOURCE_DATE_EPOCH` and compare repeated tarball bytes.
- CI run `47353943397` passed on code commit `4ff3b4c448b7bc6e5ea9a9205dea7feb790970d3`. Current PR head `84494a6992a7fa336cac7ea48ae6356553a1ba90` is a generated locale timestamp-only [skip ci] commit.
- No real release matrix was run; keep Draft until a controlled tag/workflow-dispatch dry run confirms every architecture and both package families use the same epoch.


### 2026-12-04 — reconcile checked REST with consolidated subscription/Smart Detect

- Exact #66 run 47359521696 on 3b33951bc54d994e9492be0ad8b178d9969a37cf: Frontend and ShellCheck/Packager SUCCESS; Rust failed Check formatting, ARM64 skipped. Read raw job 145132985390: only api.rs assertion multiline and inherited core_mgr.rs:6050 expected.ensure_current formatting differences; no Rust tests executed in this run.
- Published non-force two-parent synchronization [2f721d32](https://github.com/Joka-kun/tachyon/commit/2f721d32b14966d3a9f431caab502296a636bf4b) on #66 from child 64f6d805c0a6900900ffd01c14ebfc2905e4b2ad and #60 f895202f05c76268261fb9a576fb68f20dc35dc3. Parent contains consolidated subscription + Smart Detect shared ExpectedStore and corrected core_mgr formatting; parent api.rs blob identical to original #66 base. Child REST code retained, exact rustfmt assertion correction only. GitHub compare vs latest parent: 0 behind, exactly src/api.rs +78/-6. PR mergeable=true, Draft. New CI [47360078480](https://github.com/Joka-kun/tachyon/actions/runs/47360078480) active; no qualification claim. Beads 0fvm updated. No new dependencies/PRs. #60 run 47359602326 on 2051a7a6a29cb392d13941d151ae294b21aca19c frontend/shell PASS, Rust ongoing at observation; current f895202f differs only four locale date headers by compare. #61 independent run 47358048035 ongoing; do not close before combined result. Remaining 24 partial REST calls, JSON/UCI mirror errors, explicit restore side effects and serializer cost remain open. Avoid further migration until shared base tested.
- Package evidence: ROADMAP records older #50 run 47354065081 artifact 15852233188 independently verified exact payload/source binding, not current-head acceptance; seven other old artifacts quarantined. #47 run 47357803615 and #50 run 47357617354 Rust ongoing, frontend/shell PASS at observation. Do not repeatedly cancel active CI or force branch updates. #50 needs stable parent reconciliation after result. Next: qualify #60/#66, retire duplicate #61 only after integrated proof, then extend REST incrementally and continue compatibility owner eh3. No merge into product, release, install, router or Tachyon Core changes.


### 2026-12-04 15:01 UTC — shared in-process binary lifecycle admission

- New Draft PR [#67](https://github.com/Joka-kun/tachyon/pull/67), Beads hl4252bdf-hyyi depends on hl4252bdf-9scp (#64). Initial source f9cecdeee2f23304a151e3bd125610cae9cef546, exact base #64 409c0de445a98cbf933b7253e6cd3851811e5ff7. Compare exactly src/updater.rs +124/-24, src/core_mgr.rs +20/-1. First run 47359922464 ShellCheck/Packager SUCCESS; Rust failed at formatting only (job 145134409320), no tests executed. Applied exact rustfmt change in 9c28a15ed70c145acc97f149e2eb0ac058a6e77b. Recheck new CI, no new dependencies/services.
- Source inventory: updater start_component_action and run_component_job directly dispatch release installation; switch_edition (spawned) and switch_edition_cli directly invoke both installers, previously write preferences before job creation. REST /api/components/action and UBUS fallback directly call CoreManager::component_action (manual backup/rollback, stop/restart/reload, set_variant and legacy pre-backup). Existing AUTO_UPDATE_IN_FLIGHT/LIST_UPDATE_IN_FLIGHT protect only respective schedulers, not all binary lifecycle operations. Component job IDs were component/action/second and could collide on status/log/staging.
- Reuse AtomicBool + existing RAII ResetBoolOnDrop, nonblocking admission before actual install spawn and edition preference writes, move guard into async worker. Direct CoreManager binary action admits through same owner except read-only check. Background fallback calls CoreManager without holding an install guard, avoiding recursive acquisition. One install predicate drives both admission and dispatch; preserve install_version tag only, existing aliases. Busy returns explicit failure; no queue. Job IDs reuse existing crypto_gen::generate_hex(8) and bounded sanitized action (24 chars, <=80 chars with fixed prefixes), reduce same-second collision risk. Existing status schema otherwise retained.
- Added local flag test (duplicate rejected, release allows retry), install predicate aliases and same-second job ID/sanitizer checks. Local Rust unavailable; CI compilation and tests pending. Need real concurrent dispatch/backup/edition fixture, verify frontend/job ID consumers, check cancellation while spawn_blocking is running and cross-process CLI/package manager exclusion. This is an in-process admission guard, not a transaction across files or a cross-process lock; direct stop/start/reload outside component_action and background network actions remain out of scope. Busy response compatibility and false success in manual rollback still need verification. Avoid claiming all updates serialized or performance improved.
- #54 duplicate closed since previous checkpoint; #56 remains canonical candidate. #64 current parent code may advance; recheck before integration. #60/#61/#66 cover checked state transactions, #62/#65 policy/probe, #59/#63 installer integrity; no duplicate implementation. Existing package artifacts quarantine applies; no merge/release/router/Core modification.
- Next: qualify #67 and its #52/#56/#58/#64 stack; audit existing component owner/cancellation and package-manager coordination before selecting cross-process locking strategy; remove redundant prebackup only after entrypoint parity. Stabilize #47/#50 and exact package evidence; continue single state owner and policy integration. 


## 2026-12-04 — native policy fixture correction and probe regression

- PR #62 initial CI 47358532223 completed failure: 777 passed, 2 failed. Formatting and Clippy passed. Priority-pool widening characterization passed. Failures were synthetic service group membership (actual [] vs NodeA) and ads block ordering (first rule using FixtureNode was not necessarily catchall). Source prefix_matches_tag matches source ID/name/prefix or bracket/space/underscore forms, not bare node name; existing bypass fixture also distinguishes catchall from scoped routes.
- Corrected only tests in PR #62 commit `d044e4b72c914c329783c3ed84288e04c7965022`: anchored include_regex and outbound/action-only unconditional catchall assertion. New CI [47360082098](https://github.com/Joka-kun/tachyon/actions/runs/47360082098) in_progress. Do not claim corrected fixtures pass yet.
- PR #65 test commit `2f94658c4222c768580cf4eb2fd09175d5a230cd`: reused existing local mock Clash server; positive delay, zero, missing, unexpected tag; no individual fallback for valid partial batch, fallback to individual Core API for absent results map, no telemetry mutation. New CI [47360270294](https://github.com/Joka-kun/tachyon/actions/runs/47360270294) pending; initial #65 47359231337 still in_progress. This fixture verifies orchestration, not actual Core service semantics or leaf-path proof. No local Rust execution.
- Beads hl4252bdf-fqh updated; ads task hl4252bdf-tkmf remains gated on exact existing rule export. Do not implement strict group admission until baseline tests qualified; no parallel duplicate subscription transaction (#60) or REST transaction (#66). Next qualify real Core per-leaf API, identity/freshness model, strict group/priority/fallback/selector intersection and dashboard parity. No router/Core/production changes, no merge/deployment.


---

## 27. ExpectedStore consolidation, REST migration and mirror-source authority (2026-12-04)

### Canonical checked transaction branch
- PR #60 now combines the shared ExpectedStore helper with both CoreManager subscription refresh and Smart Detect batch/remove. It retains the existing commit lock, checks expected state before compilation and again under the write lock before publication, and tests stale candidates, nested unversioned changes and ABA.
- PR #61 is superseded by #60; do not merge independently. The staging consolidation branch is now a source reference, not a second canonical implementation.
- Current #60 run 47359602326: Frontend/Locale, ShellCheck/Packager, rustfmt, Clippy, unit tests, Pure-Rust, MIPS32 and musl PASS; ARMv6/ARMv7 still in progress; ARM64 gated. No artifact yet.
- Keep the checked and replacement APIs semantically distinct. The internal Option<ExpectedStore> path is still easy to misuse; before broad migration, expose a checked API requiring ExpectedStore and an explicitly named replacement API for intentional imports/restores/rollbacks.

### REST checked partial edits
- PR #66 is stacked on #60 and now protects 11 route arms: settings/save and agent/config/set alias; sections save/delete/reorder; section toggle; conditions save/delete; device registry; UI preferences; profile quota; device-to-profile/section assignment.
- Current #66 HEAD 0c2c358e328957688eeddf894e6a0c8f5149efad; run 47360824346 is in progress. ShellCheck passed; Frontend and Rust Clippy were still running at checkpoint. Run 47360286620 was cancelled before Rust steps and is not evidence.
- Existing tests cover stale REST edit rejection, independent live edit preservation, store byte identity and no LKG. A direct Core-config byte-identity assertion remains desirable. Post-commit JSON/UCI mirror sync is still void and can race; this PR does not fix that.
- Only 11 of the REST partial/merge paths are checked. Remaining API, UBUS, Telegram, watchdog and UCI paths still need classification and migration. Full replacement/import/rollback paths must remain explicit.

### Confirmed end-to-end lost update
- PR #57 run 47357465368 evidence: accepted=true; live_label=baseline label; persisted_label=baseline label; live_quic=all; persisted_quic=all; core_unchanged=false. A stale candidate overwrote live RouterStore, persisted store and generated Core config.
- The first diagnostic run proved the live-store failure; the later evidence run captured the persisted/Core effects before the intentional RED assertion. Keep PR #57 diagnostic-only and do not merge.

### Mirror-source authority — separate concurrency class
- ExpectedStore protects a candidate relative to the live RouterStore snapshot captured with it. It does not by itself protect an older JSON/UCI mirror snapshot if an importer reads that mirror, later clones a fresh live store, overlays the old mirror contents, and then captures ExpectedStore from the fresh state. That candidate is current relative to live state but stale relative to its external source.
- Preserve explicit external JSON/UCI edits. Introduce a mirror source revision/mtime/content receipt captured at read time and revalidate it before import; distinguish external edits from self-generated mirror writes. A stale mirror should conflict/retry or be merged, not silently replace newer canonical state.
- Fault-inject JSON and UCI destinations separately. Surface partial persistence outcomes; update cache and LAST_UCI_MTIME_NS only after the relevant writes succeed. Keep the compatibility mirror work coordinated with hl4252bdf-eh3.

No merge, deployment, router or Tachyon Core runtime changes in this checkpoint.


### 2026-12-04 — REST coverage verification and remaining stale-input/mirror boundaries

- Exact #66 0c2c358e328957688eeddf894e6a0c8f5149efad initially had 11/27 partial calls checked. Parallel changes advanced to 95a91b79e2dfe9c415a7b8ecdbc12b2c118c2add (18 checked) and 2d2175073b51ec10f74392d67fd209ebc23e779c (25 checked). Recounted exact api.rs, 30 total dispatch commits, 25 checked, 2 unchecked partial/import (telegram/save and system/import-legacy), 3 explicit replacements (store/wizard and two restore paths). Stopped prepared migration before any duplicate source commit or ref mutation. Counts reflect source coverage, not tested concurrency or all application writers.
- Source/save on 2d217507 captures ExpectedStore after awaited parse_subscription_payload_via_core_or_fallback, allowing same-source edit/delete during parse to be overwritten by earlier request payload before CAS capture. Static source risk, not yet reproduced. Review https://github.com/Joka-kun/tachyon/pull/66#issuecomment-7415353921 asks capture before first await (after cheap validation), keep lock released during parse, deterministic same-ID mutation/deletion fixture. Global revision may conservatively reject unrelated edits during parsing; measure before per-source revision complexity. Stale client payload requires separate revision/precondition contract. No automatic retry.
- Telegram/save calls general commit_and_sync then separate sync_telegram_section_to_json(saved_tg) using pre-commit copy. Generic converter store.rs:9392 struct_to_json_section emits admin_ids as scalar array, omits empty strings, preserves unknown legacy aliases; bridge.rs:250–320 specialized mapping uses CSV admin_ids, explicit empty strings and removes allowed_chat_ids/admin_id/polling_interval. Repeated sync can create different representations and reapply old fields after newer commit. Do not remove specialized writer blindly: audit bridge callers 14522/14546, API, frontend/UCI parser, preserve compatibility and define one canonical mapping with round-trip, idempotence and stale-write tests. Coordinate eh3; no new serializer or DB. Legacy import reads UCI and cached sources into candidate (store.rs:5155–5193); check import semantics separately from explicit full replacements, no live import. Beads 0fvm updated.
- #47 run 47357803615 and #50 run 47357617354 Rust/Frontend/ShellCheck SUCCESS at observation, both ARM64 jobs in_progress. #47 source 93ae6a9/current generated 22a14801; #50 run source d248544/current 4f14ee0 conflicted with moving parent; finish artifact verification before sync. #60 run 47359602326 Frontend/ShellCheck PASS, Rust ongoing at observation. #66 run 47360824346 on older 0c2c358 ShellCheck PASS, Rust/Frontend pending at observation; parallel advances require exact-head CI recheck. Next: qualify consolidated stack, finish two remaining partial calls, fix pre-capture source race, consolidate Telegram/Smart Detect mirror ownership and error propagation; preserve old artifact quarantine. No new source commit, no duplicate PR, no merge, release, install, router or Core changes in this pass.


### 2026-12-04 15:08 UTC — unify streamed executable installation

- New Draft PR [#68](https://github.com/Joka-kun/tachyon/pull/68), Beads hl4252bdf-vnt0 depends on hl4252bdf-hyyi (#67). Initial code b6b3777d0f313e382d6e24576c7a1d5446f6f6bc, exact parent #67 942be0d2aec07129f7c1a3d986e4621f670f31a2. Compare only snapshots.rs +3/-3 and updater.rs +47/-46. Removed separate atomic_swap_binary; reuse existing snapshot streaming SHA/size, binary_matches and verified stream_copy_executable via platform writer. Entware previously read whole binary into heap; new copy uses 64 KiB buffer, extra hash pass adds I/O. Preserve Entware skip identical contents and repair mode (propagate chmod error), OpenWrt always replaces. No dependencies or services. SHA here binds staged source to copied bytes, not independent package authenticity.
- Extended existing BUG007 fixture: byte equality, executable mode, no leaked temp, identical Entware inode retained with permission repair, rename error preserves destination directory. Local Rust unavailable, tests not executed locally. CI 47361220820 ShellCheck/Packager SUCCESS; Rust failed rustfmt only on widened visibility function signature (job 145138951088). Exact formatting correction 5b90c1910bc3dc3d6cd352278a72f6818818c5d0, no logic changes. Recheck new CI. Need real OpenWrt/Entware, symlink/overlay and RSS/I/O measurement; no overall performance gain claimed.
- #64 CI 47358987943 confirmed Full 784 passed, Light 616 passed/1 failed: ubus_bridge::tests::masque_node_rename_persists_active_selected_tag_across_save_and_apply_sync at line 22307:70 (Main); ShellCheck/Frontend passed, package skipped. Failure in unrelated-looking area is not established flaky or caused by rollback; investigate test isolation and rerun, do not mark #64 qualified. #67 run 47360158411 active at inspection. #54 closed; #56 canonical candidate. #60/#66 checked transactions and #62/#65 policy/probe active; avoid duplicates.
- Cross-process audit: inspected updater, platform, core_mgr, Cargo manifest, install.sh and OpenWrt init; no shared binary lifecycle filesystem lock found in those Rust/installer paths (install.sh flock string only legacy hotplug cleanup). No rust-version field/toolchain manifest found in inspected checkout. Do not select lock API until minimum toolchain, runtime lock path, CLI/service/packager cooperation and cancellation semantics tested. Legacy CoreManager component_action still pre-backs-up update/install/reinstall before dispatch; fallback unsupported binary actions, REST behavior must be mapped before deleting. No change to this path this cycle.
- Next: qualify #64/#67/#68; isolate Light test failure and review package provenance #47/#50. Evaluate native cross-process advisory lock (without extra daemon) and explicit updater ownership of legacy direct calls; remove prebackup only after parity. Metadata/edition/package database consistency still open. No merge, release, actual router/Core changes.


## 2026-12-04 — Core probe semantic audit and CI correction

- PR #62 retry 47360082098 failed only cargo fmt --all --check before unit tests; exact rustfmt diff applied to src/config_gen.rs in `a34c6457985edd8bce55e5c32209443070cd2e33`. [CI 47361027116](https://github.com/Joka-kun/tachyon/actions/runs/47361027116) in_progress. Previous 777 passed/2 failed remains the last completed unit run. No runtime change.
- PR #65 47359231337 cancelled, newer 47360270294 in_progress; Frontend and ShellCheck/Packager passed, Rust running. No full PASS.
- Read original Dushnilin/tachyon-core main exact `2bb66892840edcc0c54e92618085997b041f4414` (not confirmed installed binary revision). crates/core-runtime/src/clash_api.rs:1469 delay_test uses router.connect_index(index,target), TLS probe, HEAD, then accepts second whitespace token of response without checking status class; positive delay can occur on HTTP 403. outbound/urltest.rs:384 probe_once requires status.starts_with('2') after GET headers; this is group health selection, not identity-bound service admission. Existing TLS tests cover trusted/untrusted certificates, not Google semantics. Manual RTT probe cannot be sole admission authority.
- Core docs/04-api-and-cli/clash-and-tachyon-api.md advertise POST /tachyon/connection-test with explicit outbound override and dns/rule/outbound/detour/resolve/tcp/tls/http stages, plus delay-batch. Candidate for native semantic probe, but corresponding handlers not found in inspected main clash_api.rs; docs alone are not capability proof. Need exact installed/release Core version/hash and isolated fixture for explicit leaf, 2xx/403/429/redirect/timeout/TLS failure, no direct fallback or selector mutation. If unavailable, reuse existing strict service HTTPS helper through bounded isolated per-leaf path; no additional permanent daemon, no Core patch. Do not equate transport reachability with account eligibility. Prefer one shared bounded probe primitive.
- Read-only router core-health: running telemetry 80 outbounds, RSS 36986880 bytes, FakeIP v4 2469/16384, evictions 0. No exact live Core SHA, no A/B or semantic success claim. No network probe or config change on router.
- Next: qualify #62/#65, confirm native connection-test capability at exact release, then implement identity-bound opt-in OutboundGroup strict membership with UI parity. Yandex existing policy bytes still not exported. Beads hl4252bdf-fqh, hl4252bdf-w4q, hl4252bdf-tkmf. No merge/release/deployment.


### 2026-12-04 — independent package qualification and Full/Light reconciliation

- Exact #47 run [47357803615](https://github.com/Joka-kun/tachyon/actions/runs/47357803615) and #50 run [47357617354](https://github.com/Joka-kun/tachyon/actions/runs/47357617354) both completed SUCCESS all four jobs. Downloaded actual artifacts 15854139068 and 15855287203 via GitHub, independently parsed ZIP and tar archives in disposable container, verified archive SHA256 against GitHub digest, each SHA256SUMS entry, APK usr/bin/tachyon and IPK data.tar.gz ./usr/bin/tachyon byte equality, metadata binary SHA256, ELF64 little-endian e_machine=183 AArch64, no PT_INTERP. Did not execute binary. Both 5140216 bytes, Full edition. #47 ZIP SHA256 5d29a6bea8e0217166b07813e7f1dd80419318517055bdfe21cf87de73522c35; binary 77e59f7dacffe025262745929b7036c52e0e316d87e4e18450cdddce9aac5c62; tested 93ae6a903bccde941fba9de3df57c5804c608438, package 22a14801cf7836d035084f6a327c310b3546d3f8. #50 ZIP SHA256 159405bdc511888bd23f62aa013b84f04a23ec9e944e6912bd79d2ec8a62c736; binary e09e443f057bea0392f5d0b7f7f6d5c36f80a149a833846737502ddfa2e1b9e2; tested d248544440c466c6518aaf9ec0b9969aa857f437, package 4f14ee0caaa5b6b26d175bc0f9e03f1592a7b47d. Artifact name and source metadata agree in both, exact-head lineage date-only per earlier compare. Both report Cargo.lock SHA256 c30fbb37c2733cec026f228b4fd84b169c6cc179119dbf8ac165d73534771e27. Exact package evidence PASS; not release signature, real device lifecycle test or runtime performance proof; prior mismatched artifacts remain HOLD.
- After both runs finished, reconciled #50 via non-force expected-SHA two-parent merge commit [8b96506](https://github.com/Joka-kun/tachyon/commit/8b96506f74d92be1e84aa7503148c0e657538334), child 4f14ee0 and parent #47 22a14801. Exact parent tree plus preserved build/test blobs and 17 CI lines; compare 0 behind, ci.yml +17/-0, build.sh +22/-5, tools/test_openwrt_pkg.py +57/-0. PR #50 mergeable=true, Draft. New [47361995943](https://github.com/Joka-kun/tachyon/actions/runs/47361995943) in_progress. Requalify new exact package, do not transfer prior PASS to new commit. No PR merge/promotion. Beads bgp/2is8 updated.
- REST #66 head 6feeccf200f6a53bf38b45f03d6839d0f60fcbc9: source inspection counts all 27/27 partial/import dispatch calls now checked and only three deliberate full replacements unchecked. Source/save still captures after awaited parse; prior review open. Telegram double sync still present, new capture uses ? on error (verify response compatibility). Run 47361240018 on ba3678d73d49e75e431b860e2d6c9154fb226337 Frontend/ShellCheck PASS, Rust ongoing at observation. #60 run 47359602326 Frontend/ShellCheck PASS, Rust ongoing; no final qualification yet. Next: verify current #50 artifact after CI, combine #51 source-level idempotence and release output/epoch improvements in stable qualification branch only after review; finish #60/#66 qualification, source pre-capture and single mirror ownership. No Core, router, release, install or deployment changes.


---

## 28. Independent verification of corrected ARM64 package artifact (2026-12-04)

### PR #47 / run 47357803615
- All CI jobs passed, including ARM64 exact-source build, payload/ELF binding and artifact upload.
- Artifact ID 15854139068; ZIP SHA256 5d29a6bea8e0217166b07813e7f1dd80419318517055bdfe21cf87de73522c35.
- build-info source_commit 22a14801cf7836d035084f6a327c310b3546d3f8 (package source and PR head); tested_source_commit 93ae6a903bccde941fba9de3df57c5804c608438 (workflow trigger).
- build-info binary_sha256 77e59f7dacffe025262745929b7036c52e0e316d87e4e18450cdddce9aac5c62.
- Downloaded artifact; all SHA256SUMS entries passed. Independently extracted usr/bin/tachyon from APK and from IPK's nested data.tar.gz. Both were 5,140,216 bytes, byte-identical, and had the same SHA256 as build-info. ELF64 little-endian AArch64; no PT_INTERP.
- This independently closes the original package-metadata mismatch for this exact artifact. It does not qualify previous artifacts or any later source commit. PR remains Draft until CI workflow integration/rebase is reviewed; no installation/deployment/release.

### Related PR #50
- Run 47357617354 and artifact 15855287203 also passed independent payload/metadata verification for that run's own tested/package source commits. Treat it as run-scoped evidence only; it does not qualify the current combined branch without a new exact-head integration run.

Previous #39/#43/#44/#45 artifacts remain quarantined because their payload binary SHA did not match build-info. No runtime, Core, router or deployment changes were made.


### 2026-12-04 15:13 UTC — native cross-process binary lifecycle lock

- New Draft PR [#70](https://github.com/Joka-kun/tachyon/pull/70), Beads hl4252bdf-1s8m depends on hl4252bdf-vnt0 (#68). Source 774bd91c0fd6658136c017f443aeee58c5cb0571, exact parent #68 73171bf7437e07887107993915970d8511817729. Compare exactly updater.rs +78/-39 and core_mgr.rs +14/-12. No dependency or daemon. CI [47362131653](https://github.com/Joka-kun/tachyon/actions/runs/47362131653) ShellCheck/Packager SUCCESS; Rust/Frontend in progress at observation.
- Official Rust std documentation https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock and https://doc.rust-lang.org/std/fs/enum.TryLockError.html: File::try_lock stabilized 1.89, Unix currently flock LOCK_EX|LOCK_NB; released with file handle closure. Current observed CI stable 1.100.1, release nightly-2026-10-30; older developer toolchains need >=1.89 for this API, no minimum toolchain compatibility claim. Prefer standard primitive over fs2, libc/unsafe, external flock dependency, or custom stale PID algorithm.
- Replace #67 binary AtomicBool and try_acquire_flag only; retain scheduler flags. File handle stays in existing worker/CLI scope. On Linux lock at installation root etc/tachyon/.binary-operation.lock (default /etc/tachyon or /opt/etc/tachyon), not dynamically selected tmpfs or overridden data dir; non-Linux uses platform data dir. Open without truncation, mode 0600 on creation Unix, reject observed nonregular path, propagate IO error separately from busy. Never unlink the inode. Assumes admin-controlled installation dir; pre-open symlink check is not hostile-directory race protection. Same installation root required. Main is_local_cli_subcommand includes edition, so CLI genuinely executes separately. Updater itself calls apk --no-scripts; do not introduce lock ordering deadlock with package hooks.
- Independent local Python fcntl.flock fixture executed: competing second process denied, SIGKILL owner, reacquire succeeds, lock inode retained. System primitive proof only, not Rust application/platform test. Rust fixture added for separate handles, release/reacquire and invalid directory path; local rustc/cargo unavailable, Rust CI needed. No actual router changes.
- Remaining: external apk/opkg/install.sh do not participate, cleanup must not unlink live lock, separate root overrides and service credentials, cancellation while spawn_blocking runs, daemon/CLI stale state loaded before admission, package database/edition/backup metadata atomicity. Need real process/installation fixtures before production. Scope advisory only, no claim of global exclusion or crash-transaction guarantee. #68 parent source advanced through generated locale commit; exact current-head CI and #47 provenance still mandatory. Avoid duplicating active #60/#66/#69 transactions or #62/#65 policy/probe.
- Next: qualify #70 with full stack, inspect package manager and service ownership/lock order, audit/remove unsupported legacy prebackup side effects only after entrypoint compatibility tests; consolidate branches once CI stable. No merge, release, actual Core modification, or router deployment.


### 2026-12-04 — capture source state before asynchronous parsing (#73)

- New Draft [PR #73](https://github.com/Joka-kun/tachyon/pull/73), exact source [fdcb79a](https://github.com/Joka-kun/tachyon/commit/fdcb79ae292dc5490309298961caf01a9eb7dbb1), parent #66 6feeccf200f6a53bf38b45f03d6839d0f60fcbc9. Compare exactly src/api.rs +57/-10, mergeable=true. Implements review 7415353921: validate proxy links before capture, capture existing ExpectedStore + boxed candidate before first async parser call, release read lock during parse. Preserve original parsed node/cache/response/reload behavior. No second transaction mechanism, new dependency or service. Separate child branch deliberately avoids cancelling active #66 CI. Regression test models same-ID source deletion after capture, stages older edit, expects checked conflict and no resurrect, unchanged persisted bytes and absent LKG. This is a deterministic state interleaving fixture, not end-to-end parser execution or complete protection against stale client payload. Full-store conflicts may increase during parsing; measure before per-source revision complexity. Local cargo/rustfmt unavailable; CI [47362660627](https://github.com/Joka-kun/tachyon/actions/runs/47362660627) active, no test PASS claim. Beads 0fvm updated.
- Reviewed #71 Telegram CLI candidate, which uses same checked API for language/start/stop, avoids no-op clones, reports transaction failure and syncs current state after successful edit. Prior run 47362255724 failed rustfmt only at checked transaction invocation (job 145142643552), head advanced to 16fc0378702f75ca32b22930bb53973d9f545b4c; recheck exact CI. Shared JSON/UCI owner and persistence errors remain unresolved, runtime override ordering also needs concurrency test. #69 additive client ticket import and #72 snapshot/certificate diagnostic are already active; #70 native file lock in updater stack is active; avoid duplicate implementations. #50 synchronized run 47361995943 Frontend/ShellCheck PASS, Rust ongoing at observation, current generated head e37b12a18783f98a2229b205a94f0a80e504d780, mergeable=true. #60 run 47359602326 and #66 47361240018 Frontend/ShellCheck PASS, Rust ongoing. #47 exact artifact qualified in prior checkpoints. Next: qualify #73 and #66, consolidate child correction into same REST implementation after stable CI, then common mirror owner and explicit snapshot/restore semantics; review native lock stack and requalify #50 artifacts. No source changes outside api.rs, no upstream/Core/router change, merge into product, release or deployment.


## 2026-12-04 — stable Core source and shared HTTPS probe boundary PR #74

- Original Core GitHub stable release v0.7.0 published 2026-12-03T20:52:20Z; annotated tag 75b834f60d053ab1682e588a5394661a2d03b155 resolves to `2bb66892840edcc0c54e92618085997b041f4414`, same as prior inspected main. The source tree has no separate connection-test handler path found; advertised endpoint capability still not established from inspected source. Manual delay_test accepts status token without requiring 2xx. Do not equate release source to installed binary. Router status reports orchestrator 2.0.0-rc.5, Core running, not Core version/hash.
- Draft [PR #74](https://github.com/Joka-kun/tachyon/pull/74), exact source `b7bdd8b6b2e04fb3e682745d21075983cd103fea`, base `3820165767c77011d4fcd39957b8ed8322f09f80`. GitHub compare src/main.rs +1; src/service_probe.rs +565; src/ubus_bridge.rs +1/-556. Extracted existing sanitize_probe_host, service_http_outcome, service_probe_curl_args, probe_service_target and both test modules. Verified original contiguous probe block identical after removing pub(crate) on entry point; no behavior/dependency changes intended. Two exported functions, original UI JSON retained. Existing curl-based approach is IPv4, not pure-Rust TLS, and has no proof of exact leaf identity behind supplied proxy. No claim of actual service admission or performance gain.
- CI [47362704750](https://github.com/Joka-kun/tachyon/actions/runs/47362704750) in_progress. #62 47361027116 and #65 47360270294 still in_progress at observation. No local Rust execution, no full PASS.
- Home Lab fixed google native-preflight executed; final evidence HOLD, exit 1, NATIVE_RECOVERY_PREFLIGHT_HOLD NATIVE_SOURCE_MISSING; live_verified=false. Do not bypass source admission, replace running Core, or treat historical receipt as current service qualification. Existing router left running.
- Next: qualify #62/#65/#74, verify integration of #65/#71 on common base, then exact Core per-leaf transport proof and identity-bound opt-in OutboundGroup strict membership. Exact Yandex Ads rules not exported; preserve current configuration. Beads hl4252bdf-fqh, hl4252bdf-w4q, hl4252bdf-tkmf. No merge, deployment, or changes to original Core.


### 2026-12-04 15:17 UTC — remove obsolete prebackup on rejected binary actions

- New Draft PR [#75](https://github.com/Joka-kun/tachyon/pull/75), Beads hl4252bdf-1d2k depends on hl4252bdf-1s8m (#70). Code d8f2518d51dbbe8d9ddbe3e03b8631f2571f2033, exact parent #70 b797808cf965481441af3804aa7d92f80b449227. Compare only src/core_mgr.rs +57/-34; no dependencies. CI [47362887559](https://github.com/Joka-kun/tachyon/actions/runs/47362887559) ShellCheck/Packager SUCCESS, Rust/Frontend in progress at observation.
- Direct source audit: REST /api/components/action and /api/updates/run plus UBUS legacy fallback call CoreManager::component_action; its match has no binary update/install/reinstall arm, default returns explicit updater-required error. Yet pre-dispatch backup_enabled block copied current binary for those rejected actions and discarded errors, potentially destroying useful rollback state without an installation. Removed block and unnecessary settings read. Skip binary lock for these three rejected actions; keep live job tracking and same error envelope. Actual install via updater and explicit backup/rollback unchanged. Do not silently route legacy requests to real installations (separate API migration decision).
- Regression fixture uses temporary state and previous backup of both components, changes installed fixture, invokes 4 component names x 3 rejected actions, checks explicit error and byte-identical binary + meta.json for both copies. No local Rust execution; exact CI and API compatibility verification pending.
- Package-manager boundary audit on #70 parent: updater sync_apk_pkg_db invokes apk add --allow-untrusted --no-network --repositories-file /dev/null --force-overwrite --force-reinstall --no-scripts, not a metadata-only API. It runs after binary swap, before Core startup/auto rollback; install.sh also performs independent apk/opkg transactions. Thus package payload and database may be rewritten after the verified copy; an auto rollback can restore old binary but leave new package DB and edition marker. Do not add a blocking package hook acquiring the Tachyon lock inside updater's apk child (self-deadlock); external installer still uncoordinated. Need exact native package lifecycle isolated fixture, compare archive and post-install hash/edition, map package manager ownership and failure/rollback before choosing single installation path. No actual apk/opkg execution or router mutation this checkpoint. Existing install.sh legacy --scripts=no differs from updater --no-scripts; verify supported APK versions separately rather than assume parity.
- Provenance checkpoint: #47 all jobs SUCCESS and artifact 15854139068 independently validated in prior checkpoint, #50 older artifact valid only exact source; new #50 run 47361995943 active. #70 run 47362131653 active, no full lock qualification. #71/#72/#73/#74 already active, avoid duplicate transaction/policy work. No merge, release, actual Core change or deployment.
- Next: qualify #75 with #52/#56/#58/#64/#67/#68/#70; address remaining false success in manual rollback and fallback to LKG with explicit contract, then package lifecycle/metadata consistency and cancellation/lock ownership. Consolidate only after exact-head evidence, preserve old artifact quarantine.


### 2026-12-04 — repository cleanup inventory and unused README asset (#81)

- Exact qualification base 3820165767c77011d4fcd39957b8ed8322f09f80 recursive tree complete: 634 tracked blobs, no matched temporary/archive/package/log/cache paths. SHA grouping found exactly two identical pairs: fe-app-tachyon/locales/tachyon.pot and luci-app-tachyon/po/templates/tachyon.pot (513254 bytes each); fe-app-tachyon/locales/tachyon.ru.po and luci-app-tachyon/po/ru/tachyon.po (706968 bytes each). Preserve active translation source/mirror, prebuilt JS, tests, contracts, platform support; .gitignore already covers build/cache/artifact outputs. No global git-history rewrite.
- New Draft [PR #81](https://github.com/Joka-kun/tachyon/pull/81) exact source dbe150954c24db34fb0b7a2bac7bf0739d60d5c2. Only removed assets/readme/divider_stream.svg (202 bytes, 3 lines; old blob 9d5a8be5cd73257f1a1b8097c9a22e6aa5d6a164). Checked both root READMEs, 38 EN/RU docs pages, docs hooks/template/CSS/JS, mkdocs config, screenshot tool, packaging/build workflows and frontend package/build views; no reference found in inspected paths. Not exhaustive all-blob git grep or external link check. Reversible deletion; no source behavior change. PR mergeable=true, [CI 47363640937](https://github.com/Joka-kun/tachyon/actions/runs/47363640937) in progress. No merge/deploy. Do not equate cosmetic cleanup with runtime gain.
- Parallel #78 already consolidates #47/#50/#51/#53/#55, removes unreachable if false in CI; run 47363207451 active. Parallel #80 removes obsolete tracked LuCI LMO (364404 bytes) plus exact ignore rule, run 47363633622 active, Beads hl4252bdf-4k09. Independently reviewed #78 parent: build_openwrt_pkg.py _collect_view_assets and optional PO, Entware _collect_view_assets, ubus_bridge.rs:1405–1452 PO fallback and i18n_ru.js, install/uninstall/postinst legacy LMO cleanup. No active LMO consumer identified in inspected paths; keep migration removal on devices. #80/#81 together remove 364606 bytes of tracked file contents, not proven installed footprint or Git-history reduction. Do not duplicate #80 or #78. Qualify exact current CI/combined tree and docs, then evaluate eliminating duplicate generated PO mirrors only after changing build/release/runtime fallback contract and testing both editions/OS targets. No broad deletion of generated frontend, documentation, tests, Entware assets or compatibility files.
- Next: use one canonical build stack #78/#80, verify package contents and UI parity, consolidate independent cleanup #81 after review, continue checked state/JSON-UCI consolidation (#79 already active), remove proven obsolete implementations rather than adding another owner. Core, router, product/release unchanged.


### 2026-12-04 15:21 UTC — repository cleanup and build consolidation checkpoint

- User explicitly requested cleanup alongside architecture optimization. Inventory exact qualification base 3820165767c77011d4fcd39957b8ed8322f09f80: untruncated Git tree, 634 tracked blobs, total raw file bytes 29,675,522 (28.30 MiB; not Git clone size or package size). fe-app-tachyon 427/8,957,725 bytes; src 31/6,779,698; docs 84/6,597,793; luci-app-tachyon 20/5,927,645; entware 24/775,236; remaining 48/637,425. No tracked build/dist/target/node_modules, zip/apk/ipk, *.bak/*.old or temporary/log candidates in this tree by name scan. Exact duplicate blobs: POT 513,254 bytes, RU PO 706,968 bytes, each in fe-app-tachyon/locales and luci-app-tachyon/po; retain now because generator/distribute-locales, CI and runtime fallback use paths. Git already deduplicates identical objects; deleting one path would reduce checkout bytes, not necessarily history size. Do not remove docs assets, source, tests, contracts, prebuilt JS, Entware LuCI base or active translation files merely because they are large.
- Published Draft [PR #80](https://github.com/Joka-kun/tachyon/pull/80), Beads hl4252bdf-4k09, exact parent consolidated build #78 0d6221e95f59684df4cc1efeb8fafbc35589a487, code be12d3d35f85fd338c4290ebe863b7aaf97e49df. Removed tracked luci-app-tachyon/po/ru/tachyon.ru.lmo (blob 2e3de6a1e91debc2bc065d3386bfa3589df117f4, 364,404 bytes); narrow path ignore with explanatory comment (3 lines). Exact compare only .gitignore and removed binary; tree 635 -> 634 blobs vs parent, five active locale paths unchanged. OpenWrt/Entware packagers collect compiled views, build-views.js precompiles PO into i18n_ru.js, ubus_bridge.rs serves precompiled JS and PO fallback. install.sh, uninstall.sh and OpenWrt postinst remove legacy installed LMO; those compatibility cleanup commands retained. No runtime change or new dependencies. No Git history rewrite. CI [47363633622](https://github.com/Joka-kun/tachyon/actions/runs/47363633622) ShellCheck/Packager SUCCESS, frontend ongoing; full CI/package payload and device migration verification pending.
- Parallel architecture consolidation already active: #78 combines #47/#50/#51/#53/#55, run 47363207451 ShellCheck/Frontend SUCCESS, Rust Clippy in progress. Do not duplicate or merge before exact integrated artifact proof. #67 run 47360158411 all four jobs SUCCESS on 9c28a15ed70c145acc97f149e2eb0ac058a6e77b, current head 942be0d2aec07129f7c1a3d986e4621f670f31a2 compare four locale files only; artifact provenance not independently verified, old workflow quarantine applies. #68 run 47361413250, #70 47362131653, #75 47362887559: Frontend/ShellCheck SUCCESS, Rust ARMv6/v7 packaging in progress at observation. Do not interrupt these runs. #79 JSON/UCI receipts active, no duplicate state-owner work. No new architecture PR this checkpoint besides file cleanup; prior updater stack and parallel build consolidation retained.
- Next: verify #80 CI and combined #78 package artifacts; audit duplicated translation ownership after canonical build stable, with offline/full/light and runtime fallback compatibility tests before deleting any more locale paths; inventory docs links and generated contract dependencies before cleanup, retain source of truth. Continue prior manual rollback/package metadata audit and consolidation instead of adding independent competing implementations. No merge, release, actual Core changes or router deployment.


### 2026-12-04 15:27 UTC — stacked cleanup, SFTP template retirement, CI triage

- Replaced noisy #81 with stacked Draft [#82](https://github.com/Joka-kun/tachyon/pull/82) based on #80 head `be12d3d35f85fd338c4290ebe863b7aaf97e49df`, which itself stacks on #78/#51. #81 closed as superseded because frontend sync injected timestamp-only PO/POT edits. #82 initially deleted only divider SVG; automated cleanup commit `6fc20c3019956927bb369460edb88ce31cc999f1` also deleted `fe-app-tachyon/.env.example` (legacy SFTP template). Audited its content: hardcoded private LAN endpoint/root user and LOCAL/REMOTE_DIR variables. Checked root README EN/RU, frontend package scripts, build-views.js, tsup.config and .gitignore; no SFTP/env example consumer or SFTP deploy script found. Treat deletion as intentional retirement of obsolete insecure deployment template; CI pending. Current #82 changed files two deletions only: divider SVG and .env.example. #80 LMO deletion separate, 364404 bytes; #82 divider+SFTP template additional. No runtime/package logic change. Beads 4k09 updated.
- #78 combined build candidate run 47363207451: ShellCheck/Packager and Frontend/Locale PASS; Rust job first attempt failed one unit test `ubus_bridge::tests::masque_node_rename_persists_active_selected_tag_across_save_and_apply_sync` (608 passed, 1 failed, 776 other tests passed). Panic: expected `Main` section missing after second UCI sync. Candidate source diff is build/locale only, not this Rust test; failure is not attributable to changed files without reproduction. Reran failed job; new attempt still running at observation. Do not mark #78 qualified until rerun passes or test isolation is fixed. Test uses process-global UCI JSON store and test-only lock; only six tests take that lock, so cross-test shared-state race is a plausible hypothesis, not proven. Investigate all writers/tests before changing lock scope.
- #73 rustfmt failure on first run 47362660627 was exactly one assertion-formatting difference. Formatting-only fix committed `fc3a9ad2ada0d0f92a5e83a02bc1b2f780b39623`; branch later received CI-generated locale snapshot cleanup commits. Latest observed PR head `ae3e46b465e882fae12fd12aa0715357bfc74516`, run [47365315311](https://github.com/Joka-kun/tachyon/actions/runs/47365315311) was active on merge snapshot 8c0c5738e2723ff72e0482b00c06d0fa98ee5d2b. Source change still only api.rs plus timestamp-only locale noise. Beads 0fvm updated. Recheck latest head after run.
- #79 compatibility persistence PR body explicitly scopes work to successful UCI mtime receipt, independent JSON/UCI write outcomes and logging; caller error propagation/reconciliation intentionally separate. Its latest diff includes source helper plus timestamp-only PO/POT noise from frontend sync. Do not overstate that UBUS callers now report persistence errors; they still have legacy success envelopes and need a later dedicated contract decision. #79 run 47364575988 active. #80 run 47363633622 and #82 run 47365236027 active; #73 run 47365315311 active. No merges, release, Core/router edits or deployment.
- Next: qualify #78 rerun, #80/#82 Full/Light package and locale; verify #73 source race test; then make a dedicated design decision for UCI partial-commit acknowledgements and single JSON/UCI compatibility owner. Preserve generated PO/POT mirrors until the runtime fallback and package builder contracts are deliberately changed. Do not delete the 36 docs screenshots until all Markdown references are indexed; their usage has not yet been exhaustively proven.


### 2026-12-04 15:50 UTC — cleanup qualification and manual rollback receipt

- [PR #80](https://github.com/Joka-kun/tachyon/pull/80) removes only the obsolete tracked compiled LuCI LMO dictionary (364,404 bytes) and ignores that exact path. Five active PO/POT/i18n_ru.js locale paths remain unchanged. Exact tree comparison: 635 -> 634 blobs vs #78 parent. CI run [47363633622](https://github.com/Joka-kun/tachyon/actions/runs/47363633622) all four jobs SUCCESS: ShellCheck/Packager, Frontend/Locale, Rust/Clippy/unit/Pure-Rust audit, qualified product ARM64 package. No runtime change or dependency. No router deployment.
- [PR #78](https://github.com/Joka-kun/tachyon/pull/78) combined build candidate run 47363207451 attempt 2: ShellCheck, Frontend/Locale, Rust/Clippy/unit/Pure-Rust all SUCCESS; qualified product ARM64 package still in progress at checkpoint. Attempt 1 had one intermittent test failure: ubus_bridge::tests::masque_node_rename_persists_active_selected_tag_across_save_and_apply_sync (608 pass / 1 fail; panic at Main section lookup); attempt 2 passed. Beads hl4252bdf-sngr created to audit global JSON_SECTIONS_STORE/TACHYON_DATA_DIR test isolation; do not disable parallel tests without root cause.
- Earlier updater stack qualified: #68 streamed install run 47361413250 SUCCESS; #70 native file lock run 47362131653 SUCCESS; #75 rejected-command prebackup cleanup run 47362887559 SUCCESS. Drafts remain unmerged; these results apply to exact tested SHAs and do not equal router qualification/deployment.
- Locale timestamp churn diagnosis: CI's qualification-branch job commits generated PO/POT/view assets. Existing idempotent writeLocaleIfChanged + copyLocaleIfChanged and locales-utils.node-check.js tests already exist in #78 (from #51); sibling source PRs #73/#77/#79 are based on earlier #66/#71 branches and therefore do not inherit that fix. Their frontend CI can still auto-commit timestamp-only locale changes. Do not repeatedly reset those generated files or add duplicate helper. After #78 is qualified and integrated, rebase/stack the sibling PRs on the common base so they inherit #51. Current #73 run 47365315311 SUCCESS on source 8c0c5738; #77 run 47365106810 SUCCESS on source ec88c676; #79 run 47364575988 still in progress. Current branch heads can include subsequent CI-generated PO/POT date-only commits; no functional locale content change asserted.
- New [PR #88](https://github.com/Joka-kun/tachyon/pull/88), Beads hl4252bdf-pvqp depends on #75 task hl4252bdf-1d2k. Source now 58cba17b0fc8a037616fdc6aa6a541124649cfe6, parent includes #75 branch ac373f98776ecded4a16c8befa4e73af9176455c. It fixes manual LKG rollback false success: commit and apply receipts separated; commit/apply/load failures reported truthfully; core binary rollback requires stop/start success; daemon binary rollback advertises restart_required. Four pure response tests. First two CI runs failed only cargo fmt due helper indentation; formatting corrected in 58cba. Latest run 47369120049 queued at checkpoint; no functional test result yet. Draft, not merged.
- Repository cleanup remains conservative: exact base inventory 634 tracked blobs / 29,675,522 bytes; no tracked build/target/node_modules/archive/temp/backup candidates by tree scan. Duplicate POT and PO pairs are identical blobs but actively used by generator, distribution, CI and runtime fallback; keep until a tested canonical-source migration. Do not remove docs, frontend prebuilt JS, Entware LuCI base or platform hooks based on size alone.
- Next: qualify #88 latest SHA; finish #78 ARM64 package and independently verify artifact payload; investigate the one flaky UCI snapshot test; consolidate/rebase #73/#77/#79 after #78; continue APK/OPKG database-vs-binary rollback consistency. No merge, release, actual Core modification or router deployment.

# First-principles architecture reassessment — evidence baseline (2026-12-04)

## Scope and evidence quality

This is a read-only source-backed baseline, not a target-architecture decision. Repository: `Joka-kun/tachyon`. The working documentation branch is `docs/project-source-of-truth-20261204` (PR #42 remains open and unmerged). The current qualification branch compared with upstream mirror `2.0` is reported as 90 commits ahead / 0 behind with 12 changed paths. The 12-path diff is confined to CI, package build/test tooling, dashboard/update UI and locale assets. This is evidence against assuming that the product fork needs a wholesale source rebase or a rewrite.

The inspected qualification ref is `qualification/product-upstream-20261204`, base SHA recorded by PR #42 as `3820165767c77011d4fcd39957b8ed8322f09f80`. Individual source file SHAs should be refreshed before implementation because branch refs can move.

## Measured source hotspots

Line counts returned by GitHub for the inspected ref:

| File | Lines | Initial review question |
|---|---:|---|
| `src/config_gen.rs` | 38,910 | Are protocol parsers, validation, normalization and Core config compilation separable by ownership and contracts? |
| `src/ubus_bridge.rs` | 23,542 | Are UI/static assets, translations, UBUS RPC, UCI endpoints, CGI and CLI responsibilities sharing state or transport accidentally? |
| `src/store.rs` | 16,531 | Is there one clear owner for persistent state, runtime caches, schemas and migration? |
| `src/diagnostics.rs` | 13,246 | Which diagnostics are pure functions, platform probes, repair operations or orchestration? |
| `src/core_mgr.rs` | 12,133 | Are Core lifecycle, subscription, probing, watchdog and component rollback boundaries explicit? |
| `src/net_stack.rs` | 10,770 | Are firewall, policy routing, DNS integration and platform operations independently testable? |
| `src/updater.rs` | 7,416 | Are download, verification, package install, backup, rollback and release discovery separate contracts? |
| `src/api.rs` | 6,203 | Is HTTP parsing/serving separated cleanly from API behavior and MCP exposure? |

These numbers identify where to investigate; file size alone is not a reason to split a module. A move-only extraction must prove reduced dependency coupling, clearer ownership or more effective testing, not just a smaller parent file.

## Existing architecture facts

- `Cargo.toml` declares nine direct Rust dependencies: `anyhow`, `base64`, `num-bigint`, `rand`, `serde`, `serde_json`, `sha2`, `tokio` and `x25519-dalek`. The manifest defines `full` and `light` feature sets.
- `src/main.rs` declares a single Rust application with platform, storage, config generation, Core management, network stack, API, UBUS bridge, updater, diagnostics and optional feature modules.
- `src/ubus_bridge.rs` header and imports describe LuCI HTTP/static asset handling, translation serving, JSON-RPC 2.0 UBUS, UCI endpoints and CGI helpers. `src/api.rs` is a separate Tokio HTTP/1.1 REST/MCP server. The exact relationship between listeners, routes, state and authorization must be mapped before choosing whether to keep or replace either.
- `src/config_gen.rs` is a large protocol parser and Core configuration compiler. PR #87 extracts a WDTT/CSQTT parser block into `src/config_gen/wdtt.rs`; its patch is a structural move with compatibility re-exports, not evidence yet of a smaller dependency graph or changed runtime behavior.
- PR #88 changes manager-side rollback result reporting so configuration commit/apply and Core stop/start failures are not falsely reported as successful. It does not modify Tachyon Core source, but it does change manager behavior for the Core binary lifecycle and must receive focused regression and target qualification.
- The product's stated single-binary and Pure-Rust goals, Full/Light editions, OpenWrt and Entware support, and unchanged Tachyon Core are constraints to validate against implementation and tests, not reasons to assume every native OpenWrt alternative is unsuitable.

## Alternatives to test rather than assume

1. **OpenWrt management plane:** compare the embedded HTTP/UBUS/UCI implementation with native `uhttpd`, `rpcd`, ubus, UCI and procd. Evaluate LuCI integration, authentication/ACL semantics, Entware portability, package dependencies, service lifecycle, memory/flash cost and whether the product can remain one self-contained binary.
2. **Packaging:** compare the custom Python packager and shell build orchestration with OpenWrt SDK/package recipes and standard APK/IPK tooling. Preserve Entware archive output and reproducible multi-architecture builds if the native route cannot cover all targets simply.
3. **Protocol/configuration code:** compare existing upstream parsers, maintained crates and protocol-specific modules before introducing new dependencies. Do not replace protocol parsing without byte-for-byte/config-semantic fixtures and compatibility tests.
4. **State and transactions:** evaluate existing platform-native atomic file APIs and current transaction contracts before creating new storage, lock, cache or migration layers.

## Methods and tools

- Git provenance: `git merge-base`, `git log --graph --left-right`, `git diff --stat`, `git range-diff`, exact SHA and PR-head comparisons; keep upstream mirror, qualification branch and product PR stacks distinct.
- Dependency audit: `cargo metadata --locked`, `cargo tree -e features`, `cargo tree -d`, `cargo machete`, `cargo deny` and `cargo audit`. Any proposed dependency must be justified by maintenance, target support, license, binary size and security.
- Rust quality: `cargo fmt --check`, `cargo clippy --all-targets --all-features`, Full/Light test matrices, coverage where useful, property/fuzz tests for untrusted protocol parsers, and regression tests for failure paths.
- Frontend/build: `npm ci`, TypeScript checks, ESLint, Vitest, deterministic locale generation, Full/Light asset verification, ShellCheck and packaging fixtures.
- OpenWrt qualification: official SDK builds for supported targets, inspect package control metadata and archive contents, extract the packaged ELF and verify its architecture, ABI, SHA-256 and exact source provenance; use a disposable OpenWrt VM/QEMU or staging device for procd/UCI/ubus install, upgrade, rollback and recovery tests.
- Runtime/performance: compare cold start, steady-state RSS, peak memory, CPU, flash writes, file descriptors, startup/recovery time and service availability on the same hardware/firmware and traffic fixture. Do not infer router resource savings from source LOC or checkout size.

## Independent acceptance evidence

A target architecture is accepted only when:
- clean-checkout builds are reproducible from pinned inputs;
- Full and Light tests, frontend tests, lint, formatting and target-specific package jobs pass on the exact candidate SHA;
- package contents contain the expected binary/assets and their checksums match the recorded source/artifact receipt;
- installation, upgrade, failed-upgrade recovery and rollback pass on disposable OpenWrt and supported Entware fixtures;
- Core lifecycle and router network invariants remain unchanged unless separately authorized;
- replacing or updating one secondary adapter does not require changes to unrelated domains;
- resource/performance measurements improve or remain within explicitly agreed budgets;
- an independent reviewer can reproduce the evidence from the documented commands and artifacts.

No architecture change, merge, release, deployment or router operation is authorized by this baseline alone.
