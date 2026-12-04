# Architecture — Tachyon Fork

Last inspected: 2026-12-05 (UTC)

## Scope and evidence

This is a source-backed description of the Rust 2.0 integration line in `Joka-kun/tachyon`, branch `integration/product-upstream-20261204`. At the latest recorded comparison, it was 90 commits ahead and 0 behind upstream `Dushnilin/tachyon:2.0` (upstream base `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`). The branch head itself must be rechecked before any rebase or promotion.

The inspection starts from repository source and build metadata, not prior diagrams:

- `Cargo.toml`: blob `a05f8b0b9da882dc652159ed5a9cee0a329af37f`
- `src/main.rs`: `8f2624472c2234384151d8d73adeb8ab7ef70d9b`
- `src/store.rs`: `f4c38765a1a1498f74e0a1313b6bca942ef9f2c0`
- `src/config_gen.rs`: `2b7c5be5f37cc463e74656a96d0eb126bf436a0c`
- `src/core_mgr.rs`: `112c215466ffadaac41720c3b0d4bc5077e9fc9e`
- `src/api.rs`: `884d5c4948ec9ffff3c9ec648f158e4c1a8cad78`
- `src/ubus_bridge.rs`: `8fae52c7af83f43adfc7d92be3a7e309128ffd1f`
- `src/transaction.rs`: `57aae0e85762f9a286622708afaf8fe2cba8a70b`
- `src/snapshots.rs`: `2e20256c3a68ca400de3692de8dfae66d40bdc89`
- `src/updater.rs`: `29de384532be2f1de95d9731c376270254f23c8f`
- `src/watchdog.rs`: `e8b9fd5622ff3028d2dcffa69ab1f6958b0a1bec`
- `src/platform.rs`: `37c04114d011ba29fe963a75fd607948aaeb1fa1`
- `src/net_stack.rs`: `b6b66250b7ed4cec8e3aad127443056b033d9ca7`

These are file blob identities, not a substitute for rechecking the branch HEAD. Findings below distinguish direct source observations from proposed changes. Runtime performance has not been inferred from source size or clone counts.

## Executive assessment

The product is already intentionally compact at the deployment boundary: one Rust binary, nine direct Cargo dependencies, feature-gated Full/Light builds, no web framework, native OpenWrt integration, and a separately managed upstream `tachyon-core` process.

The dominant architectural cost is not an excess of services or third-party crates. It is the concentration of unrelated responsibilities and state ownership inside several very large Rust modules, plus unclear dependency direction between the store, configuration compiler, API adapters and lifecycle code.

Therefore the default strategy is **not** a framework rewrite, microservice split or wholesale dependency replacement. Keep the one-process deployment model and simplify internal boundaries, state ownership and lock/copy paths in small, testable steps.

## Current runtime and deployment shape

1. `src/main.rs` is the binary root (the inspected branch has no `src/lib.rs`). It performs early CLI handling, local CLI-to-daemon forwarding, loads the store, creates `CoreManager`, and starts the daemon/API and background workers.
2. The Tokio runtime is current-thread, with up to four blocking threads and a 512 KiB thread stack. The HTTP host is implemented over `tokio::net::TcpListener`; `api.rs` documents bounded concurrency of 256 and a 2 MiB request limit.
3. `tachyon-core` remains a separate executable. `CoreManager` owns its process lifecycle and communicates with its API; it must remain independently versioned and upstream-owned.
4. The Rust process embeds the LuCI SPA and serves static assets/translations, JSON-RPC ubus, UCI operations, file/CGI helpers and CLI operations through `ubus_bridge.rs`.
5. REST and MCP are exposed through the HTTP host; MCP also has a stdio command path. Telegram, AI Doctor, AdGuard Hosts, Smart Detect and other capabilities are feature-gated.
6. OpenWrt networking is applied through native nftables/policy-routing/dnsmasq mechanisms. Platform code handles OpenWrt and Entware paths and durable writes; Entware retains its own init integration.

## Component inventory

| Component | Observed responsibility | Boundary to preserve |
|---|---|---|
| `main.rs` | CLI, daemon startup/shutdown, runtime construction, background-worker startup | Composition root only; avoid moving domain logic here |
| `store.rs` | `RouterStoreData`, `LiveTelemetry`, `AppState`, JSON persistence, migration/normalization, sessions and generation/fingerprint tracking | One canonical owner for persistent router state |
| `config_gen.rs` | Proxy URI parsing, validation/normalization helpers and generation of native Core JSON | Pure input-to-output compilation; no process or disk lifecycle |
| `transaction.rs` | Config planning and checked mutation flow, including Last Known Good handling | Single checked mutation/commit authority |
| `core_mgr.rs` | Core process lifecycle, Core API, watchdog/reconcile loop, subscriptions and probes | Core remains a replaceable external component |
| `api.rs` | HTTP/1.1 listener, request parsing, REST/auth/session routes and MCP routing | Transport adapter; preserve wire contracts |
| `ubus_bridge.rs` | LuCI assets/translations, ubus JSON-RPC, UCI, file/CGI and CLI bridge | OpenWrt compatibility adapter; preserve LuCI batch/apply semantics |
| `snapshots.rs` | Profile import/export, configuration snapshots and streaming binary backup/rollback | Explicit integrity and recovery boundary |
| `updater.rs` | Component discovery, release/update orchestration and update state | Update one component without changing Core ownership |
| `watchdog.rs` | WAN/DNS/Core health, integrity checks, escalation and blackbox capture | Safety policy must remain explicit and testable |
| `net_stack.rs` | nftables, policy routing, DNS forwarding and native network apply/restore | Platform side effects behind a narrow adapter |
| `platform.rs`, `sys_info.rs` | Platform/path/storage discovery, durable writes, host and process telemetry | OpenWrt/Entware portability |
| `mcp.rs`, `tg_bot.rs`, optional feature modules | External agent and user-facing adapters/background workers | Adapters consume domain operations; they do not own a second copy of business state |

## Measured source concentration

Line counts and byte sizes from the inspected integration branch:

