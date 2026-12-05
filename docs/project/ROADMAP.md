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
| #180 | Serialized JSON/UCI mirror publication | Per-AppState mirror gate, narrow `mirror_sync_projection`, generation-ordered seeds and three-way current-map merge; Store guard released before JSON/cache/file work | Current head `5e8d1a4d`; exact-head run [47497358194](https://github.com/Joka-kun/tachyon/actions/runs/47497358194) has ShellCheck passed while Frontend/Locale and Rust/target qualification are still running. Publisher remains synchronous; no offload is integrated |
| #190 | LAN client read projection | Capture bypass IPs into a HashSet, release Store guard before DHCP/ARP/Keenetic discovery, classify with average O(1) lookup | Exact-head run 47454064849: Frontend/Locale and ShellCheck passed; Rust qualification is in progress at ARMv6/ARMv7 package build, ARM64 pending |
| #202 | UBUS Clash lookup projection and lock scope | Copy only sections, outbound sources, balancers and outbound groups; release the group-latency read guard before Core I/O | Exact-head run 47492389203 passed all four jobs, including ARM64 package qualification; Draft pending review/benchmark |
| #204 | Async lock lifetime follow-up | Release Store read lock before Telegram Core child checks and LiveTelemetry write lock between batch probe completions | Stacked on #202 at `f33a4360`; run 47492485775 is in progress |
| #205 | REST response lock scope | Build owned response values under read guards, then write to the client socket after release | Head `02e6d883`; exact-head run [47492965380](https://github.com/Joka-kun/tachyon/actions/runs/47492965380) passed all four jobs. Later rerun was cancelled; the alternative #217 child is closed |
| #194 | Revision-pinned JSON mirror publication | Pair each mirror projection with its Store revision and serialize the atomic JSON-map publish | Current head `d507a130`; run [47496994131](https://github.com/Joka-kun/tachyon/actions/runs/47496994131): ShellCheck passed, Frontend/Locale in progress, Rust/target pending. Keep isolated until rebased onto the qualified #180 parent |
| #197 | Section-cache Store projection | Candidate narrow copy of `sections`, `outbound_sources`, `outbound_groups` and `balancers` for cache-only refreshes | Closed; the projection is not part of current #180. Do not treat the candidate as integrated |
| #203 | Config-plan reference indexes | Reuse borrowed source/group/balancer ID indexes and preserve duplicate-ID semantics | Head `9f9844c2`; exact-head run [47495027498](https://github.com/Joka-kun/tachyon/actions/runs/47495027498) is in progress |
| #220 | CLI LiveTelemetry projection | Replace the unconditional full LiveTelemetry clone with command-specific event/job/latency read models and scalar Core/LKG fields | Current head `8a427812`; previous run 47496417091 passed formatting, Clippy, unit tests and musl but was cancelled during ARM qualification when the branch advanced. Run 47497252058 was cancelled by workflow concurrency; exact-head run [47497199540](https://github.com/Joka-kun/tachyon/actions/runs/47497199540) is pending |
| #213 | UCI rollback baseline consistency | Capture Store and JSON/UCI baseline from one revision and rebase managed fields before rollback seed creation | Closed; PR #215 was also closed. No separate baseline-rebase helper is present in current #180 |
| #214 | Bounded DEFLATE decoder | Isolate RFC 1950/1951 and Qt `qCompress` decoding; bulk-copy overlapping LZ77 matches | Exact-head run [47494954777](https://github.com/Joka-kun/tachyon/actions/runs/47494954777) passed all four jobs, including ARM64 package qualification; custom implementation is the measured baseline candidate |
| #215 | Mirror seed generation follow-up | Keep captured seeds payload-only and assign generations only after a successful Store transaction | Closed without integration; current #180 retains generation-bearing seeds and corrected the replacement-seed test fixture. Reassess semantics after parent CI passes |
| #216 | Fixed Huffman table cache | Cache fixed DEFLATE tables with `OnceLock` and isolate dynamic table construction | Current head `aac6fa99`; exact-head run [47495667741](https://github.com/Joka-kun/tachyon/actions/runs/47495667741) passed; keep Draft pending review and matched-device benchmark |
| #217 | JSON/cache synchronization projection | Alternative detached projection and `spawn_blocking` path based on #205, with additional global sync-order locks | Closed unmerged; do not revive as a competing publisher. #180 remains the canonical mirror publisher |
| #222 | Mirror cache publication offload | Alternative `spawn_blocking` publication layered on #180 | Closed unmerged after failed exact-head qualification; do not treat it as canonical or merge it with #180. Revisit only if target measurements justify a single follow-up that preserves #180's per-AppState gate |
| #226 | REST full-store replacement regressions | Verify successful replacement publishes matching JSON/UCI and a concurrent Store write during async preparation returns HTTP 400 without changing either mirror | Current head `01de1607`; exact-head run [47497430310](https://github.com/Joka-kun/tachyon/actions/runs/47497430310) is in progress |
| #228 | `miniz_oxide` DEFLATE alternative | Replace the hand-written decoder with a bounded low-level pure-Rust backend while preserving Qt framing, CINFO window, checksum and trailing-input checks | Head `e341ad13`; run [47497097068](https://github.com/Joka-kun/tachyon/actions/runs/47497097068): ShellCheck passed, Frontend/Locale in progress, Rust/target pending; alternative to #216, not to merge alongside it |
| #210 | Smart Detect and Telegram LKG file I/O | Read cooldowns before taking the runtime write lock; move LKG file parsing to spawn_blocking outside Store/Live locks | Head `7f165202`; exact-head run 47493878165 in progress after rustfmt-only correction |
| #206 | Config-plan reference indexes | Duplicate candidate for the active borrowed-index implementation | Closed; PR #203 is the active candidate at head `9f9844c2` with run 47495027498 in progress |
| #196 | Flow-offload quick-fix projection | Capture a narrow FlowOffloadGuardSnapshot and release Store locks before probes, filesystem and nftables work | Exact-head run 47454612679 passed all jobs including ARM64 package qualification; supersedes stale #148 |
| #156 | Telegram observer ring | Reduce observer-ring scans and full-ring clones | Recheck event ordering, notification behavior, bounded memory and Store-before-Live lock order |
| #198 | Subscription refresh | Guard stale refresh commits, move retry-state updates after successful application and keep Store/mirror ordering coherent | Current head `d083087a`; run [47497002583](https://github.com/Joka-kun/tachyon/actions/runs/47497002583): ShellCheck passed, Frontend/Locale in progress, Rust/target pending. Resolve whole-Store versus source-scoped conflict policy before promotion |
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
- [ ] Qualify #226's REST-level replacement tests: successful full replacement must publish the matching JSON/UCI mirror; a concurrent write during async preparation must produce HTTP 400 and leave both mirrors unchanged.
- [ ] Qualify #180's serialized publisher on exact head `5e8d1a4d`; verify REST/UBUS/CoreManager/startup/Telegram call sites, narrow projection parity, commit-ordered seed generations, pending-seed retention, UCI rollback baseline reissue and failed-transaction mirror preservation.
- [ ] Resolve the remaining direct partial-writer race with a deterministic test. Keep #193/#194 as alternatives until #180's pending-seed path is proven; do not merge competing publishers.
- [ ] Reconcile #193/#194 after #180 qualifies; PR #215 is closed and must not be treated as an active follow-up. If seed semantics still require a code change, create one focused child from the final green parent.
- [ ] Keep #197 closed; its section-cache projection is not integrated. Re-evaluate only if a measured cache-only clone reduction justifies a new focused child.
- [ ] Compare custom #214/#216 against the `miniz_oxide` alternative #228. Preserve bounded output, exact Qt length, zlib CINFO/window, Adler-32 and trailing-input rejection. Wait for #228 Full/Light CI, then compare release package size and matched-device latency/CPU/RSS before choosing one backend; never merge both.
- [x] Keep #217 and #222 closed as unmerged alternatives. #180 remains the single canonical publisher; do not introduce a second global ordering mutex or a second publisher.
- [ ] Review #178's 79-field settings projection for field parity and Full/Light behavior.
- [ ] Qualify #190's LAN client projection; preserve exact IP matching and output order while keeping DHCP/ARP discovery outside the Store lock.
- [ ] Qualify #203's config-plan indexes; verify first-match group and any-enabled balancer duplicate-ID semantics and Full/Light CI.
- [ ] Qualify #220's method-specific CLI LiveTelemetry projection; compare event/job/server/stability output with the parent and pass exact-head Full/Light CI.
- [ ] Audit the remaining full `RouterStoreData` clone in `execute_pure_rust_tachyon_cli`; reuse PR #182's tested `Option<&RouterStoreData>` + method-classifier pattern rather than inventing another snapshot layer. Initial no-detached-snapshot candidates from source inspection: event/job commands, snapshot operations, known-good read/restore/clear, `resolve_domain`, `hosts_list_update` and WAN failover status/check. Keep mixed or Store-dependent methods on the full path; verify every alias and never pass partial placeholder data.
- [x] Reconcile #182 and #181 as isolated read-path candidates; #182 and #181 passed their recorded exact-head CI runs.
- [x] Qualify #196's flow-offload projection; exact-head run 47454612679 passed all jobs including ARM64 package qualification.
- [ ] Rebase #156 after parent qualification; run exact-head CI independently.

