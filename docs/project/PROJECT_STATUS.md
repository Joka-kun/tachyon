# Tachyon Fork — Project Status

Last updated: 2026-12-05

## Current integration

- Repository: `Joka-kun/tachyon`.
- Active integration PR: #119 — Integrated architecture qualification.
- PR state: open, Draft; it is not approved for merge or promotion.
- Working branch: `qualification/product-upstream-architecture-stack-20261204`.
- Parent branch: `qualification/product-upstream-telemetry-snapshot-stack-20261204`.
- PR #143 was closed as superseded; its useful device-detail projection work is already present in #119. Do not recreate it as a duplicate PR.

## Work completed in this pass

- Added the explicit expected-revision path to REST full-store replacement and restore operations.
- Captured the store revision before parsing/preparing a full replacement, so intervening writes cause a conflict rather than silent overwrite.
- Moved profile restore JSON/UCI map publication until after successful transaction commit.
- Kept committed-store read guards through REST mirror synchronization and removed avoidable full-store clones in the affected API paths.
- Updated UBUS and CoreManager synchronization paths to publish from the current committed store under a read guard.
- Reordered snapshot/import/reset mirror publication so the JSON/UCI map and derived section cache are updated while the committed store is guarded.
- Preserved stable IP-based Telegram device callback identity and fail-closed behavior.

## Latest integration CI blocker — AI Doctor stack

- Parent PR #119 workflow run `47447294930` passed Frontend CI, ShellCheck/packager checks, Full/Light Clippy and Full/Light test compilation.
- The full unit-test run then aborted with a stack overflow in `ai_doctor::tests::test_ai_doctor_v4_tool_calling_loop_and_redaction_against_mock_server` under `RUST_MIN_STACK=524288`.
- The AI Doctor v4 entry future is now heap-boxed at the public wrapper and direct async test call sites. This reduces future storage on the constrained stack without increasing the stack size or skipping the test.
- The new exact-head CI run is pending; no passing test result is claimed yet.

## Mirror publication follow-up

- Parent PR #180 now uses `RouterStoreData::mirror_sync_projection()` to avoid cloning the LAN device registry and other unrelated state for mirror/cache work.
- Follow-up branch: `qualification/product-upstream-mirror-store-revision-recheck-20261205`, based on observed parent HEAD `5d1583bbed75f52923a766aaf196a29e1f16f121`.
- The follow-up captures `base_revision` separately from the projection and rechecks it immediately before JSON publication. A changed revision refreshes the projection and retries, preventing an older detached snapshot from overwriting newer managed fields.
- Ordinary JSON-section map merges now read/replace under the global write lock. Explicit `MirrorSectionsSeed` publications remain generation-ordered replacements; all seed producers and partial map writers still need a full interleaving audit.
- The Store read guard and global section-map lock are released before section-cache generation and per-section file I/O.
- A focused test exercises revision refresh after a writer commits while the mirror mutex remains held. Exact-head CI is pending; no runtime performance claim is made.
- PR #193 proposes a competing three-way merge strategy. Do not merge it independently until its semantics are reconciled with the parent generation-based seed model.

## Qualification state

- No local build or benchmark result is claimed by this pass.
- The latest observed CI runs before this documentation commit were still running; they do not qualify the final tree after documentation changes.
- Documentation commits also require the repository's normal CI/doc checks to complete.
- Keep PR #119 Draft until all exact-head checks pass and the stacked parent is reconciled.

## Safety state

- No Tachyon Core source or binary was modified.
- No live router configuration, service, package or deployment was changed.
- No PR was merged and no package was promoted.
- No files were deleted in this pass: the current integration tree contained no clearly safe temporary/backup/unused candidate.

## Immediate next actions

1. Verify the current exact-head CI results and fix only evidence-backed failures.
2. Add REST-level regression tests for full replacement success, concurrent-write conflict and failed-restore mirror preservation.
3. Finish the transaction-caller and JSON/UCI publication audit.
4. Reconcile the PR stack and re-run all required qualification gates on the final combined head.
5. Measure CPU, memory, allocations and lock timing before claiming runtime improvements.