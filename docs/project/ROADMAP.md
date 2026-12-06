# Tachyon Fork — Architecture Roadmap

Last updated: 2026-12-07

## Current baseline

- Repository: `Joka-kun/tachyon`; active fork branch: `product`.
- Current `product` HEAD: `6e7c795e7e52fa8cca82312b35a942412fdd5e37`.
- Previously CI-checked source baseline: `35b3516a573c467b9f9554e549c19669a16cba2c`; the current branch is 8 commits ahead, with one source-only formatting correction in `src/ubus_bridge.rs` and documentation updates.
- Remote branch inventory: `main`, `product`, and `qualification/product-upstream-config-plan-projection-20261206`; **0 open PRs**. The qualification ref has two unique commits and is 44 commits behind `product`; its config-plan projection and parity test are content-equivalent to the change integrated into `product` at `70a7edf`. Qualification run `47699377570` passed 4/4 jobs, and no active run depends on this ref. It is stale and safe to delete, but the current GitHub connection exposes no delete-ref operation; leave it untouched until a supported deletion path is available. Do not create a replacement branch.
- `main` remains the default branch and is retained because its history is separate from `product`.
- PR #286 is merged. PR #273 is closed unmerged, but its head commit `f083b28a8ab719e768c534476ba48633587626ba` remains in `product` history.
- The old qualification/stacked-PR queue is consolidated. Do not recreate it or delete `main`.

## Scope and invariants

- Preserve product behavior, Full/Light edition parity, feature-gated builds and upstream compatibility.
- Do not modify Tachyon Core, live router configuration, running services, the mini-PC or deployed packages.
- No release, installation, package promotion or deployment is authorized by this roadmap.
- Add no dependency without a demonstrated need and a portability review.
- Delete only files proven unused by source references, generators, build scripts, packaging, documentation, tests, CI and downstream consumers.
- Keep full Store snapshots for versioned mutations and any route-engine path that consumes the complete Store. Do not weaken transaction checks or replace required fields with empty defaults to reduce copying.

## P0 — Correctness and qualification

- [ ] Separate Google AI from ordinary Google Services in migration and wizard. `AI_PRESET_KEYS` currently includes `google_services`; the AI wizard preset sends it to the connection/proxy section; `apply_ai_lists_1_8` also inserts it into proxy-only conditions; and `DIRECT_BYPASS_PRESETS` omits it. The upstream `tachyon-lists` catalog marks `google_services` as DIRECT and keeps Gemini/Antigravity in `google_ai`. Remove automatic mixing, add a Google Services direct option/default, preserve explicit existing user choices, and add migration, wizard and compiled-route tests.
- [ ] Wire the existing `android_ads_block` list into the wizard's AdBlock policy. Its upstream source already includes Yandex ad domains (`yandex@ads`); reuse the current ruleset pipeline rather than adding an engine or another daemon.
- [ ] Audit the 97 upstream-only commits through `Dushnilin/tachyon` v2.0.1-rc.11. Prioritize routing, DNS, Entware, subscription and Core-contract correctness fixes; assess YAML persistence and protocol changes separately; defer WARP Auto and the independent `tachyon-stream` service until their complexity and router resource costs are justified.

