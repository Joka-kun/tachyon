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
| #180 | Serialized JSON/UCI mirror publication | Per-AppState mirror gate, narrow `mirror_sync_projection`, generation-ordered seeds and three-way current-map merge; Store guard released before JSON/cache/file work | Head `0347ef6e`; exact-head run [47495609516](https://github.com/Joka-kun/tachyon/actions/runs/47495609516) is in progress. Frontend/Locale and ShellCheck/Packager passed; Rust Full/Light, Clippy, tests and target qualification are pending. PR #222 is stacked on this head to offload publication. Keep Draft |
| #190 | LAN client read projection | Capture bypass IPs into a HashSet, release Store guard before DHCP/ARP/Keenetic discovery, classify with average O(1) lookup | Exact-head run 47454064849: Frontend/Locale and ShellCheck passed; Rust qualification is in progress at ARMv6/ARMv7 package build, ARM64 pending |
| #202 | UBUS Clash lookup projection and lock scope | Copy only sections, outbound sources, balancers and outbound groups; release the group-latency read guard before Core I/O | Exact-head run 47492389203 passed all four jobs, including ARM64 package qualification; Draft pending review/benchmark |
| #204 | Async lock lifetime follow-up | Release Store read lock before Telegram Core child checks and LiveTelemetry write lock between batch probe completions | Stacked on #202 at `f33a4360`; run 47492485775 is in progress |
| #205 | REST response lock scope | Build owned response values under read guards, then write to the client socket after release | Head `02e6d883`; exact-head run [47492965380](https://github.com/Joka-kun/tachyon/actions/runs/47492965380) passed all four jobs. Later rerun 47494901589 was cancelled; #217 is stacked on this head |
| #194 | Revision-pinned JSON mirror publication | Pair each mirror projection with its Store revision and serialize the atomic JSON-map publish | Head `c681c39f`; run [47495186013](https://github.com/Joka-kun/tachyon/actions/runs/47495186013) failed Rust compilation on stale mirror-test APIs. Its base `f6518170` is 106 commits behind current #180 HEAD; rebase only after #180 stabilizes |
| #197 | Section-cache Store projection | Copy only `sections`, `outbound_sources`, `outbound_groups` and `balancers` for cache-only refreshes | Head `fd642e7f`; run [47495559556](https://github.com/Joka-kun/tachyon/actions/runs/47495559556) is in progress. Base `0beef634` is 85 commits behind current #180 HEAD; rebase before promotion |
| #203 | Config-plan reference indexes | Reuse borrowed source/group/balancer ID indexes and preserve duplicate-ID semantics | Head `9f9844c2`; exact-head run [47495027498](https://github.com/Joka-kun/tachyon/actions/runs/47495027498) is in progress |
| #213 | UCI rollback baseline consistency | Capture Store and JSON/UCI baseline from one revision and rebase managed fields before rollback seed creation | Head `5444e985`; run [47495465865](https://github.com/Joka-kun/tachyon/actions/runs/47495465865) failed Rust formatting. Base `3501a90f` is one commit behind current #180 HEAD; rebase after parent qualification |
| #214 | Bounded DEFLATE decoder | Isolate RFC 1950/1951 and Qt `qCompress` decoding; bulk-copy overlapping LZ77 matches | Head `c7afbad3`; exact-head run [47494954777](https://github.com/Joka-kun/tachyon/actions/runs/47494954777) is in progress. #216 is stacked on this branch |
| #215 | Mirror seed generation follow-up | Keep captured seeds payload-only and assign generations only after a successful Store transaction | Head `9ea6155a`; run [47495564359](https://github.com/Joka-kun/tachyon/actions/runs/47495564359) failed at `cargo fmt --check` only. Base `3501a90f` is one commit behind current #180 HEAD and GitHub reports not mergeable; rebase and rerun after parent qualification |
| #216 | Fixed Huffman table cache | Cache fixed DEFLATE tables with `OnceLock` and isolate dynamic table construction | Current head `f006331e`; run [47495562579](https://github.com/Joka-kun/tachyon/actions/runs/47495562579) was cancelled before Rust qualification. No passing exact-head run yet; rerun required |
| #217 | JSON/cache synchronization projection | Alternative detached projection and `spawn_blocking` path based on #205, with additional global sync-order locks | Head `2ea84244`; run [47495515040](https://github.com/Joka-kun/tachyon/actions/runs/47495515040) has Frontend/Locale and ShellCheck/Packager passed; Rust is in progress. Do not merge as a second publisher; compare against canonical #180/#222 first |
| #222 | Mirror cache publication offload | Offload JSON/UCI publication and section-cache generation through `spawn_blocking` while retaining #180's per-AppState mirror gate and generation semantics | Head `1e5c8dc0`; run [47495841585](https://github.com/Joka-kun/tachyon/actions/runs/47495841585) has Frontend/Locale and ShellCheck/Packager passed; Rust qualification is in progress. Stacked on #180; Draft |
| #210 | Smart Detect and Telegram LKG file I/O | Read cooldowns before taking the runtime write lock; move LKG file parsing to spawn_blocking outside Store/Live locks | Head `7f165202`; exact-head run 47493878165 in progress after rustfmt-only correction |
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
- [ ] Qualify #180's serialized publisher on exact head `0347ef6e`; verify REST/UBUS/CoreManager/startup/Telegram call sites, narrow projection parity, commit-ordered seed generations, pending-seed retention, UCI rollback baseline reissue and failed-transaction mirror preservation.
- [ ] Resolve the remaining direct partial-writer race with a deterministic test. Keep #193/#194 as alternatives until #180's pending-seed path is proven; do not merge competing publishers.
- [ ] Rebase #193/#194 and #213/#215 onto the final qualified #180 head; #193's three-way delta, #194's atomic map publication and the rollback-baseline follow-ups must be reviewed together, not integrated as competing mirror publishers.
- [ ] Rebase #197 from its 85-commit-old base onto the final qualified #180 head; re-run projection parity and exact-head CI.
- [ ] Qualify #214/#216 together; preserve bounded output, exact Qt length, zlib header/window and Adler-32 checks. Re-run #216 after its cancelled exact-head workflow; benchmark before claiming decoder speedups.
- [ ] Treat #217 as an alternative implementation, not a second publisher. Qualify #222 as the canonical `spawn_blocking` integration on #180's per-AppState mirror gate; port only any unique #217 call-site changes after exact diff review, then close/supersede the duplicate path.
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

