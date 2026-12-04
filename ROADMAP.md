# Tachyon Fork — Roadmap

Last updated: 2026-12-05 (UTC)

## Mission

Keep the Tachyon 2.0 fork small, reliable, easy to update and inexpensive to maintain. Preserve essential behavior while removing avoidable copies, duplicate implementations, unnecessary dependencies and unneeded operational layers.

The source repository and exact branch commits are the authority. Existing docs, old PR descriptions and prior design decisions are hypotheses until checked against source.

## Guardrails

- Work only in Joka-kun/tachyon; do not push fork changes to Dushnilin/tachyon.
- Do not modify or rebuild Tachyon Core as part of this project.
- Do not install, deploy, restart services, or change the working router.
- Keep source changes on isolated qualification branches and Draft PRs until exact-head checks pass.
- Preserve Full/Light behavior, API/schema compatibility, platform support, and upstream syncability.
- Delete files only after reference, build, package, generated-asset, test, and upstream-ownership checks prove they are unused.
- Prefer existing standard-library, Rust, OpenWrt and upstream mechanisms; add dependencies only for a demonstrated need.
- Do not claim performance gains without matched-device latency, CPU, RSS, and lock measurements.
- Never merge a stale branch solely because GitHub reports it mergeable; compare its exact parent and file-level diff first.
- Keep one canonical implementation for each behavior. Close or supersede duplicate candidate PRs rather than stacking competing implementations.

## Current baseline

- Repository: Joka-kun/tachyon; upstream: Dushnilin/tachyon.
- Active architecture parent: PR #119, branch qualification/product-upstream-architecture-stack-20261204.
- Current parent HEAD: 377f8a4788bb55539ed3a11f8f6db636f67d828c.
- Parent PR remains Draft and unmerged.
- Latest exact-head CI run: 47447294930, in progress at the last check. It is the only run that can qualify this exact parent HEAD.
- Previous exact-head run 47446435514 failed in Clippy/test compilation after the synchronous lock wrappers were removed. The current head restores those wrappers under cfg(test), preserving test fixtures while excluding the methods from production builds. This correction still requires a green exact-head run.
- The superseded run 47446632505 was cancelled; older green runs do not qualify the current tree.
- Rust 2024 single-binary application; default Full feature set and a Light feature set.
- Nine direct Cargo dependencies: anyhow, base64, num-bigint, rand, serde, serde_json, sha2, tokio, x25519-dalek.
- Cargo.lock contains 56 package entries and two locked syn major versions (2.0.119 and 3.0.10). This is a transitive version split, not proof of an unnecessary dependency; trace consumers before attempting deduplication.
- Recursive source-tree inventory: 637 tracked files, 34 Rust files and 373 TypeScript/TSX files. Do not equate file count with removable clutter.
- AppState separates persistent RouterStoreData and volatile LiveTelemetry behind versioned async locks.
- Large source files remain concentrated in config_gen.rs (39,075 lines), ubus_bridge.rs (24,020), store.rs (16,670), diagnostics.rs (14,436), core_mgr.rs (12,161) and net_stack.rs (10,770). Size is a reviewability signal, not a reason to split without a cohesive boundary.
- The canonical engineering documents are root ROADMAP.md and docs/development/architecture.md. User documentation under docs/ru and docs/en remains separate.

## Current optimization stack

### Parent: PR #119

- Integrated architecture qualification for geo and synchronization boundaries, followed by telemetry, diagnostics and compact Telegram device read models.
- The parent includes the compact DeviceViewEntry projection, observer store snapshot/policy split, reusable diagnostic projections, UBUS leak-check settings projection and shared Core configuration projection.
- Structural clone-count reductions are recorded as source observations only; they are not runtime speedup measurements.
- Do not merge or promote the parent until exact-head Full/Light checks, tests, portability and package provenance all pass.

### Active source candidates

| PR | Area | Scope | Required reconciliation |
|---|---|---|---|
| #148 | fw4 flow-offload quick-fix projection | diagnostics.rs, net_stack.rs, store.rs | Rebase on the qualified parent; verify projection parity and lock release before WAN/filesystem/nftables work |
| #153 | Subscription refresh stale-result handling | core_mgr.rs | Overlaps the subscription path in #157; do not integrate both independently |
| #154 | REST source revision guard and panel-auth field snapshot | api.rs | Source-parse guard must be retained; panel-auth work overlaps #157/#161 |
| #156 | Telegram observer ring deduplication and copy reduction | tg_bot.rs, tg_bot/tests.rs | Recheck lock order, event ordering, notification behavior and bounded-memory behavior |
| #157 | Subscription revision and panel-auth write path | api.rs, core_mgr.rs | Candidate for a consolidated subscription/auth integration; compare exact call paths with #153/#154/#161 |
| #167 | Lazy Store snapshot in component CLI dispatch | ubus_bridge.rs | Replayed onto parent HEAD 377f8a4; Draft exact-head CI run 47447517558 has Frontend/Locale and ShellCheck/Packager passing, Rust/Clippy still running |
| #160 | Snapshot-list metadata fast path | snapshots.rs | Rebase and verify native, wrapped and legacy profile compatibility |
| #161 | Complete panel-auth compare-and-apply path | api.rs | Compare with #154/#157; preserve one coherent auth snapshot, conflict behavior and save-failure rollback |

All candidates above are Draft and based on earlier PR #119 commits. They must be reconciled parent-first against 377f8a4 before their CI results can be considered relevant. A green run on an old base is historical evidence only.

### Duplicate and superseded work

