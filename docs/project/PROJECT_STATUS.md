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
| #180 — serialized JSON/UCI mirror publisher | `5e8d1a4d` | Exact-head run 47497358194 passed Frontend/Locale, ShellCheck/Packager, Rust Full/Light, Clippy, tests, Pure-Rust audit and ARM64 package qualification | Draft canonical parent; per-AppState mirror gate, narrow projection, generation-aware seeds and three-way merge |
| #181 — nodes-status source projection | `316eb9ac` | Run 47450409223: all jobs passed | Draft; one-file read-model optimization |
| #190 — LAN client read projection | `8ccb68e7` | Run 47454064849: Frontend/Locale and ShellCheck passed; Rust qualification is in progress at ARMv6/ARMv7 package build; ARM64 pending | Draft; one-file UBUS read-path optimization |
| #206 — config-plan reference indexes | — | Closed | Duplicate candidate; active config-plan index work is PR #203 |
| #210 — Smart Detect/LKG file I/O outside state locks | `7f165202` | Run 47493878165 in progress after rustfmt-only correction | Draft; dedicated cooldown-load gate; LKG parsing on blocking pool; expiry regression test |
| #202 — UBUS Clash lookup projection | `f33a4360` | Run 47492389203: all four jobs passed, including Rust Full/Light, tests, Pure-Rust audit and ARM64 package qualification | Draft; four-collection resolver snapshot; no numeric speedup claimed |
| #204 — async lock lifetime follow-up | `939625bf` | Run 47492485775: Frontend/Locale and ShellCheck passed; Rust qualification in progress | Draft; stacked on #202; no lock held across Core child check or batch probe wait |
| #205 — REST response lock scope | `02e6d883` | Exact-head run 47492965380 passed all four jobs; later rerun cancelled | Draft; response writes moved outside Store/Live read-lock scopes; the alternative #217 child is closed |
| #197 — section-cache Store projection | `fd642e7f` | Run [47495559556](https://github.com/Joka-kun/tachyon/actions/runs/47495559556) in progress; base `0beef634` is 85 commits behind current #180 HEAD | Draft; narrow cache-only snapshot to four Store collections; rebase before promotion |
| #203 — config-plan reference indexes | `9f9844c2` | Exact-head run [47495027498](https://github.com/Joka-kun/tachyon/actions/runs/47495027498) in progress | Draft; borrowed source/group/balancer indexes; duplicate-ID behavior explicitly preserved |
| #220 — CLI LiveTelemetry read-model projection | `8a427812` | Exact-head run 47497199540 passed all jobs, including ARM64 package qualification | Draft parent for #230; method-specific event/job/latency read models; no performance claim until matched-device benchmark |
| #213 — UCI rollback baseline consistency | `5444e985` | Closed | Follow-up is tracked in PR #215; do not promote the stale branch |
| #214 — bounded DEFLATE decoder | `c7afbad3` | Run 47494954777: all four jobs passed, including ARM64 package qualification | Draft; custom bounded RFC 1950/1951/Qt decoder and bulk LZ77 match copy; baseline for #228 comparison |
| #215 — mirror seed generation follow-up | `27bb75ee` | Run [47496178586](https://github.com/Joka-kun/tachyon/actions/runs/47496178586) failed; base `3501a90f` is three commits behind current #180 head `ba57d518` | Draft; rebase and rerun after #180 qualifies |
| #216 — fixed Huffman table cache | `aac6fa99` | Run 47495667741: Frontend/Locale and Rust Full/Light passed; ARM64 package qualification in progress | Draft; stacked on #214; no speedup claim before target benchmark |
| #217 — JSON/cache synchronization alternative | `2ea84244` | Closed, unmerged | Alternative global-lock publisher; do not revive; #180 is canonical |
| #222 — mirror cache publication offload | `1e5c8dc0` | Closed, unmerged after failed exact-head qualification | Alternative `spawn_blocking` child; not canonical; revisit only with measured need and a single publisher design |
| #226 — REST full-store replacement regressions | `50a88de3` | Closed unmerged after exact-head run 47498185830 failed formatting | Regression tests are not integrated; recreate/rebase only after the canonical mirror parent is stable |
| #228 — initial `miniz_oxide` prototype | — | Closed and superseded by #229 | Non-wrapping intermediate experiment; do not merge or treat as active |
| #229 — bounded `miniz_oxide` DEFLATE backend | `70118f51` | Exact-head run 47499150384 in progress after rustfmt and Clippy fixes | Draft alternative to #214/#216; ring buffer enforces zlib CINFO, Qt prefix is a bounded capacity hint, Adler-32 and trailing-input checks retained |
| #230 — CLI live-only Store bypass | `c9d16974` | Exact-head run 47498258352 in progress; earlier run failed a proxy-cache assertion and is being rechecked | Draft child of #220; event/job reads and mutations run before the full Store snapshot |
| #231 — cancellation-safe mirror offload | `e05833a0` | Exact-head run 47499238295 in progress; previous attempts failed only rustfmt and formatting was corrected | Draft sibling of #234 on #180; adds blocking-pool publication and separates UCI import from Store-consistent rollback capture |
| #253 — JSON/UCI writer serialization | `93fd3ac6` | Run 47499821734: ShellCheck passed, Frontend/Locale in progress; Rust/target pending | Draft child of #180; UCI -> mirror lock order for direct writers and public captures; rebase from `5e8d1a4d` after #180 stabilizes at `a36063fc`; does not replace non-UCI Store revision pinning |
| #233 — early CLI Store bypass | `464c3c82` | Exact-head run 47498800421 in progress after classification and Clippy fixes | Draft child of #182; Store-independent early diagnostics/state commands skip the full Store clone |
| #234 — Store-to-JSON baseline rebase | `02a98bb5` | Exact-head run 47499259717 in progress | Draft sibling alternative to #231 on #180; read-only Store-managed rebase preserving frontend and concurrent JSON extensions; do not merge both mirror alternatives |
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

