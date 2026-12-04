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

1. **Architecture parent #119.** Current head `8f8d1676f35208df5e81c161bcb5661d16710d99`, based on #125 head `15877bf2b6f4e42f69e6080e60665ee2d5b862d0`. Exact-head run `47440879853`: ShellCheck/Packager and Frontend/Locale PASS; Rust qualification is running. This head includes geo/synchronization boundaries, portable atomics, telemetry/Telegram projections, observer snapshot with separate delivery policy, diagnostics/UBUS snapshots and projected UBUS config validation with single-pass compile reuse. Keep Draft until all exact-head target/package gates pass.
2. **Device-detail projection child #143.** Current head `d5b19de52fef702fb8af75871d423a52c85d6aa6`, based on current #119 head `8f8d1676`; diff is one file, `src/tg_bot/menus.rs`. Exact-head run `47440947139`: ShellCheck/Packager and Frontend/Locale PASS; Rust toolchain setup is in progress. Keep Draft.
3. **What #143 adds.** Keep `DeviceCollectionSnapshot` for registry/routing metadata; add `DeviceDetailSnapshot` only for detail screens; use small `DeviceViewEntry` rows so list views do not clone detail-only `LanDevice` fields. Snapshot store-derived data, release the store guard, then read the live LAN-device vector in a separate short read section. Do discovery fallback, registry reconciliation, sorting and rendering after guards are released. Preserve empty-list fallback, registry overlays, first-match route precedence, sorting, callbacks and WoL.
4. **Source PR #138.** Current head `55b1918339911d51154879290ffa10213402faa5`, run `47438524513`: ShellCheck/Packager, Frontend/Locale and Rust qualification PASS; ARM64 package build is running. Its latest menu code is ported into #143. Close #138 as superseded only after #143 exact-head CI succeeds; retain its branch for audit.
5. **Source PR #99.** Head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run `47427285511`: all four jobs PASS, including ARM64 package provenance. Its config, store, observer, menu and tests work is already incorporated into #119. The old PR remains dirty against its stale base; close it as superseded only after #119 exact-head CI succeeds.
6. **Closed duplicate candidates.** PRs #137, #139, #140, #141 and #142 are closed without merge; their branches are retained for audit. #140/#142 were earlier, less complete parent-first projection ports and are superseded by the current #119/#143 line. No file or branch was deleted.

## P0 — transaction publication freshness

- The global transaction mutex serializes commit attempts but does not validate the revision from which each whole-store candidate was cloned. A stale candidate can be published after a newer candidate and overwrite it.
- Existing `store_generation` is persistence-oriented, not a complete in-memory revision: `save_locked()` advances it only when serialized disk bytes change, while reload and rollback advance it separately. It cannot safely serve as a compare-and-swap token.
- Before replacing checked candidates with deltas or removing mutation clones, add a dedicated monotonic in-memory revision advanced on every mutable store publication under the same write lock. Capture it atomically with the read-locked clone; compare it under the write lock immediately before swap. Stale candidates must conflict without touching disk, Core config or LKG.
- Add a deterministic two-candidate lost-update regression test. Audit direct writers, external UCI reload, Smart Detect, subscriptions, rollback, import, reset and known-good restore. Intentional replacement operations need a separate explicit overwrite policy.

## P1 — architecture and performance

- At #99 head `4c5cb82`, Telegram menus have 23 full-store clone sites, all in checked mutation/transaction paths (21 regular + 2 device); read-only full-store clones: 0; full-`LiveTelemetry` clones: 0. Preserve transaction snapshots until a delta-transaction design proves equivalent validation, persistence and rollback behavior.
- Keep read paths as purpose-built immutable projections. Telegram device views now project live `LanDevice` rows into compact `DeviceViewEntry` values rather than cloning the full vector, and construct `DeviceDetailSnapshot` only for detail screens. Release the store guard before taking the live snapshot; perform discovery, registry merge, sorting and rendering after guards are released. No numeric speedup is claimed.
- Keep geo and portable synchronization in neutral modules with compatibility re-exports; preserve MIPS32 fallback.
- Diagnostic, AI Doctor, FakeIP, UBUS Leak Check and UBUS `handle_config_validate` projections are now present in #119. `handle_config_validate` captures `core_config_projection()` outside the long-running validation work, preserves full-store response counts, and reuses `analyze_config_plan_with_compiled()` to avoid compiling the same snapshot twice. Full/Light validation-report and compiled-JSON parity tests are in the current parent qualification.
- The observer now keeps `BotNotificationPolicy` separate from `BotEventObserverStoreSnapshot`; the switch-notification flag is passed explicitly to avoid duplicating policy data in the store projection. Keep notification parity tests for every category and quiet-hours boundary.
- Split large modules only along cohesive ownership boundaries with explicit dependencies and characterization/golden tests. File length alone is not a reason to split.
- Build-versus-adopt: evaluate official Rust `rmcp` behind the existing MCP adapter; require protocol parity, minimal features/dependency tree, cross-target builds and measured binary/RAM impact. Keep Tokio HTTP and current regex until an alternative has a demonstrated net benefit. `uhttpd-mod-ubus` is an OpenWrt UBUS edge, not a replacement for LuCI, REST and MCP. Evaluate `apk mkpkg` against exact package/install parity before replacing the current packager.
- No numeric runtime speedup claims without same-device before/after benchmarks.

