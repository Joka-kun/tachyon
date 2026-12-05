# Tachyon Fork — Architecture Roadmap

Last updated: 2026-12-05

## Scope and invariants

- Repository: `Joka-kun/tachyon`, a GitHub fork of `Dushnilin/tachyon`.
- Working integration: PR #119, branch `qualification/product-upstream-architecture-stack-20261204`, exact qualified HEAD `e3a85107fab63ae4a9b634c5e530ef191bdbb419`.
- Parent qualification: workflow run `47448913835` completed successfully on that exact HEAD.
- Parallel mirror-publication implementation: Draft PR #180, branch `qualification/product-upstream-mirror-sync-order-lock-r2-20261205`; exact-head CI is running.
- Documentation synchronization: Draft PR #184, branch `docs/mirror-sync-roadmap-20261205`.
- Preserve existing product behavior, Full/Light edition parity, feature-gated builds and upstream compatibility.
- Do not modify Tachyon Core, the live router configuration, running services or deployed packages.
- No merge, release, installation or deployment is authorized by this roadmap.
- Add no dependency without a demonstrated need and a portability review.
- Delete only files proven unused by source references, build scripts, packaging, documentation and tests.

## Upstream lineage

- Upstream main at the comparison point: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- The active qualification branch compares as 408 commits ahead and 0 behind upstream main; this is the correct synchronization line for the fork work.
- The fork's default `main` branch (`dc2f08a1e26bd716f75df4baad090f338a276c05`) has no common ancestor with upstream main. Do not target, merge or rebase product work onto that branch until its lineage is intentionally repaired.

## P0 — Correctness and qualification

- [x] Move country/flag detection into pure `geo.rs`; retain compatibility re-exports.
- [x] Move portable atomic primitives into `sync_primitives.rs`; retain the old public type path.
- [x] Add versioned store writes and reject stale transaction candidates before validation and again under the publication write lock.
- [x] Reject unstamped (`base_revision == 0`) candidates on the ordinary transaction path.
- [x] Add an explicit replacement transaction API for imports, snapshots, LKG, history and reset operations; require the revision to be captured before loading or parsing the replacement.
- [x] Migrate UBUS import, LKG restore, snapshot restore/reset, diagnostics rollback and CoreManager rollback to explicit replacement semantics.
- [x] Migrate REST `/api/store`, `/api/wizard/apply` and `/api/restore` to capture and pass the expected revision.
- [x] Heap-box the AI Doctor v4 async analysis future at its entry points and constrained-stack test call sites.
- [x] Run exact-head parent CI on `e3a8510`: Full/Light Clippy and tests, service-probe prerequisites, Pure-Rust audit, MIPS32 atomic check, cross-target checks and ARM release packaging all passed.
- [ ] Qualify the mirror-publication implementation in PR #180. It serializes publishers per `AppState`, captures an owned Store snapshot under a short read guard, then builds JSON/UCI and derived caches outside the Store lock.
- [ ] Add an out-of-order replacement-seed regression: a stale restore/import/reset map must not overwrite newer frontend-only or unknown section fields after waiting for the mirror gate.
- [ ] Define and enforce replacement-seed freshness using a mirror generation/revision token or transaction/publication ordering; the current mutex alone orders publication calls, not necessarily transaction commit order.
- [ ] Add REST-level regression coverage for successful full replacement, concurrent-write conflict and failed-restore mirror preservation.
- [ ] Run exact-head Full/Light CI for every child PR after its final commit; parent success does not qualify child branches.
- [ ] Reconcile the remaining stacked PRs before promotion; keep all candidate PRs Draft until their own exact-head checks pass.

## P1 — Reduce copying and simplify hot paths

- [x] Introduce compact diagnostics and route-explain projections instead of cloning full `RouterStoreData` / `LiveTelemetry` for read-only views.
- [x] Introduce compact Telegram `DeviceViewEntry` rows and detail-only indexes; perform discovery, merge and sorting after lock release.
- [x] Replace device-list index callbacks with stable IP identity and fail closed when the selected device disappears.
- [x] Keep mutation candidates as versioned full-store snapshots; do not weaken transaction checks to optimize read-only paths.
- [ ] PR #178: qualify a 77-field config-validation settings projection instead of copying all 229 `GlobalSettings` fields; preserve required collections and Full/Light parity.
- [ ] PR #181: qualify outbound-source-only snapshots for node-status generation; avoid cloning full `RouterStoreData`.
- [ ] PR #182: qualify lazy Store snapshots for CLI component commands; only the four Store-dependent commands should require the full snapshot.
- [ ] PR #183: qualify iterative JSON redaction and in-place scrubbing of owned AI Doctor values; keep the borrowed-copy API for callers that genuinely need a separate value.
- [ ] Replace the temporary full-store mirror snapshot with a narrow `SectionCacheSnapshot`; first-pass cache inputs are `settings`, `sections`, `outbound_sources`, `outbound_groups` and `balancers`. Verify every transitive helper and feature-gated path before implementation.
- [ ] Measure mirror snapshot copy cost and Store/mirror lock wait/hold time on the same target hardware before claiming a runtime improvement.
- [ ] Benchmark CPU, peak RSS and allocation counts on the same target hardware and configuration before claiming speedups.

## P2 — Repository hygiene

- [ ] Recheck generated artifacts, duplicated resources and obsolete compatibility code against build/package manifests.
- [ ] Remove a file only after proving it is not referenced by source, scripts, packaging, CI, docs, tests or downstream consumers.
- [x] Audited 637 tracked paths for obvious temporary/backup/build/cache/binary artifacts; no safe deletion candidate was identified. `tachyon.ru.lmo`, `assets/readme/divider_stream.svg`, `fe-app-tachyon/.env.example` and `tmp_msg.txt` are absent from the current integration tree. `Cargo.lock` and frontend `package-lock.json` are retained as canonical lockfiles.

## Exit criteria

1. No stale or unversioned partial mutation can overwrite a newer store revision.
2. Full replacement/import/restore paths use an explicit expected-revision contract.
3. JSON/UCI mirror and section-cache publication is serialized per `AppState`, performs no cache/file work under the Store read lock, and rejects stale replacement seeds.
4. Existing behavior and Full/Light parity are covered by regression tests on each exact child head.
5. Exact-head parent CI and package provenance checks pass; every child PR separately passes its own exact-head gates.
6. Same-device benchmarks demonstrate any claimed CPU/RAM/allocation improvement.
7. Tachyon Core and the live router remain unchanged until a separately approved qualification and deployment step.