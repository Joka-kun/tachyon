# ROADMAP — Tachyon Fork

Last updated: 2026-12-05

> Execution plan, not an activity log. Live SHAs and CI belong in [PROJECT_STATUS.md](PROJECT_STATUS.md); design decisions belong in [ARCHITECTURE.md](ARCHITECTURE.md) and [ENGINEERING_NOTES.md](ENGINEERING_NOTES.md); file-retention evidence belongs in [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Target architecture

- One Rust control-plane daemon; separately managed upstream `tachyon-core` data plane.
- Native OpenWrt procd/UCI/ubus integration; retain the Entware init boundary.
- REST, UBUS, MCP and Telegram remain thin adapters over shared domain operations.
- One canonical state owner, checked mutation transactions and one lifecycle owner for install, backup and rollback.
- Preserve config JSON, routing, DNS, WireGuard, firewall, UCI/LuCI batch-edit/apply, external UCI-change detection, backup/rollback and restart semantics.
- Do not add microservices, a database, broker, second supervisor, web framework or speculative abstraction. Do not modify upstream Core.
- Prefer mature existing components only when compatibility, security, target footprint and operational cost are demonstrated.

## P0 — qualify the current parent-first stack

1. **Architecture parent #119.** Current head `f7c4cf6bca95b2f6b73dbb90d318fddbebc0efc0`, based on #125. It contains the process-local store revision guard and the follow-up revision checks for automatic and Last-Known-Good rollback replacements. No check-runs are attached to this exact head yet; run `47442161567` belongs to the previous head `6ad097f` and does not qualify this commit. Keep Draft.
2. **Telegram device read model.** `DeviceCollectionSnapshot`, detail-only `DeviceDetailSnapshot`, compact `DeviceViewEntry` rows and separated store/live lock scopes are present in the #119 tree at `f7c4cf6`. PR #143 head `d5b19de` is still a separate child of the older `8f8d167` parent; do not merge it as a second implementation. Retain it for audit and close it only after #119 exact-head CI passes.
3. **Source PR #138.** Head `55b1918339911d51154879290ffa10213402faa5` contains the original Telegram/config projection work. Its relevant device implementation is already represented in #119. Keep the source branch for audit; close the PR only after #119 qualifies.
4. **Source PR #99.** Head `4c5cb822391f2ab53b2caef223ab16d98bc49372`; run `47427285511` passed all four jobs, including ARM64 package provenance. Its telemetry/config projection work is already incorporated into #119. The stale PR is not an integration target.
5. **PR #147 — lazy component-CLI snapshot.** Head `56e91802505e601e1faf23abfe2cc38593f368e8`, based on the previous #119 head `8f8d167`. It changes only `src/ubus_bridge.rs`: commands that do not consume detached store state are dispatched before the full-store clone; four store-dependent commands retain the snapshot path. Run `47441063518`: ShellCheck/Packager and Frontend/Locale PASS; Rust qualification is still running. Refresh against the current #119 head before promotion.
6. **PR #148 — fw4 flow-offload projection.** Head `6756c2ff82edcdb618ff13dd6f36449cf0d00c3c`, based on the previous #119 head `8f8d167`. It snapshots only the eight settings used by the guard, preserves the existing wrapper API and tests IPv6/rule parity. Run `47442416483`: ShellCheck/Packager and Frontend/Locale PASS; Rust qualification is still running. The branch-local duplicate roadmap/architecture files are being removed in favor of the canonical `docs/project/` set; the resulting new head must receive its own exact-head run.
7. **PRs #146/#149 — checked partial writes.** Do not merge these branches wholesale. Their `ExpectedStore` serializes the entire store to JSON bytes even though #119 now carries a process-local `base_revision` through candidate clones and checks it before validation/publication. Preserve only the unique behavior after adapting it to that revision: update subscription retry-attempt bookkeeping only after a successful/accepted update, and use a small expected `PanelAuthFields` snapshot for credential changes.
8. **Closed duplicate candidates.** PRs #137, #139, #140, #141 and #142 are closed without merge; their branches are retained for audit. No source file or branch was deleted by those closures.
9. **Transaction publication safety.** In #119, every mutable `StoreDataLock` guard advances a process-local revision under the write lock; cloned candidates carry a serde-skipped base revision; transactions reject stale candidates before compile and again immediately before publication. The latest #119 commit also captures the revision before loading working/LKG rollback candidates and passes it into replacement commits, preventing a loaded old snapshot from being stamped with a newer revision. Exact-head CI for `f7c4cf6` is pending.

## P1 — architecture and performance

- At #99 head `4c5cb82`, Telegram menus have 23 full-store clone sites, all in checked mutation/transaction paths (21 regular + 2 device); read-only full-store clones: 0; full-`LiveTelemetry` clones: 0. Preserve transaction snapshots until a delta-transaction design proves equivalent validation, persistence and rollback behavior.
- Keep read paths as purpose-built immutable projections. Clone only the LAN-device vector needed by device views; release the store guard before taking the live snapshot, discovery, reconciliation, sorting, rendering or I/O.
- Qualify #147's component-CLI lazy snapshot and #148's fw4 flow-offload settings projection independently on exact heads; neither parent nor sibling CI qualifies a child.
- Do not port #146/#149's full-store JSON `ExpectedStore` guard into the revision-aware parent. It duplicates `base_revision` while adding a full serialization/allocation; adapt only their unique subscription retry bookkeeping and targeted panel-auth compare-and-persist behavior.
- Keep geo and portable synchronization in neutral modules with compatibility re-exports; preserve MIPS32 fallback.
- **UBUS config validation projection is now implemented in #119.** `handle_config_validate` captures `core_config_projection()` and response counts under the read guard, then releases the guard before `spawn_blocking`. `analyze_config_plan_with_compiled` reuses the compiled Core config rather than compiling twice. Full-store vs projection parity tests cover errors, warnings, summary and invalid time-window inputs. Exact-head Full/Light CI remains the gate.
- **Next bounded candidate: Route Explain adapter projections.** `diagnostics::route_explain_snapshot` and route parity tests already exist, but three read-only adapter callsites still clone the full `RouterStoreData`: `src/ai_doctor.rs`, `src/api.rs` and `src/ubus_bridge.rs`. Expose the existing projection through one shared async helper, release the store guard before Core work, and reuse it at all three callsites. Widen its feature gate only as required; preserve the current route-result parity tests.
- The observer keeps `BotNotificationPolicy` separate from `BotEventObserverStoreSnapshot`; the switch-notification flag is passed explicitly. Keep notification parity tests for every category and quiet-hours boundary.
- Split large modules only along cohesive ownership boundaries with explicit dependencies and characterization/golden tests. File length alone is not a reason to split.
- Build-versus-adopt: evaluate official Rust `rmcp` behind the existing MCP adapter; require protocol parity, minimal features/dependency tree, cross-target builds and measured binary/RAM impact. Keep Tokio HTTP and current regex until an alternative has a demonstrated net benefit. `uhttpd-mod-ubus` is an OpenWrt UBUS edge, not a replacement for LuCI, REST and MCP. Evaluate `apk mkpkg` against exact package/install parity before replacing the current packager.
- No numeric runtime speedup claims without same-device before/after benchmarks.

## P2 — cleanup

- Latest exact cleanup tree at #119 head: 634 tracked blobs / 29,508,148 bytes. The only duplicate-content groups are active frontend/LuCI PO/POT locale mirrors. No additional orphan is established.
- Retain generated assets, locale catalogs, screenshots, fixtures, contracts, package/build scripts and OpenWrt/Entware integration files.
- Delete only after checking tracked references, generators, tests, package inputs, install/uninstall scripts and runtime consumers on the exact candidate commit.
- No files were deleted in this continuation. See [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Acceptance gates

- Exact-head Full/Light formatting, Clippy and unit tests; service-probe prerequisites; Pure-Rust musl audit; MIPS32 atomic compatibility; all required cross-compilation targets.
- ARMv6/ARMv7 and ARM64 packages with source SHA, tested SHA, ELF architecture, payload identity and checksum provenance.
- Frontend/locale, ShellCheck, package-builder and service-hook checks.
- Regression/golden tests for config JSON, REST/UBUS/MCP contracts, transactions, backup/rollback and restart recovery.
- Same-device before/after measurements using the same binary configuration, Core version, config, edition, workload and warm-up: CPU, RSS, allocations, lock wait/hold and p50/p95 latency.

## Safety boundary

No upstream Core changes, production router writes, service restarts, package installation, release, promotion, deployment, force-push or destructive history rewrite without explicit authorization. Never bypass a service-running or workspace-integrity hold to make a test pass.


## 2026-12-05 — integrated config validation and device lock-scope qualification

- PR #119 current head 8f8d1676f35208df5e81c161bcb5661d16710d99; exact-head run 47440879853: ShellCheck/Packager and Frontend/Locale PASS; Rust formatting, tests and portability gates are running.
- UBUS handle_config_validate now snapshots core_config_projection() and response counts under the store read guard, releases it before spawn_blocking, and reuses analyze_config_plan_with_compiled output rather than compiling Core configuration twice.
- Validation parity tests compare full-store and projected plan validity, errors, warnings and summary; a malformed time-window fixture confirms error parity. Existing Core JSON parity tests remain.
- The projection helper is available in Light builds; only the Telegram routing-section reference is copied when that feature is enabled. Device registry, guest-mode and migration markers remain omitted.
- PR #143 current head d5b19de52fef702fb8af75871d423a52c85d6aa6, based on current #119 head 8f8d1676; exact-head run 47440947139 has ShellCheck/Packager and Frontend/Locale PASS, with Rust setup/checks running.
- #143 keeps compact DeviceViewEntry rows, detail-only indexes and borrowed IP membership. It releases the store guard before the separate live-device read, then performs fallback discovery, registry merge and sorting after guards are released. Registry-only rows are preallocated.
- PR #138 remains the source branch for this device projection; close it as superseded only after #119/#143 exact-head qualification. PR #140 and #139 remain closed without merge.
- No runtime files were deleted, no dependencies were added, and no numerical performance improvement is claimed without matched-device benchmarks.


## 2026-12-05 — transaction freshness implementation

- Parent #119 head `6ad097f6c9e641e1ee2121321abdfcfbf190f8aa`; exact-head run `47442161567`: ShellCheck/Packager PASS, Frontend/Locale running, Rust qualification pending.
- The previous lost-update window is now guarded by a dedicated in-memory revision, not by persistence-oriented `store_generation`.
- Stale candidates are rejected before expensive validation and rechecked under the store write lock immediately before swap. Import/restore/reset paths carry a revision captured before loading or parsing.
- The #143 child remains based on #119 head `8f8d167`; refresh it after the parent passes exact-head CI.
- This is a correctness change, not a measured runtime speedup. No files or dependencies were added or removed.

## 2026-12-05 — projected validation and transaction freshness

- Parent PR #119 head: `a7da3a0cc5a7a2127a3125ba74504147f8c18be4`; exact-head CI run [47443145491](https://github.com/Joka-kun/tachyon/actions/runs/47443145491) is pending. ShellCheck/Packager passed; Frontend/Locale is running; Rust and package qualification are not yet complete.
- UBUS `config_validate` now builds the detached Core-config projection instead of cloning all UI/runtime state. It reuses the compiled Core config returned by `analyze_config_plan_with_compiled`, avoiding a second compilation. Time-window validation and full-store section/source/condition counts are preserved.
- Full-store versus projected-store tests now compare Core JSON and config-plan validity, errors, warnings and summary. A UBUS validation regression test checks invalid time-window reporting.
- UBUS `route_explain` also uses the Core-config projection. A deterministic route-trace test compares full and projected stores with a fixed MAC table.
- The process-local store revision guard now rejects unstamped candidates in production. Explicit replacement commit APIs were added; history/known-good rollback paths in CoreManager use them. Remaining snapshot/API/UBUS restore callsites still carry explicit captured revisions and are candidates for migration to the shared replacement API.
- UCI rollback now rebases its saved pre-UCI candidate after the expected UCI-to-store commit. A later unrelated store write remains a conflict. Failed/stale rollback no longer updates the JSON/cache baseline or reports success.
- PR #143 still targets an earlier #119 parent head (`8f8d167`); refresh it only after the parent exact-head qualification is stable.

This is structural allocation/CPU-work reduction and transaction correctness work. No benchmark-backed runtime speedup is claimed, and no release, install or deployment is authorized.


## 2026-12-05 — latest integration and performance checkpoint

- PR #119 current head: `a510d77fba5be274433b974b8501e58dc6206dcc`; exact-head runs: `[{"id":47444529269,"status":"in_progress","conclusion":null},{"id":47444516334,"status":"in_progress","conclusion":null}]`; latest job summary: `[{"name":"Frontend CI & Locale Sync","status":"completed","conclusion":"cancelled"},{"name":"ShellCheck & Packager Check","status":"completed","conclusion":"success"},{"name":"Qualified product ARM64 package","status":"completed","conclusion":"cancelled"},{"name":"Rust Check, Test & Pure-Rust Audit","status":"completed","conclusion":"cancelled"}]`. Keep Draft until the complete Rust Full/Light, Clippy, tests, service-probe, Pure-Rust/musl, MIPS32 and package matrix passes on this exact SHA.
- PR #143 remains based on old #119 parent `8f8d1676f35208df5e81c161bcb5661d16710d99` and is superseded by the device work now in #119. Do not merge or rebase it; close as superseded after #119 qualifies.
- Transaction safety now has a strict base_revision contract: ordinary commits reject revision 0; explicit replacement commits require an expected revision captured before parsing/loading. Regression tests cover unstamped JSON/LKG candidates, two candidates from one revision and direct-write conflicts.
- PUT /api/store and POST /api/wizard/apply now capture the revision before parsing and use the explicit replacement path. POST /api/restore publishes config_sections only after successful commit. Restore/history/LKG/import/Core/diagnostics rollback paths carry captured revisions.
- JSON/UCI mirror publication is now serialized by holding the StoreDataLock read guard through sync. This prevents out-of-order mirror rollback and avoids a full RouterStoreData clone, but blocks writers for the duration of serialization/file/cache work. Measure read-lock hold time; if material, replace with a per-AppState monotonic mirror revision and serialized publisher.
- UBUS config validation uses core_config_projection() and reuses the planner's compiled config; full/projection parity tests exist. Do not duplicate this work.
- Telegram device views now capture minimal registry/section inputs under data -> live, then build indexes and project/sort after releasing guards. The live side still clones Vec<LanDevice>; profile before adding a narrower LanDeviceProjectionInput.
- Device callbacks now use IP and have a reorder regression test. Remaining callback gates: fail closed on duplicate/ambiguous IPs; replace raw section.id in dev_sec with a short deterministic collision-checked token and test the IPv6 + UUID maximum against Telegram's 64-byte limit.
- Telegram Observer still captures store and live snapshots in separate lock scopes; review #7425955343 remains open. Capture minimal inputs under data -> live, then perform notification set construction and Core/cert/filesystem/outbox work after guards drop.
- Cleanup audit: no additional safe orphan is established; do not delete generated assets, locale mirrors, fixtures, package inputs, screenshots or platform adapters. No files were deleted in this checkpoint.
- Local Home Lab source root remains CANDIDATE_ROOT_REVIEW_REQUIRED with dirty tracked/untracked state and HOLD_INVALID_INDEX_RECEIPT. No clean/reset/bulk deletion or blanket commit.

## 2026-12-05 — exact-head refresh after transaction/device fixes

- PR #119 current head: `a510d77fba5be274433b974b8501e58dc6206dcc`; exact-head workflow runs: `[{"id":47444700159,"status":"in_progress","conclusion":null},{"id":47444559677,"status":"in_progress","conclusion":null},{"id":47444529269,"status":"completed","conclusion":"cancelled"},{"id":47444516334,"status":"in_progress","conclusion":null}]`; job summaries: `[[{"name":"ShellCheck & Packager Check","status":"completed","conclusion":"success"},{"name":"Frontend CI & Locale Sync","status":"in_progress","conclusion":null}],[{"name":"ShellCheck & Packager Check","status":"completed","conclusion":"success"},{"name":"Frontend CI & Locale Sync","status":"in_progress","conclusion":null}]]`. ShellCheck/Packager passed; Frontend/Locale is still running; Rust and target qualification have not yet completed.
- Strict revision-zero rejection and the explicit replacement API are in place. PUT /api/store and POST /api/wizard/apply capture the revision before parsing and use replacement publication. POST /api/restore now defers JSON section mirror replacement until after the store transaction succeeds.
- Mirror ordering is currently serialized by holding the StoreDataLock read guard while writing the JSON/UCI map and derived cache. This is correct against out-of-order publication and avoids a full-store clone, but can block writers during I/O; measure lock hold time before treating it as the final performance design.
- Device projection uses DeviceCollectionInput for registry/section data and builds indexes after releasing guards. The live path still clones Vec<LanDevice>; a narrower live projection is optional and should be justified by profiling. IP callbacks and reorder test are present. Remaining: short deterministic section token for dev_sec (64-byte Telegram limit) and fail-closed duplicate-IP handling.
- Telegram Observer still captures store and live inputs in separate scopes; review #7425955343 remains open.
- PR #143 remains superseded and based on old #119 parent `8f8d1676f35208df5e81c161bcb5661d16710d99`; do not merge it.
- No additional safe cleanup candidate is established; no files were deleted. Local Home Lab source-root/index hold remains in force.

## 2026-12-05 — stable-head qualification and next optimization queue

- Current PR #119 head: `34c6637df18f6f551463244bbf237803213f755c`. The previous head `a669ff5` failed only `cargo fmt --all --check`; this commit applies the exact rustfmt output to `src/api.rs`, `src/tg_bot/menus.rs`, `src/tg_bot.rs` and `src/ubus_bridge.rs`.
- Exact-head CI run [47445467565](https://github.com/Joka-kun/tachyon/actions/runs/47445467565): Frontend/Locale PASS; ShellCheck/Packager PASS; Rust/Clippy/tests still running; ARM64 qualification pending. Do not treat this head as qualified until all four required jobs complete successfully.
- Freeze the #119 branch while this run executes. Repeated pushes have cancelled previous full CI runs; batch any further source edits and start one exact-head matrix after the change set is stable.
- The observer now captures Store and Live inputs under one paired data -> live read scope. Store-derived maps/counters and custom-source JSON reduction run after unlock. It still clones the bounded 200-event and 100-honeypot rings.
- #156's hash-indexed bounded key set removes linear duplicate scans, but its direct-borrow variant processes/formats events while holding the Live read guard. Prefer a narrower snapshot of only unseen events/hits, then perform notification formatting and delivery after unlock; compare lock hold time and allocations before choosing.
- Current direct full-store clone scan (not a runtime benchmark): `api.rs` 27, `ubus_bridge.rs` 11, `diagnostics.rs` 7, `core_mgr.rs` 13, `transaction.rs` 2; direct full-live clones: `ubus_bridge.rs` 2. These counts include mutation candidates, tests and intentional rollback/export snapshots; do not delete them mechanically.
- Reconcile the existing sibling candidates only after #119 qualifies: #148 flow-offload settings projection; #159 lazy component-CLI store snapshot; #160 metadata-only snapshot listing; #156 bounded observer dedup; #157/#161 scoped subscription/panel-auth writes. Their current heads are based on earlier #119 commits and need parent-first rebase/port plus exact-head CI.
- Remaining high-value read-only clone candidates: UBUS component CLI and route-state live projection, clash-group section lookup, service-action section-cache sync; diagnostics network-stack/dnsmasq inputs. Preserve full snapshots where a transaction, rollback or full config export requires them.
- No new dependencies, runtime processes, API schema changes or product-file deletions in this checkpoint. No benchmark-backed CPU/RSS/latency claim.

## 2026-12-05 — Clippy blocker cleanup and current exact-head run

- Current #119 head: `9a6c2cdb2c98d74cfbd48e561ad90d4c75b9c2d9`; exact-head CI run [47446435514](https://github.com/Joka-kun/tachyon/actions/runs/47446435514) is in progress. ShellCheck/Packager PASS; Frontend/Locale is still running; Rust and ARM64 gates are pending.
- The previous exact-head run `47445467565` passed Frontend and ShellCheck but failed Clippy. The observed blockers were: one unused `mut`, unused synchronous StoreDataLock wrappers, a single-element loop, three test fixture field-reassignments after `Default`, and one unnecessary `vec!`.
- Commits `741985f` and `9a6c2cd` fix those reported blockers directly on #119. The unused `blocking_read`/`blocking_write` wrappers were removed because the repository has no call sites; test fixtures now initialize `base_revision` in struct literals.
- Duplicate Clippy-only PRs #162 and #164 were closed as superseded; their fixes are already present in #119. No merge or force-push was performed.
- Keep #119 frozen until run `47446435514` is terminal. Do not start another branch or transfer results from an earlier SHA.

## 2026-12-05 — test-only lock accessor correction and qualification freeze

- Current #119 head: `377f8a4788bb55539ed3a11f8f6db636f67d828c`; exact-head run [47447294930](https://github.com/Joka-kun/tachyon/actions/runs/47447294930) is queued/pending. Do not claim qualification until Rust Full/Light, Clippy, tests, portability and ARM64 package gates pass on this exact SHA.
- Run `47446435514` failed because removing `StoreDataLock::blocking_read/write` broke synchronous test fixtures in `snapshots.rs` and `store.rs`. They were restored under `#[cfg(test)]` in `377f8a4`, so they are absent from production builds while remaining available to tests. This is the correct resolution; do not delete the accessors.
- The other reported Clippy findings were fixed: unused `mut`, single-element loop, `field_reassign_with_default` fixtures, and unnecessary `vec!`.
- Duplicate PRs #162, #164 and #166 were closed as superseded; their changes are now on #119. Duplicate docs PR #150 was also closed in favor of this canonical five-document set in #42.
- A freeze comment was added to #119. Do not push another change until run `47447294930` reaches a terminal result; previous rapid pushes repeatedly cancelled the matrix.

## 2026-12-05 — AI Doctor constrained-stack fix

- Current #119 head: `4b043a9beb87969512ebded619edbd80c2b1db4b`.
- Exact-head CI run [47448461811](https://github.com/Joka-kun/tachyon/actions/runs/47448461811): ShellCheck/Packager PASS and Frontend/Locale PASS; Rust/Clippy/tests and portability/package gates are still running. No qualification is claimed yet.
- The previous exact-head run `47447294930` passed formatting and Clippy but failed the unit-test run with stack overflow in `ai_doctor::tests::test_ai_doctor_v4_tool_calling_loop_and_redaction_against_mock_server` under `RUST_MIN_STACK=524288`.
- Fix commit `693d4140` heap-boxes the AI Doctor v4 analysis future in the public wrapper and direct test call sites. This reduces caller stack-frame pressure without increasing the 512 KiB limit or skipping the test.
- Keep #119 frozen until run `47448461811` is terminal; prior rapid pushes repeatedly cancelled the matrix.