PR #226 separates request preparation from commit/response so the real `/api/store` route can be tested across awaited subscription parsing. It covers successful full replacement and JSON/UCI parity, plus a concurrent Store write during preparation that must return HTTP 400 and leave the JSON/UCI mirror unchanged. Head `645a23de` | Run 47499053610: ShellCheck passed, Frontend/Locale in progress; Rust/target pending; previous stale-conflict attempt returned 200, current harness revision awaiting tests
## 2026-12-05 08:29 UTC — verified live-head correction

This section supersedes earlier status snapshots in this file. Status is based on the live PR head and the exact workflow run listed below; a newer commit requires a new run.

| PR | Current head | Latest exact-head evidence | Decision |
|---|---|---|---|
| #180 — canonical mirror publisher | `5e8d1a4d` | Run [47497358194](https://github.com/Joka-kun/tachyon/actions/runs/47497358194) passed Frontend/Locale, ShellCheck/Packager, Rust Full/Light, Clippy, tests, Pure-Rust audit and ARM64 package qualification | Keep as the canonical parent |
| #220 — CLI LiveTelemetry projections | `8a427812` | Run [47497199540](https://github.com/Joka-kun/tachyon/actions/runs/47497199540) passed all four jobs, including ARM64 package qualification | Qualified source candidate; no numeric performance claim |
| #231 — cancellation-safe mirror offload | `e05833a0` | Run [47499238295](https://github.com/Joka-kun/tachyon/actions/runs/47499238295) is in progress; Frontend/Locale and ShellCheck passed on the preceding exact head, Rust qualification is running on the current head | Draft; now distinguishes raw UCI import from a detached Store-rebased rollback baseline. A revision-before/after retry is still required during offloaded publication |
| #229 — bounded miniz_oxide decoder | `57429be3` | Run [47499150384](https://github.com/Joka-kun/tachyon/actions/runs/47499150384) is queued for the preceding head `70118f51`; the current head adds an explicit empty-qCompress-frame regression and needs its own exact-head run | Draft alternative to #214/#216; preserve CINFO-sized wrapping history, output cap, Adler-32 and trailing-input rejection |
| #230 — CLI live-only Store bypass | `c9d16974` | Run [47498258352](https://github.com/Joka-kun/tachyon/actions/runs/47498258352) has Frontend/Locale and ShellCheck passed; Rust Full/Light is still running | Draft child of #220; verify the dispatcher bypass, not only the helper |
| #194 — revision-pinned mirror publication | Branch latest `72f50153`; PR metadata may lag | Run [47499038642](https://github.com/Joka-kun/tachyon/actions/runs/47499038642) is in progress. An earlier head failed mirror/rollback tests and is not evidence for the latest commit | Draft reference implementation; its current retry loop releases the Store read guard before persistence. Integrate the invariant into one cancellation-safe publisher rather than retaining two publishers |
| #198 — subscription refresh revision guard | `30ec713d` | Run [47498661410](https://github.com/Joka-kun/tachyon/actions/runs/47498661410) failed unit tests, including mirror-order regressions and a test-thread stack overflow | Keep Draft; base `240c9300` is stale relative to #180 and must be reconciled before further qualification |

