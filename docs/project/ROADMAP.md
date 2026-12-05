| #253 | JSON/UCI writer lock order | Add global UCI transaction gate → per-AppState mirror gate; serialize public UCI writes, seed captures and full publishers | Head `93fd3ac6`; run [47499821734](https://github.com/Joka-kun/tachyon/actions/runs/47499821734): Frontend/Locale and ShellCheck passed, Rust queued. Base is older #180 head `5e8d1a4d`; rebase and integrate with #257 before promotion |
| #256 | Subscription refresh revision guard | Reject memory-only refresh results if Store revision changed during fetch; avoid empty-result clones and commit boxed candidates directly | Head `38610652`; run [47499847695](https://github.com/Joka-kun/tachyon/actions/runs/47499847695): ShellCheck passed, Frontend/Locale in progress, Rust pending. Currently based on superseded #231; rebase onto #257 before merge |
| #257 | Consolidated mirror publisher | Cancellation-safe per-AppState gate, blocking-pool JSON/cache work, bounded Store-revision retries, pending-seed retry and UCI import/rollback baseline separation | Head `1ecb7b4b`, based on current #180 head `a36063fc`; run [47500075885](https://github.com/Joka-kun/tachyon/actions/runs/47500075885) queued. Preferred mirror candidate; must integrate/reconcile #253 lock order and #256 subscription guard |
| #253 | JSON/UCI writer lock order | Add global UCI transaction gate → per-AppState mirror gate; serialize public UCI writes, seed captures and full publishers | Head `93fd3ac6`; run [47499821734](https://github.com/Joka-kun/tachyon/actions/runs/47499821734): Frontend/Locale and ShellCheck passed, Rust queued. Base is older #180 head `5e8d1a4d`; rebase and integrate with #257 before promotion |
| #256 | Subscription refresh revision guard | Reject memory-only refresh results if Store revision changed during fetch; avoid empty-result clones and commit boxed candidates directly | Head `38610652`; run [47499847695](https://github.com/Joka-kun/tachyon/actions/runs/47499847695): ShellCheck passed, Frontend/Locale in progress, Rust pending. Currently based on superseded #231; rebase onto #257 before merge |
| #257 | Consolidated mirror publisher | Cancellation-safe per-AppState gate, blocking-pool JSON/cache work, bounded Store-revision retries, pending-seed retry and UCI import/rollback baseline separation | Head `1ecb7b4b`, based on current #180 head `a36063fc`; run [47500075885](https://github.com/Joka-kun/tachyon/actions/runs/47500075885) queued. Preferred mirror candidate; must integrate/reconcile #253 lock order and #256 subscription guard |

