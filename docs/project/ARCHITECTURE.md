# Tachyon Fork — Architecture

Canonical source-derived architecture map for Joka-kun/tachyon. Current integrated source baseline audited 2026-12-06: branch `product` at commit `35b3516a573c467b9f9554e549c19669a16cba2c`. Use `docs/project/PROJECT_STATUS.md` and `docs/project/ROADMAP.md` for current Git, CI and work status. Historical extraction notes are labeled where they predate this baseline.

## Source-of-truth boundary

- Derive the target architecture from this fork's actual repository, locked dependencies, tests, build/package metadata, official upstream Tachyon source/documentation and verified behavior of this fork.
- The installed HomeLab deployment is not the architectural baseline or target source of truth; it is being replaced by our own system. Do not copy its topology, configuration or assumptions into Tachyon. Use it only as a migration/compatibility reference when explicitly required.
- Use the integrated `product` branch as the current fork source of truth. Closed PRs are historical provenance; do not reconstruct the product from stale PR heads. `main` remains the default branch. The single `qualification/product-upstream-config-plan-projection-20261206` ref is workflow-managed staging for generated frontend commits and ARM64 package qualification; keep it while the CI workflow references that prefix.


## Evidence inspected

Exact source baseline: `35b3516a573c467b9f9554e549c19669a16cba2c`.

- Cargo.toml — `1afb91411c170e5ff4e9de15c4157ca05f79313a`
- Cargo.lock — `b954d8b1a8bcdc47de44c5e254dc256a837815a0`
- src/main.rs — `7599293d6d9add4321935045b6e239908808b803`
- src/store.rs — `8f04f0aa6476c3911a6d7203af6ef151e317517a`
- src/config_gen.rs — `01f55e4b1001173c5b5bff1777d0ef502f63274e`
- src/core_mgr.rs — `489686fb106f238b21612a702dec8688d6b55944`
- src/api.rs — `e8193d9675fd92c66292ae5bc1118ee5b0056483`
- src/ubus_bridge.rs — `7194957dfa0cc057a6d91700264afdd39ff14922`
- src/snapshots.rs — `56b2e1eed0524726bd19903d8b3631a32f22c595`
- src/diagnostics.rs — `37478db4afe630f6c1c4ed3b2e220c57772fd0a9`
- src/net_stack.rs — `08ab2ec492f4111282e52e99ef468e821ba60345`
- src/tg_bot.rs — `1c53a21178cd825618876d957fe498ea5fb3c23f`
- src/tg_bot/ops.rs — `103b62e17888ffb4db5dec8123263420ced0f91f`
- src/tg_bot/menus.rs — `115693442cf6567b7a3066217e49dde11211ab7b`
- src/smart_detect.rs — `63107fd8aa5549cc1a2b9eface1b2fba9434b3d0`
- fe-app-tachyon/package.json — `c9291387aa6968192aa655296950e0ca0f6b2c88`
- fe-app-tachyon/build-views.js — `a31189e48fcf1cd1b9f991518b722c752cef188a`
- .github/workflows/ci.yml — `4bdfa66e1a1dab0aae0b7223dfb2082be7d8540d`

Blob IDs identify the inspected file contents; they do not replace checking the current branch HEAD. Findings below distinguish direct source observations from architectural proposals. No runtime speedup is inferred from source size or clone counts.

## Executive assessment

Tachyon already has a deliberately compact deployment boundary: one Rust control-plane executable, ten direct Cargo dependencies, feature-gated Full/Light builds, a small custom Tokio HTTP host, native OpenWrt integration and a separately managed Tachyon Core process.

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
- Multi-step configuration writes acquire the process-wide UCI transaction gate as the outer lock, then follow UCI -> mirror -> commit -> Store. REST mutation helpers hold the gate through Store commit and JSON/UCI publication; profile, snapshot and reset replacements hold it from paired capture through commit.
- Read-only handlers should capture the smallest immutable projection they need, release guards before slow I/O, and avoid cloning the full store or live telemetry when a small view will do.
- Preserve lock acquisition order when multiple state guards are needed. Do not hold Store read/write guards across network, filesystem or process I/O. The UCI gate is an intentional outer serialization boundary for the bounded commit/publication sequence; keep network and Core-process awaits outside it.
- The blocking_read and blocking_write wrappers are test-only fixtures, gated with cfg(test). They are not a production synchronous access path.
- The current parent boxes the AI Doctor v4 provider/tool-loop future at the production entry point and at the three test call sites to keep it off constrained 512 KiB thread stacks. The exact-head test run must confirm this is sufficient; do not raise RUST_MIN_STACK to hide the failure.
- Do not replace a short clone with serialization or network work while holding a read lock unless measured lock wait/hold data demonstrates that the trade-off is safe.
- Persistent router configuration, volatile telemetry, session state, UCI compatibility data and derived caches must remain distinct concepts even if they share one process.

## Build, dependency and packaging model

