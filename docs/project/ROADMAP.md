# ROADMAP — Tachyon Fork

Last updated: 2026-12-04 (UTC checkpoint; exact live status is in PROJECT_STATUS.md)

> This is the current execution plan, not an append-only activity log. Live branch heads and CI belong in [PROJECT_STATUS.md](PROJECT_STATUS.md); technical evidence and decisions belong in [ENGINEERING_NOTES.md](ENGINEERING_NOTES.md); deletion provenance belongs in [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md). Recheck exact refs before every rebase, merge or promotion.

## Current execution checkpoint — 2026-12-04

This block is the live plan checkpoint; older timestamped entries below are retained as history and must not override these current refs.

- **Parent PR #99:** head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, base `d38745b49600e9b88c718caaaae4d6425ba86c6a`, exact-head run `47427285511`. Frontend/Locale, ShellCheck/Packager, rustfmt, Full/Light Clippy and tests, service-probe prerequisites, Pure-Rust/musl audit, MIPS32 atomic check and musl cross-targets have passed. The real ARMv6/ARMv7 package job was still running at the last live check. GitHub reports the PR as Draft and not mergeable; do not promote it yet.
- **Child PR #138:** head `b87645a3fa73eec425446de133386d70f4d93a3f`, based on #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, exact-head run `47429563614`. Frontend/Locale and ShellCheck/Packager passed; the Rust job was running unit tests and the package gate had not yet reported. Keep Draft and do not commit to this branch while CI is running. The earlier run `47427541248` failed rustfmt on superseded head `43c9957`; it does not qualify or invalidate the current head.
- **Architecture child PR #137:** head `7914893e994a650a86d9fbc041d4fcf270469a5a`, still based on old #99 head `30b46bf`; run `47426566459` failed Clippy/compilation because the branch references parent APIs and test shapes absent from that stale base. Do not rebase or merge until #99/#138 stabilize; preserve its geo/synchronization changes for later reconciliation.
- **Documentation source:** PR #42, branch `docs/project-source-of-truth-20261204`, head `76c621b1c7af390155b1f53001c3e03d23f70474`, remains open and unmerged. Continue updating this canonical documentation branch rather than maintaining parallel Library copies.
- Freeze new product/optimization branches and avoid commits to branches with active CI. No merge, package promotion, release, router configuration change, install, service restart or deployment is authorized by this work session.

## Product and architecture target

- Keep one Rust control-plane daemon and the separately managed upstream `tachyon-core` data plane.
- Use native OpenWrt procd/UCI/ubus integration and retain the Entware init boundary.
- Keep REST, UBUS, MCP and Telegram as thin adapters over shared domain operations.
- Preserve one canonical state owner, checked mutation transactions and one lifecycle owner for install, backup and rollback.
- Preserve config JSON, routing, DNS, WireGuard, firewall, UCI/LuCI batch-edit/apply, external UCI-change detection, backup/rollback and restart semantics.
- Do not add microservices, a database, broker, second supervisor, web framework or speculative abstraction. Do not modify upstream Tachyon Core.
- Prefer mature existing components only when compatibility, security, target footprint and operational cost are demonstrated.

## P0 — qualify and reconcile the branch graph

1. **PR #99 exact-head qualification is complete.** Exact head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run `47427285511`: all four jobs PASS, including Frontend/Locale, ShellCheck/Packager, Full/Light Rust checks, unit tests, service-probe prerequisites, Pure-Rust musl audit, MIPS32, musl cross-targets, ARMv6/ARMv7 and the separate ARM64 package. Preserve this tested SHA. The PR remains Draft and not mergeable because its base graph is stale; reconcile ancestry before integration or more source changes.
2. **Qualify PR #138 as a child of #99.** Current head `b87645a3fa73eec425446de133386d70f4d93a3f`, run `47429563614`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl audit and MIPS32 passed; musl cross-compilation is in progress and ARMv6/ARMv7 plus package gates remain. Keep Draft until the exact current head completes every gate. Its current diff also contains three project documentation files; keep documentation ownership in PR #42 and resolve this scope overlap before promotion.
3. **Reconcile #99 with the qualified integration stack.** PR #105 head `253032fbdacc70ab12dbe6ed0c033445e6a90250` passed its four qualification jobs, including ARM64 packaging. PR #125 head `15877bf2b6f4e42f69e6080e60665ee2d5b862d0` is based on #105 but contains an earlier #99 parent. Current #99 and #125 share ancestor `33e61a5d2216928c8a23617a5a1142f6dcdb5e55` and have diverged: #99 is 41 commits ahead and 149 behind #125. Do not blindly rebase, cherry-pick or merge. Map the 41 unique commits, overlapping files and side effects first, then build one parent-first qualification stack.
4. **Reconcile the original #99 base.** Its base branch has advanced to `a94878361b84fc7bdbdaf034598db48d64acafb6`; compared with #99 head `4c5cb82`, the refs diverge 92 commits ahead / 103 behind from merge base `d38745b49600e9b88c718caaaae4d6425ba86c6a`. This is a branch-graph issue, not permission to force-push or rewrite history.
5. **Rebase PR #137 only after the parent stack is stable.** Current head `7914893e994a650a86d9fbc041d4fcf270469a5a` is based on the superseded #99 head `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef`; run `47426566459` failed Clippy on stale API/test assumptions. Rebase once onto the reconciled parent and rerun exact-head CI.
6. Freeze new optimization branches while this graph is unresolved. Close a superseded PR only after verifying that all unique changes are retained. Keep qualification PRs Draft until combined ancestry, review and CI are complete.