## P2 — cleanup

- Latest exact cleanup tree at #119 head: 634 tracked blobs / 29,506,095 bytes. The only duplicate-content groups are active frontend/LuCI PO/POT locale mirrors. No additional orphan is established.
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

## 2026-12-05 — UBUS config validation projection and compile reuse

- PR #119 head advanced to `bfbdb1abbb0011287041851480211c1e8bb7e209`; exact-head run `47440439822` is active. ShellCheck/Packager PASS; Frontend/Locale is running; Rust and target package gates are pending.
- `handle_config_validate` now captures `core_config_projection()` plus response counts under the store read guard, releases the guard, then runs validation in `spawn_blocking`. It no longer clones all `RouterStoreData`.
- `validate_and_compile_store_sync` uses `analyze_config_plan_with_compiled` and reuses the planner's compiled Core config instead of invoking `compile_core_config` a second time.
- Added projection parity coverage for validation errors/warnings/summary and invalid `time_window` handling. Existing Core compiler parity checks remain.
- The shared projection helper is now available to UBUS without a Telegram-only feature gate; the obsolete dead-code allowance on `empty_base` was removed.
- Previous exact-head test failure was a test expectation issue: the default `notify_server_switch` value is true. The source config now sets the opposite value and the snapshot test compares against `TgBotConfig::default()`, proving the policy is not copied.


## 2026-12-05 — exact-head qualification refresh

- Current #119 head advanced to `8f8d1676f35208df5e81c161bcb5661d16710d99`; exact-head run `47440879853` is active. ShellCheck/Packager and Frontend/Locale PASS; Rust qualification is running.
- Current #143 head `d5b19de52fef702fb8af75871d423a52c85d6aa6` is based on #119 `8f8d1676`; exact-head run `47440947139` is active. ShellCheck/Packager and Frontend/Locale PASS; Rust qualification is running.


## 2026-12-05 — continuation checkpoint: transaction safety and Telegram device correctness

- PR #119 current head: `67756bd46f06fc3c4aa6ab26032ee6f074098a6f`; exact-head workflow runs: `[]`. Keep Draft until Full/Light Rust, tests, service-probe, Pure-Rust/musl, MIPS32 and package qualification complete.
- PR #143 current head: `d5b19de52fef702fb8af75871d423a52c85d6aa6`, based on #119 `8f8d1676f35208df5e81c161bcb5661d16710d99`; exact-head workflow runs: `[{"id":47440947139,"status":"in_progress","conclusion":null}]`. Keep Draft; do not treat earlier runs on superseded SHAs as qualification.
- PR #140 is closed as superseded; its useful source work is represented in the #119 integration line. Do not maintain a parallel implementation.
- The observer-policy test was corrected on the newer #119 head to compare the projected field with TgBotConfig::default() and prove it differs from the source value. Earlier failures on superseded heads do not apply to the newer SHA; current exact-head CI remains authoritative.
- UBUS handle_config_validate now uses core_config_projection(), releases the store guard before spawn_blocking validation, and reuses the planner's compiled config. Full/projection parity tests cover validation results; do not duplicate this optimization.
- P0 transaction gate remains unresolved in #119: current transaction.rs still has six legacy boxed commit sites and no ExpectedStore/commit_transaction_checked; api.rs has 31 legacy commit_and_sync calls. PR #60/#66 provide qualified partial checked-publication work, not global coverage. Do not promote until all partial edits use checked publication or remaining writers are explicitly gated; keep full replacement/import/restore semantics separate.
- PR #143 review gates: (1) capture minimal owned store and live inputs in one short data → live read scope, then build maps/sets/view entries, discovery, merge and sort after both guards drop; (2) replace sorted-list callback indexes with stable identity—IP for route/block, MAC for WoL with IP fallback, and a short server-side token for device+section where needed. Re-resolve and fail closed; add the insert-earlier-IP regression test. Keep full mutation candidates until the checked transaction contract is integrated.
- Cleanup audit: no additional safe orphan is established. Keep generated assets, locale mirrors, screenshots, fixtures, package inputs and platform adapters. No files were deleted in this continuation.
- Local Home Lab source root remains CANDIDATE_ROOT_REVIEW_REQUIRED with dirty tracked/untracked state and HOLD_INVALID_INDEX_RECEIPT. No git clean/reset, bulk deletion, blanket staging, merge, package promotion or deployment.
- Tracking: Beads hl4252bdf-0fvm (P0 transaction safety), hl4252bdf-hnpb (Telegram observer), hl4252bdf-35vg (device projections and callback identity).