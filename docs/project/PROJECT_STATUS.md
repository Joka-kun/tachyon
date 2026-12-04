# Tachyon Fork — Project Status

## Continuation — 2026-12-05 test-only lock accessor correction

- Parent PR #119 HEAD: `9a6c2cdb2c98d74cfbd48e561ad90d4c75b9c2d9`.
- Parent CI run [47446435514](https://github.com/Joka-kun/tachyon/actions/runs/47446435514) completed with Rust compile errors `E0599`: the parent removed `blocking_write` / `blocking_read` while synchronous unit tests still call them (six call-site errors). Frontend/Locale and ShellCheck/Packager passed; ARM64 qualification was skipped. Run 47446632505 was cancelled.
- Earlier exact-head run [47445467565](https://github.com/Joka-kun/tachyon/actions/runs/47445467565) failed in Clippy on the superseded `34c6637` head; subsequent parent commits addressed those lint findings but removed test-required accessors.
- Correction branch: `qualification/product-upstream-clippy-cleanup-parent119-r2-20261205`, created from the exact parent HEAD.
- The correction restores synchronous store accessors only for unit tests (`#[cfg(test)]`). Production retains async-only access; no runtime behavior or dependencies are added. The exact source fix has been committed; new-branch CI is still pending.
- New branch CI has not yet been observed; do not mark the correction qualified until its exact HEAD completes all required checks.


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