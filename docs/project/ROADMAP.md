# Tachyon Fork — Architecture Roadmap

Last updated: 2026-12-06

## Current baseline

- Repository: `Joka-kun/tachyon`; active fork branch: `product`.
- Source baseline audited in this pass: `d3a3ea534b4b888193130dfb20a298cbb536e6ce`.
- Remote branch inventory: `main` and `product` only; 0 open PRs.
- `main` remains the default branch and is retained.
- PR #286 is merged. PR #273 is closed unmerged, but its head commit `f083b28a8ab719e768c534476ba48633587626ba` is preserved as an ancestor of `product` (327 ahead, 0 behind).
- The old qualification/stacked-PR queue is consolidated. Do not recreate it or delete `main`.

## Scope and invariants

- Preserve product behavior, Full/Light edition parity, feature-gated builds and upstream compatibility.
- Do not modify Tachyon Core, live router configuration, running services, the mini-PC or deployed packages.
- No release, installation, package promotion or deployment is authorized by this roadmap.
- Add no dependency without a demonstrated need and a portability review.
- Delete only files proven unused by source references, generators, build scripts, packaging, documentation, tests, CI and downstream consumers.
- Keep full Store snapshots for versioned mutations and any route-engine path that consumes the complete Store. Do not weaken transaction checks or replace required fields with empty defaults to reduce copying.

## P0 — Correctness and qualification

- [x] Move country/flag detection into pure `geo.rs`; retain compatibility re-exports.
- [x] Move portable atomic primitives into `sync_primitives.rs`; retain the old public type path.
- [x] Add versioned Store writes and reject stale transaction candidates before validation and again under the publication write lock.
- [x] Reject unstamped (`base_revision == 0`) candidates on the ordinary transaction path.
- [x] Add an explicit replacement transaction API for imports, snapshots, LKG, history and reset operations; require the revision to be captured before loading or parsing the replacement.
- [x] Migrate UBUS import, LKG restore, snapshot restore/reset, diagnostics rollback and CoreManager rollback to explicit replacement semantics.
- [x] Migrate REST `/api/store`, `/api/wizard/apply` and `/api/restore` to capture and pass the expected revision.
- [x] Register replacement section seeds under the mirror gate as part of the successful transaction; serialize/persist from a compact committed-store projection after releasing the Store read guard.
- [x] Use `mirror_sync_projection` for JSON/UCI and section-cache publication; release the Store read guard before serialization, persistence and cache generation.
- [ ] Add REST-level regression coverage for successful full replacement and a concurrent write during preparation; verify conflict response and unchanged JSON/UCI mirror on failure.
- [x] Capture the Store snapshot and JSON/UCI extension seed under one mirror gate for snapshot/profile/ticket import and UCI synchronization.
- [x] Keep UCI rollback baselines revision-bound; do not rebase a pre-UCI snapshot across an intervening Store commit.
- [x] Remove redundant mirror-seed return values and duplicate post-commit seed registration from REST, UBUS and Telegram callers.
- [ ] Add a regression for a staged UCI JSON edit racing with profile-merge import; verify changed imported fields win while unrelated concurrent extension fields survive.
- [ ] Audit every remaining transaction caller and every state-aware JSON/UCI publication path for stale snapshots or side effects before commit.
- [x] Heap-box the AI Doctor v4 async analysis future at its entry points so the large future does not overflow the 512 KiB test stack.
- [ ] Re-run the full Full/Light test suites with `RUST_MIN_STACK=524288` and confirm the AI Doctor tool-loop regression passes.
- [ ] Run exact-head CI after the latest code and documentation commits: formatting, Clippy, Full/Light tests, service-probe, pure-Rust musl, MIPS32, cross-target and qualified package provenance.
- [x] Consolidate the Store/Runtime integration into `product`; preserve the closed PR #273 head in branch history and remove the obsolete open-PR stack.

## P1 — Reduce copying and simplify hot paths

- [x] Introduce compact diagnostics and route-matching projections for consumers whose complete input requirements are proven.
- [x] Introduce compact Telegram `DeviceViewEntry` and detail-only indexes; perform discovery, merge and sorting after lock release.
- [x] Replace device-list index callbacks with stable IP identity and fail closed when the selected device disappears.
- [x] Keep mutation candidates as versioned full-Store snapshots; do not weaken transaction checks to optimize read-only paths.
- [x] Avoid cloning the full UCI candidate a second time after precomputing the small active-selector delta.
- [x] Narrow Telegram DNS, notification, fuzzer-apply, bot-settings, quick-toggle and proxy-menu read snapshots.
- [x] Remove the redundant post-commit full Store clone from Telegram settings updates.
- [x] Use `network_stack_projection` for firewall quick-toggle application instead of a full Store clone.
- [x] Avoid nested Store/runtime read-lock acquisition in Telegram settings and proxy menus.
- [x] Retain the full Store in Telegram route-trace reconciliation after confirming that the Core route-check consumer needs fields outside the route-matching projection.
- [ ] Continue auditing remaining full-Store clones in API, UBUS, diagnostics, subscription and Telegram paths; distinguish required mutation candidates, full-config exports and read-only projections.
- [ ] Measure lock wait/hold time before adopting borrow-based serialization or extending lock scopes.
- [ ] Benchmark CPU, peak RSS and allocation counts on the same target hardware and configuration before claiming speedups.

## P2 — Repository hygiene and branch consolidation

- [x] Re-audit the exact integrated product tree: 647 tracked files / 28,761,454 bytes; 42 Rust, 373 TypeScript/TSX and 82 JavaScript files.
- [x] Check duplicate blobs, temporary/backup names and tracked build-output directories; no safe file deletion candidate was identified.
- [x] Reduce remote branch inventory to `main` and `product`; verify 0 open PRs.
- [x] Verify PR #286 merged and PR #273's head is preserved in `product` history despite being closed unmerged.
- [ ] Remove a file only after proving it is not referenced by source, generators, scripts, packaging, CI, docs, tests or downstream consumers.

## Exit criteria

1. No stale or unversioned partial mutation can overwrite a newer Store revision.
2. Full replacement/import/restore paths use an explicit expected-revision contract.
3. JSON/UCI mirror and section-cache publication cannot be performed from an older detached Store snapshot.
4. Existing behavior and Full/Light parity are covered by regression tests.
5. Exact-head CI and package provenance checks pass on the final integrated tree.
6. Same-device benchmarks demonstrate any claimed CPU/RAM/allocation improvement.
7. Tachyon Core and the live router remain unchanged until a separately approved qualification and deployment step.
