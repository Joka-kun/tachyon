# Tachyon Fork — project status

Last checked: 2026-12-05

> Point-in-time snapshot. Recheck live refs before any rebase, merge, package promotion or deployment. Historical implementation details remain in [ENGINEERING_NOTES.md](ENGINEERING_NOTES.md).

## Repository and branch model

- Fork: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- Upstream mirror `2.0`: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Rust integration baseline: `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`, 90 commits ahead / 0 behind upstream `2.0`.
- `main` is the historical ucode line, not the Rust 2.0 integration base. `product` is a separate diverged line.
- Active architecture parent: PR #119, branch `qualification/product-upstream-architecture-stack-20261204`, head `8f6c6e22f408745c3ffd23ccc5820f031f6d0590`.
- Documentation is maintained separately in PR #156; source-feature branches do not carry duplicate roadmaps or architecture files.

## Architecture invariants

- One Rust control-plane daemon; separately managed upstream `tachyon-core` data plane.
- OpenWrt: procd, UCI and ubus. Entware: retain its init integration.
- REST, UBUS, MCP and Telegram are adapters over shared domain operations.
- One canonical state owner, version-checked mutation path and lifecycle owner for install/backup/rollback.
- Preserve UCI/LuCI batch-edit/apply, external UCI-change detection, config JSON, routing, DNS, WireGuard, firewall, backups, rollback and restart behavior.
- No Core changes or behavior changes without dedicated compatibility tests.

## Live qualification state

| PR | Head | Parent | Latest exact-head evidence |
|---|---|---|---|
| #119 — architecture parent | `8f6c6e22f408745c3ffd23ccc5820f031f6d0590` | #125 `15877bf2b6f4e42f69e6080e60665ee2d5b862d0` | Run `47443426547`: ShellCheck/Packager PASS; Frontend/Locale running; Rust qualification pending. Open Draft. |
| #147 — CLI lazy Store snapshot | `56e91802505e601e1faf23abfe2cc38593f368e8` | older #119 `8f8d1676f35208df5e81c161bcb5661d16710d99` | Run `47441063518`: ShellCheck/Packager and Frontend/Locale PASS; Rust/package job still running. Parent has advanced; rebase required. Open Draft. |
| #155 — UCI rollback revision chain | `c7f609c667ea00e57a6e463744d036409c10215a` | #119 `8f6c6e22f408745c3ffd23ccc5820f031f6d0590` | Run `47443446709`: ShellCheck/Packager PASS; Frontend/Locale running; Rust/package pending. Open Draft. |
| #156 — engineering documentation | new docs branch | #119 `8f6c6e22f408745c3ffd23ccc5820f031f6d0590` | Documentation-only; Draft pending review. |

Closed without merge: #137, #139, #140, #141, #142, #143, #144 and #145. Their branches are retained for audit. PR #143's main lock-scope behavior is already in #119; only an unmeasured allocation tweak was not carried forward. PR #139/#145 duplicated diagnostics/UBUS projections. PR #144 was replaced after a Clippy failure by #147.

## Current integration line

`#125 → #119 → (#147 CLI Store snapshot, #155 UCI rollback revision fix)`

- #119 contains geo and portable-atomic boundaries, telemetry/Telegram projections, device read models, Doctor/AI Doctor/Leak Check/FakeIP projections, UBUS Leak Check snapshot, UBUS config-validation projection/compiled-config reuse and versioned Store publication.
- #143's substantive device lock-scope behavior is already present in #119: Store and Live snapshots are independent, and discovery/merge/sort happen after guards are released.
- #147 dispatches component CLI commands that do not need a detached Store snapshot before cloning the full Store. Four commands remain Store-dependent.
- #155 closes the revision race in the UCI rollback baseline: only a commit based on the exact last expected revision advances the rollback candidate; an intervening write invalidates it.
- #99/#138 are source references only; do not merge them into the active line.
- #144's earlier candidate failed Clippy `collapsible_if`; #147 fixes it with a let-chain and expanded method classification coverage.
- #145/#139 were closed as duplicate/superseded after source inspection confirmed their diagnostics and UBUS snapshot code already exists in #119.

## Performance, concurrency and cleanup evidence

- Telegram menu read paths at the #99 source head have zero read-only full-Store clones and zero full-`LiveTelemetry` clones; remaining Store clones are checked mutation/transaction candidates.
- #119's versioned Store lock stamps candidate revisions, advances revisions on mutable guards and checks freshness before validation and again immediately before publication. The stale-candidate regression covers a competing transaction and direct write.
- #147 avoids the full Store clone for independent component commands; it does not remove Store clones required by subscription updates or service health checks.
- UBUS `handle_config_validate` uses `core_config_projection()` and reuses the planner's compiled config.
- The general CLI route/state path still clones all `LiveTelemetry`; next audit is a typed CLI live snapshot with event/job aggregates and a minimal node-latency view.
- UCI rollback now advances only from the exact candidate revision; if a concurrent Store writer intervenes, rollback is refused rather than erasing that writer's changes.
- Exact duplicate-blob groups remain mirrored frontend/LuCI PO/POT catalogs with distinct consumers. No further safe deletion is established.
- No same-device runtime benchmark or numerical speedup is claimed.

## Next actions

1. Finish exact-head CI for #119 run `47443426547`.
2. Finish #155 run `47443446709`; keep it based on the same #119 parent SHA.
3. Rebase #147 onto #119 `8f6c6e22f408745c3ffd23ccc5820f031f6d0590` after parent qualification and rerun exact-head CI.
4. Audit all production candidates with `base_revision == 0` and confirm explicit overwrite semantics for import, snapshot restore, known-good restore and reset.
5. Implement the next bounded CLI LiveTelemetry projection only after the per-command field audit and parity-test design are complete.
6. Reconcile #93/#95 parent-first; do not create sibling architecture branches.
7. Measure on the target device before claiming runtime gains. Keep all PRs Draft until qualification is complete.

## Operational constraints

- No production router writes, service restart, package install, release, deployment or Tachyon Core modification.
- No merge, product promotion, force-push or destructive history rewrite without separate approval.
- Never record credentials, API keys, tunnel secrets or sensitive router configuration in project documentation.
