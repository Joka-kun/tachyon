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
- Parent head at this update: `a510d77fba5be274433b974b8501e58dc6206dcc`.
- Parent exact-head CI: runs `47444529269` and `47444516334`, both in progress at the time of this update; earlier superseded-head runs were cancelled.
- Parent exact-head CI: run `47442660931`, in_progress. Superseded-head runs do not qualify the current parent.
- Rust 2024 single-binary application; default Full feature set and a Light feature set.
- Nine direct Cargo dependencies: anyhow, base64, num-bigint, rand, serde, serde_json, sha2, tokio, x25519-dalek.
- `AppState` separates persistent `RouterStoreData` and volatile `LiveTelemetry` behind async read/write locks.
- Source-size baseline on this parent head: `src/ubus_bridge.rs` 24,018 lines; `src/store.rs` 16,667 lines; `src/snapshots.rs` 2,771 lines.
- The parent branch did not contain a root `ROADMAP.md` or `docs/development/architecture.md`; these are the single canonical engineering documentation locations.

## Current optimization stack

### Parent: PR #119

- Integrated architecture qualification for geo and portable synchronization boundaries, with subsequent snapshot and Telegram projection work.
- Current exact head and CI status are listed above. Parent CI must pass before downstream changes can be considered merge-ready.

### CLI store snapshot candidate: PR #147

- PR: [#147 — Skip unused Store clones in component CLI dispatch](https://github.com/Joka-kun/tachyon/pull/147).
- Branch: `qualification/product-upstream-cli-lazy-store-snapshot-r2-20261205`.
- Candidate head: `56e91802505e601e1faf23abfe2cc38593f368e8`; PR base SHA: `8f8d1676f35208df5e81c161bcb5661d16710d99`. It must be rebased onto the current PR #119 head before final qualification.
- The candidate dispatches independent component commands before cloning `RouterStoreData`.
- The detached snapshot remains for `subscription_update`, `subscription_update_async`, `subscription_update_if_due`, and `service_health_check`.
- `component_action` uses `AppState` directly; it does not need the dispatcher's snapshot.
- The candidate includes a broad classification test covering synchronous/async aliases, status, service controls, and leak-check commands.
- Candidate exact-head CI: run `47441063518`, in_progress; rerun after rebase.
- Earlier duplicate PR #144 was closed without merge. Do not recreate or merge a second implementation; use #147 as the canonical candidate.
- No numerical runtime improvement is claimed until benchmarked on the same supported router/device.

## Work completed

- Created this canonical root `ROADMAP.md` and `docs/development/architecture.md` from the actual source tree.
- Recorded the current parent SHA, CI runs, source-size baseline, and active optimization candidates #147 and #148.
- Reviewed cleanup proposals #80, #82 and #83. They are closed without merge; the current parent tree contains none of the proposed paths (`tachyon.ru.lmo`, `divider_stream.svg`, `fe-app-tachyon/.env.example`, `tmp_msg.txt`), while the LuCI `.po` and `.pot` sources remain. No additional deletion is needed in this documentation branch.
- No Rust source, manifest, lockfile, router configuration, Core code, install or deployment was changed by this documentation branch.

## Prioritized next steps

### P0 — Stabilize the integration parent

- [ ] Wait for PR #119 exact-head CI on the SHA recorded above.
- [ ] Fix any failure on the current exact parent head; do not rely on runs for superseded commits.
- [ ] Rebase PRs #147 and #148 onto the latest passing PR #119 head before treating their checks as qualification.
- [ ] Keep downstream PRs Draft until rebased onto a passing parent.

### P1 — Qualify the CLI snapshot optimization

- [ ] Rebase PR #147 onto the latest passing PR #119 head.
- [ ] Rebase PR #148 onto the same passing parent and verify its projection parity test.
- [ ] Confirm the no-snapshot path returns before any full `RouterStoreData` clone.
- [ ] Run Full and Light formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit, MIPS32 atomic boundary, musl cross-compilation, ARMv6/ARMv7 package qualification, and artifact provenance.
- [ ] Review the final diff for unrelated changes and verify all current component method aliases are covered by the classification test.

### P1 — Measure the remaining snapshot cost

- [ ] Benchmark CLI command latency, CPU, RSS, and state-lock wait/hold time on the same target hardware and state size.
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
| 2026-12-05 | Added PR #148's focused fw4 flow-offload settings projection to the roadmap; audited proposed cleanup paths against the current parent tree. | PR #148 remains Draft pending exact-head CI and rebase; no additional files deleted. |

## Definition of done

- Exact-head Full/Light tests, Clippy, formatting, portability, package and provenance checks pass.
- No essential feature, compatibility contract or upstream sync path regresses.
- Performance claims are supported by reproducible same-device measurements.
- Every new component or abstraction removes more complexity than it adds.
- The architecture document and roadmap describe the actual branch state, not intended or unverified behavior.
