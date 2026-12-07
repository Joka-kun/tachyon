# Tachyon Fork — Architecture Roadmap

Last updated: 2026-12-07

## Current baseline

- Repository: `Joka-kun/tachyon`; active fork branch: `product`.
- Verified source/generated baseline: code head `8bdeaf9f3903d912c9e51220524c0271c1f8464e`; generated frontend assets last synchronized at `812088f0253497c7ca96c4b6b280b441ccc2cffa`.
- Remote branch inventory: `main`, `product`, and `qualification/product-upstream-config-plan-projection-20261206`; **0 open PRs**. By Git ancestry, `product` is 928 commits ahead and 100 behind upstream `main`; the qualification ref is 82 commits behind `product` and 2 ahead. Its startup-projection and parity changes are already present in `product`. Keep this single existing qualification ref: `.github/workflows/ci.yml` runs `product_arm64` only for qualification refs. Do not delete it until ARM64 qualification is moved to `product`, and do not create another staging branch.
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

- [x] Separate Google AI from ordinary Google Services in migration and wizard. `AI_PRESET_KEYS` now contains only `ai_all` and `google_ai`; Google Services is exposed as a direct-bypass choice and included in direct quick presets. The legacy migration still fills `qwen`/`kimi` but no longer infers `google_services`; explicit existing selections are preserved. Regression tests cover combined/split AI conditions and explicit route preservation.
- [x] Wire the existing `android_ads_block` list into the wizard's AdBlock policy. It reuses the existing ruleset pipeline alongside HaGeZi Pro and telemetry/privacy lists; no new engine, daemon or dependency was added.
- [x] Reduce Google direct-route exclusions from 58 to the exact 21-domain intersection of current `google_ai.lst` and `google_services.lst` under Core `domain_suffix` matching; 37 non-overlapping entries were removed.
- [x] Respect `community_subnets` for Telegram in Core config generation and Selective TProxy. Explicit `rule_set_with_subnets` entries still emit required Telegram DC CIDRs.
- [ ] Deep-audit the 100 upstream commits missing from `product` by ancestry through `Dushnilin/tachyon` v2.0.1-rc.12 (`main` `a00ca8c6`). Commit-message screening is complete; code review remains open. Ported the multi-tag JSON-inbound isolation/DNS/routing fix and HTTP/Mixed TLS/CIDR UI fixes. The product already has early isolation-rule ordering, isolated-inbound remote DNS, private-CIDR guards and equivalent LAN-IP parsing. Defer TDLT, YAML overlay/migration, per-device QoS, `tachyon-stream`, WARP Auto and remote-subnet synchronization until compatibility and router resource costs justify them.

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
- [x] Reserve built-in `direct` and `block` outbound tags so subscription nodes cannot shadow system routes; relay `detour` references are rewritten when collisions are renamed.
- [x] Add a regression for a staged UCI JSON edit racing with profile-merge import; verify changed imported fields win while unrelated concurrent extension fields survive.
- [x] Serialize REST Store mutations and JSON/UCI publication with the UCI gate; hold it across profile/snapshot/reset replacement capture-to-commit; test that a competing UCI writer waits.
- [x] Route Telegram settings, menus and quick toggles through one commit-and-publish helper under the UCI gate; protect CoreManager auto-rollback replacement commit and mirror publication with the same gate (`d566fc47`).
- [x] Flatten JSON inbound arrays and apply every emitted tag to LAN isolation, DNS routing and routing-mode rules; add regression coverage for bypass ordering (`87b6cb96`).
- [x] Fix HTTP/Mixed TLS UI behavior, CIDR host normalization and null-safe server-section scans (`87b6cb96`).
- [ ] Finish auditing remaining transaction callers and state-aware JSON/UCI publication paths. Telegram and auto-rollback paths are now serialized; review remaining UBUS, fleet and startup paths for stale snapshots or side effects before commit.
- [x] Heap-box the AI Doctor v4 async analysis future at its entry points; the tool-calling regression now runs on the production current-thread runtime with the exact 512 KiB stack.
- [x] Fix the Clippy notification fixture to use struct-update initialization rather than field reassignment.
- [x] Fix the WARP compact-snapshot failure hint to use `raw_target`, not the removed Store settings field.
- [ ] Exact product CI [run 47774704263](https://github.com/Joka-kun/tachyon/actions/runs/47774704263) for code head `8bdeaf9f`: ShellCheck/Packager passed; Frontend/locale is still running. Rust formatting, Clippy, unit tests, Pure-Rust/musl audits, MIPS32 atomics and ARMv6/ARMv7 packaging have not yet been verified on this head. ARM64 packaging is qualification-ref-only and did not run on `product`; do not claim full package qualification yet.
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
- [x] Replace the Telegram route-trace full Store clone with `core_config_projection()`; regression coverage verifies engine route-source metadata is preserved.
- [x] Replace the full WARP registration Store clone with a compact transport snapshot; preserve service-mixed and section-proxy fallback order.
- [x] Build the Smart Detect probe plan once per tick and reuse the outbound-name set; resolve live leaf outbounds with one `/proxies` request per cycle.
- [x] Move LKG file persistence off Tokio workers while preserving revision-stable promotion semantics.
- [x] Use Tokio filesystem reads for Telegram snapshot downloads.
- [x] Complete the remaining full-Store clone audit across API, UBUS, diagnostics and Telegram. API full snapshots are versioned mutation candidates; diagnostics retains config-change rollback snapshots; UBUS keeps full Store for UCI mutation candidates and explicit full-config export, while background mirror sync uses `mirror_sync_projection`; Telegram route trace now uses `core_config_projection()` and LKG promotion serializes the full config. No further safe read-only full-Store clone removal is currently established; keep transaction checks intact.
- [x] Replace full-Store subscription-selector and service-health CLI snapshots with field-level projections; cover resolver parity and full-vs-projected service-health target parity.
- [ ] Measure lock wait/hold time before adopting borrow-based serialization or extending lock scopes.
- [ ] Benchmark CPU, peak RSS and allocation counts on the same target hardware and configuration before claiming speedups.

## P2 — Repository hygiene and branch consolidation

- [x] Re-audit the exact integrated product tree: 647 tracked files / 28,846,877 bytes; 42 Rust, 373 TypeScript/TSX and 82 JavaScript files.
- [x] Check duplicate blobs, temporary/backup names and tracked build-output directories; no safe file deletion candidate was identified.
- [x] Integrate the config-plan `startup_projection` and full/projected output parity tests into `product` (`70a7edf`). Current `product` retains endpoint projection and full/projected parity tests, extended with config-validation projection parity. The qualification ref's two unique code changes are already present in `product`; keep it only for the qualification-only ARM64 package workflow. It is 82 commits behind and 2 ahead; do not delete until that workflow is moved to `product`.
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
