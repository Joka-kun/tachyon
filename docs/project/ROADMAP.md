# ROADMAP — Tachyon Fork

Last updated: 2026-12-05

> Action plan only. Exact SHAs and CI states live in PROJECT_STATUS.md; technical evidence and decisions in ENGINEERING_NOTES.md / ARCHITECTURE.md; deletion provenance in CLEANUP_AUDIT.md.

## Target architecture

- One Rust control-plane daemon and a separately managed, upstream-owned `tachyon-core` data plane.
- Native OpenWrt procd/UCI/ubus integration; retain Entware and firmware-specific boundaries.
- REST, UBUS, MCP and Telegram remain thin adapters over shared domain operations.
- One canonical state owner, one checked mutation/transaction path and one lifecycle owner for install, backup and rollback.
- Preserve config JSON, routing, DNS, WireGuard, firewall, UCI/LuCI batch apply, backup/rollback, upgrade and restart behavior.
- Prefer mature components when compatibility, security, target footprint and operational cost are demonstrated. No speculative frameworks, brokers, databases, microservices or second supervisors.
- No Tachyon Core changes or production router operations.

## P0 — stabilize the branch graph

1. **PR #99 is qualified on its exact head.** Head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run [47427285511](https://github.com/Joka-kun/tachyon/actions/runs/47427285511): 4/4 PASS, including Full/Light Rust, tests, service-probe, Pure-Rust/musl, MIPS32, cross-targets, ARMv6/ARMv7 and ARM64 package. Artifact `15893182138`; package payload identity, source/tested SHA binding, AArch64/static ELF checks and checksums passed. PR remains Draft/non-mergeable after retargeting.
2. **PR #138 is now code-only.** Previous head `b87645a3fa73eec425446de133386d70f4d93a3f`, run `47429563614`, passed 4/4. After that terminal success, the three duplicate docs files were removed from the feature branch. Current head: `1a2ba68751059175ce50a1cd9dbb81349d33be49`; compare to #99: 14 ahead / 0 behind, with only `src/config_gen.rs`, `src/store.rs` and `src/tg_bot/menus.rs` changed. New exact-head run [47432938522](https://github.com/Joka-kun/tachyon/actions/runs/47432938522) is in progress. Keep Draft until it passes.

3. **The #99 → #119 integration map is now known.** #99 targets #119 head `411f4d83271227398341a1663647505361e25280`; compare is diverged by 41/153 from merge base `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`. The earlier #125 branch is 149 commits ahead of the same merge base. Do not blind-rebase, merge or copy whole files.
4. **Port the #99 delta by ownership, not by file replacement.** Relative to #125, #99 has 41 unique commits. #99-only paths: `src/config_gen.rs`, `src/store.rs`, `src/tg_bot/menus.rs`. Shared paths requiring semantic merge: `src/tg_bot.rs`, `src/tg_bot/tests.rs`. #125-only paths include the CI workflow, API/MCP, diagnostics, UBUS and smart-detect work. Preserve both sides' behavior and tests.
5. **Reuse existing diagnostic snapshots.** PR #97 already implements Doctor/AI Doctor/FakeIP projections; #98 adds UBUS Leak Check projection; #100 adds API bootstrap projection. Their exact-head CI passed on older ancestry. Rebase/reconcile them after #119/#99 is stable; #97 and #98 overlap in `src/store.rs` and diagnostics, while #100 is isolated to `src/api.rs`. Do not reimplement these features.
6. **Keep one geo/sync implementation.** PR #119 head `411f4d83271227398341a1663647505361e25280` passed exact-head CI. PR #137 was closed without merge after verifying its geo/sync and platform boundaries are already present on #119, its Telegram observer/tests are covered by #99, its menu projection is older than #99, and its CI atomic exception is stale. The branch is retained for audit; no unique implementation was deleted.
7. Freeze new optimization branches. The repository has 59 open PRs and at least 100 listed branches. Close or consolidate a branch only after proving all unique changes are preserved.

## P1 — architecture and performance