| 2026-12-05 | Added source-save pre-parse revision guard and scoped panel-auth compare-and-apply as separate API PRs. | PR #200 and #201 are Draft; exact-head CI runs 47492478293 and 47492504890 are in progress after rustfmt-only corrections. |
| 2026-12-05 | Reviewed subscription refresh conflict handling against the mirror publisher stack. | PR #198 is not qualified; a whole-Store revision guard may reject unrelated writes and needs a targeted race test. |
| 2026-12-05 | Reassessed mirror publication follow-ups. | PR #193/#194 are stacked on older #180 heads and must be reconciled after #180's latest head stabilizes. |

| 2026-12-05 | Reconciled the current mirror, read-path, config-plan and DEFLATE PR heads against exact GitHub CI runs. | #180 is on `0347ef6e` with run 47495609516 in progress; #197/#203/#214/#215/#216/#217 are awaiting exact-head qualification; #194 and #213 expose stale-parent/API or formatting failures and must be rebased only after #180 stabilizes. No files were deleted because the current evidence still establishes no safe orphan. |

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


## 2026-12-05 — mirror publication offload and architecture review

- PR #180 remains the canonical mirror-publication parent at head `0347ef6e`. Its source now uses `RouterStoreData::mirror_sync_projection()`, which copies the audited inputs for JSON/UCI serialization and section-cache generation while excluding the LAN device registry and process-local revision.
- PR #222 is a Draft child of #180 at head `1e5c8dc06f57595433f83f64b53c90acef7ce5b4`. It moves synchronous JSON/UCI publication and section-cache generation to `spawn_blocking`, keeps the per-AppState mirror gate held until completion, and marks a seed generation only after successful publication. Run `47495841585`: Frontend/Locale and ShellCheck/Packager passed; Rust qualification is still running.
- PR #217 is an alternative implementation based on #205. Its extra global ordering/write mutexes overlap with #180's per-AppState publication gate. Do not merge it independently. Compare any unique call-site changes and port only what is required into the canonical #180/#222 stack.
- PR #215 is one parent commit behind current #180 and is currently not mergeable. Its latest run `47495564359` failed only at rustfmt; rebase and re-run after #180's exact head qualifies.
- PR #214 at head `c7afbad3` remains in exact-head Rust qualification (run `47494954777`). PR #216 at current head `f006331e` has no completed qualifying run; run `47495562579` was cancelled. Re-run before promotion.
- Evaluated `miniz_oxide 0.9.1` as a ready-made DEFLATE alternative. It is a pure-Rust, no-unsafe implementation and exposes bounded zlib decompression, but its convenience API does not expose exact input consumption. Preserving this project's strict trailing-input, CINFO/window, Qt `qCompress`, exact-length and output-bound behavior requires a lower-level adapter and additional tests. It also adds a dependency and diverges from the upstream-owned decoder. Do not replace the current implementation until semantic parity and matched target-hardware benchmarks demonstrate a clear benefit. References: [crate documentation](https://docs.rs/miniz_oxide/0.9.1/miniz_oxide/) and [bounded zlib API](https://docs.rs/miniz_oxide/0.9.1/miniz_oxide/inflate/fn.decompress_to_vec_zlib_with_limit.html).
- Cleanup remains conservative: the exact #119 cleanup audit found no safe orphan, and no tracked files were deleted.