### P2 — Measure and simplify

- [ ] Benchmark CLI latency before/after #220, snapshot-list time, CPU, RSS, allocation/parse volume and Store lock wait/hold on the same supported router and representative state size.
- [ ] Record before/after commands, firmware, architecture, build profile, dataset and raw output. No numerical claim without this evidence.
- [ ] Run a dependency audit using Cargo metadata/tree and a source-aware unused-dependency check. Investigate both syn major versions before attempting any reduction.
- [ ] Map large modules by responsibility and call graph. Extract only cohesive, independently testable boundaries; do not split solely to reduce line count.
- [ ] Continue auditing full-store clones; distinguish required mutation snapshots from read-only projections.
- [ ] Audit data-lock lifetimes across Core/network requests, JoinSet waits, filesystem work and client socket writes; distinguish data locks from intentional operation-serialization mutexes.
- [ ] Measure lock wait/hold before adopting borrow-based serialization or extending lock scopes.
- [ ] Benchmark #178/#202/#204/#205/#210 on the same supported device before claiming numeric CPU/RSS/latency improvements.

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
| 2026-12-05 | Moved Smart Detect cooldown and Telegram LKG file reads outside shared-state locks. | Draft PR #210 adds one-time load serialization, expiry regression coverage and spawn_blocking LKG parsing; CI is running. |
| 2026-12-05 | Replaced the CLI route/state full LiveTelemetry clone with command-specific read models. | Draft PR #220; scalar-field and empty event-tail fallback regression tests added; exact-head run 47497199540 is pending after the previous run was cancelled. No numeric speedup claimed. |

