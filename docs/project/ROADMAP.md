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

## Latest continuation — 2026-12-05 07:48 UTC

### Exact-head qualification status

- PR #180 latest head: `0347ef6e8c1bb9f9d4245b40b9121acc83643128`. Run `47495609516`: Frontend/Locale and ShellCheck/Packager passed; Rust Check/Test/Pure-Rust Audit is still running. Keep Draft.
- PR #197 latest head: `fd642e7f59f0e73c71909dfbeb0ef653aaa13c55`. The formatting-only fix is pushed. Run `47495559556`: Frontend/Locale and ShellCheck/Packager passed; Rust Check/Test/Pure-Rust Audit is still running. Its base is stale relative to current #180: comparison shows 12 commits ahead and 1 behind. Rebase onto the final #180 head only after #180 stabilizes.
- PR #216 latest head: `aac6fa9917b10be4e45a2bfd90e27de0ab2c7e6d`. The earlier E0597 lifetime issue in fixed/dynamic table selection has been corrected with an explicit match. Run `47495667741`: ShellCheck passed; Frontend/Locale is still running.
- PR #217 is closed unmerged and superseded. Do not revive its independent process-global JSON ordering mutexes.
- PR #219 is the canonical offload follow-up, stacked directly on PR #180 at exact base `0347ef6e8c1bb9f9d4245b40b9121acc83643128`. It changes only `src/ubus_bridge.rs`: the per-AppState mirror guard remains held until `spawn_blocking` completes; Store read guards are released before blocking serialization/cache/file work; pending generations are marked published only after successful worker completion; worker failures are logged and leave pending seeds available. Verified the branch contains no `JSON_SYNC_ORDER_LOCK` / `JSON_SYNC_LOCK`. Run `47495737663`: ShellCheck passed; Frontend/Locale is running.
- A passing run on a prior head does not qualify the latest commit.

### Mirror publication integration decision

Use PR #180's per-`AppState` `mirror_sync_lock` as the only publication-order boundary. PR #219 supersedes #217 and correctly stacks on #180 rather than #205. The blocking worker is subordinate to the existing mirror gate; it does not introduce another global ordering lock. Keep #219 Draft until exact-head Full/Light Rust checks, tests, portability and package provenance pass.

PR #215 is also stacked on an older #180 base. The current #180 head comparison shows it 5 commits ahead / 7 behind; rebase only after the parent protocol is stable. Treat #193/#194/#197/#213/#215 as dependent mirror work, not independent implementations to merge in parallel.

### Cleanup decision

No tracked files or dependencies were removed in this continuation. The existing audit found no safe orphan; generated locale mirrors, Full/Light LuCI assets, packaging scripts, migration fixtures and compatibility inputs remain protected. Do not use filename heuristics or broad cleanup commands as deletion evidence.

### Next actions

1. Complete exact-head CI for #180 and resolve any non-format failures before promoting its mirror protocol.
2. Rebase and qualify #197 against the final #180 head; preserve its four-field cache projection and full-vs-projection parity tests.
3. Complete #216 Full/Light Clippy, tests, portability and package qualification after the lifetime correction.
4. Qualify #219 on its exact head; verify the mirror guard remains held through blocking work and pending seeds are retained on worker failure.
5. Keep all PRs Draft and do not merge, promote packages, install, restart services or deploy.
6. Continue same-device benchmarks for p50/p95 latency, CPU, RSS, allocations and lock wait/hold before making numeric performance claims.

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


## Current continuation — 2026-12-05 07:56 UTC

### Canonical mirror publication stack

