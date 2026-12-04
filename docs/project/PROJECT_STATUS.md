# Tachyon Fork — project status

Last checked: 2026-12-05

> Point-in-time snapshot. Recheck live refs before any rebase, merge, package promotion or deployment. Historical implementation details remain in [ENGINEERING_NOTES.md](ENGINEERING_NOTES.md).

## Repository and branch model

- Fork: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- Upstream mirror `2.0`: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Rust integration baseline: `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`, 90 commits ahead / 0 behind upstream `2.0`.
- `main` is the historical ucode line, not the Rust 2.0 integration base. `product` is a separate diverged line.
- Active architecture parent: PR #119, branch `qualification/product-upstream-architecture-stack-20261204`, head `fc02403a09f4492c56dada9bfa87c8e44297e3b5`.
- Documentation is maintained separately in PR #146; no docs are copied into source-feature branches.

## Architecture invariants

- One Rust control-plane daemon; separately managed upstream `tachyon-core` data plane.
- OpenWrt: procd, UCI and ubus. Entware: retain its init integration.
- REST, UBUS, MCP and Telegram are adapters over shared domain operations.
- One canonical state owner, checked mutation path and lifecycle owner for install/backup/rollback.
- Preserve UCI/LuCI batch-edit/apply, external UCI-change detection, config JSON, routing, DNS, WireGuard, firewall, backups, rollback and restart behavior.
- No Core changes or behavior changes without dedicated compatibility tests.

## Live qualification state

| PR | Head | Parent | Latest exact-head evidence |
|---|---|---|---|
| #119 — architecture parent | `fc02403a09f4492c56dada9bfa87c8e44297e3b5` | #125 `15877bf2b6f4e42f69e6080e60665ee2d5b862d0` | Run `47440879853`: ShellCheck/Packager and Frontend/Locale PASS; Rust qualification in progress. Open Draft. |
| #143 — device-detail projection | `d5b19de52fef702fb8af75871d423a52c85d6aa6` | #119 `fc02403a09f4492c56dada9bfa87c8e44297e3b5` | Run `47440947139`: ShellCheck/Packager PASS; Frontend/Locale running; Rust/package pending. Open Draft. |
| #147 — CLI lazy Store snapshot | `56e91802505e601e1faf23abfe2cc38593f368e8` | #119 `fc02403a09f4492c56dada9bfa87c8e44297e3b5` | Run `47441063518`: ShellCheck/Packager PASS; Frontend/Locale running; Rust/package pending. Open Draft; one source file. |
| #138 — device source | `55b1918339911d51154879290ffa10213402faa5` | older #99 line | Source branch only; latest device code ported to #143. |
| #99 — telemetry/read projections | `4c5cb822391f2ab53b2caef223ab16d98bc49372` | stale #119 ancestor | Run `47427285511`: 4/4 PASS including ARM64 provenance; changes incorporated into #119. |
| #146 — engineering documentation | new docs branch | #119 `fc02403a09f4492c56dada9bfa87c8e44297e3b5` | Documentation-only; Draft pending review. |

Closed without merge: #137, #139, #140, #141, #142, #144 and #145. Their branches are retained for audit. PR #139/#145 duplicated diagnostic projections already in #119; PR #144 was replaced after a Clippy failure by #147.

## Current integration line

`#125 → #119 → (#143 device projection, #147 CLI Store snapshot)`

- #119 contains geo and portable-atomic boundaries, telemetry/Telegram projections, observer snapshot/notification policy, Doctor/AI Doctor/Leak Check/FakeIP projections, UBUS Leak Check snapshot, and UBUS config-validation projection/compiled-config reuse.
- #143 keeps device list rows compact and constructs detail-only indexes only for device detail screens. Store and live snapshots are independent; discovery, merge, sort and render happen after read guards are released.
- #147 dispatches component CLI commands that do not need a detached Store snapshot before cloning the full Store. Four commands remain Store-dependent.
- #138 and #99 are source references only; do not merge them into the active line.
- #144's earlier candidate failed Clippy `collapsible_if`; #147 fixes it using a let-chain and extends the method classification test.
- #145/#139 were closed as duplicate/superseded after source inspection confirmed their diagnostics and UBUS snapshot code already exists in #119.

## Performance and cleanup evidence

- Telegram menu read paths at the #99 source head have zero read-only full-Store clones and zero full-`LiveTelemetry` clones; remaining Store clones are checked mutation/transaction candidates.
- #143 releases the Store read guard before reading the live LAN-device vector; detail-only indexes are omitted from list/WoL.
- #147 avoids the full Store clone for independent component commands; it does not remove Store clones required by subscription updates or service health checks.
- UBUS `handle_config_validate` now builds `core_config_projection()` under the Store read guard and releases it before validation; the planner's compiled config is reused instead of compiled twice.
- The general CLI route/state path still clones all `LiveTelemetry`; next audit is a typed CLI live snapshot with event/job aggregates and a minimal node-latency view.
- The global transaction mutex does not validate the candidate's source revision. Keep checked whole-store mutation candidates until a complete versioned-candidate contract and deterministic stale-candidate regression are implemented.
- Exact duplicate-blob scan: only mirrored frontend/LuCI PO/POT catalogs; both are active inputs. No further safe deletion is established.
- No same-device runtime benchmark or numerical speedup is claimed.

## Next actions

1. Finish exact-head CI for #119 run `47440879853`.
2. Finish #143 run `47440947139` and #147 run `47441063518` against the same parent SHA.
3. If #119 advances, rebase children parent-first and rerun exact-head CI; do not transfer PASS between SHAs.
4. After qualification, close source PRs #99/#138 as superseded without merging, retaining their branches for audit.
5. Implement the next bounded CLI LiveTelemetry projection only after the per-command field audit and parity-test design are complete.
6. Reconcile #93/#95 parent-first; do not create sibling architecture branches.
7. Measure on the target device before claiming runtime gains. Keep all PRs Draft until qualification is complete.

## Operational constraints

- No production router writes, service restart, package install, release, deployment or Tachyon Core modification.
- No merge, product promotion, force-push or destructive history rewrite without separate approval.
- Never record credentials, API keys, tunnel secrets or sensitive router configuration in project documentation.
