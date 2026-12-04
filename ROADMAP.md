# Tachyon Fork — Roadmap

Last updated: 2026-12-05

## Mission

Keep the Tachyon 2.0 fork small, reliable, easy to update and inexpensive to maintain. Preserve essential behavior while removing avoidable copies, duplicate implementations, unnecessary dependencies and unneeded operational layers.

## Guardrails

- Work only in `Joka-kun/tachyon`; do not push fork changes to `Dushnilin/tachyon`.
- Do not modify or rebuild Tachyon Core as part of this project.
- Do not install, deploy, restart services, or change the working router.
- Keep source changes on isolated qualification branches and Draft PRs until exact-head checks pass.
- Preserve Full/Light behavior, API/schema compatibility, platform support, and upstream syncability.
- Delete files only after reference, build, package, generated-asset, test, and upstream-ownership checks prove they are unused.
- Prefer existing standard-library, Rust, OpenWrt and upstream mechanisms; add dependencies only for a demonstrated need.
- Do not claim performance gains without matched-device latency, CPU, RSS, and lock measurements.

## Current baseline

- Repository: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- Active architecture parent: PR #119, branch `qualification/product-upstream-architecture-stack-20261204`.
- Parent head at this update: `377f8a4788bb55539ed3a11f8f6db636f67d828c`.
- Parent exact-head CI: run `47447294930` on `377f8a4788bb55539ed3a11f8f6db636f67d828c` is `in_progress`. Frontend/Locale and ShellCheck/Packager have passed on the current run; Rust/Clippy, tests, portability and package qualification must complete on this exact SHA. Superseded runs do not qualify the current parent.
- Rust 2024 single-binary application; default Full feature set and a Light feature set.
- Nine direct Cargo dependencies: anyhow, base64, num-bigint, rand, serde, serde_json, sha2, tokio, x25519-dalek.
- `AppState` separates persistent `RouterStoreData` and volatile `LiveTelemetry` behind async read/write locks.
- Source-size baseline on this parent head: `src/ubus_bridge.rs` 24,020 lines; `src/store.rs` 16,671 lines; `src/snapshots.rs` 2,771 lines.
- The parent branch does not contain the root `ROADMAP.md` or `docs/development/architecture.md`; these remain the single canonical engineering documentation locations.


## Current optimization stack

### Parent: PR #119

- Integrated architecture qualification for geo and portable synchronization boundaries, with subsequent snapshot and Telegram projection work.
- Current exact head and CI status are listed above. Parent CI must pass before downstream changes can be considered merge-ready.

### CLI store snapshot candidate: PR #159

