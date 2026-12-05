# Tachyon Fork — Architecture Roadmap

Last updated: 2026-12-05

## Scope and invariants

- Repository: `Joka-kun/tachyon`.
- Working integration: PR #119, branch `qualification/product-upstream-architecture-stack-20261204`.
- Preserve existing product behavior, Full/Light edition parity, feature-gated builds and upstream compatibility.
- Do not modify Tachyon Core, the live router configuration, running services or deployed packages.
- No merge, release, installation or deployment is authorized by this roadmap.
- Add no dependency without a demonstrated need and a portability review.
- Delete only files proven unused by source references, build scripts, packaging, documentation and tests.

## P0 — Correctness and qualification

- [x] Move country/flag detection into pure `geo.rs`; retain compatibility re-exports.
- [x] Move portable atomic primitives into `sync_primitives.rs`; retain the old public type path.
- [x] Add versioned store writes and reject stale transaction candidates before validation and again under the publication write lock.
- [x] Reject unstamped (`base_revision == 0`) candidates on the ordinary transaction path.
- [x] Add an explicit replacement transaction API for imports, snapshots, LKG, history and reset operations; require the revision to be captured before loading or parsing the replacement.
- [x] Migrate UBUS import, LKG restore, snapshot restore/reset, diagnostics rollback and CoreManager rollback to explicit replacement semantics.
- [x] Migrate REST `/api/store`, `/api/wizard/apply` and `/api/restore` to capture and pass the expected revision.
- [x] Publish restored JSON/UCI sections only after successful commit; recheck the Store revision immediately before publication and refresh the owned mirror projection if a newer commit won the race.
- [x] Remove avoidable full-store clones from REST mirror synchronization and use the current committed snapshot for UBUS/CoreManager synchronization.
- [ ] Add REST-level regression coverage for successful full replacement and a concurrent write during preparation; verify conflict response and unchanged JSON/UCI mirror on failure.
- [ ] Audit every remaining transaction caller and every state-aware JSON/UCI publication path for stale snapshots or side effects before commit.
- [x] Heap-box the AI Doctor v4 async analysis future at its entry points so the large future does not overflow the 512 KiB test stack.
- [ ] Re-run the full Full/Light test suites with `RUST_MIN_STACK=524288` and confirm the AI Doctor tool-loop regression passes.
- [ ] Run exact-head CI after the latest code and documentation commits: formatting, Clippy, Full/Light tests, service-probe, pure-Rust musl, MIPS32, cross-target and qualified package provenance.
- [ ] Reconcile the stacked PR base with the current architecture parent before considering promotion.

## P1 — Reduce copying and simplify hot paths

- [x] Introduce compact diagnostics and route-explain projections instead of cloning full `RouterStoreData` / `LiveTelemetry` for read-only views.
- [x] Introduce compact Telegram `DeviceViewEntry` and detail-only indexes; perform discovery, merge and sorting after lock release.
- [x] Replace device-list index callbacks with stable IP identity and fail closed when the selected device disappears.
- [x] Keep mutation candidates as versioned full-store snapshots; do not weaken transaction checks to optimize read-only paths.
- [ ] Continue auditing remaining full-store clones in API, UBUS, diagnostics, subscription and Telegram paths; distinguish required mutation snapshots from read-only projections.
- [ ] Measure lock wait/hold time before adopting borrow-based serialization or extending lock scopes.
- [ ] Benchmark CPU, peak RSS and allocation counts on the same target hardware and configuration before claiming speedups.

## P2 — Repository hygiene

- [ ] Recheck generated artifacts, duplicated resources and obsolete compatibility code against build/package manifests.
- [ ] Remove a file only after proving it is not referenced by source, scripts, packaging, CI, docs, tests or downstream consumers.
- [x] Audited the current integration tree for obvious temporary/backup/unused file names; no safe deletion candidate was identified in this pass.

## Exit criteria

1. No stale or unversioned partial mutation can overwrite a newer store revision.
2. Full replacement/import/restore paths use an explicit expected-revision contract.
3. JSON/UCI mirror and section-cache publication cannot be performed from an older detached store snapshot.
4. Existing behavior and Full/Light parity are covered by regression tests.
5. Exact-head CI and package provenance checks pass on the final integrated tree.
6. Same-device benchmarks demonstrate any claimed CPU/RAM/allocation improvement.
7. Tachyon Core and the live router remain unchanged until a separately approved qualification and deployment step.

## 2026-12-05 — revision-pinned mirror publication

- Parent: PR #180, branch `qualification/product-upstream-mirror-sync-order-lock-r2-20261205`, observed parent HEAD `5d1583bbed75f52923a766aaf196a29e1f16f121`.
- Follow-up branch: `qualification/product-upstream-mirror-store-revision-recheck-20261205`.
- The mirror snapshot uses `RouterStoreData::mirror_sync_projection()` rather than cloning the full store. It captures the source `base_revision` separately because projections intentionally reset process-local revision metadata.
- Before publishing, the code reacquires a Store read guard. If the revision changed after the initial projection, it refreshes the projection and retries.
- Ordinary mirror syncs merge against the latest JSON-section map while holding the global write lock. Explicit `MirrorSectionsSeed` values remain generation-ordered replacements; all seed producers and partial map writers still require interleaving audit.
- Store and global map locks are released before per-section cache generation and its filesystem I/O. Exact-head CI is pending; no performance gain is claimed until measured.