- Cargo.toml defines a default Full feature set and a Light build with no default features. Both configurations are required for shared Rust changes.
- The manifest has ten direct dependencies: anyhow, base64, miniz_oxide, num-bigint, rand, serde, serde_json, sha2, tokio and x25519-dalek.
- Cargo.lock contains 58 package records. It locks syn 2.0.119 and syn 3.0.10; this is a transitive major-version split. Inspect the consuming crates before attempting to remove either version.
- The audited product tree contains 647 tracked files, including 42 Rust, 373 TypeScript/TSX and 82 JavaScript files. The repository also contains generated UI assets, locales, platform scripts, fixtures and package inputs; file count alone does not establish dead code.
- fe-app-tachyon is the TypeScript source/build project. Its build runs type checking and tsup, then build-views.js converts src/views/*.ts into LuCI JavaScript.
- build-views.js writes to the Full or Light LuCI package tree. The Light build removes Full-only view outputs and require directives. It also compiles locales/tachyon.ru.po into static i18n_ru.js to avoid embedding the large PO catalog in the Rust binary. These generated outputs and PO/POT sources must not be deleted as apparent duplicates.
- tools/build_openwrt_pkg.py and tools/build_entware_pkg.py use Python standard-library modules. Their package layouts are separate target contracts; preserve their metadata and exact payload provenance.
- CI includes frontend/locale checks, ShellCheck/packager checks, Rust formatting and Full/Light Clippy/tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 atomic compatibility, musl cross-compilation and qualified ARM package builds.

## Source concentration

Current line counts from the exact product source baseline `35b3516a573c467b9f9554e549c19669a16cba2c`:

| File | Lines |
|---|---:|
| src/config_gen.rs | 36,228 |
| src/ubus_bridge.rs | 27,263 |
| src/store.rs | 17,592 |
| src/diagnostics.rs | 14,347 |
| src/core_mgr.rs | 13,240 |
| src/net_stack.rs | 10,928 |
| src/api.rs | 7,115 |
| src/tg_bot/menus.rs | 6,674 |
| src/tg_bot/ops.rs | 4,226 |
| src/snapshots.rs | 3,712 |
| src/tg_bot.rs | 3,309 |
| src/transaction.rs | 2,372 |
| src/smart_detect.rs | 2,192 |

These figures identify review and ownership pressure, not runtime bottlenecks. Split only cohesive responsibilities with explicit inputs/outputs and regression coverage. Do not split a file solely to reduce line count.

## Current integrated improvements

The following changes are present in the audited `product` baseline:

- **Store and transaction correctness:** versioned candidate writes, explicit expected-revision replacements, stale-write rejection before expensive validation and again at publication, and a single transaction authority.
- **Mirror publication:** compact committed-store projections and serialized JSON/UCI publication; slow persistence and cache work runs after releasing the Store guard.
- **Read-only projections:** diagnostics, route-matching, Telegram device views and selected menus capture only proven inputs. The Telegram route-trace handler deliberately keeps a full Store snapshot because Core route-check reconciliation reads additional fields; do not substitute the route-matching projection there.
- **Telegram hot paths:** DNS, notification, fuzzer-apply, bot-settings, quick-toggle and proxy-menu rendering use narrow projections. Settings updates avoid a redundant second Store clone. Firewall quick-toggle uses `network_stack_projection`.
- **Lock lifetime:** Telegram settings and proxy menus read runtime state separately from Store state rather than nesting those locks.
- **WARP registration:** `WarpRegistrationSnapshot` copies only the raw target, selected-section transport fields and bounded mixed-proxy ports. Fallback order and duplicate-port handling have regression coverage; the error hint now reads the compact snapshot.
- **Smart Detect:** compile the outbound probe plan and resolve live leaf outbounds once per poll cycle, then reuse the same probe-name set across candidate domains. The worker uses a bounded read projection rather than cloning the full Store.
- **LKG promotion:** automatic and manual paths share an async helper that moves file persistence to `spawn_blocking`; the captured Store revision remains stable through promotion.
- **Telegram snapshots:** file downloads use `tokio::fs::read` rather than synchronous reads on Tokio workers.
- **Config-plan API:** uses `startup_projection()` rather than cloning the full Store; report, compiled Core JSON and nftables output are regression-tested against the full Store.
- **Profile import and UCI serialization:** propagates transaction errors; REST mutations keep the UCI gate through commit and mirror publication; profile/snapshot/reset replacements hold it across capture-to-commit, with a competing-writer regression.
- **UCI import no-op detection:** compares only Store fields the importer/migration can mutate, excluding `device_registry`; regression coverage confirms unrelated device changes do not force a Store rewrite.
- **CoreManager lifecycle:** component actions propagate transaction, apply/reload and stop failures; persisted-but-not-applied states are distinguished from full success.
- **CLI Store-read boundaries:** Store-independent commands dispatch before a full snapshot; server-fleet operations use the dedicated fleet projection; subscription selector resolution uses a graph-only projection without subscription payloads/credentials/cache; service-health checks use route-only section/condition/source fields and are parity-tested against full Store targets; unclassified configuration-dependent and mutation commands keep the safe full-Store fallback.

## Remaining improvement candidates

- **API/UBUS/Telegram mutation paths:** retain full versioned candidate snapshots unless a purpose-built delta transaction can preserve expected-revision checks, validation, rollback and mirror publication. Do not replace these with ad-hoc partial writes.
- **Other API/UBUS/Telegram read paths:** continue distinguishing full configuration exports and revision-bound mutation candidates from read-only consumers that can use narrow projections. The subscription CLI selector and service-health target builder no longer need the full Store; their field-level projections and parity tests are integrated.
- **Route explanation:** a narrow route-matching projection is valid for the pure matcher, but the Core route-check reconciliation path currently requires more Store fields. Keep its full snapshot until the complete consumer graph is refactored and parity tests prove a smaller contract.
- **Snapshot metadata:** parse only the metadata needed and skip large payloads with `IgnoredAny`. Avoid `#[serde(untagged)]` for the direct/wrapped envelope where it buffers a `Content` tree; use a streaming visitor and preserve direct/wrapped/legacy compatibility.
- **JSON redaction:** in-place redaction of owned diagnostic context should use an explicit work stack rather than recursive object/array traversal. Preserve sensitive-key semantics and parity tests.
- **LKG lock duration:** consider writing to a temporary file and publishing only after a revision recheck, so disk latency need not hold a Store read guard; preserve atomicity and crash recovery.
- **Measurement:** capture lock wait/hold time, allocations, CPU and peak RSS on identical target hardware before making performance claims.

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


## Candidate internal module boundaries — source inventory at `74efa1d6`, 2026-12-06

This is a source-derived extraction map, not a claim that modules have already been split. Revalidate against the final integrated tree before extracting.

- `src/config_gen.rs` contains proxy URI/protocol parsing and subscription normalization, outbound construction, routing/DNS rule compilation, inbound/server generation and final Core JSON assembly. Keep parsing as a pure input-to-normalized-model boundary and compilation as a separate pure model-to-Core-JSON boundary. First extraction candidate: private `config_gen/uri` with compatibility re-exports.
- `src/ubus_bridge.rs` combines file/CGI operations, LuCI/UBUS transport, component CLI dispatch, UCI import/rollback, JSON mirror publication and cache generation. CLI dispatch is the clearest extraction candidate after the read-model boundaries stabilize; UCI rollback/publication should be extracted only after revision and section-seed contracts are final.
- `src/store.rs` combines models/defaults, condition normalization, JSON/UCI conversion, session persistence, migrations and Store locking. Begin with model/default definitions and pure JSON compatibility conversion; keep AppState, versioning and transaction-facing methods together until ownership is explicit.
- `src/diagnostics.rs` has separable report assembly, quick-fix execution, incident persistence, route explanation/rule tracing and network checks. Share immutable diagnostic projections; do not create a second mutation authority.
- `src/core_mgr.rs` combines Core process lifecycle, Core API operations, telemetry and subscription fetch/parse. Preserve the external Core process boundary; a later split can separate lifecycle from subscription transport/parsing without another service or framework.

Extraction order: CLI adapter after its read-model paths qualify; URI parsing/compiler separation next; diagnostics after shared projections stabilize; Store and CoreManager last. Each extraction must preserve public re-exports, Full/Light behavior and exact output parity. No line-count-only refactor.


## CLI Store-read boundaries

The integrated `product` source separates three read costs rather than replacing the full Store with a placeholder:

1. Store-independent LiveTelemetry/filesystem/AppState commands dispatch before allocating a Store snapshot.
2. Server status and probe commands read individual settings scalars or use `RouterStoreData::server_fleet_projection()`, which copies only sections, outbound sources, outbound groups and balancers—the exact inputs consumed by server-fleet construction and section ownership lookup.
3. Subscription update commands use `subscription_cli_projection()`, retaining section/group/balancer reference edges and source identity fields while omitting subscription payloads, cached nodes, credentials and unrelated settings. `service_health_check` uses `service_health_projection()` with route-selection inputs only; resolver and full-vs-projected target parity tests protect behavior.
4. The config-plan API uses `startup_projection()` and runs CPU-heavy analysis/compilation in `spawn_blocking` after releasing the Store read guard.
5. Other configuration-dependent and mutation commands retain the full Store snapshot fallback.

The server-fleet projection deliberately excludes settings, conditions, inbounds, parental profiles/schedules, Telegram state, device metadata and migration markers. Methods that need a scalar setting must copy that scalar from the real Store separately; do not read it from `empty_base()`. Release owned projections and generated outbound maps before any network await. The `stability_status` path should not perform report-only DNSMasq/daemon probes.

The previous stacked candidate sequence (#220 → #230 → #261 → #263 → #271) is historical. The active branch inventory is `main` + `product` plus one workflow-managed qualification staging ref, with zero open PRs. Keep the explicit full-Store fallback for all unclassified methods.