- Telegram menu read paths at #99 head have zero full-store clones and zero full-`LiveTelemetry` clones. Twenty-three full-store clones remain only in checked mutation/transaction paths; preserve them until a delta-transaction design proves equivalent concurrency, persistence and rollback.
- Before changing those mutation candidates, close the stale-candidate race: menu candidates are cloned before `commit_lock`; `commit_transaction_boxed` serializes publication but does not compare an expected store generation/snapshot under the write lock. Add versioned candidates, audit all writers and test concurrent same-revision edits; validation/rollback alone does not prevent lost updates.
- PR #138 consolidates device snapshots, clones only `lan_devices` from live telemetry, and builds route/exclusion/label/button indexes in one pass. Preserve discovery fallback, registry overlays, live-MAC precedence, first-match routing, sorting and six-button truncation.
- Review whether list/WOL paths should pay to build detail-only exclusion/label/button indexes. Keep the simpler shared projection unless profiling shows material cost; no speedup is claimed from source reduction alone.
- Existing read-model implementations are already available on older branches: #97 (Doctor/AI Doctor/FakeIP), #98 (UBUS Leak Check) and #100 (API bootstrap). Reuse them after parent-first rebase; #97/#98 require one reconciled `src/store.rs`/diagnostics projection boundary. Keep populated parity fixtures and Core/filesystem awaits outside store guards.
- Split large modules only along cohesive ownership boundaries with explicit dependencies and characterization/golden tests. File length alone is not a reason to split.
- Build-versus-adopt candidates: official Rust `rmcp` behind the existing MCP adapter; `uhttpd-mod-ubus` only for the OpenWrt UBUS edge; native `ipkg-build`/`apk mkpkg` for archive assembly only. Require protocol/package parity, feature-minimal dependency trees, cross-target builds and measured binary/RAM/operational cost. Retain the current Tokio HTTP host and regex implementation until a replacement proves a net benefit.

## P2 — cleanup

- The latest audited qualification tree has 632 tracked blobs / 29,419,092 bytes. No new orphan was established; the only duplicate-content groups are active frontend/LuCI PO/POT locale mirrors.
- Preserve generated Full/Light assets, translations, tests, fixtures, screenshots, platform adapters, install scripts and package inputs.
- Keep only the proven cleanup set: obsolete compiled Russian `.lmo`, unreferenced README divider SVG and stale SFTP `.env.example`. `tmp_msg.txt` is legacy-`main` only.
- Delete only after checking source references, generators, tests, package consumers and runtime paths on the exact candidate commit.

## Acceptance

- Exact combined-head Full/Light formatting, Clippy, unit/integration tests and feature gates.
- Service-probe, Pure-Rust/musl audit, MIPS32 atomics and required cross-compilation.
- ARMv6/ARMv7 and ARM64 packages with exact source SHA, payload identity, ELF checks and verified checksums.
- Frontend/locale, ShellCheck, packager and service-hook checks.
- Golden/regression tests for config JSON, REST/UBUS/MCP, transactions, backup/rollback and restart recovery.
- Same-device A/B benchmarks with identical target, binary, Core, config, edition, workload and warm-up: CPU, allocations, RSS, lock wait/hold and p50/p95 latency.

## Safety

No merge, release, package promotion, install, deployment, router configuration change, service interruption, force-push, destructive history rewrite or Tachyon Core modification without separate explicit authorization. Never bypass a service-running or workspace-integrity hold.

## 2026-12-04 21:45 UTC — PR #99 retargeted to architecture stack #119

- PR #99 base is now `qualification/product-upstream-architecture-stack-20261204`, exact base head `411f4d83271227398341a1663647505361e25280` (PR #119). The PR head remains `4c5cb822391f2ab53b2caef223ab16d98bc49372`.
- Exact comparison #119 → #99 is `diverged`: #99 is 41 commits ahead and 153 behind; merge base is `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`. The current compare reports five changed paths: `src/config_gen.rs`, `src/store.rs`, `src/tg_bot.rs`, `src/tg_bot/menus.rs`, `src/tg_bot/tests.rs`.
- PR #119 remains Draft, clean/mergeable on #125 head `15877bf2b6f4e42f69e6080e60665ee2d5b862d0`; it contains an earlier #99 snapshot at `33e61a5`, plus the geo/synchronization architecture work. It does not contain the latest #99 head.
- #99 exact-head CI remains 4/4 PASS on `4c5cb822...`, but GitHub reports the retargeted PR dirty/non-mergeable. Do not merge or replace any of the five files wholesale.
- This is a real history reconciliation task: rebase/port the 41 unique commits onto #119 with symbol-level conflict resolution, preserving #119's geo/synchronization boundaries and the newer #99 telemetry/snapshot work. Re-run complete combined Full/Light and package qualification after the resulting head is created.
- PR #138 remains a child of #99 and must wait for the parent integration. Do not rebase #138 independently onto #119 or create another branch.

## 2026-12-04 21:47 UTC — conflict map for #99 onto #119