#180 and #220 have full exact-head qualification. #229, #230 and #231 are not yet qualified. #194 remains an alternative/reference and must not become a second production publisher. #228, #215, #217 and #222 are closed/superseded. No PR was merged, no package was promoted and no live system was changed.


## Latest continuation — 2026-12-05 08:32 UTC

| Workstream | Exact head / run | State | Gate |
|---|---|---|---|
| #180 mirror parent | `5e8d1a4d806d8676f1536fcb8c745790781c0c21` / [47497358194](https://github.com/Joka-kun/tachyon/actions/runs/47497358194) | All required jobs passed, including ARM64 package | Parent qualified |
| #231 cancellation-safe revision-aware offload | `aa16bbfa57992ca95df10a45520113d7b3ec6169` / [47499540170](https://github.com/Joka-kun/tachyon/actions/runs/47499540170) | Queued after bounded revision retry + regression test | Full/Light, Clippy, Pure-Rust, ARM64 |
| #242 revision-pinned alternative | `aeb5b1d98efd1d3735dc92318aaed7aa28c7b4df` / [47499178922](https://github.com/Joka-kun/tachyon/actions/runs/47499178922) | In progress; sync work still blocks Tokio and retry is unbounded | Supersede with #231 after it qualifies |
| #229 miniz_oxide decoder | `57429be3b63b9dc81159c102ccd227fb902f8ce4` / [47499336329](https://github.com/Joka-kun/tachyon/actions/runs/47499336329) | In progress; new empty-qCompress regression added | Full/Light, Pure-Rust, ARM64, benchmark |
| #220 LiveTelemetry projection | `8a4278121077b029c626a5fa14f5c80c9f7a69ff` / [47497199540](https://github.com/Joka-kun/tachyon/actions/runs/47497199540) | Exact-head CI passed | Parent candidate |
| #230 live-only CLI Store bypass | `c9d16974866b7d833e51be526ca8eaf0cbc75d72` / [47498258352](https://github.com/Joka-kun/tachyon/actions/runs/47498258352) | In progress | Exact output parity and Full/Light |
| #243 temporary-file cleanup | `ea68dcc9a1c68c94039e6163e2b537592f54517b` | Closed without merge | No file deleted |

PRs #234, #194 and #241 are closed/superseded. No PR was merged, no package was promoted and no deployment was performed in this continuation.


## Current architecture decision gate

### Mirror publication — consolidate on one candidate

- **Qualified parent:** PR #180's last fully green exact head is `5e8d1a4d`. Current head `a36063fc` has a test-only JSON-section path change; run 47499619665 has Frontend/Locale and ShellCheck passed, Rust Full/Light in progress.
- **Preferred candidate:** PR #257 (head `1ecb7b4b`, based on current #180 head) consolidates cancellation-safe per-AppState publication ordering, blocking-pool JSON/cache work, bounded Store-revision retries, pending-seed retry and UCI import/rollback baseline separation. Its first exact-head workflow 47500075885 is queued.
- **Required lock-order integration:** PR #253 (head `93fd3ac6`) defines global UCI transaction gate → per-AppState mirror gate and serializes public UCI writers, seed captures and full publishers. It is complementary to #257, not a second publisher. Its base is stale (#180 head `5e8d1a4d`); rebase and integrate the lock order into #257 before promotion. Verify that owned gates remain cancellation-safe in the blocking worker and that cache-only refreshes retain the narrow mirror-only fast path.
- **Subscription guard:** PR #256 (head `38610652`) rejects memory-only subscription results after a concurrent Store revision change and avoids unnecessary empty-result clones. It is based on superseded #231; rebase it onto #257 or incorporate the guard there before merge.
- PR #231, #234, #242, #244, #247, #248 and #252 are superseded/closed alternatives. Do not merge them separately.
- **REST tests:** PR #237 (head `60b23b06`) replaces closed #226 with route-level success parity, deterministic stale-revision conflict and restore-failure regressions. Run 47499700072 has Frontend/Locale and ShellCheck passed, Rust in progress; its base is older #180 head `5e8d1a4d`, so rebase before merge.

