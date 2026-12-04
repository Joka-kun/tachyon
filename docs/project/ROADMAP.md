# ROADMAP — Tachyon Fork

Last updated: 2026-12-05

> Execution plan, not an activity log. Live SHAs and CI belong in [PROJECT_STATUS.md](PROJECT_STATUS.md); design decisions belong in [ARCHITECTURE.md](ARCHITECTURE.md) and [ENGINEERING_NOTES.md](ENGINEERING_NOTES.md); file-retention evidence belongs in [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Target architecture

- One Rust control-plane daemon; separately managed upstream `tachyon-core` data plane.
- Native OpenWrt procd/UCI/ubus integration; retain the Entware init boundary.
- REST, UBUS, MCP and Telegram remain thin adapters over shared domain operations.
- One canonical state owner, checked mutation transactions and one lifecycle owner for install, backup and rollback.
- Preserve config JSON, routing, DNS, WireGuard, firewall, UCI/LuCI batch-edit/apply, external UCI-change detection, backup/rollback and restart semantics.
- Do not add microservices, a database, broker, second supervisor, web framework or speculative abstraction. Do not modify upstream Core.
- Prefer mature existing components only when compatibility, security, target footprint and operational cost are demonstrated.

## P0 — qualify the current parent-first stack

1. **Architecture parent #119.** Current head `6ad097f6c9e641e1ee2121321abdfcfbf190f8aa`, based on #125. Exact-head run `47442161567`: ShellCheck/Packager PASS; Frontend/Locale running; Rust qualification not yet started. Includes the versioned store-write guard and stale-candidate compare-and-publish protection described below. Keep Draft until all exact-head target/package gates pass.
2. **Device-detail projection child #143.** Current head `d5b19de52fef702fb8af75871d423a52c85d6aa6`, still based on the previous #119 head `8f8d167`; it is now behind the parent transaction-safety commits. Its one-file diff is `src/tg_bot/menus.rs`. Rebase/refresh only after #119 exact-head qualification; then rerun combined CI.
3. **What #143 adds.** Keep `DeviceCollectionSnapshot` for registry/routing metadata; add `DeviceDetailSnapshot` only for detail screens; use small `DeviceViewEntry` rows so list views do not clone detail-only `LanDevice` fields. Snapshot store-derived data, release the store guard, then read the live LAN-device vector in a separate short read section. Do discovery fallback, registry reconciliation, sorting and rendering after guards are released. Preserve empty-list fallback, registry overlays, first-match route precedence, sorting, callbacks and WoL.
4. **Source PR #138.** Current head `55b1918339911d51154879290ffa10213402faa5`, run [47438524513](https://github.com/Joka-kun/tachyon/actions/runs/47438524513): ShellCheck/Packager and Frontend/Locale PASS; Rust/package gates are still running. Its latest menu code is ported into #143. Close #138 as superseded only after #119/#143 exact-head CI succeeds; retain its branch for audit.
5. **Source PR #99.** Head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run `47427285511`: all four jobs PASS, including ARM64 package provenance. Its config, store, observer, menu and tests work is already incorporated into #119. The old PR remains dirty against its stale base; close it as superseded only after #119 exact-head CI succeeds.
6. **Closed duplicate candidates.** PRs #137, #139, #140, #141 and #142 are closed without merge; their branches are retained for audit. #140/#142 were earlier, less complete parent-first projection ports and are superseded by the current #119/#143 line. No file or branch was deleted.
7. **Transaction publication safety.** Implemented in #119 head `6ad097f`: every mutable `StoreDataLock` guard advances a process-local revision under the write lock; cloned candidates carry a serde-skipped base revision; transactions reject stale candidates before compile and again immediately before publication. Imports/restores/reset stamp the revision captured before parsing/loading. Exact-head CI is pending; do not mark qualified yet.

## P1 — architecture and performance

- At #99 head `4c5cb82`, Telegram menus have 23 full-store clone sites, all in checked mutation/transaction paths (21 regular + 2 device); read-only full-store clones: 0; full-`LiveTelemetry` clones: 0. Preserve transaction snapshots until a delta-transaction design proves equivalent validation, persistence and rollback behavior.
- Keep read paths as purpose-built immutable projections. Clone only the LAN-device vector needed by device views; release the store guard before taking the live snapshot, discovery, reconciliation, sorting, rendering or I/O.
- Keep geo and portable synchronization in neutral modules with compatibility re-exports; preserve MIPS32 fallback.
- **UBUS config validation projection is now implemented in #119.** `handle_config_validate` captures `core_config_projection()` and response counts under the read guard, then releases the guard before `spawn_blocking`. `analyze_config_plan_with_compiled` reuses the compiled Core config rather than compiling twice. Full-store vs projection parity tests cover errors, warnings, summary and invalid time-window inputs. Exact-head Full/Light CI remains the gate.
- **Next bounded candidate: Route Explain adapter projections.** `diagnostics::route_explain_snapshot` and route parity tests already exist, but three read-only adapter callsites still clone the full `RouterStoreData`: `src/ai_doctor.rs`, `src/api.rs` and `src/ubus_bridge.rs`. Expose the existing projection through one shared async helper, release the store guard before Core work, and reuse it at all three callsites. Widen its feature gate only as required; preserve the current route-result parity tests.
- The observer keeps `BotNotificationPolicy` separate from `BotEventObserverStoreSnapshot`; the switch-notification flag is passed explicitly. Keep notification parity tests for every category and quiet-hours boundary.
- Split large modules only along cohesive ownership boundaries with explicit dependencies and characterization/golden tests. File length alone is not a reason to split.
- Build-versus-adopt: evaluate official Rust `rmcp` behind the existing MCP adapter; require protocol parity, minimal features/dependency tree, cross-target builds and measured binary/RAM impact. Keep Tokio HTTP and current regex until an alternative has a demonstrated net benefit. `uhttpd-mod-ubus` is an OpenWrt UBUS edge, not a replacement for LuCI, REST and MCP. Evaluate `apk mkpkg` against exact package/install parity before replacing the current packager.
- No numeric runtime speedup claims without same-device before/after benchmarks.

## P2 — cleanup

- Latest exact cleanup tree at #119 head: 634 tracked blobs / 29,508,148 bytes. The only duplicate-content groups are active frontend/LuCI PO/POT locale mirrors. No additional orphan is established.
- Retain generated assets, locale catalogs, screenshots, fixtures, contracts, package/build scripts and OpenWrt/Entware integration files.
- Delete only after checking tracked references, generators, tests, package inputs, install/uninstall scripts and runtime consumers on the exact candidate commit.
- No files were deleted in this continuation. See [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Acceptance gates

- Exact-head Full/Light formatting, Clippy and unit tests; service-probe prerequisites; Pure-Rust musl audit; MIPS32 atomic compatibility; all required cross-compilation targets.
- ARMv6/ARMv7 and ARM64 packages with source SHA, tested SHA, ELF architecture, payload identity and checksum provenance.
- Frontend/locale, ShellCheck, package-builder and service-hook checks.
- Regression/golden tests for config JSON, REST/UBUS/MCP contracts, transactions, backup/rollback and restart recovery.
- Same-device before/after measurements using the same binary configuration, Core version, config, edition, workload and warm-up: CPU, RSS, allocations, lock wait/hold and p50/p95 latency.

## Safety boundary

No upstream Core changes, production router writes, service restarts, package installation, release, promotion, deployment, force-push or destructive history rewrite without explicit authorization. Never bypass a service-running or workspace-integrity hold to make a test pass.


## 2026-12-05 — integrated config validation and device lock-scope qualification

- PR #119 current head 8f8d1676f35208df5e81c161bcb5661d16710d99; exact-head run 47440879853: ShellCheck/Packager and Frontend/Locale PASS; Rust formatting, tests and portability gates are running.
- UBUS handle_config_validate now snapshots core_config_projection() and response counts under the store read guard, releases it before spawn_blocking, and reuses analyze_config_plan_with_compiled output rather than compiling Core configuration twice.
- Validation parity tests compare full-store and projected plan validity, errors, warnings and summary; a malformed time-window fixture confirms error parity. Existing Core JSON parity tests remain.
- The projection helper is available in Light builds; only the Telegram routing-section reference is copied when that feature is enabled. Device registry, guest-mode and migration markers remain omitted.
- PR #143 current head d5b19de52fef702fb8af75871d423a52c85d6aa6, based on current #119 head 8f8d1676; exact-head run 47440947139 has ShellCheck/Packager and Frontend/Locale PASS, with Rust setup/checks running.
- #143 keeps compact DeviceViewEntry rows, detail-only indexes and borrowed IP membership. It releases the store guard before the separate live-device read, then performs fallback discovery, registry merge and sorting after guards are released. Registry-only rows are preallocated.
- PR #138 remains the source branch for this device projection; close it as superseded only after #119/#143 exact-head qualification. PR #140 and #139 remain closed without merge.
- No runtime files were deleted, no dependencies were added, and no numerical performance improvement is claimed without matched-device benchmarks.


## 2026-12-05 — transaction freshness implementation

- Parent #119 head `6ad097f6c9e641e1ee2121321abdfcfbf190f8aa`; exact-head run `47442161567`: ShellCheck/Packager PASS, Frontend/Locale running, Rust qualification pending.
- The previous lost-update window is now guarded by a dedicated in-memory revision, not by persistence-oriented `store_generation`.
- Stale candidates are rejected before expensive validation and rechecked under the store write lock immediately before swap. Import/restore/reset paths carry a revision captured before loading or parsing.
- The #143 child remains based on #119 head `8f8d167`; refresh it after the parent passes exact-head CI.
- This is a correctness change, not a measured runtime speedup. No files or dependencies were added or removed.

## 2026-12-05 — projected validation and transaction freshness

- Parent PR #119 head: `a7da3a0cc5a7a2127a3125ba74504147f8c18be4`; exact-head CI run [47443145491](https://github.com/Joka-kun/tachyon/actions/runs/47443145491) is pending. ShellCheck/Packager passed; Frontend/Locale is running; Rust and package qualification are not yet complete.
- UBUS `config_validate` now builds the detached Core-config projection instead of cloning all UI/runtime state. It reuses the compiled Core config returned by `analyze_config_plan_with_compiled`, avoiding a second compilation. Time-window validation and full-store section/source/condition counts are preserved.
- Full-store versus projected-store tests now compare Core JSON and config-plan validity, errors, warnings and summary. A UBUS validation regression test checks invalid time-window reporting.
- UBUS `route_explain` also uses the Core-config projection. A deterministic route-trace test compares full and projected stores with a fixed MAC table.
- The process-local store revision guard now rejects unstamped candidates in production. Explicit replacement commit APIs were added; history/known-good rollback paths in CoreManager use them. Remaining snapshot/API/UBUS restore callsites still carry explicit captured revisions and are candidates for migration to the shared replacement API.
- UCI rollback now rebases its saved pre-UCI candidate after the expected UCI-to-store commit. A later unrelated store write remains a conflict. Failed/stale rollback no longer updates the JSON/cache baseline or reports success.
- PR #143 still targets an earlier #119 parent head (`8f8d167`); refresh it only after the parent exact-head qualification is stable.

This is structural allocation/CPU-work reduction and transaction correctness work. No benchmark-backed runtime speedup is claimed, and no release, install or deployment is authorized.
