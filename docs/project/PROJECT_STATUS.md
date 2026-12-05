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
| #180 — serialized JSON/UCI mirror publisher | `0c67eeca` | Run 47497056429: Frontend/Locale and ShellCheck/Packager in progress; Rust/target pending | Draft; per-AppState mirror gate, narrow projection, generation-aware seeds and three-way merge |
| #181 — nodes-status source projection | `316eb9ac` | Run 47450409223: all jobs passed | Draft; one-file read-model optimization |
| #190 — LAN client read projection | `8ccb68e7` | Run 47454064849: Frontend/Locale and ShellCheck passed; Rust qualification is in progress at ARMv6/ARMv7 package build; ARM64 pending | Draft; one-file UBUS read-path optimization |
| #206 — config-plan reference indexes | — | Closed | Duplicate candidate; active config-plan index work is PR #203 |
| #210 — Smart Detect/LKG file I/O outside state locks | `7f165202` | Run 47493878165 in progress after rustfmt-only correction | Draft; dedicated cooldown-load gate; LKG parsing on blocking pool; expiry regression test |
| #202 — UBUS Clash lookup projection | `f33a4360` | Run 47492389203: all four jobs passed, including Rust Full/Light, tests, Pure-Rust audit and ARM64 package qualification | Draft; four-collection resolver snapshot; no numeric speedup claimed |
| #204 — async lock lifetime follow-up | `939625bf` | Run 47492485775: Frontend/Locale and ShellCheck passed; Rust qualification in progress | Draft; stacked on #202; no lock held across Core child check or batch probe wait |
| #205 — REST response lock scope | `02e6d883` | Exact-head run 47492965380 passed all four jobs; later rerun cancelled | Draft; response writes moved outside Store/Live read-lock scopes; the alternative #217 child is closed |
| #197 — section-cache Store projection | `fd642e7f` | Run [47495559556](https://github.com/Joka-kun/tachyon/actions/runs/47495559556) in progress; base `0beef634` is 85 commits behind current #180 HEAD | Draft; narrow cache-only snapshot to four Store collections; rebase before promotion |
| #203 — config-plan reference indexes | `9f9844c2` | Exact-head run [47495027498](https://github.com/Joka-kun/tachyon/actions/runs/47495027498) in progress | Draft; borrowed source/group/balancer indexes; duplicate-ID behavior explicitly preserved |
| #220 — CLI LiveTelemetry read-model projection | `8a427812` | Previous run 47496417091 passed through musl but was cancelled during ARM qualification; run 47497252058 was cancelled by workflow concurrency; exact-head run 47497199540 is pending | Draft; one-file method-specific snapshot and regression test; no performance claim until matched-device benchmark |
| #213 — UCI rollback baseline consistency | `5444e985` | Closed | Follow-up is tracked in PR #215; do not promote the stale branch |
| #214 — bounded DEFLATE decoder | `c7afbad3` | Run 47494954777: all four jobs passed, including ARM64 package qualification | Draft; custom bounded RFC 1950/1951/Qt decoder and bulk LZ77 match copy; baseline for #228 comparison |
| #215 — mirror seed generation follow-up | `27bb75ee` | Run [47496178586](https://github.com/Joka-kun/tachyon/actions/runs/47496178586) failed; base `3501a90f` is three commits behind current #180 head `ba57d518` | Draft; rebase and rerun after #180 qualifies |
| #216 — fixed Huffman table cache | `aac6fa99` | Run 47495667741: Frontend/Locale and Rust Full/Light passed; ARM64 package qualification in progress | Draft; stacked on #214; no speedup claim before target benchmark |
| #217 — JSON/cache synchronization alternative | `2ea84244` | Closed, unmerged | Alternative global-lock publisher; do not revive; #180 is canonical |
| #222 — mirror cache publication offload | `1e5c8dc0` | Closed, unmerged after failed exact-head qualification | Alternative `spawn_blocking` child; not canonical; revisit only with measured need and a single publisher design |
| #226 — REST full-store replacement regressions | `4073b230` | Run 47497117748: ShellCheck passed, Frontend/Locale in progress; Rust/target pending | Draft child of #180; tests success publication parity and stale conflict without mirror mutation |
| #228 — `miniz_oxide` DEFLATE alternative | `e341ad13` | Run 47497097068: ShellCheck passed, Frontend/Locale in progress; Rust/target pending | Draft child of #214; alternative to custom #216 path; package-size and target benchmark required |
| #196 — flow-offload compact snapshot | `7872df00` | Run 47454612679 passed all jobs including ARM64 package qualification | Draft; supersedes stale #148 |
| #200 — source-save revision guard | `b0db9d3a` | Run 47492478293 in progress after rustfmt corrections | Draft; captures Store revision before async proxy-link parsing; adds stale-candidate regression test |
| #201 — scoped panel-auth writes | `ae6f737d` | Run 47492825974 in progress; Frontend/Locale and ShellCheck passed, Clippy passed, unit tests running | Draft; compares auth-only fields and rolls back on save failure |
| #198 — subscription refresh conflict guard | `d083087a` | Run 47497002583: ShellCheck passed, Frontend/Locale in progress; Rust/target pending | Draft; whole-Store revision check remains under review versus source-scoped fingerprint |
| #193 — mirror seed three-way merge | `bc73d2b8` | Stacked on an older #180 head; 42 commits behind current #180 HEAD `8e4a6aca` | Draft; rebase after #180 stabilizes |
| #194 — atomic mirror-map publication | `d507a130` | Run 47496994131: ShellCheck passed, Frontend/Locale in progress; Rust/target pending | Draft; stale base must be reconciled with canonical #180 before promotion |
| #189 — canonical documentation consolidation | `1a3f0b29` | Canonical documentation base; follow-up refreshes #207 and #211 are stacked on it | Draft; keep one canonical `docs/project/` tree |

