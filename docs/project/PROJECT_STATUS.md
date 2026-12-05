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

## Latest integration CI — exact parent head green

- Parent PR #119 exact HEAD `e3a85107fab63ae4a9b634c5e530ef191bdbb419` passed workflow run [47448913835](https://github.com/Joka-kun/tachyon/actions/runs/47448913835).
- Frontend/Locale, ShellCheck/Packager, Full/Light Clippy, Full/Light unit tests, musl/MIPS32 checks, ARMv6/ARMv7 package builds and qualified ARM64 package all completed successfully on that exact head.
- An earlier run exposed an AI Doctor v4 stack overflow under `RUST_MIN_STACK=524288`. The async analysis future was heap-boxed; the subsequent exact-head full test run passed without increasing the stack size or skipping the regression test.
- This qualifies PR #119's current head only; it does not qualify stacked follow-up branches or later commits.

## Mirror publication follow-up — PR #180 and this branch

- Parent PR #180 introduces a per-AppState mirror mutex, captures a Store snapshot under a short read lock, and moves section-cache generation/file I/O outside the Store lock.
- Parent run [47452362255](https://github.com/Joka-kun/tachyon/actions/runs/47452362255) failed Clippy on two test-only `field_reassign_with_default` cases. The parent head `79066c8ff10c2906b3c14a4f1bf281570c264048` includes those fixes; the follow-up UCI assertion adjustment is now in parent head `f65181709a10b535c240c29492f430c5292a60c9`.
- Follow-up branch: `qualification/product-upstream-mirror-map-atomic-publication-20261205`, based on current parent head `f65181709a10b535c240c29492f430c5292a60c9`.
- The follow-up prevents a stale Store snapshot from overwriting newer managed fields: it rechecks `base_revision` under a fresh read guard and retries if a writer committed after snapshot capture.
- It merges the JSON/UCI map against the latest map while holding the global section-map write lock, so partial UCI/UI writes cannot be lost between read and replacement. The Store lock is released before section-cache generation and per-section file I/O.
- Two focused tests cover latest-map preservation and explicit restore-seed semantics. Parent run [47453688857](https://github.com/Joka-kun/tachyon/actions/runs/47453688857) is in progress; this branch's exact-head CI is pending. No runtime performance claim is made.
- PR #174's narrower guarded-publication implementation overlaps this more complete mirror path; reconcile it rather than merging both independently.

## Qualification state

- No local build or benchmark result is claimed by this pass. PR #119 has a green exact-head CI run; follow-up branches remain separately unqualified.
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