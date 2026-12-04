# Tachyon Fork — project status

Last checked: 2026-12-05

> Point-in-time snapshot. Recheck live refs before any rebase, merge, package promotion or deployment. Historical implementation details remain in [ENGINEERING_NOTES.md](ENGINEERING_NOTES.md).

## Repository and branch model

- Fork: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- `2.0` is the upstream mirror at `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Rust integration baseline: `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`; 90 commits ahead / 0 behind upstream `2.0`.
- `main` is the historical ucode line, not the Rust 2.0 integration base. `product` is a separate diverged line.
- PR #42 is the open, unmerged, mergeable documentation migration and remains the canonical documentation path.

## Architecture invariants

- One Rust control-plane daemon; separately managed upstream `tachyon-core` data plane.
- OpenWrt: procd, UCI and ubus. Entware: retain its init integration.
- REST, UBUS, MCP and Telegram are adapters over shared domain operations.
- One canonical state owner, checked mutation path and lifecycle owner for install/backup/rollback.
- Preserve UCI/LuCI batch-edit/apply, external UCI-change detection, config JSON, routing, DNS, WireGuard, firewall, backups, rollback and restart behavior.
- No Core changes or behavior changes without dedicated compatibility tests.

## Live qualification state

| PR | Head | Base / relationship | Latest exact-head evidence |
|---|---|---|---|
| #119 — architecture stack | `3746405c03dca31fa2ecee9f19cc3f69df32467e` | #125 head `15877bf2b6f4e42f69e6080e60665ee2d5b862d0` | Run `47438613573`: ShellCheck PASS; Frontend running; Rust queued. Observer queue/return fix and rustfmt are present; duplicate notification-policy copy remains under review. Open Draft. |
| #140 — unified read projections | `54cf7a4a5a18a848af7710c146361193569b48af` | Recorded base #119 `e851fc7`; current #119 `3746405` | Run `47437403115`: ShellCheck and Frontend PASS; Rust building ARMv6/ARMv7 packages. 5 ahead / 4 behind current parent; mergeable=false. Open Draft; three source files. |
| #138 — device projection source | `55b1918339911d51154879290ffa10213402faa5` | #99 head `4c5cb82` | Run `47438524513`: ShellCheck and Frontend PASS; Rust queued. Device snapshots now acquire store/live sequentially. Open Draft; changes represented in #140. |
| #99 — telemetry/read projection source | `4c5cb822391f2ab53b2caef223ab16d98bc49372` | Stale #119 head `411f4d8` | Run `47427285511`: all four jobs PASS, including ARM64 package. Open Draft; dirty against current parent; changes represented in #140 except superseded observer implementation. |
| #139 — diagnostics/UBUS snapshots | `d9d807cba2bf5f3f48e4fc6378fa7905c81fe3a9` | Superseded by #119/#140 | Closed unmerged after byte-identical implementation/test verification against #140; branch retained for audit. |
| #137 — geo/sync boundaries | `7914893e994a650a86d9fbc041d4fcf270469a5a` | Superseded | Closed without merge; branch retained for audit. |
| #42 — engineering documentation | Live PR #42 head | Rust integration baseline `3820165` | Open, unmerged and mergeable; documentation-only migration. |

## Current integration line

`#125 → #119 (e851fc7 → 7e68a8a) → #140 (73a8aed + 2cd25af + 490597d + 54cf7a4)`

