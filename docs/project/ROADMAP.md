# Tachyon Fork — Roadmap

Last updated: 2026-12-05 (UTC)

## Mission

Keep the Tachyon 2.0 fork small, reliable, easy to update and inexpensive to maintain. Preserve essential behavior while removing avoidable copies, duplicate implementations, unnecessary dependencies and unneeded operational layers.

The source repository and exact branch commits are authoritative. Documentation, PR descriptions and previous design decisions are hypotheses until checked against the actual source.
- The installed HomeLab deployment is not the architectural source of truth; the target is our own Tachyon system, derived from this repository/upstream and independently verified.

## Guardrails

- Work only in Joka-kun/tachyon; do not push fork changes to Dushnilin/tachyon.
- Do not modify or rebuild Tachyon Core as part of this project.
- Do not install, deploy, restart services, or change the working router.
- Keep source changes on isolated qualification branches and Draft PRs until exact-head checks pass.
- Preserve Full/Light behavior, API/schema compatibility, platform support and upstream syncability.
- Delete files only after source references, generators, build scripts, packaging, CI, docs, tests and downstream ownership have been checked.
- Prefer Rust standard library, existing OpenWrt mechanisms and maintained upstream components. Add dependencies only for a demonstrated need.
- Do not claim performance gains without matched-device latency, CPU, RSS, allocation and lock measurements.
- Never merge a stale branch solely because GitHub reports it mergeable; compare its exact parent and file-level diff first.
- Keep one canonical implementation for each behavior. Close or supersede duplicate candidate PRs rather than retaining competing implementations.

## Current baseline

