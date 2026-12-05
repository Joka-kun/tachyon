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
| #180 — serialized JSON/UCI mirror publisher | `1815b8ca` | Run 47455309151: ShellCheck passed, Frontend/Locale running, Rust qualification pending | Draft; generation-ordered section seeds and per-AppState publication gate; production path no longer calls the cfg(test)-only adapter |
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
| #193 — mirror seed three-way merge | `bc73d2b8` | Stacked on an older #180 head; 42 commits behind current #180 HEAD `8e4a6aca` | Draft; rebase after #180 stabilizes |
| #194 — atomic mirror-map publication | `2316717d` | Stacked on an older #180 head; 41 commits behind current #180 HEAD `8e4a6aca` | Draft; coordinate with #193, not an independent merge |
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

PR #180 serializes publishers with a per-AppState gate, captures the latest Store snapshot under a short read guard, then builds and writes the mirror after releasing the Store lock. The transaction boundary now reissues replacement-seed generations while holding both mirror and commit gates, so delayed rollback seeds follow actual commit order. Both publishers read a cloned pending seed and mark it published only after the publication helper returns. UCI rollback baseline capture uses `capture_store_and_json_sections_seed` so Store and JSON/UCI sections are captured under one mirror gate. A regression test covers apply → publish → rollback with the original baseline seed. Current exact-head run 47493164101 is queued. The separate direct partial-writer race is still open; #193/#194 remain alternatives until the canonical pending-seed path is proven.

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
- Mirror follow-ups (#193/#194): rebase and test the three-way merge plus atomic publication against the latest #180 head.
- JSON/UCI mirror publication — PR #180: verify serialized ordering, current-store merge, transaction-success gating and exact-head Full/Light CI.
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

## Latest qualification snapshot — 2026-12-05 07:48 UTC

| PR | Latest head / run | Result | Next gate |
|---|---|---|---|
| #180 | `0347ef6e8c1bb9f9d4245b40b9121acc83643128` / `47495609516` | Frontend/Locale and ShellCheck passed; Rust qualification running | Complete exact-head Full/Light tests, portability and package provenance |
| #197 | `fd642e7f59f0e73c71909dfbeb0ef653aaa13c55` / `47495559556` | Formatting fix pushed; Frontend/Locale and ShellCheck passed; Rust qualification running | Rebase onto final #180 head before integration |
| #216 | `aac6fa9917b10be4e45a2bfd90e27de0ab2c7e6d` / `47495667741` | Lifetime correction pushed; ShellCheck passed; Frontend/Locale running | Complete Full/Light Clippy, tests, portability and package checks |
| #219 | `a1c8fbc6931d6edc9d5e1483a78c6b978835526d` / `47495737663` | Stacked on exact #180 head; ShellCheck passed; Frontend/Locale running | Full/Light Rust qualification and package provenance |
| #217 | Closed, unmerged | Superseded by #219 | Do not revive |

PR #219 is the canonical JSON/UCI/cache offload follow-up. It uses #180's per-AppState mirror gate, holds that gate while awaiting the blocking worker, releases Store read guards before file/cache work, and marks a pending seed published only after worker success. The branch does not contain a second process-global JSON ordering lock.

PR #197 and #215 are based on older #180 commits. The #197 branch is 12 commits ahead / 1 behind the current parent; #215 is 5 ahead / 7 behind. Reconcile these stacks only after #180's exact head is stable.

No PR was merged, no package was promoted, and no install, service restart, router change or deployment was performed. No tracked file or dependency was deleted.


## Latest continuation — 2026-12-05 (mirror-seed regression)

| PR | Exact head | Latest run | Current evidence |
|---|---|---|---|
| #180 mirror publication | `d3981e5b37b5acf1accdcb7d6f418f272df4ec5d` | `47496206042` | In progress; previous head passed Clippy but had 2 failing mirror/rollback tests, now fixed in this head |
| #197 section-cache projection | `1aa9a1885dd1a5b24c00fdef023c61759443fdfa` | `47496220957` | In progress; based on the separate mirror-map atomic-publication branch, review ancestry before integration |
| #203 config-plan indexes | `9f9844c25d637b057679d9edbae1ba1580ba5593` | `47495027498` | In progress |
| #214 bounded DEFLATE extraction | `c7afbad3129a035d0a9cce2455822e1ace39729e` | `47494954777` | In progress; ARMv6/ARMv7 package qualification is part of the gate |
| #215 mirror seed baseline | `27bb75ee675f0f3d70333b759634e91d79e6b596` | `47496178586` | In progress; based on an older #180 head, rebase after parent stabilizes |
| #216 fixed Huffman cache | `aac6fa9917b10be4e45a2bfd90e27de0ab2c7e6d` | `47495667741` | In progress; child of #214 |
| #219 JSON/UCI/cache offload | `89613767bf784798ae17c514b1ff540f9897287c` | `47496347385` | Run cancelled after branch update; based on an older #180 head, rerun after rebase |

Previously qualified exact heads: #204, #205 and #210 passed their latest recorded Rust/CI runs. Their passing status does not qualify later changes or a combined tree.

### Regression details

The #180 run on `0347ef6` passed Clippy, then failed two unit tests: the out-of-order seed fixture had a base/current-map mismatch, and rollback captured a stale seed payload after an in-memory mirror update. Commit `d3981e5` corrects both paths; run `47496206042` is the required exact-head verification.

### Architecture review

The custom DEFLATE decoder in #214 is a substantial maintenance surface. A pure-Rust mature alternative exists: `flate2` with its `miniz_oxide` backend, or `miniz_oxide` directly with bounded zlib output. Preserve qCompress length checks, checksum validation, output caps and trailing-input rejection. No dependency change is approved until target-device performance and binary-size comparisons are measured.

No tracked files or dependencies were deleted in this continuation. No package was promoted, no install/service restart occurred, and no router or live Tachyon Core was changed.
