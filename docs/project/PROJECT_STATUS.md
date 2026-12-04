# Tachyon Fork — project status

Last checked: 2026-12-05

> Point-in-time snapshot. Recheck live refs before any rebase, merge, package promotion or deployment. Historical implementation details and decision evidence remain in [ENGINEERING_NOTES.md](ENGINEERING_NOTES.md).

## Repository and branch model

- Fork: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- `2.0` upstream mirror: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Rust integration baseline: `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`; exact comparison is 90 commits ahead / 0 behind upstream `2.0`.
- `main` is the historical ucode line, not the Rust 2.0 integration base.
- `product` is a separate diverged line; do not use it as an integration base without a fresh comparison.
- Engineering documentation is being migrated in PR #42, branch `docs/project-source-of-truth-20261204`, current head `76c621b1c7af390155b1f53001c3e03d23f70474`. PR #42 is open, not merged and currently mergeable. It changes documentation/README assets only; no runtime source is changed by the documentation migration.

## Architecture invariants

- One Rust control-plane daemon; separately managed upstream `tachyon-core` data plane.
- OpenWrt: procd, UCI and ubus. Entware: retain its init integration.
- REST, UBUS, MCP and Telegram are adapters over shared domain operations.
- One canonical state owner, checked mutation path and lifecycle owner for install/backup/rollback.
- UCI files and mtime/pending-reload behavior remain compatibility boundaries for LuCI batch edit/apply and external UCI edits.
- Preserve config JSON, routing, DNS, WireGuard, firewall, transactions, backups, rollback and restart behavior.
- No Tachyon Core changes or behavior changes without dedicated compatibility tests.

## Live qualification state

| PR | Current head | Base / relationship | Latest exact-head evidence |
|---|---|---|---|
| #99 — telemetry and Telegram read projections | `4c5cb822391f2ab53b2caef223ab16d98bc49372` | Base branch was recorded at `d38745b`; current base branch is `a948783` | Run `47427285511`: Frontend, ShellCheck, rustfmt, Clippy, unit tests, service-probe, Pure-Rust musl, MIPS32, musl cross-targets and ARMv6/ARMv7 packaging PASS. Separate ARM64 package job is IN PROGRESS. Draft; GitHub reports not mergeable against stale base. |
| #138 — Telegram device projection | `b87645a3fa73eec425446de133386d70f4d93a3f` | Child of current #99 head `4c5cb82` | Run `47429563614`: ShellCheck and Frontend PASS; Rust/Clippy is IN PROGRESS. The prior Clippy failure was corrected in the current head. Draft. |
| #137 — geo and portable synchronization | `7914893e994a650a86d9fbc041d4fcf270469a5a` | Stale parent #99 head `30b46bf` | Run `47426566459` failed Clippy with compile/test API mismatches against the newer parent. Do not rebase until the parent stack is reconciled. Draft; not mergeable. |
| #105 — combined snapshot parent | `253032fbdacc70ab12dbe6ed0c033445e6a90250` | Based on #90 head `b0d79e0` | Run `47411287623`: all four jobs PASS, including qualified ARM64 package. Draft; not merged. |
| #125 — telemetry integration candidate | `15877bf2b6f4e42f69e6080e60665ee2d5b862d0` | Based on #105 head `253032f`; includes an earlier #99 parent | Open Draft. It is not qualification of the current #99 head. |
| #42 — engineering documentation | `76c621b1c7af390155b1f53001c3e03d23f70474` | Based on Rust integration baseline `3820165` | Open, unmerged, mergeable. Latest commit adds the cleanup audit; no runtime source changes. |

## Branch graph blockers

- The current #99 head and #125 share merge base `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`: #99 is 41 commits ahead and 149 behind #125.
- The #99 base branch advanced from the PR's recorded base `d38745b` to `a948783`. Current comparison: #99 is 92 commits ahead and 103 behind that branch, from merge base `d38745b`.
- PR #138 is 11 commits ahead of #99 with no commits behind, but its diff also adds three project documentation files (`ENGINEERING_NOTES.md`, `PROJECT_STATUS.md`, `ROADMAP.md`). Keep documentation ownership in PR #42 and resolve this scope overlap before promotion.
- PR #137 is based on an older #99 head. No blind rebase, cherry-pick, merge or force-push is justified. Build a commit/file/side-effect map and reconcile parent-first.

## Performance and cleanup evidence

- At #99 head `4c5cb82`, Telegram menus contain 23 direct full-store clone sites, all in checked mutation/transaction paths (21 regular + 2 device); read-only full-store clones: 0; full-`LiveTelemetry` clones: 0.
- The device projection consolidation in #138 is a candidate optimization, not yet fully qualified. No same-device runtime benchmark or numeric speedup is claimed.
- Cleanup audit at #99 head: 632 tracked blobs / 29,419,092 bytes; two duplicate-content groups are active frontend/LuCI locale catalogs. No additional safe orphan was identified.
- Previously proven cleanup changes are present in the qualification stack but are not all merged into the Rust integration baseline. No files were deleted in this continuation.
- Preserve generated assets, locale mirrors, fixtures, contracts, package scripts and platform integration. See [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Next actions

1. Let #99 ARM64 package provenance finish; retain its exact source/tested SHA and artifact checksums.
2. Let #138 run all exact-head Rust and package gates; keep it Draft and remove the documentation scope overlap before promotion.
3. Reconcile #99's 41 unique commits with #105/#125 and the advanced base branch; do not perform a blind rebase.
4. Rebase #137 once onto the stable combined parent, then rerun all exact-head checks.
5. Run combined-stack compatibility tests and same-device before/after benchmarks.
6. Continue module-boundary work only after the qualification graph is stable.

## Operational constraints

- No production router writes, service restart, package install, release, deployment or Tachyon Core modification.
- No merge, product promotion, force-push or destructive history rewrite without separate approval.
- Never record credentials, API keys, tunnel secrets or sensitive router configuration in project documentation.
