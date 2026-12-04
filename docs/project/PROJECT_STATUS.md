# Tachyon Fork — project status

Last checked: 2026-12-05

> Point-in-time snapshot. Recheck live refs before any rebase, merge, package promotion or deployment. Historical implementation details and decision evidence remain in [ENGINEERING_NOTES.md](ENGINEERING_NOTES.md).

## Repository and branch model

- Fork: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- `2.0` upstream mirror: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Rust integration baseline: `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`; exact comparison is 90 commits ahead / 0 behind upstream `2.0`.
- `main` is the historical ucode line, not the Rust 2.0 integration base.
- `product` is a separate diverged line; do not use it as an integration base without a fresh comparison.
- Engineering documentation is being migrated in PR #42, branch `docs/project-source-of-truth-20261204`. PR #42 is open, not merged and currently mergeable; use live PR metadata for its self-updating head SHA. The migration changes documentation/README assets only; no runtime source is changed.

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
| #99 — telemetry and Telegram read projections | `4c5cb822391f2ab53b2caef223ab16d98bc49372` | Base branch was recorded at `d38745b`; current base branch is `a948783` | Run `47427285511`: all four jobs PASS, including Frontend/Locale, ShellCheck/Packager, Full/Light Rust, tests, service-probe, Pure-Rust musl, MIPS32, musl cross-targets, ARMv6/ARMv7 and separate ARM64 package. Draft; GitHub reports not mergeable against stale base. |
| #138 — Telegram device projection | `b87645a3fa73eec425446de133386d70f4d93a3f` | Child of current #99 head `4c5cb82` | Run `47429563614`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl and MIPS32 PASS; musl cross-compilation IN PROGRESS; ARMv6/ARMv7 and package gates pending. Draft. |
| #137 — geo and portable synchronization | `7914893e994a650a86d9fbc041d4fcf270469a5a` | Stale parent #99 head `30b46bf` | Run `47426566459` failed Clippy with compile/test API mismatches against the newer parent. Do not rebase until the parent stack is reconciled. Draft; not mergeable. |
| #105 — combined snapshot parent | `253032fbdacc70ab12dbe6ed0c033445e6a90250` | Based on #90 head `b0d79e0` | Run `47411287623`: all four jobs PASS, including qualified ARM64 package. Draft; not merged. |
| #125 — telemetry integration candidate | `15877bf2b6f4e42f69e6080e60665ee2d5b862d0` | Based on #105 head `253032f`; includes an earlier #99 parent | Open Draft. It is not qualification of the current #99 head. |
| #42 — engineering documentation | Live PR #42 head (self-updating docs branch) | Based on Rust integration baseline `3820165` | Open, unmerged, mergeable. Documentation migration only; no runtime source changes. |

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

1. Preserve #99 run `47427285511` as 4/4 PASS on exact head `4c5cb82`; reconcile the stale base before integration.
2. Continue #138 run `47429563614` from musl cross-compilation through ARMv6/ARMv7 and package provenance; keep it Draft and resolve the documentation scope overlap.
3. Reconcile #99's 41 unique commits with #105/#125 and the advanced base branch; do not perform a blind rebase.
4. Rebase #137 once onto the stable combined parent, then rerun all exact-head checks.
5. Run combined-stack compatibility tests and same-device before/after benchmarks.
6. Continue module-boundary work only after the qualification graph is stable.

## Operational constraints

- No production router writes, service restart, package install, release, deployment or Tachyon Core modification.
- No merge, product promotion, force-push or destructive history rewrite without separate approval.
- Never record credentials, API keys, tunnel secrets or sensitive router configuration in project documentation.


## 2026-12-04 21:32 UTC — exact branch and CI checkpoint

### Current active PRs