PRs #160 and #177 were superseded; PR #186 is the canonical code-only streaming snapshot implementation. PRs #206, #213 and #217 are closed; PR #203 is the active config-plan candidate, #215 is the mirror seed follow-up, and #222 is the canonical mirror offload candidate. The older documentation PR #150 was closed after its unique architecture material was migrated into PR #189's canonical docs.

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

### CLI LiveTelemetry projection — PR #220

The route/state CLI path previously cloned the entire LiveTelemetry after the Store snapshot, even when a command needed only a few scalar fields or one small read model. PR #220 captures Core/LKG scalars and selects data by command: bounded event tail, event/job aggregates, display-only job summaries, one selected job, server latency map only for server commands, and stability aggregates plus at most ten recent incidents. The Live read guard is released before the handler runs. A regression test checks method-specific capture and aggregate parity. Exact-head run 47497199540 is pending after scalar-field and empty event-tail fallback regression coverage was added; output parity and Full/Light CI remain required.

**Remaining work:** this PR does not remove the earlier full `RouterStoreData` clone. `execute_pure_rust_tachyon_cli` still clones Store data before component/early/route-state dispatch. PR #182 already demonstrates the preferred pattern: a method classifier plus `Option<&RouterStoreData>`, with exact-head run 47450522505 passing. Reuse that boundary for verified route/state commands (event/job, snapshot, known-good read/restore/clear, domain resolution, host-list update and WAN failover status/check); keep Store-dependent and mixed commands on the full snapshot path.

### Snapshot listing — PR #186

The code-only change in `src/snapshots.rs` reads only the fields needed by list/retention operations. The streaming envelope avoids Serde's untagged `ContentVisitor` buffering, uses `IgnoredAny` for large payload fields, preserves direct and wrapped profiles, and keeps the full compatibility parser for legacy/incomplete formats. Exact-head run 47452570319 passed all jobs, including Frontend/Locale, ShellCheck, Full/Light formatting, Clippy, the 4 MiB allocation regression, Pure-Rust, MIPS32, musl, ARMv6/ARMv7 and ARM64 package qualification.

### Store test API — PR #170

The blocking lock accessors remain `#[cfg(test)]` and are narrowed to `pub(crate)`. Exact-head run 47451615016 passed all jobs, including ARM64 package qualification. An earlier stack-overflow failure came from a stale parent before the AI Doctor future-boxing change; the current parent passed the same test in run 47448913835.

### Config validation projection — PR #178

