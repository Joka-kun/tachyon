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
| #180 — serialized JSON/UCI mirror publisher | `0347ef6e` | Run [47495609516](https://github.com/Joka-kun/tachyon/actions/runs/47495609516): Frontend/Locale and ShellCheck passed; Rust qualification is in progress | Draft; per-AppState mirror gate, narrow `mirror_sync_projection`, generation-aware seeds and three-way merge |
| #181 — nodes-status source projection | `316eb9ac` | Run 47450409223: all jobs passed | Draft; one-file read-model optimization |
| #190 — LAN client read projection | `8ccb68e7` | Run 47454064849: Frontend/Locale and ShellCheck passed; Rust qualification is in progress at ARMv6/ARMv7 package build; ARM64 pending | Draft; one-file UBUS read-path optimization |
| #206 — config-plan reference indexes | `eb0235fd` | Run 47493218783 in progress after Clippy lifetime fix | Draft; borrowed source/group/balancer indexes replace repeated linear scans; #199 closed because branch prefix did not trigger CI |
| #210 — Smart Detect/LKG file I/O outside state locks | `7f165202` | Run 47493878165 in progress after rustfmt-only correction | Draft; dedicated cooldown-load gate; LKG parsing on blocking pool; expiry regression test |
| #202 — UBUS Clash lookup projection | `f33a4360` | Run 47492389203: all four jobs passed, including Rust Full/Light, tests, Pure-Rust audit and ARM64 package qualification | Draft; four-collection resolver snapshot; no numeric speedup claimed |
| #204 — async lock lifetime follow-up | `939625bf` | Run 47492485775: Frontend/Locale and ShellCheck passed; Rust qualification in progress | Draft; stacked on #202; no lock held across Core child check or batch probe wait |
| #205 — REST response lock scope | `02e6d883` | Exact-head run [47492965380](https://github.com/Joka-kun/tachyon/actions/runs/47492965380) passed all four jobs; later rerun 47494901589 was cancelled | Draft; response writes moved outside Store/Live read-lock scopes; #217 is stacked on this exact head |
| #197 — section-cache Store projection | `fd642e7f` | Run [47495559556](https://github.com/Joka-kun/tachyon/actions/runs/47495559556) in progress; base `0beef634` is 85 commits behind current #180 HEAD | Draft; narrow cache-only snapshot to four Store collections; rebase before promotion |
| #203 — config-plan reference indexes | `9f9844c2` | Exact-head run [47495027498](https://github.com/Joka-kun/tachyon/actions/runs/47495027498) in progress | Draft; borrowed source/group/balancer indexes; duplicate-ID behavior explicitly preserved |
| #213 — UCI rollback baseline consistency | `5444e985` | Run [47495465865](https://github.com/Joka-kun/tachyon/actions/runs/47495465865) failed Rust formatting; base `3501a90f` is one commit behind current #180 HEAD | Draft; rebase after #180 qualifies, then rerun exact-head CI |
| #214 — bounded DEFLATE decoder | `c7afbad3` | Run [47494954777](https://github.com/Joka-kun/tachyon/actions/runs/47494954777): Frontend/Locale and ShellCheck passed; Rust qualification is in progress | Draft; isolated bounded RFC 1950/1951/Qt decoder and bulk LZ77 match copy; #216 is stacked |
| #215 — mirror seed generation follow-up | `9ea6155a` | Run [47495564359](https://github.com/Joka-kun/tachyon/actions/runs/47495564359) failed at rustfmt only; base `3501a90f` is one commit behind #180 | Draft; rebase and rerun after #180 qualifies |
| #216 — fixed Huffman table cache | `f006331e` | Run [47495562579](https://github.com/Joka-kun/tachyon/actions/runs/47495562579) was cancelled before Rust qualification | Draft; rerun exact-head CI; no speedup claim |
| #217 — JSON/cache synchronization alternative | `2ea84244` | Run [47495515040](https://github.com/Joka-kun/tachyon/actions/runs/47495515040): Frontend/Locale and ShellCheck passed; Rust is in progress | Draft; based on #205; do not merge as a competing publisher with #180/#222 |
| #222 — mirror cache publication offload | `1e5c8dc0` | Run [47495841585](https://github.com/Joka-kun/tachyon/actions/runs/47495841585): Frontend/Locale and ShellCheck passed; Rust is in progress | Draft child of #180; blocking-pool offload under the existing per-AppState mirror gate |
| #196 — flow-offload compact snapshot | `7872df00` | Run 47454612679 passed all jobs including ARM64 package qualification | Draft; supersedes stale #148 |
| #200 — source-save revision guard | `b0db9d3a` | Run 47492478293 in progress after rustfmt corrections | Draft; captures Store revision before async proxy-link parsing; adds stale-candidate regression test |
| #201 — scoped panel-auth writes | `ae6f737d` | Run 47492825974 in progress; Frontend/Locale and ShellCheck passed, Clippy passed, unit tests running | Draft; compares auth-only fields and rolls back on save failure |
| #198 — subscription refresh conflict guard | `26d87573` | Run 47491986574 failed Clippy because the branch is behind the current mirror parent API | Draft; whole-Store revision check is under review versus source-scoped fingerprint |
| #193 — mirror seed three-way merge | `bc73d2b8` | Stacked on an older #180 head; 42 commits behind current #180 HEAD `8e4a6aca` | Draft; rebase after #180 stabilizes |
| #194 — atomic mirror-map publication | `c681c39f` | Run [47495186013](https://github.com/Joka-kun/tachyon/actions/runs/47495186013) failed Rust compilation on stale mirror-test APIs; base `f6518170` is 106 commits behind current #180 HEAD `0347ef6e` | Draft; rebase and reconcile with the canonical publisher only after #180 stabilizes |
| #189 — canonical documentation consolidation | `1a3f0b29` | Canonical documentation base; follow-up refreshes #207 and #211 are stacked on it | Draft; keep one canonical `docs/project/` tree |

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

