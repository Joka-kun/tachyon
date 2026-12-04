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

1. **PR #99 is qualified on its exact head.** Head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run [47427285511](https://github.com/Joka-kun/tachyon/actions/runs/47427285511): 4/4 PASS, including Full/Light Rust, tests, service-probe, Pure-Rust/musl, MIPS32, cross-targets, ARMv6/ARMv7 and ARM64 package. Artifact `15893182138`; package payload identity, source/tested SHA binding, AArch64/static ELF checks and checksums passed. PR remains Draft/non-mergeable because its base graph is stale.
2. **PR #138 is the current child.** Head `b87645a3fa73eec425446de133386d70f4d93a3f`, run [47429563614](https://github.com/Joka-kun/tachyon/actions/runs/47429563614): ShellCheck, Frontend/Locale, formatting, Clippy, tests, service-probe, Pure-Rust, MIPS32 and musl cross-targets passed; ARMv6/ARMv7 packaging is running. Keep Draft until ARM and package provenance complete. Its three documentation files duplicate the canonical PR #42 docs; remove that overlap only after this run finishes, then rerun exact-head CI.
3. **Reconcile #99 with the qualified integration stack.** PR #105 head `253032fbdacc70ab12dbe6ed0c033445e6a90250` passed 4/4 including ARM64. PR #125 head `15877bf2b6f4e42f69e6080e60665ee2d5b862d0` passed 4/4 but contains an earlier #99 parent (`33e61a5`). Current #99 and #125 diverge by 41/149 commits. Use range-diff and source/side-effect mapping; do not blind-rebase, merge or copy whole files.
4. **Reconcile the #99 base branch.** Its base branch has advanced to `a94878361b84fc7bdbdaf034598db48d64acafb6`; compared with #99, the refs diverge 92/103 from merge base `d38745b`. This is a branch-graph problem, not permission to force-push or rewrite history.
5. **Choose one geo/sync implementation.** PR #119 head `411f4d83271227398341a1663647505361e25280` passed its exact-head run but uses an older #125/#99 parent. PR #137 head `7914893e994a650a86d9fbc041d4fcf270469a5a` is based on stale #99 head `30b46bf` and failed compilation against stale APIs/fixtures. Compare the unique source delta, select one canonical implementation and port it after the parent is stable.
6. Freeze new optimization branches. The repository has 59 open PRs and at least 100 listed branches. Close or consolidate a branch only after proving all unique changes are preserved.

## P1 — architecture and performance

- Telegram menu read paths at #99 head have zero full-store clones and zero full-`LiveTelemetry` clones. Twenty-three full-store clones remain only in checked mutation/transaction paths; preserve them until a delta-transaction design proves equivalent concurrency, persistence and rollback.
- Before changing those mutation candidates, close the stale-candidate race: menu candidates are cloned before `commit_lock`; `commit_transaction_boxed` serializes publication but does not compare an expected store generation/snapshot under the write lock. Add versioned candidates, audit all writers and test concurrent same-revision edits; validation/rollback alone does not prevent lost updates.
- PR #138 consolidates device snapshots, clones only `lan_devices` from live telemetry, and builds route/exclusion/label/button indexes in one pass. Preserve discovery fallback, registry overlays, live-MAC precedence, first-match routing, sorting and six-button truncation.
- Review whether list/WOL paths should pay to build detail-only exclusion/label/button indexes. Keep the simpler shared projection unless profiling shows material cost; no speedup is claimed from source reduction alone.
- Next bounded read-model candidates: AI Doctor and FakeIP probe. Audit every consumed field, use populated parity fixtures and keep Core/filesystem awaits outside store guards.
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