- [x] Move country/flag detection into pure `geo.rs`; retain compatibility re-exports.
- [x] Move portable atomic primitives into `sync_primitives.rs`; retain the old public type path.
- [x] Add versioned Store writes and reject stale transaction candidates before validation and again under the publication write lock.
- [x] Reject unstamped (`base_revision == 0`) candidates on the ordinary transaction path.
- [x] Add an explicit replacement transaction API for imports, snapshots, LKG, history and reset operations; require the revision to be captured before loading or parsing the replacement.
- [x] Migrate UBUS import, LKG restore, snapshot restore/reset, diagnostics rollback and CoreManager rollback to explicit replacement semantics.
- [x] Propagate CoreManager transaction, apply/reload and stop failures instead of reporting success after ignored errors.
- [x] Migrate REST `/api/store`, `/api/wizard/apply` and `/api/restore` to capture and pass the expected revision.
- [x] Register replacement section seeds under the mirror gate as part of the successful transaction; serialize/persist from a compact committed-store projection after releasing the Store read guard.
- [x] Use `mirror_sync_projection` for JSON/UCI and section-cache publication; release the Store read guard before serialization, persistence and cache generation.
- [x] Add REST-level regression coverage for successful full replacement and a concurrent write during preparation; verify conflict response and unchanged JSON/UCI mirror on failure.
- [x] Capture the Store snapshot and JSON/UCI extension seed under one mirror gate for snapshot/profile/ticket import and UCI synchronization.
- [x] Keep UCI rollback baselines revision-bound; do not rebase a pre-UCI snapshot across an intervening Store commit.
- [x] Remove redundant mirror-seed return values and duplicate post-commit seed registration from REST, UBUS and Telegram callers.
- [x] Add a regression for a staged UCI JSON edit racing with profile-merge import; verify changed imported fields win while unrelated concurrent extension fields survive.
- [x] Serialize REST Store mutations and JSON/UCI publication with the UCI gate; hold it across profile/snapshot/reset replacement capture-to-commit; test that a competing UCI writer waits.
- [ ] Audit every remaining transaction caller and every state-aware JSON/UCI publication path for stale snapshots or side effects before commit.
- [x] Heap-box the AI Doctor v4 async analysis future at its entry points so the large future does not overflow the 512 KiB test stack.
- [x] Fix the Clippy notification fixture to use struct-update initialization rather than field reassignment.
- [x] Fix the WARP compact-snapshot failure hint to use `raw_target`, not the removed Store settings field.
- [ ] Re-run exact-head qualification after the `product` rustfmt correction. Workflow [47702856137](https://github.com/Joka-kun/tachyon/actions/runs/47702856137) checked out `35b3516a`: ShellCheck/packager and frontend/locale passed; Rust stopped at `cargo fmt --all --check` (`src/ubus_bridge.rs:16733`), so Clippy, tests, portability checks and ARM package build were skipped; the separate ARM64 job was skipped. The offending signature is now rustfmt-correct on current `product`, but the corrected HEAD has not yet received a full run.
- [x] Consolidate the Store/Runtime integration into `product`; preserve the closed PR #273 head in branch history and remove the obsolete open-PR stack.

## P1 — Reduce copying and simplify hot paths

- [x] Introduce compact diagnostics and route-matching projections for consumers whose complete input requirements are proven.
- [x] Introduce compact Telegram `DeviceViewEntry` and detail-only indexes; perform discovery, merge and sorting after lock release.
- [x] Replace device-list index callbacks with stable IP identity and fail closed when the selected device disappears.
- [x] Keep mutation candidates as versioned full-Store snapshots; do not weaken transaction checks to optimize read-only paths.
- [x] Avoid cloning the full UCI candidate a second time after precomputing the small active-selector delta.
- [x] Restrict UCI no-op comparison to importer-mutated Store fields; exclude `device_registry` serialization and regression-test both unchanged and changed config fields.
- [x] Narrow Telegram DNS, notification, fuzzer-apply, bot-settings, quick-toggle and proxy-menu read snapshots.
- [x] Remove the redundant post-commit full Store clone from Telegram settings updates.
- [x] Use `network_stack_projection` for firewall quick-toggle application instead of a full Store clone.
- [x] Avoid nested Store/runtime read-lock acquisition in Telegram settings and proxy menus.
- [x] Retain the full Store in Telegram route-trace reconciliation after confirming that the Core route-check consumer needs fields outside the route-matching projection.
- [x] Replace the full WARP registration Store clone with a compact transport snapshot; preserve service-mixed and section-proxy fallback order.
- [x] Build the Smart Detect probe plan once per tick and reuse the outbound-name set; resolve live leaf outbounds with one `/proxies` request per cycle.
- [x] Move LKG file persistence off Tokio workers while preserving revision-stable promotion semantics.
- [x] Use Tokio filesystem reads for Telegram snapshot downloads.
- [ ] Continue auditing remaining full-Store clones in API, UBUS, diagnostics and Telegram paths; distinguish required mutation candidates, full-config exports and read-only projections. Subscription CLI selector and service-health reads now use compact projections.
- [x] Replace full-Store subscription-selector and service-health CLI snapshots with field-level projections; cover resolver parity and full-vs-projected service-health target parity.
- [ ] Measure lock wait/hold time before adopting borrow-based serialization or extending lock scopes.
- [ ] Benchmark CPU, peak RSS and allocation counts on the same target hardware and configuration before claiming speedups.

## P2 — Repository hygiene and branch consolidation

- [x] Re-audit the exact integrated product tree: 647 tracked files / 28,808,977 bytes; 42 Rust, 373 TypeScript/TSX and 82 JavaScript files.
- [x] Check duplicate blobs, temporary/backup names and tracked build-output directories; no safe file deletion candidate was identified.
- [x] Integrate the config-plan `startup_projection` and full/projected output parity tests into `product` (`70a7edf`). Qualification run `47699377570` passed 4/4. The remaining qualification ref is stale and has no active run dependency; it is safe to delete, but deletion is unavailable through the current GitHub connection. Do not create another staging ref.
- [x] Verify PR #286 merged and PR #273's head is preserved in `product` history despite being closed unmerged.
- [ ] Remove a file only after proving it is not referenced by source, generators, scripts, packaging, CI, docs, tests or downstream consumers.

## Exit criteria

1. No stale or unversioned partial mutation can overwrite a newer Store revision.
2. Full replacement/import/restore paths use an explicit expected-revision contract.
3. JSON/UCI mirror and section-cache publication cannot be performed from an older detached Store snapshot.
4. Existing behavior and Full/Light parity are covered by regression tests.
5. Exact-head CI and qualified package provenance checks pass on the final integrated source tree.
6. Same-device benchmarks demonstrate any claimed CPU/RAM/allocation improvement.
7. Tachyon Core and the live router remain unchanged until a separately approved qualification and deployment step.