| #237 | REST replacement and restore regressions | Route-level success parity, stale revision conflict with unchanged JSON/UCI mirrors, and restore validation | Head `e74e7489`; run [47499356483](https://github.com/Joka-kun/tachyon/actions/runs/47499356483) is queued/in progress; clean replacement for closed #226 |
| #242 | Revision-pinned synchronous mirror publisher | Capture projection with Store revision, retry on races, separate JSON publication from section-cache refresh | Head `aeb5b1d9`; run [47499178922](https://github.com/Joka-kun/tachyon/actions/runs/47499178922) in progress. Alternative to #231/#252; do not merge both publisher stacks |
| #244 | Subscription refresh revision guard | Prevent stale memory-only subscription results from overwriting newer Store state | Head `51ea5ea1`; run [47499188862](https://github.com/Joka-kun/tachyon/actions/runs/47499188862) queued/in progress; child of #242 |
| #247 | Paired seed capture experiment | Earlier shared no-pending rebase approach | Closed/superseded by #231 after UCI import regression; do not merge |
| #248 | Earlier revision-pinned offload child | First attempt to pin Store revision in #231 | Closed/superseded by #252 after #231 parent advanced; do not merge |
| #252 | Revision-pinned cancellation-safe publisher | Child of #231; hold Store read guard only through JSON map merge/persistence, release before derived-cache build, keep owned per-AppState gate through blocking worker | Head `1f8e2772`; run [47499466728](https://github.com/Joka-kun/tachyon/actions/runs/47499466728): ShellCheck passed, Frontend/Locale in progress, Rust/target pending. Candidate stack #231+#252; compare with #242+#244 |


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
| #233 | CLI early-command Store bypass | Classify early diagnostic/state handlers and skip the full Store clone when the command only needs Core/live state | Head `464c3c82`; exact-head run [47498800421](https://github.com/Joka-kun/tachyon/actions/runs/47498800421) is in progress after early-command classification and Clippy fixes |
| #186 | Streaming snapshot metadata listing | Parse native snapshot metadata without materializing large store/config payloads; use a streaming MapAccess visitor for direct and wrapped profiles; retain legacy compatibility parser | Exact-head run 47452570319 passed Frontend/Locale, ShellCheck, Full/Light format, Clippy, tests (including 4 MiB allocation guard), Pure-Rust, MIPS32, musl, ARMv6/ARMv7 and ARM64 package qualification |
| #170 | Test-only Store lock accessor visibility | Keep blocking_read/write behind cfg(test) and narrow to pub(crate) | Exact-head run 47451615016 completed successfully across Frontend/Locale, ShellCheck/Packager, Full/Light formatting, Clippy, unit tests, Pure-Rust, MIPS32, musl cross-compilation, ARMv6/ARMv7 and ARM64 package artifact upload |
| #183 | Iterative JSON redaction | Use an explicit work stack for in-place redaction and redact AI Doctor's owned context without a second full-tree copy | Independent hardening, not the AI Doctor future-stack fix; exact-head run 47453039003 passed Frontend/Locale, ShellCheck, Full/Light format, Clippy, tests (including deep nesting), Pure-Rust, MIPS32, musl, ARMv6/ARMv7 and ARM64 package qualification |
| #178 | Config-validation settings projection | Copy only the 79 settings fields read by config validation/compilation from the 229-field `GlobalSettings` | Exact-head run 47454133408 passed all four jobs; Draft pending review and same-device benchmark |
| #180 | Serialized JSON/UCI mirror publication | Per-AppState mirror gate, generation-ordered seeds and three-way current-map merge; Store guard released before JSON/cache/file work | Head `5e8d1a4d`; exact-head run [47497358194](https://github.com/Joka-kun/tachyon/actions/runs/47497358194) passed all jobs, including ARM64 package qualification. Keep as the canonical parent; offload is isolated in child #231 |
| #253 | JSON/UCI writer serialization | Enforce global UCI -> per-AppState mirror lock order across public seed capture/full publication and direct UI, language, DNS, desync and watchdog writers; preserve the cache-only fast path | Head `93fd3ac6`; run [47499821734](https://github.com/Joka-kun/tachyon/actions/runs/47499821734): ShellCheck passed, Frontend/Locale in progress, Rust/target pending. Based on #180 head `5e8d1a4d`; rebase after parent #180 stabilizes at `a36063fc`. Does not replace non-UCI Store revision pinning (#194/#252) |
| #190 | LAN client read projection | Capture bypass IPs into a HashSet, release Store guard before DHCP/ARP/Keenetic discovery, classify with average O(1) lookup | Exact-head run 47454064849: Frontend/Locale and ShellCheck passed; Rust qualification is in progress at ARMv6/ARMv7 package build, ARM64 pending |
| #202 | UBUS Clash lookup projection and lock scope | Copy only sections, outbound sources, balancers and outbound groups; release the group-latency read guard before Core I/O | Exact-head run 47492389203 passed all four jobs, including ARM64 package qualification; Draft pending review/benchmark |
| #204 | Async lock lifetime follow-up | Release Store read lock before Telegram Core child checks and LiveTelemetry write lock between batch probe completions | Stacked on #202 at `f33a4360`; run 47492485775 is in progress |
| #205 | REST response lock scope | Build owned response values under read guards, then write to the client socket after release | Head `02e6d883`; exact-head run [47492965380](https://github.com/Joka-kun/tachyon/actions/runs/47492965380) passed all four jobs. Later rerun was cancelled; the alternative #217 child is closed |
| #194 | Revision-pinned JSON mirror publication | Pair each mirror projection with its Store revision and serialize the atomic JSON-map publish | Current head `d507a130`; run [47496994131](https://github.com/Joka-kun/tachyon/actions/runs/47496994131): ShellCheck passed, Frontend/Locale in progress, Rust/target pending. Keep isolated until rebased onto the qualified #180 parent |
| #197 | Section-cache Store projection | Candidate narrow copy of `sections`, `outbound_sources`, `outbound_groups` and `balancers` for cache-only refreshes | Closed; not integrated into #180 |
| #203 | Config-plan reference indexes | Reuse borrowed source/group/balancer ID indexes and preserve duplicate-ID semantics | Head `9f9844c2`; exact-head run [47495027498](https://github.com/Joka-kun/tachyon/actions/runs/47495027498) is in progress |
| #220 | CLI LiveTelemetry projection | Replace the unconditional full LiveTelemetry clone with command-specific event/job/latency read models and scalar Core/LKG fields | Head `8a427812`; exact-head run [47497199540](https://github.com/Joka-kun/tachyon/actions/runs/47497199540) passed all jobs, including ARM64 package qualification. Child #230 moves event/job-only methods before the Store clone |
| #230 | CLI live-only Store bypass | Dispatch event/job read and mutation commands before cloning `RouterStoreData`; reuse #220's LiveTelemetry read model | Head `c9d16974`; exact-head run [47498258352](https://github.com/Joka-kun/tachyon/actions/runs/47498258352) is in progress after an earlier proxy-cache unit-test failure; investigate if it recurs |
| #213 | UCI rollback baseline consistency | Capture Store and JSON/UCI baseline from one revision and rebase managed fields before rollback seed creation | Closed; follow-up is now PR #234 |
| #214 | Bounded DEFLATE decoder | Isolate RFC 1950/1951 and Qt `qCompress` decoding; bulk-copy overlapping LZ77 matches | Head `c7afbad3`; exact-head run [47494954777](https://github.com/Joka-kun/tachyon/actions/runs/47494954777) passed all four jobs, including ARM64 package qualification |
| #215 | Mirror seed generation follow-up | Keep captured seeds payload-only and assign generations only after a successful Store transaction | Closed without integration; current baseline-rebase work is in #234 |
| #216 | Fixed Huffman table cache | Cache fixed DEFLATE tables with `OnceLock` and isolate dynamic table construction | Head `aac6fa99`; exact-head run [47495667741](https://github.com/Joka-kun/tachyon/actions/runs/47495667741) passed; keep Draft pending review and matched-device benchmark |
| #217 | JSON/cache synchronization projection | Alternative detached projection and `spawn_blocking` path based on #205 | Closed as superseded; do not revive |
| #222 | Mirror cache publication offload | Candidate to move JSON/UCI publication and section-cache generation to `spawn_blocking` | Closed as an overlapping alternative; #231 is the current offload candidate, stacked on #234 |
| #226 | REST full-store replacement regressions | Verify successful replacement publishes matching JSON/UCI and a concurrent Store write during async preparation returns HTTP 400 without changing either mirror | Closed unmerged after exact-head formatting failure; tests are not integrated. Recreate/rebase only after #180's parent protocol is stable |
| #229 | Ready-made DEFLATE backend | Replace custom RFC 1950/1951 decoding with a bounded `miniz_oxide 0.9.1` core adapter while preserving Qt framing, CINFO window, Adler-32, output limit and trailing-input semantics | Head `70118f51`; exact-head run [47499150384](https://github.com/Joka-kun/tachyon/actions/runs/47499150384) is in progress after rustfmt and Clippy fixes. Qt's 4-byte prefix is treated as a bounded capacity hint; no performance claim until matched-device benchmark |
| #234 | Store-to-JSON baseline rebase | Rebuild Store-managed JSON/UCI fields from the exact captured Store projection while preserving frontend/concurrent extensions | Head `02a98bb5`; exact-head run [47499259717](https://github.com/Joka-kun/tachyon/actions/runs/47499259717) is in progress; sibling alternative to #231 on #180, not to merge alongside it |
| #231 | Cancellation-safe mirror offload | Move JSON/UCI and section-cache publication, including no-pending Store rebase, to `spawn_blocking` with an owned per-AppState gate | Head `e05833a0`; based directly on #180 and a sibling alternative to #234. It separates ordinary UCI import from Store-consistent rollback baseline capture; exact-head run [47499238295](https://github.com/Joka-kun/tachyon/actions/runs/47499238295) is in progress |
| #228 | miniz_oxide decoder experiment | Initial non-wrapping prototype | Closed and superseded by #229; do not treat as active or merge alongside the custom #214/#216 backend |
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
- [ ] Qualify #253's deterministic UCI-writer serialization tests and exact-head Full/Light CI; rebase it onto the final #180 parent before integration. Keep non-UCI Store revision pinning (#194/#252) as a separate required invariant; do not merge competing publishers.
- [ ] Reconcile #193/#194 after #180 qualifies; PR #215 is closed and must not be treated as an active follow-up. If seed semantics still require a code change, create one focused child from the final green parent.
- [ ] Keep #197 closed; its section-cache projection is not integrated. Re-evaluate only if a measured cache-only clone reduction justifies a new focused child.
- [ ] Compare custom #214/#216 against the `miniz_oxide` alternative #228. Preserve bounded output, Qt qUncompress size-hint semantics with an independent output cap, zlib CINFO/window, Adler-32 and trailing-input rejection. Wait for #228 Full/Light CI, then compare release package size and matched-device latency/CPU/RSS before choosing one backend; never merge both.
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

