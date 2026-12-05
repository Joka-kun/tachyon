# Tachyon Fork — Project Status

Last updated: 2026-12-05

## Current integration

- Repository: `Joka-kun/tachyon`.
- Active integration PR: #119 — Integrated architecture qualification.
- PR state: open, Draft; it is not approved for merge or promotion.
- Working branch: `qualification/product-upstream-architecture-stack-20261204`.
- Parallel mirror-sync PR #168: open, Draft; branch `fix/mirror-sync-order-lock-20261205`; head `01091359dfa68a308a5f9621c1fbcb8780642afd`, based on current parent `e3a85107fab63ae4a9b634c5e530ef191bdbb419`.
- Documentation PR #184: open, Draft; branch `docs/mirror-sync-roadmap-20261205`; exact-head doc checks pending.
- Parent branch: `qualification/product-upstream-telemetry-snapshot-stack-20261204`.
- PR #143 was closed as superseded; its useful device-detail projection work is already present in #119. Do not recreate it as a duplicate PR.

## Work completed in this pass

- Added the explicit expected-revision path to REST full-store replacement and restore operations.
- Captured the store revision before parsing/preparing a full replacement, so intervening writes cause a conflict rather than silent overwrite.
- Moved profile restore JSON/UCI map publication until after successful transaction commit.
- Moved mirror/cache generation outside Store read-lock scopes using a per-AppState publication gate and a latest owned Store snapshot; full-store cloning is a temporary trade-off pending a narrower projection.
- Migrated UBUS and CoreManager mirror/cache paths to state-aware publication helpers; no long-lived Store guard is retained during cache generation or file writes.
- Snapshot/import/reset publication now occurs only after successful transaction commit and under the mirror gate; the full helper re-reads the current Store and publishes JSON/UCI plus derived caches from the owned snapshot.
- Preserved stable IP-based Telegram device callback identity and fail-closed behavior.
- Routed Telegram Bot commit, restore, import and quick-fix synchronization through the same gate, retaining the custom Telegram UCI serializer.
- Added a concurrency regression test for Store-writer progress and latest-snapshot ordering; exact-head execution is still pending.

## Mirror publication PR #168

- PR #168 moves state-aware JSON/UCI and section-cache publication to a per-`AppState` gate.
- The Store read guard is held only while cloning the current state; cache construction and filesystem writes happen after it is released.
- REST, UBUS, CoreManager, startup/reload and Telegram Bot paths use the shared helpers. The Telegram-specific compatibility serializer runs under the same gate.
- The branch is 2 commits ahead and 0 behind the current parent at the time of this update. It remains Draft and is not approved for merge.
- The current mirror snapshot still clones full `RouterStoreData`; a narrow `SectionCacheSnapshot` is the next optimization. First-pass cache inputs are `settings`, `sections`, `outbound_sources`, `outbound_groups` and `balancers`; the JSON/UCI map needs a broader projection and should be built separately. This is a static audit, not a final field contract.

## Latest integration CI blocker — AI Doctor stack

- Parent PR #119 workflow run `47447294930` passed Frontend CI, ShellCheck/packager checks, Full/Light Clippy and Full/Light test compilation.
- The full unit-test run then aborted with a stack overflow in `ai_doctor::tests::test_ai_doctor_v4_tool_calling_loop_and_redaction_against_mock_server` under `RUST_MIN_STACK=524288`.
- The AI Doctor v4 entry future is now heap-boxed at the public wrapper and direct async test call sites. This reduces future storage on the constrained stack without increasing the stack size or skipping the test.
- The new exact-head CI run is pending; no passing test result is claimed yet.

## Qualification state

- No local build, test or benchmark result is claimed by this pass.
- No workflow run or combined status is currently attached to exact head PR #119 (`e3a85107...`) or PR #168 (`01091359...`); PR #184 also has no workflow run/status attached to its current branch head. No Full/Light, Clippy or test pass is claimed for these heads.
- Historical workflow results qualify only their exact commit trees and do not qualify later rebases or commits.
- Documentation commits also require the repository's normal CI/doc checks to complete.
- Keep PR #119 Draft until all exact-head checks pass and the stacked parent is reconciled.

## Safety state

- No Tachyon Core source or binary was modified.
- No live router configuration, service, package or deployment was changed.
- No PR was merged and no package was promoted.
- Repository hygiene audit: 637 tracked paths; no obvious `.bak`, `.orig`, `.tmp`, `.swp`, `target`, `node_modules`, `dist`, `build` or tracked binary artifacts. The two lockfiles (`Cargo.lock`, frontend `package-lock.json`) are retained. No files were deleted because no safe removal candidate was proven.

## Immediate next actions

1. Obtain exact-head CI for PR #119 and PR #168; keep both Draft until formatting, Clippy, Full/Light tests and portability/package gates pass.
2. Add REST-level regression tests for full replacement success, concurrent-write conflict and failed-restore mirror preservation.
3. Complete the transitive field-use audit, then split JSON/UCI map generation from a narrow `SectionCacheSnapshot` (`settings`, `sections`, `outbound_sources`, `outbound_groups`, `balancers` are the current candidates); add parity tests before replacing the full clone.
4. Reconcile the PR stack and re-run all required qualification gates on the final combined head.
5. Measure CPU, memory, allocations and lock timing before claiming runtime improvements; only then remove files with a complete reference proof.
