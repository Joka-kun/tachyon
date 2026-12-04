# Tachyon Fork — project status

Last checked: 2026-12-05

> Point-in-time snapshot. Recheck live refs before any rebase, merge, package promotion or deployment. Historical implementation details remain in [ENGINEERING_NOTES.md](ENGINEERING_NOTES.md).

## Repository and branch model

- Fork: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- `2.0` is the upstream mirror at `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Rust integration baseline: `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`; 90 commits ahead / 0 behind upstream `2.0`.
- `main` is the historical ucode line, not the Rust 2.0 integration base. `product` is a separate diverged line.
- PR #42 is the open, unmerged, mergeable documentation migration and remains the canonical documentation path.

## Architecture invariants

- One Rust control-plane daemon; separately managed upstream `tachyon-core` data plane.
- OpenWrt: procd, UCI and ubus. Entware: retain its init integration.
- REST, UBUS, MCP and Telegram are adapters over shared domain operations.
- One canonical state owner, checked mutation path and lifecycle owner for install/backup/rollback.
- Preserve UCI/LuCI batch-edit/apply, external UCI-change detection, config JSON, routing, DNS, WireGuard, firewall, backups, rollback and restart behavior.
- No Core changes or behavior changes without dedicated compatibility tests.

## Live qualification state

| PR | Head | Base / relationship | Latest exact-head evidence |
|---|---|---|---|
| #119 — architecture, projections and transaction safety | `f7c4cf6bca95b2f6b73dbb90d318fddbebc0efc0` | #125 parent | New exact head; no check-runs attached yet. Previous run `47442161567` belongs to `6ad097f` and is not transferable. Open Draft. |
| #147 — lazy component-CLI snapshot | `56e91802505e601e1faf23abfe2cc38593f368e8` | Previous #119 head `8f8d167` | Run `47441063518`: ShellCheck/Packager and Frontend/Locale PASS; Rust in progress. Open Draft; refresh against current parent before promotion. |
| #148 — fw4 flow-offload projection | `6756c2ff82edcdb618ff13dd6f36449cf0d00c3c` | Previous #119 head `8f8d167` | Run `47442416483`: ShellCheck/Packager and Frontend/Locale PASS; Rust in progress. Open Draft; duplicate branch-local docs are being removed, so rerun the resulting exact head. |
| #143 — device-detail projection source | `d5b19de52fef702fb8af75871d423a52c85d6aa6` | Previous #119 head `8f8d167` | Its device read-model implementation is already present in #119 head `f7c4cf6`; this child is stale and should be closed as superseded only after parent CI qualifies. |
| #138 — device/config projection source | `55b1918339911d51154879290ffa10213402faa5` | #99 head `4c5cb82` | Source implementation is represented in #119. Retain branch for audit; close after parent qualification. |
| #99 — telemetry/read-projection source | `4c5cb822391f2ab53b2caef223ab16d98bc49372` | Stale #119 parent | Run `47427285511`: all four jobs PASS, including ARM64 package provenance. Work is incorporated into #119; do not merge the stale PR separately. |
| #146 — checked subscription/Smart Detect writes | `6acf0a310a83e472de282dd30d2c89c894fbf92a` | Previous #119 parent | Run `47442223348`: ShellCheck/Packager and Frontend/Locale PASS; Rust in progress. Its full-store JSON `ExpectedStore` duplicates #119's revision guard; port only unique retry-attempt bookkeeping. |
| #149 — checked REST/panel-auth edits | `e6d923a57a80b12f528f16dd11c2d703b0469643` | #146 old head `2b1fdb2` | Run `47441545309` failed formatting on its stale base. The targeted `PanelAuthFields` compare-and-persist path is the unique behavior worth adapting; do not port the full-store `ExpectedStore` helper. |
| #42 — engineering documentation | `16471d9cacc3a561218b0126bb8f2d6d69f0bb94` | Rust integration baseline `3820165` | Open, unmerged and mergeable; canonical documentation migration. |
Closed without merge: #137, #139, #140, #141 and #142. Branches retained for audit.

## Current integration line

`#125 → #119 (f7c4cf6; current parent) → #147/#148 (independent Draft children; exact-head CI pending)`

- #119 contains geo and portable-atomic boundaries, telemetry/Telegram projections, observer snapshot and delivery policy, diagnostics, UBUS snapshots, projected UBUS config validation, the device-detail read model and revision-guarded rollback replacements.
- The #143 device-detail implementation is already present in the current #119 tree; its separate child branch is stale and should not be merged a second time.
- #147 and #148 are independent performance children: lazy component-CLI dispatch and compact fw4 flow-offload settings projection. Their checks apply only to their own exact heads.
- #99/#138 source work is represented in #119; retain source branches for audit and close only after parent qualification.
- PR #146/#149 are not integration targets as written: their full-store serialized `ExpectedStore` is redundant with the parent's `base_revision`; adapt only unique behavior.
- PR #140 and #142 were earlier projection ports; they were closed without merge. No unique source change is lost by those closures.

