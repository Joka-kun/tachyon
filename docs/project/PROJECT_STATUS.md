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
| #119 — architecture and projection parent | `3746405c03dca31fa2ecee9f19cc3f69df32467e` | #125 head `15877bf2b6f4e42f69e6080e60665ee2d5b862d0` | Run `47438613573`: ShellCheck/Packager and Frontend/Locale PASS; Rust unit tests running. Open Draft. |
| #143 — device-detail projection child | `61f36115a18d7c07f04ad032126ec4e4e26e8147` | #119 head `3746405` | Run `47439127978`: ShellCheck/Packager and Frontend/Locale running; Rust pending. Open Draft; mergeable/clean; one source file. |
| #138 — device-detail source | `55b1918339911d51154879290ffa10213402faa5` | #99 head `4c5cb82` | Run `47438524513`: ShellCheck/Packager and Frontend/Locale PASS; Rust unit tests running. Open Draft; latest menu work is ported to #143. |
| #99 — telemetry/read-projection source | `4c5cb822391f2ab53b2caef223ab16d98bc49372` | Stale #119 head `411f4d8` | Run `47427285511`: all four jobs PASS, including ARM64 package. Open Draft; dirty against stale parent; implementation incorporated into #119. |
| #42 — engineering documentation | Live PR #42 head | Rust integration baseline `3820165` | Open, unmerged and mergeable; documentation-only migration. |

Closed without merge: #137, #139, #140, #141 and #142. Branches retained for audit.

## Current integration line

`#125 → #119 (3746405) → #143 (61f3611)`

- #119 contains the geo and portable-atomic boundaries, telemetry/Telegram read projections, observer snapshot/notification policy, diagnostics and UBUS snapshots.
- #143 changes exactly `src/tg_bot/menus.rs`, porting the latest #138 device-detail snapshot onto the current #119 head.
- #143 keeps detail-only indexes out of list rendering, snapshots store data before taking the live lock, and moves discovery/reconciliation/sorting outside read guards.
- #138 remains a source branch with older ancestry; do not merge it directly into #119. Close it only after #143 exact-head qualification.
- #99 source changes are incorporated into #119; close the stale-base PR only after #119 exact-head qualification.
- PR #140 and #142 were earlier projection ports; they were closed without merge. No unique source change is lost by those closures.

## Performance and cleanup evidence

- At #99 head `4c5cb82`, Telegram menus have 23 full-store clone sites, all in checked mutation/transaction paths (21 regular + 2 device); read-only full-store clones: 0; full-`LiveTelemetry` clones: 0.
- #143 uses `DeviceCollectionSnapshot`, `DeviceDetailSnapshot` and small `DeviceViewEntry` values. It copies only the LAN-device vector for list/detail views and releases the store read guard before acquiring the live read guard. Mutation handlers retain full candidate snapshots for transaction safety.
- No runtime speedup is claimed; same-device benchmark has not yet been run.
- Cleanup audit at #99 head: 632 tracked blobs / 29,419,092 bytes; two duplicate-content groups are active frontend/LuCI locale catalogs. No additional safe orphan was identified.
- No files were deleted in this continuation. See [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Next actions

1. Complete exact-head CI for #119 run `47438613573`.
2. Complete #143 run `47439127978` through Full/Light Rust, tests, service-probe, Pure-Rust musl, MIPS32, cross-target and ARM/package gates.
3. Complete #138 run `47438524513` for source-branch audit; #143 exact-head CI is authoritative for the parent/child combination.
4. Once #119 and #143 are fully qualified, close #99 and #138 as superseded without merging, retaining their branches for audit.
5. Continue with UBUS `handle_config_validate` projection reuse and parity tests; then run same-device before/after benchmarks.
6. Keep all PRs Draft until combined qualification is complete.

## Operational constraints

- No production router writes, service restart, package install, release, deployment or Tachyon Core modification.
- No merge, product promotion, force-push or destructive history rewrite without separate approval.
- Never record credentials, API keys, tunnel secrets or sensitive router configuration in project documentation.

## 2026-12-05 — integrated architecture candidate checkpoint

- PR #119 head: `aaf3ec65d787d66436225e3da5c7050bbca8b57a`; exact-head CI run `47439419938` is pending.
- PR #119 now includes the latest compact Telegram device projection from PR #138 head `368c620db08f5265a211559b9f72da1bdfad1f3e`. `src/tg_bot/menus.rs` is updated with compact `DeviceViewEntry`, collection-only `DeviceCollectionSnapshot`, detail-only `DeviceDetailSnapshot`, and the corresponding list/detail/mutation/WoL call paths and regression tests.
- The architecture branch already contained the expanded Core config parity fixture and the minimal Telegram routing-section projection. The projection copies only `bot_proxy_section`; credentials and bot state remain default.
- The observer in `src/tg_bot.rs` is repaired: no duplicate return, pending-notification queue is declared, notification policy is captured from the full Telegram config under the store guard, live fields are copied separately, and network/outbox/filesystem work occurs after lock release.
- PR #119 remains Draft. PR #99 and #138 have not been merged; they are pending supersession after final qualification. PR #141 was closed without merge.
- Old #99 head is preserved by `backup/pr99-before-integration-20261205`. No force push, branch history rewrite, merge to base, release, package promotion or deployment was performed.


## Cleanup / build reproducibility backlog

- PR #53 (head `84494a6992a7fa336cac7ea48ae6356553a1ba90`) is already represented in the current #140 tree: release CI derives `SOURCE_DATE_EPOCH` from the checked-out Git commit; package tests verify fixed-epoch determinism. The standalone packagers still fall back to wall clock when the variable is omitted; local build.sh fallback remains a later task.
- PR #80 (head `0779925a6abcdf5900e64699ad1b2927b3097468`, run `47375805717` PASS) and PR #82 (head `08bd4145664e8329786c709434af3ec4a9731b42`, run `47390790507` PASS) are old-parent cleanup candidates, not yet in the current #119/#140 stack. Rebase after parent qualification and recheck references.
- PR #83 removes `tmp_msg.txt`, which is already absent from the current integration branch; do not port.

## 2026-12-05 — current qualification head 40221e14

- PR #119 exact head: `40221e149460671851e55feec0b5259332435cf4`; run `47439516589`.
- PASS: Frontend/Locale, ShellCheck/Packager, rustfmt, Clippy. IN PROGRESS: Rust unit tests. Later portability and ARM package gates are pending.
- The latest observer change keeps delivery policy outside `BotEventObserverStoreSnapshot`; only language remains in the Telegram portion of the domain projection. Policy is captured separately from the source config and passed explicitly to Clash notification classification.
- The latest compact device projection from PR #138 is on this head. No old full-device clone helper or `live.lan_devices.clone()` remains in `menus.rs`.
- Tree audit: 634 blobs / 29,506,095 bytes, complete and not truncated; no suspicious temporary/backup/cache/build/log/swap/orig/reject paths.
- PR #119 remains Draft. PR #99 and #138 remain open until the exact integrated head completes qualification. Backup branch `backup/pr99-before-integration-20261205` remains intact.