### DEFLATE backend decision

- Custom #214/#216 now carry Qt qCompress size-hint semantics: bounded initial capacity (max 64 KiB), independent application output cap, and Qt framing detection at offset four even for nonzero-leading hints. Fresh exact-head CI is pending after the correction.
- Ready-made #229 uses bounded low-level `miniz_oxide 0.9.1`, CINFO-sized wrapping history, Adler-32 and exact input-consumption checks. Head `01d0fe0e`; run 47499970401 queued. Choose either custom #214/#216 or #229, never both.
- No backend has a measured performance advantage yet. Require matched target-router package size, decode latency, CPU and peak RSS.

### CLI snapshot optimization

- #220 → #230 → #236 → #254 narrows method-specific LiveTelemetry and moves filesystem/state-only routes before the full Store clone.
- #182 → #233 extends optional Store snapshots to early CLI methods while preserving a Store-required fallback.
- Keep the fast paths explicit and test them while the Store write lock is held; never pass a placeholder/default Store to a handler that needs canonical state.

### Cleanup

- The active #119 baseline has no root `tmp_msg.txt`. PR #243 to remove the legacy-main copy was closed unmerged; no file was deleted. Its requirement remains captured in diagnostics/tests in PR #103.


## Stack correction — 2026-12-05 08:43 UTC

| Candidate | Exact head / run | State |
|---|---|---|
| #180 mirror parent | `a36063fcea12627366df3932f1f93a584b39b939` / [47497358194](https://github.com/Joka-kun/tachyon/actions/runs/47497358194) | Required CI and ARM64 qualification passed |
| #257 integrated mirror offload + revision retry | `1ecb7b4bd7715059ae2a4694defe9ca0d45f7405` / [47500075885](https://github.com/Joka-kun/tachyon/actions/runs/47500075885) | ShellCheck passed; exact-head run queued |
| #259 cancellation-safe offload-only alternative | `ed32923cfa11631057d057484f02eab5ebb0ce52` / [47500128242](https://github.com/Joka-kun/tachyon/actions/runs/47500128242) | ShellCheck passed; Frontend/Locale running |
| #229 miniz_oxide decoder | `01d0fe0e301306a6010e060c04eb0b73fd1581d4` / [47499970401](https://github.com/Joka-kun/tachyon/actions/runs/47499970401) | ShellCheck and Frontend passed; Rust queued |
| #230 live-only CLI Store bypass | `a96df4eadff0808a122690d0f27b75cc4cf1f88f` / [47500140213](https://github.com/Joka-kun/tachyon/actions/runs/47500140213) | ShellCheck passed; Frontend/Locale running |
| #220 LiveTelemetry projection | `8a4278121077b029c626a5fa14f5c80c9f7a69ff` / [47497199540](https://github.com/Joka-kun/tachyon/actions/runs/47497199540) | Exact-head CI passed |
| #243 temporary-file cleanup | closed without merge | No file deleted |

Do not merge #257 and #259 together. Prefer one publisher implementation after exact-head qualification. PRs #231 and #242 are closed/superseded.


## Latest continuation — 2026-12-05 08:44 UTC

- PR #253 current head is `a9fc71ff`. Run [47500595253](https://github.com/Joka-kun/tachyon/actions/runs/47500595253) has Frontend/Locale and ShellCheck/Packager in progress; Rust/target qualification has not started on this head. Keep #253 Draft.
- PR #253 remains based on the earlier #180 head `5e8d1a4d`; the #180 parent has advanced to `a36063fc`. Rebase/port after the parent stabilizes. Its lock-order changes must be integrated with the cancellation-safe, revision-pinned publisher in #257 before promotion; the focused branch alone does not prove cancellation safety for an interrupted UCI mutation.
- PR #257 is the current consolidated mirror candidate on head `1ecb7b4b`, based on the latest #180 line. Run [47500075885](https://github.com/Joka-kun/tachyon/actions/runs/47500075885): ShellCheck passed; Frontend/Locale queued; Rust and ARM64 qualification pending. A newer run was cancelled after another branch update, so qualify the exact current head.
- Earlier offload branches #231/#252 and alternative #259 are closed/superseded; do not revive their stale bases. Keep #194's non-UCI Store revision invariant represented in #257.
- PR #220 remains fully qualified, including ARM64 package provenance. No tracked files were deleted.
