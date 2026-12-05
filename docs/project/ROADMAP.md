# Tachyon Fork — Architecture Roadmap

Last updated: 2026-12-05

## Scope and invariants

- Repository: `Joka-kun/tachyon`.
- Working integration: PR #119, branch `qualification/product-upstream-architecture-stack-20261204`.
- Parallel mirror-publication work: Draft PR #168, branch `fix/mirror-sync-order-lock-20261205`; not merged or qualified.
- Documentation synchronization: Draft PR #184, branch `docs/mirror-sync-roadmap-20261205`; exact-head doc checks pending.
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
- [x] Publish restored JSON/UCI sections only after a successful transaction; serialize publication through a per-`AppState` mirror gate and capture the latest owned Store snapshot under a short read guard.
- [x] Move JSON/UCI map and section-cache generation outside Store read-lock scopes; the current implementation uses one owned `RouterStoreData` snapshot per serialized publication (Draft PR #168).
- [ ] Replace the temporary full-store mirror snapshot with a narrow `SectionCacheSnapshot`. First-pass cache inputs are `settings`, `sections`, `outbound_sources`, `outbound_groups` and `balancers`; build the broader JSON/UCI map separately, then publish map/cache after releasing the Store read guard. Confirm all transitive feature-gated inputs and parity tests before implementation.
- [ ] Add REST-level regression coverage for successful full replacement and a concurrent write during preparation; verify conflict response and unchanged JSON/UCI mirror on failure.
- [x] Audit the Rust source tree for direct JSON/UCI and section-cache publication paths; migrate REST, UBUS, CoreManager, startup/reload and Telegram Bot state-aware paths to the per-AppState helpers. Low-level pure sync functions remain for local fixtures/tests.
- [x] Heap-box the AI Doctor v4 async analysis future at its entry points so the large future does not overflow the 512 KiB test stack.
- [ ] Re-run the full Full/Light test suites with `RUST_MIN_STACK=524288` and confirm the AI Doctor tool-loop regression passes.
- [x] Add a mirror-publication concurrency regression test: Store writes proceed while a publisher retains the mirror gate, and the next publisher waits then captures the latest state (test execution pending).
- [ ] Run exact-head CI after the latest code and documentation commits: formatting, Clippy, Full/Light tests, service-probe, pure-Rust musl, MIPS32, cross-target and qualified package provenance.
- [ ] Reconcile the stacked PR base with the current architecture parent before considering promotion.

## P1 — Reduce copying and simplify hot paths

- [x] Introduce compact diagnostics and route-explain projections instead of cloning full `RouterStoreData` / `LiveTelemetry` for read-only views.
- [x] Introduce compact Telegram `DeviceViewEntry` and detail-only indexes; perform discovery, merge and sorting after lock release.
- [x] Replace device-list index callbacks with stable IP identity and fail closed when the selected device disappears.
- [x] Keep mutation candidates as versioned full-store snapshots; do not weaken transaction checks to optimize read-only paths.
- [ ] Replace the temporary full-store mirror clone with a narrow `SectionCacheSnapshot`; retain full clones only for transaction candidates and operations that genuinely require an owned mutation snapshot.
- [ ] Measure mirror snapshot copy cost and lock wait/hold time on the same target hardware before claiming a runtime improvement.
- [ ] Benchmark CPU, peak RSS and allocation counts on the same target hardware and configuration before claiming speedups.

## P2 — Repository hygiene

- [ ] Recheck generated artifacts, duplicated resources and obsolete compatibility code against build/package manifests.
- [ ] Remove a file only after proving it is not referenced by source, scripts, packaging, CI, docs, tests or downstream consumers.
- [x] Audited 637 tracked paths for obvious temporary/backup/build/cache/binary artifacts; no safe deletion candidate was identified. `Cargo.lock` and the frontend `package-lock.json` are retained as canonical lockfiles.

## Exit criteria

1. No stale or unversioned partial mutation can overwrite a newer store revision.
2. Full replacement/import/restore paths use an explicit expected-revision contract.
3. JSON/UCI mirror and section-cache publication is serialized per `AppState`, re-reads the latest state after taking the mirror gate, and performs no cache/file work under the Store read lock.
4. Existing behavior and Full/Light parity are covered by regression tests.
5. Exact-head CI and package provenance checks pass on the final integrated tree.
6. Same-device benchmarks demonstrate any claimed CPU/RAM/allocation improvement.
7. Tachyon Core and the live router remain unchanged until a separately approved qualification and deployment step.