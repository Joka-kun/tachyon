# Tachyon Fork — Project Status

Last updated: 2026-12-05 (UTC)

## Current integration parent

- Repository: Joka-kun/tachyon; upstream: Dushnilin/tachyon.
- Target-source boundary: the installed HomeLab deployment is not authoritative and is being replaced; use this fork's source, dependencies, tests, package/build metadata and upstream Tachyon references.
- Parent PR: [#119](https://github.com/Joka-kun/tachyon/pull/119).
- Branch: `qualification/product-upstream-architecture-stack-20261204`.
- Exact parent HEAD: `e3a85107fab63ae4a9b634c5e530ef191bdbb419`.
- Parent stack: #119 is based on PR #125 HEAD `15877bf2b6f4e42f69e6080e60665ee2d5b862d0`; #125 is based on standalone branch `qualification/product-upstream-snapshot-stack-20261204` at `253032fbdacc70ab12dbe6ed0c033445e6a90250`. No open PR currently maps to that base branch.
- Downstream PR #99 is excluded from this qualification. Its head `4c5cb822391f2ab53b2caef223ab16d98bc49372` still targets old #119 head `411f4d83271227398341a1663647505361e25280`; compare against current #119 HEAD e3a851 is 41 ahead / 223 behind. Do not force-rebase #99 until the parent stack is reconciled.
- PR #119 remains Draft and unmerged. No production deployment, router restart, Tachyon Core modification or live-system mutation has been performed.
- Exact-head CI run [47448913835](https://github.com/Joka-kun/tachyon/actions/runs/47448913835) completed successfully: Frontend/Locale, ShellCheck/Packager, Full/Light formatting, Clippy, unit tests, Pure-Rust audit, MIPS32 compatibility, musl cross-compilation, ARMv6/ARMv7 release builds and ARM64 package artifact qualification all passed.
- A later rerun was cancelled; the completed successful run is tied to the same parent HEAD e3a8510.

## Qualification matrix

| PR | Exact branch HEAD | Latest evidence | State |
|---|---|---|---|
| #119 — architecture parent | `e3a85107` | Run 47448913835: all qualification jobs passed | Draft; parent qualified at this exact HEAD |
| #182 — lazy CLI Store snapshot | `b66889c2` | Run 47450522505: Frontend/Locale, ShellCheck/Packager, Rust Check/Test/Pure-Rust and ARM64 package all passed | Draft; based on current parent |
| #186 — streaming snapshot metadata | `66c45b30` | Run 47452570319: all jobs passed, including Full/Light format, Clippy, 4 MiB allocation tests, Pure-Rust, MIPS32, musl, ARMv6/ARMv7 and ARM64 package qualification | Draft; code-only src/snapshots.rs; allocation guard <512 KiB per direct/wrapped read |
| #170 — test-only Store lock accessor visibility | `3066b6ed` | Run 47451615016 completed successfully across Frontend/Locale, ShellCheck/Packager, Full/Light formatting, Clippy, tests, Pure-Rust, MIPS32, musl cross-compilation, ARMv6/ARMv7 and ARM64 package artifact upload | Draft; one-file change in src/store.rs |
| #183 — iterative in-place JSON redaction | `22d52897` | Run 47453039003: all jobs passed, including deep-nesting tests, Pure-Rust, MIPS32, musl, ARMv6/ARMv7 and ARM64 package qualification | Draft; code-only src/ai_doctor.rs and src/crypto_gen.rs |
| #178 — config validation settings projection | `69dffbbee` | Run 47454133408: all four jobs passed, including Rust Full/Light, tests, Pure-Rust audit and ARM64 package qualification | Draft; 79/229 settings-field projection includes list-download proxy inputs; no numeric speedup claimed |
| #180 — serialized JSON/UCI mirror publisher | `5e8d1a4d` | Run 47497358194: Frontend/Locale and ShellCheck passed; Rust Check/Test/Pure-Rust Audit in progress | Draft; mirror gate and generation-ordered seeds are in place, but revision pinning and direct UCI partial-writer coverage remain open |
| #181 — nodes-status source projection | `316eb9ac` | Run 47450409223: all jobs passed | Draft; one-file read-model optimization |
| #190 — LAN client read projection | `8ccb68e7` | Run 47454064849: Frontend/Locale and ShellCheck passed; Rust qualification is in progress at ARMv6/ARMv7 package build; ARM64 pending | Draft; one-file UBUS read-path optimization |
| #206 — config-plan reference indexes | `eb0235fd` | Run 47493218783 in progress after Clippy lifetime fix | Draft; borrowed source/group/balancer indexes replace repeated linear scans; #199 closed because branch prefix did not trigger CI |
| #202 — UBUS Clash lookup projection | `f33a4360` | Run 47492389203: Frontend/Locale and ShellCheck passed; Rust Check/Test/Pure-Rust Audit in progress | Draft; four-collection resolver snapshot; exact-head rustfmt correction applied |
| #204 — async lock lifetime follow-up | `939625bf` | Run 47492485775: Frontend/Locale and ShellCheck passed; Rust qualification in progress | Draft; stacked on #202; no lock held across Core child check or batch probe wait |
| #205 — REST response lock scope | `73514c23` | Run 47492623083: ShellCheck passed; Frontend/Locale in progress; Rust/package pending | Draft; independent on #119 parent; response writes moved outside read-lock scopes |
| #196 — flow-offload compact snapshot | `7872df00` | Run 47454612679 passed all jobs including ARM64 package qualification | Draft; supersedes stale #148 |
| #200 — source-save revision guard | `b0db9d3a` | Run 47492478293 in progress after rustfmt corrections | Draft; captures Store revision before async proxy-link parsing; adds stale-candidate regression test |
| #201 — scoped panel-auth writes | `ae6f737d` | Run 47492825974 in progress; Frontend/Locale and ShellCheck passed, Clippy passed, unit tests running | Draft; compares auth-only fields and rolls back on save failure |
| #198 — subscription refresh conflict guard | `26d87573` | Run 47491986574 failed Clippy because the branch is behind the current mirror parent API | Draft; whole-Store revision check is under review versus source-scoped fingerprint |
| #193 — mirror seed three-way merge | `bc73d2b8` | Closed unmerged | Historical candidate; do not treat as accepted implementation |
| #194 — revision-pinned atomic mirror-map publication | `acc9fb06` | Run 47497599858: Frontend and ShellCheck passed; Rust Check/Test failed; ARM64 package skipped | Draft; based on closed #215 branch, 30 ahead / 8 behind current #180; rebase and combine with UCI writer serialization |
| #208 — UCI writer serialization | `247cd533` | CI cancelled; based on closed #168, 8 ahead / 127 behind #180 | Draft; port UCI → mirror lock order into current stack; stale branch is not mergeable |
| #214 — bounded DEFLATE extraction | `c7afbad3` | Run 47494954777: all four qualification jobs passed | Draft; review and target-device benchmark pending |
| #216 — fixed-Huffman cache / bulk-copy | `aac6fa99` | Run 47495667741: all four qualification jobs passed, including ARM64 package | Draft; review and target-device benchmark pending |
| #219 — blocking mirror/cache offload | `5db367aa` | Closed unmerged | Experimental only; no offload accepted into #180 |
| #189 — canonical documentation consolidation | `3c024350` | Run 47492770893 in progress after latest status/roadmap updates | Draft; canonical architecture, roadmap and engineering notes |

PRs #160 and #177 were superseded; PR #186 is the canonical code-only streaming snapshot implementation. The older documentation PR #150 was closed after its unique architecture material was migrated into PR #189's canonical docs.

## Implemented in the parent baseline

- Versioned Store and Live state boundaries with explicit Store-before-Live lock order.
- Narrow read projections for API, UBUS, diagnostics and Telegram paths.
- Compact device/diagnostic read models and observer snapshot separation.
- Heap-boxed AI Doctor v4 provider/tool-loop future at production and test entry points; the exact parent CI run passed the AI Doctor test.
- Synchronous blocking Store helpers are test-only under `#[cfg(test)]`; the production interface remains async.
- Existing Full/Light behavior and compatibility checks remain part of the qualification matrix.

## Active optimization work

### Component CLI dispatch — PR #182

Component commands that do not need RouterStoreData are dispatched before cloning the full store. Commands that need store data retain the existing safe snapshot path. Exact-head run 47450522505 passed Frontend/Locale, ShellCheck/Packager, Rust tests, Pure-Rust audit and ARM64 package qualification; keep the change isolated until parent review and merge sequencing are complete.

### Snapshot listing — PR #186

The code-only change in `src/snapshots.rs` reads only the fields needed by list/retention operations. The streaming envelope avoids Serde's untagged `ContentVisitor` buffering, uses `IgnoredAny` for large payload fields, preserves direct and wrapped profiles, and keeps the full compatibility parser for legacy/incomplete formats. Exact-head run 47452570319 passed all jobs, including Frontend/Locale, ShellCheck, Full/Light formatting, Clippy, the 4 MiB allocation regression, Pure-Rust, MIPS32, musl, ARMv6/ARMv7 and ARM64 package qualification.

### Store test API — PR #170

The blocking lock accessors remain `#[cfg(test)]` and are narrowed to `pub(crate)`. Exact-head run 47451615016 passed all jobs, including ARM64 package qualification. An earlier stack-overflow failure came from a stale parent before the AI Doctor future-boxing change; the current parent passed the same test in run 47448913835.

### Config validation projection — PR #178

The 79-field projection is an explicit allow-list from the 229-field `GlobalSettings`. The compiler-input audit added `download_lists_via_proxy` and `download_lists_via_proxy_section`, which feed `resolve_lists_download_outbound_tag`; the parity fixture now exercises a concrete proxy section/source. Exact-head Frontend/Locale and ShellCheck passed; Rust/target qualification remains in progress.

### JSON/UCI mirror publisher — PR #180

PR #180 serializes state-aware publishers with a per-AppState mirror gate and generation-ordered seeds. Current head `5e8d1a4d` has Frontend/Locale and ShellCheck passed; Rust qualification is pending in run `47497358194`. Review found that the mirror gate alone does not serialize every ordinary Store commit or direct UCI partial writer. PR #194 adds revision-pinned JSON publication and retry when the Store revision changes; PR #208 proposes UCI transaction mutex → mirror gate ordering. Both branches are stale and must be reconciled into one protocol before merge. The target order is UCI mutex → mirror gate → Store lock → JSON sections lock; cache-only publication must avoid the UCI mutex and must not mutate JSON.

### LAN client projection — PR #190

The `lan_clients` path copies only the bypass-IP set under the Store read guard, then releases the guard before DHCP/ARP/Keenetic discovery. Device classification uses a HashSet while preserving exact string matching, device order and response shape. Exact-head run 47454064849 has Frontend/Locale and ShellCheck passed; Rust target qualification is in progress.

### Config-plan reference indexes — PR #206

The planner reuses the source-by-ID map for both reference validation and source lookup, and builds borrowed group/balancer enabled indexes once per planning call. Group lookup preserves first-match semantics for duplicate IDs; balancer lookup preserves the existing any-enabled semantics. A focused test protects both behaviors. This is an algorithmic complexity improvement, not a measured runtime claim. Exact-head run 47492710047 is in progress.

### JSON redaction — PR #183

The code-only changes in `src/ai_doctor.rs` and `src/crypto_gen.rs` use an explicit work stack rather than recursive object/array traversal. AI Doctor redacts its already-owned diagnostic context in place, avoiding a second complete context-tree copy. The borrowed redaction API and sensitive-key behavior remain unchanged. A 16,384-level nested-array regression test protects the iterative path. This is independent redaction hardening, not the AI Doctor future-stack fix. Exact-head run 47453039003 passed all jobs, including Frontend/Locale, ShellCheck, Full/Light formatting, Clippy, the deep-nesting regression, Pure-Rust, MIPS32, musl, ARMv6/ARMv7 and ARM64 package qualification.

### API source-save revision — PR #200

`POST /api/sources/save` now captures the Store revision before asynchronous proxy-link parsing, then stamps the post-parse candidate with that original revision. The transaction engine rejects the candidate if any Store writer committed during parsing. A regression test simulates that interleaving and asserts the concurrent edit survives. Exact-head run 47492174641 is in progress after a formatting-only correction.

### Panel-auth compare-and-apply — PR #201

Authentication verification and update preparation now share one immutable `PanelAuthFields` snapshot. The write path compares only those fields under the Store write lock, so unrelated Store edits remain valid; persistence failure restores the prior auth fields. Tests cover a concurrent credential change, save failure and an unrelated Store edit. Exact-head run 47492266506 is in progress after a formatting-only correction.

### Subscription refresh — PR #198

The branch moves retry timestamps until after a result is applied and avoids cloning the candidate a second time for the transaction. Its memory-only path currently adds a whole-Store revision check even though it also checks the subscription request fingerprint under the write lock. That can reject unrelated Store writes; a targeted race test should decide whether the source-scoped check is sufficient and ensure telemetry fields are merged without overwriting newer counters. The current run failed Clippy because the branch is behind the latest #180 mirror APIs; do not promote it.

## Open candidates requiring reconciliation

- API source save (#200): verify the pre-parse revision is passed unchanged through the transaction and that concurrent edits are preserved on conflict.
- Panel authentication (#201): verify field-scoped compare-and-apply, password verification against the same snapshot, and save-failure rollback.
- Flow-offload quick-fix projection (#196): qualified source candidate; keep isolated pending review and integration sequencing.
- Telegram observer ring (#156): verify event order, notification semantics, bounded memory and lock order.
- Subscription refresh (#198): decide source-scoped versus whole-Store conflict using a deterministic race test; rebase after #180.
- PR #194: isolate the five exact-head Rust failures first; then rebase revision-pinned publication onto current #180, integrate UCI writer serialization, and add deterministic stale-snapshot/partial-writer tests.
- PR #208: port UCI transaction mutex → per-AppState mirror gate ordering from the stale #168 branch; audit every production `persist_json_sections` writer.
- PR #180: complete exact-head Rust qualification and keep the mirror gate/seed generation contract stable.
- PR #214/#216: review the bounded decoder and Huffman/bulk-copy optimization; run same-device ARMv6/ARMv7 benchmarks before accepting performance claims.
- Config-validation settings projection — PR #178: verify all 79 selected settings inputs and compiled output/error parity.
- LAN client read projection — PR #190: verify bypass-set parity and discovery outside the Store read lock.
- Config-plan reference indexes — PR #206: verify duplicate-ID semantics and exact-head Full/Light CI before integration.
- UBUS Clash lookup and lock scope — PR #202: verify resolver parity through section/balancer/group/source fallback and Full/Light CI.
- Async lock lifetime — PR #204: verify diagnostic/latency behavior parity and exact-head Full/Light CI; stacked on #202.
- REST response lock scope — PR #205: verify status/payload parity for subscription, server-share, telemetry, known-good, health and logs routes.
- Flow-offload quick-fix projection (#148) and Telegram observer ring (#156): verify lock release, ordering and bounded memory.

Do not rebase or merge these candidates until the exact current parent and overlapping call paths have been reviewed.

## Documentation ownership

Canonical engineering documentation is under `docs/project/`:

- `ARCHITECTURE.md` — source-derived architecture map and component boundaries.
- `ROADMAP.md` — priorities, qualification gates, active PR stack and session log.
- `PROJECT_STATUS.md` — exact current state and CI evidence.
- `ENGINEERING_NOTES.md` — invariants, lock rules, compatibility contracts and implementation guidance.

The architecture/roadmap content from superseded PR #150 and mirror-publication notes from closed PR #184 are consolidated here rather than maintaining parallel documentation PRs or duplicate architecture/roadmap paths.

## Repository hygiene and safety

- No tracked source or asset file was deleted in this update. Root `tmp_msg.txt` is absent; `copyToClipboard.ts` has live modal/dashboard consumers; LuCI PO/POT copies are generated packaging targets.
- The recursive source tree contains 637 tracked files; obvious temporary/backup/unused filename candidates were audited, but no safe deletion was identified.
- PO/POT sources, generated Full/Light LuCI assets, package scripts, install/uninstall hooks, fixtures and platform adapters remain protected until a complete consumer/build/package audit proves otherwise.
- No new dependencies were introduced by the active optimization branches.
- Performance improvements remain qualitative until same-device before/after measurements include latency, CPU, RSS, allocations and lock wait/hold.

## Latest qualification snapshot — 2026-12-05 08:10 UTC

| PR | Latest head / run | Result | Next gate |
|---|---|---|---|
| #180 mirror publication | `5e8d1a4d806d8676f1536fcb8c745790781c0c21` / `47497358194` | Frontend/Locale and ShellCheck/Packager passed; Rust Check/Test/Pure-Rust Audit pending | Complete exact-head Rust qualification; keep Draft |
| #194 revision-pinned publication | `acc9fb0689a8fd200cffe3ba8898e575a4efe5ec` / latest run `47497599858` | Frontend and ShellCheck passed; Rust Check/Test failed; ARM64 package skipped. Failures: three mirror/Store ordering tests, the MASQUE rename persistence test, and a stack overflow in trace_rules_json_dispatch | Rebase from closed #215 branch onto current #180, then exact-head Full/Light tests and interleaving tests |
| #208 UCI writer serialization | `247cd533d75191f6ac3ec7d996420b85990a9e36` | Based on closed #168; 8 ahead / 127 behind #180; CI cancelled | Do not merge as-is; port and audit the UCI → mirror lock order into the canonical stack |
| #214 bounded DEFLATE extraction | `c7afbad3129a035d0a9cce2455822e1ace39729e` / `47494954777` | Exact-head qualification passed 4/4 jobs | Keep Draft pending review and target-device performance evidence |
| #216 fixed-Huffman cache / bulk-copy | `aac6fa9917b10be4e45a2bfd90e27de0ab2c7e6d` / `47495667741` | Exact-head qualification passed 4/4 jobs, including ARM64 package | Keep Draft pending review and same-device benchmark |

PR #219 (blocking mirror/cache offload) is closed unmerged; no `spawn_blocking` mirror implementation has been accepted into #180. PR #197 (narrow cache projection), #215 (seed baseline), #217, #221, #222 and #224 (offload variants) are also closed unmerged. PR #193 and #168 are closed. PR #211/#223 are closed documentation follow-ups; #207 is the canonical documentation branch.

The #194 revision-pin candidate is not yet qualified and remains stacked on a closed parent branch. The #208 UCI lock-order proposal is also stale. Do not treat either as landed or merge them independently: reconcile revision pinning, UCI serialization and the per-AppState mirror gate into one tested protocol.

PR #210's historical exact-head run `47493878165` passed all four jobs. This does not qualify a later combined tree. A passing run qualifies only its exact commit.

No PR was merged, no package was promoted, and no install, service restart, router change or deployment was performed. No tracked file or dependency was deleted.


## Latest exact-head qualification snapshot — 2026-12-05 08:18 UTC

| PR | Current head | Observed result | Remaining gate |
|---|---|---|---|
| #180 mirror publication | `5e8d1a4d806d8676f1536fcb8c745790781c0c21` | Frontend/Locale and ShellCheck/Packager PASS. Rust formatting, Clippy, tests, service-probe prerequisites, musl Pure-Rust audit, MIPS32 atomic check and target checks PASS; ARMv6/ARMv7 packaging was still running. | Wait for package job; then exact-head review |
| #226 REST replacement/restore tests | `50a88de3b57881770899ab7eadbc1e43d984dbd5` | Latest workflow `47498185830` pending. Earlier run exposed a stack overflow when the route handler ran inline on the 512 KiB test harness stack; the current test helper uses a 2 MiB stack. | Rebase from old #180 base `ba57d518` onto final #180 head; complete Full/Light and package checks |
| #229 bounded miniz_oxide inflater | `2f57d7f17a4e534d87e5010bbd94e15f8febba25` | Frontend/Locale and ShellCheck/Packager passed on the preceding head. Rust formatting corrected; invalid Adler-32 fixture corrected. | Rerun Rust tests, pure-Rust audit and ARM packages; benchmark against #214/#216 on target hardware |
| #230 CLI Store-independent queries | `c9d16974866b7d833e51be526ca8eaf0cbc75d72` | ShellCheck/Packager PASS; Frontend/Locale running. A stale renamed-helper test reference was corrected after the first Clippy failure. | Exact-head Full/Light, Clippy, tests and package checks |
| #220 LiveTelemetry projection | `8a4278121077b029c626a5fa14f5c80c9f7a69ff` | Parent candidate for #230; no complete current qualification claim recorded here. | Finish its exact-head checks and retain stacked relationship |

The earlier #180 test failure was a fixture mismatch: the pending seed was created with an empty base while the current mirror contained the replacement sections. The fixture now uses the same captured sections as both current mirror and seed base; the subsequent Rust job passed the affected tests and reached ARM package construction.

PR #215 and the earlier mirror offload PR #219 were closed unmerged. PR #222/#224 and alternate offload branches were also closed; no blocking-pool mirror publisher is currently accepted. PR #226 is still based on the older #180 head and must be rebased before merge consideration.

No PR was merged, no package was promoted, no install/service/router/deployment action was performed, and no tracked files or dependencies were deleted.


## 2026-12-05 08:22 UTC — latest qualification update

- **PR #180 — PASS at exact head `5e8d1a4d806d8676f1536fcb8c745790781c0c21`.** Frontend/Locale, ShellCheck/Packager, Rust Check/Test/Pure-Rust Audit and Qualified product ARM64 package all completed successfully. The Rust job passed formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit, MIPS32 atomic check and target checks; ARMv6/ARMv7 release packaging completed. Keep Draft for review; do not infer merge/deployment approval.
- **PR #226 — PENDING**, head `3141b5be287ff5ab0a2d96a5c21280c6eaa76476`, workflow `47498689469`. Contains REST full replacement success, stale revision conflict, and failed restore validation mirror-preservation regressions. Rebase onto final #180 head after this run; current PR base is stale.
- **PR #229 — PENDING**, latest observed head `d203ca4fc462c6b264b26d77a1215c6015dd7661`. The invalid Adler-32 fixture and formatting issues are fixed; full Rust and package checks still required.
- **PR #230 — IN PROGRESS**, head `c9d16974866b7d833e51be526ca8eaf0cbc75d72`. ShellCheck and Frontend/Locale pass; Rust qualification still running after the stale helper test reference was corrected.
- No merges, package promotion, install, service changes, router changes or deployment actions were performed. No tracked files or dependencies were deleted.



## Latest mirror qualification checkpoint — 2026-12-05 08:24 UTC

| PR | Exact head / run | Result | Decision |
|---|---|---|---|
| #180 | `5e8d1a4d806d8676f1536fcb8c745790781c0c21` / `47497358194` | All four required CI jobs passed | Technically qualified, but hold merge for Store-revision race review |
| #194 | `aa0cde01ff16fed7f3968b61c325b982b9a016fc` / `47498623438` | ShellCheck and Frontend passed; Rust Check/Test running | Draft; retry loop unbounded and async-worker blocking work remains |

The #180 review blocker is that `mirror_sync_lock` serializes publishers but not every ordinary Store writer. The #194 revision recheck is the current alternative, but it is not qualified yet. PR #215/#219/#222 remain closed unmerged. No package was deployed, no files were deleted, and no PR was merged.


## Current execution state — 2026-12-05 08:42 UTC

### Mirror consistency and publication

- #180's last fully green exact head is `5e8d1a4d`; current head `a36063fc` is requalifying after a test-only JSON-section path change. Run 47499619665 has Frontend/Locale and ShellCheck passed, Rust in progress.
- #257 is the preferred consolidated mirror candidate. It combines cancellation-safe per-AppState publication ordering, blocking-pool JSON/cache work, bounded Store-revision retries and pending-seed retry. Head `1ecb7b4b`, current #180 base `a36063fc`, workflow 47500075885 queued.
- #253 supplies the complementary lock order proposed UCI transaction gate → per-AppState mirror gate. Head `93fd3ac6`; run 47499821734 has Frontend/Locale and ShellCheck passed, Rust queued. Its base is stale; integrate it into #257 rather than merging as a second publisher.
- #256 guards memory-only subscription refreshes against concurrent Store edits. Head `38610652`; run 47499847695 has ShellCheck passed, Frontend/Locale in progress, Rust pending. Rebase from superseded #231 to #257.
- #237 replaces closed #226 with route-level replacement/restore tests. Head `60b23b06`; run 47499700072 has Frontend/Locale and ShellCheck passed, Rust in progress. Rebase from older #180 head `5e8d1a4d` before merge.
- #231 and earlier #234/#242/#244/#247/#248/#252 branches are superseded/closed; do not merge them independently.

### DEFLATE backend

- #214/#216 custom decoder branches include the Qt qCompress prefix correction: bounded capacity hint, max 64 KiB, independent output cap, offset-four framing detection for nonzero-leading hints. Fresh exact-head CI pending.
- #229 is the ready-made `miniz_oxide 0.9.1` alternative; head `01d0fe0e`, workflow 47499970401 queued. Choose one backend only after exact-head tests and matched target-hardware comparison.
- No numeric performance improvement is claimed.

### CLI read-model work

- #220 → #230 → #236 → #254 removes full Store snapshots from methods that need only LiveTelemetry, filesystem metadata or narrower AppState state.
- #182 → #233 applies the optional-snapshot pattern to early CLI dispatch, preserving a fallback for Store-dependent methods.
- These remain Draft until output parity, lock-held regression tests, Full/Light checks and package qualification pass.

### Cleanup

- No tracked files were deleted. The active #119 tree does not contain root `tmp_msg.txt`; PR #243 was closed unmerged, and the requirement is preserved in PR #103.
- Historical cleanup evidence is not current-tree proof; repeat the full consumer/build/package audit after integration.


## Continuation checkpoint — 2026-12-05 09:12 UTC

### Exact-head workflows passed

| PR | Head | Run | Result |
|---|---|---:|---|
| #180 — serialized Store/JSON/UCI mirror ordering | `a36063fc` | 47499619665 | 4/4 jobs passed |
| #220 — method-specific LiveTelemetry read models | `8a427812` | 47497199540 | 4/4 jobs passed |
| #230 — live-only CLI commands before Store snapshot | `657e3cf4` | 47500757550 | 4/4 jobs passed |
| #233 — early CLI dispatch with optional Store snapshot | `c3f4758b` | 47499684050 | 4/4 jobs passed |
| #260 — job status I/O and duplicate cache-build reduction | `aeedab96` | 47500711029 | 4/4 jobs passed |
| #229 — bounded miniz_oxide DEFLATE alternative | `01d0fe0e` | 47499970401 | 4/4 jobs passed |

A green workflow qualifies only the exact SHA listed above. No target-device speedup is claimed without matched-device benchmarks.

### Current qualification in progress

- #261 — snapshot metadata commands before Store clone; head `471c6d55`, run 47502645945. Previous run failed only rustfmt; the test fixture was corrected and the exact-head Rust job is running.
- #263 — remaining state-only routes before Store clone; head `e439f7ce`, run 47502505237. Previous run failed only rustfmt; current exact-head Rust job is running.
- #262 — terminate timed-out subprocesses; head `b7606275`, run 47503020020. The scope now covers direct timeout-bounded subprocesses across all 33 Rust files under `src/`; an initial formatting-only failure in `src/api.rs` was corrected. ShellCheck passed; current workflow is running.
- #253 — UCI transaction gate → per-AppState mirror gate; head `9a095b02`, run 47502923511. A missing narrow `section_cache_projection` helper was added after the earlier compile failure. This remains an integration candidate, not a standalone publisher.
- #257 — cancellation-safe, revision-pinned blocking publisher; head `c5ade943`, run 47502918576. Integrate #253's lock-order invariant before promotion.

PRs #236 and #254 were closed unmerged; #261 and #263 are their active replacement stack. Do not merge either replacement until its exact-head Full/Light tests and package qualification pass.


## CLI server-fleet projection checkpoint — 2026-12-05 09:16 UTC

- **#261:** head `471c6d55`; ShellCheck and Frontend/Locale passed. Rust/target qualification is running (47502645945 and 47502638382).
- **#263:** head `e439f7ce`; ShellCheck and Frontend/Locale passed; ARMv6/ARMv7 package stage is running (47502505237). Its base has advanced to #261 head `471c6d55`; the PR currently needs a clean rebase/merge of that parent update before it can be integrated.
- **#271:** new Draft child of #263, head `9e235f7a`, run 47503417424. ShellCheck passed; Frontend/Locale is running; Rust Full/Light and package checks are pending. It removes the full Store clone from emergency/escalation, server stats/query/best, single/all-server probes and stability status/report by using scalar reads or a narrow four-collection projection. The configured latency-test URL is preserved; projection/generated outbound data is released before network waits.
- **#260:** exact-head run 47500711029 passed all four jobs. Do not merge it independently of its #233 base.

No numerical speedup is claimed. No merge, package promotion, install, service restart, router change or deployment was performed.


## Continuation checkpoint — 2026-12-05 (latest observed exact heads)

| Workstream | Exact head / run | State |
|---|---|---|
| #257 consolidated mirror publisher | `c5f114f64194ef9864476625c57fb641167caab3` / `47505825134` | ShellCheck passed; Frontend/Locale running; Rust and ARM package stages pending |
| #237 REST replacement/restore regressions | `a2687cbee39c3be9f804adfcc7c91730c5e848c8` / `47505591219` | ShellCheck and Frontend passed; Rust running |
| #271 CLI server-fleet projection | `50fc2021af5e4d359c45dbe680cd0fb7267cee27` / `47505783100` | ShellCheck and Frontend passed; Rust running after a test-fixture parity correction |
| #273 network-stack input projection | `3d33199f21a647263e74209abf2ba2c94ed7c787` / `47505236389` | ShellCheck and Frontend passed; Rust running |
| #274 diagnostics network-stack projection | `1e529b5146c17828e7f9c1a3d9fe4547b6f926f5` / `47505853390` | ShellCheck passed; Frontend running after rustfmt correction |
| #267 snapshot/profile export projection | `4c0adc42b4ef3ddbd9bb203f9770a8678d5f730c` / `47503447292` | All four jobs passed |
| #272 allocation-light query parsing | `b7c54924cd735de554bb2d688a5e6704d043c23b` / `47503621164` | All four jobs passed |
| #229 bounded miniz_oxide decoder | `01d0fe0e301306a6010e060c04eb0b73fd1581d4` / `47499970401` | All four jobs passed; target benchmark pending |

#253's UCI lock-order implementation has been ported into #257; do not merge #253 independently. #237 still targets the older #180 parent and must be rebased onto the final #257 stack. #273 and #274 overlap in the Store projection and diagnostics/UBUS call sites; reconcile them into one projection before integration rather than merging both independently.

The latest #257 review also identified two CoreManager selector writes that need a lock-order-safe post-reload publication design. #257 remains Draft and is not qualified for merge.

---

Historical evidence consolidated from PR #207 (2026-12-05; not current CI or release status). The original checkpoint is retained once here; later source and exact-head evidence supersede it.

## Latest continuation — 2026-12-05 09:12 UTC (snapshot projection and exact-head CI)

### Exact-head CI

| PR | Head | Run | Result |
|---|---|---|---|
| #180 mirror publication | `a36063fcea12627366df3932f1f93a584b39b939` | `47499619665` | Frontend, ShellCheck, Rust tests/Clippy/Pure-Rust audit and ARM64 package all passed |
| #220 LiveTelemetry projection | `8a4278121077b029c626a5fa14f5c80c9f7a69ff` | `47497199540` | All four qualification jobs passed |
| #230 Store-independent CLI commands | `657e3cf44ba0f2d12efab54f9b7e9680b169c3ab` | `47500757550` | All four qualification jobs passed |
| #216 fixed Huffman cache | `56a9fb99661b05ba963e4d89dadad2ad7b9dd011` | `47501208287` | All four qualification jobs passed |
| #214 bounded DEFLATE | `2ed66c988967d89e7d799a2414b78b202365cafb` | `47501203203` | Rust/Clippy/Pure-Rust checks passed; ARM package qualification still running |
| #267 snapshot export projections | `856cd368487ba33561758972739121377c296e07` | `47502763905` | ShellCheck passed; Frontend/Locale job still running; Rust qualification not yet started |

Do not treat a completed child PR as merge-ready while its parent stack remains unmerged. PRs remain drafts and no deployment or package promotion is authorized by CI success alone.

### Snapshot/export optimization — PR #267

- Routes-only profile export now constructs its output from only route-related Store collections; it no longer clones the complete Store before filtering.
- The routes-only projection uses `RouterStoreData::empty_base()`, avoiding the runtime `Default` constructor, generated credentials, platform path probing and legacy import/default seeding.
- FPTN/Tailscale component-presence booleans are captured under the Store read lock; filesystem version checks run after releasing it.
- Client transfer-ticket export copies only the source, section, condition and settings fields used by the ticket, rather than cloning all Store data and cached subscription nodes.
- Ordered output vectors plus HashSet membership preserve first-seen ordering while reducing repeated domain/list deduplication from quadratic scans to expected linear work.
- Regression tests cover inert route projections, disabled sources and ordered list/domain deduplication.

### Cleanup audit

The tracked tree at the architecture-stack base contains 637 files. No obvious tracked build outputs, cache directories, temporary files, backups, logs, or editor swap files were found. Some locale/catalog files have identical blob contents in separate frontend and LuCI packaging trees; they are retained because their independent packaging consumers have not been proven removable. No tracked files or dependencies were deleted.

### Next work

1. Finish exact-head qualification for #267 and #214.
2. Keep #180, #220 and #230 stacked until their common architecture parent is reviewed and integrated; do not merge around stale bases.
3. Continue auditing full Store clones, prioritizing read-only operations with bounded projections. Mutation candidates retain revision checks and full data required for safe commits.
4. Benchmark same hardware/configuration for latency, CPU, peak RSS and allocations before publishing numeric performance claims.
5. Keep cleanup evidence-based; remove only files proven unused by build, package, migration and runtime consumers.


## Continuation — 2026-12-05 09:24 UTC (network-stack projection)

### Current exact-head qualification

| PR | Head | Run | Status |
|---|---|---|---|
| #180 mirror publication | `a36063fcea12627366df3932f1f93a584b39b939` | `47499619665` | All four jobs passed |
| #220 LiveTelemetry projection | `8a4278121077b029c626a5fa14f5c80c9f7a69ff` | `47497199540` | All four jobs passed |
| #230 Store-independent CLI | `657e3cf44ba0f2d12efab54f9b7e9680b169c3ab` | `47500757550` | All four jobs passed |
| #214 bounded DEFLATE | `2ed66c988967d89e7d799a2414b78b202365cafb` | `47501203203` | All four jobs passed, including ARM package |
| #216 fixed Huffman cache | `56a9fb99661b05ba963e4d89dadad2ad7b9dd011` | `47501208287` | All four jobs passed, including ARM package |
| #267 snapshot export projections | `4c0adc42b4ef3ddbd9bb203f9770a8678d5f730c` | `47503447292` | Frontend, ShellCheck, formatting, Clippy, unit tests, service-probe, Pure-Rust musl audit and MIPS32 atomic check passed; musl cross-compilation is running |
| #273 network-stack projection | `fd0ad8e4a3ccb773a416685656bd1db46359cea5` | `47503837347` | Frontend, ShellCheck and formatting passed; Clippy is running |

### Network-stack projection — PR #273

A static field-use audit of `net_stack.rs` and `net_stack_iptables.rs` identified the required Store inputs: settings, sections, conditions, outbound sources, profiles, servers and guest-mode rules. Added `RouterStoreData::network_stack_projection()` with exactly those inputs.

Migrated the read-only snapshots used by:
- CLI network reconciliation and startup attach;
- Core shutdown kill-switch decision and watchdog kill-switch guard;
- watchdog periodic firewall reconciliation;
- diagnostics firewall repair and WAN reconciliation.

Mutation candidates and Core config compilation keep their full snapshots. Regression tests compare nftables and iptables compiler output from the full Store and its projection.

### Snapshot/export projection — PR #267

Routes-only profiles avoid cloning the full Store before filtering, and use `empty_base()` rather than the runtime `Default` constructor. Client transfer-ticket export copies only the fields needed by the ticket and uses ordered vectors with HashSet membership for stable, expected-linear deduplication.

### Cleanup status

A recursive tracked-tree audit found 637 files and no obvious tracked build outputs, caches, temporary files, backups, logs or editor swap files. Two identical locale/catalog blob pairs exist in the separate frontend and LuCI packaging trees; they are retained because removing or linking them has not been proven safe for both consumers. No tracked files or dependencies were deleted.

No PR was merged, no package was promoted, and no installation, service restart, router change or deployment was performed. Keep all new PRs Draft until exact-head CI and parent-stack review are complete.


## Follow-up — 2026-12-05 09:31 UTC (projection qualification rerun)

- PR #267 remains on `4c0adc42b4ef3ddbd9bb203f9770a8678d5f730c`. Formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl audit, MIPS32 atomic compatibility and musl cross-compilation have passed. Real ARMv6/ARMv7 release packaging is still running.
- PR #273 advanced to `40ec7f38e8fe49b7f328126a07ee8994bb251d4f`. ShellCheck passed; Frontend/Locale CI is running, and Rust qualification will follow.
- The previous #273 test attempt exposed a pre-existing concurrency flaw in `test_metadata_cache_hits_and_invalidates_on_store_generation_bump`: it asserted an exact delta of a process-global atomic counter, which other parallel tests could increment. The test now verifies `Arc` pointer reuse for cache hits and pointer replacement after Store generation changes. The test-only counter and its hot-path atomic increment were removed.
- Keep #273 Draft until the exact new head passes Full/Light tests, Clippy, cross-compilation and ARM packaging. Do not waive the failed earlier run; qualify only the new exact head.