- PR #180 latest head: `ba57d518e33cc674d536326e036ee7bf47bb1246`. The previous head failed Clippy because `MirrorSectionsSeed::payload_from_seed` was unused in the parent. The helper is now child-only in #219; it was removed from #180 to keep the parent independently warning-free. Exact-head run `47496477821` is in progress.
- PR #219 latest head: `6a5400768710a5c7c818136c51cd95e432037745`, currently based on earlier #180 head `0347ef6e8c1bb9f9d4245b40b9121acc83643128`. Comparison with current #180 shows 12 commits ahead / 2 behind; rebase only after the parent exact-head qualification is stable. Exact-head run `47496525385` is in progress.
- #219 is the sole canonical offload candidate. It moves full JSON/UCI/cache publication, pending-seed publication and seed-map snapshot cloning to `spawn_blocking`; keeps the per-`AppState` `mirror_sync_lock` held until the worker completes; releases Store read guards before serialization and filesystem work; and marks a seed published only after successful persistence.
- Cache-only refresh without a pending seed uses the four-field `section_cache_projection` (sections, outbound sources, outbound groups, balancers). Pending-seed refresh uses the wider mirror projection. A parity test compares the projected cache builders with the full Store builders.
- The worker helper reports `JoinError` without panicking and returns the worker result. The branch has no second process-global JSON ordering mutex.
- PR #197's section-cache projection is already incorporated in #219 and #197 is closed as superseded. PRs #217, #221, #222 and #224 are also closed as superseded; PR #223's stale docs branch is closed. Do not revive duplicate publisher implementations.

### Other active qualification

| PR | Latest head / run | State and next gate |
|---|---|---|
| #216 fixed Huffman cache | `aac6fa9917b10be4e45a2bfd90e27de0ab2c7e6d` / `47495667741` | Rust qualification still running after the explicit-match lifetime fix; require Full/Light tests, portability and package checks |
| #220 CLI LiveTelemetry projection | `1a74d9a33e48ed9fd63dd6e02ef43aac147be82a` / `47496417091` | Clippy fixture initialization fix pushed; exact-head qualification running |
| #215 mirror seed baseline | `97475e6e6cabdf94eb127ff7efacf41b0996508e` | 13 commits ahead / 2 behind current #180; rebase after parent stabilizes |
| #210 Smart Detect/LKG I/O | `7f165202d1b2887d851102d5be5d52e95076497b` / `47493878165` | Previously passed all four qualification jobs; this does not qualify a later combined tree |
| #214 bounded DEFLATE extraction | `c7afbad3129a035d0a9cce2455822e1ace39729e` | Keep Draft until exact-head Rust, portability and ARM package qualification complete |

### Writer-coverage audit

Keep one documented lock order and one publication-order protocol. Do not add a second process-global JSON lock to compensate for missed writers. Audit every production `persist_json_sections` callsite and classify it as: (a) already inside the canonical transaction/mirror gate, (b) guarded by the UCI entrypoint, or (c) requiring conversion to a state-aware publisher. Add a deterministic interleaving test for every uncovered writer before changing lock structure.

### Mature DEFLATE alternative

Before accepting the custom DEFLATE implementation in #214/#216, compare it with mature Rust implementations:

- [`flate2`](https://docs.rs/flate2/latest/flate2/) 1.1.11 defaults to a pure-Rust `miniz_oxide` backend and does not require a C compiler.
- [`miniz_oxide`](https://docs.rs/miniz_oxide/latest/miniz_oxide/) 0.9.1 exposes a bounded zlib decoder (`decompress_to_vec_zlib_with_limit`).
- [`flate2::bufread::ZlibDecoder`](https://docs.rs/flate2/latest/flate2/bufread/struct.ZlibDecoder.html) exposes `total_in()`, which can be used to verify exact compressed-stream consumption.

The Qt `qCompress` length prefix can be validated outside the library. Preserve the current maximum-output bound, Adler-32 validation, exact declared-length check and trailing-byte rejection. Benchmark the library and custom decoder on target ARMv6/ARMv7 hardware, including binary size and peak allocation, before choosing. Do not retain a 400+ line custom parser solely because it can be optimized; do not add a dependency solely because it is mature.

### Updated execution order

1. Complete exact-head CI for #180 `ba57d51`; resolve any non-format failures before promoting its mirror protocol.
2. Rebase #219 and #215 onto the final #180 head; complete Full/Light tests, Clippy, portability and package provenance for the resulting exact heads.
3. Complete #216 and #220 exact-head qualification.
4. Compare the custom DEFLATE implementation with `flate2`/`miniz_oxide` on target hardware.
5. Continue same-device p50/p95 latency, CPU, RSS, allocation and lock wait/hold measurements.
6. Keep cleanup conservative: no tracked-file deletion without consumer, build, packaging and migration-fixture evidence.

No PR was merged, no package was promoted, no install/service restart/deployment occurred, and no tracked file was deleted.
