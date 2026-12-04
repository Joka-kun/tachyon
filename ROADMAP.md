# Tachyon Fork — Roadmap

Last updated: 2026-12-05

## Goal

Maintain the smallest reliable Tachyon 2.0 fork that preserves upstream behavior, keeps the core stable, reduces avoidable state copying and operational complexity, and makes secondary components easier to update independently.

## Non-negotiable constraints

- Work only in `Joka-kun/tachyon`; do not push changes to `Dushnilin/tachyon`.
- Do not modify, replace, rebuild, or redistribute Tachyon Core as part of this work.
- Do not experiment on or deploy to the working router.
- Do not install packages, restart services, promote releases, or change production configuration.
- Keep every source change isolated on a qualification branch and leave it Draft until exact-head checks pass.
- Preserve existing user-facing behavior, API/schema contracts, Full/Light feature behavior, and platform compatibility.
- Remove a file only after references, build/package inputs, generated assets, tests, and upstream ownership have been checked.
- Do not claim runtime speedups from code shape alone; use matched-device latency, CPU, and RSS measurements.
- Prefer existing standard-library, Rust, OpenWrt, Cargo, procd, and upstream mechanisms; add no dependency without a measurable need.

## Current repository baseline

- Fork: `Joka-kun/tachyon`.
- Upstream: `Dushnilin/tachyon`.
- Active integration parent: PR #119, branch `qualification/product-upstream-architecture-stack-20261204`.
- Current parent source SHA after parent-first reconciliation: `8f8d1676f35208df5e81c161bcb5661d16710d99`.
- Parent PR #119 is Draft. Its exact-head CI run `47440879853` was in progress at the time this roadmap was updated; that run does not qualify a child commit.
- `Cargo.toml` defines one Rust 2024 binary, Full and Light feature sets, and nine direct dependencies.
- `AppState` keeps persistent `RouterStoreData` and runtime `LiveTelemetry` in separate async `RwLock`s.
- Source-size baseline on the parent SHA: `src/ubus_bridge.rs` 23,892 lines; `src/store.rs` 16,565 lines; `src/snapshots.rs` 2,757 lines. These are review signals, not proof that a file must be split.
- The active source tree did not contain a `ROADMAP.md`; this root file is the single canonical roadmap for this fork branch.

## Current work session

### Implemented on the child qualification branch

- Branch: `qualification/product-upstream-cli-lazy-store-snapshot-20261205`.
- Parent: exact SHA `8f8d1676f35208df5e81c161bcb5661d16710d99` (current PR #119 head).
- `execute_pure_rust_tachyon_cli` now tries component commands that do not require a detached store before cloning `RouterStoreData`.
- Only `subscription_update`, `subscription_update_async`, `subscription_update_if_due`, and `service_health_check` are classified as requiring the detached store argument.
- The component handler accepts an optional store snapshot and returns `None` for a store-dependent branch if the snapshot has not been supplied; the dispatcher then takes the existing snapshot and retries.
- `component_action` is deliberately not classified as store-dependent: its language update uses `AppState` directly, not the detached snapshot parameter.
- Added a unit test for the dependency classification.
- No new dependencies, runtime processes, API changes, schema changes, Core changes, router changes, install, or deployment.
- This is a structural reduction in unnecessary full-store clones. No numerical runtime improvement is claimed.

### Verification status

- Previous child run `47440217829` reached Clippy and failed on `clippy::collapsible_if` in the new nested dispatch guard. The guard is collapsed with a Rust 2024 let-chain in this rebased candidate.
- Required gates: formatting, Full and Light Clippy/tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 atomic boundary, musl cross-compilation, ARMv6/ARMv7 package qualification, and exact artifact provenance.
- Parent PR #119 exact-head CI is tracked separately; its result is not transferable to this child commit.
- Keep the child PR Draft until its own exact-head workflow is fully green.

## Prioritized roadmap

### P0 — Qualify current integration

- [ ] Check PR #140 exact-head CI and reconcile any failure on the exact current head.
- [ ] Qualify the lazy component snapshot change on its exact child head in Full and Light builds.
- [ ] Review the final diff for accidental changes to Core, router configuration, API contracts, generated assets, or unrelated files.

### P1 — Measure before claiming performance

- [ ] Establish a reproducible baseline on the same supported router/device for CLI dispatch latency, daemon RSS, CPU, and lock wait/hold time.
- [ ] Compare the parent and child candidates under identical commands and state sizes.
- [ ] Record sample count, warm-up, median, p95, device model, architecture, firmware, and build flags.

### P1 — Reconcile architecture branches parent-first

- [ ] Review PR #93 (UBUS CLI handler extraction) against the current integration parent; its existing branch is based on an older line and must not be merged blindly.
- [ ] Review PR #95 (proxy URI parser extraction) against the current integration parent using the same parent-first method.
- [ ] Keep one canonical implementation for each snapshot/projection path; close superseded branches only after proving their unique changes are preserved.

### P2 — Continue architectural simplification

- [ ] Audit `ubus_bridge.rs` for further command groups that can avoid full-store and full-live snapshots.
- [ ] Audit `store.rs` for domain boundaries and repeated persistence/serialization logic before proposing file extraction.
- [ ] Review `snapshots.rs` for backup/profile responsibilities and lock duration; do not trade clone cost for long writer-blocking locks without measurement.
- [ ] Keep Full/Light feature predicates and MIPS32 portability constraints explicit in any module extraction.

### P2 — Repository cleanup

- [ ] Reconcile existing cleanup PRs #80 and #82 before proposing overlapping deletions.
- [ ] Preserve translations, generated frontend/LuCI assets, screenshots, package inputs, tests, fixtures, and platform adapters unless a complete reference/build audit proves them obsolete.
- [ ] Do not create duplicate architecture plans or multiple roadmap files.

## Session log

| Date | Change | Evidence / status |
|---|---|---|
| 2026-12-05 | Added lazy store-snapshot dispatch and dependency classification test; created the canonical roadmap and architecture map; re-parented to current PR #119; corrected Clippy's `collapsible_if` finding. | New exact-head CI pending; no merge or deployment. |

## Definition of done

- Exact-head Full/Light tests, Clippy, formatting, portability, package, and provenance gates pass.
- No essential functionality or compatibility contract regresses.
- Measured performance results improve or remain neutral within stated variance; no unsupported claims.
- Every new abstraction or file has a clear responsibility and removes more complexity than it adds.
- Documentation and this roadmap match the actual repository state.