| 2026-12-05 | Added source-save pre-parse revision guard and scoped panel-auth compare-and-apply as separate API PRs. | PR #200 and #201 are Draft; exact-head CI runs 47492478293 and 47492504890 are in progress after rustfmt-only corrections. |
| 2026-12-05 | Reviewed subscription refresh conflict handling against the mirror publisher stack. | PR #198 is not qualified; a whole-Store revision guard may reject unrelated writes and needs a targeted race test. |
| 2026-12-05 | Reassessed mirror publication follow-ups. | PR #193/#194 are stacked on older #180 heads and must be reconciled after #180's latest head stabilizes. |

| 2026-12-05 | Reconciled the current mirror, read-path, config-plan and DEFLATE PR heads against exact GitHub CI runs. | #180 is now on `4d20c94c` with run 47497114278 in progress; #203/#214/#216 remain under qualification; #215 and #222 are based on older #180 heads; #206/#213/#217 are closed. No files were deleted because the current evidence still establishes no safe orphan. |

## Definition of done

1. No stale or unversioned partial mutation can overwrite a newer store revision.
2. Full replacement/import/restore paths use an explicit expected-revision contract.
3. JSON/UCI mirror and section-cache publication cannot be performed from an older detached store snapshot.
4. Existing behavior and Full/Light parity are covered by regression tests.
5. Exact-head CI and package provenance checks pass on the final integrated tree.
6. Performance claims are supported by reproducible same-device measurements.
7. Every new component or abstraction removes more complexity than it adds.
8. No tracked file is removed without a complete consumer/build/package audit.
9. Tachyon Core and the live router remain unchanged until a separately approved qualification and deployment step.