- Repository: Joka-kun/tachyon; upstream: Dushnilin/tachyon.
- Active architecture parent: PR #119, branch `qualification/product-upstream-architecture-stack-20261204`.
- Current parent HEAD: `e3a85107fab63ae4a9b634c5e530ef191bdbb419`. PR #119 remains Draft and unmerged.
- Parent stack: PR #119 is based on PR #125 HEAD `15877bf2b6f4e42f69e6080e60665ee2d5b862d0`; PR #125 is based on the standalone branch `qualification/product-upstream-snapshot-stack-20261204` at `253032fbdacc70ab12dbe6ed0c033445e6a90250`. No open PR currently maps to that base branch; its ref currently matches PR #125's base.
- Downstream PR #99 is not included in this parent qualification: its head is `4c5cb822391f2ab53b2caef223ab16d98bc49372`, its base metadata still points to old #119 head `411f4d83271227398341a1663647505361e25280`, and comparison against current #119 HEAD e3a851 shows 41 commits ahead / 223 behind. Reconcile it only after the #125 → #119 parent stack is explicitly promoted; do not force-rebase it now.
- Latest exact-head CI run observed: [47448913835](https://github.com/Joka-kun/tachyon/actions/runs/47448913835) completed successfully, including Frontend/Locale, ShellCheck/Packager, Full/Light formatting, Clippy and tests, Pure-Rust audit, MIPS32 compatibility, musl cross-compilation, ARMv6/ARMv7 release builds and qualified ARM64 package artifact upload. A later rerun on the same HEAD was cancelled; the completed successful run qualifies only parent HEAD e3a8510.
- Earlier run [47447294930](https://github.com/Joka-kun/tachyon/actions/runs/47447294930) exposed an AI Doctor tool-loop stack overflow after Clippy and test compilation passed. The current parent heap-boxes the provider future at production and test entry points; the latest run is checking that correction.
- Earlier run [47446435514](https://github.com/Joka-kun/tachyon/actions/runs/47446435514) exposed missing blocking Store helpers in synchronous test fixtures. The parent now retains those helpers only under `#[cfg(test)]`.
- The Rust application is a Rust 2024 single-binary executable with default Full and optional Light configurations.
- Nine direct Cargo dependencies: anyhow, base64, num-bigint, rand, serde, serde_json, sha2, tokio and x25519-dalek.
- Cargo.lock contains 56 package records and two locked syn major versions (2.0.119 and 3.0.10). This is a transitive version split, not proof of an unnecessary dependency; trace consumers before attempting deduplication.
- The recursive source tree contains 637 tracked files, including 34 Rust and 373 TypeScript/TSX files. Do not equate file count with removable clutter.
- AppState separates persistent RouterStoreData and volatile LiveTelemetry behind versioned async locks.
- Large source files remain concentrated in config_gen.rs (39,075 lines), ubus_bridge.rs (24,020), store.rs (16,670), diagnostics.rs (14,436), core_mgr.rs (12,161) and net_stack.rs (10,770). Size is a reviewability signal, not a reason to split without a cohesive boundary.
- Canonical engineering documents live under `docs/project/`; user documentation under `docs/ru` and `docs/en` remains separate.

## Current optimization stack

### Parent — PR #119

- Integrated architecture qualification for geo and synchronization boundaries, followed by telemetry, diagnostics and compact Telegram device read models.
- The parent includes compact DeviceViewEntry projections, observer store snapshot/policy separation, reusable diagnostic projections, UBUS leak-check settings projection and shared Core configuration projection.
- Structural clone-count reductions are source observations only; they are not runtime speedup measurements.
- Do not merge or promote the parent until exact-head Full/Light checks, tests, portability and package provenance all pass.

### Active source candidates

| PR | Area | Current scope | Qualification / dependency |
|---|---|---|---|
| #182 | Lazy Store snapshot in component CLI dispatch | Dispatch component commands that do not need RouterStoreData before cloning the full store; preserve snapshot fallback for commands that do need it | Exact-head CI run [47450522505](https://github.com/Joka-kun/tachyon/actions/runs/47450522505) passed Frontend/Locale, ShellCheck, Rust tests, Pure-Rust audit and ARM64 package qualification |
| #186 | Streaming snapshot metadata listing | Parse native snapshot metadata without materializing large store/config payloads; use a streaming MapAccess visitor for direct and wrapped profiles; retain legacy compatibility parser | Exact-head run 47452570319 passed Frontend/Locale, ShellCheck, Full/Light format, Clippy, tests (including 4 MiB allocation guard), Pure-Rust, MIPS32, musl, ARMv6/ARMv7 and ARM64 package qualification |
| #170 | Test-only Store lock accessor visibility | Keep blocking_read/write behind cfg(test) and narrow to pub(crate) | Exact-head run 47451615016 completed successfully across Frontend/Locale, ShellCheck/Packager, Full/Light formatting, Clippy, unit tests, Pure-Rust, MIPS32, musl cross-compilation, ARMv6/ARMv7 and ARM64 package artifact upload |
| #183 | Iterative JSON redaction | Use an explicit work stack for in-place redaction and redact AI Doctor's owned context without a second full-tree copy | Independent hardening, not the AI Doctor future-stack fix; exact-head run 47453039003 passed Frontend/Locale, ShellCheck, Full/Light format, Clippy, tests (including deep nesting), Pure-Rust, MIPS32, musl, ARMv6/ARMv7 and ARM64 package qualification |
| #178 | Config-validation settings projection | Copy only the 79 settings fields read by config validation/compilation from the 229-field `GlobalSettings` | Exact-head run 47454133408 passed all four jobs; Draft pending review and same-device benchmark |
| #180 | Serialized JSON/UCI mirror publication | Per-AppState publication gate, latest committed Store snapshot, generation-ordered section seeds, current-store merge, publish caches/files after releasing Store guard | Current head `9a43cc0a`; run 47493164101 is queued. Seed generations are now reissued under mirror+commit gates and pending seeds are retained until publish returns; deterministic rollback and direct partial-writer merge tests remain required |
| #190 | LAN client read projection | Capture bypass IPs into a HashSet, release Store guard before DHCP/ARP/Keenetic discovery, classify with average O(1) lookup | Exact-head run 47454064849: Frontend/Locale and ShellCheck passed; Rust qualification is in progress at ARMv6/ARMv7 package build, ARM64 pending |
| #202 | UBUS Clash lookup projection and lock scope | Copy only sections, outbound sources, balancers and outbound groups; release the group-latency read guard before Core I/O | Head `f33a4360`; Frontend/Locale and ShellCheck passed; Rust qualification is running (47492389203) |
| #204 | Async lock lifetime follow-up | Release Store read lock before Telegram Core child checks and LiveTelemetry write lock between batch probe completions | Stacked on #202 at `f33a4360`; run 47492485775 is in progress |
| #205 | REST response lock scope | Build owned response values under read guards, then write to the client socket after release | Independent on parent `e3a85107`; ShellCheck passed, Frontend/Locale running (47492623083) |
| #206 | Config-plan reference indexes | Reuse the source ID map and replace repeated outbound-group/balancer vector scans with borrowed HashMap indexes; preserve duplicate-ID semantics | Current head `eb0235fd`; exact-head run 47493218783 is in progress after fixing two Clippy needless-lifetime findings; #199 was closed because its branch prefix did not trigger the configured qualification workflow |
| #196 | Flow-offload quick-fix projection | Capture a narrow FlowOffloadGuardSnapshot and release Store locks before probes, filesystem and nftables work | Exact-head run 47454612679 passed all jobs including ARM64 package qualification; supersedes stale #148 |
| #156 | Telegram observer ring | Reduce observer-ring scans and full-ring clones | Recheck event ordering, notification behavior, bounded memory and Store-before-Live lock order |
| #198 | Subscription refresh | Guard stale refresh commits, move retry-state updates after successful application and keep Store/mirror ordering coherent | Current head `26d87573`; run 47491986574 failed Clippy due stale mirror-parent API drift. Whole-Store revision check in memory-only path is under review because source fingerprint already provides a narrower conflict boundary |
| #200 / #201 | API source-save and panel-auth concurrency | Capture source-save revision before async parsing; use a field-scoped auth snapshot with compare-and-apply and rollback | Current heads `b0db9d3a` / `ae6f737d`; runs 47492478293 / 47492825974 are in progress; Clippy now passes on #201 after wiring the scoped auth helper into the update handler |
| #181 | Node-status read projection | Copy only outbound sources and required telemetry for the nodes report | Exact-head run 47450409223 passed; retain Draft pending parent integration |

All candidates remain isolated. A green run on an older base is historical evidence only. Reconcile each branch with the exact current parent before promotion; do not integrate overlapping implementations independently.

## Prioritized next steps

### P0 — Stabilize the integration parent

- [x] Complete exact-head CI run 47448913835 on `e3a85107fab63ae4a9b634c5e530ef191bdbb419`.
- [x] Pass Full and Light formatting, Clippy and unit tests.
- [x] Pass Pure-Rust dependency audit, MIPS32 atomic compatibility, supported musl cross-compilation, ARM package checks and artifact provenance.
- [x] Pass the AI Doctor provider/tool-loop test on the qualified parent stack; do not increase RUST_MIN_STACK or skip the test to hide a regression.
- [ ] Keep PR #119 Draft until final review and explicit merge authorization.

### P1 — Reconcile independent optimizations

- [x] Reconcile #182 on the current parent; verify every component command alias and the store-required classification. Exact-head CI run 47450522505 passed, including ARM64 package qualification.
- [x] Qualify #186's streaming envelope and 4 MiB allocation regression (direct/wrapped reads each below 512 KiB); exact-head CI passed all jobs including ARM64. Keep Draft pending integration review.
- [x] Qualify #183's iterative in-place redaction; parity/deep-nesting tests and all exact-head CI jobs including ARM64 passed. Keep Draft pending integration review; treat it as independent redaction hardening, not as the already-resolved AI Doctor future-stack fix.
- [x] Rebase #170 on the qualified parent; exact-head run 47451615016 passed every CI job, including ARM64 package artifact upload. Keep the production StoreDataLock interface async-only.
- [ ] Qualify #200's pre-parse source-save revision guard and #201's field-scoped panel-auth compare-and-apply; then close stale #154/#161 only after replacements pass exact-head CI.
- [ ] Resolve #198's whole-Store versus source-scoped conflict policy with a targeted race test; rebase it onto the current #180 head after mirror-parent APIs stabilize. Do not reject unrelated Store writes without a demonstrated invariant.
- [ ] Qualify #180's serialized publisher on its exact head; verify REST/UBUS/CoreManager/startup/Telegram call sites, commit-ordered seed generations, pending-seed retention, UCI rollback baseline reissue and failed-transaction mirror preservation.
- [ ] Resolve the remaining direct partial-writer race with a deterministic test. Keep #193/#194 as alternatives until #180's pending-seed path is proven; do not merge competing publishers.
- [ ] Rebase #193/#194 onto the current #180 head after #180 stabilizes; #193's three-way section delta and #194's atomic map publication must be reviewed together, not integrated as independent mirror implementations.
- [ ] Review #178's 79-field settings projection for field parity and Full/Light behavior.
- [ ] Qualify #190's LAN client projection; preserve exact IP matching and output order while keeping DHCP/ARP discovery outside the Store lock.
- [ ] Qualify #206's config-plan indexes; verify first-match group and any-enabled balancer duplicate-ID semantics and Full/Light CI.
- [x] Reconcile #182 and #181 as isolated read-path candidates; #182 and #181 passed their recorded exact-head CI runs.
- [x] Qualify #196's flow-offload projection; exact-head run 47454612679 passed all jobs including ARM64 package qualification.
- [ ] Rebase #156 after parent qualification; run exact-head CI independently.

### P2 — Measure and simplify

- [ ] Benchmark CLI latency, snapshot-list time, CPU, RSS, allocation/parse volume and Store lock wait/hold on the same supported router and representative state size.
- [ ] Record before/after commands, firmware, architecture, build profile, dataset and raw output. No numerical claim without this evidence.
- [ ] Run a dependency audit using Cargo metadata/tree and a source-aware unused-dependency check. Investigate both syn major versions before attempting any reduction.
- [ ] Map large modules by responsibility and call graph. Extract only cohesive, independently testable boundaries; do not split solely to reduce line count.
- [ ] Continue auditing full-store clones; distinguish required mutation snapshots from read-only projections.
- [ ] Audit data-lock lifetimes across Core/network requests, JoinSet waits, filesystem work and client socket writes; distinguish data locks from intentional operation-serialization mutexes.
- [ ] Measure lock wait/hold before adopting borrow-based serialization or extending lock scopes.
- [ ] Benchmark #178/#202/#204/#205 on the same supported device before claiming numeric CPU/RSS/latency improvements.

### P3 — Repository hygiene

- [ ] Recheck generated artifacts, duplicated resources and obsolete compatibility code against build/package manifests.
- [ ] Remove a file only after proving it is not referenced by source, scripts, packaging, CI, docs, tests, generators or downstream consumers.
- [x] Audited the current integration tree for obvious temporary/backup/unused file names; no safe deletion candidate was identified in this pass.
- [x] Verified the only exact duplicate blobs are the active frontend/LuCI PO/POT mirrors generated by `fe-app-tachyon/distribute-locales.js`; CI explicitly actualizes and checks all four paths. Retain packaging targets. `copyToClipboard.ts` still has live modal/dashboard imports.
- [x] Re-audited the exact parent tree: 637 tracked blobs / 29,549,443 bytes; no suspicious temporary, backup, cache/build-output or secret/key paths; no additional safe orphan established.
- [ ] Preserve translations, generated Full/Light LuCI assets, PO/POT sources, screenshots, package scripts, install/uninstall hooks, fixtures and platform adapters unless the complete audit proves them obsolete.

## Cleanup decision

No tracked source or asset file is deleted in this update. The earlier proposed paths tachyon.ru.lmo, divider_stream.svg, fe-app-tachyon/.env.example and tmp_msg.txt are absent from the current parent tree; PO/POT translation sources and generated LuCI assets remain required by the build. No additional deletion is justified by current evidence.

## Session log

| Date | Work | Status |
|---|---|---|
| 2026-12-05 | Reassessed the architecture parent from source, manifests, build scripts and exact-head CI. | Parent remains Draft; current exact-head qualification is pending. |
| 2026-12-05 | Restored the Store lock helpers for tests and narrowed their visibility. | Parent uses cfg(test); isolated PR #170 further narrows to pub(crate). |
| 2026-12-05 | Consolidated the streaming snapshot-header visitor into the metadata fast-path branch after confirming untagged Content buffering. | PR #186 is the canonical code-only streaming implementation; PRs #160 and #177 are superseded and closed. |
| 2026-12-05 | Reworked owned AI Doctor context redaction to use iterative in-place traversal. | PR #183 is stacked on #119; it is independent hardening, and its deep-nesting/parity tests passed in the current Rust CI run. |
| 2026-12-05 | Consolidated the architecture map and canonical engineering-document structure. | PR #189 replaces the superseded duplicate documentation layout from PR #150. |
| 2026-12-05 | Indexed config-plan source/group/balancer references to avoid repeated linear scans. | PR #199 was closed because its branch prefix did not trigger CI; the unchanged code tree was moved to PR #206, whose exact-head run 47492710047 is in progress. |
| 2026-12-05 | Audited obvious temporary/backup file candidates. | No safe deletion candidate found; no file deleted. |
| 2026-12-05 | Reduced UBUS and REST read-path lock scope. | Draft PRs #202/#204/#205 cover narrow Clash lookup snapshots, async lock release and response writes after snapshot release; exact-head CI is running. |

| 2026-12-05 | Added source-save pre-parse revision guard and scoped panel-auth compare-and-apply as separate API PRs. | PR #200 and #201 are Draft; exact-head CI runs 47492478293 and 47492504890 are in progress after rustfmt-only corrections. |
| 2026-12-05 | Reviewed subscription refresh conflict handling against the mirror publisher stack. | PR #198 is not qualified; a whole-Store revision guard may reject unrelated writes and needs a targeted race test. |
| 2026-12-05 | Reassessed mirror publication follow-ups. | PR #193/#194 are stacked on older #180 heads and must be reconciled after #180's latest head stabilizes. |

## Latest continuation — 2026-12-05 08:10 UTC

### Active and qualified work

| Workstream | Exact head / state | Qualification and next action |
|---|---|---|
| PR #180 — canonical mirror publisher | `5e8d1a4d806d8676f1536fcb8c745790781c0c21` | Frontend/Locale and ShellCheck/Packager passed; Rust Check/Test/Pure-Rust Audit still in progress in run `47497358194`. Draft; 128 commits across 13 files. Complete exact-head Rust qualification before promoting the parent. |
| PR #194 — revision-pinned JSON publication | `acc9fb0689a8fd200cffe3ba8898e575a4efe5ec` | Candidate adds Store-revision recheck/retry and holds the Store read guard only through JSON-map merge/persist, then releases it before cache generation. Latest exact-head run `47497599858`: Frontend and ShellCheck passed; Rust Check/Test failed; ARM64 package was skipped. Compile errors from the earlier run were fixed in `acc9fb0`, but tests still fail: `mirror_publisher_retries_when_store_changes_after_snapshot_capture`, `newer_mirror_seed_wins_when_publishers_complete_out_of_order`, `store_and_json_seed_capture_share_the_mirror_gate`, `masque_node_rename_persists_active_selected_tag_across_save_and_apply_sync`, plus a stack overflow in `trace_rules_json_dispatch_uses_two_mode_analyzer`. Isolate and fix these before rebasing. Still based on the closed #215 branch: 30 commits ahead / 8 behind current #180. Rebase and requalify before merge. |
| PR #208 — UCI writer serialization | `247cd533d75191f6ac3ec7d996420b85990a9e36` | Proposes lock order UCI transaction mutex → per-AppState mirror gate and UCI-already-held helpers. Its base PR #168 is closed; branch is 8 ahead / 127 behind current #180 and its CI was cancelled. The lock-order concept remains a required integration review, but this branch is not mergeable as-is. |
| PR #214 — bounded DEFLATE extraction | `c7afbad3129a035d0a9cce2455822e1ace39729e` | Exact-head qualification passed 4/4 jobs. |
| PR #216 — fixed-Huffman cache and bulk-copy optimization | `aac6fa9917b10be4e45a2bfd90e27de0ab2c7e6d` | Exact-head qualification passed 4/4 jobs, including the ARM64 package job. Still requires target-device performance comparison before claiming a speedup. |

### Closed experiments — not accepted implementation

- PR #219 (blocking mirror/cache offload) closed unmerged. Its cancellation-safe `OwnedMutexGuard` experiment is not in #180; no `spawn_blocking` mirror offload is accepted.
- PR #215 (seed-baseline follow-up), #197 (four-field cache projection), #217, #221, #222 and #224 (offload variants) closed unmerged. Their changes must not be described as landed.
- PR #193 and #168 closed unmerged. PR #211 and #223 closed as documentation follow-ups; project records are consolidated here in #207.
- Keep the closed branches as review history only. Do not revive a competing publisher implementation without a fresh comparison against the current #180 head.

### Required mirror publication protocol

The current #180 per-AppState mirror gate is necessary, but it is not sufficient until every production partial JSON writer is covered.

The final protocol must combine the two still-open correctness concerns:

1. **UCI serialization:** acquire the UCI transaction mutex before the per-AppState mirror gate. UCI call sites that already hold the UCI mutex must use a private UCI-already-held publisher rather than recursively acquiring it.
2. **Revision pinning:** capture Store projection plus revision; before publishing JSON/UCI, verify the revision under a Store read guard. If it changed, recapture and retry. Hold that Store guard only through the atomic JSON-map merge/persist step, then release it before derived-cache and file generation.
3. **Cache-only publication:** acquire the mirror gate and the narrow Store projection only. Do not acquire the UCI mutex or write JSON sections from a cache-only path.
4. **Partial writers:** audit every production `persist_json_sections` call site. Each must use the UCI → mirror lock order or have a deterministic test proving that it commutes with the full publisher.
5. **Failure semantics:** if persistence fails after the in-memory map changes, return the actual current in-memory map and leave the pending seed available for retry. Do not return a stale pre-publication seed.
6. Do not add a second process-global `JSON_SYNC_ORDER_LOCK` / `JSON_SYNC_LOCK` to compensate for missed writers.

PR #194 is the current revision-pin candidate; PR #208 contains a lock-order proposal that must be ported/reconciled with the same canonical publisher. Neither is ready to merge until rebased onto the current #180 parent and exact-head tests pass.

### Mature DEFLATE alternative

The strongest ready-made candidate is [`flate2` 1.1.11](https://docs.rs/flate2/1.1.11/flate2/), using its explicit `miniz_oxide` backend rather than relying on a backend alias that may change. It is a pure-Rust path and does not require a C compiler.

A bounded wrapper can preserve the current safety contract:

- Use [`flate2::bufread::ZlibDecoder`](https://docs.rs/flate2/1.1.11/flate2/bufread/struct.ZlibDecoder.html) with the existing zlib/Qt header detection.
- Read through `Read::take(limit + 1)`; reject output longer than the declared Qt length or configured maximum.
- After reaching EOF, inspect `into_inner()` and reject any unread trailing bytes. Do not rely on `total_in()` alone when the decoder may buffer input.
- Compare the final output length with the Qt prefix, and retain tests for Adler failure, truncation, invalid distances, trailing bytes and oversized expansion.

The current lockfile has 56 packages and contains neither `flate2` nor `miniz_oxide`; adopting `flate2` adds a direct crate and several transitive packages. The current 482-line decoder was extracted from existing code in #214 (397 lines removed from `config_gen.rs`, 446 added in the new module), so this is not 482 lines of new functionality. Existing integration tests cover stored/fixed/dynamic blocks, Qt `qCompress`, oversized expansion, corrupt checksum and invalid distance; #214/#216 pass exact-head CI.

**Decision:** retain the qualified custom decoder for now. Do not claim the library is faster or smaller without a same-corpus benchmark on target ARMv6/ARMv7 hardware. Compare p50/p95 decode time, peak allocation/RSS, release binary size and dependency footprint before adopting the library.

### Cleanup and next steps

- The recursive source tree audit found 637 tracked files and no safe orphan deletion. No tracked files were deleted. Generated PO/POT mirrors, LuCI assets, packaging scripts and migration fixtures remain protected.
- Complete exact-head Rust qualification for #180; the Rust job is still running.
- Rebase #194 onto the final #180 head, then integrate the UCI → mirror lock order and revision pin as one protocol; add deterministic interleaving tests for each uncovered partial writer.
- Keep #214/#216 Draft until review and target-device benchmarks are complete.
- Revisit `flate2` only with a reproducible target-hardware comparison.
- Continue conservative cleanup: no filename-only deletion and no broad cleanup/reset commands.


## 2026-12-05 08:18 UTC — API, CLI and DEFLATE continuation

- PR #180 — current head `5e8d1a4d806d8676f1536fcb8c745790781c0c21`. Frontend/Locale and ShellCheck/Packager passed. In the Rust job, formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl audit, MIPS32 atomic check and musl target checks passed; ARMv6/ARMv7 release packaging was still running. This exact head is not yet fully qualified until packaging completes.
- PR #226 — Draft API replacement/restore regression tests, head `50a88de3b57881770899ab7eadbc1e43d984dbd5`, run `47498185830` pending. Coverage includes successful PUT replacement, deterministic stale-revision conflict with unchanged JSON/UCI mirrors, and invalid POST restore preserving Store and mirrors. The branch is still based on the older #180 head `ba57d518`; rebase onto the final #180 head before final qualification. The test helper now uses a 2 MiB stack rather than the initial 8 MiB workaround.
- PR #229 — Draft direct `miniz_oxide 0.9.1` bounded inflater candidate, head `2f57d7f17a4e534d87e5010bbd94e15f8febba25`. Frontend/Locale and ShellCheck/Packager passed on the preceding exact head; Rust formatting was corrected on the current head. The initial Rust tests exposed an invalid Adler-32 fixture for `Hello, zlib!`; the fixture was corrected from `0x1b650419` to `0x1b650413`. Full exact-head qualification remains pending.
- PR #230 — Draft child of #220 removing the unconditional Store snapshot for live-only CLI queries, current head `c9d16974866b7d833e51be526ca8eaf0cbc75d72`. ShellCheck/Packager passed; Frontend/Locale was running. A stale test reference to the renamed Store-independent dispatcher was corrected; Rust qualification remains pending.
- PR #220 remains the parent candidate for method-specific LiveTelemetry projections. PR #230 is the follow-up that moves those Store-independent methods ahead of the full Store snapshot.
- The previous mirror-offload child #219 and seed baseline #215 were closed unmerged. No `spawn_blocking` mirror publisher has been accepted into #180. Revisit this only after the current #180 seed semantics are stable; any new implementation must transfer an owned mirror gate into the blocking worker and retain it through generation marking, including the pending-seed path.

### Next execution order

1. Complete exact-head ARMv6/ARMv7 package qualification for #180.
2. Rebase #226 onto the final #180 head, then run Full/Light formatting, Clippy, tests, pure-Rust audits and package qualification.
3. Complete exact-head Full/Light and package qualification for #229; compare direct `miniz_oxide` with the qualified custom decoder on the same target hardware before choosing one. Do not merge both implementations.
4. Complete exact-head Full/Light and package qualification for #230; retain #220/#230 as a stacked CLI optimization.
5. Keep all candidates Draft until exact-head checks pass. No merge, package promotion or deployment is implied by a green subset of checks.


## 2026-12-05 08:22 UTC — qualification update

- PR #180 exact head `5e8d1a4d806d8676f1536fcb8c745790781c0c21` now has all four required checks SUCCESS: Frontend/Locale, ShellCheck/Packager, Rust Check/Test/Pure-Rust Audit, and Qualified product ARM64 package. The Rust job passed formatting, Clippy, tests, service-probe prerequisites, Pure-Rust musl audit, MIPS32 atomic compatibility and target checks; ARMv6/ARMv7 release packaging also completed. Treat #180 as technically qualified at this exact head, not merged or deployed.
- The earlier `store_and_json_seed_capture_share_the_mirror_gate` failure was a fixture mismatch: the pending seed's base was empty while the current mirror contained the replacement sections. The fixture now captures the current sections as the seed base, and the exact-head Rust job passed.
- PR #226 latest branch commit `3141b5be287ff5ab0a2d96a5c21280c6eaa76476`; workflow `47498689469` is pending. The 2 MiB test-stack and rustfmt corrections are in place. Its PR base still points to the older #180 head; after the pending run passes, rebase it onto the fully qualified #180 head and rerun the complete matrix.
- PR #229 latest observed head `d203ca4fc462c6b264b26d77a1215c6015dd7661`; ShellCheck passed and Frontend/Locale was running. The bad Adler-32 fixture and rustfmt issue have been corrected; exact-head Rust and package checks remain pending.
- PR #230 exact head `c9d16974866b7d833e51be526ca8eaf0cbc75d72`; ShellCheck and Frontend/Locale passed, Rust checks were running. A stale test reference after renaming the Store-independent dispatcher was corrected.
- Keep #180 Draft pending review. Technical qualification is not merge authorization. Do not deploy or promote packages.



## Mirror publication checkpoint — 2026-12-05 08:24 UTC

- PR #180 exact head `5e8d1a4d806d8676f1536fcb8c745790781c0c21` passed Frontend/Locale, ShellCheck/Packager, Rust Check/Test/Pure-Rust Audit and Qualified product ARM64 package in run `47497358194`. It is technically qualified at that exact head, but not merge-ready: review found that ordinary Store writes can commit after snapshot capture because they do not all take the mirror gate. The publisher does not recheck the Store revision before releasing the gate.
- PR #194 current head `aa0cde01ff16fed7f3968b61c325b982b9a016fc`, run `47498623438` is in progress. The previous run `47497599858` failed Rust qualification; the test-only JSON-section path now points to a writable temporary file. The current implementation retries on Store revision changes but the loop is unbounded and its JSON/cache work remains synchronous on Tokio workers.
- PR #215, #219 and #222 are closed unmerged. The owned-gate blocking-pool work from #219 is not in #180. Do not treat the old offload branch as accepted.
- Merge gate: combine revision-safe publication, UCI writer serialization and cancellation-safe ordering into one protocol; add deterministic interleaving tests. A green build alone does not close the Store-writer race.


## Latest continuation — 2026-12-05 08:42 UTC

### Canonical mirror and consistency work

| PR | Current state | Exact-head evidence / next gate |
|---|---|---|
| #180 | Canonical per-AppState mirror-ordering parent. | Last fully green head `5e8d1a4d`. Current head `a36063fc`; run [47499619665](https://github.com/Joka-kun/tachyon/actions/runs/47499619665): Frontend/Locale and ShellCheck passed, Rust Full/Light in progress. |
| #257 | Preferred consolidated mirror candidate: cancellation-safe owned gate, blocking-pool publication, bounded Store-revision retries, pending-seed retry, and distinct UCI-import/rollback-baseline semantics. | Head `1ecb7b4b`, based on current #180 head `a36063fc`; run [47500075885](https://github.com/Joka-kun/tachyon/actions/runs/47500075885) queued. Draft; no merge. |
| #253 | Complementary proposed UCI transaction gate → per-AppState mirror gate. | Head `93fd3ac6`; run [47499821734](https://github.com/Joka-kun/tachyon/actions/runs/47499821734): Frontend/Locale and ShellCheck passed, Rust queued. Base is stale (#180 head `5e8d1a4d`); rebase and integrate into #257 before promotion. |
| #256 | Subscription memory-only refresh revision guard. | Head `38610652`; run [47499847695](https://github.com/Joka-kun/tachyon/actions/runs/47499847695): ShellCheck passed, Frontend/Locale in progress, Rust pending. Currently based on superseded #231; rebase onto #257 or incorporate there. |
| #237 | REST replacement/restore regressions: success parity, stale-revision HTTP 400 with unchanged JSON/UCI mirrors, failed-restore non-mutation. | Head `60b23b06`; run [47499700072](https://github.com/Joka-kun/tachyon/actions/runs/47499700072): Frontend/Locale and ShellCheck passed, Rust in progress. Base is older #180 head `5e8d1a4d`; rebase before merge. |

PR #231 is superseded by #257. PRs #234, #242, #244, #247, #248 and #252 are closed/superseded alternatives; do not merge them separately. The #253 lock-order invariant and #256 subscription guard are complementary correctness requirements, not additional publisher implementations. #253's process-global UCI gate must be justified against actual UCI resource ownership; prefer per-AppState scope when possible. Reconcile them into one tested stack with #257.

### DEFLATE backend decision

| PR | Current state | Exact-head evidence / next gate |
|---|---|---|
| #214 | Custom bounded decoder with bulk LZ77 match copy. Qt's four-byte prefix is a bounded initial-capacity hint (max 64 KiB), not an exact output length; Qt framing is detected at offset four even for nonzero-leading hints. | Head `67555e11`; run [47499989070](https://github.com/Joka-kun/tachyon/actions/runs/47499989070): ShellCheck passed, Frontend/Locale in progress, Rust pending. |
| #216 | Custom decoder with cached fixed-Huffman tables; carries #214's Qt size-hint/header fixes. | Head `27f3250b`; run [47499993333](https://github.com/Joka-kun/tachyon/actions/runs/47499993333) queued. |
| #229 | Ready-made bounded `miniz_oxide 0.9.1` alternative with CINFO-sized wrapping history, Adler-32 and exact input-consumption checks. | Head `01d0fe0e`; run [47499970401](https://github.com/Joka-kun/tachyon/actions/runs/47499970401) queued. |

Choose either custom #214/#216 or library #229, never both. The initial #229 failure was an incorrect Adler-32 fixture (`0x1b650419` instead of `0x1b650413`); the fixture was corrected. No backend has a measured performance advantage yet.

### CLI snapshot optimization stacks

- Active replacement stack: #220 → #230 → #261 → #263. PRs #236 and #254 are closed unmerged; do not describe their code as landed.
- Parallel early-dispatch stack: #182 → #233, with #260 (job-status I/O/cache path) and #262 (subprocess timeout cancellation) as children of #233.
- Preserve exact response/side-effect parity. Lock-held timeout tests must prove Store-independent methods do not wait on Store snapshot creation. Never pass placeholder Store data to a Store-dependent handler.
- #261/#263 remain pending exact-head Full/Light qualification; #260 passed its exact-head four-job workflow. #262 has an expanded 33-source-file timeout audit and is requalifying after a formatting-only correction.

### Cleanup and safety

- The active #119 baseline has no root `tmp_msg.txt`. PR #243 to remove the legacy-main copy was closed unmerged; no file was deleted. Its actionable requirement is preserved in diagnostics/tests in PR #103.
- The historical recursive audit on #231 head `d7de9e1e` found no safe deletion candidate, but it predates #257 and the current CLI branches. Repeat against the final integrated tree before deleting anything.
- A source-aware scan of all 28 top-level Rust modules found production use for all nine direct Cargo dependencies. The two locked `syn` versions have distinct proc-macro dependents; no direct dependency removal or safe unification is justified.
- No PR was merged, no package was promoted, no tracked file was deleted, and no Core/router/service/deployment action was performed.

### Next execution order

1. Finish exact-head qualification of #180 current head `a36063fc`.
2. Rebase #253 and integrate its UCI → mirror lock order into #257; keep the per-AppState gate cancellation-safe when transferred to the blocking worker.
3. Rebase #256 and #237 onto the same final mirror parent; qualify subscription conflicts, full replacement, stale conflicts and restore failure.
4. Qualify the active CLI stacks #220 → #230 → #261 → #263 and #182 → #233 → #260/#262 with exact-head Full/Light, Clippy, tests and package checks.
5. Qualify #214/#216 versus #229, then benchmark only on the same target router and corpus: package/binary size, decode/publication p50/p95, CPU, peak RSS, allocations and lock wait/hold.
6. Re-audit the exact integrated tree; remove only files proven unused by source, generator, build, package and downstream-consumer evidence.


## CLI server-fleet projection continuation — 2026-12-05 09:16 UTC

- #261 head `471c6d55`: ShellCheck and Frontend/Locale passed; exact-head Rust/target qualification remains in progress in runs 47502645945 and 47502638382.
- #263 head `e439f7ce`: ShellCheck and Frontend/Locale passed; Rust ARMv6/ARMv7 package qualification remains in progress in run 47502505237. Its base branch advanced to #261 head `471c6d55`; rebase/merge the parent update before integration. GitHub currently reports the PR as non-mergeable.
- #271 adds scalar Store reads for emergency/escalation/single-server probe commands and a four-collection `server_fleet_projection` for server statistics, multi-probe target discovery and stability reporting. It avoids report-only DNSMasq/daemon probes on `stability_status`, and releases projection/generated outbound data before network awaits in `server_probe_all`.
- #271 head `9e235f7a`, exact-head run 47503417424: ShellCheck passed; Frontend/Locale is in progress and Rust qualification has not yet started. Draft; no measured performance claim.
- #260 exact-head run 47500711029 passed all four jobs. Keep its job-status I/O/cache changes separate from the #261/#263/#271 snapshot stack until the parent chain is reconciled.

The CLI stack still requires exact JSON/exit-code/side-effect parity, Full/Light tests, target package qualification and matched-device latency/CPU/RSS/lock measurements. No PR is accepted solely because an earlier parent run passed.


## 2026-12-05 continuation — integration and cleanup gates

1. Finish exact-head Full/Light formatting, Clippy, tests, Pure-Rust audit and ARM package qualification for #257. Resolve the CoreManager selector-mirror boundary without introducing a reload-lock/UCI-lock cycle.
2. Rebase #237 onto the final #257 head and qualify full replacement, stale conflict and restore-failure parity across Store, JSON and UCI.
3. Reconcile #271, #273 and #274 around one source-derived projection per read set. Do not keep duplicate Store projection methods or duplicate diagnostics call-site migrations.
4. Rebase #267 and #272 onto the final integration parent after their exact-head four-job passes; preserve their output and compatibility tests.
5. Keep #229 as the bounded library alternative to #214/#216. Select one decoder only after matched target-router measurements of package size, decode latency, CPU, peak RSS and malformed-input behavior.
6. Re-run cleanup against the exact integrated tree. Current active #119 tree evidence establishes no safe deletion candidate; do not delete a file because an older cleanup branch proposed it.

No merge, package promotion, install, Core/router/service change or deployment is implied by these CI results.

## Historical checkpoint index

The duplicated 2026-12-05 09:12–09:31 UTC checkpoint from PR #207 is retained once in [PROJECT_STATUS.md](PROJECT_STATUS.md). Consult current exact-head evidence rather than treating historical qualification states as current.