| File | Lines | Bytes |
|---|---:|---:|
| `config_gen.rs` | 38,910 | 1,471,893 |
| `ubus_bridge.rs` | 23,542 | 910,322 |
| `store.rs` | 16,531 | — |
| `core_mgr.rs` | 12,133 | 483,322 |
| `api.rs` | 6,203 | 249,438 |
| `main.rs` | 875 | 34,073 |

The counts show where review and ownership boundaries are difficult; they do **not** prove that splitting a file improves runtime performance. Split only cohesive responsibilities with explicit inputs/outputs and regression coverage.

## Architectural findings and priorities

### P0 — clarify dependency direction and state ownership

- **Store/config compiler coupling:** On the inspected integration baseline, `store.rs` imports `config_gen` for one production call, `config_gen::detect_country_code`; the two other `config_gen` references in `store.rs` are test-only `compile_core_config` calls. `config_gen.rs` imports store domain types, so this creates an avoidable production dependency cycle.
- **Existing neutral-module implementation — PR #89:** Do not create another `country.rs` or duplicate helper. PR #89 already adds the small pure `src/geo.rs` module, moves `detect_country_code` and `extract_flag_emoji_country_code` there, re-exports them from `config_gen.rs` to preserve existing compiler call sites, and changes the store path to `crate::geo::detect_country_code`. It also avoids temporary lowercase/uppercase strings for ASCII matching and adds tests for flag emoji, Russian/English/city aliases, standalone ISO codes and case-insensitive tokens. The integration baseline does not yet contain `src/geo.rs`; the current #89 branch is 17 commits ahead / 0 behind current #48 head. Its code-bearing run `47386686685` passed 4/4 on `dfb102d`; current #89 head `642e206` differs from that tested SHA only in four PO/POT timestamp files. Reuse this implementation after parser-stack qualification; verify exact package provenance before promotion. No new crate is needed.
- **Platform/store coupling:** `platform.rs` obtains `PortableAtomicU64` through `store`, while `store` also calls platform path and durable-write helpers. PR #39 contains the neutral-module extraction: move the atomic wrapper and MIPS32 mutex fallback into `sync_primitives.rs`; retain `store::PortableAtomicU64` as a compatibility re-export and make `platform` depend on `sync_primitives` directly.
- **Stack-specific port — PR #107:** current branch head `21e569c4ff789d5a5fef00e28df14fb91b6c169a`, rebased onto PR #99 head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, ports the existing #89 `geo.rs` implementation and #39 `sync_primitives.rs` boundary onto the current performance stack. It removes the production `store -> config_gen` and `platform -> store` edges while retaining compatibility paths. New exact-head run `47415696712` is active; Frontend/Locale and ShellCheck/Packager are running, Rust/package gates have not started. The previous run `47414301496` failed at rustfmt on the older parent before Clippy/tests; the formatting correction is now inherited. Do not treat this architecture as qualified until the new exact-head run completes.
- **Persistent state:** `AppState` owns the primary `RouterStoreData`, `LiveTelemetry`, sessions, dirty state, disk fingerprint and generation. Preserve one canonical writer for `tachyon.json`; distinguish persistent configuration from telemetry, session state, UCI compatibility data and derived caches.
- **UCI compatibility:** `ubus_bridge.rs` contains a UCI lock, cached JSON sections, mtime tracking and pending-Core-reload state. Determine which values are derived compatibility caches and which are externally observable state before consolidation. Do not delete or merge them based on naming alone.
- **Lock scope:** `reload_from_disk` currently acquires the store write lock before reading/parsing the file; `save` obtains a read guard while persisting. Any lock-scope change must preserve external UCI/SSH edits, concurrent checked transactions, disk-fingerprint semantics and rollback. Parse-then-publish is only acceptable with generation/fingerprint revalidation and race tests.

### P1 — reduce monolith coupling without changing deployment

- Continue the existing incremental extraction of URI parser families from `config_gen.rs`; preserve protocol recognition order, malformed-input behavior, URI compatibility and generated Core JSON with golden tests.
- Keep the UBUS bridge as a compatibility façade while extracting cohesive CLI/UI/translation groups into private child modules with explicit imports and matching Full/Light feature gates.
- Separate Core process lifecycle, API transport, subscription work and health/reconcile logic only where ownership becomes independently testable and updatable. Do not create another daemon or supervisor.
- Keep REST, UBUS, MCP and Telegram as adapters over shared operations. Do not allow adapter-specific persistence paths to become competing state owners.
- **Read-only Telegram views:** use page-scoped immutable DTOs rather than full `RouterStoreData` clones. At #99 head `33e61a5`, projections cover outbound sources, inbound servers, parental profiles, schedules, routing sections, main menu and system status. Static scan: 41 full-store clones remain (20 read-only, 21 checked transaction/mutation paths); PR #110's stacked head `0235f4d` reduces this to 38. DTO tests cover display fields, fallback labels, quotas, page bounds and section-count parity; full callback/output parity remains a promotion gate. Keep checked mutation candidates intact; do not introduce a generic snapshot framework.
- **Live telemetry read boundaries:** #99 head `33e61a5` has 10 full `LiveTelemetry` clones; PR #110's stacked head `0235f4d` reduces this to 9 by replacing the `render_section_nodes` clone with `core_running` plus visible-page latency values. Six device handlers still pass the full telemetry object to `collect_devices`, although it reads only `lan_devices` before applying `device_registry` and section-route metadata. After the active stack is qualified, clone only `live.lan_devices` into an owned `Vec<LanDevice>` under the read guard, release it, then move the vector into `collect_devices`. Keep empty-list fallback discovery outside the lock; preserve duplicate-IP suppression, registry overlays, routed-section mapping and IP sorting. Never hold a Tokio read guard across an `await`.

### P2 — simplify packaging and cleanup using proof

- Retain the single binary and current small dependency set unless a measured alternative removes more complexity than it adds.
- Delete a tracked file only after checking source references, generators, tests, package manifests, install scripts, docs, runtime consumers and upstream ownership.
- Preserve distinct frontend/LuCI translation and package paths where they are separately consumed. Do not delete platform-specific modules based only on the current router model.