## 2026-12-05 — current mirror, REST and DEFLATE decisions

- PR #180 remains the canonical JSON/UCI publisher at head `5e8d1a4d`; exact-head run [47497358194](https://github.com/Joka-kun/tachyon/actions/runs/47497358194) has ShellCheck passed while Frontend/Locale and Rust/target qualification are still running. The parent remains synchronous; no blocking-pool offload is integrated.
- PR #215 is closed and its proposed payload-only seed/rebase helper was not integrated. The latest #180 branch corrected the replacement-seed test fixture so the current JSON map matches its captured base; this is not evidence that every empty-seed rollback scenario has been proven. Review the real replacement/rollback flows after parent CI completes.
- Offload alternatives #217, #218, #219, #221, #222 and #224 are closed. Their worker-owned gate/cancellation-safe pattern and narrow section-cache projection remain unmerged. Do not create another publisher until #180 and its seed semantics are stable.
- PR #226 is at head `01de1607`; exact-head run [47497430310](https://github.com/Joka-kun/tachyon/actions/runs/47497430310) is in progress. It tests full replacement parity and a concurrent-write conflict that must leave JSON/UCI mirrors unchanged.
- PR #214 at head `c7afbad3` passed exact-head run [47494954777](https://github.com/Joka-kun/tachyon/actions/runs/47494954777); PR #216 at head `aac6fa99` passed exact-head run [47495667741](https://github.com/Joka-kun/tachyon/actions/runs/47495667741).
- PR #228 is a Draft evaluation of `miniz_oxide 0.9.1` on top of #214 at head `e341ad13`; exact-head run [47497097068](https://github.com/Joka-kun/tachyon/actions/runs/47497097068) has Frontend/Locale and ShellCheck passed while Rust Full/Light is still running. The low-level bounded adapter must preserve exact input consumption, CINFO/window validation, Adler-32, Qt length and output limits. No performance claim until matched-device throughput, CPU, peak RSS, allocations and binary-size measurements are recorded.
- PR #220 remains at head `8a427812`; exact-head run [47497199540](https://github.com/Joka-kun/tachyon/actions/runs/47497199540) is pending. PR #227 is the active documentation update branch.
- PR #197's section-cache projection is closed and is not in the parent. Do not claim that cache-only refreshes use the narrow four-field projection until it is integrated and parity-tested.
- Cleanup remains conservative: no tracked file was deleted; the exact #119 cleanup audit found no safe orphan. No PR was merged, no package was promoted, and no Core/router/service/deployment action was performed.

### Next execution order

1. Complete exact-head Full/Light formatting, Clippy, tests and portability qualification for #180.
2. Review remaining mirror-seed/rollback semantics against actual replacement and rollback flows; create no new publisher branch until this is stable.
3. Complete #226's REST replacement regression suite on its exact #180 base.
4. Complete #228 semantic tests and cross-target qualification; add matched-device benchmarks before deciding whether the new dependency is justified.
5. Complete #220 exact-head qualification; review CLI output parity before integration.
6. Reconcile stale mirror/config branches only after their parent is stable; keep one canonical production publisher.
7. Re-audit the exact integrated tree before any tracked-file deletion.

No PR was merged, no package was promoted, no files were deleted, and no Core/router/service/deployment action was performed.


## 2026-12-05 — current architecture and qualification recheck (08:06 UTC)

### Mirror publisher: exact source state