PR #180 is the canonical mirror-publication candidate. Current head is `0347ef6e`; exact-head run 47495609516 is in progress after a formatting-only correction, with Frontend/Locale and ShellCheck/Packager passed and Rust checks still running. The implementation serializes publishers per AppState, captures the audited `mirror_sync_projection` under a short Store read guard, reissues seed generations only after successful transactions, retains pending seeds until publication returns, and keeps derived cache/file work outside the Store lock. Child PR #222 moves that synchronous work to `spawn_blocking` without adding another ordering mutex. The direct partial-writer race remains a hard regression gate. Child branches #194/#197/#213/#215 have stale parent SHAs and must be reconciled only after this exact head qualifies.

### LAN client projection — PR #190

The `lan_clients` path copies only the bypass-IP set under the Store read guard, then releases the guard before DHCP/ARP/Keenetic discovery. Device classification uses a HashSet while preserving exact string matching, device order and response shape. Exact-head run 47454064849 has Frontend/Locale and ShellCheck passed; Rust target qualification is in progress.

### Config-plan reference indexes — PR #206

The planner reuses the source-by-ID map for both reference validation and source lookup, and builds borrowed group/balancer enabled indexes once per planning call. Group lookup preserves first-match semantics for duplicate IDs; balancer lookup preserves the existing any-enabled semantics. A focused test protects both behaviors. This is an algorithmic complexity improvement, not a measured runtime claim. Exact-head run 47492710047 is in progress.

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
- Config-plan reference indexes — PR #206: verify duplicate-ID semantics and exact-head Full/Light CI before integration.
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
- No new dependencies were introduced by the active optimization branches.
- Performance improvements remain qualitative until same-device before/after measurements include latency, CPU, RSS, allocations and lock wait/hold.


## 2026-12-05 07:49 UTC — mirror publication offload and architecture review

### Canonical mirror publication

- PR #180 remains the canonical parent at head `0347ef6e`; run `47495609516` has Frontend/Locale and ShellCheck/Packager passed while Rust Full/Light qualification is still running.
- PR #222 is a Draft child of #180 at head `1e5c8dc06f57595433f83f64b53c90acef7ce5b4`. It offloads JSON/UCI serialization and section-cache generation to `spawn_blocking` while retaining #180's per-AppState mirror gate. Run `47495841585`: Frontend/Locale and ShellCheck/Packager passed; Rust qualification is in progress.
- PR #217 remains an alternative on #205 with a separate global ordering-lock design. Do not merge it independently; compare and port only unique call-site work into the canonical #180/#222 stack.
- PR #215 is based on a parent one commit behind #180 and is not mergeable. Run `47495564359` failed at rustfmt only; rebase and rerun after #180 qualifies.

### Decoder and architecture alternatives

- PR #214 head `c7afbad3`: Frontend/Locale and ShellCheck passed; Rust qualification is in progress.
- PR #216 current head `f006331e`: its last exact-head workflow `47495562579` was cancelled before Rust qualification; rerun required.
- Evaluated `miniz_oxide 0.9.1` as a possible replacement for the upstream-owned bounded decoder. It is pure Rust and has a bounded zlib API, but strict input-consumption, CINFO/window, Qt framing and exact-length semantics require a custom adapter. No dependency replacement is justified without semantic parity and matched target benchmarks.

### Safety and next actions

- No local build, same-device benchmark or numerical performance result is claimed.
- No PR was merged; no package was promoted; no install, service restart, Core/router modification or deployment was performed.
- No file was deleted. The cleanup audit remains tied to its exact #119 baseline and found no safe deletion candidate.
- Next: finish #180, then #222; rebase #215 after the parent stabilizes; rerun #216; qualify #214/#216 together; reconcile #217 as an alternative rather than a second publisher.


## 2026-12-05 08:36 UTC — current exact-head status (supersedes older snapshots above)