| PR | Branch / exact head | Base | Current exact-head evidence | State |
|---|---|---|---|---|
| #99 | Pure-Rust telemetry + Telegram projections / observer snapshots | `4c5cb822391f2ab53b2caef223ab16d98bc49372` | `47427285511` | Rust/Full/Light, service-probe, musl, MIPS32 and cross-target gates PASS; ARMv6/ARMv7 package build running. Draft; not mergeable. |
| #138 | `qualification/product-upstream-telegram-device-projection-r6-20261204` — `b87645a3fa73eec425446de133386d70f4d93a3f` | #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372` | Run `47429563614`: ShellCheck/Packager, Frontend/Locale, rustfmt and Clippy PASS; unit tests running; later target/package gates pending | Draft; mergeable but unstable |
| #137 | `qualification/product-upstream-geo-sync-boundaries-r2-20261204` — `7914893e994a650a86d9fbc041d4fcf270469a5a` | Older #99 head `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef` | Its recorded run is not evidence for the current parent stack | Draft; dirty/stale base |
| #119 | `qualification/product-upstream-architecture-stack-20261204` — `411f4d83271227398341a1663647505361e25280` | #125 head `15877bf2b6f4e42f69e6080e60665ee2d5b862d0` | Earlier integrated architecture candidate; parent does not contain current #99 head | Draft; do not merge without parent reconciliation |
| #42 | `docs/project-source-of-truth-20261204` — `76c621b1c7af390155b1f53001c3e03d23f70474` | `qualification/product-upstream-20261204` | Canonical architecture/roadmap/status/engineering documentation branch | Open; unmerged |

### CI correction history

- #138 predecessor run `47428938178` failed at Clippy because the parity fixture reassigned `TgBotConfig.bot_proxy_section` after `Default::default()`.
- Commit `b87645a3fa73eec425446de133386d70f4d93a3f` changed the fixture to struct-update initialization.
- Current run `47429563614` has passed formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl audit and MIPS32. Musl cross-compilation is in progress; ARMv6/ARMv7 and package gates remain pending. Do not infer success for pending gates.

### Current implementation facts

- #138 consolidates the Telegram device list/detail projections and clones only the live LAN-device vector on read paths after releasing the store guard.
- #99 retains 23 full-store clones in Telegram menus: 21 checked ordinary mutation candidates plus two device routing/block transaction candidates; read-only full-store clones and full LiveTelemetry clones are zero at the recorded #99 head.
- Core config projection retains only the Telegram routing-section reference required by the compiler.
- No new dependencies, store schema changes, Core changes, router changes or deployment actions are part of #138.

### Branch and cleanup controls

- The default `main` branch remains the historical ucode line; the Rust 2.0 integration baseline is not `main`.
- Keep upstream mirror `2.0` clean. Do not merge or promote a qualification branch until its complete combined exact-head CI and package provenance pass.
- Freeze new optimization branches until #99/#91/#96 and their children are reconciled.
- PR #138 contains duplicate documentation files; PR #42 remains the canonical documentation migration. Consolidate rather than maintain competing ROADMAP/STATUS/ENGINEERING_NOTES copies.
- Latest cleanup evidence still finds no additional safe orphan beyond the already documented PR #80/#82 removals. Do not delete generated assets, locale mirrors, test fixtures or package inputs.

No merge, release, package promotion, install, router change, Tachyon Core change, service restart or deployment was performed in this checkpoint.

## 2026-12-04 21:38 UTC — parent #99 exact-head qualification completed

