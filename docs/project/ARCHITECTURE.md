# Tachyon Fork — Architecture

Canonical source-derived architecture map for Joka-kun/tachyon. Exact inspected baseline: branch qualification/product-upstream-architecture-stack-20261204 at commit e3a85107fab63ae4a9b634c5e530ef191bdbb419. This document describes the inspected source tree, not unmerged candidate branches. Use docs/project/PROJECT_STATUS.md and docs/project/ROADMAP.md for current qualification state and work priorities.

## Source-of-truth boundary

- Derive the target architecture from this fork's actual repository, locked dependencies, tests, build/package metadata, official upstream Tachyon source/documentation and verified behavior of this fork.
- The installed HomeLab deployment is not the architectural baseline or target source of truth; it is being replaced by our own system. Do not copy its topology, configuration or assumptions into Tachyon. Use it only as a migration/compatibility reference when explicitly required.
- Keep the current parent implementation separate from unmerged candidate PRs. Candidate branches are hypotheses until merged and revalidated.


## Evidence inspected

- Cargo.toml — a05f8b0b9da882dc652159ed5a9cee0a329af37f
- Cargo.lock — ff3f8fc6e8b180a8c91dca94054a41285debf305
- src/main.rs — d0145f4fb50560563b5465d441da4bfb88aa721e
- src/store.rs — 409f46deac8035e7e4f3eacad3efbf047d7fc410
- src/config_gen.rs — 114d68ab192a82192cedf7eb4da4f7c647bb6e60
- src/core_mgr.rs — 11541d96098694a8a689eb45777d418cc0959cfc
- src/api.rs — 140d1e748216700acaa0956461b186f80795fd14
- src/ubus_bridge.rs — f3471b395a2c594327a3bf8cb6edeb262e6465ca
- src/snapshots.rs — 1cb8bb87e9e547470cef1344925a4733f5e3a03e
- src/diagnostics.rs — ce52f5ea08b1fbf126d77775c995d52a15fc72c2
- src/net_stack.rs — b6b66250b7ed4cec8e3aad127443056b033d9ca7
- src/tg_bot.rs — 0b7857d79312391f9eda6502b4e96396775c3481
- fe-app-tachyon/package.json — bb77769b6c3580f0c9703691494cd358301197c2
- fe-app-tachyon/build-views.js — e29a1c680e0088d75525a268ab9b9ed969c44a23
- .github/workflows/ci.yml — 825cd5239e826c7609c2604042394cd26cbd6e30

Blob IDs identify the inspected file contents; they do not replace checking the current branch HEAD. Findings below distinguish direct source observations from architectural proposals. No runtime speedup is inferred from source size or clone counts.

## Executive assessment

Tachyon already has a deliberately compact deployment boundary: one Rust control-plane executable, nine direct Cargo dependencies, feature-gated Full/Light builds, a small custom Tokio HTTP host, native OpenWrt integration and a separately managed Tachyon Core process.

The dominant maintainability cost is concentrated source ownership and state coordination inside a few very large Rust modules, plus the need to keep REST, UBUS/LuCI, MCP, Telegram, CLI and background workers consistent over one canonical state model.

The correct default is not a framework rewrite, microservice split or wholesale dependency replacement. Keep the one-process deployment model. Simplify ownership, lock/copy paths and internal boundaries in small, testable changes. Adopt an existing component only when it removes more complexity than it introduces.

## System shape

Tachyon is a single Rust 2024 executable. The controller configures and observes a separately maintained Tachyon Core executable; this fork does not own or rebuild Core.

    LuCI / REST / MCP / Telegram / CLI
                    |
              thin adapters
                    |
          shared application operations
                    |
       +------------+-------------+
       |            |             |
    compiler    transactions   diagnostics
       |            |             |
       +------------+-------------+
                    |
          canonical AppState/store
                    |
       persistence + UCI compatibility
                    |
       OpenWrt / Entware platform edges
                    |
    ubus / UCI / nftables / routes / dnsmasq

       CoreManager ---- process/API boundary ---- tachyon-core
       Updater -------- versioned component boundary

This is a target boundary model, not a claim that the current source already has every separation. Large modules still combine multiple responsibilities.