- PR #180 remains the canonical JSON/UCI publisher. Exact-head Rust/target qualification is still in progress.
- PR #226 adds route-level full-store replacement regressions. An earlier stale-conflict attempt returned HTTP 200 instead of 400; the branch now uses a more realistic test harness and formatting corrections, but the latest exact-head Rust run is still pending.
- PRs #217 and #222 remain closed unmerged alternatives.
- PR #214 and #216 now carry the Qt size-hint correction: the four-byte big-endian field is a bounded initial-capacity hint, not an exact output-length assertion. The hint is capped at 64 KiB and the application output limit remains authoritative. #214/#216 have fresh CI runs pending after this correction.
- Draft PR #228 is the `miniz_oxide` alternative. Its initial test failure came from an incorrect Adler-32 fixture; the fixture was corrected and subsequent formatting/Qt-hint updates are being requalified. It still needs parity review for nonzero-leading Qt hints before promotion.
- Official Qt reference: `QByteArray::qUncompress` documents the four-byte expected size as an initial buffer hint that may be too small and that output can grow beyond it: https://doc.qt.io/qt-6/qbytearray.html.
- The active #119 baseline contains no root `tmp_msg.txt`; the cleanup audit found no safe file deletion.
### Next execution order

1. Complete exact-head qualification of #180 current head `a36063fc`; last fully green parent is `5e8d1a4d`.
2. Treat #257 as the consolidated mirror candidate. Integrate/reconcile #253's UCI → per-AppState mirror lock order and rebase #256's subscription revision guard onto #257. Do not merge the superseded #231/#242/#252 alternatives separately.
3. Rebase #237 route replacement/restore regressions onto current #180 (or the final mirror parent) and qualify the exact combined head.
4. Qualify CLI snapshot stacks: #220 → #230 → #236 → #254 for method-specific/live/filesystem routes, and #182 → #233 for early CLI dispatch. Preserve fallback for methods that still require a Store snapshot; avoid placeholder Store objects.
5. Qualify custom #214/#216 versus ready-made #229. Preserve Qt size-hint semantics, CINFO window, Adler-32, output cap and trailing-input rejection. Select one decoder only after Full/Light, ARM and matched-device size/latency/CPU/RSS comparison.
6. Benchmark the chosen mirror and decoder paths on target hardware. Do not claim percentage improvements from CI-host measurements.
7. Re-audit the exact integrated tree before deletion. Active #119 has no root `tmp_msg.txt`; PR #243 was closed unmerged and no file was deleted.