- #140 current head is `54cf7a4`; parent merge commit `73a8aed` has first parent #119 `e851fc7` and second parent initial candidate `285e97c`. It has since received rustfmt and duplicate-test-attribute cleanup commits. Current #119 is `7e68a8a`, one commit beyond #140's recorded base.
- #140 changes exactly `src/config_gen.rs`, `src/store.rs` and `src/tg_bot/menus.rs`.
- Three-way merge base: `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`. The first combined CI found duplicated identical declarations/tests caused by hunk grouping; 140 exact duplicate lines were removed in `2cd25af`. No file deletion or unique feature removal.
- #119's geo and portable-atomic boundaries are retained. The config compiler subscription projection, core-config projection and unified Telegram device/read projections are included.
- #99's `src/tg_bot.rs` observer rewrite and `src/tg_bot/tests.rs` policy parity test were deliberately not ported: #119 already has a narrower `BotEventObserverStoreSnapshot` and projected live inputs, and the additional `BotNotificationPolicy` duplicates the existing projected notification flags/quiet-hours path.
- #99 and #138 remain open until #140 and current #119 pass exact-head CI. PR #139 is already closed unmerged because its diagnostic/UBUS snapshot code and tests are identical to the #119/#140 implementation.

## Performance and cleanup evidence

- At #99 head `4c5cb82`, Telegram menus have 23 full-store clone sites, all in checked mutation/transaction paths (21 regular + 2 device); read-only full-store clones: 0; full-`LiveTelemetry` clones: 0.
- #140 uses immutable read projections for server clients, guest settings, source tags, section latency and LAN-device collection. Device read paths copy the LAN-device vector, not the entire telemetry object. Mutation handlers retain full candidate snapshots for transaction safety.
- Initial #140 run `47435819407` failed compilation on duplicated `ServerClientListEntry`, `ServerClientsViewSnapshot`, `GuestModeViewSnapshot` and two duplicate tests. The exact duplicate blocks were removed in `2cd25af`; replacement exact-head run is `47436386416`.
- No runtime speedup is claimed; same-device benchmark has not yet been run.
- Cleanup audit at #99 head: 632 tracked blobs / 29,419,092 bytes; two duplicate-content groups are active frontend/LuCI locale catalogs. No additional safe orphan was identified.
- No files were deleted in this continuation. See [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Next actions

1. Complete exact-head CI for #119 run `47435173331`.
2. Complete #140 run `47436386416` through Full/Light Rust, tests, service-probe, Pure-Rust musl, MIPS32, cross-target and ARM/package gates.
3. Complete #138's separate ARM64 provenance run `47432938522` for historical audit; #140's own exact-head package run remains authoritative.
4. Once #140 is fully qualified, close #99 and #138 as superseded without merging, retaining their branches for audit.
5. Run combined-stack compatibility tests and same-device before/after benchmarks.
6. Continue AI Doctor/FakeIP projection audits and module-boundary simplification only after the parent stack is stable.

## Operational constraints

- No production router writes, service restart, package install, release, deployment or Tachyon Core modification.
- No merge, product promotion, force-push or destructive history rewrite without separate approval.
- Never record credentials, API keys, tunnel secrets or sensitive router configuration in project documentation.


## 2026-12-05 — parent advance and validation projection audit

- #138 current head is `586d07f9085d6aeddc127638e5ef47409c5796fd`; its only delta from `1a2ba687` is a test-only `#[cfg(test)]` annotation in `src/tg_bot/menus.rs`. Current exact-head run `47436188608`: ShellCheck passed, Frontend running at last poll.
- #139 head remains `d9d807cba2bf5f3f48e4fc6378fa7905c81fe3a9`. Its run `47435244396`: ShellCheck/Packager and Frontend passed; Rust job was checking musl cross-compilation at last poll. Parent branch advanced two commits; compare is 2 ahead / 2 behind with merge base `1a2ba687`, changed paths disjoint, GitHub still reports mergeable.
- Static exact-source scan: diagnostics full-state read-clone expressions reduced from 14 on #138 head `1a2ba687` to 7 on #139 head. Remaining seven are in quick-fix/rollback paths; preserve until separately audited. UBUS Leak Check removed its two full Store/LiveTelemetry copies; first DNS address is now borrowed.
- Next bounded candidate: UBUS `handle_config_validate` full-store clone. The validation plan reads configuration settings, sections, conditions, outbound sources, balancers, outbound groups, servers, profiles and schedules. Existing `core_config_projection()` copies these but is feature-gated to `tg-bot`/tests; consider making it available in Light and adding Full/Light validation-plan + compiled JSON parity tests before replacing the clone.


## 2026-12-05 — supersession and live CI refresh

- PR #139 is closed unmerged. Function bodies for Local Doctor, AI Doctor, Leak Check, FakeIP and UBUS Leak Check were byte-identical to PR #140 head `490597d`; all snapshot-specific tests were present in #140. The current #140 head only adds later Telegram menu fixes; no snapshot implementation was removed.
- #119 current head `7e68a8abbb34e144eee6403a5c0f33b453fc2f4f`, run `47437289690`: ShellCheck PASS, Frontend running, Rust pending. Source audit found `pending_notifications` used without a declaration and a duplicate `return` in `observe_and_notify_events`; review comment `7425909154` records the issue. No active branch was modified.
- #140 current head `54cf7a4a5a18a848af7710c146361193569b48af`, run `47437403115`: ShellCheck PASS, Frontend running, Rust pending. Previous head `490597d` run `47436957561` failed Clippy; latest commit removed a duplicate test attribute. Current parent #119 advanced to `7e68a8a`; #140 is 5 ahead / 1 behind and currently non-mergeable until reconciled.
- #138 current head `368c620db08f5265a211559b9f72da1bdfad1f3e`, run `47437228740`: ShellCheck PASS, Frontend running.


## 2026-12-05 — observer fix and latest qualification checkpoint

- #119 current head `538053ae482d9133ba63396617c9e8229eb35fb7`, run `47438190314`: ShellCheck/Packager and Frontend/Locale passed; Rust job is in setup. This head fixes the undeclared `pending_notifications` queue and duplicate `return` found on previous head `7e68a8a`.
- The observer projection still duplicates notification policy flags and quiet-hours values already copied into `BotNotificationPolicy`. One field, `notify_server_switch`, is consumed by `collect_clash_node_switch_notifications_at`; review comment `7425970937` recommends passing it explicitly and retaining only language in the store projection.
- #140 current head `54cf7a4a5a18a848af7710c146361193569b48af`, run `47437403115`: ShellCheck/Packager and Frontend/Locale passed; Rust is building ARMv6/ARMv7 packages. Compared with current #119 `538053a`, it is 5 ahead / 3 behind (merge base `e851fc7`) and GitHub reports non-mergeable.
- #138 current head `368c620db08f5265a211559b9f72da1bdfad1f3e`, run `47437228740`: Frontend/Locale and ShellCheck/Packager passed; Rust is building ARMv6/ARMv7 packages.
- PR #139 remains closed unmerged as superseded by the identical implementation/tests already present in #119/#140.


## 2026-12-05 — latest exact-head refresh

- #119 `3746405c03dca31fa2ecee9f19cc3f69df32467e`, run `47438613573`: ShellCheck/Packager PASS; Frontend/Locale running; Rust queued. This head includes the observer queue/duplicate-return fix and rustfmt. Redundant Telegram policy field copies remain a bounded follow-up.
- #138 `55b1918339911d51154879290ffa10213402faa5`, run `47438524513`: ShellCheck/Packager and Frontend/Locale PASS; Rust queued.
- #140 `54cf7a4a5a18a848af7710c146361193569b48af`, run `47437403115`: ShellCheck/Packager and Frontend/Locale PASS; ARMv6/ARMv7 package build running. Current #119 is `3746405`; #140 is 5 ahead / 4 behind (merge base `e851fc7`) and non-mergeable.
- #138's latest device projection releases the store guard before reading live LAN devices; it projects under the live guard and performs discovery/merge/sort afterward. Store and live are deliberately separate snapshots; this is suitable for display only, not mutation.
- #139 remains closed unmerged as superseded by the identical diagnostics/UBUS implementation and tests in #119/#140.
