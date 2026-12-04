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

1. **Architecture parent #119.** Head `3746405c03dca31fa2ecee9f19cc3f69df32467e`, based on #125 head `15877bf2b6f4e42f69e6080e60665ee2d5b862d0`. Run `47438613573`: ShellCheck/Packager and Frontend/Locale PASS; Rust unit tests are running. This head includes geo/synchronization boundaries, portable atomics, telemetry/Telegram projections, the observer snapshot, notification policy, diagnostics and UBUS snapshots. Keep Draft until all exact-head target/package gates pass.
2. **Device-detail projection child #143.** Head `61f36115a18d7c07f04ad032126ec4e4e26e8147`, based on current #119 head `3746405`; diff is one file, `src/tg_bot/menus.rs`. Run `47439127978`: ShellCheck and Frontend/Locale are running; Rust gates are pending. It ports the latest #138 device-detail implementation and is the current child candidate. Keep Draft.
3. **What #143 adds.** Keep `DeviceCollectionSnapshot` for registry/routing metadata; add `DeviceDetailSnapshot` only for detail screens; use small `DeviceViewEntry` rows so list views do not clone detail-only `LanDevice` fields. Snapshot store-derived data, release the store guard, then read the live LAN-device vector in a separate short read section. Do discovery, registry reconciliation, sorting and rendering after guards are released. Preserve empty-list fallback, registry overlays, first-match route precedence, sorting, callbacks and WoL.
4. **Source PR #138.** Current head `55b1918339911d51154879290ffa10213402faa5`, run `47438524513`: ShellCheck/Packager and Frontend/Locale PASS; Rust unit tests are running. Its latest menu change additionally releases the store lock before taking the live snapshot and preallocates registry-only entries. These changes are ported to #143. Close #138 as superseded only after #143 exact-head CI succeeds; retain its branch for audit.
5. **Source PR #99.** Head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run `47427285511`: all four jobs PASS, including ARM64 package provenance. Its config, store, observer, menu and tests work is already incorporated into #119. The old PR remains dirty against its stale base; close it as superseded only after #119 exact-head CI succeeds.
6. **Closed duplicate candidates.** PRs #137, #139, #140, #141 and #142 are closed without merge; their branches are retained for audit. #140/#142 were earlier, less complete parent-first projection ports and are superseded by the current #119/#143 line. No file or branch was deleted.

## P1 — architecture and performance

- At #99 head `4c5cb82`, Telegram menus have 23 full-store clone sites, all in checked mutation/transaction paths (21 regular + 2 device); read-only full-store clones: 0; full-`LiveTelemetry` clones: 0. Preserve transaction snapshots until a delta-transaction design proves equivalent validation, persistence and rollback behavior.
- Keep read paths as purpose-built immutable projections. Clone only the LAN-device vector needed by device views; release the store guard before taking the live snapshot, discovery, reconciliation, sorting, rendering or I/O.
- Keep geo and portable synchronization in neutral modules with compatibility re-exports; preserve MIPS32 fallback.
- Diagnostic, AI Doctor, FakeIP and UBUS Leak Check projections are already present in the #119 parent. The next bounded candidate is UBUS `handle_config_validate`: reuse `core_config_projection()` after widening its feature gate and adding Full/Light validation-report plus compiled-JSON parity tests.
- Review the remaining observer-policy duplication separately: `BotEventObserverStoreSnapshot` and `BotNotificationPolicy` both carry some notification fields/quiet-hours data. A review note proposes passing only `notify_server_switch` explicitly. Do not simplify until notification parity tests cover every category and quiet-hours boundary.
- Split large modules only along cohesive ownership boundaries with explicit dependencies and characterization/golden tests. File length alone is not a reason to split.
- Build-versus-adopt: evaluate official Rust `rmcp` behind the existing MCP adapter; require protocol parity, minimal features/dependency tree, cross-target builds and measured binary/RAM impact. Keep Tokio HTTP and current regex until an alternative has a demonstrated net benefit. `uhttpd-mod-ubus` is an OpenWrt UBUS edge, not a replacement for LuCI, REST and MCP. Evaluate `apk mkpkg` against exact package/install parity before replacing the current packager.
- No numeric runtime speedup claims without same-device before/after benchmarks.

## P2 — cleanup

- Latest exact cleanup tree at #99 head: 632 tracked blobs / 29,419,092 bytes. The only duplicate-content groups are active frontend/LuCI PO/POT locale mirrors. No additional orphan is established.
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

## 2026-12-05 — compact Telegram device projection integrated into architecture candidate

- Current PR #119 exact head: `aaf3ec65d787d66436225e3da5c7050bbca8b57a`. New exact-head CI run `47439419938` is pending; do not treat any previous run as qualification for this SHA.
- The architecture candidate now includes the latest PR #138 device snapshot refactor from exact source `368c620db08f5265a211559b9f72da1bdfad1f3e`. Only `src/tg_bot/menus.rs` needed porting: direct file comparison showed the differences were confined to device projection, its call sites and device tests.
- The new read model uses compact `DeviceViewEntry` fields instead of cloning complete `LanDevice` records; registry snapshots retain only MAC/custom-name fields; `DeviceDetailSnapshot` builds exclusions, labels and the six visible section buttons only for detail screens; the IP membership set borrows existing IP strings; registry merging and sorting run after locks are released.
- List/detail capture store and live projections in the established data→live order and projects only rendered live fields while guards are held. Mutation handlers use a detached store snapshot and then a separate live read; their full checked mutation candidate remains intact. No I/O, discovery, merge or sorting occurs under the paired read guards.
- The expanded Core config projection parity test and Telegram-only projection are already present on #119: the parity fixture covers sections, conditions, outbound sources, balancers, outbound groups, servers, profiles, schedules and the Telegram routing reference; `core_config_projection` copies only `telegram.bot_proxy_section`, leaving credentials and other bot state default.
- The Telegram observer was repaired and formatted: store projection and notification policy are captured under the store read guard; only required live fields are copied afterwards; notification outbox, Core network polling and certificate file checks happen after both guards are released.
- Temporary candidate PR #141 was closed without merging after the architecture branch independently advanced. Backup branch `backup/pr99-before-integration-20261205` preserves old #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372`. No force-push or history rewrite was used.
- PR #99 and PR #138 remain unmerged/superseded candidates until #119's current exact-head CI and package qualification complete. Do not merge, promote, install or deploy.
- Next: finish run `47439419938`; then complete Full/Light Rust, service-probe, Pure-Rust/musl, MIPS32, ARM package and ARM64 artifact/provenance checks on the final #119 head. Only after a terminal all-green result should duplicate PRs be closed as superseded. Benchmark allocation/lock/latency on the target device before claiming a runtime gain.
