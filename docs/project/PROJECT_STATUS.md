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

## Parallel optimization — config-validation projection

- PR #178: [perf(validation): narrow config settings snapshot](https://github.com/Joka-kun/tachyon/pull/178), Draft.
- Branch: `qualification/product-upstream-config-validation-settings-projection-parent119-20261205`.
- PR #178 is based exactly on parent PR #119 head `e3a85107fab63ae4a9b634c5e530ef191bdbb419`; its one-commit comparison is ahead by one and not behind.
- The source audit identified 77 transitive settings inputs for config compilation/planning out of 229 `GlobalSettings` fields. The full projection remains intact for Telegram section views and route tracing.
- The validation handler uses the narrower projection; tests cover all selected fields, excluded UI/session credentials, and full-store versus projected validation parity.
- PR #178 workflow run `47449494529`: ShellCheck/packager passed; Frontend/Locale was still running at the last check; Rust checks had not yet reported a result.
- No CPU/RAM/allocation improvement is claimed until same-hardware benchmarks are recorded.

## Qualification state

- No local build or benchmark result is claimed by this pass.
- Parent PR #119 exact-head run `47448913835`: Frontend/Locale and ShellCheck/packager passed; the Rust Check/Test/Pure-Rust Audit job was still running after the AI Doctor constrained-stack fix.
- PR #178 and documentation changes require their own exact-head checks; earlier passing jobs do not qualify later commits.
- Keep PR #119 and PR #178 Draft until all exact-head checks pass and the stacked parent is reconciled.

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