- PR #180 is the active parent at exact HEAD 5e8d1a4d806d8676f1536fcb8c745790781c0c21, based on e3a85107fab63ae4a9b634c5e530ef191bdbb419. Exact-head push run 47497358194 is queued; this commit has no completed qualification result yet.
- Rechecked the actual source at that SHA: AppState::mirror_sync_lock is still a per-AppState tokio::sync::Mutex<()>; capture_json_sections_seed_locked performs synchronous mirror publication. The current tree does not contain a spawn_blocking mirror publisher, an OwnedMutexGuard handoff, or section_cache_projection.
- The no-pending-seed branch returns the current JSON snapshot without rebasing Store-managed fields from the captured Store projection. The former PR #215 fix (commit 97475e6e6cabdf94eb127ff7efacf41b0996508e) added that rebase behavior, but PR #215 is closed/reset and the fix is absent from current #180. Treat this as a correctness gap to resolve before promoting the mirror design.
- The earlier report of 834 passing tests and one failing baseline test applies to an older #180 head only. The latest exact-head run is queued; do not present the old count as the current result.
- Offload candidates #217, #218, #219, #221, #222 and #224 are closed and their implementations are not present in the current #180 tree. Blocking-pool offload is not currently delivered.
- PR #194 remains an alternative on stale base ba57d518e33cc674d536326e036ee7bf47bb1246. Its revision-pinned publisher holds the Store read guard while persist_json_sections writes JSON/UCI files. That trades stale-snapshot protection for longer Store lock duration; do not adopt it without redesigning the persistence boundary.
- PR #197 is closed; its section-cache projection is not present in current #180.

### Other active optimization candidates

- PR #214: bounded DEFLATE extraction and bulk-copy matches, HEAD c7afbad3129a035d0a9cce2455822e1ace39729e. Latest run 47496559112 was cancelled; earlier run 47494954777 succeeded. Re-run the exact current head before promotion.
- PR #216: fixed Huffman table cache, HEAD aac6fa9917b10be4e45a2bfd90e27de0ab2c7e6d; exact-head run 47495667741 succeeded. Keep it as an alternative to the decoder replacement, not something to merge blindly with it.
- PR #228: draft miniz_oxide 0.9.1 low-level decoder adapter, HEAD e341ad13ee76d0b3561dda7620ee037275d7b6a3; run 47497097068 is in progress. It preserves exact input-consumption checks and uses a caller-sized wrapping window, but no target-hardware benchmark has been run. It adds one direct dependency (miniz_oxide) and two lockfile package records (miniz_oxide, transitive adler2). Do not select it over #214/#216 until semantic parity and matched-device CPU, RSS and binary-size measurements are available.
- PR #220: method-specific CLI LiveTelemetry read models, HEAD 8a4278121077b029c626a5fa14f5c80c9f7a69ff; run 47497199540 is pending. It deliberately leaves the full Store clone in execute_pure_rust_tachyon_cli as a separate follow-up.
- PR #203: config-plan group/balancer reference indexes, HEAD 9f9844c25d637b057679d9edbae1ba1580ba5593; preserve first-match and enabled-match semantics and avoid claiming measured speedup from asymptotic complexity alone.

### Cleanup result

- No tracked files were deleted. The #119-based target tree has no tmp_msg.txt; the default main snapshot still has a scratch file with that name, so verify the exact target tree rather than creating a duplicate deletion PR.
- On main, tools/package.json declares "type": "module"; the Node scripts under tools/ use ESM imports and import.meta.url. Keep that module-scope marker where those scripts are present. It is absent from the current #180 target tree, so it is not a deletion candidate there.
- The identical PO/POT blobs remain active generated locale mirrors; copyToClipboard.ts still has live consumers. No safe orphan was established.

### Next execution order

1. Freeze #180 long enough to finish exact-head Full/Light format, Clippy, tests, Pure-Rust audit and target package qualification.
2. Restore the no-pending Store-to-JSON baseline rebase from the former #215 behavior in a small child PR, with a regression test proving Store-managed fields and frontend extension fields are both preserved.
3. Audit all partial JSON/UCI writers and lock ordering against the canonical mirror gate; compare #194's revision-pin alternative without extending Store locks across disk I/O.
4. Only after correctness is stable, reintroduce one cancellation-safe blocking-pool publisher: move the owned per-AppState gate into the blocking closure, keep Store locks short, and use a narrow section-cache projection. Do not add a second global ordering mutex.
5. Qualify #214/#216 and #228 separately; use matched router hardware for CPU, RSS, binary size, allocation and p50/p95 latency measurements.
6. Continue #220 and #203 as independent read-path/config-plan improvements.
7. Re-run the exact-tree cleanup audit before any deletion.

No PR was merged, no package was promoted, no files were deleted, and no Core/router/service/deployment action was performed.