### Next execution order

1. Complete exact-head Full/Light formatting, Clippy, tests, Pure-Rust audit, cross-target checks and ARM64 package qualification for #180.
2. Complete the same qualification for child #222; review the blocking-task failure path and mirror ordering.
3. Rebase #215 onto the final qualified #180 head, fix rustfmt and rerun exact-head CI.
4. Re-run #216 on its current head and complete #214/#216 qualification; preserve all decoder validation semantics.
5. Reconcile #217 against #180/#222; keep only one canonical production publisher.
6. Run matched same-device CPU, RSS, allocations, p50/p95 latency and lock wait/hold benchmarks before making numeric performance claims.
7. Re-audit the exact integrated tree before any tracked-file deletion.

No PR was merged, no package was promoted, no files were deleted, and no Core/router/service/deployment action was performed.


## 2026-12-05 08:36 UTC — current qualification and review gates

This checkpoint supersedes earlier status entries for PRs #180, #220, #226, #229–#238.

- **PR #180** current head `a36063fcea12627366df3932f1f93a584b39b939`. Previous head `5e8d1a4d` passed Frontend/Locale, ShellCheck/Packager, Rust formatting, Clippy, tests, Pure-Rust audit and ARM package qualification. The new head changes only the test-only JSON-section path to a process-local temp file; exact-head requalification is running. Keep Draft until the new head passes.
- **PR #237** is the canonical REST replacement regression branch, head `60b23b069f240e7847cbf8d1dd9578608e92961d`, based on old #180 head `5e8d1a4d`. It covers successful full PUT, deterministic stale revision conflict, and invalid restore preserving Store/JSON/UCI. Tests use a 2 MiB stack. Frontend and ShellCheck were running; Rust/package qualification pending. Rebase onto final #180 head after it stabilizes.
- **PR #226** was closed as a stale-base duplicate, superseded by #237. Do not revive it.
- **PR #231** current offload candidate, head `2ab08ae4a669bafb58c6bec0e382a4032870f9d4`, based on #180 head `5e8d1a4d`. It transfers an owned mirror gate into the blocking worker and has a Store-revision-pinned retry loop. Remaining correctness gate: persistence failure and retry after a no-seed publication (including retry-limit exhaustion) still lack a retry-pending marker or propagated error. Rebase onto final #180 head and qualify only after this is addressed.
- **PR #234** was closed after its no-pending rollback rebase overwrote unapplied UCI edits; do not reuse that intermediate branch. The current #231 branch is based directly on #180 and does not carry the failing #234 change.
- **PR #229** current direct `miniz_oxide 0.9.1` candidate, head `c702853f50eef43e22dda45fc71bdfdaabf9bece4`. ShellCheck passed and Frontend/Locale was running; Rust/package qualification pending. The qCompress prefix is treated as an initial-size hint, not an exact-length assertion; tests now explicitly reject the four-byte empty Qt frame at the VPN-payload boundary. No performance claim until matched-device benchmarks.
- **PR #230** live-only CLI query optimization, head `c9d16974866b7d833e51be526ca8eaf0cbc75d72`. Frontend/Locale, ShellCheck, Rust checks and tests passed; ARM64 package qualification was running. It moves event/job query methods before the full Store snapshot.
- **PR #236** snapshot metadata CLI follow-up, head `427919928e48526a3c5240f4259f6be9b23f3ac8`, child of #230. It moves snapshot list/show/delete filesystem work to the blocking pool before Store cloning; Frontend/Locale and ShellCheck passed, Rust qualification was running after a formatting correction.
- #238 and #234 are closed alternatives. Keep #230/#236 stacked; do not merge parallel duplicate dispatchers.
- No PR was merged, no package was promoted, no install/service/router/deployment action was performed, and no tracked files were deleted.


