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
| #119 — architecture and projection parent | `8f8d1676f35208df5e81c161bcb5661d16710d99` | #125 head `15877bf2b6f4e42f69e6080e60665ee2d5b862d0` | Run `47440879853`: ShellCheck/Packager and Frontend/Locale PASS; Rust qualification running. Includes UBUS `config_validate` projection and single-pass compile reuse. Open Draft. |
| #143 — device-detail projection child | `d5b19de52fef702fb8af75871d423a52c85d6aa6` | #119 head `8f8d1676` | Run `47440947139`: ShellCheck/Packager and Frontend/Locale PASS; Rust qualification running. Open Draft; mergeable/clean; one source file. |
| #138 — device-detail source | `55b1918339911d51154879290ffa10213402faa5` | #99 head `4c5cb82` | Run `47438524513`: ShellCheck/Packager, Frontend/Locale and Rust qualification PASS; ARM64 package build running. Open Draft; latest menu work is ported to #143. |
| #99 — telemetry/read-projection source | `4c5cb822391f2ab53b2caef223ab16d98bc49372` | Stale #119 head `411f4d8` | Run `47427285511`: all four jobs PASS, including ARM64 package. Open Draft; dirty against stale parent; implementation incorporated into #119. |
| #42 — engineering documentation | Live PR #42 head | Rust integration baseline `3820165` | Open, unmerged and mergeable; documentation-only migration. |

Closed without merge: #137, #139, #140, #141 and #142. Branches retained for audit.

## Current integration line

`#125 → #119 (8f8d1676) → #143 (d5b19de5)`

- #119 contains geo and portable-atomic boundaries, telemetry/Telegram projections, observer snapshot with separate delivery policy, diagnostics/UBUS snapshots, and UBUS `config_validate` projection with single-pass compile reuse.
- #143 changes exactly `src/tg_bot/menus.rs`, porting the latest #138 compact device-detail implementation onto the current #119 head.
- #143 keeps detail-only indexes out of list rendering, snapshots store data before taking the live lock, and moves discovery/reconciliation/sorting outside read guards.
- #138 remains a source branch with older ancestry; do not merge it directly into #119. Close it only after #143 exact-head qualification.
- #99 source changes are incorporated into #119; close the stale-base PR only after #119 exact-head qualification.
- PR #140 and #142 were earlier projection ports; they were closed without merge. No unique source change is lost by those closures.

## Performance and cleanup evidence

- At #99 head `4c5cb82`, Telegram menus have 23 full-store clone sites, all in checked mutation/transaction paths (21 regular + 2 device); read-only full-store clones: 0; full-`LiveTelemetry` clones: 0.
- #143 uses `DeviceCollectionSnapshot`, `DeviceDetailSnapshot` and compact `DeviceViewEntry` values; it no longer clones the full live `Vec<LanDevice>`. The store guard is released before the live read, and registry merge/sorting occur after guards are released. Mutation handlers retain full candidate snapshots for transaction safety.
- Transaction publication remains a correctness risk: candidates are cloned before the commit mutex; the transaction does not validate their source revision. `store_generation` only advances on persisted-byte changes, reload or rollback, so it is not a complete in-memory compare token. Do not remove checked candidate snapshots or implement delta writes until every mutable writer advances a dedicated revision under the same write lock and stale candidates conflict.
- No runtime speedup is claimed; same-device benchmark has not yet been run.
- Cleanup audit at #119 head: 634 tracked blobs / 29,506,095 bytes; two duplicate-content groups are active frontend/LuCI locale catalogs. No additional safe orphan was identified.
- No files were deleted in this continuation. See [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Transaction correctness risk

- The global commit mutex serializes publication but does not detect stale candidates cloned before the mutex. A later stale whole-store candidate can overwrite a newer successful mutation.
- Existing `store_generation` is not a complete in-memory revision: `save_locked()` advances it only when disk bytes change; reload and rollback have separate increments. A no-byte-change in-memory publication is not necessarily reflected.
- Required design: a dedicated monotonic revision incremented by every mutable store write while the write lock is held; capture it atomically with the candidate clone; compare it under the write lock immediately before publication. Add a deterministic two-candidate lost-update test and explicit overwrite semantics for import/restore/reset.

## Next actions

1. Complete exact-head CI for #119 run `47439516589`.
2. Complete #143 run `47439898570` through Full/Light Rust, tests, service-probe, Pure-Rust musl, MIPS32, cross-target and ARM/package gates.
3. Complete #138 run `47438524513` for source-branch audit; #143 exact-head CI is authoritative for the parent/child combination.
4. Once #119 and #143 are fully qualified, close #99 and #138 as superseded without merging, retaining their branches for audit.
5. After parent/child qualification, design and test a versioned transaction candidate/revision contract before attempting delta updates; then run same-device before/after benchmarks.
6. Keep all PRs Draft until combined qualification is complete.

## Operational constraints

- No production router writes, service restart, package install, release, deployment or Tachyon Core modification.
- No merge, product promotion, force-push or destructive history rewrite without separate approval.
- Never record credentials, API keys, tunnel secrets or sensitive router configuration in project documentation.

## 2026-12-05 — current head bfbdb1ab

- PR #119 exact head: `bfbdb1abbb0011287041851480211c1e8bb7e209`; run `47440439822`.
- ShellCheck/Packager PASS; Frontend/Locale in progress; Rust Full/Light, tests and portability gates pending.
- UBUS `config_validate` now uses the minimal Core config projection and reuses the planner's compiled result. It no longer clones the full store or compiles the same configuration twice.
- New tests compare full-store and projected validation results, including errors/warnings/summary and malformed `time_window` input.
- The observer-policy test was corrected to compare against `TgBotConfig::default()` while setting the source value to its inverse; this tests exclusion rather than assuming a false default.


## 2026-12-05 — exact-head status refresh

- #119 head `8f8d1676f35208df5e81c161bcb5661d16710d99`; run `47440879853`: ShellCheck/Packager and Frontend/Locale PASS; Rust qualification running.
- #143 head `d5b19de52fef702fb8af75871d423a52c85d6aa6`, based on #119 `8f8d1676`; run `47440947139`: ShellCheck/Packager and Frontend/Locale PASS; Rust qualification running.
- #119's UBUS config validation now uses the Core config projection and reuses the planner's compiled output; the old full-store clone and duplicate compile are removed from that path.
- #138 source run `47438524513`: ShellCheck/Packager, Frontend/Locale and Rust qualification PASS; ARM64 package build in progress.
