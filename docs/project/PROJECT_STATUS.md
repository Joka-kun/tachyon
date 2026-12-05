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

## Parallel follow-up optimizations

- PR #160: complete streaming snapshot metadata path. It uses a custom `MapAccess` visitor rather than `#[serde(untagged)]`, skips large payloads with `IgnoredAny`, rejects duplicate wrapped `profile` keys and retains full-parser compatibility fallbacks.
- PR #182: independent lazy component CLI dispatch. Commands that do not need a detached store are handled before cloning `RouterStoreData`; the four store-dependent methods retain the snapshot path.
- PR #160 and PR #182 are separate Draft PRs based on the latest observed PR #119 head `e3a85107fab63ae4a9b634c5e530ef191bdbb419`.
- The former streaming follow-up PR #177 was consolidated into PR #160, so there is one snapshot implementation PR rather than an intermediate untagged-only stage. Earlier CLI attempts #159/#167 were superseded; #182 is the canonical open PR.
- The pre-streaming PR #160 head `9550040` passed Rust formatting, Clippy, tests and the Pure-Rust audit. The complete streaming head `4a1b801` requires its own exact-head CI. PR #182 also requires exact-head qualification.
- No CPU/RSS performance gain is claimed without same-device measurements.

## Qualification state

- No local build or benchmark result is claimed by this pass.
- The previous pre-streaming snapshot head passed its Rust test and Pure-Rust gates, but that result does not qualify the complete streaming head.
- Documentation commits also require the repository's normal CI/doc checks to complete.
- Keep PR #119 Draft until all exact-head checks pass and the stacked parent is reconciled.

## Safety state

- No Tachyon Core source or binary was modified.
- No live router configuration, service, package or deployment was changed.
- No PR was merged into the default branch and no package was promoted; PR #177's streaming changes were consolidated into the PR #160 draft branch.
- No files were deleted: `tmp_msg.txt` is absent, `copyToClipboard.ts` has live consumers, and the duplicate LuCI locale files are generated packaging targets.

## Immediate next actions

1. Verify exact-head CI for the complete streaming PR #160 and independent CLI PR #182; fix only evidence-backed failures.
2. Add REST-level regression tests for full replacement success, concurrent-write conflict and failed-restore mirror preservation.
3. Finish the transaction-caller and JSON/UCI publication audit.
4. Measure peak RSS and allocation counts for large snapshot listings on the same target device before claiming performance gains.
5. Measure CPU, memory, allocations and lock timing before claiming runtime improvements.