## 2026-12-05 08:38 UTC — correction to #231 rollback baseline

The current PR #231 head `2ab08ae4a669bafb58c6bec0e382a4032870f9d4` still contains the rollback-only no-pending rebase path inherited from the closed #234 work: `capture_store_and_rebased_json_sections_seed` calls `rebase_json_sections_from_store`, which uses the current JSON mirror as both merge base and current value. That can overwrite unapplied UCI edits to Store-managed fields. The #234 Rust failures demonstrated this for selected-tag rename and 12-hour time format. Do not treat closing #234 as removing this code from #231. Remove this rebase or provide a distinct last-published base/generation before qualifying #231.


## 2026-12-05 08:38 UTC — branch movement update

- PR #180 head remains `a36063fcea12627366df3932f1f93a584b39b939`; its previous head `5e8d1a4d` passed the full matrix, while the current test-only path change is being requalified (Rust job in progress).
- PR #230 exact head `c9d16974866b7d833e51be526ca8eaf0cbc75d72` now has all checks SUCCESS, including the ARM64 package job. It remains Draft and stacked on #220.
- PR #231 head `2ab08ae4a669bafb58c6bec0e382a4032870f9d4` has been rebased onto current #180 head `a36063fc`; Rust checks are running. It still carries the unsafe rollback-only no-pending rebase described above, and no-seed persistence failure still lacks a guaranteed retry.
- PR #236 head `427919928e48526a3c5240f4259f6be9b23f3ac8` is based on #230; Rust checks are running after ShellCheck and Frontend/Locale passed.
- PR #237 head `60b23b069f240e7847cbf8d1dd9578608e92961d` remains based on the previous #180 head `5e8d1a4d`; it must be rebased onto `a36063fc` after #180 stabilizes. Its 2 MiB test stack and formatting corrections are in place; Rust checks are running.
- PR #229 head `01d0fe0e301306a6010e060c04eb0b73fd1581d4`; the Qt size-hint and empty-frame tests are present. New Frontend/Locale and ShellCheck runs are queued; Rust/package qualification has not started on this head.


## 2026-12-05 08:40 UTC — mirror-offload PR supersession

- PR #231 is superseded by **PR #259**, which reapplies the offload work on current #180 head `a36063fcea12627366df3932f1f93a584b39b939`. Do not continue #231.
- PR #259 head `ed32923cfa11631057d057484f02eab5ebb0ce52` retains the owned mirror-gate transfer, blocking-pool JSON/cache work, narrow cache projection and revision-pinned retries. ShellCheck passed; Frontend/Locale was running; Rust/package checks had not completed.
- Review gates on #259: pending-seed capture still publishes/marks a seed without revision pinning; rollback-only no-pending rebase still needs an integration test proving an unapplied UCI edit survives an actual rollback; no-seed persistence failure still lacks a guaranteed retry/propagated error. Do not qualify until all three are resolved.
- #231 is superseded; #234 remains closed. The rollback rebase must not be assumed safe merely because the live JSON map is not mutated during capture.