- PR: [#159 — perf: skip unused Store clones in component CLI dispatch](https://github.com/Joka-kun/tachyon/pull/159).
- Branch: `qualification/product-upstream-cli-lazy-store-snapshot-r3-20261205`; candidate head: `d5adc0bac539fa315b88fcd0e6c4308d93b294ca`; recorded base SHA: `a510d77fba5be274433b974b8501e58dc6206dcc`.
- Status: open / Draft; its base is behind the current parent and must be reconciled onto `377f8a4788bb55539ed3a11f8f6db636f67d828c` after PR #119 qualifies.
- Independent component commands are dispatched before cloning `RouterStoreData`; detached snapshots remain only for the four store-dependent methods `subscription_update`, `subscription_update_async`, `subscription_update_if_due` and `service_health_check`.
- `component_action` uses `AppState` directly and does not need the dispatcher's snapshot.
- Includes a classification test for synchronous/async aliases, status, service controls and leak-check commands.
- PR #147 was closed without merge; #159 is the parent-first replay. Do not revive #147 or create another duplicate.
- Previous exact-head CI run: 47444542034 failed on the recorded candidate; rerun after rebasing.


### PR #148 — fw4 flow-offload projection

- PR: [#148 — perf: avoid full-store clone for fw4 flow-offload quick fix](https://github.com/Joka-kun/tachyon/pull/148).
- Branch: `qualification/product-upstream-flow-offload-projection-20261205`; candidate head: `e2ffa0d5b740ea57551014c2b9047580a64ff04e`; recorded base SHA: `8f6c6e22f408745c3ffd23ccc5820f031f6d0590`.
- Status: open / Draft; its base is behind the current parent and must be reconciled onto `377f8a4788bb55539ed3a11f8f6db636f67d828c` after PR #119 qualifies.
- Adds `FlowOffloadGuardSnapshot`, a purpose-built eight-field projection for the diagnostic quick fix.
- Keeps compatibility wrappers for existing store-based entry points and releases the Store read guard before WAN probing, filesystem writes and nftables commands.
- Includes projection-field, IPv6-resolution and generated-output parity tests.
- Previous candidate CI run: 47444299713 failed; requalify after rebasing.


### PR #160 — snapshot metadata fast path

- PR: [#160 — perf(snapshots): read listing metadata without loading profile payloads](https://github.com/Joka-kun/tachyon/pull/160).
- Branch: `qualification/product-upstream-snapshot-metadata-fast-path-20261205`; candidate head: `5c348644e4da8faa54e343161e87d5179e6c56fa`; recorded base SHA: `634fa3c7758cd669d48a0c907678a667df9d4013`.
- Status: open / Draft; its base is behind the current parent and must be reconciled onto `377f8a4788bb55539ed3a11f8f6db636f67d828c` after PR #119 qualifies.
- Uses a metadata-only Serde header with `IgnoredAny` to skip large `store_data` and `config_sections` payloads during snapshot listing and pruning.
- Retains the full compatibility parser for wrapped, legacy and incomplete profiles; snapshot format and API response shape remain unchanged.
- Previous candidate CI run: 47444716582 failed; requalify after rebasing.


### PR #161 — scoped panel-auth compare-and-save

- PR: [#161 — fix(api): guard panel-auth edits with a scoped snapshot](https://github.com/Joka-kun/tachyon/pull/161).
- Branch: `qualification/product-upstream-panel-auth-cas-parent119-20261205`; candidate head: `65f9f707e1f0b1b783f583b6271fc984bf049c0e`; recorded base SHA: `c967830b2b6be84a7757d49d02b0a58768f1abaf`.
- Status: open / Draft; its base is behind the current parent and must be reconciled onto `377f8a4788bb55539ed3a11f8f6db636f67d828c` after PR #119 qualifies.
- Captures the five auth fields once for password verification and compare-and-apply; rejects concurrent auth edits with HTTP 409.
- Persists under the Store write guard and rolls back only auth fields if persistence fails; no-op updates avoid a write.
- Previous candidate CI run: 47444680015 failed; requalify after rebasing.



## Work completed

- Created this canonical root `ROADMAP.md` and `docs/development/architecture.md` from the actual source tree.
- Recorded the current parent SHA, CI runs, source-size baseline, and active optimization candidates #147 and #148.
- Reviewed cleanup proposals #80, #82 and #83. They are closed without merge; the current parent tree contains none of the proposed paths (`tachyon.ru.lmo`, `divider_stream.svg`, `fe-app-tachyon/.env.example`, `tmp_msg.txt`), while the LuCI `.po` and `.pot` sources remain. No additional deletion is needed in this documentation branch.
- No Rust source, manifest, lockfile, router configuration, Core code, install or deployment was changed by this documentation branch.

## Prioritized next steps

### P0 — Stabilize the integration parent

- [ ] Complete exact-head CI for PR #119 on `377f8a4788bb55539ed3a11f8f6db636f67d828c` (current run: #47447294930 — in_progress).
- [ ] Fix any failure on the current exact parent head; do not rely on runs for superseded commits.
- [ ] After the parent passes, rebase PRs #159, #148, #160 and #161 onto that same qualified head; keep each Draft until its own exact-head checks pass.
- [ ] Reconcile documentation PR #150 with the current parent before merge.

### P1 — Qualify the CLI snapshot optimization

- [ ] Rebase PR #159 onto the latest passing PR #119 head.
- [ ] Confirm the no-snapshot path returns before any full `RouterStoreData` clone.
- [ ] Verify all current component method aliases are covered by the classification test.
- [ ] Run Full and Light formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit, MIPS32 atomic boundary, musl cross-compilation, ARMv6/ARMv7 package qualification and artifact provenance.

### P1 — Measure the remaining snapshot cost

- [ ] Benchmark CLI command latency, CPU, RSS and state-lock wait/hold time on the same target hardware and state size.
- [ ] For the four remaining store-dependent commands, evaluate a small projection instead of a full store clone. Subscription target resolution uses sections, outbound sources, outbound groups and balancers; service health checks use sections, outbound sources, conditions and proxy mode.
- [ ] Do not introduce a generic projection framework unless several independent consumers genuinely share the same data contract.
- [ ] Audit the later full `LiveTelemetry` clone in route/state commands after the store path is measured.

### P2 — Architecture and cleanup

- [ ] Reconcile PR #93 (UBUS CLI handler extraction) against the current parent before considering it; do not merge its stale base blindly.
- [ ] Reconcile PR #95 (proxy URI parser extraction) parent-first and keep only one canonical parser.
- [x] Verify cleanup paths proposed by #80/#82/#83 are absent from the current parent tree; PO/POT translation sources remain. Those PRs are closed without merge.
- [ ] Preserve translations, generated frontend/LuCI assets, screenshots, package inputs, tests, fixtures and platform adapters unless the complete reference/build audit proves them obsolete.
- [ ] Split `ubus_bridge.rs`, `store.rs` or `snapshots.rs` only along real ownership and update boundaries, not merely to reduce line count.


## Session log

| Date | Work | Status |
|---|---|---|
| 2026-12-05 | Audited the active Tachyon architecture stack; identified unnecessary full-store copying in component CLI dispatch; reviewed duplicate candidate PRs and selected #147 as canonical; created the persistent roadmap and architecture map. | Documentation PR only; parent and code candidate remain Draft; no merge or deployment. |
| 2026-12-05 | Refreshed the source-derived baseline to PR #119 head `377f8a4`; corrected the CLI candidate to PR #159 (PR #147 closed) and recorded current #148/#160/#161 branches and stale base SHAs. | Documentation-only update; parent exact-head CI #47447294930 is in_progress; no merge or deployment. |
| 2026-12-05 | Added PR #148's focused fw4 flow-offload settings projection to the roadmap; audited proposed cleanup paths against the current parent tree. | PR #148 remains Draft pending exact-head CI and rebase; no additional files deleted. |

## Definition of done

- Exact-head Full/Light tests, Clippy, formatting, portability, package and provenance checks pass.
- No essential feature, compatibility contract or upstream sync path regresses.
- Performance claims are supported by reproducible same-device measurements.
- Every new component or abstraction removes more complexity than it adds.
- The architecture document and roadmap describe the actual branch state, not intended or unverified behavior.