## Performance and cleanup evidence

- At #99 head `4c5cb82`, Telegram menus have 23 full-store clone sites, all in checked mutation/transaction paths (21 regular + 2 device); read-only full-store clones: 0; full-`LiveTelemetry` clones: 0.
- #143 uses `DeviceCollectionSnapshot`, `DeviceDetailSnapshot` and small `DeviceViewEntry` values. It copies only the LAN-device vector for list/detail views and releases the store read guard before acquiring the live read guard. Mutation handlers retain full candidate snapshots for transaction safety.
- UBUS `handle_config_validate` no longer clones all `RouterStoreData` and no longer compiles the same configuration twice; projection parity tests are in the parent.
- Three read-only Route Explain adapter callsites still clone the full store; see the next optimization in [ROADMAP.md](ROADMAP.md).
- No runtime speedup is claimed; same-device benchmark has not yet been run.
- Cleanup audit at #119 head: 634 tracked blobs / 29,508,148 bytes; two duplicate-content groups are active frontend/LuCI locale catalogs. No additional safe orphan was identified.
- No files were deleted in this continuation. See [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Next actions

1. Complete exact-head CI for #119 run `47440879853`.
2. Complete #143 run `47440947139` through Full/Light Rust, tests, service-probe, Pure-Rust musl, MIPS32, cross-target and ARM/package gates.
3. Complete #138 run `47438524513` for source-branch audit; #143 exact-head CI is authoritative for the parent/child combination.
4. Once #119 and #143 are fully qualified, close #99 and #138 as superseded without merging, retaining their branches for audit.
5. Implement the shared Route Explain projection helper for API, AI Doctor and UBUS, then run same-device before/after benchmarks.
6. Keep all PRs Draft until combined qualification is complete.

## Operational constraints

- No production router writes, service restart, package install, release, deployment or Tachyon Core modification.
- No merge, product promotion, force-push or destructive history rewrite without separate approval.
- Never record credentials, API keys, tunnel secrets or sensitive router configuration in project documentation.


## 2026-12-05 — live qualification checkpoint

- PR #119: head `817adc6207a8570b4c622e4004393e37f53e04a5`; exact-head runs: `[{"id":47441379969,"status":"in_progress","conclusion":null}]`. The branch is changing; no qualification is inferred from older SHAs.
- PR #143: head `d5b19de52fef702fb8af75871d423a52c85d6aa6`, base `8f8d1676f35208df5e81c161bcb5661d16710d99`; exact-head runs: `[{"id":47440947139,"status":"in_progress","conclusion":null}]`. Review #7426144432/#7426309357 still requires coherent minimal data→live capture and stable device callback identity.
- PR #140 is closed as superseded by #119.
- P0 transaction freshness is implemented in #119 head `6ad097f`: StoreDataLock advances a dedicated in-memory revision on mutable guard drop; candidates cloned from the store inherit it; transaction publication compares it before validation and under the write lock. External import/restore/reset candidates are explicitly stamped. The old PR #60/#66 branches remain partial and are not the implementation path.
- UBUS config validation now reuses core_config_projection() and the planner's compiled output; no further duplicate projection implementation is needed.
- No additional safe cleanup candidate is established; no files were deleted. Local Home Lab source root remains under candidate-root review with an invalid/stale index receipt; no bulk cleanup or Git reset/clean.
- Beads tracking: hl4252bdf-0fvm (transaction safety), hl4252bdf-hnpb (observer), hl4252bdf-35vg (device projections).

## 2026-12-05 — performance and cleanup checkpoint

- Current #119/#143 source changes are projection/lock-scope refactors only. No new dependencies, runtime processes, API/schema changes or Core modifications.
- handle_config_validate no longer clones the full store or compiles Core configuration twice.
- Telegram device read paths use compact view rows, detail-only indexes, borrowed IP membership and short read-lock scopes. Mutation candidate-store semantics remain unchanged.
- No same-device benchmark has been run; do not claim a numerical CPU, memory or latency improvement.
- No additional tracked files were deleted. Existing cleanup candidates #80/#82 remain pending parent-first qualification.


## 2026-12-05 — transaction freshness implementation checkpoint

- Current #119 head: `6ad097f6c9e641e1ee2121321abdfcfbf190f8aa`; exact-head run `47442161567`: ShellCheck/Packager PASS, Frontend/Locale in progress, Rust qualification pending.
- The store lock now advances a process-local revision for every mutable write guard. `RouterStoreData.base_revision` is serde-skipped and copied with transaction candidates; the transaction checks it both before compile and immediately before publication.
- Import/restore/reset and known-good/history rollback candidates capture and carry a base revision. Profile certificate writes are deferred until after the store transaction succeeds.
- Regression test covers two candidates cloned from one revision, a direct in-place write invalidating a prepared candidate, and unchanged persisted store/Core bytes after a stale transaction conflict.
- #143 is still based on #119 head `8f8d167`; rebase after the new parent head qualifies. No new files/dependencies and no runtime speedup claim.

## 2026-12-05 — current qualification checkpoint

- Current #119 head: `a7da3a0cc5a7a2127a3125ba74504147f8c18be4`; exact-head CI: [47443145491](https://github.com/Joka-kun/tachyon/actions/runs/47443145491), pending. ShellCheck/Packager passed; Frontend/Locale is still running; Rust and ARM package jobs are pending.
- `config_validate` no longer clones the complete store or compiles the Core config twice. It uses `core_config_projection` and reuses the compiled result from the config planner.
- Route explanation uses the same config projection. Tests compare full/projected route traces and config-plan results.
- Store transactions now carry process-local base revisions. Production rejects revision-zero candidates, checks freshness before validation and again under the write lock, and exposes explicit replacement APIs for external restore/import sources.
- UCI rollback's expected synchronization is accounted for by rebasing the pre-UCI snapshot to the post-sync revision. A later independent write invalidates that rollback candidate; stale rollback is surfaced rather than silently treated as success.
- No new dependencies or tracked files. Runtime benchmarks are still required before claiming a measurable speedup.
- PR #143 is still based on an older parent commit and must be refreshed against the qualified #119 head before integration.


## 2026-12-05 — latest integration checkpoint

- PR #119 head `a510d77fba5be274433b974b8501e58dc6206dcc`; exact-head workflow runs `[{"id":47444529269,"status":"in_progress","conclusion":null},{"id":47444516334,"status":"in_progress","conclusion":null}]`; job summary `[{"name":"Frontend CI & Locale Sync","status":"completed","conclusion":"cancelled"},{"name":"ShellCheck & Packager Check","status":"completed","conclusion":"success"},{"name":"Qualified product ARM64 package","status":"completed","conclusion":"cancelled"},{"name":"Rust Check, Test & Pure-Rust Audit","status":"completed","conclusion":"cancelled"}]`. No qualification is inferred from cancelled or superseded SHAs.
- The transaction boundary now rejects unstamped revision-0 candidates by default and exposes an explicit replacement path with a captured expected revision. API store/wizard and restore use that path; JSON/UCI mirror publication occurs after commit.
- Mirror ordering is currently serialized by holding the store read guard through sync. This is correctness-safe but may block writers; benchmark lock hold before optimizing further.
- Device projection maps/sets and display entries are built after guard release; the live input still clones Vec<LanDevice>. IP callbacks and reorder test are present; short section tokens and duplicate-IP fail-closed behavior remain.
- Observer still reads store and live in separate scopes. Keep the notification policy separate and avoid full-store clones.
- PR #143 is superseded by #119 and remains based on `8f8d1676f35208df5e81c161bcb5661d16710d99`; close after #119 qualification.
- No additional safe cleanup candidate or deletion. Local source-root/index hold remains in force.

## 2026-12-05 — exact-head refresh

- PR #119 head `a510d77fba5be274433b974b8501e58dc6206dcc`; runs `[{"id":47444700159,"status":"in_progress","conclusion":null},{"id":47444559677,"status":"in_progress","conclusion":null},{"id":47444529269,"status":"completed","conclusion":"cancelled"},{"id":47444516334,"status":"in_progress","conclusion":null}]`; job summaries `[[{"name":"ShellCheck & Packager Check","status":"completed","conclusion":"success"},{"name":"Frontend CI & Locale Sync","status":"in_progress","conclusion":null}],[{"name":"ShellCheck & Packager Check","status":"completed","conclusion":"success"},{"name":"Frontend CI & Locale Sync","status":"in_progress","conclusion":null}]]`. ShellCheck passed; Frontend/Locale running; Rust/target qualification pending.
- API store/wizard and restore now use explicit expected-revision replacement; restore mirror publication occurs only after successful commit. Mirror sync is serialized under a store read guard; benchmark its write-blocking duration.
- Device callback identity is now IP-based with reorder coverage. Remaining callback-size/ambiguity gates: short section token and duplicate-IP fail-closed behavior. Live projection still clones Vec<LanDevice>.
- Telegram Observer still reads store and live separately. PR #143 is superseded by #119 and remains based on an older parent.
- No additional safe file deletion; local source-root/index hold remains.

## 2026-12-05 — exact-head formatting repair

- Active integration PR: [#119](https://github.com/Joka-kun/tachyon/pull/119), Draft, current head `34c6637df18f6f551463244bbf237803213f755c`.
- Commit `34c6637` is formatting-only: it applies rustfmt's reported changes to `src/api.rs`, `src/tg_bot/menus.rs`, `src/tg_bot.rs` and `src/ubus_bridge.rs`. It was created as one tree commit with a compare-and-swap ref update from `a669ff5`; no source behavior changed.
- Exact-head run [47445467565](https://github.com/Joka-kun/tachyon/actions/runs/47445467565): Frontend/Locale PASS; ShellCheck/Packager PASS; Rust/Clippy/tests in progress; qualified ARM64 package pending. Previous run [47444779412](https://github.com/Joka-kun/tachyon/actions/runs/47444779412) failed only at rustfmt; do not transfer its result to the new SHA.
- Freeze the integration branch until the current run is terminal. Prior rapid pushes cancelled CI before Rust and ARM64 gates completed.
- The Telegram observer now captures Store and Live inputs under paired locks; derived maps and notification work happen after unlock. Full event/honeypot ring clones remain. The direct-borrow sibling implementation must be reviewed for Live-lock hold time before adoption.
- Existing follow-up PRs #148, #156, #157, #159, #160 and #161 are not yet integrated or qualified against the current #119 head. Avoid creating another sibling branch; port the accepted changes after parent qualification.
- No files or dependencies were deleted/added by the formatting repair. No router, Core, service, package or deployment operation was performed.

## 2026-12-05 — Clippy cleanup checkpoint

- Active integration: PR #119, Draft, head `9a6c2cdb2c98d74cfbd48e561ad90d4c75b9c2d9`.
- Exact-head run [47446435514](https://github.com/Joka-kun/tachyon/actions/runs/47446435514): ShellCheck/Packager passed; Frontend/Locale running; Rust/Clippy and ARM64 pending at last observation.
- Clippy blockers from run `47445467565` were fixed in commits `741985f` and `9a6c2cd`. The two unused synchronous StoreDataLock methods were removed after confirming there are no repository call sites; test fixtures were simplified without changing behavior.
- PRs #162 and #164 were closed as duplicate Clippy-fix branches; the changes are already on #119. No PR was merged.
- No product files or dependencies were deleted/added; no router/Core/service/package/deployment operation was performed.

## 2026-12-05 — current parent qualification freeze

- Current #119 head: `377f8a4788bb55539ed3a11f8f6db636f67d828c`; exact-head run [47447294930](https://github.com/Joka-kun/tachyon/actions/runs/47447294930) is queued/pending. Do not claim qualification until Rust Full/Light, Clippy, tests, portability and ARM64 package gates pass on this exact SHA.
- Run `47446435514` failed because removing `StoreDataLock::blocking_read/write` broke synchronous test fixtures in `snapshots.rs` and `store.rs`. They were restored under `#[cfg(test)]` in `377f8a4`, so they are absent from production builds while remaining available to tests. This is the correct resolution; do not delete the accessors.
- The other reported Clippy findings were fixed: unused `mut`, single-element loop, `field_reassign_with_default` fixtures, and unnecessary `vec!`.
- Duplicate PRs #162, #164 and #166 were closed as superseded; their changes are now on #119. Duplicate docs PR #150 was also closed in favor of this canonical five-document set in #42.
- A freeze comment was added to #119. Do not push another change until run `47447294930` reaches a terminal result; previous rapid pushes repeatedly cancelled the matrix.

## 2026-12-05 — AI Doctor constrained-stack retest

- Current #119 head: `4b043a9beb87969512ebded619edbd80c2b1db4b`.
- Exact-head CI run [47448461811](https://github.com/Joka-kun/tachyon/actions/runs/47448461811): ShellCheck/Packager PASS and Frontend/Locale PASS; Rust/Clippy/tests and portability/package gates are still running. No qualification is claimed yet.
- The previous exact-head run `47447294930` passed formatting and Clippy but failed the unit-test run with stack overflow in `ai_doctor::tests::test_ai_doctor_v4_tool_calling_loop_and_redaction_against_mock_server` under `RUST_MIN_STACK=524288`.
- Fix commit `693d4140` heap-boxes the AI Doctor v4 analysis future in the public wrapper and direct test call sites. This reduces caller stack-frame pressure without increasing the 512 KiB limit or skipping the test.
- Keep #119 frozen until run `47448461811` is terminal; prior rapid pushes repeatedly cancelled the matrix.