- PR #99 exact head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run `47427285511`, is now **4/4 PASS**. Frontend/Locale, ShellCheck/Packager, rustfmt, Full/Light Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit, MIPS32 atomic compatibility, musl cross-compilation, ARMv6/ARMv7 package build and qualified ARM64 package all completed successfully.
- Qualified ARM64 artifact: `15893182138`, `product-openwrt-aarch64-2.0.0-ci-4c5cb822391f2ab53b2caef223ab16d98bc49372` (8,392,527 bytes). CI completed source-identity, native-architecture and package/ELF evidence steps before upload.
- This is exact-head qualification only. PR #99 remains Draft and GitHub reports `mergeable=false / dirty` because its base is still `d38745b49600e9b88c718caaaae4d6425ba86c6a`. Do not merge or infer that the parent DAG is reconciled.
- PR #138 remains at `b87645a3fa73eec425446de133386d70f4d93a3f`, run `47429563614`: formatting, Clippy, tests, service-probe, Pure-Rust/musl audit, MIPS32 and musl cross-targets PASS; ARMv6/ARMv7 package build is running. Keep Draft until the final package gate and artifact evidence finish.
- Next: reconcile #99 parent-first with the qualified #91/#96 combined stack, then rebase/port #138 onto the reconciled parent and run combined exact-head CI. No force-push, merge, package promotion, install or deployment.


## 2026-12-04 — live qualification and diagnostics snapshot checkpoint

- Current #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run `47427285511`: frontend, ShellCheck/Packager, rustfmt, Full/Light Clippy and tests, service-probe prerequisites, Pure-Rust/musl dependency audit, MIPS32 atomic compatibility and musl cross-targets passed. ARMv6/ARMv7 package build remained active at last inspection.
- Current #138 head `b87645a3fa73eec425446de133386d70f4d93a3f`, run `47429563614`: Frontend/Locale and ShellCheck/Packager passed; Rust unit tests were running. Previous rustfmt failure was on superseded head `43c9957`.
- Current #137 head `7914893e994a650a86d9fbc041d4fcf270469a5a` is based on stale parent `30b46bf`; its Clippy run failed with unresolved parent API/test-shape errors. Do not rebase until the active parent and device-projection child are terminal.
- The #138 source narrows `core_config_projection` to the Telegram routing-section reference only and unifies read-only device views in `DeviceCollectionSnapshot`. Menu inventory remains 23 full-store clone sites, all transaction candidates; zero read-only full-store and zero full LiveTelemetry clones.
- Next source audit: replace broad clones in `run_ai_doctor_with_core`, `run_fakeip_probe` and `run_leak_check` with field-specific snapshots; keep `build_doctor_report` as a separate, more complex boundary.
- No new safe file deletion, merge, package promotion, install, router change, service restart or deployment occurred.


## 2026-12-04 21:38 UTC — exact-head qualification refresh

- PR #99 exact head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run `47427285511`: all four jobs completed SUCCESS, including ARM64 package provenance. PR remains Draft and not mergeable because of the stale/diverged base.
- PR #138 exact head `b87645a3fa73eec425446de133386d70f4d93a3f`, run `47429563614`: core Rust gates through MIPS32 passed; musl cross-compilation is in progress, ARMv6/ARMv7 and package gates pending.
- PR #42 documentation branch remains open, unmerged and mergeable; its exact head changes as the living documentation is updated. It remains the canonical documentation migration.
- No merge, rebase, deletion, installation, service restart, router write, release or deployment was performed.

## 2026-12-04 21:43 UTC — package gate and tracked-tree audit

- #99 exact-head run `47427285511`: **4/4 PASS** on `4c5cb822391f2ab53b2caef223ab16d98bc49372`, including ARMv6/ARMv7 and qualified ARM64 package jobs. ARM64 artifact: `15893182138`. PR remains Draft and dirty/non-mergeable against its old base.
- #138 exact-head run `47429563614` on `b87645a3fa73eec425446de133386d70f4d93a3f`: all checks through musl cross-compilation PASS; ARMv6/ARMv7 package build remains in progress. Keep Draft.
- Recursive tree comparison was complete (not truncated): #99 = 632 blobs / 29,419,092 bytes; #138 = 635 blobs / 30,047,260 bytes. The only path additions on #138 are the three project documentation copies (ENGINEERING_NOTES, PROJECT_STATUS, ROADMAP); there are no path removals and no temporary, backup, cache or build-output artifacts.
- The documentation copies should be consolidated into canonical PR #42 after parent rebase, not maintained independently or deleted before their content is safely inherited.