- PR #119's own diff changes `src/config_gen.rs`, `src/store.rs` and `src/tg_bot/menus.rs`; it also adds `src/geo.rs` and `src/sync_primitives.rs` and adjusts platform/main/CI wiring.
- PR #99's diff against #119 changes five files. The highest-risk overlap is `src/tg_bot/menus.rs`: both sides touch the schedule-entry/helper region near the top and server-client/guest/parental view code. `src/store.rs` and `src/config_gen.rs` also need semantic review even where Git can apply hunks cleanly.
- #99-only paths in this compare are `src/tg_bot.rs` and `src/tg_bot/tests.rs`; #119-only additions/boundaries `geo.rs` and `sync_primitives.rs` must be preserved.
- Reconcile from merge base `33e61a5` using function-level conflict resolution; verify each shared helper's callers and feature gates. Do not copy entire `menus.rs`, `store.rs` or `config_gen.rs` from either branch.

## 2026-12-04 21:48 UTC — range-diff and snapshot reuse map

- Against common ancestor `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, #99 contributes 41 commits and #125 contributes 149. #99 changes five paths; #125 changes eleven. Their only overlapping paths are `src/tg_bot.rs` and `src/tg_bot/tests.rs`.
- #99-only paths are `src/config_gen.rs`, `src/store.rs` and `src/tg_bot/menus.rs`. #125-only paths are `.github/workflows/ci.yml`, `.gitignore`, `src/ai_doctor.rs`, `src/api.rs`, `src/crypto_gen.rs`, `src/diagnostics.rs`, `src/mcp.rs`, `src/smart_detect.rs` and `src/ubus_bridge.rs`.
- The 41-commit #99 delta contains Telegram event-polling/notification-policy changes, section/source/server/device/guest projections, ordered HashSet deduplication, detached server-subscription export, and Core-config projection parity. The two overlapping Telegram files need symbol-level conflict resolution; preserve notification ordering/quiet-hours, event dedupe, view ordering/fallbacks and transaction semantics.
- #97/#98/#100 are sibling read-model branches on older ancestry. #97 changes diagnostics/store; #98 changes diagnostics/store/UBUS; #100 changes API only. #97/#98 share a store-projection concern and must not both introduce competing `projection_base`/empty-store implementations. Their old-parent CI passes are not qualification of a #119-based combined head.
- No source branch was created or rebased during this mapping. The next code operation remains a controlled parent-first port followed by full exact-head CI; no merge or promotion.
## 2026-12-04 21:50 UTC — #138 Rust and ARMv6/ARMv7 gates complete

- Exact-head run `47429563614` on #138 head `b87645a3fa73eec425446de133386d70f4d93a3f`: ShellCheck/Packager, Frontend/Locale and the complete Rust job are PASS. Rust job steps include formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl audit, MIPS32, musl cross-targets and ARMv6/ARMv7 release package build.
- The separate qualified ARM64 package job `145388809171` is running. Exact source identity and native-architecture checks passed; package build and ELF/artifact evidence remain pending.
- Keep #138 Draft. Parent #99 is retargeted to #119 but remains diverged and dirty (41 ahead / 153 behind from merge base `33e61a5`). Complete parent integration before rebasing this child.


## 2026-12-04 21:55 UTC — #138 artifact and integration review

- Previous code-bearing #138 head `b87645a3fa73eec425446de133386d70f4d93a3f` passed exact-head run `47429563614` 4/4. ARM64 artifact `15894500279` independently verified: source/tested SHA binding, AArch64 static ELF, APK/IPK embedded binary equality and SHA256SUMS all pass.
- After that terminal run, the three duplicate docs were removed from the feature branch. Current head `1a2ba68751059175ce50a1cd9dbb81349d33be49` has the same blob SHAs for `config_gen.rs`, `store.rs` and `tg_bot/menus.rs`; new exact-head run `47432938522` is still in progress. Do not treat the prior artifact as exact-source evidence for the new commit until this rerun completes.
- PR #119 is the canonical geo/sync implementation: its six source extraction files are byte-identical to the closed #137 branch, and #119 passed 4/4 while #137's remaining differences are CI/.gitignore only. Keep #137 closed.
- The #99 → #119 graph remains diverged (41/153 from `33e61a5`). #99's 41 unique commits touch five files; three are shared high-risk files (`tg_bot.rs`, `tg_bot/menus.rs`, `tg_bot/tests.rs`), while `config_gen.rs` and `store.rs` are #99-only in that compare. Preserve #119's additional architecture work and port #99 by symbol/contract, not whole-file replacement.
- Static menu scan: #125 has 41 full-store and 10 full-live clone sites; #119 has 39 and 10; #99 has 23 full-store clones (all checked mutations) and zero full-live clones. This is source-level evidence, not a runtime benchmark.
- #99's observer avoids full clones by holding data/live read guards across synchronous notification derivation; Core, certificate and outbox I/O occur after release. #119 uses a detached observer projection. Compare allocation cost against lock wait/hold time before choosing the combined observer design.
