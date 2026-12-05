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

## Follow-up optimization in progress

- Existing PR #160 remains the dedicated snapshot-metadata branch; it is being advanced onto the current PR #119 head `377f8a4788bb55539ed3a11f8f6db636f67d828c` rather than duplicated.
- Native snapshot listing and retention use a metadata-only Serde header; large `store_data` and `config_sections` payloads are skipped as allocated values, while legacy/incomplete formats retain the full parser.
- Added direct/wrapped/legacy coverage and a parity test against the full parser for a canonical native profile.
- The previous PR #160 CI attempt stopped at rustfmt before Clippy/tests; this follow-up includes the formatting correction. Exact-head CI is pending.
- No CPU/RSS improvement is claimed: the JSON stream is still read and validated; the intended reduction is payload materialization and heap allocation.

## Snapshot metadata streaming follow-up

- Dedicated follow-up branch: `qualification/product-upstream-snapshot-streaming-envelope-20261205`, stacked on PR #160.
- Replaced the untagged envelope with a streaming `MapAccess` visitor after confirming Serde 1.0.229's untagged derive buffers the full value through `ContentVisitor`.
- Direct and wrapped profile metadata remain supported; large payload fields are skipped during the header probe, and wrapped profiles use a normal struct deserializer.
- Added a wrapper regression fixture with unrelated outer metadata/payload. PR #160's prior exact-head CI failed Clippy on a collapsible nested if; that correction is now included in parent head `95500400e4e411a1ee633f6e55394d3f48623539`. PR #177 is being rebased directly onto this parent so the AI Doctor stack fix is preserved. Exact-head CI is pending; performance gains are not yet quantified.

## Qualification state

- No local build or benchmark result is claimed by this pass.
- The latest observed CI runs before this documentation commit were still running; they do not qualify the final tree after documentation changes.
- Documentation commits also require the repository's normal CI/doc checks to complete.
- Keep PR #119 Draft until all exact-head checks pass and the stacked parent is reconciled.

## Safety state

- No Tachyon Core source or binary was modified.
- No live router configuration, service, package or deployment was changed.
- No PR was merged and no package was promoted.
- No files were deleted: `tmp_msg.txt` is already absent, and `copyToClipboard.ts` still has live consumers.

## Immediate next actions

1. Verify the current exact-head CI results and fix only evidence-backed failures.
2. Add REST-level regression tests for full replacement success, concurrent-write conflict and failed-restore mirror preservation.
3. Finish the transaction-caller and JSON/UCI publication audit.
4. Reconcile the PR stack and re-run all required qualification gates on the final combined head.
5. Measure CPU, memory, allocations and lock timing before claiming runtime improvements.