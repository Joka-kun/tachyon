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
| #119 — architecture and projection parent | `8f8d1676f35208df5e81c161bcb5661d16710d99` | #125 head `15877bf2b6f4e42f69e6080e60665ee2d5b862d0` | Run `47440879853`: ShellCheck/Packager PASS; Frontend/Locale running; Rust not started. Open Draft. |
| #143 — device-detail projection child | `d5b19de52fef702fb8af75871d423a52c85d6aa6` | #119 head `8f8d167` | Run `47440947139`: ShellCheck/Packager PASS; Frontend/Locale running; Rust not started. Open Draft; mergeable/clean; one source file. |
| #138 — device-detail source | `55b1918339911d51154879290ffa10213402faa5` | #99 head `4c5cb82` | Run `47438524513`: ShellCheck/Packager and Frontend/Locale PASS; ARMv6/ARMv7 package build running. Open Draft; latest menu work is ported to #143. |
| #99 — telemetry/read-projection source | `4c5cb822391f2ab53b2caef223ab16d98bc49372` | Stale #119 head `411f4d8` | Run `47427285511`: all four jobs PASS, including ARM64 package. Open Draft; dirty against stale parent; implementation incorporated into #119. |
| #42 — engineering documentation | Live PR #42 head | Rust integration baseline `3820165` | Open, unmerged and mergeable; documentation-only migration. |

Closed without merge: #137, #139, #140, #141 and #142. Branches retained for audit.

## Current integration line

`#125 → #119 (8f8d167) → #143 (d5b19de)`

- #119 contains geo and portable-atomic boundaries, telemetry/Telegram projections, observer snapshot and delivery policy, diagnostics, UBUS snapshots and projected UBUS config validation.
- #143 changes exactly `src/tg_bot/menus.rs`, porting the latest #138 device-detail implementation onto the current #119 head.
- #143 keeps detail-only indexes out of list rendering, snapshots store data before taking the live lock, and moves discovery/reconciliation/sorting outside read guards.
- #138 remains a source branch with older ancestry; do not merge it directly into #119. Close it only after #143 exact-head qualification.
- #99 source changes are incorporated into #119; close the stale-base PR only after #119 exact-head qualification.
- PR #140 and #142 were earlier projection ports; they were closed without merge. No unique source change is lost by those closures.

## Performance and cleanup evidence

- At #99 head `4c5cb82`, Telegram menus have 23 full-store clone sites, all in checked mutation/transaction paths (21 regular + 2 device); read-only full-store clones: 0; full-`LiveTelemetry` clones: 0.
- #143 uses `DeviceCollectionSnapshot`, `DeviceDetailSnapshot` and small `DeviceViewEntry` values. It copies only the LAN-device vector for list/detail views and releases the store read guard before acquiring the live read guard. Mutation handlers retain full candidate snapshots for transaction safety.
- UBUS `handle_config_validate` no longer clones all `RouterStoreData` and no longer compiles the same configuration twice; projection parity tests are in the parent.
- Three read-only Route Explain adapter callsites still clone the full store; see the next optimization in [ROADMAP.md](ROADMAP.md).
- No runtime speedup is claimed; same-device benchmark has not yet been run.
- Cleanup audit at #119 head: 634 tracked blobs / 29,508,148 bytes; two duplicate-content groups are active frontend/LuCI locale catalogs. No additional safe orphan was identified.
- No files were deleted in this continuation. See [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Next actions

1. Complete exact-head CI for #119 run `47440879853`.
2. Complete #143 run `47440947139` through Full/Light Rust, tests, service-probe, Pure-Rust musl, MIPS32, cross-target and ARM/package gates.
3. Complete #138 run `47438524513` for source-branch audit; #143 exact-head CI is authoritative for the parent/child combination.
4. Once #119 and #143 are fully qualified, close #99 and #138 as superseded without merging, retaining their branches for audit.
5. Implement the shared Route Explain projection helper for API, AI Doctor and UBUS, then run same-device before/after benchmarks.
6. Keep all PRs Draft until combined qualification is complete.

## Operational constraints

- No production router writes, service restart, package install, release, deployment or Tachyon Core modification.
- No merge, product promotion, force-push or destructive history rewrite without separate approval.
- Never record credentials, API keys, tunnel secrets or sensitive router configuration in project documentation.


## 2026-12-05 — live qualification checkpoint

- PR #119: head `817adc6207a8570b4c622e4004393e37f53e04a5`; exact-head runs: `[{"id":47441379969,"status":"in_progress","conclusion":null}]`. The branch is changing; no qualification is inferred from older SHAs.
- PR #143: head `d5b19de52fef702fb8af75871d423a52c85d6aa6`, base `8f8d1676f35208df5e81c161bcb5661d16710d99`; exact-head runs: `[{"id":47440947139,"status":"in_progress","conclusion":null}]`. Review #7426144432/#7426309357 still requires coherent minimal data→live capture and stable device callback identity.
- PR #140 is closed as superseded by #119.
- P0 transaction safety is not integrated into #119: six legacy boxed commit sites remain in transaction.rs and 31 legacy API commit_and_sync call sites remain. PR #60/#66 are partial checked-transaction branches; production promotion is blocked until coverage is complete or explicitly gated.
- UBUS config validation now reuses core_config_projection() and the planner's compiled output; no further duplicate projection implementation is needed.
- No additional safe cleanup candidate is established; no files were deleted. Local Home Lab source root remains under candidate-root review with an invalid/stale index receipt; no bulk cleanup or Git reset/clean.
- Beads tracking: hl4252bdf-0fvm (transaction safety), hl4252bdf-hnpb (observer), hl4252bdf-35vg (device projections).

## 2026-12-05 — performance and cleanup checkpoint

- Current #119/#143 source changes are projection/lock-scope refactors only. No new dependencies, runtime processes, API/schema changes or Core modifications.
- handle_config_validate no longer clones the full store or compiles Core configuration twice.
- Telegram device read paths use compact view rows, detail-only indexes, borrowed IP membership and short read-lock scopes. Mutation candidate-store semantics remain unchanged.
- No same-device benchmark has been run; do not claim a numerical CPU, memory or latency improvement.
- No additional tracked files were deleted. Existing cleanup candidates #80/#82 remain pending parent-first qualification.