No PR was merged, no package was promoted, no tracked file was deleted, and no Core/router/service/deployment action was performed.


## Stack correction — 2026-12-05 08:43 UTC

The mirror stack has since consolidated further; this section supersedes the earlier #231/#242 snapshot above.

- PR #257 is now the preferred integrated candidate, direct child of #180 at `1ecb7b4bd7715059ae2a4694defe9ca0d45f7405`. It combines blocking-pool publication, owned cancellation-safe gate transfer, bounded Store-revision retries, retry-seed baseline rebasing, the rollback-only no-pending rebase, and the narrow cache projection. Exact-head run [47500075885](https://github.com/Joka-kun/tachyon/actions/runs/47500075885) is queued after ShellCheck/Packager passed.
- PR #259 is the simpler offload-only candidate at `ed32923cfa11631057d057484f02eab5ebb0ce52`, run [47500128242](https://github.com/Joka-kun/tachyon/actions/runs/47500128242) in progress. It remains useful as a comparison/fallback, but do not merge both publisher implementations. Prefer #257 if its revision-retry tests and exact-head qualification pass.
- PR #231 is closed/superseded by #259; PR #242 is closed. PR #234 is closed/superseded by the consolidated mirror stack.
- PR #229 miniz_oxide decoder: head `01d0fe0e301306a6010e060c04eb0b73fd1581d4`, run [47499970401](https://github.com/Joka-kun/tachyon/actions/runs/47499970401); ShellCheck and Frontend passed, Rust Check/Test/Pure-Rust Audit queued.
- PR #230 live-only CLI fast path: head `a96df4eadff0808a122690d0f27b75cc4cf1f88f`, run [47500140213](https://github.com/Joka-kun/tachyon/actions/runs/47500140213); ShellCheck passed, Frontend/Locale in progress. PR #220 parent has passed.
- PR #243 cleanup was closed without merge; `tmp_msg.txt` remains tracked. No files were deleted.


## Latest continuation — 2026-12-05 08:44 UTC

- PR #253 current head is `a9fc71ff`. Run [47500595253](https://github.com/Joka-kun/tachyon/actions/runs/47500595253) has Frontend/Locale and ShellCheck/Packager in progress; Rust/target qualification has not started on this head. Keep #253 Draft.
- PR #253 remains based on the earlier #180 head `5e8d1a4d`; the #180 parent has advanced to `a36063fc`. Rebase/port after the parent stabilizes. Its lock-order changes must be integrated with the cancellation-safe, revision-pinned publisher in #257 before promotion; the focused branch alone does not prove cancellation safety for an interrupted UCI mutation.
- PR #257 is the current consolidated mirror candidate on head `1ecb7b4b`, based on the latest #180 line. Run [47500075885](https://github.com/Joka-kun/tachyon/actions/runs/47500075885): ShellCheck passed; Frontend/Locale queued; Rust and ARM64 qualification pending. A newer run was cancelled after another branch update, so qualify the exact current head.
- Earlier offload branches #231/#252 and alternative #259 are closed/superseded; do not revive their stale bases. Keep #194's non-UCI Store revision invariant represented in #257.
- PR #220 remains fully qualified, including ARM64 package provenance. No tracked files were deleted.