The 79-field projection is an explicit allow-list from the 229-field `GlobalSettings`. The compiler-input audit added `download_lists_via_proxy` and `download_lists_via_proxy_section`, which feed `resolve_lists_download_outbound_tag`; the parity fixture now exercises a concrete proxy section/source. Exact-head Frontend/Locale and ShellCheck passed; Rust/target qualification remains in progress.

### JSON/UCI mirror publisher — PR #180

PR #180 is the canonical mirror-publication candidate. Current head is `0c67eeca`; exact-head run 47497056429 has Frontend/Locale and ShellCheck/Packager in progress; Rust Full/Light and target qualification have not completed. The implementation serializes publishers per AppState, captures the audited `mirror_sync_projection` under a short Store read guard, reissues seed generations only after successful transactions, retains pending seeds until publication returns, and keeps derived cache/file work outside the Store lock. PR #222's `spawn_blocking` alternative is closed and was not adopted. PR #226 adds REST-level success and stale-conflict tests on the #180 branch. The direct partial-writer race remains a hard regression gate. Child branches #194/#197/#213/#215 must be reconciled only after this exact head qualifies.

### REST full-store replacement regressions — PR #226

PR #226 separates request preparation from commit/response so the real `/api/store` route can be tested across awaited subscription parsing. It covers successful full replacement and JSON/UCI parity, plus a concurrent Store write during preparation that must return HTTP 400 and leave the JSON/UCI mirror unchanged. Head `4073b230`; run 47497117748 has ShellCheck passed and Frontend/Locale in progress; Rust/target qualification pending.

### DEFLATE backend comparison — PRs #214, #216 and #228

PR #214's custom decoder passed all four exact-head CI jobs, including ARM64 package qualification. PR #216's Rust Full/Light and Frontend checks passed; ARM64 package qualification is still running. PR #228 is a separate `miniz_oxide 0.9.1` alternative; its ShellCheck passed and Frontend/Locale is in progress, with Rust/ARM64 pending. Do not merge #228 together with #216. Compare release size, decode latency, CPU and peak RSS on the same target hardware before selecting a backend.

### LAN client projection — PR #190

The `lan_clients` path copies only the bypass-IP set under the Store read guard, then releases the guard before DHCP/ARP/Keenetic discovery. Device classification uses a HashSet while preserving exact string matching, device order and response shape. Exact-head run 47454064849 has Frontend/Locale and ShellCheck passed; Rust target qualification is in progress.

### Config-plan reference indexes — PR #203

The planner reuses the source-by-ID map for both reference validation and source lookup, and builds borrowed group/balancer enabled indexes once per planning call. Group lookup preserves first-match semantics for duplicate IDs; balancer lookup preserves the existing any-enabled semantics. A focused test protects both behaviors. This is an algorithmic complexity improvement, not a measured runtime claim. Exact-head run 47495027498 is in progress. PR #206 is closed as a duplicate candidate.

### JSON redaction — PR #183

The code-only changes in `src/ai_doctor.rs` and `src/crypto_gen.rs` use an explicit work stack rather than recursive object/array traversal. AI Doctor redacts its already-owned diagnostic context in place, avoiding a second complete context-tree copy. The borrowed redaction API and sensitive-key behavior remain unchanged. A 16,384-level nested-array regression test protects the iterative path. This is independent redaction hardening, not the AI Doctor future-stack fix. Exact-head run 47453039003 passed all jobs, including Frontend/Locale, ShellCheck, Full/Light formatting, Clippy, the deep-nesting regression, Pure-Rust, MIPS32, musl, ARMv6/ARMv7 and ARM64 package qualification.

### API source-save revision — PR #200

`POST /api/sources/save` now captures the Store revision before asynchronous proxy-link parsing, then stamps the post-parse candidate with that original revision. The transaction engine rejects the candidate if any Store writer committed during parsing. A regression test simulates that interleaving and asserts the concurrent edit survives. Exact-head run 47492174641 is in progress after a formatting-only correction.

### Config-plan indexes, DEFLATE and JSON/cache offload — PRs #203–#222