- **PR #180:** current head `a36063fcea12627366df3932f1f93a584b39b939`. Previous exact head `5e8d1a4d806d8676f1536fcb8c745790781c0c21` passed Frontend/Locale, ShellCheck/Packager, Rust formatting, Clippy, tests, Pure-Rust audit and ARM package qualification. Current head adds a test-only process-local JSON-section path; exact-head requalification is running. Keep Draft.
- **PR #237:** canonical API regression branch, head `60b23b069f240e7847cbf8d1dd9578608e92961d`, based on previous #180 head `5e8d1a4d`. Covers successful full PUT, deterministic stale conflict and failed restore preserving Store/JSON/UCI. Dedicated test stack is 2 MiB. Formatting corrections are in; current exact-head checks are pending. Rebase onto the final #180 head after it stabilizes.
- **PR #226:** closed as stale-base duplicate, superseded by #237.
- **PR #231:** mirror offload candidate, head `2ab08ae4a669bafb58c6bec0e382a4032870f9d4`, based on previous #180 head. Uses an owned mirror gate transferred into `spawn_blocking` and revision-pinned retries. Remaining gate: no-seed persistence failure/retry handling is not yet explicit. Rebase after #180 stabilizes.
- **PR #234:** closed; its rollback-baseline rebase overwrote unapplied UCI edits because it merged Store-managed values against the same current mirror as both base and current.
- **PR #229:** direct bounded `miniz_oxide 0.9.1` candidate, head `c702853f50eef43e22dda45fc71bdfdaabf9bece4`. ShellCheck passed, Frontend/Locale running; Rust/package qualification pending. qCompress size-hint semantics and empty-frame policy now have explicit tests.
- **PR #230:** live-only CLI queries before Store cloning, head `c9d16974866b7d833e51be526ca8eaf0cbc75d72`. Frontend/Locale, ShellCheck, Rust tests and Pure-Rust audit passed; ARM64 package job running.
- **PR #236:** snapshot metadata CLI follow-up, head `427919928e48526a3c5240f4259f6be9b23f3ac8`. Frontend/Locale and ShellCheck passed; Rust qualification running after formatting correction.
- No merge, package promotion, install, service/router change, deployment or tracked-file deletion occurred.


### Correction — PR #231 still carries the #234 rollback-rebase regression

The current #231 branch still calls `capture_store_and_rebased_json_sections_seed` for UCI rollback capture. Its rebase helper compares the Store-derived map against the same current mirror as both base and current, so it can overwrite unapplied UCI edits. The two failing #234 tests (selected-tag rename and 12-hour format) are directly relevant. #231 must remove this unsafe no-pending rebase or use a true last-published base before qualification; the revision-pinned blocking worker does not resolve this separate semantic issue.


## 2026-12-05 08:38 UTC — latest branch movement

- **#180:** current head `a36063fcea12627366df3932f1f93a584b39b939`; Rust qualification is in progress. Previous head `5e8d1a4d` passed the full matrix including ARM package qualification.
- **#230:** exact head `c9d16974866b7d833e51be526ca8eaf0cbc75d72` — all four checks PASS, including Qualified product ARM64 package. Draft, stacked on #220.
- **#231:** head `2ab08ae4a669bafb58c6bec0e382a4032870f9d4`, rebased onto current #180; Rust in progress. Still needs removal/redesign of the rollback-only no-pending rebase that overwrites unapplied UCI edits, plus guaranteed retry on no-seed persistence failure.
- **#236:** head `427919928e48526a3c5240f4259f6be9b23f3ac8`, child of #230; Rust in progress after Frontend and ShellCheck passed.
- **#237:** head `60b23b069f240e7847cbf8d1dd9578608e92961d`, based on old #180 head; Rust in progress. Rebase onto final #180 head before final qualification.
- **#229:** head `01d0fe0e301306a6010e060c04eb0b73fd1581d4`; Qt qCompress hint/empty-frame tests present; new Frontend and ShellCheck runs queued, Rust/package pending.


### Mirror offload — current PR #259 (supersedes #231)

- PR #231 is superseded; current candidate is PR #259, head `ed32923cfa11631057d057484f02eab5ebb0ce52`, based on current #180 head `a36063fc`.
- Retains cancellation-safe owned mirror gate, `spawn_blocking` JSON/UCI/cache work, narrow section-cache projection and revision-pinned retry for the main publisher.
- ShellCheck passed; Frontend/Locale was running; Rust and package qualification pending.
- Not yet ready for qualification: (1) pending-seed capture still bypasses revision-pinned retry and can pair a newer seed with an older Store snapshot; (2) rollback-only no-pending rebase may lose unapplied UCI edits when rollback is actually applied; (3) no-seed persistence failure has no guaranteed retry marker/error propagation.
- #231 is superseded. #234 remains closed after its UCI edit regression; the same rollback semantics must be tested directly in #259.
