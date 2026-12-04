# Tachyon Fork — Roadmap

Last updated: 2026-12-05

## Goal

Maintain a small, reliable Tachyon 2.0 fork that preserves upstream behavior, keeps Tachyon Core unchanged, reduces avoidable state copying and lock contention, and keeps platform-specific integration behind explicit boundaries.

## Non-negotiable constraints

- Work only in `Joka-kun/tachyon`; never push fork changes to `Dushnilin/tachyon`.
- Do not modify, replace, rebuild, or redistribute Tachyon Core.
- Do not deploy to the working router, install packages, restart services, or change production configuration.
- Keep source changes on isolated qualification branches and Draft PRs until exact-head gates pass.
- Preserve API/schema contracts, user-facing behavior, Full/Light feature behavior, and supported architectures.
- Keep transactional full-state copies where they protect candidate validation and commit semantics.
- Remove files only after checking source references, scripts, build/package inputs, generated assets, tests, fixtures, and upstream ownership.
- Do not claim performance gains from code shape alone; measure latency, CPU, RSS, and lock wait/hold time on the same device.
- Prefer the standard library, existing dependencies, Cargo, OpenWrt and procd mechanisms; add no dependency without a measured need.

## Current integration graph

- Fork: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- PR #105 → #125 → #119 is the current architecture/snapshot stack.
- PR #119 head at this baseline: `8f6c6e22f408745c3ffd23ccc5820f031f6d0590`.
- The parent now uses a versioned `StoreDataLock`; transaction candidates carry their base revision and are rejected if stale before or after validation. External replacement paths use explicit revision-guarded commits.
- PR #143 is a separate child of #119 for Telegram device list/detail projections; qualify it on its own exact head.
- PR #99 and #138 form an older telemetry/device branch chain. Reconcile unique changes parent-first; do not merge their stale base assumptions blindly.
- PR #144 is a CLI lazy-snapshot/documentation child of a different parent stack (#140). Port only after reviewing the actual merge base and duplicate snapshot work.
- This branch adds a compact flow-offload settings projection on top of #119. It does not merge or rewrite sibling branches.

## Current work session

### Implemented on the flow-offload qualification branch

- Capture only the eight settings consumed by the fw4 flow-offload guard instead of cloning all of `RouterStoreData`.
- Preserve the existing `sync_fw4_flow_offload_guard(&RouterStoreData)` and compiler entry points as compatibility wrappers.
- Add a value-based IPv6 resolver so the projection preserves existing `auto`, `off`, `dual_stack`, and `tunnel_over_v4` semantics without cloning `GlobalSettings`.
- Release the store read guard before WAN probing, filesystem access, and nftables I/O.
- Add parity coverage for the projected fields, effective IPv6 state, and generated guard output.
- Add this roadmap and a source-derived architecture map as the canonical project documentation for this stack.

### Verification status

- Exact-head CI for this child branch is required; parent or sibling CI does not qualify it.
- Required gates: Full/Light formatting, Clippy and tests; service-probe prerequisites; Pure-Rust dependency audit; MIPS32 atomic boundary; musl cross-compilation; ARMv6/ARMv7/ARM64 package qualification; artifact provenance.
- Keep the PR Draft until all required checks pass.
- No numerical speedup is claimed until matched-device benchmarks are recorded.

## Prioritized roadmap

### P0 — Qualify the current snapshot stack

- [ ] Verify PR #119 and PR #143 on their exact current heads; investigate cancelled or superseded CI runs rather than treating them as green.
- [ ] Qualify the flow-offload projection on its own exact head in Full and Light configurations.
- [ ] Review combined diffs for behavior changes, lock-order changes, and duplicate implementations before stacking more work.

### P1 — Reduce avoidable state copying

- [ ] Audit remaining read-only paths in `diagnostics.rs`, `ubus_bridge.rs`, `tg_bot`, and `api.rs`; use narrow projections only where consumed fields are proven.
- [ ] Keep full candidate copies in transaction/commit flows unless an equivalent conflict-safe mutation model is demonstrated.
- [ ] Review CLI lazy-store work from PR #144 against the current #119 stack before porting it.
- [ ] Compare snapshot builders for common ownership and field semantics; consolidate only genuinely shared projections.

### P1 — Measure actual performance

- [ ] Benchmark command latency and lock wait/hold time with small and large store fixtures.
- [ ] Record same-device RSS and CPU under identical workload, firmware, architecture, build flags and warm-up.
- [ ] Report median and p95 with sample count; do not infer speedup from fewer lines or clones alone.

### P2 — Architecture simplification

- [ ] Continue extracting stable protocol/domain boundaries from large compatibility modules only when dependencies become clearer.
- [ ] Review `ubus_bridge.rs`, `store.rs`, `config_gen.rs`, and `snapshots.rs` by responsibility and call graph, not by line count.
- [ ] Keep Full/Light feature predicates explicit and preserve the portable atomic boundary for MIPS32.

### P2 — Repository cleanup

- [x] Audit cleanup PRs #80 and #82: the tracked `.lmo` is a generated LuCI dictionary with PO sources retained; `divider_stream.svg` has no current README reference; `fe-app-tachyon/.env.example` has no in-repository SFTP consumer and contains a machine-specific LAN host/root user. Keep these deletions isolated in their existing cleanup stack.
- [ ] Review cleanup PRs #80 and #82 exact-head CI before accepting deletions.
- [x] Audit PR #83's `tmp_msg.txt`: it is a temporary explanatory note, not a build/package input or runtime source. Keep its deletion isolated in the existing cleanup PR.
- [ ] Verify PR #83 exact-head CI before accepting deletion.
- [ ] Preserve translations, PO/POT sources, package inputs, generated UI assets, fixtures and platform adapters unless the complete build/reference audit proves them obsolete.
- [ ] Maintain one canonical root roadmap and one canonical architecture map; do not create duplicate planning files.

## Session log

| Date | Change | Evidence / status |
|---|---|---|
| 2026-12-05 | Added a compact fw4 flow-offload settings projection and value-based IPv6 resolution; added projection parity tests and updated project documentation. | Qualification child of PR #119; exact-head CI pending; no merge or deployment. |
| 2026-12-05 | Audited cleanup candidates: generated LuCI `.lmo`, unused README divider SVG, unreferenced machine-specific SFTP example, and temporary root note. | Deletions remain isolated in PRs #80, #82 and #83 pending exact-head qualification. |

## Definition of done

- Exact-head Full/Light tests, Clippy, formatting, portability, package and provenance gates pass.
- No user-visible behavior, API/schema, router or platform compatibility regresses.
- Measured performance is improved or neutral within stated variance; no unsupported claims.
- Each new abstraction has a clear responsibility and removes more complexity than it adds.
- The roadmap and architecture map describe the actual branch contents and integration state.