## P1 — architecture and performance

- **Telegram read models:** at #99 head `4c5cb82`, the menu inventory is 23 full-store clones, all in checked mutation/transaction paths (21 regular and 2 device transactions), zero read-only full-store clones and zero full-`LiveTelemetry` clones. Keep transaction snapshots until a separately designed delta-transaction path proves equivalent validation, persistence and rollback behavior.
- **Device projection (#138):** consolidate registry, route, exclusion and section-display inputs into one detached projection. Clone only the LAN-device vector under its short read lock and move it into the collector. Verify discovery fallback, registry overlays, first-match route precedence, sorting, pagination and callback output parity.
- **Geo and synchronization (#137):** isolate portable country detection and atomic compatibility in neutral modules, removing the `store -> config_gen` and `platform -> store` dependency edges while preserving compatibility re-exports and MIPS32 behavior.
- **Next read paths:** narrow AI Doctor and FakeIP probe inputs only after auditing every consumed field, adding non-empty parity fixtures and proving that Core/filesystem awaits occur outside store guards.
- **Module boundaries:** split large modules only along cohesive ownership boundaries with explicit dependencies and characterization/golden tests. Continue protocol parser and UBUS adapter extraction where callers and side effects are mapped. File length alone is not a reason to split.
- **Build-versus-adopt:** keep the official Rust `rmcp` SDK as an evaluation candidate behind the existing MCP boundary. Adoption requires protocol parity, a feature-minimal dependency tree, cross-target builds and measured binary/RAM impact. Keep the current Tokio HTTP path and regex implementation until a replacement has a demonstrated net benefit. `uhttpd-mod-ubus` is an OpenWrt UBUS edge, not a replacement for LuCI, REST and MCP. Evaluate `apk mkpkg` against exact package/install parity before replacing the current packager.
- Do not claim a runtime speedup from source size, clone counts or algorithmic complexity alone. Benchmark the same target device and workload before and after the integrated change.

## P2 — cleanup and maintainability

- The latest exact cleanup tree at #99 head has 632 tracked blobs / 29,419,092 bytes. The only duplicate-content groups are active frontend/LuCI PO/POT locale mirrors. No additional orphan is established.
- Retain locale catalogs, screenshots, generated Full/Light assets, fixtures, contracts, package/build scripts and OpenWrt/Entware integration files.
- Remove a file only after checking tracked references, generators, tests, package inputs, install/uninstall scripts and runtime consumers on the exact candidate commit. No bulk deletion by age, basename or size.
- Keep deletion evidence in [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Acceptance gates

- Exact-head Full and Light formatting, Clippy and unit tests.
- Service-probe prerequisites, Pure-Rust musl dependency audit, MIPS32 atomic compatibility and all required cross-compilation targets.
- ARMv6/ARMv7 and ARM64 package builds with source SHA, tested SHA, ELF architecture, payload identity and checksum provenance.
- Frontend/locale, ShellCheck, package-builder and service-hook checks.
- Regression/golden tests for config JSON, REST/UBUS/MCP contracts, transactions, backup/rollback and restart recovery.
- Same-device before/after measurements using the same binary configuration, Core version, config, edition, workload and warm-up: CPU, RSS, allocations, lock wait/hold and p50/p95 latency.

## Safety boundary

No upstream Core changes, production router writes, service restarts, package installation, release, promotion, deployment, force-push or destructive history rewrite without explicit authorization. Never bypass a service-running or workspace-integrity hold to make a test pass.


## 2026-12-04 21:32 UTC — Telegram device projection r6 and exact-head CI correction

### Exact-head evidence

- Parent PR #99 remains at `4c5cb822391f2ab53b2caef223ab16d98bc49372`, base `qualification/product-upstream-background-snapshot-optimizations-20261204` at `d38745b49600e9b88c718caaaae4d6425ba86c6a`. Exact-head run `47427285511`: Frontend/Locale, ShellCheck/Packager, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl audit, MIPS32 atomic compatibility, musl cross-compilation and ARMv6/ARMv7 package build PASS. The separate qualified ARM64 package job is still running; PR #99 remains Draft and GitHub reports its stale base as dirty/non-mergeable.
- Device projection PR #138 is now at exact head `b87645a3fa73eec425446de133386d70f4d93a3f`, based directly on #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372`. Current exact-head run `47429563614`: ShellCheck/Packager, Frontend/Locale, rustfmt and Clippy PASS; unit tests are running; service-probe, Pure-Rust/musl, MIPS32, cross-target and ARM package gates have not completed. Keep Draft.
- The previous #138 run `47428938178` failed Clippy on `field_reassign_with_default` in the Core projection parity fixture. Commit `b87645a3fa73eec425446de133386d70f4d93a3f` fixes the fixture with struct-update initialization. The new exact-head run, not the failed predecessor, is the qualification candidate.

### Device projection review

- PR #138 consolidates the Telegram LAN-device collection and detail-view read models into one `DeviceCollectionSnapshot`.
- The snapshot copies only the registry fields consumed by rendering, builds first-match route-by-IP, exclusions, section labels and the first six section buttons in one pass, and receives only the owned `live.lan_devices` vector after the store read guard is released.
- Existing route precedence, registry overlay, live-MAC precedence, registry-only devices, sorting, exclusion display and six-button truncation are covered by focused regression tests.
- The two state-changing device handlers retain their full checked mutation candidates; do not replace them with a read-only projection.
- Review trade-off: collection-only paths (device list and Wake-on-LAN) now also construct detail-only exclusion/label/button indexes. This may be acceptable for the simpler shared model, but it is additional work on those paths. Keep it as a benchmark/review question; do not claim a runtime win from fewer structs or source lines.
- The Core config projection now copies only `telegram.bot_proxy_section`, not bot credentials or other Telegram state. The parity fixture populates the retained config collections and checks full-vs-projected compiler output.

### Branch and documentation control

- #99 is still dirty against its recorded base; #138 is mergeable but unstable and depends on #99. #137 remains dirty on an older #99 parent; #119 remains an integration candidate based on an earlier #99 parent. Green sibling jobs do not qualify a combined head.
- Freeze new optimization branches and avoid force-push/rebase churn until the parent DAG is reconciled. Do not merge, promote, release, install or deploy.
- PR #42 on `docs/project-source-of-truth-20261204` remains the canonical engineering-documentation migration. PR #138 currently carries separate copies of ROADMAP, PROJECT_STATUS and ENGINEERING_NOTES because its code base predates the docs migration; reconcile those copies into the canonical documentation path rather than maintaining two independent sources.

### Next execution order

1. Preserve PR #99 run `47427285511` as 4/4 qualified at exact head `4c5cb82`; reconcile its base before integration. Continue PR #138 run `47429563614` from its current cross-compilation stage through ARM and package provenance.
2. Reconcile #99 parent-first with the qualified #91/#96 stack; then port/rebase #138 and rerun combined exact-head Full/Light, target and package gates.
3. Consolidate duplicate documentation copies when the branch bases are reconciled.
4. After the branch graph is stable, review the remaining full-store read clones in AI Doctor and FakeIP diagnostics as bounded projection candidates; preserve all checked mutation snapshots.
5. Benchmark on the same target device before reporting CPU, allocation, RSS, lock or latency improvements.

No additional file deletion is justified by this pass. No Tachyon Core, router, DNS, WireGuard, firewall, service, package-promotion or deployment changes.


## 2026-12-04 21:38 UTC — exact-head qualification refresh

- PR #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run `47427285511`: all four jobs completed SUCCESS, including the independent ARM64 package job. This qualifies that exact branch head only; it does not resolve the stale/diverged PR base or qualify a combined stack.
- PR #138 head `b87645a3fa73eec425446de133386d70f4d93a3f`, run `47429563614`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl audit and MIPS32 passed. Musl cross-compilation is in progress; ARMv6/ARMv7 and package provenance remain pending.
- PR #42's self-updating documentation branch remains the canonical documentation path; use the live PR metadata for its current head SHA. PR #138 still carries duplicate documentation files in its diff.
- No merge, rebase, file deletion, package promotion, install, router change or deployment was performed.

## 2026-12-04 21:38 UTC — parent #99 exact-head qualification completed

- PR #99 exact head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run `47427285511`, is now **4/4 PASS**. Frontend/Locale, ShellCheck/Packager, rustfmt, Full/Light Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit, MIPS32 atomic compatibility, musl cross-compilation, ARMv6/ARMv7 package build and qualified ARM64 package all completed successfully.
- Qualified ARM64 artifact: `15893182138`, `product-openwrt-aarch64-2.0.0-ci-4c5cb822391f2ab53b2caef223ab16d98bc49372` (8,392,527 bytes). CI completed source-identity, native-architecture and package/ELF evidence steps before upload.
- This is exact-head qualification only. PR #99 remains Draft and GitHub reports `mergeable=false / dirty` because its base is still `d38745b49600e9b88c718caaaae4d6425ba86c6a`. Do not merge or infer that the parent DAG is reconciled.
- PR #138 remains at `b87645a3fa73eec425446de133386d70f4d93a3f`, run `47429563614`: formatting, Clippy, tests, service-probe, Pure-Rust/musl audit, MIPS32 and musl cross-targets PASS; ARMv6/ARMv7 package build is running. Keep Draft until the final package gate and artifact evidence finish.
- Next: reconcile #99 parent-first with the qualified #91/#96 combined stack, then rebase/port #138 onto the reconciled parent and run combined exact-head CI. No force-push, merge, package promotion, install or deployment.


## 2026-12-04 — current Tachyon device projection and diagnostics audit

- Parent #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372`; run `47427285511` passed the Rust, Full/Light, service-probe, Pure-Rust/musl, MIPS32 and cross-target gates. ARMv6/ARMv7 package build was still in progress at the last live check.
- Child #138 head `b87645a3fa73eec425446de133386d70f4d93a3f`; run `47429563614`: Frontend/Locale and ShellCheck/Packager passed; Rust unit tests were in progress. Earlier rustfmt failure was on superseded head `43c9957`.
- The current source narrows the Core-config projection to `telegram.bot_proxy_section` only. Device collection uses one `DeviceCollectionSnapshot` and preserves route precedence, registry overlays, sorting, exclusions and the six-section display limit.
- Static audit found next bounded clone-reduction candidates in `run_ai_doctor_with_core`, `run_fakeip_probe` and `run_leak_check`; the larger `build_doctor_report` snapshot requires a separate field/side-effect audit.
- No new tracked deletion candidate was proven. No file was deleted, moved or archived; no runtime benchmark, merge, package promotion or deployment was performed.

## 2026-12-04 21:43 UTC — package qualification progress and exact tree audit

- Parent #99 remains fully qualified: exact head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run `47427285511`, 4/4 PASS including the qualified ARM64 package artifact `15893182138`. Its GitHub base state remains dirty/non-mergeable; do not merge.
- Child #138 exact head `b87645a3fa73eec425446de133386d70f4d93a3f`, run `47429563614`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl audit, MIPS32 and musl cross-compilation PASS. ARMv6/ARMv7 package build is still running; artifact checks are pending.
- Exact recursive Git tree audit (not truncated): #99 has 632 blobs / 29,419,092 bytes; #138 has 635 blobs / 30,047,260 bytes. Path-set comparison shows exactly three added files and no removals: `docs/project/ENGINEERING_NOTES.md`, `docs/project/PROJECT_STATUS.md`, `docs/project/ROADMAP.md`. No tmp/temp/backup/cache/dist/build-output/log/swap/orig/reject paths were found.
- These three files are duplicate documentation copies relative to canonical PR #42. Do not delete them before the branch is rebased; after the canonical documentation base is inherited, remove the redundant copies from the code PR and rerun exact-head CI.
- No further safe source-file deletion is established. Keep generated assets, locale mirrors, test fixtures and package inputs.