- PR #147 and the stale-base PR #159 (CLI lazy Store snapshot) are closed; PR #167 is the current-parent replay. Do not reopen or duplicate the older branches.
- PR #138 (compact Telegram device projection) is closed without merge; its reviewed implementation was ported into PR #119. Do not re-port the older branch.
- PR #153 and #157 overlap on subscription refresh. #154, #157 and #161 overlap on panel-auth state. Select one canonical implementation after reviewing the complete current call paths and regression tests.
- PR #162 was closed without merge after equivalent Clippy cleanup appeared in the parent branch through parallel work. PR #163 was also closed as a duplicate after all four file blobs matched the parent; PR #166 was closed as stale after the test-only wrapper correction was absorbed into the parent. The initial deletion of blocking lock wrappers was not retained; the current parent uses cfg(test) instead.
- The older documentation PR #42 targets a stale branch and a second documentation layout. Root ROADMAP.md and docs/development/architecture.md are the single canonical engineering documentation locations; user-facing docs remain unchanged.

## Source and build facts

- The Rust application is one executable with a composition root in src/main.rs; there is no src/lib.rs.
- Cargo features provide Full and Light configurations. Both must be checked for shared Rust changes.
- The TypeScript application is built from fe-app-tachyon. build-views.js generates LuCI view JavaScript into the Full or Light package tree and compiles the Russian PO catalog into a static i18n asset. These outputs are build inputs, not disposable duplicates.
- OpenWrt and Entware package builders use Python standard-library modules. Keep their distinct target layouts unless a replacement preserves package metadata and payload provenance.
- The CI workflow covers frontend/locale, ShellCheck/packager, Rust formatting/Clippy/tests, Pure-Rust and target portability checks, and qualified ARM package builds.

## Prioritized next steps

### P0 — Stabilize the integration parent

- [ ] Wait for exact-head CI run 47447294930 on 377f8a4788bb55539ed3a11f8f6db636f67d828c.
- [ ] If it fails, inspect the exact failed step and logs; fix only the current head.
- [ ] Require Full and Light Clippy, unit tests, service-probe prerequisites, Pure-Rust audit, MIPS32 atomic compatibility, musl cross-compilation, ARMv6/ARMv7 package checks and artifact provenance.
- [ ] Keep PR #119 Draft until all required gates pass.

### P1 — Reconcile independent optimizations

- [ ] Build one canonical subscription/auth candidate from the reviewed #153/#154/#157/#161 changes; preserve the async source-parse revision guard and complete panel-auth compare-and-apply path without duplicate helpers.
- [ ] Confirm PR #167 (CLI lazy snapshot) passes exact-head Full/Light CI and verify every component command alias is classified. Rebase only if PR #119 advances before qualification.
- [ ] Rebase #160 (snapshot metadata) and verify native, wrapped and legacy snapshot compatibility.
- [ ] Rebase #148 (flow-offload projection) and confirm no store guard is held across probes, filesystem work or nftables commands.
- [ ] Rebase #156 (observer ring) and preserve event ordering, notification policy and the established store-before-live lock order.
- [ ] Run exact-head CI independently for each isolated branch. Do not merge one candidate's tests as evidence for another.

### P2 — Measure and simplify

- [ ] Benchmark CLI latency, snapshot-list time, CPU, RSS, allocation/parse volume and store-lock wait/hold on the same supported router and representative state size.
- [ ] Record before/after commands, firmware, architecture, build profile, dataset and raw output. No numerical claim without this evidence.
- [ ] Run a dependency audit using Cargo metadata/tree and a source-aware unused-dependency check. Investigate both syn major versions before attempting any reduction.
- [ ] Map the largest modules by responsibility and call graph. Extract only cohesive, independently testable boundaries; do not split solely to reduce line count.
- [ ] Audit every proposed file deletion against source references, generators, CI, packaging manifests, install/uninstall scripts, documentation, fixtures and upstream ownership.
- [ ] Preserve translations, generated frontend/LuCI assets, screenshots, package inputs, tests, fixtures and platform adapters unless the complete audit proves them obsolete.

## Cleanup decision

No tracked source or asset file is deleted in this update. The earlier proposed cleanup paths tachyon.ru.lmo, divider_stream.svg, fe-app-tachyon/.env.example and tmp_msg.txt are absent from the current parent tree; PO/POT translation sources and generated LuCI assets remain required by the build. No additional deletion is justified by the current evidence.

## Session log

| Date | Work | Status |
|---|---|---|
| 2026-12-05 | Reassessed the current Tachyon integration parent from source, manifests, build scripts and exact-head CI. | Parent remains Draft; CI pending. |
| 2026-12-05 | Detected Clippy blockers, then verified that synchronous lock helpers are used by unit-test fixtures. | Current parent gates them with cfg(test); exact-head CI run 47447294930 is pending. |
| 2026-12-05 | Reconciled concurrent PR activity and closed duplicate PR #162 without merging it. | Equivalent cleanup exists on the parent; no duplicate implementation retained. |
| 2026-12-05 | Replayed the CLI lazy-snapshot patch onto parent HEAD 377f8a4 as PR #167, closed stale PR #159, and verified the parent’s test-only lock wrapper correction. | PR #167 remains Draft; Frontend/Locale and ShellCheck/Packager passed, Rust/Clippy is running. No merge or deployment. |

## Definition of done

- Exact-head Full/Light formatting, Clippy, tests, portability, package and provenance checks pass.
- No essential feature, compatibility contract or upstream sync path regresses.
- Performance claims are supported by reproducible same-device measurements.
- Every new component or abstraction removes more complexity than it adds.
- No tracked file is removed without a complete consumer/build/package audit.
- The architecture document and roadmap describe the actual branch state, not intended or unverified behavior.