## Ready-made alternatives: decision status

| Area | Candidate | Current decision |
|---|---|---|
| MCP protocol | Official Rust `rmcp` | Evaluate only against the existing HTTP and stdio contracts, feature matrix, target support, binary/RAM cost and test parity; not adopted |
| OpenWrt RPC | `uhttpd-mod-ubus` / native ubus | Evaluate as an adapter boundary; it does not by itself replace the embedded LuCI SPA, translations, UCI transaction semantics or current management API |
| HTTP host | Current Tokio TCP host vs a mature HTTP framework | Keep the current host until an alternative passes protocol compatibility, memory/CPU and cross-target measurements |
| Package creation | Native `apk mkpkg` and `ipkg-build` | Prefer native package tooling where it preserves reproducibility and exact payload provenance |
| State persistence | Existing JSON store + UCI compatibility | Keep current behavior while ownership and migration contracts are mapped; no second database |

No candidate is approved merely because it is mature or popular. A replacement must demonstrate lower total operational complexity, compatible behavior, supported router targets and a clear rollback path.

### External source check — 2026-12-04

- **MCP / official `rmcp`:** The official Rust SDK provides server, stdio and Streamable HTTP transport features. Its current feature set is modular, and the docs show a `default-features = false` configuration to avoid unneeded defaults such as `chrono`. Tachyon currently exposes its own `/mcp` HTTP route through the custom HTTP host and a separate `tachyon mcp` stdio path, with 11 project-specific tools. `rmcp` is a credible protocol implementation candidate, but not a drop-in replacement for the existing route/dispatch and authorization contracts. Prototype only behind the current MCP adapter; compare feature-minimal dependency tree, binary size, RAM, Full/Light builds and exact tool/transport conformance before adopting. Sources: [official RMCP docs](https://rust.sdk.modelcontextprotocol.io/), [official Rust SDK](https://github.com/modelcontextprotocol/rust-sdk).
- **OpenWrt UBUS / `uhttpd-mod-ubus`:** OpenWrt describes this as an HTTP/JSON-RPC proxy for ubus that publishes the `session.*` namespace. The package depends on `uhttpd`, `libubus` and `libblobmsg-json`; the plugin itself is small, but it is not the whole server stack. It could replace a narrow OpenWrt-specific ubus transport edge, but it does not replace Tachyon's embedded LuCI SPA, translations, custom UCI batch/apply behavior, REST/MCP endpoints or Entware integration. It may also introduce a second listener/service and duplicated auth/configuration. Keep it as an adapter-only candidate, not a wholesale replacement. Sources: [OpenWrt package definition](https://git.openwrt.org/openwrt/openwrt/tree/package/network/services/uhttpd/Makefile), [uhttpd ubus implementation](https://github.com/openwrt/uhttpd/blob/master/ubus.c).
- **APK packaging:** OpenWrt 25.12 and newer use APK; OpenWrt's own package build system calls the host `apk mkpkg` from `include/package-pack.mk` and sets deterministic build metadata such as `SOURCE_DATE_EPOCH`. This is the preferred reference implementation for OpenWrt APK creation: use the upstream buildroot/package tooling rather than inventing a parallel APK serializer. Keep the Entware/IPK path separate where that target still requires it. Artifact provenance and payload SHA verification remain mandatory. Sources: [OpenWrt APK guide](https://openwrt.org/docs/guide-user/additional-software/apk), [OpenWrt v25.12 package-pack.mk](https://git.openwrt.org/openwrt/openwrt/tree/include/package-pack.mk?h=v25.12.6).

## Target architecture

Keep one Tachyon control-plane process and the separate upstream Core process:

```text
                   LuCI / REST / MCP / Telegram / CLI
                                  |
                           thin adapters
                                  |
                     shared application operations
                                  |
              +-------------------+-------------------+
              |                   |                   |
        config compiler     checked transactions   diagnostics
              |                   |                   |
              +-------------------+-------------------+
                                  |
                       canonical AppState/store
                                  |
                  persistence + UCI compatibility edge
                                  |
                platform adapters (OpenWrt / Entware)
                                  |
          procd / ubus / UCI / nftables / routes / dnsmasq

       CoreManager ---- process/API boundary ---- tachyon-core
       Updater -------- versioned component boundary (Tachyon/Core/lists)
```

The diagram is a target boundary model, not a claim that the current code already has these separations. In particular, the store/config compiler cycle and UCI/cache ownership still need implementation work.

## Verification and independent evidence

Every architectural change needs:

- Exact-source Full and Light builds, rustfmt, Clippy, unit tests and relevant integration/golden tests.
- Cross-target checks for MIPS32 atomic fallback, musl, ARMv6/ARMv7 and qualified ARM64 packages.
- Exact APK/IPK source identity, metadata, payload SHA-256, file mode and byte-equivalence checks.
- Contract tests for config JSON, URI parsing, REST/UBUS/MCP, UCI batch/apply, transactions, backup/rollback and restart/recovery.
- A component replacement/update test where replaceability is claimed.
- Same-device before/after p50/p95 latency, CPU, peak RSS, allocation volume and lock wait/hold measurements under identical Core version, edition, configuration, warm-up and workload. Structural copy reduction alone is not a measured speedup.
- Independent review of the diff and reproducible CI artifacts; a green parent or sibling PR does not qualify a different combined head.

## Explicit non-goals and safety

- Do not modify or replace `tachyon-core`.
- Do not experiment on the working router, change its configuration, interrupt services or install packages as part of this architecture work.
- Do not merge, promote, release or deploy without separate authorization.
- Do not introduce microservices, a second supervisor, another store, speculative dependencies or blanket compatibility layers.
- Preserve the upstream license, notices and attribution. Keep the upstream mirror clean and product changes on qualification branches/PRs.

### PR #105 exact artifact qualification

- Combined #91+#96 stack on #90 passed 4/4 CI including native ARM64 package. Artifact source/tested SHA `253032fbdacc70ab12dbe6ed0c033445e6a90250`; `aarch64-musl`; APK/IPK binaries are identical and hash-verified. PR remains Draft/unmerged; no deployment.
- PR #107 ports the exact #89 `geo.rs` blob and moves portable atomic behavior into `sync_primitives.rs`, removing `platform -> store` dependency while preserving compatibility re-exports.


## Telegram read-model boundaries — 2026-12-04

The menu layer should render detached, purpose-built projections rather than cloning the canonical store for read-only screens:

- List screens copy only the current page's display fields and summary counters.
- Detail screens copy only the selected entity's displayed scalar/string fields.
- Nested collections copy only the visible page; credentials, keys and off-page records stay in the canonical store.
- Screens that display counts should copy counts, not the underlying device/address vectors.
- Snapshot construction happens under a short read lock; formatting, keyboard construction, Core calls and host discovery happen after the lock is released.

Historical PR #114 snapshot: 35 full-store clones (6 read-only, 29 transaction/mutation) and 9 full-live telemetry clones. This inventory is superseded by the current parent PR #99 read-model work described below; do not use the historical counts as current.

Full candidate clones in checked mutation handlers are intentionally retained. They provide a stable candidate for validation, persistence and rollback; replacing them with field-level writes requires a separate concurrency and transaction design. Structural clone counts are diagnostic only. Runtime improvement must be established with same-device allocation, lock wait/hold, CPU/RSS and p50/p95 measurements.


### LAN device telemetry boundary

Telegram device flows should consume an owned `Vec<LanDevice>`, not a clone of `LiveTelemetry`. The vector is cloned while holding the live read lock, then moved into `collect_devices`; registry reconciliation, section routing lookup, sorting and host discovery happen after lock release. This preserves the current empty-snapshot discovery fallback while avoiding copies of unrelated counters, logs, latency maps and Core state. The remaining section/source views are handled separately because their displayed latency values can be narrowed to the active node or visible page.


### Node latency projection boundary

Read-only Telegram views now avoid full `LiveTelemetry` copies. Section detail copies only `core_running` and node latencies; section-node and source-detail views copy latency values only for the visible page. The three section screens use `RouterStoreData::core_config_projection()`, which retains all inputs consumed by `compile_core_config` but omits guest mode, device registry and applied migration markers. A parity test compares full-store and projected Core JSON. At parent PR #99 head `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`, read-only Telegram screens contain zero full-store clones and zero full-`LiveTelemetry` clones. No runtime benchmark is claimed.


### Source and server export read models

Telegram export handlers no longer need a full `RouterStoreData` clone:

- Server URI/WireGuard actions take one selected inbound server and the public-host override setting.
- Subscription export uses enabled inbound servers plus the configured subscription host. The config generator currently reads only those fields from the store.
- Source detail takes one source, Core binary path and source-tag inputs (cached tags, proxy links and FPTN expansion parameters). The global tag index is built after the read lock is released.
- Exit-IP callbacks snapshot those tag inputs only for numeric global indices; direct tag callbacks skip the index build.

At parent PR #99 head `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`, the menu source has 23 full-store clone sites and zero full-live telemetry clones. All 23 are checked mutation/transaction candidates; read-only screens use purpose-built projections, including the Core-config input projection. The transaction candidates remain intentional until a separate concurrency and persistence design replaces them.


### Device registry and route projection

LAN device menus no longer clone the entire router store. They snapshot the device registry and a first-match IP-to-section map. The detail screen additionally snapshots the excluded-IP set and section display labels/IDs, not complete section records. The live device vector is moved into the collector; registry overlay, sorting and discovery fallback remain unchanged.

At parent PR #99 head `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`, the Telegram menu has 23 full-store clone sites and zero full `LiveTelemetry` clone sites. All 23 are mutation/transaction candidates, including device route/block transactions. The three section screens use the detached Core-config projection and have no full-store clone expressions.


### Detached export and page telemetry update — 2026-12-04

- Device route/block handlers clone only the LAN-device vector from live telemetry. The device collection snapshot has a slice-based constructor; registry reconciliation and route mapping remain detached from the state lock.
- Server URI/WireGuard exports copy one selected inbound server plus locale and the configured public-host override.
- Subscription export copies enabled inbound servers, subscription host and format. The REST-facing store-based function remains as a wrapper around the same detached-input payload builder used by Telegram.
- Section detail copies only `core_running` and the node-latency map. Section-node and source-detail views copy only the current page's latency values after pagination.
- The current exact parent head is PR #99 `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`; exact-head CI run `47425049361` is in progress. ShellCheck/Packager passed; Frontend/Locale is running; Rust and ARM package qualification remain unconfirmed.


### Ordered collection membership update — 2026-12-04

The section/read-model path now uses ordered-set construction where the old code repeatedly scanned a Vec for duplicates:

- Section list and domain collectors use HashSet membership but continue pushing to a Vec in source/condition order.
- Candidate balancer groups preserve balancer-ref order, then sorted proxy-map keys, then the selector/output fallbacks.
- Section outbound tags preserve group, compiled-config, source and balancer precedence while avoiding repeated linear membership scans.
- Device registry reconciliation uses an IP HashSet to avoid a live-device scan for every registry record; existing live duplicates are not removed.
- The tests explicitly pin ordering and case-sensitive equality. This is an algorithmic complexity improvement; no runtime benchmark is claimed.

Historical 21:01 checkpoint: parent PR #99 head `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef`; its formatting run was superseded by the Core-config projection work.


### Core-config projection boundary — 2026-12-04 21:05 UTC

`RouterStoreData::core_config_projection()` constructs a detached `RouterStoreData` containing the complete set of config-generator inputs: settings, sections, conditions, outbound sources, balancers, outbound groups, inbound servers, profiles, schedules and only `telegram.bot_proxy_section` (when the Telegram feature is enabled). It leaves out `guest_mode`, `device_registry`, `applied_migrations`, bot credentials, webhook secrets, admin IDs and unrelated Telegram state.

The three section views now use this projection before invoking `compile_core_config`; the canonical read lock is released before config generation and Core calls. A parity test asserts that full-store and projected-store compilation produce identical Core JSON with UI-only state populated.

Current parent PR #99 head `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`: 23 full-store clone sites remain, all in transaction/mutation handlers; zero full-store clone sites remain in read-only Telegram screens; zero full-live telemetry clone sites remain. Exact-head CI run `47425049361` is in progress.

### Qualification state — 2026-12-04 21:14 UTC

- Current #99 head `a86f69655346962db89dc138522ffbd9a99038c0`; run `47426558104`: ShellCheck/Packager PASS, Frontend/Locale running, Rust and package checks pending.
- The current menu read path has zero full `RouterStoreData` clones and zero full `LiveTelemetry` clones. Twenty-three full-store clones remain only in checked mutation paths (21 regular transaction handlers and two device mutations).
- All three section screens use `core_config_projection()`; source/server/device screens use entity/page-specific snapshots. The Core projection parity test is present; same-device runtime benchmarks remain outstanding.
- PR #120 is closed unmerged as superseded by current #99's node-latency snapshot helper and tests.
- PR #137 is closed without merge; its functional geo/synchronization and platform extraction is already represented by #119. PR #138 is code-only at head `1a2ba68751059175ce50a1cd9dbb81349d33be49`; exact-head run `47432938522` is in progress after duplicate docs removal.


## Current qualification overlay — 2026-12-04

The architecture decision remains a single-process control plane with a separate upstream Core. Recent qualification work improves internal ownership and read models without adding services or dependencies.

### Telegram device projection

The read path should acquire both read guards in the established `data` → `live` order, clone only raw registry/section inputs and `LiveTelemetry.lan_devices`, then release both guards. Build route/exclusion/label indexes, merge and sort devices, and render only after both guards are dropped. Use the small collection projection for list/WoL and build detail-only indexes only for `render_device_view`.

The Core-config projection now copies only `telegram.bot_proxy_section` from Telegram configuration. Bot credentials, webhook secret, admin IDs and unrelated bot state are not part of the compiler input. Populated Full/Light-compatible fixtures verify that retained collections survive projection and that full-store and projected-store Core JSON match.

This is structurally simpler and narrower; no runtime speedup is claimed. Code-bearing head `b87645a3fa73eec425446de133386d70f4d93a3f` passed exact-head run `47429563614` 4/4, including the verified ARM64 artifact `15894500279`. After that terminal success, duplicate docs were removed from the feature branch. Current head `1a2ba68751059175ce50a1cd9dbb81349d33be49` has identical code-file blob SHAs; exact-head run `47432938522` is in progress.

### Geo and synchronization ownership

The neutral-module direction remains sound:
- `geo.rs` owns pure country/flag metadata parsing; `config_gen` retains compatibility re-exports.
- `sync_primitives.rs` owns portable atomic behavior and the MIPS32 mutex fallback; `store` retains the compatibility type re-export.
- The goal is to remove production `store -> config_gen` and `platform -> store` dependencies without changing public behavior.

PR #119 contains the exact-head-qualified geo/sync implementation on an older telemetry parent. PR #137 was closed without merge after exact blob checks proved its functional extraction identical to #119; its only remaining differences were a CI comment and formatting. Do not reopen or maintain the duplicate branch. Port the #119 changes only after the parent DAG is reconciled.

### Current integration constraint

The branch graph is now a first-order maintenance risk: dozens of open PRs and at least 100 listed branches. Current #99 diverges from #119 by 41/153 commits from merge base `33e61a5`; #119 itself is based on qualified #125. Stop creating sibling optimization branches. Use range-diff, source-level conflict review and exact-head combined CI before integrating.

The remaining 23 full-store clones in Telegram menus are checked mutation/transaction candidates, not read-only views. Keep them until a separately designed transaction/delta mechanism proves equivalent concurrency, persistence and rollback guarantees.


### Telegram LAN-device read model — PR #138

The code-bearing head `b87645a3fa73eec425446de133386d70f4d93a3f` passed exact-head run `47429563614` 4/4, including the separate ARM64 package. Artifact `15894500279` was independently inspected: source/tested SHA match, AArch64 static ELF, APK/IPK payloads byte-identical, and all manifest checksums valid.

After that run completed, the three duplicate documentation files were removed from the feature branch. Current head `1a2ba68751059175ce50a1cd9dbb81349d33be49` is code-identical: blob SHAs for `src/config_gen.rs`, `src/store.rs` and `src/tg_bot/menus.rs` match the code-bearing head. New exact-head run `47432938522` is in progress; keep the PR Draft until it reaches terminal success.

The read path should acquire both read guards in the established `data` → `live` order, clone only raw registry/section inputs and `LiveTelemetry.lan_devices`, then release both guards. Build route/exclusion/label indexes, merge and sort devices, and render only after both guards are dropped. Use the small collection projection for list/WoL and build detail-only indexes only for `render_device_view`.

The unified projection preserves source order for first-route precedence and visible sections. Tests cover registry-only devices, live MAC precedence, exclusions, sorting and the six-button limit. It adds no dependency or store-schema change.

One trade-off remains: list/WOL paths build detail-only exclusion/label/button indexes they do not consume. Retain the shared model unless same-device allocation/latency measurements justify a narrower construction path. Structural copy reduction is not a measured runtime speedup.


### Exact-head cleanup requalification — 2026-12-05

The documentation-only branch cleanup leaves the #138 feature diff limited to the three Rust source files above. The source behavior is unchanged from the fully qualified b87645a head, but the new commit SHA must still pass the repository's exact-head CI policy. The store/live snapshot split remains eventually consistent, and list/WOL still pay for some detail-only indexes; both are explicit trade-offs to benchmark rather than silently "optimize" with more complexity.


### Transaction publication and stale-candidate risk — 2026-12-05

The global transaction mutex serializes commit attempts but is not optimistic concurrency control. Callers create and mutate whole-store candidates before calling the transaction API; the API takes `commit_lock`, validates the candidate, then takes the store write lock and swaps it into place. It does not carry the candidate's source generation or compare it before publication. A second candidate cloned from an older revision can therefore overwrite a newer committed revision.

`store_generation` already exists and is advanced by persisted writes and disk reloads, but the transaction API currently does not use it as a compare-and-swap guard. Treat this as a pre-existing correctness risk. Preserve the current checked candidates until a versioned candidate contract covers every writer and explicitly separates normal conditional mutations from intentional import/restore/reset overwrites. Required regression: two candidates cloned from the same generation; first commit succeeds, second conflicts and leaves the first change intact.

The Core-config input projection is narrower for top-level Telegram/UI state, but `GlobalSettings` is still cloned wholesale. It contains 229 fields; the main compiler body directly references 58 plus helper-mediated settings. Do not describe this as a minimal settings projection or claim a measurable performance gain until transitive dependencies and parity are established.


## Diagnostics snapshot overlay — PR #139 (2026-12-05)

PR #139 is a child of device projection PR #138 and changes only `src/diagnostics.rs` and `src/ubus_bridge.rs`.

- Local Doctor now receives an inert, field-limited store projection and a typed live summary instead of cloning the full store and telemetry collections.
- AI Doctor captures provider/model/proxy mode, enabled section labels and required live counters only.
- Leak Check captures selected DNS/FakeIP/IPv6/WebRTC settings, a single enabled outbound IPv6 candidate, Telegram notification policy and two live flags.
- FakeIP probe captures only relevant settings and routing-section action/matcher flags.
- UBUS Leak Check uses a small settings snapshot and borrows the first DNS address rather than cloning a full DNS address array.

The Local Doctor and Leak Check projections intentionally retain a `RouterStoreData`-shaped compatibility object while helper contracts remain broad. Sentinel list entries are used only where consumers test emptiness. This should be treated as an intermediate boundary, not a reason to expand the projection indefinitely; a typed DTO is preferable after helpers are narrowed and parity tests exist.

The snapshots are not an atomic Store+LiveTelemetry transaction. Read guards are released before network, filesystem and blocking operations. Eventual consistency is the current trade-off. No runtime speedup percentage is asserted without matched target measurements.

The code was ported from older CI-qualified #97/#98 branches by exact hunks. The superseded Route Explain changes from #97 were omitted. PR #139 exact-head CI is pending; historical branch CI is not combined-head qualification.


The existing `store_generation` is currently persistence-oriented rather than a complete in-memory revision: `save_locked()` increments it only when serialized disk bytes change, while reload increments it separately. It must not be used as a stale-candidate compare token until every in-memory mutation advances a monotonic revision under the same write lock. Candidate capture and validation must be atomic with their respective data-lock operations.

## Diagnostic read-model consolidation — PR #119 head e851fc7

The existing neutral-module/store foundation in #119 was reused rather than copied from older branches:

- #97's DoctorLiveSnapshot, AiDoctorSnapshot, Local Doctor store projection, Leak Check snapshot and FakeIP probe projection were ported by exact-context hunks into src/diagnostics.rs.
- #119's existing GlobalSettings::projection_base(), RouterStoreData::empty_base(), route-explain projection and inert-default tests were retained. Five #97 patch hunks were intentionally skipped because their behavior was already present in #119.
- Only #98's UBUS LeakCheckSettingsSnapshot, first-address accessor, finalizer changes and parity tests were ported into src/ubus_bridge.rs. The older #98 diagnostics/store files were not copied.
- The UBUS leak-check path now reads the proxy group and five settings fields, then reads core_running as a scalar. It no longer clones the complete store and live telemetry for this operation.

Static source scan between #119 heads 411f4d8 and e851fc7:

| File | Full store clones | Full live clones |
|---|---:|---:|
| diagnostics.rs | 11 → 7 | 3 → 0 |
| ubus_bridge.rs | 16 → 15 | 3 → 2 |

These are source-level clone-site counts, not runtime performance measurements. The remaining diagnostic full-store clones are in other paths and require individual review. New exact-head run 47435173331 is pending; no speedup or package qualification is claimed for e851fc7 until it passes.

The next narrow candidate is the UBUS check_fakeip CLI path: it is dispatched only after a generic full-store clone and before a generic full-live clone, although it consumes only the FakeIP projection and two live scalars. Route it through the already-tested FakeIP projection before the generic snapshot path; preserve output parity and command dispatch tests. The #100 API bootstrap borrow path remains deferred because JSON redaction under a read guard may increase writer wait time.








## Current parent-first projection stack — 2026-12-05

Current parent PR #119 head is `8f8d1676f35208df5e81c161bcb5661d16710d99`, based on #125. Its exact-head run `47440879853` has passed ShellCheck/Packager; Frontend/Locale is running and Rust gates have not started. The parent includes the geo and portable-atomic boundaries, telemetry/Telegram projections, the detached observer snapshot with separate delivery policy, diagnostics/UBUS snapshots and projected UBUS config validation.

UBUS `handle_config_validate` now captures `core_config_projection()` and response counts under the store read guard, then releases the guard before `spawn_blocking`. `analyze_config_plan_with_compiled` returns the validation plan and compiled Core config together, avoiding a second compilation. The projection is now available to UBUS in Full and Light builds. Tests compare full-store and projected validation errors, warnings, summary and invalid time-window handling, alongside compiled JSON parity. This is source-level optimization; runtime gains are not measured yet.

Current child PR #143 head is `d5b19de52fef702fb8af75871d423a52c85d6aa6`, based on #119 `8f8d167`. It changes only `src/tg_bot/menus.rs`, porting the latest #138 menu revision. The implementation separates `DeviceCollectionSnapshot`, list-only `DeviceViewEntry` and detail-only `DeviceDetailSnapshot`; it captures store data, releases the store guard, then obtains the live LAN-device vector in a separate read section. Discovery, registry reconciliation, sorting and rendering happen after the guards are released. Registry-only additions are preallocated. Exact-head run `47440947139` has passed ShellCheck/Packager; Frontend/Locale is running and Rust gates have not started.

Source PR #138 head is `55b1918339911d51154879290ffa10213402faa5`; run `47438524513` has passed ShellCheck/Packager and Frontend/Locale while ARMv6/ARMv7 packaging runs. PR #99 exact-head run `47427285511` passed all four jobs including ARM64, and its changes are incorporated into #119. Close #99/#138 as superseded only after current #119/#143 exact-head qualification succeeds.

Three read-only Route Explain adapter callsites still clone full `RouterStoreData`: AI Doctor (`src/ai_doctor.rs`), API (`src/api.rs`) and UBUS (`src/ubus_bridge.rs`). The existing `diagnostics::route_explain_snapshot` and route parity tests provide a reusable projection, but the helper is currently feature-gated for MCP/tests and the three adapters do not use it. The next bounded refactor is one shared async helper that snapshots under the store read guard and invokes the existing engine after releasing it; widen the gate only as required and preserve route-result parity.

PRs #137, #139, #140, #141 and #142 are closed without merge; their branches are retained for audit. No files or branches were deleted. No runtime speedup is claimed without same-device benchmarks.


## Current architecture status — 2026-12-05

- Parent PR #119 current head: `8f8d1676f35208df5e81c161bcb5661d16710d99`; exact-head run `47440879853` has ShellCheck/Packager and Frontend/Locale passed; Rust qualification is running.
- Device projection child PR #143 current head: `d5b19de52fef702fb8af75871d423a52c85d6aa6`, based on #119 `8f8d1676`; exact-head run `47440947139` has ShellCheck/Packager and Frontend/Locale passed; Rust qualification is running. The diff is only `src/tg_bot/menus.rs`.
- #119 includes the compact `DeviceViewEntry` and `DeviceDetailSnapshot` read model; #143 adds the final #138 lock-scope/preallocation refinements. The list/detail path captures store-derived projection data, releases the store guard, then reads live LAN state separately. This intentionally permits a small eventual-consistency window rather than holding both store and live locks. Discovery, registry merge, sort and render happen after guard release. Mutation paths retain checked candidates.
- UBUS `handle_config_validate` now captures `core_config_projection()` plus response counts under the store read lock, then validates in `spawn_blocking`. `analyze_config_plan_with_compiled()` supplies the compiled JSON to avoid a second Core compilation. Full/Light parity tests cover errors, warnings, summary and malformed time-window input.

## Transaction publication invariant — original risk (resolved in current #119 candidate; CI pending)

The global transaction mutex serializes publication, but callers clone and mutate whole-store candidates before acquiring it. The transaction path does not compare the candidate's source revision immediately before swapping it into `state.data`. `store_generation` is not a complete in-memory revision: `save_locked()` advances it only when serialized disk bytes change, while reload and rollback have separate increments. A successful in-memory publication that produces no disk-byte change may not advance it. Consequently, two candidates from one revision can be committed serially and the later stale candidate may overwrite the earlier successful change.

Preserve checked whole-store candidates until a dedicated monotonic in-memory revision is advanced by every mutable store write under the same write lock. Capture the revision atomically with the read-locked candidate clone; compare it under the write lock immediately before publication; return a conflict on mismatch without changing disk, Core config or LKG. Add a deterministic two-candidate lost-update test and explicitly classify import/restore/reset/rollback as conditional mutations or intentional overwrites. Do not introduce delta transactions before this contract is complete.

The `GlobalSettings` portion of `core_config_projection()` is still cloned wholesale. It contains 229 fields; the main compiler body directly references 58 plus helper-mediated dependencies. The projection is narrower at the `RouterStoreData` level, not a minimal settings DTO, and no numeric speedup is claimed.


## 2026-12-05 — integrated validation and lock-scope update

- PR #119 current head 8f8d1676f35208df5e81c161bcb5661d16710d99, exact-head run 47440879853: ShellCheck/Packager and Frontend/Locale pass; Rust qualification is in progress.
- RouterStoreData::core_config_projection() is now available to UBUS in Light as well as Full builds. handle_config_validate captures the projection and response counts under the store read guard, then releases the guard before spawn_blocking.
- validate_and_compile_store_sync reuses the compiled Core JSON returned by analyze_config_plan_with_compiled, avoiding a second compile_core_config call.
- Tests compare full-store and projected validation validity/errors/warnings/summary and preserve malformed time-window errors.
- PR #143 head d5b19de52fef702fb8af75871d423a52c85d6aa6 is a one-file child of #119. It keeps compact device rows and detail-only indexes, releases the store guard before reading live LAN telemetry, and performs fallback/merge/sort after lock release. Exact-head run 47440947139 is in progress.
- No runtime speedup is claimed without same-device benchmarks; no new dependencies or files were deleted.


## Versioned full-store transaction publication — 2026-12-05

The original lost-update risk is addressed in the current #119 candidate head `6ad097f6c9e641e1ee2121321abdfcfbf190f8aa`:

- `AppState.data` is a `StoreDataLock` wrapper over the existing Tokio RwLock. A mutable write guard advances a dedicated `PortableAtomicU64` revision on drop while the underlying write lock is still held, then updates the live store's process-local `base_revision`.
- `RouterStoreData.base_revision` is skipped by serde. It is not part of config JSON, backup format, API schema or history snapshots. Cloning the live store carries the revision automatically.
- The transaction checks the candidate revision before expensive plan/compile work, then checks again under the write lock immediately before publication. This closes the window where a direct writer changes the store while validation is running.
- The existing `store_generation` remains a persistence/disk-change counter; it is deliberately not treated as a complete in-memory revision.
- External full replacements stamp the revision captured before their read/parse work: config import, raw/profile restore, snapshot restore, factory reset, known-good restore and history/automatic rollback. The latest parent commit also captures the revision before loading working/LKG rollback candidates and passes that expected revision to the replacement commit. Snapshot certificate files are restored only after the store transaction succeeds.
- A deterministic regression test covers same-revision candidate conflict, direct-write invalidation and no store/Core byte changes after stale rejection.

The revision guard preserves full-store candidate semantics; it does not yet introduce delta transactions or remove mutation clones. Stale conflicts are returned to callers rather than automatically retried, because arbitrary whole-store mutations cannot be safely replayed without knowing the user's intent. The current exact-head CI run is `47442161567`; until it passes Full/Light Rust, tests, portability and package provenance, this remains a candidate implementation rather than qualified release evidence.

## 2026-12-05 — projection and rollback consistency

### Read-only configuration consumers

- `RouterStoreData::core_config_projection` is available in Full and Light builds. It copies settings, sections, conditions, outbound sources, balancers, outbound groups, servers, profiles and schedules; Telegram copies only `bot_proxy_section` when the Telegram feature is enabled.
- It deliberately omits UI/runtime-only guest-mode state, LAN device registry and applied-migration markers. Telegram credentials and unrelated bot state are not copied.
- UBUS `config_validate` captures the public counts from the original store, validates the detached projection off the async path, and reuses the compiled Core JSON returned by `analyze_config_plan_with_compiled`.
- UBUS `route_explain` uses the same projection. Route-trace parity is checked against the full store with a deterministic MAC table.

### Transaction revision protocol

- `StoreDataLock` maintains a process-local monotonic revision. Every mutable write guard increments it and writes the new value into `RouterStoreData.base_revision`.
- `base_revision` is skipped by serde and is not part of the persisted store schema.
- Normal transaction commits reject revision-zero candidates in production and compare the candidate revision before expensive validation and again while holding the publication write lock.
- Explicit replacement APIs accept a revision captured before the external source is loaded or parsed. History and known-good rollback paths use these APIs; snapshot/API/UBUS restore callsites currently stamp the captured revision explicitly.
- Stale candidates are rejected, not automatically replayed. Replaying arbitrary whole-store mutations without the user's intent would risk overwriting newer edits.

### UCI rollback protocol

- Capture the pre-UCI store and JSON-section snapshot before applying the pending UCI change.
- After the expected UCI-to-store commit succeeds, update only the saved rollback candidate's base revision to the resulting store revision.
- Any later unrelated write advances the store revision and makes the old rollback candidate stale.
- A failed rollback must not update JSON sections/cache or claim success. The CLI and UBUS paths now surface a stale/missing rollback baseline; HTTP returns the `reverted` boolean.

The device-list projection remains an observational view: store metadata and live telemetry are read separately to avoid nested lock retention. It must not be used as a transaction candidate or security decision.


## Read-only hot-path projections — 2026-12-05

### Component CLI dispatch — PR #147 candidate

The component CLI dispatcher has a narrow fast path for commands that do not consume a detached `RouterStoreData` snapshot. It first invokes the component handler without a store; only the four store-dependent commands (`subscription_update`, `subscription_update_async`, `subscription_update_if_due`, and `service_health_check`) request the snapshot. Unknown or unhandled methods fall through to the existing full dispatcher path. This preserves the existing command behavior while avoiding an unnecessary full-store clone for unrelated component operations. Exact head `56e91802505e601e1faf23abfe2cc38593f368e8`, run `47441063518`: ShellCheck/Packager and Frontend/Locale pass; Rust qualification is still running. The child is based on an older #119 head and must be refreshed before promotion.

### fw4 flow-offload guard — PR #148 candidate

`FlowOffloadGuardSnapshot` copies only the eight settings consumed by the fw4 guard: proxy mode, TUN interface, FakeIP enablement and ranges, and the three effective-IPv6 inputs. The value-based IPv6 resolver preserves the existing mode semantics. The quick-fix caller releases the store read guard before WAN probing, filesystem access and nftables commands. Store-based public/internal entry points remain compatibility wrappers around the projection implementation, and tests compare effective IPv6 state and generated guard rules. Exact head `6756c2ff82edcdb618ff13dd6f36449cf0d00c3c`, run `47442416483`: ShellCheck/Packager and Frontend/Locale pass; Rust qualification is still running. This is a source-level reduction in copied state, not a measured runtime speedup.

### Avoid duplicate stale-write guards

The parent #119 uses a process-local `base_revision` carried by candidate clones and checked before validation and publication. PR #146/#149's `ExpectedStore` serializes the entire store into a byte vector to detect the same stale-candidate condition. Do not retain both mechanisms: it adds a full-store serialization and allocation without improving the parent's revision contract. For partial writes that intentionally bypass the transaction engine, use a small domain-specific expected-value snapshot (for example `PanelAuthFields`) and compare only the fields being updated under the write lock.

## 2026-12-05 — current observer and projection boundaries

The current #119 integration head `34c6637` uses a coherent paired snapshot in `observe_and_notify_events`: it acquires the Store read guard before the Live read guard, captures the compact `BotEventObserverStoreInput`, notification policy and the scalar/live-ring inputs, then releases both guards before building maps, counters, reducing custom-source JSON, classifying events or delivering notifications. This supersedes older notes describing separate Store and Live read scopes.

The remaining observer copy is explicit: up to `MAX_EVENTS_RING = 200` events and `MAX_HONEYPOT_HITS = 100` hits are cloned. The bounded-key-set candidate #156 replaces linear duplicate scans with a hash index, but its direct-borrow approach performs event classification and notification formatting under the Live read guard. The preferred next experiment is to clone only unseen events/hits under the paired lock and process them after unlock; do not trade a bounded copy for an unmeasured increase in writer blocking.

The device collection path uses compact Store inputs and view rows; the Live LAN-device vector is still cloned. Keep sorting, fallback discovery and display projection outside the locks. Full-store snapshots remain appropriate for checked mutation candidates, rollback and full configuration export; the source-level clone counts in the roadmap are an audit index, not a deletion list.

## 2026-12-05 — test-only lock accessors

The synchronous `StoreDataLock::blocking_read` and `blocking_write` wrappers are retained under `#[cfg(test)]` for synchronous test fixtures. They are intentionally absent from production builds. This avoids a dead-code warning without breaking snapshot/reset tests. Do not describe these wrappers as unused or delete them.

## 2026-12-05 — constrained async stack

AI Doctor v4's analysis future is heap-boxed at its public entry wrapper and direct async test call sites. This reduces caller stack-frame pressure under the 512 KiB constrained-stack test gate without increasing `RUST_MIN_STACK` or disabling the tool-loop/redaction test. Verify on exact-head CI before treating the fix as qualified.