- **#203:** borrowed source/group/balancer indexes are being qualified on exact head `9f9844c2`; duplicate semantics remain first matching group and any enabled balancer match.
- **#214/#216:** the bounded RFC 1950/1951/Qt decoder is extracted and overlapping LZ77 matches use bulk copy; fixed Huffman tables are cached. #214 Rust qualification is running. #216 current head is `f006331e`; its last workflow was cancelled, so a new exact-head run is required. No speedup is claimed before target benchmarks.
- **#217:** alternative JSON/cache projection and blocking-pool path based on #205. Its global ordering/write mutexes overlap with #180's canonical per-AppState mirror gate. Do not merge it as a second publisher.
- **#222:** canonical offload follow-up stacked directly on #180. It moves the existing seed-aware publisher and cache-only path to `spawn_blocking`, keeps the mirror gate across completion, and marks a generation only after successful persistence. Frontend/Locale and ShellCheck passed; Rust qualification is running.
- **#197:** the four-collection section-cache projection is under exact-head CI, but its base is 85 commits behind #180 and requires rebase.
- **#213/#215:** rollback/seed follow-ups are based on the previous #180 head; #213 previously failed formatting and #215's latest run failed rustfmt. Rebase both only after the parent is stable.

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
- Mirror follow-ups (#193/#194): rebase and test the three-way merge plus atomic publication against the latest #180 head.
- JSON/UCI mirror publication — PR #180: verify serialized ordering, current-store merge, transaction-success gating and exact-head Full/Light CI.
- Config-validation settings projection — PR #178: verify all 79 selected settings inputs and compiled output/error parity.
- LAN client read projection — PR #190: verify bypass-set parity and discovery outside the Store read lock.
- Config-plan reference indexes — PR #203: verify duplicate-ID semantics and exact-head Full/Light CI before integration.
- CLI LiveTelemetry projection — PR #220: verify output parity for event, job, server and stability commands and exact-head Full/Light CI.
- UBUS Clash lookup and lock scope — PR #202: verify resolver parity through section/balancer/group/source fallback and Full/Light CI.
- Async lock lifetime — PR #204: verify diagnostic/latency behavior parity and exact-head Full/Light CI; stacked on #202.
- REST response lock scope — PR #205: verify status/payload parity for subscription, server-share, telemetry, known-good, health and logs routes.
- Smart Detect/LKG file I/O — PR #210: verify cooldown load-once behavior on missing/corrupt files, expiry filtering, LKG error presentation and exact-head Full/Light CI.
- Flow-offload quick-fix projection (#148) and Telegram observer ring (#156): verify lock release, ordering and bounded memory.

Do not rebase or merge these candidates until the exact current parent and overlapping call paths have been reviewed.

### Current branch dependency gate — 2026-12-05

The exact parent PR #180 HEAD is `0347ef6e`. PR #194's base is 106 commits behind it; PR #197's base is 85 commits behind it; PR #213 and #215 still target `3501a90f`, one parent commit behind. GitHub's mergeable flag is not a qualification signal. Do not merge or manually combine these stacked candidates until each is rebased, its file-level delta is reviewed against the current parent, and exact-head Full/Light CI plus package provenance pass.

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
- Draft PR #228 introduces a dependency candidate (`miniz_oxide` plus `adler2`); it is not merged or part of the production dependency set. Other active branches do not add production dependencies.
- Performance improvements remain qualitative until same-device before/after measurements include latency, CPU, RSS, allocations and lock wait/hold.


## 2026-12-05 08:08 UTC — current exact-head reconciliation

### Canonical mirror publisher

- PR #180 remains the only canonical JSON/UCI publisher, current head `5e8d1a4d`; run [47497358194](https://github.com/Joka-kun/tachyon/actions/runs/47497358194) has ShellCheck passed while Frontend/Locale and Rust/target qualification are still running.
- The parent still publishes synchronously. Offload alternatives #217/#218/#219/#221/#222/#224 are closed and unmerged. Do not describe blocking-pool publication or the narrow four-field section-cache projection as production behavior.
- PR #215 is closed without integration. Current #180 corrected the replacement-seed test fixture; no payload-only generation or `rebase_json_sections_from_store` helper is present in the parent. Reassess any remaining rollback baseline gap after exact-head tests complete.
- PR #226 is current at head `01de1607`; run [47497430310](https://github.com/Joka-kun/tachyon/actions/runs/47497430310) is in progress. It adds route-level replacement parity and stale concurrent-write conflict coverage.

### DEFLATE alternatives

- PR #214 at head `c7afbad3` passed exact-head run [47494954777](https://github.com/Joka-kun/tachyon/actions/runs/47494954777), including ARM64 package qualification.
- PR #216 at head `aac6fa99` passed exact-head run [47495667741](https://github.com/Joka-kun/tachyon/actions/runs/47495667741).
- PR #228 is a Draft alternative to #216 at head `e341ad13`; run [47497097068](https://github.com/Joka-kun/tachyon/actions/runs/47497097068) has Frontend/Locale and ShellCheck passed while Rust Full/Light is running. It adds `miniz_oxide` and `adler2`; no speed or memory winner is established. Require same-target latency, CPU, peak RSS, allocation and binary-size comparison before choosing a backend.

### Safety and next actions

- PR #220 CLI LiveTelemetry projection remains pending exact-head CI at head `8a427812`.
- PR #227 is the active documentation branch.
- No PR was merged; no package was promoted; no install, service restart, Core/router modification or deployment was performed.
- No file was deleted. The #119 cleanup audit found no safe deletion candidate.


## Current status override — 2026-12-05 08:06 UTC

This section supersedes older dated snapshots above wherever the exact head or PR state differs.

### Mirror publication

| Item | Exact state | Qualification |
|---|---|---|
| PR #180 | HEAD 5e8d1a4d806d8676f1536fcb8c745790781c0c21, base e3a85107fab63ae4a9b634c5e530ef191bdbb419 | Run 47497358194 queued; no completed result for this exact head |
| PR #215 | Closed/reset to ba57d518e33cc674d536326e036ee7bf47bb1246 | Its former no-pending Store-to-JSON rebase fix is absent from current #180 |
| PRs #217/#218/#219/#221/#222/#224 | Closed | Their blocking-pool implementations are absent from current #180; offload is not delivered |
| PR #194 | Open, HEAD f438056eea9a6006fdf2f81ccd5413fe8b5c1f72, stale base ba57d518... | Alternative revision-pinned publisher; holds Store read lock across JSON/UCI disk persistence |
| PR #197 | Closed | Section-cache projection not integrated |

Current #180 source still uses the per-AppState Tokio mutex and synchronous publication. The no-pending seed capture path returns the current JSON snapshot without rebasing Store-managed fields. Resolve and test this before accepting the mirror design. The previously reported 834-pass/1-fail result belongs to an older head; the current exact-head run is queued.

### Other active candidates

| PR | HEAD | Latest exact-head push run | Status |
|---|---|---|---|
| #214 bounded DEFLATE/bulk copy | c7afbad3129a035d0a9cce2455822e1ace39729e | 47496559112 cancelled; earlier 47494954777 succeeded | Re-run required |
| #216 fixed Huffman cache | aac6fa9917b10be4e45a2bfd90e27de0ab2c7e6d | 47495667741 success | Candidate only; benchmark still required |
| #228 miniz_oxide adapter | e341ad13ee76d0b3561dda7620ee037275d7b6a3 | 47497097068 in progress | Draft; semantic and target benchmark gate pending |
| #220 CLI LiveTelemetry read models | 8a4278121077b029c626a5fa14f5c80c9f7a69ff | 47497199540 pending | Draft; retains one separately documented full Store clone |
| #203 config-plan indexes | 9f9844c25d637b057679d9edbae1ba1580ba5593 | No completed exact-head result recorded here | Review duplicate semantics and qualify |

### Repository hygiene

No tracked files were deleted. The target #180 tree does not contain tmp_msg.txt; the default main tree does, so deletion must remain branch-specific. On main, tools/package.json is the ESM module-scope marker for Node scripts using imports and import.meta.url; retain it where those scripts are present. Generated locale mirrors and live frontend consumers remain protected.

### Safety and next actions

1. Finish exact-head Full/Light and target qualification for #180.
2. Reapply the no-pending Store-to-JSON rebase fix as a child PR and add the regression test.
3. Audit partial JSON/UCI writers and compare #194 without holding Store locks over disk I/O.
4. Reintroduce blocking-pool offload only after correctness, with one cancellation-safe per-AppState gate.
5. Qualify #214/#216/#228 and benchmark on the same supported router hardware.
6. Continue #220/#203 independently.

No merge, package promotion, deployment, Core/router/service action or file deletion was performed.