## Runtime and component inventory

| Component | Observed responsibility | Boundary to preserve |
|---|---|---|
| src/main.rs | Composition root, early CLI handling, runtime construction, daemon startup/shutdown and worker startup | Keep orchestration here; avoid moving domain logic into main |
| src/store.rs | RouterStoreData, LiveTelemetry, AppState, persistence, migrations, normalization, sessions and revision/generation tracking | One canonical owner for persistent router state |
| src/transaction.rs | Candidate validation, config-plan analysis, checked commits and rollback-oriented state transitions | Single checked mutation authority |
| src/config_gen.rs | URI parsing, validation/normalization and generation of native Core JSON | Pure input-to-output compiler; no process or disk lifecycle |
| src/core_mgr.rs | Core process lifecycle, Core API, subscriptions, probes and reconcile/watchdog coordination | Core remains a replaceable external component |
| src/api.rs | HTTP listener/request parsing, REST/auth/session routes and MCP HTTP dispatch | Transport adapter; preserve wire contracts |
| src/ubus_bridge.rs | LuCI assets/translations, ubus JSON-RPC, UCI, file/CGI and component CLI bridge | OpenWrt compatibility adapter; preserve batch/apply semantics |
| src/snapshots.rs | Profile import/export, snapshot metadata, transfer tickets and binary backup/rollback | Explicit integrity and recovery boundary |
| src/net_stack.rs and src/net_stack_iptables.rs | nftables, policy routing, DNS forwarding and native network apply/restore | Platform side effects behind a narrow adapter |
| src/diagnostics.rs and src/ai_doctor.rs | Health checks, route explanation, diagnostics and repair actions | Read-only projections separate from mutation candidates |
| src/tg_bot.rs and src/tg_bot/* | Telegram commands, observer, menus and notification paths | Adapter consumes shared operations; does not become a second state owner |
| src/updater.rs and src/watchdog.rs | Versioned component update, health, integrity, recovery and reconciliation | Keep rollback and component version boundaries explicit |
| src/platform.rs, src/platform_keenetic.rs, src/sys_info.rs | Platform/path/storage discovery, durable writes and host telemetry | OpenWrt/Entware portability |
| src/mcp.rs | MCP stdio and tool dispatch | Keep protocol transport separate from domain operations |

## State and concurrency model

- AppState.data is the versioned StoreDataLock around persistent RouterStoreData. Async read/write guards are the production access path; mutable guards advance an in-memory revision.
- AppState.live is a separate async lock around volatile LiveTelemetry and bounded runtime observations.
- Store mutations should continue through the established candidate/validation/transaction path. Candidate revisions are checked before and after validation; a read projection must never become a persisted mutation candidate.
- Read-only handlers should capture the smallest immutable projection they need, release guards before slow I/O, and avoid cloning the full store or live telemetry when a small view will do.
- Preserve lock acquisition order when multiple state guards are needed. Do not hold a Tokio guard across network, filesystem, process, or other async operations.
- The blocking_read and blocking_write wrappers are test-only fixtures, gated with cfg(test). They are not a production synchronous access path.
- The current parent boxes the AI Doctor v4 provider/tool-loop future at the production entry point and at the three test call sites to keep it off constrained 512 KiB thread stacks. The exact-head test run must confirm this is sufficient; do not raise RUST_MIN_STACK to hide the failure.
- Do not replace a short clone with serialization or network work while holding a read lock unless measured lock wait/hold data demonstrates that the trade-off is safe.
- Persistent router configuration, volatile telemetry, session state, UCI compatibility data and derived caches must remain distinct concepts even if they share one process.

## Build, dependency and packaging model

- Cargo.toml defines a default Full feature set and a Light build with no default features. Both configurations are required for shared Rust changes.
- The manifest has nine direct dependencies: anyhow, base64, num-bigint, rand, serde, serde_json, sha2, tokio and x25519-dalek.
- Cargo.lock contains 56 package records. It locks syn 2.0.119 and syn 3.0.10; this is a transitive major-version split. Inspect the consuming crates before attempting to remove either version.
- The recursive source tree contains 637 tracked files, including 34 Rust and 373 TypeScript/TSX files. The repository also contains generated UI assets, locales, platform scripts, fixtures and package inputs; file count alone does not establish dead code.
- fe-app-tachyon is the TypeScript source/build project. Its build runs type checking and tsup, then build-views.js converts src/views/*.ts into LuCI JavaScript.
- build-views.js writes to the Full or Light LuCI package tree. The Light build removes Full-only view outputs and require directives. It also compiles locales/tachyon.ru.po into static i18n_ru.js to avoid embedding the large PO catalog in the Rust binary. These generated outputs and PO/POT sources must not be deleted as apparent duplicates.
- tools/build_openwrt_pkg.py and tools/build_entware_pkg.py use Python standard-library modules. Their package layouts are separate target contracts; preserve their metadata and exact payload provenance.
- CI includes frontend/locale checks, ShellCheck/packager checks, Rust formatting and Full/Light Clippy/tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 atomic compatibility, musl cross-compilation and qualified ARM package builds.

## Source concentration

Current line counts from the exact parent branch:

| File | Lines | Bytes |
|---|---:|---:|
| src/config_gen.rs | 39,075 | 1,480,222 |
| src/ubus_bridge.rs | 24,020 | 927,113 |
| src/store.rs | 16,670 | 656,500 |
| src/diagnostics.rs | 14,436 | 523,530 |
| src/core_mgr.rs | 12,161 | 484,476 |
| src/net_stack.rs | 10,770 | 395,150 |
| src/api.rs | 6,257 | 251,264 |
| src/tg_bot/menus.rs | 6,676 | 218,901 |
| src/snapshots.rs | 2,771 | 94,422 |

These figures identify review and ownership pressure, not runtime bottlenecks. Split only cohesive responsibilities with explicit inputs/outputs and regression coverage. Do not split a file solely to reduce line count.

## Active improvement boundaries (not yet part of the baseline)

The following are candidate workstreams tracked in the canonical roadmap and project status. They are not part of the inspected baseline until their changes are integrated and exact-head qualification passes.

- **Read-only projections and lock lifetime:** API, UBUS, diagnostics and Telegram handlers should capture the smallest immutable view they need. Perform sorting, discovery, network/process calls and filesystem work after releasing Store/Live guards. Preserve the established Store-before-Live lock order.
- **Component CLI dispatch:** Commands that do not need persistent router data should be dispatched before cloning the full store. Commands that need it retain the safe snapshot fallback. Keep command-alias classification tests alongside the dispatch boundary.
- **Snapshot metadata:** Listing and retention paths should parse only the metadata needed and skip large payloads with `IgnoredAny`. Avoid `#[serde(untagged)]` for the direct/wrapped envelope: the locked Serde derive implementation buffers a `Content` tree before applying ignored fields. Use a streaming visitor and preserve direct/wrapped/legacy compatibility.
- **JSON redaction:** In-place redaction of owned diagnostic context should use an explicit work stack rather than recursive object/array traversal. Preserve sensitive-key semantics and parity tests.
- **Store and transaction correctness:** Full replacements carry an expected revision captured before preparation. Partial mutations use versioned candidates. No stale snapshot may publish JSON/UCI mirrors or overwrite newer state.
- **Mirror publication:** Serialize publishers, capture an owned committed snapshot under a short Store guard, merge section maps as a pure operation, then perform file/cache publication after releasing the Store guard.
- **Subscription and panel authentication:** Reconcile overlapping source-revision, subscription-refresh and panel-auth compare-and-apply candidates into one canonical path with explicit conflict and rollback behavior.
- **Network quick fixes and event observers:** Use narrow immutable projections for FlowOffloadGuard and observer/event paths; preserve event order, bounded memory, lock order and notification semantics.

Candidate PRs remain isolated and Draft until the parent is stable, their exact commit is tested, cross-target/package provenance is verified, and any performance claim is measured on the same target hardware.

## Cleanup and simplification policy

- No tracked source or asset file is deleted in this architecture pass.
- Earlier cleanup candidates tachyon.ru.lmo, divider_stream.svg, fe-app-tachyon/.env.example and tmp_msg.txt are absent from the current parent tree.
- Preserve TypeScript sources, generated LuCI Full/Light assets, PO/POT files, screenshots, package scripts, install/uninstall hooks, tests, fixtures and platform adapters unless references, generators, CI and package manifests prove they are unused.
- Before deleting a dependency, inspect Cargo.toml, Cargo.lock, source imports, feature gates and Full/Light compilation. The two syn major versions are not removable merely because their names match.
- Keep one binary and the separate upstream Core process. Avoid microservices, new frameworks, generic snapshot abstractions and extra dependencies without a measured need.

## Verification standard

Every source change must be checked on its exact commit:

1. Rust formatting and Full/Light Clippy.
2. Full/Light unit tests and frontend/locale tests where applicable.
3. Service-probe prerequisites, Pure-Rust dependency tree and MIPS32 atomic compatibility.
4. Supported musl cross-target checks and ARM package build/provenance.
5. Regression tests for API/output parity, transaction conflicts, event ordering, snapshot compatibility and rollback as applicable.
6. Matched-device benchmarks for any performance claim: same router, firmware, dataset, command, build profile and measurement method; record latency, CPU, RSS, allocation/parse cost and lock wait/hold.

A passing older commit does not qualify a newer commit. No merge, package promotion, install or deployment is implied by a green CI run.


## Candidate internal module boundaries — source inventory at `e3a85107`, 2026-12-05

This is a source-derived extraction map, not a claim that modules have already been split. Revalidate against the final integrated tree before extracting.

- `src/config_gen.rs` contains proxy URI/protocol parsing and subscription normalization, outbound construction, routing/DNS rule compilation, inbound/server generation and final Core JSON assembly. Keep parsing as a pure input-to-normalized-model boundary and compilation as a separate pure model-to-Core-JSON boundary. First extraction candidate: private `config_gen/uri` with compatibility re-exports.
- `src/ubus_bridge.rs` combines file/CGI operations, LuCI/UBUS transport, component CLI dispatch, UCI import/rollback, JSON mirror publication and cache generation. CLI dispatch is the clearest extraction candidate after #220/#230/#236/#254 stabilize; UCI rollback/publication should be extracted only after #257/#253/#256 lock and seed contracts are final.
- `src/store.rs` combines models/defaults, condition normalization, JSON/UCI conversion, session persistence, migrations and Store locking. Begin with model/default definitions and pure JSON compatibility conversion; keep AppState, versioning and transaction-facing methods together until ownership is explicit.
- `src/diagnostics.rs` has separable report assembly, quick-fix execution, incident persistence, route explanation/rule tracing and network checks. Share immutable diagnostic projections; do not create a second mutation authority.
- `src/core_mgr.rs` combines Core process lifecycle, Core API operations, telemetry and subscription fetch/parse. Preserve the external Core process boundary; a later split can separate lifecycle from subscription transport/parsing without another service or framework.

Extraction order: CLI adapter after its current read-model PRs qualify; URI parsing/compiler separation next; diagnostics after shared projections stabilize; Store and CoreManager last. Each extraction must preserve public re-exports, Full/Light behavior and exact output parity. No line-count-only refactor.


## CLI Store-read boundaries

The current CLI optimization stack separates three read costs instead of replacing the full Store with a placeholder:

1. Store-independent LiveTelemetry/filesystem/AppState commands dispatch before allocating a Store snapshot.
2. Server status and probe commands read individual settings scalars or use `RouterStoreData::server_fleet_projection()`, which copies only sections, outbound sources, outbound groups and balancers—the exact inputs consumed by server-fleet construction and section ownership lookup.
3. Configuration-dependent and mutation commands retain the full Store snapshot fallback.

The server-fleet projection deliberately excludes settings, conditions, inbounds, parental profiles/schedules, Telegram state, device metadata and migration markers. Methods that need a scalar setting must copy that scalar from the real Store separately; do not read it from `empty_base()`. Release owned projections and generated outbound maps before any network await. The `stability_status` path should not perform report-only DNSMasq/daemon probes.

Current candidate stack: #220 → #230 → #261 → #263 → #271. #261/#263/#271 remain Draft until their exact-head Full/Light, Clippy, tests and target package checks pass and the stacked branches are reconciled. Preserve the explicit full-Store fallback for all unclassified methods.
