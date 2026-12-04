## Current checkpoint — 2026-12-04 15:55 UTC

## Update: architecture alternatives and platform boundaries — 2026-12-04

- Confirmed the product qualification ref is the correct reassessment baseline: `2.0` → `qualification/product-upstream-20261204` is **90 ahead / 0 behind**, with exactly **12 changed paths** and no Rust `src/*.rs` changes. The large Rust hotspots are upstream-shared code; do not refactor them only in this fork. Route any justified core changes upstream first.
- Branch hygiene is now a first-order maintenance task: the repository has **42 open PRs** and **142 branches** across the two observed branch pages. `main` has no common ancestor with `2.0`; `product` is diverged (79 ahead / 143 behind). Do not use either as the working product baseline or change the default branch without a separate qualification decision.
- OpenWrt already uses native `procd` in `openwrt/tachyon.init`; Entware uses its own `entware/S99tachyon` and firmware hooks. Do not introduce another supervisor. OpenWrt `uhttpd`/`rpcd`/`ubus`/`uci` are possible native substitutes for parts of the embedded compatibility layer, but they are not portable assumptions for Entware.
- Alternatives to qualify before custom maintenance: official OpenWrt `ipkg-build` and `apk mkpkg` versus the 1,095-line Python package assembler; official Rust `rmcp` SDK versus the 617-line custom MCP implementation; Hyper/Axum versus the hand-written Tokio HTTP framing in `api.rs`. `jsonrpsee` is not a drop-in for ubus session/object/method semantics.
- Do not replace code on paper. Build isolated parity prototypes and compare exact package contents, install/upgrade/rollback behavior, MCP conformance, HTTP/auth regressions, target binary size, peak/idle RSS and cross-platform installation.
- Immediate sequence: (1) keep upstream Rust core unchanged and map the 12-path overlay; (2) qualify native package-builder parity; (3) compare MCP SDK integration; (4) compare HTTP transport options; (5) decide whether OpenWrt-native HTTP/RPC can be optional without creating an unmaintainable dual path; (6) consolidate only verified PR stacks and prune only proven stale branches.
- No source, package, release, router, firmware or Tachyon Core changes were made in this assessment. Documentation only.



## Update: architecture baseline and qualification queue — 2026-12-04

- Qualification baseline: `qualification/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`; compare against upstream mirror `2.0` at `0d3109340aad4ccbbce6602b6c9bac3f1a555e13` is **90 ahead / 0 behind**. The 12-file delta is limited to CI, frontend, packaging and tests; no Rust source file is in that comparison.
- `Cargo.toml` and `Cargo.lock` are byte-identical to upstream `2.0`: 9 direct dependencies and 56 locked packages. Current evidence does not justify replacing the Rust stack or adding a framework.
- Source inventory at the exact qualification base: 634 tracked blobs / 29,675,522 bytes. Largest Rust modules: `config_gen.rs` 38,910 lines; `ubus_bridge.rs` 23,542; `store.rs` 16,531; `diagnostics.rs` 13,246; `core_mgr.rs` 12,133; `net_stack.rs` 10,770. Treat these as structural indicators, not performance measurements.
- PR qualification snapshot: #78 CI run 47363207451 **SUCCESS** on exact candidate 0d6221e; #84 run 47366985635 **SUCCESS** on b28bed71; #87 previous run 47369259449 **CANCELLED** on 021969f. Current #87 head is `cc2ebada8baac39aebafeb60269920bb4d3c6b9b`: it includes a one-pass ASCII-lowercase optimization and three CSQTT parser tests, followed by a one-line rustfmt correction. Run 47371629764 on its parent 7b21a2 hit only a formatting failure; replacement run 47371924064 is **PENDING** on the exact corrected HEAD. #88 run 47370522160 **IN PROGRESS** on code-bearing parent 2ce5373; current branch head 3a91425 is a generated PO/POT timestamp-only `[skip ci]` child. #85 is closed without merge; #42 remains open, non-draft and mergeable.
- There are 42 open PRs. Several are deliberately stacked (#39 → #48 → #87 and #75 → #88); do not merge them independently or create overlapping extraction branches. One cleanup PR targets old `main`, which is still the separate legacy ucode history.
- Next priorities:
  1. Finish exact CI for #87 and #88; inspect their complete parent chains and keep each result attached to its tested SHA.
  2. Consolidate only qualified changes into one candidate; no automatic PR-chain merges.
  3. Continue the `config_gen.rs` audit by mapping call dependencies and visibility before further extraction. Prefer cohesive protocol/import/routing modules over arbitrary line-count splitting; move tests with their owning module only when private-access and fixture behavior remain intact.
  4. Audit `ubus_bridge.rs` / `store.rs` for one authoritative JSON/UCI writer and transaction owner; do not add another persistence framework.
  5. Keep updating this ROADMAP and PROJECT_STATUS after every work session.
  6. Compact the append-heavy engineering documents after preserving unique decisions and evidence: current ROADMAP / PROJECT_STATUS / ENGINEERING_NOTES are approximately 372k / 277k / 302k characters. Keep ROADMAP as a concise active plan, PROJECT_STATUS as a current snapshot, and link historical CI/session evidence to GitHub PRs and runs. Do not discard unique decisions or test receipts.
- Safety gates unchanged: no merge, product promotion, release, deployment, router changes or Tachyon Core source changes without separate authorization and complete qualification.

Этот блок — актуальная точка состояния. Более ранние checkpoints ниже сохраняются как история и не должны переопределять текущие статусы.

### Квалификация точных HEAD

| PR | HEAD | CI | Состояние |
|---|---|---|---|
| #78 — consolidated build | `0d6221e95f59684df4cc1efeb8fafbc35589a487` | run `47363207451`, 4/4 jobs SUCCESS | Draft, open, не объединён |
| #84 — DNS CLI dedup | `b28bed71c90557eb6f46eb22fac7cddfc37dfc7b` | run `47366985635`, 4/4 jobs SUCCESS | Draft, open, не объединён |
| #85 — unused SVG | `5634e37f837308be366bef167f8c36ca30543b1c` | run `47364931873`, 4/4 jobs SUCCESS | Closed, not merged; только квалификационное доказательство |
| #87 — WDTT/CSQTT module | `cc2ebada8baac39aebafeb60269920bb4d3c6b9b` | run `47371924064` PENDING on exact HEAD; previous `47371629764` failed rustfmt on parent, corrected in this HEAD | Draft, open; no PASS claim |
| #88 — manual rollback receipts | `3a91425e63cd668416a1cebd5c07ca2ca7be5a4e` | run `47370522160` IN PROGRESS on code-bearing parent `2ce5373`; current head is locale-only `[skip ci]` child | Draft, open |

#78 и #84 имеют успешные четыре job каждый, включая Rust, Full/Light, ShellCheck/Packager и qualified ARM64 package job. Это не означает merge, promotion, release или install. #85 закрыт без merge.

### Документация

PR #42 остаётся открытым, не merged. Рабочая ветка инженерной документации: `docs/project-source-of-truth-20261204`. Обновлять её, а не создавать параллельные Library snapshots. После каждого рабочего сеанса синхронизировать ROADMAP и PROJECT_STATUS; ENGINEERING_NOTES обновлять только новыми source-backed фактами.

### Следующие действия

1. Дождаться полного результата run `47370522160` для exact HEAD #88; при failure разбирать конкретный job/step, не перезапускать весь workflow без причины.
2. Получить exact-head CI для #87; до этого держать PR Draft.
3. Перед дальнейшим дроблением Rust-модулей построить карту символов, call graph и реальных зависимостей для `config_gen`, затем `ubus_bridge`.
4. Выбирать границы по cohesion и направлению зависимостей, не по размеру файла. Один extraction за раз; без новых зависимостей и изменения поведения.
5. Отдельно сократить дублирование инженерной документации, сохранив уникальные технические доказательства и историю.

Ограничения сохраняются: без merge, product promotion, release, install/deployment, изменений роутера или отдельного Tachyon Core.

---

# ROADMAP — Tachyon / Tachyon Core

## Update: first-principles architecture reassessment baseline — 2026-12-04 15:55 UTC

- Read-only baseline for the independent architectural reassessment of `Joka-kun/tachyon`; no source, package, release, router or Tachyon Core files were changed in this session.
- Repository metadata confirms public fork `Joka-kun/tachyon`, default branch `main`. The current qualification line is separate from the default branch. Comparing `2.0` with `qualification/product-upstream-20261204` reports **90 commits ahead, 0 behind, 12 changed paths**. The 12-path diff is limited to CI, package build/test tooling, dashboard/update UI and locale assets; it is not a broad source-code fork divergence.
- Baseline Rust manifest has **9 direct dependencies** and explicit `full`/`light` feature sets. The architecture is a single Rust binary with Tokio-native HTTP/network/process primitives and an existing TypeScript/LuCI frontend; this does not by itself prove the current subsystem boundaries are optimal.
- Largest source hotspots on the inspected qualification ref: `src/config_gen.rs` 38,910 lines; `src/ubus_bridge.rs` 23,542; `src/store.rs` 16,531; `src/diagnostics.rs` 13,246; `src/core_mgr.rs` 12,133; `src/net_stack.rs` 10,770; `src/updater.rs` 7,416; `src/api.rs` 6,203. These are investigation priorities, not automatic extraction/deletion targets.
- `src/ubus_bridge.rs` currently documents and implements several distinct responsibilities: LuCI HTML/static assets/translations, JSON-RPC ubus, UCI endpoints, CGI helpers and CLI bridge. `src/api.rs` separately provides HTTP/REST/MCP entry points. `config_gen.rs` combines protocol URI parsing with Core configuration compilation. The reassessment must trace actual callers, state ownership, side effects, feature gates and test boundaries before deciding whether to split, consolidate or adopt native platform services.
- Recent candidate evidence: PR #78 remains Draft/open, but workflow run [47363207451](https://github.com/Joka-kun/tachyon/actions/runs/47363207451) completed all four jobs successfully, including formatting, Clippy, unit tests, musl checks, ARMv6/ARMv7 package build and exact-source ARM64 package/artifact binding. This is qualification evidence for that exact commit `0d6221e95f59684df4cc1efeb8fafbc35589a487`, not merge/release approval.
- PR #85 workflow [47364931873](https://github.com/Joka-kun/tachyon/actions/runs/47364931873) also completed all four jobs successfully for its own candidate. PR #85 is closed unmerged; do not transfer its result to the distinct combined cleanup candidate PR #82.
- Current review candidates include Draft/open PR #88 (manual rollback receipts; head `2086cda9bc10e05159e089de4c11902053b20a32`), #87 (WDTT/CSQTT parser extraction; head `d2e719273fcca6a105f17e17a30f6b3ec9fe7164`), #82 (repository cleanup; head `6fc20c3019956927bb369460edb88ce31cc999f1`) and #84 (DNS self-test CLI deduplication). No workflow runs/status checks were returned for #87/#88/#82 at this observation; this is **unverified**, not a pass or failure.
- Documentation migration PR #42 remains open and unmerged. This update is made on its designated working branch `docs/project-source-of-truth-20261204`; do not maintain parallel Library copies as live documents and do not merge automatically.
- Next: build a source-backed component/call/dependency/side-effect map; inventory actual runtime and package contracts; then compare the current embedded services with OpenWrt-native `uhttpd`/`rpcd`/ubus/UCI/procd and the existing OpenWrt SDK/package system, while explicitly testing Entware portability, Full/Light behavior and the single-binary requirement. Do not extract code solely to reduce file length.


## Current checkpoint — 2026-12-04 15:57 UTC

### P0 — finish the active qualification work before opening another overlapping change

- **PR #88 — manual Last Known Good rollback receipts.** The previous exact run [47369480178](https://github.com/Joka-kun/tachyon/actions/runs/47369480178) passed formatting and Clippy but failed one unit test: `lkg_rollback_response_rejects_apply_failure_after_commit` expected `changed=true`, while the apply-failure response omitted the field. The failure is a real response-contract omission, not a toolchain failure. Fixed in commit `2ce53732463564c163570483ec02c67694a2f383`: both committed-but-not-applied branches now report `changed=true`; the missing-apply test now asserts it. New exact-head run [47370522160](https://github.com/Joka-kun/tachyon/actions/runs/47370522160) is active: ShellCheck/Packager PASS; Rust and Frontend/Locale are still running. Keep Draft; no test PASS claim until this run completes.
- **PR #87 — WDTT/CSQTT parser extraction.** Current head `d2e719273fcca6a105f17e17a30f6b3ec9fe7164`, based on #48 head `474badac6ce8da9f2d997a36170398a32a27931a`. The 972-line parser block is moved to `src/config_gen/wdtt.rs`; dispatcher/facade stays in `config_gen.rs`. Normalized moved code was compared byte-for-byte (31,790 characters) after stripping only visibility qualifiers. Current-head commit adds only four generated PO/POT timestamp-header updates on top of the source commit. Run [47369259449](https://github.com/Joka-kun/tachyon/actions/runs/47369259449): Frontend/Locale and ShellCheck/Packager PASS; Rust job still active. No package qualification or behavior-change claim.
- **PR #84 — DNS selftest CLI deduplication.** Exact head `b28bed71c90557eb6f46eb22fac7cddfc37dfc7b`; run [47366985635](https://github.com/Joka-kun/tachyon/actions/runs/47366985635) completed with all four jobs SUCCESS. Keep Draft pending stack review; do not merge or promote.
- **PR #82 — conservative repository cleanup.** Exact head `6fc20c3019956927bb369460edb88ce31cc999f1`; run [47365236027](https://github.com/Joka-kun/tachyon/actions/runs/47365236027) completed with all four jobs SUCCESS. The Full ARM64 APK/IPK payload SHA was independently matched to build metadata; neither package contains the removed legacy LMO, `.env.example` or SFTP entries. This is exact-candidate evidence only; no deployment.
- **PR #80 — legacy LuCI LMO removal.** Exact candidate CI and APK/IPK provenance were previously verified in run [47363633622](https://github.com/Joka-kun/tachyon/actions/runs/47363633622). Active PO/POT and runtime fallback paths remain; no further locale deletion is justified until their generation/packaging contract is deliberately migrated.
- **Documentation source of truth.** PR #42 remains open and unmerged. Continue updating this branch `docs/project-source-of-truth-20261204`; do not maintain parallel Library snapshots as live documentation.

### Next sequence

1. Wait for exact-head CI [47370522160](https://github.com/Joka-kun/tachyon/actions/runs/47370522160) and [47369259449](https://github.com/Joka-kun/tachyon/actions/runs/47369259449); inspect failing job logs if either fails.
2. Keep #88 and #87 Draft until source CI and their stacked-base relationships are reviewed. Do not equate source CI with release-package qualification.
3. Reconcile tested stacks on one qualification base only after their parent PRs are qualified; preserve the upstream mirror and do not retarget across overlapping workflow/locale changes blindly.
4. Continue the existing package lifecycle / JSON-UCI ownership audit; do not create a competing writer, transaction layer or duplicate parser extraction while those PRs are open.
5. Keep all merges, product promotion, release, install, deployment, router changes and Tachyon Core changes outside this work session.

No merge, release, package promotion, install, deployment, router/Core/upstream mutation or performance claim was made in this checkpoint.


## Update: #85 passed Rust and ARMv6/ARMv7 gates — 2026-12-04

- #85 run 47364931873: Frontend PASS, ShellCheck/Packager PASS, Rust Check/Test/Pure-Rust Audit SUCCESS; ARMv6/ARMv7 release package build completed; Qualified product ARM64 package step now building. This is exact #78 commit 0d6221e plus only deletion of assets/readme/divider_stream.svg, so it provides combined source qualification for #78 plus cleanup through ARMv6/ARMv7. Do not equate this with final ARM64 artifact receipt until step and artifact checks finish.
- #78 own run 47363207451 attempt 2 still reports ARMv6/ARMv7 package step in progress, but #85 equivalent source has passed that job. Keep both records.
- #84 current head b28bed71c90557eb6f46eb22fac7cddfc37dfc7b, latest run 47366985635 in Clippy; no final result yet.
- #73 remains separate and in progress.

## Update: DNS dispatch detection consolidated — 2026-12-04

- #84 latest source head b28bed71c90557eb6f46eb22fac7cddfc37dfc7b (main.rs; prior commits 375eb32, de22fd0, 5e0f54d, 50cbc306). Added dns_selftest_options_start to centralize command recognition and argument offsets; main match now uses one guarded arm. Tests assert direct and nested aliases resolve to offsets 1 and 2, unrelated dns speed-test is not captured, and both dns-selftest/dns are local commands. Corrected earlier Rustfmt and E0308 Arc type issues. Latest CI 47366985635 queued at observation; no PASS claim.
- #78 run 47363207451 attempt 2: latest job 145152341575 has formatting, Clippy, Full/Light tests, service-probe fixture, Pure-Rust audit, MIPS32 atomic audit and six musl checks all SUCCESS. ARMv6/ARMv7 package build is running since 15:32:40 UTC. First attempt's single MASQUE rename test failure did not reproduce on attempt 2; no code change or test suppression.
- #85 cleanup deletion and #73 checked source parsing still building ARMv6/ARMv7 package after preceding checks; no full CI claim. Next promote only after these complete and independent package identity is rechecked.

## Checkpoint: CI повторной сборки и cleanup/CLI PR — 2026-12-04

- #78 run 47363207451 attempt 2 latest Rust job 145152341575: formatting, Clippy, Full/Light unit tests, service-probe fixture compile, Pure-Rust audit, MIPS32 atomic audit and all musl target checks SUCCESS. ARMv6/ARMv7 release package build is the only remaining Rust-job step in progress. First attempt had one Light MASQUE rename test failure (776 Full PASS, 608 Light PASS/1 fail); attempt 2 passed all tests without code changes. Treat first result as non-reproducible at current evidence, do not suppress test. #78 product ARM64 qualification job awaits Rust job completion.
- #84 current head 5e0f54dd6f574611ad5213fd841cf6b1dd66a7e5, src/main.rs only; latest commit fixes type mismatch by accepting &Arc<AppState> in shared DNS selftest runner. Initial CI 47364685887 rustfmt-only failure was corrected by generated style commit de22fd029bd38dfd0c8a90ec77dd7d12edaf9de7; new run 47366284989 is in progress. Earlier latest compile found E0308 expected &Arc<AppState>, fixed in 5e0f54d. Do not claim PASS until new CI.
- #85 exact one-file deletion remains in progress: run 47364931873, ShellCheck/Packager and Frontend PASS, Rust checks and ARMv6/ARMv7 package build in progress. Only verified unreferenced assets/readme/divider_stream.svg removed. No other candidate files deleted.
- #73 rustfmt correction was followed by generated locale commit; latest branch head ae3e46b465e882fae12fd12aa0715357bfc74516 and run 47365315311 in progress; Rust reached ARMv6/ARMv7 packaging, frontend PASS. No final qualification yet.
- Docs cleanup audit added: docs/project/CLEANUP_AUDIT.md commit abe7a29eca25d9f851755a50c7b4d2ab6ae55fb1; ROADMAP ccbb573dedcf07b3355baaa03c85ad12d73620f1; PROJECT_STATUS effafe56cb3ad7895317ce7c9387ea8364fb35dc; ENGINEERING_NOTES d0174b3714449e9184abcaf1b88516ca8db23160. Beads hl4252bdf-bgp and hl4252bdf-0fvm updated.
- Next: wait #78 ARMv6/ARMv7 build and product ARM64 job; qualify #84/#85; only then combine #78/#84/#85 into one product candidate. Continue only evidence-backed cleanup. No merge/release/deploy/router/Core/upstream changes, no runtime performance claim.


## Checkpoint: безопасная очистка и устранение дублирования CLI — 2026-12-04

- #78 Draft candidate commit 0d6221e95f59684df4cc1efeb8fafbc35589a487: ShellCheck/Packager and Frontend/Locale CI SUCCESS. First Rust attempt had 776 Full tests pass, Light suite 608 pass / 1 fail at unrelated-to-diff existing ubus_bridge::tests::masque_node_rename_persists_active_selected_tag_across_save_and_apply_sync, expect("Main") src/ubus_bridge.rs:22307. Run 47363207451 attempt 2 currently rerunning Rust; no qualification claim until complete. Do not mask test or assume flake; investigate only if repeat.
- New Draft #84 on #78, branch qualification/product-upstream-cli-dns-selftest-dedup-20261204, commit 375eb32e4a5e84f047a7c0de8f91d7a08d098422, only src/main.rs. Removed duplicated direct/nested DNS selftest option parser into one helper; corrected args offsets because args already excludes executable: direct options start 1, nested 'dns selftest' check args[1], options start 2. Existing implementation skipped first option and nested alias guard checked wrong index. Added tests for aliases and invalid seconds fallback. CI 47364685887 in_progress. No Core/config/runtime changes.
- New Draft #85 on #78, branch qualification/product-upstream-remove-unused-readme-divider-20261204, delete only assets/readme/divider_stream.svg (blob 9d5a8be5cd73257f1a1b8097c9a22e6aa5d6a164, 202 bytes), current tree had no reference in README.md/README.en.md, all RU/EN chapter markdown, mkdocs.yml or docs/overrides/main.html. 13 remaining README SVG assets referenced. CI 47364931873 in_progress. Exact deletion commit 5634e37f837308be366bef167f8c36ca30543b1c.
- Cleanup audit at #78 base: all 36 docs screenshots (18 EN/18 RU) referenced by corresponding chapter/README; duplicate gettext POT/PO blob pairs retained because canonical frontend locale and LuCI packaging paths both consume them; all tracked Rust src/*.rs modules are declared by main.rs (feature-gated modules included); tools scripts have explicit build/CI/manual roles; fixture service_probe_tls_socks.py is compiled by CI. No other safe orphan deletion established. Do not delete vendor LuCI/EntWare resources or generated package assets based on duplicate content alone.
- #73 formatting failure fixed in commit fc3a9ad2ada0d0f92a5e83a02bc1b2f780b39623, new run 47364189629 in progress. #79 compatibility JSON/UCI writes and other PRs remain independent; do not duplicate.
- Beads hl4252bdf-bgp and hl4252bdf-0fvm updated. Next: finish #78 Rust retry; qualify #84/#85, then combine only after base candidate success. Continue audit direct writers and single JSON/UCI owner; no merge/release/deploy/router/Core/upstream changes, no performance claim.


## Checkpoint 2026-12-04 — очистка исходного дерева и checked client bypass

- #77 run 47363106470 failed rustfmt only, raw Rust job 145145621532 reports three formatting hunks in new bypass regression. Current 7f13dd7b5f7327d4ba0d194826fee49568332546 was date-only child of b79251e; exact correction committed eb1f5c77968913b14a9f06336062cc74f6aae1bf, ubus_bridge.rs +9/-3 only, blob edaec251f3d31b5e47dd31c412a0e9e3b81256a8. Replacement run 47363729540 fmt/Clippy/unit-test step SUCCESS, frontend/packager SUCCESS, musl cross target still active. No full package claim.
- Complete recursive GitHub tree inventory on #78 exact 0d6221e95f59684df4cc1efeb8fafbc35589a487: 635 tracked blobs, 29,695,967 bytes, no empty files, no tracked conventional backup/archive/target/dist/node_modules paths; exactly two duplicate blob pairs (PO/POT source and distribution mirrors, 1,220,222 bytes duplicated in checkout). Read package.json, distribute-locales.js, build.sh: mirrors and prebuilt Full views are active; preserve Full/Light/Entware, generated contracts, translations and tests. Do not equate checkout bytes with router RAM/flash.
- #80 parallel LMO cleanup exact be12d3d35f85fd338c4290ebe863b7aaf97e49df on #78: verified recursive tree 634 blobs, no .lmo, retained four PO/POT blobs unchanged; 364,404-byte legacy binary removed, narrow ignore added. Tree total 29,331,679 bytes, net reduction 364,288 bytes including ignore change. Frontend/packager PASS, Rust tests active run 47363633622. Runtime migration cleanup remains. #81 parallel cleanup on upstream qualification: divider_stream.svg 202 bytes and fe-app-tachyon/.env.example 397 bytes removed. Independent SFTP audit of exact #78 tree: only env template name matches deployment pattern; legacy tachyon/files directory absent, 16 relevant exact source files searched for variable names/.env.example/dotenv/sftp with zero hits; default-branch search also zero (not whole branch grep). Attempt to create cleanup branch found existing #81, then deletion found concurrent 841274b26f6b4d67fc0a8a23d688cb22254c083b already removed env; read-back compare 50fea3d→841274b only env removal, tree confirms both absent, 632 blobs. PR comment 7415782784. CI 47364197284 active. No duplicated removal or PR. Across separate cleanup candidates 3 files totaling 365,003 raw bytes (not integrated).
- Local Home Lab VPN project still HOLD_INVALID_INDEX_RECEIPT, commit 216afde37c427e147130c2f595be52d876be6fdb. Scoped cleanup inspect returned CURRENT_MANIFEST_HOLD; do not bypass; no local archive/delete. Container cannot resolve GitHub, full local clone/git grep/rustfmt unavailable. #78 combined build and #79 write receipts active, no duplicate extraction. Next: qualify #78→#80, #81 and reconcile both cleanup patches onto combined candidate; remove only proven orphan assets, prefer single source of generation after reference/packaging verification; #60→#66→#71→#77/79 integration then uci_compat ownership. No merge/release/deploy/router/Core/upstream changes, no performance claim.


## Актуальный checkpoint — очистка файлов, квалификация транзакций и восстановление, 2026-12-04

- **Очистка:** exact base 3820165767c77011d4fcd39957b8ed8322f09f80 recursive tree 634 tracked blobs, not truncated; duplicate hashes only 2 pairs (frontend PO/POT and LuCI copies). Retain both because packaging/distribution consumes them; no .bak/.orig/.tmp/.pyc/.log archive candidates in inspected tree. Candidate assets/readme/divider_stream.svg (202 bytes, blob 9d5a8be5cd73257f1a1b8097c9a22e6aa5d6a164) not referenced in 71 inspected relevant source files (14 README/build/docs tooling, 19 EN docs, 19 RU docs, 19 other SVGs), zero failures; additional 5 changed docs PR files also checked, zero references. Upstream default code search returned no matches (supplemental only). Deleted exactly this unused doc SVG in existing #42 branch, [507d9837976571f040c26ab8ee9ef71f603646ae](https://github.com/Joka-kun/tachyon/commit/507d9837976571f040c26ab8ee9ef71f603646ae), parent d35857e39fddbbc2d8d98d2d87e2835de4cea0ac, readback only removal +0/-3, no force. Not full repo text-reference audit; external links not tested; no runtime or measurable size improvement claimed. Preserve generated UI, Entware resources, lockfiles, tests, packaging and documentation. No duplicate PR.
- **#60 combined PASS:** [47359602326](https://github.com/Joka-kun/tachyon/actions/runs/47359602326) exact 2051a7a6a29cb392d13941d151ae294b21aca19c, all 4 jobs SUCCESS. Raw Rust job 145133267420: Full 783/783 and Light 616/616, three checked transaction regression tests all passed both editions. #66 47361240018 Rust/frontend/packager SUCCESS, ARM64 in progress at observation. #62 corrected run 47361027116 all four jobs SUCCESS, source a34c6457985edd8bce55e5c32209443070cd2e33; verify head delta and raw test evidence before policy changes. These are isolated candidate qualifications, not combined release approval.
- **#72 diagnostics:** run 47362876470 failed rustfmt only, raw job 145144801257 snapshots.rs:2479. Published 85eb5f6a3844de225af3c99c6458a03b5d8c5521 on CI ref (parent 532436ff32d513e3e387fb9fd834d2d21243ac31 date-only locale child), synchronized PR ref. Run 47363431293 passed formatting, failed Clippy err_expect snapshots.rs:2495 (job 145146763696); corrected explicit match in [639539ab5aa180e766948d24e5e15119b892db01](https://github.com/Joka-kun/tachyon/commit/639539ab5aa180e766948d24e5e15119b892db01), parent bf25fd365a8b04cde1e29aa3299619cade84c6cc, both refs updated without force. Readback only test hunk, no production changes or weakened checks. [CI 47364040087](https://github.com/Joka-kun/tachyon/actions/runs/47364040087) in progress; target RED not observed yet. Do not merge diagnostic.
- **Architectural cleanup parallel #75:** ac373f98776ecded4a16c8befa4e73af9176455c deletes legacy prebackup branch in core_mgr.rs (26 lines) that could overwrite backups even for rejected legacy update/install/reinstall; retains actual updater backup owner and adds regression tests. Reviewed actual diff, no duplicate code change. Run 47362887559 on d8f2518d51dbbe8d9ddbe3e03b8631f2571f2033 pending at observation. New #73 source parse capture, #74 probe boundary, #76 panel auth, #77 client bypass in parallel; coordinate before further edits.
- Next: qualify #72 target RED then minimal shared restore contract, #60→#66 integration and native mirror ownership, consolidate updater stack (#52→#56→#58→#64→#67→#68→#70→#75), retain original upstream + Core. Prioritize eliminating duplicate code and unreachable paths rather than deleting used assets; inspect #50 frontend build orchestration for duplicated full/light command pipeline and reconcile package stack #47/#50/#51/#53/#55 before changes. No merge/release/deployment or router/Core/upstream changes, no performance claim.


## Checkpoint: проверяемая запись JSON/UCI — 2026-12-04

- New Draft [PR #79](https://github.com/Joka-kun/tachyon/pull/79), branch qualification/product-upstream-compat-write-receipts-20261204, exact base #71 `a069a01c99b18d1fcb9de5bcc76fdaa0e7a6b54d`, source commit `8da9d08f5f91c8ecfcff3dc4e12e6b1863ff94fe`, ubus_bridge.rs blob `6b221d0598645c89d9e1856317eda1f551d4172f`. Verified actual commit diff one file two hunks +101/-14. New private persist_json_sections_at accepts explicit JSON path, optional UCI path and receipt; returns independent write-if-changed results. Reuses crypto_gen existing atomic writer (parent mkdir handled there), Map serialized directly without cloning Value::Object. Production wrapper separately logs JSON/UCI failures to stderr, updates LAST_UCI_MTIME_NS only on successful legacy write or unchanged result; both writes attempted independently, existing platform gate retained. No new cache, lock, dependency, API envelope change or implied rollback after native commit.
- Added test_compatibility_write_receipts_distinguish_destination_failures: isolated temp directories as blocked file destinations, JSON fail/UCI success, JSON success/UCI fail, both fail, JSON-only unchanged, both unchanged. Checks actual bytes vs existing serialization, independent outcomes and local receipt unchanged on UCI failure. No global cache/live filesystem paths. CI [47363229381](https://github.com/Joka-kun/tachyon/actions/runs/47363229381) in_progress at observation, no local Rust toolchain/test execution or PASS claim. This is narrowly observable stderr, not API error propagation or a reproduced old regression. Cache update before persist, startup/reload ignored failures, external UCI race, stale mirror ordering and retry/reconciliation remain open; mtime after successful write is not external-writer exclusion. Keep derived section-cache separate; no atomic multi-file guarantee. Coordinate eh3 after combined prerequisites.
- Current CI recheck: #60 combined run 47359602326 Rust/frontend/packager SUCCESS, ARM64 in progress; #66 run 47361240018 frontend/packager SUCCESS, Rust in progress; #71 run 47362401953 frontend/packager SUCCESS, Rust in progress. #66 previously verified 27/27 partial edit arms, three full replacement arms separate. #72 diagnostic restore side effects, #73 source parsing snapshot, #74 service probe, #75 updater backup work in parallel, do not duplicate. #79 stacked on #71, rebase/reconcile after parent qualification, package provenance #47/#50 prior independently verified Full packages only. Next: verify exact #79 CI, deterministic stale mirror and bootstrap/reload fault fixtures; define explicit postcommit degraded/mirror status, do not map mirror error to transaction rollback. Single uci_compat owner extraction once dependencies qualified, then remaining writers. No merge/release/deployment or router/Core/upstream changes, no measured performance claim.


## Checkpoint: единый кандидат сборочной системы #78 — 2026-12-04

- Published Draft [#78](https://github.com/Joka-kun/tachyon/pull/78), qualification/product-upstream-build-consolidated-20261204, commit 0d6221e95f59684df4cc1efeb8fafbc35589a487, tree ddd02389133c35f9ec031430fa4a0b85b5295e3b. Exact parent #50 e37b12a18783f98a2229b205a94f0a80e504d780, already includes #47 22a14801cf7836d035084f6a327c310b3546d3f8 (ahead14/behind0 verified). Transplanted six exact #51 locale blobs after verifying base unchanged vs 3820165; exact #53 release workflow blob and applied its test hunks together with #55 fresh-output guard and test on existing #50 test suite. Only unreachable if false block removed from CI, fail-closed dirty/untracked checks and payload lineage retained. Exact GitHub readback 10 files +298/-14, build.sh mode 100755 retained. No new dependency. CI [47363207451](https://github.com/Joka-kun/tachyon/actions/runs/47363207451) queued; no local test or combined PASS claim. Prior tool call limit recovered by publishing blobs in smaller batches; no partial branch mutation. Original PRs left unchanged; no duplicate implementation.
- Qualification requirements: all Full/Light Rust/Node/packager tests, no date-only drift on repeat generation, fresh directory and SOURCE_DATE_EPOCH fixtures, exact APK/IPK payload receipt independent of workflow; confirm current #50 ancestry remains applicable and reconcile concurrent changes. Independent receipts for earlier #47/#50 remain valid only for their exact artifacts. Beads hl4252bdf-bgp updated.
- Parallel work now includes #69 client-ticket import, #71 checked UBUS Telegram, #72 restore side-effects diagnostic (do not merge), #73 async source parsing, #74 HTTPS probes, #75 backup guard, #76 panel auth, #77 client bypass, #79 JSON/UCI persistence. No duplicates or unsupported PASS claims. Next: qualify #78 and consolidate other already-tested stacks, keep explicit replacement separate from checked edits; review #79 mirror write ordering/failure semantics before further extraction. No merge, release, deploy, router/Core/upstream changes or performance measurement.


## Checkpoint 2026-12-04 — checked client bypass и продвижение квалификации

- #60 combined run 47359602326 now Rust/frontend/packager SUCCESS, ARM64 building; #66 run 47361240018 Rust tests/frontend/packager SUCCESS, cross package in progress. #71 run 47362401953 fmt/Clippy/unit tests SUCCESS (step API), frontend/packager SUCCESS, musl cross target in progress. Exact #71 current a069a01c99b18d1fcb9de5bcc76fdaa0e7a6b54d is date-only locale child of 16fc0378702f75ca32b22930bb53973d9f545b4c, verified compare. Do not restart parent CI. Prior #47/#50 independently verified payload evidence in previous checkpoint remains exact-candidate only.
- New Draft [#77](https://github.com/Joka-kun/tachyon/pull/77) on #71 exact a069a01c, branch qualification/product-upstream-checked-client-bypass-20261204. UBUS toggle_client_bypass used detached d.clone() and unchecked commit; now common ExpectedStore captures fresh snapshot/candidate under one read lock, checked commit via commit_client_bypass_edit; preserved existing enable/disable/toggle and response, mirror/reload only after successful commit, no retry. Commit b79251e309e0dc2768794ef0dc4d4188905de1fe, ubus_bridge.rs blob ebc1c54879e3b443f105ee0f87e45b24da25fa35, +92/-45 (includes test and moved code). New Full/Light temp fixture validation rejection checks bypass list/generation/disk/LKG/Core unchanged. Five static readback observations verified. CI 47363106470 in_progress, not yet compiled/tested. No new dependency. Keep #77 stacked, do not merge yet.
- #72 restore diagnostic RED, #73 source parse snapshot guard, #74 service probe boundary, #75 backup rejection, #76 panel auth persistence are concurrent separate tracks; avoid duplicate changes. #74 and #71/#77 both modify ubus_bridge.rs, require integration reconciliation. Next: finish exact CI #60→#66→#71→#77; remaining UBUS import/selector/watchdog and compat mirror writers classified individually, preserve intentional replacements. Single uci_compat owner eh3 after consolidated base; test mirror error/ordering, restore failure #72, #69 client ticket and #76 auth separate. No merge/release/deploy/router/Core/upstream changes, no performance claim.


## Актуальный checkpoint — восстановление профиля без преждевременных побочных эффектов, 2026-12-04

- Source audit exact #66 6feeccf200f6a53bf38b45f03d6839d0f60fcbc9: api.rs:2611–2643 REST restore writes compatibility map through set_json_sections_snapshot and calls restore_certs before commit_and_sync; pre-restore snapshot result ignored. snapshots.rs:1051–1070 snapshot_restore writes certs before transaction; transfer import 1730–1780 writes certs and clears import buffer before commit. restore_certs 308ff returns count, ignores mkdir and per-file write errors. ubus_bridge.rs:228 persists JSON/UCI through set_json_sections_snapshot; mirror errors not propagated. These are source-observed hazards, not live incidents. Preserve whole replacement/merge distinction, validate candidate and TLS file references, stage writes with error propagation and rollback using existing durable writer where appropriate; do not simply reorder cert writes without checking compiler/activation dependencies. No new daemon/database.
- New diagnostic Draft [#72](https://github.com/Joka-kun/tachyon/pull/72), commit [8f17a31caa3e69a728572c0f71eea9ec3450178e](https://github.com/Joka-kun/tachyon/commit/8f17a31caa3e69a728572c0f71eea9ec3450178e), exact #66 base above, only src/snapshots.rs +68/-0, blob e208b6ded74a55adffaad10c2ed514634d02287c. Read-back verified. test_rejected_snapshot_preserves_existing_certificates creates temporary state/cert dir and two synthetic files, invalid disable_quic_mode fixture based on existing transaction regression. Logs RESTORE_EVIDENCE booleans before assertions: rejection, persisted store unchanged, live mode, Core config absent, existing cert unchanged, new cert absent. Expected RED on actual precommit certificate mutation, not yet observed. No production code change; no real certificates or router touched. Original PR branch missed CI push glob; exact same commit published as CI-only ref qualification/product-upstream-restore-side-effects-regression-20261204, no second PR. Comment 7415589307. [CI 47362876470](https://github.com/Joka-kun/tachyon/actions/runs/47362876470) in_progress. Do not merge diagnostic. Beads hl4252bdf-0fvm updated.
- Parallel work #69 checked client ticket import (cc625c5b59e5be1c800fbec52ce9d0c77446e361, run 47362026280 on b99f50cd), #71 checked UBUS Telegram (16fc0378702f75ca32b22930bb53973d9f545b4c, run 47362401953), #68 streamed install and #70 native file lock (b797808cf965481441af3804aa7d92f80b449227, run 47362131653 on 774bd91c); all in progress as observed; do not duplicate. #60 run 47359602326 and #66 47361240018 still in progress; #62 corrected run 47361027116 in progress. #47/#50 verified artifact receipts from preceding checkpoint remain exact-source evidence, not combined qualification. No local Rust tests, no performance claim.
- Next: read #72 actual target failure or fixture blocker, stage a minimal shared restore contract for snapshot/REST/transfer with failure injection (invalid input, certificate write error, rollback and compatibility persistence), coordinate #69/#71; complete #60/#66 and packaging/update stacks, UCI owner extraction eh3 after integrated base. Keep existing single binary, no new dependencies. No merge, release, deployment, Core/upstream/router changes.


## Checkpoint: независимая проверка двух ARM64 пакетов и граница JSON/UCI — 2026-12-04

- #47 CI [47357803615](https://github.com/Joka-kun/tachyon/actions/runs/47357803615) and #50 CI [47357617354](https://github.com/Joka-kun/tachyon/actions/runs/47357617354): all 4 jobs SUCCESS. Independently downloaded both actual archives and verified GitHub digest, ZIP CRC, SHA256SUMS 6/6, APK vs nested IPK regular payload maps (path/mode/hash/size) 25/25 identical, executable bytes identical with metadata hash, mode 0755, ELF64 AArch64 EXEC, no PT_INTERP. Both executable sizes 5140216 bytes. #47 artifact 15854139068 ZIP sha256 5d29a6bea8e0217166b07813e7f1dd80419318517055bdfe21cf87de73522c35, binary 77e59f7dacffe025262745929b7036c52e0e316d87e4e18450cdddce9aac5c62. #50 artifact 15855287203 ZIP sha256 159405bdc511888bd23f62aa013b84f04a23ec9e944e6912bd79d2ec8a62c736, binary e09e443f057bea0392f5d0b7f7f6d5c36f80a149a833846737502ddfa2e1b9e2. Actual source #47 22a14801cf7836d035084f6a327c310b3546d3f8, tested 93ae6a903bccde941fba9de3df57c5804c608438; #50 4f14ee0caaa5b6b26d175bc0f9e03f1592a7b47d, tested d248544440c466c6518aaf9ec0b9969aa857f437. Both direct child comparisons exactly four PO/POT date headers, checked actual patches; artifact names match source. Raw ARM64 job 145137609986/145137182036 shows exact checkout and cmp APK/IPK/source binary gates, jobs successful. This proves corrected payload identity for these exact Full artifacts, not combined/native router qualification or separate Light ARM64 payload. Beads hl4252bdf-bgp updated; #47/#50 integration review remains before promotion. No deploy.
- #66 exact head 6feeccf200f6a53bf38b45f03d6839d0f60fcbc9 api.rs blob 25b0c410ef8d82a282fabb6f53e07dcb96eb1c54 confirms 27 checked partial/merge calls and 3 intentional replacement calls. Run 47361240018 frontend/packager SUCCESS, Rust fmt/Clippy/unit-test steps SUCCESS, remaining cross-target job in progress. #61 independent run 47358048035 now 4/4 SUCCESS; duplicate shared primitive not to be integrated separately. #60 combined run 47359602326 still in progress at observation.
- Mirror audit #66: api.rs:765–769 sync_committed_store clones current state then releases data guard before mirror publication. ubus_bridge.rs blob 8fae52c7af83f43adfc7d92be3a7e309128ffd1f: 18427–18435 get_snapshot -> transform -> set_snapshot, map lock not held across whole operation; 228–233 overwrites map then persists; 201–219 ignores JSON/UCI write failures and advances legacy mtime after attempted write. 23 map write sites counted, some near async sync/reload calls, full lexical lock-order analysis still required. 6480ff section-cache is derived and computes PreparedSources, writes disk; do not extend store read lock across entire cache sync indiscriminately. Separate stale mirror publication, observable persistence failure, and restore semantics; source-observed risks, not reproduced. Prefer single mirror owner (eh3 after consolidated base) and explicit post-commit reconciliation result; a mirror error after committed native store must not falsely imply rollback. No new code/PR this pass, no redundant changes to active branches. Beads 0fvm updated.
- Next P0: integrate/requalify #47/#50 and exact combined transaction #60→#66; #61 reference only, package identity proof is not deploy approval. P1: deterministic JSON/UCI fault fixtures and ordering/lock audit, then one uci_compat owner; UBUS/direct writers/restore separately. #62/#65 policy/probe contract and #52→#56→#58→#64→#67→#68 updater stack remain separate. No merge, release, install, router/Core/upstream changes, no performance claim.


## Checkpoint 2026-12-04 — переход от REST к checked UBUS Telegram

- #66 exact head 6feeccf200f6a53bf38b45f03d6839d0f60fcbc9 differs from ba3678d only four locale date files; source api.rs blob 25b0c410ef8d82a282fabb6f53e07dcb96eb1c54 confirms 27 checked / 3 explicit replacement dispatch calls. Run 47361240018 frontend/packager and Rust unit tests SUCCESS, cross-target work still in progress at observation; not full qualification. No duplicate REST migration.
- New Draft [#71](https://github.com/Joka-kun/tachyon/pull/71), branch qualification/product-upstream-checked-telegram-cli-20261204 exact base #66 6feeccf2. Found UBUS telegram_set_lang and telegram_start/stop ignored commit errors, synced detached tg_copy and reported success; start/stop changed runtime override before commit. Published be5887e883e31381acbc105a94aa2afc087bbba9, ubus_bridge.rs +108/-45 (includes test), common commit_telegram_cli_edit captures fresh ExpectedStore/candidate, no-op before clone/compile, reports error, success-only current-store mirror/wakeup/override. Existing Full gate and Light behavior preserved, no new dependencies. Isolated test added for no-op/validation failure with unchanged Telegram/store/generation/LKG/Core file. Six static readback observations verified. CI 47362255724 failed rustfmt only (raw job 145142643552), exact hunk fixed in 16fc0378702f75ca32b22930bb53973d9f545b4c (+1/-2), current CI 47362401953 pending. No compiled tests claimed.
- Telegram mirror audit: generic store.rs:9385–9409 serialization emits admin_ids array and omits empty strings; specialized ubus_bridge.rs:236–327 writes 26 string fields incl CSV admin_ids, removes three legacy aliases. Existing roundtrip test :18929ff requires CSV. REST api.rs:1903–1905 still calls both, cannot remove specialized mapper blindly. Design later single compatibility owner with byte/semantic tests, preserve Full/Light passthrough and unknown keys; errors from persist_json_sections currently ignored, not solved by #71. UBUS other writers/restore and runtime override concurrent ordering remain open. Beads eh3 still blocked on combined source/artifact prerequisites.
- #68 shared streaming installer reviewed, 64 KiB buffer instead of full binary read; Core installation still synchronous on runtime, offload only with cancellation-safe owner after #70 native lock. #69 client ticket separate, #70 interprocess updater lock separate; no duplicate implementation. Next: qualify #60→#66→#71, test CLI rejection/ordering and remaining UBUS writers, then compatibility owner, package provenance #47/#50 and updater/installer stack. No merge/release/deploy, router/Core/upstream changes or measured performance improvement.


## Checkpoint: независимая проверка APK/IPK и Full/Light assets — 2026-12-04

- #47 run 47357803615 all 4 jobs SUCCESS, tested 93ae6a903bccde941fba9de3df57c5804c608438, built 22a14801cf7836d035084f6a327c310b3546d3f8. Downloaded actual artifact 15854139068 (8352294 bytes), independently computed ZIP SHA256 5d29a6bea8e0217166b07813e7f1dd80419318517055bdfe21cf87de73522c35 matches API metadata. Python zipfile/tarfile/gzip/hashlib/struct read archive without execution: SHA256SUMS 6/6 PASS, extract usr/bin/tachyon from APK and IPK, byte-identical 5140216 bytes, SHA256 77e59f7dacffe025262745929b7036c52e0e316d87e4e18450cdddce9aac5c62 matches build-info, ELF64 LE machine=183 AArch64. Artifact identity defect independently resolved for this exact candidate, not deployment approval.
- #50 run 47357617354 all 4 SUCCESS, tested d248544440c466c6518aaf9ec0b9969aa857f437, built 4f14ee0caaa5b6b26d175bc0f9e03f1592a7b47d. Artifact 15855287203 (8352142 bytes), actual ZIP SHA256 159405bdc511888bd23f62aa013b84f04a23ec9e944e6912bd79d2ec8a62c736, manifest 6/6, APK/IPK payload byte-identical 5140216 bytes, SHA256 e09e443f057bea0392f5d0b7f7f6d5c36f80a149a833846737502ddfa2e1b9e2 matches build-info, actual ELF64 LE AArch64, no PT_INTERP/PT_DYNAMIC. Both build-info tested/built lineage independently compared via GitHub: one direct child, exactly four PO/POT date-only +2/-2 each; no other file changed. Cargo.lock SHA256 c30fbb37c2733cec026f228b4fd84b169c6cc179119dbf8ac165d73534771e27 recorded in both metadata, not independently recomputed from source.
- #50 UI artifact 15853771258 downloaded; actual ZIP SHA256 768d8438126600846571ab62c2fb566222ecddc3e5dfddc886b1c25c56eddf76 matches API. Full 17 files, Light 14; server.js, parental.js, fonts/TwemojiCountryFlags.woff2 Full-only; main.js and tachyon.js bytes differ between editions. All 17 generated Full files match both downloaded ARM64 APK/IPK exactly. Initial whole-directory comparison found additional launcher.js; traced to explicit --launcher-js default openwrt/launcher.js in packager lines 953,1035,1051. Both package launcher bytes match exact source Git blob 6a6e903f930782b918723a2fa38d2152bc0728c7. No independent downloadable Light ARM64 package inspected. No runtime execution, release reproducibility or performance claim.
- Stack caveat: #50 current head ahead12/behind2 #47, common ancestor b16c6ca86b41e18d3c86a385bef5dc4082a4b68c. Reverse compare shows #47-only workflow status step and dead if false branch; reconcile before joint CI, remove unreachable block in integration without weakening guards, retain #51 idempotence. Independent PASS does not prove combined stack. Beads hl4252bdf-bgp updated with both payload and UI receipts. No new source commit during this evidence stage; no duplicate implementation.
- #66 run 47361240018 frontend/packager SUCCESS, Rust in progress at observation; current head 6feeccf200f6a53bf38b45f03d6839d0f60fcbc9. #60 combined run 47359602326 still in progress. #62 corrected run 47361027116 in_progress. #68 new streamed binary install stacked #67, do not duplicate. Next P0 consolidate #47/#50/#51/#53/#55 with exact tested commit and repeat independent verification, #60→#66 full CI; #52→#56→#58→#64→#67→#68 updater and #59→#63 install safety; UCI ownership/direct writes after consolidated base. No merge, release, deploy, router/Core/upstream changes.


## Актуальный checkpoint — 27/27 checked REST и граница владельца обновлений, 2026-12-04

- Независимая проверка текущего [PR #66](https://github.com/Joka-kun/tachyon/pull/66): parallel heads 0c2c358e328957688eeddf894e6a0c8f5149efad (11 checked), 95a91b79e2dfe9c415a7b8ecdbc12b2c118c2add (18), 2d2175073b51ec10f74392d67fd209ebc23e779c (25), ba3678d73d49e75e431b860e2d6c9154fb226337 (27). Exact source scan at ba3678d: 27 checked dispatch calls, 3 unchecked (PUT/store + wizard/apply same arm at 1141; two restore paths 2624/2643). Base f895202f05c76268261fb9a576fb68f20dc35dc3 combined #60. Thus all previously inventoried partial/merge commit_and_sync calls migrated in candidate source, not all store writers. Guarded migration attempts found every targeted route already migrated by concurrent sessions; no duplicate source commit or overwrite. Exact CI [47361240018](https://github.com/Joka-kun/tachyon/actions/runs/47361240018) in_progress. Previous 47361109423 cancelled on new source. #66 comment 7415392826. No blanket retries, retain feature guards and existing HTTP 400 contract pending client audit.
- Further source audit: direct panel-auth settings writer api.rs:3733–3759 mutates live state under data write guard, releases it and calls state.save().await? before session invalidation. Separate credential/persistence failure and revision audit; do not indiscriminately route authentication changes through Core compilation. Legacy import source store.rs import_from_blocks_impl 5316–8395 reads runtime selector/cache and mutates candidate; observed no direct write calls in inspected body, not exhaustive transitive audit. Restore still has pre-commit compatibility/cert side effects. Propose explicit replacement helper name/contract after CI; full client replacement needs separate revision semantics. Compatibility mirror race/errors, direct writer and UBUS/watchdog/Telegram background paths still open.
- #60 exact source 2051a7a run 47359602326: formatting/Clippy/unit tests SUCCESS, frontend/packager SUCCESS, Rust remaining cross-target audit in progress at observation; no full CI claim. #62 corrected test run 47360082098 failed solely formatting before tests, raw job 145134942894 config_gen.rs:38212; parallel head advanced to 909cd781655c3c110c6918cff9eec371af0a2227, changed catchall predicate, review exact new CI before interpreting test outcome. No production policy fix claimed.
- [#67](https://github.com/Joka-kun/tachyon/pull/67) reviewed at 942be0d2aec07129f7c1a3d986e4621f670f31a2, base #64 409c0de445a98cbf933b7253e6cd3851811e5ff7. Source inventory updater.rs shows install_core_binary_release and install_tachyon_release callsites via run_component_job (4212/4220, guard acquired 4284 and transferred into spawned task), guarded switch_edition (4480, 4534/4555), guarded switch_edition_cli (4591,4602/4618); auto tick uses start_component_action 5702. core_mgr component_action guard 7087 covers direct backup/rollback. This is one in-process owner, not inter-process lock or cancellation-safe spawn_blocking guarantee. Job ID sanitizer limit 80, longest known prefix comp-tachyon-core (17+1+24+1+20+1+16=80 including signed i64 min); test actual entrypoint contention, cancellation and consumers of log/status IDs. Run 47360158411 on 9c28a15ed70c145acc97f149e2eb0ac058a6e77b frontend/packager SUCCESS, Rust in progress; current head differs, verify delta. Review comment 7415393771. No source changes from this review.
- Next: qualify #60→#66, test late publication conflict and direct writer failures; explicit replacement + restore staging; UCI mirror ownership/error propagation eh3 after consolidated base; #62 native policy contracts corrected CI and #65 native probe extraction; #52→#56→#58→#64→#67 and #59→#63 safety stack; #47/#50 package provenance. Do not duplicate #61/#54. No merge/release/deployment or router/Core/upstream changes; no performance measurement. This session reviewed concurrent source changes, CI logs and architecture, no new program-code commit.


## Checkpoint: 27/27 checked REST dispatch calls — 2026-12-04

- #66 latest inspected parent 2d2175073b51ec10f74392d67fd209ebc23e779c contained 25 checked / 5 unchecked dispatch calls. New production commit ba3678d73d49e75e431b860e2d6c9154fb226337, api.rs blob 25b0c410ef8d82a282fabb6f53e07dcb96eb1c54, exact diff +4/-4. Migrate /api/telegram/save and /api/system/import-legacy to same capture_partial_edit and commit_and_sync_checked (existing ? style, success-only reload/mirror/notification preserved). Source audit store.rs import_from_blocks_impl at 5308ff: rebuilds several collections in detached candidate but preserves omitted settings, hence snapshot-dependent edit, not unconditional replacement. Readback verifies 27/30 checked, remaining 3 calls are full-store/wizard shared arm and two restore paths; 27/27 classified partial/merge calls migrated in candidate only. Direct writers and other transaction entry points not covered. CI 47361240018 pending; no local Rust execution. Beads hl4252bdf-0fvm updated.
- #66 prior run 47360286620 failed rustfmt in new test (multiline LKG assert), parallel 0c2c358e328957688eeddf894e6a0c8f5149efad already corrected and widened partial route coverage. #62 run 47360082098 failed solely formatting catchall predicate, concurrent a34c6457985edd8bce55e5c32209443070cd2e33 corrected exact hunk. Attempted same correction received 409, re-read confirmed fix, no duplicate write. No PASS claimed.
- #47 run 47357803615 and #50 47357617354 Rust/frontend/packager SUCCESS, ARM64 in progress at observation; no accepted package bytes yet. #60 combined run 47359602326 frontend/packager SUCCESS, Rust still running. #65 probe ownership and #67 binary operation in-process owner open. #67 guard uses AtomicBool and RAII; it is in-process only and does not prove exclusion across CLI/daemon processes. Separate review necessary, no new lock framework proposed. #51/#48 Ready, #56 source 4/4 PASS.
- Next: qualify exact #60→#66 full/light tests and package, audit direct writers UBUS/Telegram/watchdog and whole-store external revision/restore contracts separately. Keep mirror race/error and UCI ownership eh3 separate; #62 native policy fixture CI, #65 probes, #52→#56→#58→#64→#67 and #59→#63 safety stack, #47/#50 payload qualification. No merge/release/deployment or router/Core/upstream changes, no measured performance win.


## Checkpoint: checked REST — 25/27 partial edit arms, 2026-12-04

- Fresh #66 source at `0c2c358e328957688eeddf894e6a0c8f5149efad` had 11 checked arms; parallel `95a91b79e2dfe9c415a7b8ecdbc12b2c118c2add` already migrated route-domain, sources, balancers, groups (18/27 checked). Skipped duplicate planned changes. Published [2d2175073b51ec10f74392d67fd209ebc23e779c](https://github.com/Joka-kun/tachyon/commit/2d2175073b51ec10f74392d67fd209ebc23e779c) in existing [PR #66](https://github.com/Joka-kun/tachyon/pull/66), api.rs blob `e354ce02ab02a7dcfb0175813c40e492cc274a19`, read-back exact seven hunks +14/-14, one file only. Migrated Full-only servers save/delete, profiles save/delete, schedules save/delete, guest-mode/save to existing capture_partial_edit and commit_and_sync_checked. Feature gates and Light requires_full branches, mutation semantics, existing 400 conflict error envelope and success-only reload retained. No new dependency/automatic retry. Exact source scan: 25 checked / 27 partial or merge dispatch arms (92.6% coverage by arm count, not test or project readiness), 2 remaining partial arms telegram/save and system/import-legacy; 3 intentional full replacements remain unchecked (PUT/store + wizard alias, two restore branches). CI 47361109423 pending at observation; not compiled/tested locally, no PASS claim. Beads hl4252bdf-0fvm updated.
- Remaining audit: api.rs telegram/save captures saved_tg before commit, then separately writes compatibility map and resets bot runtime override/wakeup after success. ubus_bridge.rs:320 sync_telegram_section_to_json independently persists mirror; generic sync_from_store_to_json_and_cache at 18427 already writes map/cache, check overlap and stale postcommit mirror before removing any call. Legacy import store.rs:5155–5194, 5316–8395 reads UCI, subscription/selector cache into candidate; direct I/O scan sees reads, no direct writes in import_from_blocks_impl, but called helper side effects not yet exhausted. Preserve import/marker/fallback semantics; test fixture rather than router access. No conclusion that these paths are safe or fully fixed.
- #60 consolidated CI 47359602326: frontend/packager SUCCESS, Rust fmt/Clippy/unit-test steps SUCCESS, job cross-target still in progress at check. #61 independent run 47358048035 Rust/frontend/packager SUCCESS, ARM64 in progress. #66 preceding 47360286620 fmt FAIL superseded; #62 47360082098 fmt FAIL, later heads exist, do not claim new run PASS. #65 native URL probe ownership, #67 binary operation owner new parallel PRs; no duplicate implementation. #47/#50 package provenance, #52→#56→#58→#64→#67 and #59→#63 safety stack remain gates. Next: check exact #66 CI, finish two remaining partial arms after side-effect audit, qualify Full/Light; then checked UBUS/Telegram/watchdog and compatibility persistence, one transaction owner. No merge/release/deployment or router/Core/upstream changes, no measured performance claim.


## Checkpoint 2026-12-04 — REST migration 25/27 partial edits

- Existing #66, exact base at start 0c2c358e328957688eeddf894e6a0c8f5149efad: 11 checked, 19 unchecked (16 partial + 3 replacement). Published 95a91b79e2dfe9c415a7b8ecdbc12b2c118c2add, only src/api.rs +56/-14, blob 088295da7682887f0b64e1413d190a6e951f6536. Seven more route arms checked: route-domain (+agent alias), sources save/delete, balancers save/delete, groups save/delete. 28/28 structural read-back checks, 18/27 partial calls at that commit. CI 47361036482 superseded by concurrent work; PR comment 7415340778.
- Concurrent descendant 2d2175073b51ec10f74392d67fd209ebc23e779c, api.rs +14/-14, adds servers/profiles/schedules save/delete and guest-mode; verified exact diff and 25 checked/5 unchecked callsites. Remaining partial/merge: Telegram save and import-legacy. Other three unchecked are intentional whole-store replacements (store/wizard and two restore paths). Review Full-only capture error handling (.await? vs HTTP400 response), preserve feature gates; legacy import side effects and Telegram mirror ordering need separate review. Comment 7415359339. Latest run 47361109423 pending; no full qualification. No stale-client payload guarantee or UCI mirror correctness claim.
- #60 combined run 47359602326 unit-test step SUCCESS, frontend/packager SUCCESS, ARMv6/v7 packaging in progress; raw job log retrieval returned BlobNotFound, no exact counts claimed. Next: finish #66 CI, last two partial routes and error contract, then UBUS/Telegram/watchdog writers and UCI ownership (eh3 after consolidated base). #47/#50 package provenance, #52→#56→#58→#64→#67 updater review, #59→#63 installer, #62/#65 policy/probe integration. No duplicate PR, dependency, merge, release, deploy, router/Core/upstream changes or performance measurement.


## Актуальный checkpoint — checked REST и нативные policy contracts, 2026-12-04

- #60 combined run [47359602326](https://github.com/Joka-kun/tachyon/actions/runs/47359602326) on 2051a7a6a29cb392d13941d151ae294b21aca19c: Frontend and Packager SUCCESS; Rust job 145133267420 steps Check formatting, Run Clippy, Run unit tests SUCCESS, remaining audit/cross-target and ARM64 qualification not yet confirmed. Current f895202f05c76268261fb9a576fb68f20dc35dc3 is one direct child changing only four PO/POT files +2/-2 each (compare verified; full workflow still pending at observation). #61 independent run still pending; one shared implementation in #60.
- #66 latest head 4f8abcf2c3726f7927a66399f2e2588d2d9254ff, base f895202f05c76268261fb9a576fb68f20dc35dc3, combined #60. Prior raw job 145132985390 (run 47359521696) failed formatting in api.rs:5093 and core_mgr.rs:6050; verified both corrected by parallel 2f721d32b14966d3a9f431caab502296a636bf4b. Parallel 4d2989fa367422fafcf7cab304672d1f2500ce38 migrated reorder/toggle and condition save/delete; guarded attempt did not overwrite concurrent work. Exact source scan corrects earlier estimate: 7 checked + 23 unchecked dispatch calls = 30 total; 3 whole-store replacement calls (PUT/store/wizard and two restore paths), hence **7/27 partial/merge calls migrated, 20 remaining**. Checked: settings/config-set, sections save/delete/reorder/toggle, conditions save/delete. Remaining partial: route-domain, sources, balancers, groups, servers, profiles, schedules, guest/Telegram, legacy import, device meta/assignment, UI preferences, quota. Preserve current HTTP 400 contract pending client audit; no blind retry of non-idempotent operations. #66 run [47360286620](https://github.com/Joka-kun/tachyon/actions/runs/47360286620) in_progress. Review comment 7415251588. Do not duplicate source edits or restart active CI needlessly.
- #62 native policy fixture original run 47358532223 Rust job 145129459734 raw log: 777 PASS / 2 FAIL. test_service_group_membership_isolated_from_global_source got [] vs ["NodeA"], because include_prefixes matches source id/name/node_prefix or delimited prefixes ([X], X space, X_), not bare tag (config_gen.rs:21532–21557). Parallel corrected fixture at d044e4b72c914c329783c3ed84288e04c7965022 uses include_regex ^NodeA$ and ^NoMatch$; existing regex compilation 21685–21725. Ads test block_idx < catchall_idx failed, original predicate matched any rule using FixtureNode; revised fixture isolates unconditional catchall via object keys outbound/action. Native compiler already moves enabled block/bypass sections before first proxy match_all (16519–16544), emits unconditional route at 17396–17407. Source evidence supports reusing native ordering; no redundant ad-block daemon or route layer. Corrected CI [47360082098](https://github.com/Joka-kun/tachyon/actions/runs/47360082098) in_progress, no PASS claim. Priority pool widening test actually passed: Google strict opt-in admission needs final emitted leaf-set validation, explicit empty-result and fallback policy, not only prefilter. PR review comment 7415250789. No runtime filter change.
- Next: qualify combined #60 and #66 before wider REST migration; protect route-domain and remaining 20 partial/merge calls in staged groups, separate full replacement and restore side effects; #62 corrected test evidence then native Google/Yandex policy integration, #65 native probes in CoreManager review; #47/#50 build provenance, #52→#56→#58→#64 and #59→#63 safety qualification. No merge/release/deploy, no Core/upstream/router changes. No new source commit in this session because concurrent changes already covered proposed edits; review and documentation only. No performance measurements.


## Checkpoint: REST conflict contract и диагностика native policy tests — 2026-12-04

- #66 checked REST reviewed exact 4d2989fa367422fafcf7cab304672d1f2500ce38, stacked on #60: settings/save + agent/config/set alias, sections save/delete/reorder/toggle, conditions save/delete; one capture_partial_edit/commit_and_sync_checked reuses ExpectedStore, preserves source=save and HTTP400/error envelope, no blind retry. Whole-store restore/import and other partial routes unchanged. Compatibility mirror race/error separate. Test-only follow-up 4f8abcf2c3726f7927a66399f2e2588d2d9254ff, src/api.rs blob af81a3598579fc309e5b419af0a0bda77a75945b, +7/-2 exact diff: strict initial/final disk reads (old .ok() could accept two failures), assert LKG absent before and after stale conflict. No production code change; CI 47360286620 pending, no local Rust execution. Beads hl4252bdf-0fvm updated.
- #62 source run 47358532223 Rust job 145129459734: 777 PASS / 2 FAIL; priority widening characterization PASS, group isolation expected NodeA got [], ads block before catchall assertion failed. Source review at 56cee102368d3ed42b63ae8b78e817b1a4929e8a: prefix_matches_tag matches source id/name/node_prefix or delimited prefixes, not exact bare NodeA; route compiler reorders bypass/block before first catchall at 16521–16544 and emits bare catchall at 17401ff, original test picked first any FixtureNode outbound (may be diagnostic route). Concurrent d044e4b72c914c329783c3ed84288e04c7965022 corrects fixture to anchored regex ^NodeA$ and ^NoMatch$, requires actual unconditional catchall (outbound/action only), includes rules on failure. Verified exact diff, did not duplicate or mask failure. Run 47360082098 in_progress at observation, no PASS or production routing defect/fix claim; actual Yandex policy still not imported. Continue strict opt-in group leaf membership qualification, not global semantic change.
- #60 consolidated code run 47359602326 on 2051a7a6a29cb392d13941d151ae294b21aca19c frontend/packager SUCCESS, Rust in progress at observation; head f895202f05c76268261fb9a576fb68f20dc35dc3. #61 remains independent reference, do not integrate duplicate primitive. #65 new native URL probe refactor, #64 verified rollback, #63 TLS stacked on #59; avoid duplication. #47/#50 current runs 47357803615/47357617354 frontend/packager PASS, Rust in progress. #51 and #48 Ready, #56 source 4/4 PASS; no combined or artifact identity claim.
- Next: qualify #60→#66 and validate direct-writer/late publication, then migrate remaining partial edit routes with explicit replacement distinction. #62 baseline CI before native filter migration, coordinate #65 probe ownership. P0 #47/#50 provenance, #53/#55 output/epoch, #52→#56→#58→#64 and #59→#63 safety qualification. UCI owner extraction remains blocked; no merge/release/deployment or router/Core/upstream changes, no measured performance win.


## Checkpoint 2026-12-04 — расширение checked REST без второго механизма

- #60 consolidated code source 2051a7a6a29cb392d13941d151ae294b21aca19c; CI 47359602326 frontend/packager PASS, Rust unit tests running at observation. #61 run 47358048035 ARMv6/v7 packaging still running. No promotion or duplicate shared primitive. #47 run 47357803615 frontend/packager PASS, Rust cross-package step running.
- Existing stacked #66 reviewed on 64f6d805c0a6900900ffd01c14ebfc2905e4b2ad, already protects settings/save (+agent alias), sections/save, sections/delete. Initial write withheld on concurrent head advance 2f721d32b14966d3a9f431caab502296a636bf4b (includes consolidated #60 source and API test changes); re-fetched and preserved all. Published 4d2989fa367422fafcf7cab304672d1f2500ce38, api.rs blob e9f40cdfbf9d3015253441f142398c0538070c52, only api.rs +32/-8. Four further route arms: sections/reorder, agent/v1/section/toggle, conditions/save, conditions/delete. Same capture_partial_edit and commit_and_sync_checked, HTTP 400/error envelope retained, reload only on success, no auto retry. Read-back four routes × four structural checks PASS; not executable Rust tests. New run 47360166459 pending, comment 7415219691. Total seven checked route arms (settings alias included in one arm); other partial edits still unchecked. Full store/restore and select-node unchanged.
- Next: qualify exact #60/#66, endpoint contract tests and deterministic publication conflict, continue remaining REST partial calls then UBUS/Telegram/watchdog in small batches. Keep compatibility mirror/restore faults separate and eh3 blocked until combined base. #65 native probe extraction separate from checked edits; review overlaps core_mgr/UBUS, no duplicate Google probe engine. #52→#56→#58→#64 and #59→#63 safety stack; #47/#50 package provenance. No new dependency/PR, no merge/release/deploy or Core/upstream/router changes. No performance measurement.


## Checkpoint: единая checked transaction staging — 2026-12-04

- Подготовлена отдельная [staging/checked-transaction-consolidation-20261204](https://github.com/Joka-kun/tachyon/tree/staging/checked-transaction-consolidation-20261204) на точной базе #60 `c29a27167e8f893325ae576043d93b2fe2bcf8bd`. Не менять активные PR #60/#61 и не дублировать общий primitive. Перенос Smart Detect из #61 `4047cf12bf31a0d47c8743aa43d95ac1c29ffc0a`: commit `fc8235cc485bd240dc80b15cd13a10654eae41c3`, exact blob `8079c1134739b2da81c3f8a05c747a29b4cc0a29`. Consolidated regression commit `b575058c115810ad731c58472d35fdc99f7ee355`, transaction.rs blob `cbd45399e02aef31c31499c2a0b48e427b072135`. Read-back: one ExpectedStore, unconditional capture (Light subscription), one checked subscription call and two checked Smart Detect calls. Production transaction.rs byte-identical to base before test module, no second implementation. Four distinct tests incl single two-candidate stale fixture with checked A+B, new capture/reapply retry, nested unversioned change and no-publication/ABA. No runtime retry added. No new dependencies.
- #60 run 47359210948 raw job 145131960578: only rustfmt difference core_mgr.rs:6050 (wrap expected.ensure_current); frontend/packager PASS, ARM64 skipped. Parallel #60 head `2051a7a6a29cb392d13941d151ae294b21aca19c` already fixed; verified exact one-line formatting difference and mirrored in staging commit `8187e1beba892f810014ef9b02cca28496b3d84e`, core_mgr blob `517c653117724618b353d2e917a18de8a0126a38` equals live #60 blob. New run 47359602326 in progress. #61 source run 47358048035 frontend/packager PASS, Rust in progress. Staging branch intentionally no active CI trigger/no new PR yet; no tests claimed executed. Reconcile onto final #60 before combined Full/Light CI; select one shared transaction implementation, supersede redundant #61 only after qualifying replacement and coordination.
- Rechecked actual Actions jobs #51 47353517308 and #56 47354939688: all 4 SUCCESS; old package payload provenance still gated by #47/#50. Parallel #62 Google/Yandex native policy fixtures, #63 TLS verification and #64 rollback are separate tracks; avoid duplicate implementation. #57 diagnostic remains RED/unmerged. Beads hl4252bdf-0fvm updated with staging receipt. Next: finish #60/#61, run combined staging CI, then staged REST partial-edit migrations (not full import/restore), post-compile conflict and mirror fault tests. Preserve no-new-dependencies single binary, Core/upstream/router unchanged, no merge/release/deployment. No performance benchmark.


## Актуальный checkpoint — консолидация checked transaction #60/#61, 2026-12-04

- Реализован объединённый кандидат в существующем [PR #60](https://github.com/Joka-kun/tachyon/pull/60), commit [2051a7a6a29cb392d13941d151ae294b21aca19c](https://github.com/Joka-kun/tachyon/commit/2051a7a6a29cb392d13941d151ae294b21aca19c), parent 94b26b17728123585d1dce94c75e6f2b21d05624 (verified date-only locale child of c29a271). Lease guarded, no force push; initial stale head rejected and read again. Changed three paths: core_mgr.rs +1/-2, smart_detect.rs +30/-4, transaction.rs +115/-32. Exact smart_detect.rs blob 8079c1134739b2da81c3f8a05c747a29b4cc0a29 from #61 head 4047cf12bf31a0d47c8743aa43d95ac1c29ffc0a; transaction blob 16d1e8061ca64d2653d748b4def1aa6c4fb258c6; core_mgr blob 517c653117724618b353d2e917a18de8a0126a38. Read-back confirms one ExpectedStore, one checked commit, unconditional capture (necessary for Light subscriptions). Existing commit lock, generation + compact bytes, compile and prepublication validation remain. No new dependency or service.
- Consolidated tests: nested-map unversioned change, direct writer/no LKG/history publication and ABA, single stale candidate fixture (both A/B checked, stale B rejected, fresh retry of independent edit preserves A+B in live and persisted state). Removed overlapping simpler unversioned test; no diagnostic RED trigger from #57. Existing unchecked callers remain; no universal fix or benchmark claim. New exact CI [47359602326](https://github.com/Joka-kun/tachyon/actions/runs/47359602326) in_progress. Local Rust tests not run. Previous #60 CI 47358607633 Clippy failed needless borrow (fixed 626d3b1); run 47359210948 failed rustfmt core_mgr.rs:6050 (raw job 145131960578 requests one line); corrected exactly in combined commit. No CI gate weakened.
- #61 remains open for independent evidence, do not integrate a second copy of shared primitive. #60/#61 comments 7415148488/7415149353; Beads hl4252bdf-0fvm updated. #61 run 47358048035 frontend/packager SUCCESS, Rust still running at observation. #56 prior 4/4 SUCCESS on 80c04acf, Full 782 and Light 615; current 564da599 date-only child verified previous checkpoint. #58 run 47358556263 frontend/packager SUCCESS, Rust in progress. #64 verified auto rollback candidate stacked on #58, run 47358987943 in_progress at observation. #63 verified TLS download stacked on #59; #62 native policy contracts tests for Google/Yandex, no production code. #51 and #48 Ready from parallel work, do not promote automatically.
- Next: finish combined #60 CI and exact tests; preserve #57 evidence, test mutation between compile and final publication, then migrate REST partial edits (26 calls) separately from 3 whole-store replacement calls; no blind retries. Compatibility mirror/restore side effects and UCI ownership eh3 remain separate; #52→#56→#58→#64 and #59→#63 qualification. #47/#50 package provenance, #53/#55 output/epoch, #62 native policy contract characterization before integrating custom filters. No duplicate merge, release, deploy, Core/upstream/router changes. No independent ARM64 payload verification or performance measurement.


## Checkpoint 2026-12-04 — checked transaction CI и границы нативной фильтрации

- #60 run 47358607633 stopped at Clippy (job 145129724337): needless_borrows_for_generic_args at transaction.rs:1145. Concurrent 626d3b1de95bc31877b4a0aaee743a039a362117 already fixed borrow; verified source. Run 47358944767 cancelled after newer c29a27167e8f893325ae576043d93b2bcf8bd (+2/-1 core_mgr.rs only). Latest exact run 47359210948 in progress. Do not restart needlessly. #61 run 47358048035 formatting, Full/Light Clippy/unit tests, service prerequisites, Pure-Rust/MIPS32/musl SUCCESS; ARMv6/v7 running, ARM64 not yet qualified. Retain one ExpectedStore implementation; #60/#61 combined CI needed.
- #54 verified closed unmerged; retain single #56 candidate, previous full CI 4/4 PASS (package provenance separate). #62 native policy characterization reviewed at 56cee102368d3ed42b63ae8b78e817b1a4929e8a. Source reveals legacy empty-filter fallbacks and priority-pool widening; strict Google filter must be opt-in and verify final emitted allowed leaf nodes, nested groups, explicit direct/fallback; Yandex Ads uses native block section/ruleset. PR #62 review comment 7415083001. See engineering notes for exact lines. No change to live policy or Core.
- P0: finish current #60/#61 CI and consolidate shared code, preserve tests, add deterministic final-publication conflict/fresh retry; qualify #47/#50 build chain. P1: API/UBUS checked edits, UCI owner after combined base; #52→#56→#58→#64 review; #59/#63 installer integrity/TLS; #62 policy characterization and explicit native admission contract. No production source edits this pass, no merge/release/deployment or router/upstream/Core changes. Home Lab admission HOLD per prior checkpoint; no performance measurement.


## Checkpoint: Clippy #60 и нативные policy seams — 2026-12-04

- #60 run 47358607633 job 145129724337: actual log cargo fmt PASS, Clippy FAIL only needless_borrows_for_generic_args at transaction.rs:1145 in test_expected_store_detects_unversioned_mutation; tests not reached. Exact one-line fix 626d3b1de95bc31877b4a0aaee743a039a362117, blob df281f6c3762ad232aaef8156be34dba7ef066cc, GitHub commit diff +1/-1 only transaction.rs, no lint suppression or production change. New run 47358944767 in_progress. Beads hl4252bdf-0fvm updated. #61 sibling run 47358048035 frontend/packager PASS, Rust in progress; reuse single ExpectedStore from #60, preserve additional #61 tests, do not integrate duplicate primitive.
- #62 native Google Filter/Yandex Ads characterization reviewed at head 56cee102368d3ed42b63ae8b78e817b1a4929e8a, config_gen.rs blob 55e471b31f9197dfaf5606967d03107d46cde802. Existing tests isolate OutboundGroup membership, characterize unrelated priority pool widening, and native rule_set/block before catchall and disabled section (synthetic only). Actual source lines 21888–21986: resolve_pool_tags intersects pool with candidate_set, but if no match falls back to filtered/full pool; direct and nested balancer tags also bypass intersection. At 23430ff explicit fallback_section appended. This is native behavior, not a bug in ordinary mode; strict opt-in admission requires leaf membership across priority/nested selector/fallback, explicit empty/unknown policy, no global behavior change. Preserve raw cached nodes and other groups. Native Yandex ads rule_set/block in Full/Light; actual router list/allow exceptions not exported, no invented rules; no new daemon or scheduler. #62 run 47358532223 frontend/packager PASS, Rust in progress; no test result claimed yet. Existing tasks hl4252bdf-fqh/w4q/tkmf track work.
- #56 source run 47354939688 4/4 SUCCESS including ARM64 (code 80c04acf, head generated locale child 564da599); #54 no longer open in current PR listing. #51 Ready, exact 4/4 SUCCESS; #48 prior 4/4 SUCCESS. #47 run 47357803615 and #50 47357617354 frontend/packager PASS, Rust in progress. #63 installer TLS, #59 SHA256 and #58 required backup open; no duplicate PR. Prior CI artifacts still require payload/lineage evidence from #47.
- Next: qualify #60 and #61, consolidate single checked transaction primitive before other callsites; verify #62 baseline tests and then design opt-in admission and native block policy without broad changes. P0 #47/#50 artifact qualification, #51/#53/#55 build review; #52→#56→#58 and #59→#63 safety qualification. UCI extraction remains blocked. No merge, release, deployment, Core/upstream/router/config writes. No performance measurements.


## Актуальный checkpoint — квалификация durable writer и единый checked transaction, 2026-12-04

- **#56 validated source:** run [47354939688](https://github.com/Joka-kun/tachyon/actions/runs/47354939688) on 80c04acf218ce0eb02139bdb924c388417a200f3 completed SUCCESS. Raw Rust job 145116982282 confirms Full 782/782 and Light 615/615, including test_durable_writer_callback_failure_never_publishes_partial_file, test_binary_backup_and_rollback_streaming and test_stream_copy_rejects_changed_source_without_replacing_destination in both editions. Current #56 head 564da599c87c96dcc2870be4d8e2bf481f173c47 differs by one direct child, exactly two date header lines in each of four PO/POT files; inspected actual patches. ARM64 artifact 15851709330, 8352607 bytes, SHA256 7849210abea671721849bbbfdfc402e23d903d68ada268df3fc9bbd95cf3276a (archive digest from metadata, not independently verified payload bytes). #54 remains duplicate; choose #56, no combined/promotion claim.
- **#58 correction:** run 47357597291 Rust failed Check formatting, raw job [145126176764](https://github.com/Joka-kun/tachyon/actions/runs/47357597291/job/145126176764) shows sole rustfmt difference updater.rs:3955; frontend/packager SUCCESS, ARM64 skipped. Published exact formatting fix [606284d2a40934607f328aff212591538573b4f7](https://github.com/Joka-kun/tachyon/commit/606284d2a40934607f328aff212591538573b4f7) on 7543bf2c, verified one hunk (+1/-2), no behavior change. New CI 47358556263 in_progress. Beads hl4252bdf-cehc updated. Helper test not yet proven, end-to-end backup failure/stop/rollback remains required.
- **#60/#61 overlap:** live #60 b7d77934463fce9e96c5e718cbc136340c35be63 run 47358202126 in progress; #61 4047cf12bf31a0d47c8743aa43d95ac1c29ffc0a run 47358048035 in progress on b48d6053 source. Reviewed both diffs: same shared ExpectedStore generation + compact bytes and double prepublication checks. #61 adds cfg(any(feature="smart-detect", test)) to capture; cannot retain this in combined code, because subscription path uses capture in Light. Recommendation: after CI use #60 base, transplant Smart Detect migration from #61 plus unique nested-map/direct-writer/no LKG/history tests, retain one stale fixture with checked A+B and fresh retry, no duplicate primitive. Comments #60 7415010795 / #61 7415011617 and Beads hl4252bdf-0fvm updated. No source edits to running transaction branches.
- **REST classification on #39 0c3c692:** api.rs 29 dispatch calls to commit_and_sync (757–766 helper clones committed data then mirrors). 26 partial/merge calls include route-domain, settings, section/condition/source/balancer/group/server/profile/schedule edits, guest/telegram, legacy import, device meta/assignment, ui prefs and quota. PUT /api/store + POST /api/wizard/apply at 1075–1109 accept whole payload (same handler), /api/restore at 2505–2533 has two replacement branches. Do not blanket migrate these 3 calls: external client stale full payload requires explicit revision contract separately. Restore currently ignores pre-restore snapshot error, sets compatibility snapshot and restores certs before transaction validation; potential side effects on rejected restore, source-observed only; require fault-injection before changing behavior. Non-idempotent toggle/reorder/quota cannot blindly retry. Proposed explicit checked edit vs full replacement, typed conflict mapped to HTTP 409 with existing response envelope after client compatibility audit. No implementation of REST changes yet.
- **Next:** finish #58 CI and #60/#61 combined source qualification; test fresh retry and direct-writer conflicts, memory cost on low-resource devices, then migrate REST partial calls before UCI/Telegram/watchdog. #47/#50 package provenance, #59 mandatory checksum still pending; #51 prior 4/4 PASS. Keep #57 expected diagnostic RED unmerged, #52→#56→#58 order, #39/#44/#45/#48 coordinated. No merge, release, deploy, Core/upstream/router changes. No benchmark or independent ARM64 payload verification performed.


## Checkpoint 2026-12-04 — единый checked transaction и CI #60

- Independent raw log #57 run 47357465368 job 145125708921 rechecked: accepted=true, live_label="baseline label", live_quic="all", persisted_label="baseline label", persisted_quic="all", core_unchanged=false; 780 PASS/1 intended FAIL. Lost update confirmed in live and persisted state; Core config bytes changed in isolated fixture, not actual router.
- #60 run 47358202126 Rust job 145128468057 stopped at cargo fmt --all --check: only reported formatting diff transaction.rs:1147, chained expect("unchanged"). Frontend/packager SUCCESS. Current branch had advanced to 166ab3f65ed65971c2ef81aa2bb86c654b6f78da via four locale changes. Fixed exact rustfmt hunk in existing #60, commit 7f02a4a7987b908f9944d5675423476a969d065d, blob af5fad4107fd0ed39fb515afae030c81721fdba7, compare +3/-1 only transaction.rs; no logic change. Replacement CI 47358607633 in_progress. No local Rust toolchain, no full PASS claim.
- Compared exact transaction.rs #60 b7d77934463fce9e96c5e718cbc136340c35be63 and #61 4047cf12bf31a0d47c8743aa43d95ac1c29ffc0a: common ExpectedStore, generation+serialized bytes, precompile and final publication guards; #61 capture cfg(smart-detect/test), #60 needed unconditionally for subscriptions incl Light. Canonical combined plan: one primitive with #60 availability, preserve non-overlapping tests from #61, port only Smart Detect callsites; no double implementation. PR #61 review comment 7414997782. #61 run 47358048035 frontend/packager SUCCESS, Rust in progress at observation. Both still opt-in; unchecked API/UBUS and other writers remain. Need deterministic mutation after precheck/before final publication, conflict side-effect checks and post-commit mirror race tests. Do not retry stale candidate.
- #56 run 47354939688 all four jobs SUCCESS, code-bearing 80c04acf218ce0eb02139bdb924c388417a200f3; compare to current 564da599c87c96dcc2870be4d8e2bf481f173c47 shows only four locale files (+2/-2 each), no Rust change. Older packaging workflow still provisional: no accepted payload identity claim. Prefer #56 over overlapping #54 after parent #52 qualification. #58 required backup and #59 mandatory checksum reviewed diff; existing backup condition is_file can conflate inaccessible/absent path, and checksum contract excludes old releases without manifest; retain as review gates, no duplicate PR or runtime changes.
- P0: complete #60/#61 combined checked edit qualification, #47/#50 package provenance, #51/#53/#55 build review; P1 checked API/UBUS migration and UCI compatibility ownership after combined base, #52→#56→#58 and #59 safety review. No merge, release, deploy, router/Core/upstream mutation or measured performance improvement. Home Lab admission HOLD per prior checkpoint.


## Checkpoint: подтверждённая потеря конфигурации и checked Smart Detect — 2026-12-04

- Diagnostic #57 run 47354593425 raw job 145115643418 verified: 780 PASS, 1 FAIL at target assertion (actual baseline label, expected first committed edit). Follow-up exact head `a2e9131a6e6863451b2bc1729ec40a59591e73ec`, run 47357465368 raw job 145125708921: `STALE_CANDIDATE_EVIDENCE accepted=true live_label="baseline label" live_quic="all" persisted_label="baseline label" persisted_quic="all" core_unchanged=false`. Confirms lost edit in memory AND persisted store, second candidate accepted; Core bytes changed. Frontend drift failure independent; ARM64 skipped. Diagnostic Draft must not merge.
- Reuse historical fork `5f8069f9b1e617e18cbf4624d8c58b5abb0ec8ac` (ExpectedStore, compact exact serialized bytes + generation; existing asj history, not new framework). New Draft [PR #61](https://github.com/Joka-kun/tachyon/pull/61), base #39 `0c3c692ccdfecd57941c09895a49e2955e0d82de`, branch `qualification/product-upstream-checked-smart-detect-20261204`. Commits `29117dececed43214004a51774774ee528fee21e` transaction and `b48d60536fd3ed0ac9f1f4b1b92389288e7e4aee` Smart Detect. Read-back PR diff exactly two files +279/-4; tx blob d3cab73b1a5dad3315cfa48cb61c63f1b81c7131, smart_detect blob 8079c1134739b2da81c3f8a05c747a29b4cc0a29. No new dependency. Push CI 47358048035 in_progress at observation, no test PASS claim.
- Opt-in checked commit before compile and again under data write lock before LKG/persistence; retain compiled config reuse, history/rollback, unchecked full replacement paths. Smart Detect add batch and remove/exclude capture same-lock expectation and candidate, reject conflict, do not call mirror or reload on rejected commit. Existing API/UBUS/subscription writers still unchecked; no full fix claim. Three tests: two independent stale snapshots with persisted/Core preservation, nested map unversioned changes, direct-writer/ABA rejection. Full/Light CI required. Compact JSON bytes incur O(store size) memory/CPU; HashMap iteration order may conservatively reject equivalent state; no performance measurement. Existing post-commit mirror ordering/race and JSON/UCI errors remain separate.
- P0: check exact #61 CI (format/compile/tests; both editions) and review source diff. Preserve #57 diagnostic evidence. Then port opt-in to subscription and partial API/UBUS paths only after classification/coordination asj/eh3; do not blindly add guard to imports/rollback. Test deterministic interleaving between precheck and publication, mirror failure injection and retry/reconciliation semantics. Continue package/locale CI tracks, #52→single #56, #58 updater required backup, combined #39/#44/#45/#48 qualification; #54/#56 overlap, no duplicate merge. No production/router/Core/upstream changes, no merge/release/deployment.


## Checkpoint: persisted lost update и проверка ExpectedStore — 2026-12-04

- #57 diagnostic a2e9131a6e6863451b2bc1729ec40a59591e73ec, run 47357465368, Rust job 145125708921: actual log STALE_CANDIDATE_EVIDENCE accepted=true live_label="baseline label" live_quic="all" persisted_label="baseline label" persisted_quic="all" core_unchanged=false; 780 PASS / 1 expected FAIL. Confirms lost first edit both live and persisted and changed Core config in isolated fixture, not router. Keep diagnostic branch unmerged.
- #60 checked subscription candidate reviewed on c9d9faf74c6724bee8e1e9f10f96b702318111a7. Existing commit_lock + ExpectedStore generation and serialized bytes checked before compilation and under data write lock before publication; only subscription path migrated; unchecked paths remain. Source inspection RouterStoreData (store.rs:3914–3959) shows device_registry HashMap and conditional Full/Light fields; serde(skip) seen at 11235/11242 belongs to live state, not RouterStoreData itself. Exact serialized order may reject equivalent maps, conservative conflict; do not claim exhaustive writer/serde coverage. Snapshot serialization cost not measured. No new dependency.
- #60 test-only follow-up b7d77934463fce9e96c5e718cbc136340c35be63 on live branch after generated locale child f71b05f8df1fa8ae769bdd6f654b44a89512dbfe. Only transaction.rs blob 7da64e9c40205fa36feba86a099faedccb8b5c73; test_expected_store_detects_unversioned_mutation checks unchanged state, changed field without generation bump, restored bytes, and generation-only conflict. Readback verified; CI 47358202126 pending; no local Rust execution, no PASS claim. This new push may supersede old run 47357858220. Beads hl4252bdf-0fvm updated.
- #51 run 47353517308 all 4 jobs SUCCESS including ARM64; exact head 858a5979f745cf042b7e3ce555d1a9dc2c799b2d, no generated-only commit, earlier logs confirm 3/3 Node tests. #48 run 47352624272 4/4 SUCCESS on earlier source; #56 run 47354939688 Rust/frontend/packager SUCCESS, ARM64 still running at observation. Older workflow evidence not substitute for #47 package payload validation. #58/#59 open; do not duplicate.
- Next: qualify #60 and test fresh retry/intentional replacement and actual subscription race; then migrate partial edit callsites with explicit scope. Keep UCI mirror failure separate, eh3 blocked by consolidated base. P0 #47/#50 package identity + #53/#55 output/epoch, #58/#59 safety review; no merge/release/deployment or router/Core/upstream changes. No RAM/CPU measurement.


## Актуальный checkpoint — подтверждённый lost update и восстановление checked transaction, 2026-12-04

- **Дефект воспроизведён:** diagnostic #57 exact source 4f0c5935509ae970f3527ff5ca1d6ed3f951ff4f, run [47354593425](https://github.com/Joka-kun/tachyon/actions/runs/47354593425/job/145115643418): Rust 780 passed / 1 failed, test_stale_candidate_cannot_silently_erase_committed_edit, transaction.rs:1159, actual "baseline label", expected "first committed edit". Read raw job log. This proves live lost update, not persisted/Core assertions (first assertion aborted); parallel #57 a2e9131a6e6863451b2bc1729ec40a59591e73ec logs all observations before RED. Separate frontend drift failure does not invalidate Rust evidence. Diagnostic #57 must not merge.
- **Реализация кандидата:** inspected historical fork commits b8db321d58475ff37f1ac59a05a66981123aa1ce and 5f8069f9b1e617e18cbf4624d8c58b5abb0ec8ac; reuse native commit lock, generation and compact serialized snapshot rather than another transaction manager. New Draft [#60](https://github.com/Joka-kun/tachyon/pull/60) on #39 exact base 0c3c692ccdfecd57941c09895a49e2955e0d82de, source [c9d9faf74c6724bee8e1e9f10f96b702318111a7](https://github.com/Joka-kun/tachyon/commit/c9d9faf74c6724bee8e1e9f10f96b702318111a7), verified GitHub diff: transaction.rs +138/-0, core_mgr.rs +33/-15. ExpectedStore captured under read lock with clone, checks generation + exact serde bytes before compile under existing commit lock and before publication under data write lock. Different serialized order conservatively rejected; skipped serialization fields are not covered. Subscription refresh uses checked path, moves boxed candidate instead of another full clone, retains fetch-context checks and reload error handling, syncs from committed data; memory-only branch checks snapshot and bumps generation under write guard. Attempt accounting after accepted changes. Existing unchecked entry points retained for compatibility; no global lost-update fix claimed. Test adapted from #57 asserts explicit rejection, first edit preserved in live/persisted store, Core config unchanged. No new dependency, no runtime process. Local Rust toolchain absent; exact CI [47357858220](https://github.com/Joka-kun/tachyon/actions/runs/47357858220) in_progress, no PASS yet. Historical fixes are source references, not proof this port is qualified.
- **Migration inventory on #39:** api.rs commit_and_sync at 757–761 + many dispatch callers (partial edits; classify import/replace separately); rollback_config_history_boxed at 4934 intentional replacement; direct credential writer 3595. ubus_bridge.rs import 12205, UCI rollback 15503, watchdog 15664, UCI merge 15977, CLI commit paths 14396/14518/14542/14902, direct writes 4067/4114/7257/12504. core_mgr.rs refresh 6015/6043/6063 now candidate #60; selectors 3707/3855/6189, WARP 6730, rate limit 6753, component actions 7272/7287/7377, rollback 3477. smart_detect.rs 825/1159 partial edits. store reload 12131/12146 and save_locked 12164/12168; main.rs 444. This is source scan, not exhaustive; Telegram path not yet inspected. Need audit all writers and fields skipped by serde, check lock ordering / memory footprint, consider conflict UX/retry. Do not treat all intentional replacements as partial edits. Migrate Smart Detect and API/UBUS only after checked primitive qualification; fault injection for compatibility JSON/UCI separate.
- **Other gates:** #52 run 47353153447 4/4 SUCCESS on code source 5b8170e0a74e4d71ea1d5bfdd2478d9b3bff7a11; verify head delta and #47 package receipts before promotion. #56 run 47354939688 on 80c04acf: Rust/frontend/packager SUCCESS, ARM64 in_progress at observation, newer head 564da599c87c96dcc2870be4d8e2bf481f173c47 requires diff review. #58 updater backup failure, #59 mandatory package SHA256 now open; no duplication. #47/#50/#45 recent failed runs returned empty jobs; investigate workflow-level errors separately, do not claim root cause from missing jobs. Keep #54/#56 single implementation only.
- **Next:** P0 qualify #60 and prove rejection + unversioned writer coverage, then migrate partial edit callsites on consolidated source; P0 package identity #47/#50, #59 checksum/install and #58 backup failure review; combined full/light CI and artifact inspection before any promotion. UCI ownership eh3 remains blocked by combined base. Beads hl4252bdf-0fvm/asj track transaction work. No merge, release, deploy, Core/upstream/router changes. No performance measurements; extra serialized snapshot has memory/CPU cost to measure on low-resource targets.


## Checkpoint 2026-12-04 — lost-update воспроизведён, границы исправления

- PR #57 diagnostic exact source 4f0c5935509ae970f3527ff5ca1d6ed3f951ff4f, run 47354593425, Rust job 145115643418 log: 780 PASS / 1 FAIL, target test test_stale_candidate_cannot_silently_erase_committed_edit, src/transaction.rs:1159, actual "baseline label", expected "first committed edit". Confirmed in-memory lost update; persisted and Core assertions after first panic not reached. Frontend log job 145115643693: 1711/1711 tests and both builds PASS, final guard FAIL due render.ts formatting, separate issue. Packager PASS, ARM64 skipped. Diagnostic RED remains valid and must not merge.
- Concurrent #57 head a2e9131a6e6863451b2bc1729ec40a59591e73ec added 11 lines reporting accepted, live/persisted fields and core_unchanged before assertion; inspected exact source. Run 47357465368 queued. Do not duplicate or mask RED. PR comment 7414851442 records source audit and proposed fix.
- Source audit on exact 4f0c593: transaction.rs:799 acquires commit lock after candidate built; :824–830 swaps entire store under data write lock. Smart Detect :817/:825 and :1159, CoreManager :5917/:6015, API :757–763 have detached candidates. API /api/restore :2505–2533 explicitly imports/replaces store; snapshot/reset paths require separate semantics. Textual scan of 9 source files (not complete call graph): api.rs 31 commit_and_sync occurrences including definition; core_mgr.rs 8 transaction-call occurrences, 3 data.write and 2 save calls; smart_detect.rs 2 commits; ubus_bridge.rs 8 transaction calls, 4 data.write and 4 save; snapshots.rs 4 commits. Counts may include non-production code preceding test modules, not a proof of all writers. Store generation at store.rs:11768–11772, save_locked :12164–12172 bumps on persisted bytes; core_mgr.rs:6063 memory-only bump after releasing write guard. Thus existing generation is not yet a strict CAS and blind guard/retry is not sufficient. No generic JSON merging or lock held over network awaits.
- Recommended architecture: explicit full replacement versus checked edit, capture baseline and revision under same read lock; revalidate under data write lock immediately before swap and before compatibility/IO side effects, ensure all writers invalidate revision atomically or use exact baseline comparison in a bounded initial candidate. For rejection test ensure no store/Core/compat/history writes, retry only by rebuilding a typed edit from fresh state; preserve intentional restore and rollback. Validate two independent edits, same-field conflicts, no-op, memory-only writer, disk reload, cancellation and full/light. Scope review with Beads hl4252bdf-0fvm/asj/eh3; do not claim implemented. UCI owner extraction remains blocked.
- #47 latest observed source head 81b99ae9afdc850d3b723734d3df0c2162b4cb24 run 47357317923 ShellCheck PASS, Rust/frontend in progress. Older 47354132407 frontend/packager PASS but Rust/ARM64 cancelled. #56 latest documented head 80c04acf218ce0eb02139bdb924c388417a200f3 with CI 47354939688 pending at previous checkpoint; old run 47354254145 rustfmt FAIL. No new accepted artifact. Preserve #47/#50/#51/#53/#55 combined build qualification and #52→single #56 review; no duplicate PR. No production source changes in this checkpoint, no merge/promotion/deploy/Core/upstream/router changes. Home Lab admission HOLD per prior checkpoint.


## Checkpoint: воспроизведён stale candidate lost update — 2026-12-04

- #57 diagnostic exact code 4f0c5935509ae970f3527ff5ca1d6ed3f951ff4f, run 47354593425, Rust job 145115643418: actual logs 780 PASS / 1 FAIL. test_stale_candidate_cannot_silently_erase_committed_edit failed at transaction.rs:1159, expected "first committed edit", actual "baseline label". This is a reproduced lost edit in memory, not a production-router incident. Persisted store / Core assertions after the failure were not reached. Frontend separately failed because existing dashboard/render.ts formatting drift; not related to Rust RED.
- Diagnostic-only follow-up on existing #57: a2e9131a6e6863451b2bc1729ec40a59591e73ec, transaction.rs blob 7c9adc6c6301dc0742a8094cfad74f0c7169f8e6. STALE_CANDIDATE_EVIDENCE prints second transaction accepted bool, live and persisted synthetic label/QUIC and Core equality before intentional RED assertion. Readback verified; run 47357465368 queued. No production fix yet; do not merge diagnostic branch. Beads hl4252bdf-0fvm updated.
- Minimal target architecture: existing commit_lock + data lock + generation, capture generation under same read lock as clone; verify again under write lock immediately before swap/LKG/persistence after spawn_blocking compilation. Explicit checked edits vs intentional whole-store replacements; audit every writer incl memory-only generation bump and direct changes; no new lock/DB/worker. Return conflict without changing store/Core/history; test explicit retry/rebuild, rejected stale edit and intentional restore. Keep UCI mirror errors separate. Do not blanket-enable generation checks on unclassified paths.
- Fresh CI: #48 run 47352624272 all 4 jobs SUCCESS (source run, generated-only child needs exact comparison); #51 run 47353517308 Rust/frontend/packager SUCCESS, ARM64 in progress. #56 earlier test run 47354730455 cancelled by follow-ups; use consolidated current head 564da599c87c96dcc2870be4d8e2bf481f173c47, verify actual run. #47/#50/#45 recent workflow runs 47356893401/47356908805/47356921335 failure with zero jobs returned by jobs API; no conclusion of source/test failure, inspect workflow syntax/annotations, coordinate in existing PRs rather than duplicate. #54/#56 still overlapping, prefer one only.
- P0: resolve workflow admission and package provenance, #51 ARM64, #53/#55 build contract. P1: use confirmed #57 evidence to implement minimal checked transaction on isolated production candidate only after writer/callsite inventory; #52→#56, #39/#44/#45/#48 coordinated integration. UCI extraction remains blocked. No Core/upstream/router edits, merge, deployment, or performance claim.


## Актуальный checkpoint — единый durable writer, 2026-12-04

- Обнаружены overlapping siblings #54 (head e0d8c4f02888c9876da8b85fe1554d25aab2bb24) и #56 (base #52 7d0a1ec8a0b071cea300e948e9c3248187d77761): production hunks platform.rs/snapshots.rs эквивалентны по структуре, различаются именем callback helper и комментариями; #56 дополнительно проверяет rename failure. Рекомендован один кандидат #56, не интегрировать обе реализации; #54 остаётся открытым, не закрыт без координации. Initial #54 run 47354117360 и #56 run 47354254145: rustfmt FAILURE, frontend/packager SUCCESS, ARM64 skipped. #56 formatting follow-up 7f9ed9d9cb4a04b2079bcdd270f050023a2a2804.
- В #56 опубликован [b6c6423b71279d225a446665ddc138a4156cdbeb](https://github.com/Joka-kun/tachyon/commit/b6c6423b71279d225a446665ddc138a4156cdbeb) (+39 test lines only). Concurrent descendant 1848248d36abf90a1986fea55afc4635431bfc4e добавил overlapping callback test с in-callback visibility. Консолидировано в [80c04acf218ce0eb02139bdb924c388417a200f3](https://github.com/Joka-kun/tachyon/commit/80c04acf218ce0eb02139bdb924c388417a200f3), только src/platform.rs, blob 11e42d3246ea32b5e02751366bb5b93bc983b82c: один тест test_durable_writer_callback_failure_never_publishes_partial_file, обе ошибки проверяют ErrorKind::Other, отсутствие нового target/сохранение прежнего во время callback, cleanup, успешное завершение. Readback confirms single test. No production changes in these commits, no force push. Exact CI 47354939688 pending; Rust tests not executed locally, no claim of PASS or crash-atomic binary+metadata pair.
- Beads hl4252bdf-8u92 updated with overlap, exact commits and CI; parent hl4252bdf-40ze (#52) still required. Coordinate duplicate hl4252bdf-f4dh (#54), do not implement twice. #57 diagnostic stale candidate test (head f9beb8677bde3d6cf420e1a179366785692cd621 at observation, no run returned initially) covers hl4252bdf-0fvm; potential RED deliberate, distinguish desired assertion from fixture error. No transaction behavior change yet.
- Current build tracks: #47 run 47354132407 in_progress at 6e4ccfeeb82fd31a286fe3443c9b80cb1b6f8d02; #50 47354065081 in_progress at add0773e450440c6f176b1e2e858d76fc9d2129f; #51 47353517308 in_progress; #53 47353943397 packager/frontend SUCCESS, Rust in_progress; #55 47354136039 in_progress on fb9acd98fecd62bd64312a7c4b56a26761b8a623, head fafc4d1b2a4dd1f564e7330c72cc9494d4e2064f; review exact generated delta. #48 and #52 still in_progress at observation. #55 fresh output guard changes local build contract, check #50/#53 interaction and release matrix before promotion.
- P0 package identity #47/#50, reproducibility #53/#55, locale #51; P1 qualify #52 then single #56, review #57 expected diagnostic result, combined #39/#44/#45/#48 source qualification. UCI ownership hl4252bdf-eh3 remains blocked by consolidated base. Continue single binary, no new dependencies. No merge, release, deployment, Core/router/config changes; no performance measurement.


## Checkpoint: единый atomic writer и подтверждение локализации — 2026-12-04

- #51 exact source 858a5979f745cf042b7e3ce555d1a9dc2c799b2d, CI 47353517308, frontend job 145112022673: прочитан полный журнал; node:test 3/3 PASS, including real locale scripts, # fail 0; Generated frontend assets already match source. Frontend and ShellCheck/Packager SUCCESS; Rust in progress at observation, ARM64 not yet qualified. This proves generator/distribution fixture plus real CI no-op, not two full release builds. Beads hl4252bdf-vbl0 updated.
- #54 and #56 are duplicate sibling implementations on #52 (both edit same platform.rs writer and snapshots.rs stream_copy_executable; same atomic sibling create_new/fsync/rename/hash/size/chmod design, different helper names). #56 has extra failed-rename fixture. Prefer #56 subject to review/CI, do not integrate both; do not close or merge automatically. Beads hl4252bdf-f4dh and hl4252bdf-8u92 updated.
- #56 new commit 1848248d36abf90a1986fea55afc4635431bfc4e, only src/platform.rs blob 5ef62dfa90694b4997f60ff93a73772ef52a0c6e: test_durable_writer_callback_failure_never_publishes_partial_file. Direct generic writer fixture injects failure after partial write with absent/existing destination, checks old bytes remain visible during callback, verifies cleanup, successful write only published after callback returns. No production code change, no dependency. Read-back confirmed. CI 47354730455 in_progress; Rust test not executed locally, no PASS claim. Parent fsync remains best effort; pair binary/meta.json crash atomicity and concurrent same-target backup are separate questions.
- #57 is test-only stale candidate reproduction on #39 (head changed in parallel to 4f0c5935509ae970f3527ff5ca1d6ed3f951ff4f); do not claim lost update reproduced until actual Rust result. #47 latest parallel head a411a83e6fb1cd7037729cc8ce23c02e14049f50. #50/#53/#55 share build/packager area, require combined CI; #54/#56 overlap, choose one. No duplicate PR created.
- Next: P0 exact-head #47/#50 provenance and artifact verification, #51 Rust/ARM64, #53/#55 reproducibility/output isolation; P1 #52 → one of #54/#56, #57 diagnostic result before any semantics fix, #39/#44/#45/#48 consolidation with explicit merge approval. UCI extraction remains blocked. No Core/upstream/router changes, merge, release or deployment. No measured RAM/CPU win.


## Checkpoint 2026-12-04 — диагностический CI транзакций и устранение дублирования

- #47 run 47354132407: frontend SUCCESS, ShellCheck/Packager SUCCESS; Rust unit tests running, ARM64 not started at observation. Do not edit #47 during this run unless failure requires it. No accepted new package.
- #57 stale candidate regression (Beads hl4252bdf-0fvm): source test on f9beb8677bde3d6cf420e1a179366785692cd621 creates two candidates from one baseline, A changes section label, B disable_quic_mode; asserts first edit survives and checks persisted store / Core config on rejection. No production changes. Found no push/pull_request runs because qualification/product-stale-candidate-regression-20261204 mismatches push filter and its base is outside PR filter. Added exact branch trigger in existing #57, commit 4f0c5935509ae970f3527ff5ca1d6ed3f951ff4f, only ci.yml +2/-0. Run 47354593425 started. Product ARM64 predicate unchanged, so no release candidate. PR comment 7414433032 records acceptance: RED only at target assertion proves stale overwrite, fixture/build failure does not. Diagnostic branch must not merge; remove temporary trigger from any later production fix. No actual defect reproduction yet.
- #54 e0d8c4f02888c9876da8b85fe1554d25aab2bb24 and #56 93f15c2889fbbb3377dcb1df9b394ed8d7b6ee57 are overlapping siblings from #52. Both extract same platform durable writer, validate streamed bytes hash/size, set 0755 before sync, remove non-atomic fallback; #56 additionally tests rename failure with existing directory. #56 exact push run 47354254145 in progress; #54 exact head no push run observed (generated locale child possible). Recommend #56 as single candidate pending CI and final diff reconciliation; comment 7414438068 on #56. Do not merge both or discard other work prematurely. No new PR. #55 fresh release output guard is separate but overlaps #50 build.sh/#53 tests; combine review and re-run.
- P0 sequence: finish #47 and independent payload verification, #50/#51/#53/#55 consolidated CI/build contract; P1 #52→one of #54/#56, #39/#44/#45/#48 coordinated integration; #57 diagnostic result informs minimal transaction fix, uci_compat remains blocked until qualified stack. No merge, release, deployment, router or Core changes. Home Lab source admission HOLD per prior checkpoint.


## Checkpoint: deterministic transaction regression — 2026-12-04

- Beads `hl4252bdf-0fvm` advanced from source audit to diagnostic Draft [PR #57](https://github.com/Joka-kun/tachyon/pull/57). Branch `qualification/product-stale-candidate-regression-20261204`, base #39 `0c3c692ccdfecd57941c09895a49e2955e0d82de`, code head `f9beb8677bde3d6cf420e1a179366785692cd621`, transaction.rs blob `e99bf7563f4a8f0cf5fc702dd21faae56de43aac`. GitHub verified one changed file, one hunk, +87/-0. Existing production transaction code unchanged.
- Test `test_stale_candidate_cannot_silently_erase_committed_edit`: isolated temp store/Core/history, valid baseline, two snapshots, independent label/disable_quic_mode changes, first commit then second; assert first survives, persisted store equals memory, accepted second retains its edit or rejection leaves prior QUIC/Core bytes. No live router. Expected possible RED on stale-label assertion; do not merge. Initial workflow query returned no runs; no Rust test result yet. Local cargo/rustc unavailable. A failed assertion must be distinguished from formatting/compile/fixture errors. This is not a bug fix or reproduced loss claim.
- Next P0: check exact #57 CI and test failure reason; if regression reproduced, design minimal checked edit API with explicit snapshot provenance or mutation closure, audit generation/writer coverage (including memory-only writers and full replacement imports/rollback), no blind global guard. Coordinate existing `hl4252bdf-asj` and blocked `hl4252bdf-eh3`; separate compatibility write fault injection from transaction test. Retain all existing transaction, Full/Light and package gates. Do not mask failures or turn off CI.
- Parallel work observed: #52 backup binary integrity; #53 release SOURCE_DATE_EPOCH; #47/#50/#51 build/locale chain, #48 MASQUE. No duplicate implementations. #39/#44/#45 old individual CI 4/4 not combined/package qualification; existing integration authorization gate remains. No Core/upstream/router/runtime edits, merge, promotion, or deployment.


## Актуальный checkpoint — OpenWrt package reproducibility, 2026-12-04

- Продолжен существующий [PR #53](https://github.com/Joka-kun/tachyon/pull/53), Beads hl4252bdf-ahyf. Исходный release workflow фиксирует SOURCE_DATE_EPOCH по checkout commit timestamp и проверяет TACHYON_BUILD_COMMIT; оба packager уже поддерживают env. Entware test уже проверял два идентичных архива; OpenWrt CLI fixture проверял только одну сборку. Добавлено в commit [4ff3b4c448b7bc6e5ea9a9205dea7feb790970d3](https://github.com/Joka-kun/tachyon/commit/4ff3b4c448b7bc6e5ea9a9205dea7feb790970d3) (parent c76277ff053a766bdbcd9384f92c458e67ee1489): только tools/test_openwrt_pkg.py, blob b68da680d2c4a9d16f5857b4a90dea4e2badf412, no force. Fixed epoch -> byte-identical APK/IPK after binary mtime change; changed epoch -> different archives and correct APK builddate; restored epoch -> identical originals; existing payload/service keep checks retained. No dependency or runtime change. Concurrent generated locale commit preserved; initial stale head rejected before write.
- Exact-source CI [47353943397](https://github.com/Joka-kun/tachyon/actions/runs/47353943397): [ShellCheck & Packager job 145113521048](https://github.com/Joka-kun/tachyon/actions/runs/47353943397/job/145113521048) SUCCESS, step Verify packager script syntax and packaging tests SUCCESS; ci.yml on exact commit invokes python3 tools/test_entware_pkg.py and python3 tools/test_openwrt_pkg.py. Thus new regression executed by CI and passed. Rust and frontend still in progress at observation. Local checkout via GitHub DNS unavailable; no independent local full test. This proves packaging fixture, not full Rust/frontend/toolchain release reproducibility. #53 remains Draft; full two-clean-build matrix not run.
- Live CI snapshot: #47 run 47353603256 cancelled (frontend/packager SUCCESS, Rust/ARM64 cancelled); check latest head/run before qualification. #48 run 47352624272 frontend/packager SUCCESS, Rust in progress; #50 run 47353108633 same; #51 exact head 858a5979f745cf042b7e3ce555d1a9dc2c799b2d run 47353517308 frontend/packager SUCCESS, Rust in progress. #52 backup integrity (hl4252bdf-40ze) head 7d0a1ec8a0b071cea300e948e9c3248187d77761, run 47353153447 source 5b8170e0a74e4d71ea1d5bfdd2478d9b3bff7a11 frontend/packager SUCCESS, Rust in progress; check exact delta before accepting. #39/#44/#45 Draft, earlier separate CI PASS, requalification still needed. #50 and #53 edit tools/test_openwrt_pkg.py in separate hunks, preserve both with combined CI. No duplicate PR.
- Next: qualify #47 package/source provenance before promotion, #50 edition isolation, #51 locale idempotence, #53 release epoch with combined CI and two clean actual releases (no publication); #52 backup integrity review and #48 module boundary. Continue blocked hl4252bdf-eh3 only after consolidated base; preserve one JSON/UCI owner and transaction ordering. No merge, release, Core/router/config/network changes, no performance claim.


## Checkpoint 2026-12-04 — строгая проверка frontend source, координация параллельных PR

- Run 47353603256 on f9863bf: frontend and ShellCheck SUCCESS, Rust/ARM64 cancelled. Concurrent #47 commit 5b66667c1c8b85e4b939904d1c198ce80bfefd0e changed CI (+14/-1) to ignore whitespace diffs and restore frontend source; run 47353874639 was in progress at review. This approach can conceal semantic changes.
- Independent temporary Git fixture actually executed: changing TypeScript string "A  B" to "A B" is accepted by git diff --ignore-space-change --quiet, but rejected by strict git diff --quiet; unchanged tree accepted. This proves the guard's limitation, not an actual change to Tachyon production strings.
- Corrected canonical #47 after checking live head: commit 6e4ccfeeb82fd31a286fe3443c9b80cb1b6f8d02, only .github/workflows/ci.yml (+1/-8), add npm exec -- prettier --check src before frontend tests/generation, remove whitespace bypass and source restore, retain fail-closed tracked/untracked checks and immutable package checkout. Read-back 5/5 static assertions passed. New run 47354132407 pending. No claim that full CI passed; no new accepted package. Next failure: repair source rather than widening allowlist; consider replacing mutating npm ci script formatter in coordinated #51 follow-up, not in overlapping PR.
- Open PR inventory: #47 provenance; #50 Full/Light assets and Cargo.lock (stacked on #47); #51 locale idempotence; #53 SOURCE_DATE_EPOCH release reproducibility; #52 backup binary integrity; #48 MASQUE parser extraction; #39/#44/#45 architecture, #43 local UI reference, #42 docs. All these branches have parallel work: compare exact heads before writes; avoid duplicate PRs and reconcile CI overlap. #53 fixes release workflow only; apply consistent epoch to qualification only after combined review.
- UCI/transaction: existing Beads hl4252bdf-eh3 and hl4252bdf-0fvm already cover ownership and stale candidate/fault injection, do not duplicate. Baseline transaction.rs blob 57aae0e85762f9a286622708afaf8fe2cba8a70b: lock acquired at 799 after caller builds candidate; store.rs generation APIs at 11830–11834 and bumps 12208/12230. Confirmed source locations, not runtime reproduction. Keep UCI extraction blocked by consolidated qualified base. Universal update card code at initController.ts 2434–2437 has hardcoded two IDs; preserve DOM ownership and test absent/duplicate/foreign-parent cases before generalizing, no model-specific backend deployment.
- P0: verify #47 exact CI and bytes, coordinate #50/#51/#53, then combined #39/#44/#45 qualification. No merge, promotion, release, Core/upstream changes or router writes. Home Lab source admission HOLD remains per prior checkpoint.


## Checkpoint: сквозная проверка локализации и CI drift — 2026-12-04

- PR #51: параллельный commit 1e49080686bb24a1a1d888452bee1e0337f13b23 добавил copyLocaleIfChanged и тест зеркалирования. Новый commit 858a5979f745cf042b7e3ce555d1a9dc2c799b2d расширяет существующий Node test: реальный generate-pot.js / generate-po.js / distribute-locales.js на изолированном fixture calls.json; старые header dates и фиксированные mtime, затем повторная генерация, equality четырёх файлов, новый перевод, ENOENT negative cases. Не запускает extract-calls/Babel и не утверждает полный end-to-end UI build. GitHub read-back blob 52c79b690e024cbe369938a1d01803a547d7610b подтверждён. CI 47353517308 pending при проверке; новый тест локально не исполнялся. Предыдущий run 47353042421 frontend/shellcheck PASS, не покрывает новый тест. Beads hl4252bdf-vbl0.
- PR #47 run 47352929806: frontend job 145110002997 failure именно в Commit generated frontend assets, после успешного frontend test/build. Лог: Unexpected changes outside the generated frontend commit: M fe-app-tachyon/src/tachyon/tabs/dashboard/render.ts. npm run ci вызывает prettier --write; не ослаблять fail-closed guard. Рекомендация: отдельно коммитить форматирование и проверить переход CI на prettier --check. Параллельный новый HEAD f9863bf59ab208be86eb7689af210cd605fff397: fix(frontend): нормализовать форматирование TorrServer dashboard slot; проверка нового CI обязательна. Beads hl4252bdf-bgp обновлён.
- Параллельная работа #50 (full/light packaging, Cargo.lock), #48 (MASQUE), #52 (backup binary integrity) продолжается. Не дублировать и не начинать пересекающиеся извлечения. #39/#44/#45 historical 4/4 green, сейчас draft; combined CI и новая package evidence обязательны. Старые CI #51/#47 отменены новыми commits.
- P0: завершить #47/#50 и проверить bytes/lineage артефактов, #51 exact-head test/CI. P1: review #48/#52, согласованная интеграция #39/#44/#45 и combined CI. P2: uci_compat после gate. No merge, promotion, deployment; Core, upstream и роутер не изменялись. Новых зависимостей нет.


## Checkpoint 2026-12-04 — CI guard caught source drift; UCI ownership audit

- P0 #47: run 47352929806 on f4a228 failed in frontend generated-commit guard, as designed: unexpected modified fe-app-tachyon/src/tachyon/tabs/dashboard/render.ts after Prettier; 178 test files / 1711 tests PASS and both frontend builds PASS; ShellCheck PASS, Rust/ARM64 cancelled. Do not weaken guard. Fix whitespace on two comment lines in existing #47, commit f9863bf59ab208be86eb7689af210cd605fff397, diff +2/-2 one file. New run 47353603256 pending. Full CI and independent package payload validation still HOLD.
- P1 UCI owner: source audit on qualification, ubus_bridge blob 8fae52c7af83f43adfc7d92be3a7e309128ffd1f (23542 lines), smart_detect blob 879e14a92b74a4308ce3ef1b59cf0f6d2904ba46. Keep single JSON_SECTIONS_STORE, LAST_UCI_MTIME_NS and cache/persistence/serialization helpers in planned uci_compat.rs; preserve transport facade and PURE_UCI_LOCK, transaction ordering. Existing Beads hl4252bdf-eh3 remains blocked by combined qualified base. No new extraction PR yet.
- Local isolated Git fixture independently executed this turn: 6/6 PASS (timestamp-only no-op, semantic change/direct child, tracked drift, untracked drift, second child rejected, exact event accepted). Not full CI. Current CI demonstrates real source drift rejection. Future independently verify child diff path allowlist and artifact bytes before acceptance.
- Next: qualify #47, inspect APK/IPK bytes, consolidate #39/#44/#45 with corrected workflow, repeat combined CI. Then implement UCI compatibility extraction with fixture tests, not state model rewrite. No merge/deployment/Core/router mutation; Home Lab admission remains HOLD.


## Checkpoint: транзакции и воспроизводимость сборки — 2026-12-04

- CI jobs проверены непосредственно: #39 run 47344422726, #44 run 47348826446, #45 run 47348663102 — все 4/4 SUCCESS, включая ARM64. Это отдельные runs, не combined CI и не доказательство package payload binding. #48 MASQUE extraction Draft head `eba8aee7bf6af98f790f90b64cf2e35970d2cde0`; #50 Full/Light assets Draft `01a06a20c365b4eb67b0694b80b596a3436e6024`; #51 locale idempotence Draft `e0934b322cae8a1c6066866c717e6bbb4aa7f636`. Не дублировать.
- Независимая проверка #51: восстановлены точные Git blobs `bd84c598ab08394b49feb34116d7ff0b7ee7d7e6` (locales-utils.js) и `f4340a8e767cf1e0cbd6e2fcbf16f283da06e2ab` (locales-utils.node-check.js), `git hash-object` совпал. Node v22.16.0, `node --test locales-utils.node-check.js`: 1/1 PASS, no fail; date-only no-op bytes/mtime, real translation and body changes, directory error. Full frontend CI не проверен этой проверкой.
- Beads `hl4252bdf-0fvm` создан и уточнён (priority 1): тесты stale candidate и compatibility persistence. `transaction.rs` lock после caller clone, затем swap/write; `store.rs` generation обновляется при изменении persisted bytes; `core_mgr.rs` memory-only path bumps after drop. Поэтому не вводить blind generation guard до анализа всех writers. Тест: два кандидата с одной baseline, disjoint edits, последовательные commits; проверить persisted store и Core config, reject/retry or preserve both. Отдельно fault injection JSON/UCI paths. Coordinate `hl4252bdf-asj` и `hl4252bdf-eh3`; не смешивать behavior fix с extraction. Rust toolchain в изолированной среде отсутствует, эти тесты ещё не выполнены, риск не считать воспроизведённым.
- P0: package binding #47 и review #50/#51, точные source SHA, combined CI #39/#44/#45 после разрешения merge; #48 отдельный sibling. P1: eh3 после интеграции, затем 0fvm по результату deterministic fixtures; без новых зависимостей, Core и router unchanged. Никаких merge/promotion/deploy. Исходники репозитория не редактировались в этом checkpoint.


## Актуальный checkpoint — идемпотентность распространения локалей, 2026-12-04

**Реализовано:** существующий PR #51 дополнен атомарным commit [1e49080686bb24a1a1d888452bee1e0337f13b23](https://github.com/Joka-kun/tachyon/commit/1e49080686bb24a1a1d888452bee1e0337f13b23) поверх e0934b322cae8a1c6066866c717e6bbb4aa7f636, без force/rewrite. Три файла: locales-utils.js, distribute-locales.js, locales-utils.node-check.js. Existing generation helper ignores only two volatile gettext header dates; distribution uses new copyLocaleIfChanged with Buffer.equals on exact bytes (not date normalization), skips identical target writes, propagates changes including date-only canonical-source differences, rejects non-ENOENT read errors. No new dependencies, no runtime changes. Logs still say Copied on no-op; this is cosmetic, not a write receipt.

**Independent test evidence:** Node v22.16.0, isolated fixture; git hash-object verified all three committed blobs: 0662481f34125ccfb31b966c784173f599cb7b26, 7d858eed8eb56d22bc92616da60da994c9339c53, adc64bd6b6f1c34f88118cb3ca2cf303a6824b9c. node --test locales-utils.node-check.js 2/2 PASS; actual distribute-locales.js exercised with POT and RU PO fixtures, both exact-byte mirrors, repeat invocation preserved mtime, changed PO propagated while unchanged POT mtime preserved. No full npm build or router benchmark executed locally. CI [47353042421](https://github.com/Joka-kun/tachyon/actions/runs/47353042421) in_progress at exact commit; previous run cancelled on new source. PR #51 remains Draft. No merge.

**Fresh PR snapshot supersedes older Ready statuses:** #39 0c3c692c, #44 53a645bb, #45 0cdb2421 are all open Draft again, prior source CI PASS, no merge. Do not toggle them back automatically: package provenance requalification and concurrent work remain active. #47 head f4a228e1f210cca720e540e75644af1190eb4be9, run 47352929806 in_progress; #48 MASQUE extraction head 474badac6ce8da9f2d997a36170398a32a27931a, prior source run 47352624272 in_progress (head is newer); #50 Full/Light assets + locked build head 30a1ac878dc55cda52db6aaa2be96ed605601a25, run 47353108633 queued on e8721de0c65f6051b45e4908351e47e2b14e3b94; verify exact delta before using results. #43 remains reference-only. #41 no longer open. #42 documentation remains canonical work branch. No new PR duplicates.

**P0 integration:** resolve #47 immutable source and APK/IPK payload receipts, #50 Full/Light assets and Cargo.lock, #51 generator + distribution idempotence; ensure CI changes from #39/#45/#47/#50 and #51 cooperate, not duplicate. #48 separate MASQUE extraction, no new dependency, requalify exact head. Re-run combined full/light tests and cross-target/package checks before any promotion; retain #39/#44/#45 dependency chain and blocked uci_compat Beads hl4252bdf-eh3. Check current heads before writes; parallel sessions are updating branches. No source-root bypass, production/router/Core changes, merge or deployment. Local performance not measured.



## Checkpoint: PR #51 — идемпотентная локализация — 2026-12-04

- [PR #51](https://github.com/Joka-kun/tachyon/pull/51), Draft, code SHA `e0934b322cae8a1c6066866c717e6bbb4aa7f636`, base `3820165767c77011d4fcd39957b8ed8322f09f80`, Beads `hl4252bdf-vbl0`.
- Общий PO/POT helper исключает timestamp-only churn, сохраняет старые bytes/mtime, не скрывает содержательные изменения. POT теперь fail-fast; 0 новых зависимостей. Node test изолирован от Vitest.
- Независимая проверка Node 22.16.0: exact Git blobs `bd84c598ab08394b49feb34116d7ff0b7ee7d7e6`, `f4340a8e767cf1e0cbd6e2fcbf16f283da06e2ab` сверены git hash-object; node --test PASS 1/1. Полный CI `47352749811` in_progress; проверить два прогона locales:actualize и отсутствие timestamp-only bot commit.
- #39/#44/#45 все 4 jobs PASS на соответствующих runs 47344422726/47348826446/47348663102. Подтверждён timestamp-only diff #39/#44; combined CI обязателен. #47 parallel fix `4c5e377` передаёт exact SHA из frontend job; #50 и #48 уже открыты. Не дублировать. Draft/Ready меняются параллельно, сверять live status.
- P0 #47/#50 package evidence, #51 CI; P1 согласовать интеграцию #39/#44/#45/#48 и combined CI; P2 uci_compat после gate. Upstream/2.0 совпадают, Core и роутер не менялись. Без merge/promotion/deploy.


## Checkpoint 2026-12-04 — строгая цепочка source → frontend → package

- CI #44 run 47348826446 и #45 run 47348663102: все четыре jobs SUCCESS, проверено через Actions jobs API. Старые ARM64 receipts не считать доказательством payload identity до переноса #47. #39 ранее 4/4 SUCCESS. #46 closed, #41 superseded.
- PR #47: после коммита 4c5e377e3ad0997e3a6b0aa1baccc57d21a8831f CI создал e0af432c17c5bd322cf170c686ad003c14c00548, compare показывает четыре locale files и неизменный workflow blob. Run 47352267611: frontend/shellcheck SUCCESS, Rust in progress на момент аудита. Новый коммит supersedes этот run для acceptance.
- Source review: fe-app-tachyon/package.json npm ci script generates RPC contract, formats TS, lints/tests/builds; build:light output ignored by root .gitignore. Старый frontend workflow stage-ит 4 locale files + LuCI view directory, но не проверяет остаточный tracked/untracked drift. Timestamp-only locale changes порождали лишние bot commits.
- Реализовано в PR #47, commit f4a228e1f210cca720e540e75644af1190eb4be9: timestamp-only locale normalization перед artifact capture; fail closed on unstaged tracked or nonignored untracked changes после allowlisted staging; ARM64 fetch-depth 2 and lineage check (exact tested event SHA or direct single child); build-info adds tested_source_commit. Сохранены full-only build, exact frontend SHA, byte equality APK/IPK/target and package SHA. Новых зависимостей нет.
- Независимая локальная проверка на временных Git fixtures: 5/5 PASS (timestamp-only no-op, semantic locale change + child, tracked source drift rejected, unexpected untracked file rejected, second descendant rejected). Это проверка shell/Git semantics, не полный проектный CI. Read-back source assertions 6/6 PASS. Новый Actions run 47352929806 pending; полный artifact validation HOLD.
- P0 next: finish #47 exact-head CI and inspect final artifact bytes, source lineage and package metadata. Then port proven CI to current architecture branches before qualification/promotion. Do not start overlapping UCI/UI refactors until consolidated base. Continue source-only review of UCI cache ownership and universal cards. No router/Core/runtime writes, merge or deployment; local Home Lab source admission HOLD unchanged.


## Live checkpoint: MASQUE module extraction / CI repair — 2026-12-04 14:26 UTC

**Authoritative checkpoint.** This section supersedes older dated status snapshots below; historical records remain preserved. Re-check live GitHub state before any merge, promotion, release or deployment.

### Repository and branch identity

- Upstream `Dushnilin/tachyon:main` and fork mirror `Joka-kun/tachyon:2.0` both point to `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Qualification base `qualification/product-upstream-20261204`: HEAD `3820165767c77011d4fcd39957b8ed8322f09f80`, 90 commits ahead / 0 behind the 2.0 mirror.
- PR #39 is the architecture foundation branch; its head is `0c3c692ccdfecd57941c09895a49e2955e0d82de`. The current fork `main` and `product` are not safe substitutes for this qualification base.

### Current PR and CI matrix

| PR | Scope | Current status | Exact CI checkpoint |
|---|---|---|---|
| [#39](https://github.com/Joka-kun/tachyon/pull/39) | geo + portable sync primitives | Ready for review; open, not merged | Run `47344422726`: 4/4 jobs SUCCESS on code commit `a2ef3eadc942437035d60bbf3b34c5da9d38cfb9` |
| [#44](https://github.com/Joka-kun/tachyon/pull/44) | DNS helpers / diagnostics ownership | Draft; open, not merged | Run `47348826446`: 4/4 jobs SUCCESS on code commit `a7dd56fd2fcec7706262a60d407f662321284043` |
| [#45](https://github.com/Joka-kun/tachyon/pull/45) | UBUS exit-country extraction | Draft; open, not merged | Run `47348663102`: 4/4 jobs SUCCESS on head `0cdb2421a4accf828c6aadf9db2a1a063c2125b4` |
| [#43](https://github.com/Joka-kun/tachyon/pull/43) | router-local UI source import/reference audit | Draft; open, not merged; reference-only | Run `47346915545`: 4/4 jobs SUCCESS on code commit `114c5bf8b911cc572961aed65faefb3728a33e49`; this does not authorize importing router-specific backend into the product |
| [#42](https://github.com/Joka-kun/tachyon/pull/42) | canonical docs + separate roadmap | Open, not merged; this branch is updated on each project continuation | Documentation-only |
| [#48](https://github.com/Joka-kun/tachyon/pull/48) | extract MASQUE parsing from `config_gen.rs` | Draft; open, not merged | First run `47352239237` failed only `cargo fmt --all --check` (signature wrapping); corrected in `eba8aee7bf6af98f790f90b64cf2e35970d2cde0`. Rerun `47352624272` is in progress. Rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit, MIPS32 compatibility and musl target checks PASS; ARMv6/ARMv7 release package build is running; qualified ARM64 awaits it. |

PR #44 and #45 remain siblings based on #39. Their individual green CI does not replace a combined integration/rebase CI after an authorized integration sequence. Do not merge any PR automatically.

### Current architecture task

- Beads task `hl4252bdf-wl68` — “Tachyon Fork: вынести MASQUE parsing и key validation из config_gen.rs в изолированный модуль”; status `in_progress`.
- PR #48 has two code-bearing source paths (`src/config_gen.rs` and `src/config_gen/masque.rs`, +530/-515) plus four generated PO/POT locale files. The four locale diffs were checked and contain only `POT-Creation-Date` / `PO-Revision-Date` header timestamp changes (13:30 to 14:19 UTC). Source-bearing commit is `eba8aee7bf6af98f790f90b64cf2e35970d2cde0`; generated-only follow-up is `474badac6ce8da9f2d997a36170398a32a27931a`. A 516-line MASQUE-specific block was moved into the child module; existing callers and test suite remain in place.
- The next code step is to finish the exact-head CI and review #48. Do not start a second large `config_gen` split before this gate is resolved.
- After #48, inventory remaining cohesive parser families in `config_gen.rs` from source and call sites before choosing another boundary. Preliminary WDTT audit shows `WdttParams` and `WdttUriOverrides` are consumed outside `parse_wdtt_uri` by source compilation paths; `decode_b64_flex`, `parse_json_u16`, `strip_ipv6_brackets`, `url_decode` and `url_decode_percent` are shared across parser families. Do not extract only the URI parser or duplicate shared helpers. If selected later, move the WDTT-specific structs/builders/overrides as one responsibility and retain shared helpers in their current owner. Do not introduce generic parser traits, a registry or a plugin framework merely to split files.
- The previously identified `uci_compat.rs` extraction still touches `ubus_bridge.rs`; wait until #39/#44/#45 have been integrated/rebased with authorization and combined CI. Preserve one cache owner, transaction ownership and the existing UCI rollback boundary.

### Safety and evidence

No merge, product promotion, release, package deployment or router operation was performed. Tachyon Core, router runtime/configuration, DNS policy, WireGuard, firewall and routing were not changed. No benchmark or runtime performance claim is made. Module extraction is a maintainability boundary, not evidence of lower CPU/RAM or faster execution.


## Дополнение к checkpoint — PR #44 Ready

Проверен commit `53a645bb5ef660abc680cc0b9676683fb37580c9`: единственная разница относительно прошедшего CI `a7dd56fd2fcec7706262a60d407f662321284043` — POT-Creation-Date / PO-Revision-Date в четырёх PO/POT файлах, без изменения переводов/кода. Diff source callers просмотрен, inline review comments 0. PR #44 переведён в Ready for review (не слит). Сохраняются блокеры: последовательная интеграция #39 → #44 → #45, совместный CI и #47 package payload binding. 


## Checkpoint: границы конфигурации и review #44/#45 — 2026-12-04

- Source audit на PR #39 head `0c3c692ccdfecd57941c09895a49e2955e0d82de`: `ubus_bridge.rs` blob `8fae52c7af83f43adfc7d92be3a7e309128ffd1f` (23542 строк), `smart_detect.rs` blob `879e14a92b74a4308ce3ef1b59cf0f6d2904ba46`, `transaction.rs` blob `57aae0e85762f9a286622708afaf8fe2cba8a70b`. Smart Detect имеет 3 прямых calls в bridge: batch/single user_domains и excludes; commit -> compatibility sync -> apply/reload. Cache + mtime должны иметь единственного владельца; transaction остаётся владельцем commit/validation/rollback, transport lock/dispatch остаются в bridge. `sync_section_cache` — отдельный runtime UI cache, не смешивать с config_sections.json.
- GitHub jobs: #39 run 47344422726 — 4/4 SUCCESS; #44 run 47348826446 — 3/4 SUCCESS, ARM64 in_progress; #45 run 47348663102 — 4/4 SUCCESS. #45 `src/ubus_bridge/exit_country.rs` blob `3b16278f090801f81e0fa628d3f40a8f48bce364`: 636 removed lines from bridge compared to extracted body; after normalizing visibility, whitespace and one wrapped type alias, identical. No overlap of #44 old-side bridge hunks (2998–3004, 9887–9893) with #45 (3271–3912); still require integration CI (all files, including CI changes), exact-head/package provenance review. #45 remains Draft, no merge. #47 draft package payload binding diff reviewed: explicit full, compare extracted APK/IPK binaries and target binary, ELF check and source SHA; still require negative fixture, immutable checkout/source identity evidence. Prior #43 artifact metadata discrepancy prevents treating green CI alone as deployment approval.
- P0: resolve package evidence #47 and finish #44 ARM64; review #45 and #39, then obtain separate integration authorization. P1: existing Beads `hl4252bdf-eh3` remains blocked by #39/#44/#45; extract one `uci_compat.rs` only after combined tree is available. Tests: identical UCI serialization (ordering, quotes, list, bool); primary/backup/Entware and data dir fixtures; no-op writes; linked condition/empty domains/exclude sync; single cache owner; no changed public API. P2: investigate error handling of compatibility persistence separately: `persist_json_sections` currently ignores JSON/UCI write errors, and Smart Detect can proceed to reload after commit. This is a source-backed risk, not a reproduced incident; do not alter semantics in extraction PR. Check whether stale candidate publication is possible because commit lock is acquired after candidate preparation; design deterministic two-writer fixture before making a claim or fix.
- No source code, router/Core, DNS, production configuration or service changes; no merge/promotion/deploy. No runtime tests/benchmarks performed. Existing roadmap/notes preserved.


## Checkpoint: CI и граница JSON/UCI — 2026-12-04

- #39 остаётся Ready, open, mergeable, not merged; head `0c3c692ccdfecd57941c09895a49e2955e0d82de`.
- #44 run [47348826446](https://github.com/Joka-kun/tachyon/actions/runs/47348826446) **SUCCESS**, source SHA `a7dd56fd2fcec7706262a60d407f662321284043`, ARM64 artifact ID 15850599819, digest sha256:bfea6ba909772d68fb3cf3b4f879b72405176f7a85dff4da77ee4a7c1a876607. Current head `53a645bb5ef660abc680cc0b9676683fb37580c9` remains Draft; confirm timestamp-only delta before ready.
- #45 run [47348663102](https://github.com/Joka-kun/tachyon/actions/runs/47348663102) **SUCCESS** at exact head `0cdb2421a4accf828c6aadf9db2a1a063c2125b4`; all four jobs pass. Artifact ID 15850616830, 8351684 bytes, digest sha256:603ef4b45e837c06f251029e883945af554f3c589b70464915325afe2e0978b6. PR is now Ready, open, mergeable. Static comparison of removed 636 lines vs extracted implementation: normalized strings (whitespace and visibility ignored) equal, 14462 characters. This is a structural check, not proof of semantic equivalence. #41 remains superseded candidate, do not integrate. #44/#45 are siblings based on #39, both touch ubus_bridge; combined CI mandatory.
- New #47 ARM64 payload binding: head `4c5e377e3ad0997e3a6b0aa1baccc57d21a8831f`, Draft; run 47352267611 pending at observation, no full PASS yet. Verify package digest and embedded binary identity separately; artifact metadata alone is not evidence of installed bytes.
- Native CI already has fmt, Full AND Light Clippy and locked tests (ci.yml lines 44–56 on #45); reuse existing matrix, don't add duplicate CI.

### Next architecture boundary — Beads hl4252bdf-eh3
Primary source inspected on exact #45 head: ubus_bridge.rs lines 31–33, 75–233, 329–438, 15279+, 17796+; smart_detect.rs 814–843 and 1158–1183. Confirmed one process-wide JSON_SECTIONS_STORE and LAST_UCI_MTIME_NS; 3 Smart Detect calls to bridge, two workflows commit transaction → compatibility sync → Core apply/reload. Existing separate PURE_UCI_LOCK and rollback snapshot must remain with UCI dispatcher. Move cache owner, path resolution, mtime, persistence, serializer, snapshot getter/setter and Smart Detect helpers together into uci_compat.rs; reuse store UCI parser, crypto_gen no-op writers and platform paths; keep Telegram/transport/rollback/lifecycle in bridge. Preserve legacy import fallback, Entware exclusion, TACHYON_DATA_DIR and current write suppression. No second cache, no new dependency, no new daemon. Check all existing callers, test-only serialization and global lock access, full/light compilation; pure fixture tests for section/linked-condition update, empty list removal, excludes/no-op and UCI serialization. Potential existing risk for separate follow-up: mtime read/check before write lock and ignored persistence errors; do not alter transaction or error semantics during extraction; add deterministic race/failure tests before redesign. Do not edit the shared bridge until #39/#44/#45 are integrated/rebased in order. Home Lab source root remains CANDIDATE_ROOT_REVIEW_REQUIRED, dirty, >=27 untracked; source index HOLD_INVALID_INDEX_RECEIPT. No cleanup or bypass.

Next: validate #44 timestamp delta and #47 CI, resolve sibling stack in qualification with explicit approval; then implement uci_compat extraction. No source modification, merge, production, Core or router changes in this audit checkpoint. No benchmark performed.


## Checkpoint 2026-12-04 — fork delta и immutable ARM64 source

- Cross-repo compare `2.0...Dushnilin:main`: identical, SHA `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`. Qualification `qualification/product-upstream-20261204`: ahead 90/behind 0, 12 files; product: ahead 79/behind 143 (diverged). Не продвигать старый product автоматически.
- Inventory of 12 files (base qualification, not stacked PRs): CI (1); generated locale/LuCI files (5); dashboard TorrServer render + test (2); update controller (1); OpenWrt packager (1); package + service state tests (2). Keep separate categories; avoid rewriting generated artifacts manually. Preserve service state, opt-in v1 migration and architecture metadata; assess upstream adoption. Generalize local cards only after API/UI contract fixtures; keep router-specific imports out of runtime.
- P0 PR #47: source review found ARM64 checkout followed mutable branch HEAD despite earlier Rust/frontend/shellcheck jobs. Extended existing PR (no duplicate) in commit `4c5e377e3ad0997e3a6b0aa1baccc57d21a8831f`: frontend exports exact post-generation commit SHA; ARM64 checks out that SHA, validates 40-hex and identity, frontend checks event SHA before generation commit. Retained full edition, APK/IPK payload byte equality and exact artifact naming. Diff one file +16/-5; 7 static source assertions PASS; push CI `47352267611` pending. This does not yet certify artifact or deployment. Review generated commit allowlist and independent payload validation before release.
- PR #45 run `47348663102`: all 4 jobs SUCCESS; #44 `47348826446`: 3 jobs SUCCESS, ARM64 in progress. #46 closed unmerged because prerequisite #44/#45 not integrated; don't resurrect unchanged. #41 superseded by #45. Previous ARM64 artifact receipts need requalification with #47 because binary metadata binding was incorrect; green CI alone is insufficient.
- Next: qualify #47 and independently inspect package metadata/payload SHA, integrate corrected qualification workflow into architecture stack before product promotion. Preserve prior source admission HOLD. No merge, Core change, router writes, release or deployment.


**Обновлено:** 2026-12-04 — latest PR #47 exact-head CI and ARM64 provenance HOLD

## Последний checkpoint — 2026-12-04 14:27 UTC

**Этот блок старше и точнее всех предыдущих статусов ниже.** Старые checkpoints сохранены как история.

### PR и CI
- **#39** — Draft, open/not merged. Кодовый CI 47344422726 полностью SUCCESS, но ARM64 artifact 15848391345 не прошёл payload binding: metadata hash 8d5da8c94cc7f7a21668ccbba2d984915015ef0a88e894d653f19163c1856993, фактический APK/IPK usr/bin/tachyon hash da2956ad264a33838412941d002159d19b93e3aec5b17ebc68a7265f300f2d17. Артефакт не использовать как deployment evidence.
- **#44** — Draft, open, sibling #45 на базе #39. Run 47348826446 завершился SUCCESS all 4 jobs, включая ARM64. Artifact 15850599819, ZIP digest bfea6ba909772d68fb3cf3b4f879b72405176f7a85dff4da77ee4a7c1a876607; payload не извлечён и не подтверждён, старый workflow считается provisional.
- **#45** — Draft, open, sibling #44 на базе #39. Run 47348663102 завершился SUCCESS all 4 jobs, включая ARM64. Artifact 15850616830, ZIP digest 603ef4b45e837c06f251029e883945af554f3c589b70464915325afe2e0978b6. Payload mismatch подтверждён: metadata 69407e5704558e764a261d266bc6ebb0bd43f8f4a78f4904397020a15c7d3c81, APK/IPK payload c5bddb7d164c0c5b6125d8a0e622ec54c780921fba85f17bd76da4e5ec70610d. Не использовать.
- **#43** — Draft, open, all 4 CI jobs SUCCESS, но artifact 15849572187 также имеет payload mismatch: metadata 08e7ab9073ce8569cb75d440e7154aba46e1c3da8e53d580cd3c2fe0b7094187, APK/IPK payload 40a84b3097896bce596db9aaec6234409ed97c8e007bc9698dde96ccf7a3cdfb. Router-local imports остаются reference-only; artifact не использовать.
- **#47** — Draft, CI workflow correction для ARM64 provenance. Branch qualification/product-upstream-arm64-package-payload-binding-20261204, current HEAD 5b66667c1c8b85e4b939904d1c198ce80bfefd0e, run 47353874639 выполняется. ShellCheck/Packager PASS; Rust fmt PASS, Clippy и unit tests ещё выполняются; Frontend CI выполняется. Предыдущий run 47352929806 провалил generated-commit guard, потому что npm run ci запускает prettier --write src и меняет fe-app-tachyon/src/tachyon/tabs/dashboard/render.ts. Новый commit сохраняет fail-closed guard: допускает только formatter-only whitespace churn, восстанавливает source tree и не добавляет этот файл в generated commit. ARM64 job и новый package artifact пока не подтверждены.
- **#42** — документационный PR, open/non-Draft/not merged; этот ROADMAP, PROJECT_STATUS и ENGINEERING_NOTES продолжают обновляться в одной ветке.
- **#46** — закрыт unmerged; scratch UI extraction, невалидированный, не использовать. **#41** — obsolete-base Draft, не merge.

### Причина ARM64 provenance hold и исправление
Старый workflow собирал full + light на одном target: пакет содержал Full binary, а target path после сборки указывал на Light binary, из которого считался binary_sha256. Дополнительно github.sha мог отличаться от exact checkout после generated frontend sync. Исправление в #47:
- принудительно TACHYON_EDITIONS=full;
- frontend job экспортирует exact post-generation package_source_sha, ARM64 job checkout-ит этот immutable SHA и проверяет lineage;
- APK и IPK payload usr/bin/tachyon извлекаются и сравниваются друг с другом и с source binary;
- build-info.binary_sha256, ELF и program headers формируются из packaged payload;
- source commit и tested source commit записываются отдельно.

### Beads и следующий порядок
- hl4252bdf-yfv (#39), hl4252bdf-gxe (#44), hl4252bdf-vd2 (#45), hl4252bdf-bgp (#47) остаются незавершёнными до package provenance и review.
- hl4252bdf-mee (UI/static extraction) остаётся OPEN/BLOCKED задачами #44 и #45; PR #46 закрыт unmerged.
1. Дождаться exact-head CI 47353874639; проверить frontend guard, unit tests, Pure-Rust/MIPS32/musl/ARMv6/ARMv7 и qualified ARM64 job.
2. Проверить новый artifact #47: exact source SHA, APK payload == IPK payload == source binary, metadata SHA == payload SHA, ELF evidence из payload. Без этих равенств artifact не квалифицирован.
3. Только после review и отдельного согласования интегрировать workflow correction #47; затем повторно прогнать #39/#44/#45 через исправленный workflow. Старые artifacts не переиспользовать.
4. После повторной квалификации провести combined diff/rebase review #44 и #45; не сливать автоматически и без отдельного согласования.
5. UI extraction не возобновлять до интеграции и review #44/#45.

**Safety:** Tachyon Core, router runtime/configuration, DNS policy, WireGuard, firewall и routing не менялись. Нет install, deployment, release, package promotion или merge.

**Правило:** обновлять этот файл при каждом запросе по проекту; сохранять историю, exact SHA, CI, блокеры и следующий шаг.

## Архитектурная переоценка — 2026-12-04 (новый checkpoint)

Этот раздел дополняет живой checkpoint ниже; при конфликте статусов использовать свежую проверку GitHub.

### Факты из GitHub и исходников

- Upstream main и fork mirror 2.0: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`. Qualification `3820165767c77011d4fcd39957b8ed8322f09f80`: 90 ahead / 0 behind, ровно 12 net changed paths (CI, packager/tests, dashboard slot, update UI, generated locales). Fork main `dc2f08a1e26bd716f75df4baad090f338a276c05` не имеет общего предка с upstream main; не смешивать поколения.
- `Cargo.toml` содержит 9 прямых зависимостей Rust, features full/light. Крупные исходники на qualification: config_gen.rs 1473417 bytes, ubus_bridge.rs 912405, store.rs 651825, diagnostics.rs 488574, core_mgr.rs 486394, net_stack.rs 395152. Размер файла не является runtime RAM или доказательством плохой архитектуры.
- PR #39 ready, 11 files, CI 47344422726 SUCCESS на source commit `a2ef3eadc942437035d60bbf3b34c5da9d38cfb9`; head `0c3c692ccdfecd57941c09895a49e2955e0d82de`. Проверить generated-only diff перед интеграцией; отдельное согласование обязательно.
- PR #44 draft, 10 files, run 47348826446 на `a7dd56fd2fcec7706262a60d407f662321284043`: frontend и packager PASS, Rust job in_progress; ARM64 ещё не завершён.
- PR #45 draft, 4 files, head `0cdb2421a4accf828c6aadf9db2a1a063c2125b4`, base PR #39, run 47348663102: Rust, frontend, packager PASS; ARM64 in_progress. Это актуальный кандидат exit-country вместо старого #41; проверить отсутствие конфликтов #44/#45, не сливать автоматически.
- PR #43 draft, 21 files, router-specific reference only. PR #42 остаётся рабочей документацией; не создавать параллельный roadmap.
- Beads `hl4252bdf-bgp` уже открыт для package payload binding; не дублировать. Home Lab index HOLD_INVALID_INDEX_RECEIPT.

### Целевая гипотеза и build/adopt

Сохранить официальный Tachyon Core без изменений, один Rust orchestration binary и существующий LuCI frontend; OpenWrt procd/ubus/UCI и APK/IPK остаются штатными интеграционными границами. Не добавлять daemon, контейнер на роутере, альтернативное ядро или новый provider framework. Сравнить три варианта: минимальный stock + настройки; текущая тонкая qualification над upstream (предпочтительная рабочая гипотеза); отдельный optional UI package только если доказана независимая установка и обновление. Не переносить router-specific dumps в продукт.

- procd/ubus/UCI: использовать нативные механизмы вместо второго менеджера процессов/конфигурации (https://git.openwrt.org/project/procd/tree/README.md).
- APK/IPK: сохранить пакетный lifecycle; оценить официальный SDK как эталон fixture, не добавлять второй packager без измеримой пользы (https://openwrt.org/docs/guide-user/additional-software/apk).
- `src/sync_primitives.rs` PR #39: собственный компактный wrapper native AtomicU64 + Mutex fallback. Сравнить с готовым portable-atomic (https://docs.rs/portable-atomic/latest/portable_atomic/), но не добавлять зависимость без проверки MIPS32, размера, ordering и тестов full/light. Перенос wrapper сам по себе не даёт измеренного ускорения.
- GitHub Actions: использовать стандартную artifact provenance/attestation (https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations) как дополнение к проверке содержимого пакета, не замену ей. В текущем CI ARM64 checkout использует подвижную ветку, frontend может добавить [skip ci] commit, а имя artifact использует github.sha. Требуется явная связь tested source / generated bundle / build source / binary bytes inside both packages. Уже открытая задача bgp покрывает payload binding; расширить acceptance без дублирования задачи.

### Уточнение по параллельной работе — PR #47

- При повторном чтении Beads bgp обнаружена уже начатая параллельная реализация: [PR #47](https://github.com/Joka-kun/tachyon/pull/47), Draft, head `720f2648c7f9d13722ba48c46922a749d28fa7b7`, base `qualification/product-upstream-20261204`. Не открывать дублирующий PR.
- Согласно записи Beads, artifact 15849572187 содержал build-info SHA256 от light-бинарника, тогда как оба пакета содержали full-бинарник; PR #47 фиксирует TACHYON_EDITIONS=full, связывает имя artifact с checkout SHA и сверяет ELF/hash по извлечённому payload. Эти детали пока взяты из engineering notes, не являются повторной независимой проверкой самих байтов в данной сессии.
- Следующий gate: review diff и CI #47, проверить negative fixture и точную привязку к проверенному source. Не сливать/устанавливать автоматически.

### Следующий шаг / независимые gates

1. Проверить #39 exact generated diff, #44/#45 полный CI и последовательность интеграции; получить разрешение на merge согласно действующему правилу.
2. Для bgp проверить SHA256 реально извлечённого usr/bin/tachyon из APK и IPK, отрицательный fixture подменённого payload, ELF/ABI и соответствие source identity; исключить mutable-ref race или документировать проверяемое происхождение generated-only commit. Никакого deployment.
3. После этого проверить uci_compat boundary, отсутствие нескольких владельцев состояния, совместимость JSON/RPC, full/light, ARMv6/v7/aarch64/MIPS и штатные install/upgrade/rollback (изолированные VM).
4. Снимать baseline и сравнение: RSS/PSS, размер APK/IPK, cold boot, reload и p95 lock duration на одинаковых fixtures. Пока performance win не измерен.
5. Интеграция в product и переключение default branch — отдельная операция после квалификации; не переписывать историю main.

В этом запросе обновляется документация; код, upstream, Core и роутер не изменяются. Критерии новой архитектуры — фактические CI/VM/benchmark receipts, а не количество PR или разделённых файлов.

## Живой checkpoint — 2026-12-04

Это актуальная очередь работ. Исторические записи ниже сохранены для трассируемости; их старые статусы не считать текущими.

### P0 — PR #39: базовая qualification-линия

- PR: https://github.com/Joka-kun/tachyon/pull/39
- Статус: **Ready for review**, open, mergeable, not merged.
- Base: `qualification/product-upstream-20261204` (`3820165767c77011d4fcd39957b8ed8322f09f80`).
- Head: `qualification/product-upstream-portable-atomic-20261204` (`0c3c692ccdfecd57941c09895a49e2955e0d82de`).
- CI run `47344422726`: **SUCCESS** для ShellCheck/Packager, Frontend/Locale, Rust fmt/Clippy/tests, service prerequisites, Pure-Rust audit, MIPS32, musl, ARMv6/ARMv7 и Qualified product ARM64 package.
- Проверенный code commit: `a2ef3eadc942437035d60bbf3b34c5da9d38cfb9`; текущий HEAD отличается только timestamp headers четырёх generated PO/POT files ([skip ci]).
- ARM64 artifact: `product-openwrt-aarch64-2.0.0-ci-a2ef3eadc942437035d60bbf3b34c5da9d38cfb9`; ID `15848391345`; 8,351,597 bytes; SHA-256 `964373554971153c670a952dcfb4d428a4e323c77bfb1bbb49569be30f0e9792`.
- Merge/promotion не выполнялись.

### P1 — PR #44: diagnostics boundary

- PR: https://github.com/Joka-kun/tachyon/pull/44
- Статус: **Ready for review**, open, mergeable, not merged; stacked на PR #39.
- Source-bearing commit: `a7dd56fd2fcec7706262a60d407f662321284043`; current branch HEAD `53a645bb5ef660abc680cc0b9676683fb37580c9` отличается только generated PO/POT timestamp headers.
- Добавлен `src/dns_packet.rs`; `effective_rulesets_dir` перенесён в `updater.rs`; CoreManager вызывает list-update scheduler напрямую; два caller-а в `ubus_bridge.rs` обновлены.
- CI run `47348826446`: **SUCCESS** на source-bearing commit, все четыре jobs прошли — ShellCheck/Packager, Frontend/Locale, Rust fmt/Clippy/tests, service prerequisites, Pure-Rust audit, MIPS32, musl, ARMv6/ARMv7 и Qualified ARM64 package.
- ARM64 artifact: `product-openwrt-aarch64-2.0.0-ci-a7dd56fd2fcec7706262a60d407f662321284043`; ID `15850599819`; 8,351,478 bytes; ZIP SHA-256 `bfea6ba909772d68fb3cf3b4f879b72405176f7a85dff4da77ee4a7c1a876607`.
- Review threads отсутствуют. Не сливать до согласованной интеграции #39 и повторной проверки после rebase.

### P1 — PR #45: exit-country extraction

- PR: https://github.com/Joka-kun/tachyon/pull/45
- Статус: **Ready for review**, open, mergeable, not merged; sibling follow-up на PR #39.
- Head: `qualification/product-upstream-20261204-ubus-exit-country-v2` (`0cdb2421a4accf828c6aadf9db2a1a063c2125b4`); 4 files (+749/-638).
- Вынесены exit-country discovery, Clash probe, Cloudflare/IPWhois fallback и per-node cache в `src/ubus_bridge/exit_country.rs`; production facade сохраняет `ubus_bridge::get_exit_country`.
- CI run `47348663102`: **SUCCESS** на точном HEAD, включая Rust, Frontend, ShellCheck/Packager, MIPS32, musl, ARMv6/ARMv7 и Qualified ARM64 package.
- ARM64 artifact: `product-openwrt-aarch64-2.0.0-ci-0cdb2421a4accf828c6aadf9db2a1a063c2125b4`; ID `15850616830`; 8,351,684 bytes.
- Review threads отсутствуют. Не сливать до интеграции #39/#44 и повторной проверки mergeability.

### Закрытые / отложенные PR

- #41 — **closed, unmerged**, superseded by #45; основан на закрытой ветке #38. Не переоткрывать и не использовать.
- #37/#38 — закрыты как superseded/duplicate.
- #46 — закрыт без merge как преждевременный UI scratch candidate.
- #43 — остаётся Draft/open: импорт локальных UI-расширений с конкретного OpenWrt `netcraze,nc-1012`; только reference/audit, не включать в package/installer/runtime.

### Документация и ветки

- Рабочая документация: `docs/project/ROADMAP.md`, `PROJECT_STATUS.md`, `ENGINEERING_NOTES.md` в PR #42. Library-копии — архивный снимок, не обновлять параллельно.
- PR #42: open, not merged; branch `docs/project-source-of-truth-20261204`; текущий checkpoint обновлён.
- Upstream `Dushnilin/tachyon:main` и fork mirror `Joka-kun/tachyon:2.0` совпадают на `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Qualification `qualification/product-upstream-20261204` основана на актуальной `2.0` (90 ahead / 0 behind на последней проверке).
- Fork `main` имеет отдельную историю; `product` — divergent/stale. Для этой линии использовать qualification, не продвигать в `product` автоматически.
- Home Lab local source checkout остаётся `CANDIDATE_ROOT_REVIEW_REQUIRED`; source index freshness — `HOLD_INVALID_INDEX_RECEIPT`. Локальные source writes/index refresh не выполнялись.

### Следующий порядок

1. Получить отдельное согласование на интеграцию PR #39; до этого ничего не сливать.
2. После интеграции #39 перебазировать PR #44 на актуальную qualification base, повторить полный CI и интегрировать его первым.
3. Затем перебазировать PR #45 поверх обновлённой qualification-линии (с учётом #44), повторить полный CI и интегрировать.
4. После #44/#45 начать Beads `hl4252bdf-eh3`: вынести единый JSON/UCI compatibility state в `uci_compat.rs`. Задача зависит от `hl4252bdf-6eu`, `hl4252bdf-yfv`, `hl4252bdf-gxe` и `hl4252bdf-vd2`.
5. UI/static assets extraction `hl4252bdf-mee` остаётся blocked до завершения #44/#45; PR #46 не использовать.
6. Не дублировать уже интегрированные upstream snapshot-задачи `hl4252bdf-olr`, `hl4252bdf-evi`, `hl4252bdf-3xk`; перед возобновлением любого старого Beads item сверять текущий fork code.

**Неизменяемые границы:** Tachyon Core, router runtime, DNS policy, WireGuard, firewall, routing, production config и сервисы не меняются; нет package promotion, release или deployment.

## Цель

Упрощать модульные границы Tachyon: устранять циклы и лишние связи,
затем точечно сокращать копирование `RouterStoreData` / `LiveTelemetry`
и время удержания read-lock. Сохранять поведение, JSON/API-контракты,
single-binary deployment и совместимость со всеми поддерживаемыми
архитектурами.

## Неизменяемые ограничения

-   Только Tachyon и Tachyon Core.
-   Не менять работающий роутер, конфигурацию, DNS, WireGuard,
    маршрутизацию или Core runtime.
-   Не останавливать/перезапускать службы.
-   Google работает; сетевое восстановление не требуется.
-   Не выполнять merge, auto-merge, release promotion или deployment без
    отдельного согласования.
-   Performance claims --- только после воспроизводимого benchmark.

## Текущий P0 — архитектура форка (2026-12-04 12:51 UTC)

### Базовые ветки и синхронизация

- Upstream `Dushnilin/tachyon` HEAD: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Fork mirror `Joka-kun/tachyon:2.0` совпадает с upstream по exact SHA.
- `qualification/product-upstream-20261204` основана на актуальной `2.0`: ahead 90 / behind 0; содержит продуктовые изменения, но ещё не продвинута в `product`.
- `product` отстаёт/разошлась с `2.0`: ahead 79 / behind 143; не продвигать автоматически.
- Fork `main` не имеет общего предка с `2.0`; не использовать его для Tachyon 2.0 PR без отдельной миграции истории.
- PR #36 синхронизации qualification с upstream `0d310934` слит. Зеркало `2.0` остаётся чистым.

### PR #37 — устранить цикл `store/config_gen`

- Candidate branch: `qualification/product-upstream-architecture-20261204`.
- HEAD: `62ffbc231ff40f88094e6c120c502767884e44e7`.
- PR: https://github.com/Joka-kun/tachyon/pull/37 (Draft, открыт, target — `qualification/product-upstream-20261204`).
- Diff: ровно `src/config_gen.rs`, `src/geo.rs`, `src/main.rs`, `src/store.rs` (+197/-155).
- CI run `47338054728`: ShellCheck/Packager PASS; Rust Check/Test и Frontend/Locale ещё выполняются на последней проверке.
- Не выполнять merge, product promotion или deployment до полного CI и отдельного разрешения.
- Upstream PR #681 остаётся отдельным открытым PR; его не считать слитым.

### Следующая последовательность

1. Дождаться полного CI `47338054728`, проверить все jobs и точный diff PR #37.
2. После одобрения/интеграции geo-boundary extraction обновить Beads `hl4252bdf-6eu`.
3. Повторно реализовать `hl4252bdf-yfv` на актуальной qualification-базе: старый `codex/portable-atomic-neutral-module` отстаёт на 7 commits и содержит старую историю geo; не открывать из него PR.
4. После `sync_primitives.rs` перейти к `uci_compat.rs` (`hl4252bdf-eh3`), сохраняя единственный JSON/UCI cache и порядок Smart Detect transaction → compatibility sync → Core apply/reload.

### Ограничения

- Tachyon Core, router runtime, конфигурацию, DNS, WireGuard, firewall, маршрутизацию и сервисы не менять.
- `2.0` сохранять чистым upstream mirror; продуктовые изменения проверять в qualification.
- Не заявлять performance gain без воспроизводимых benchmark.
- Не сливать PR и не продвигать package без отдельного разрешения.

## P0 --- PR #680: завершить CI и ревью

-   [ ] Дождаться CI `47292743849`.
-   [x] Исправить Clippy `too_many_arguments` в финализаторе.
-   [x] Исправить rustfmt в Main route fallback test.
-   [x] Исправить Clippy `field_reassign_with_default` в fixture.
-   [x] Последняя проверка: formatting PASS, Clippy PASS,
    Frontend/Locale PASS, ShellCheck/Packager PASS.
-   [ ] Дождаться Rust unit tests, Pure-Rust audit, musl/MIPS checks и
    ARMv6/ARMv7 package build.
-   [ ] Проверить итоговый diff и review threads.
-   [ ] Оценить риск удержания store read guard при
    `collect_store_section_leaf_tags` / `build_all_source_outbounds`.
-   [ ] Перевести #680 из Draft в Ready for review только после полного
    CI PASS и закрытия замечаний.
-   [ ] Обновить Beads `hl4252bdf-kua` и OpenSpec tasks точным итоговым
    commit/CI.
-   [ ] Не выполнять merge.

## P1 --- обновить предыдущую серию PR

Upstream `main`: `c0d973c241e6af00df0004d8241825c6b8c1558b`. CI runs
`47287123285` и `47287123581` PASS; Release Build `47287277822` PASS.

-   [ ] #669--#674: ветки отстают на 2 commits.
-   [ ] #675--#678: ветки отстают на 1 commit.
-   [ ] Обновлять ветки по одной, не массово; проверить пересечения
    файлов и повторить CI.
-   [ ] Для #670/#672/#673/#674 особенно внимательно проверить
    совместные изменения `src/diagnostics.rs`.
-   [ ] Не выполнять merge без отдельного разрешения.

## P1 --- Ubus leak check

Beads: `hl4252bdf-kua`\
OpenSpec: `ubus-leak-check-narrow-snapshot`\
PR: [#680](https://github.com/Dushnilin/tachyon/pull/680)

-   [x] Source-backed аудит route fallback.
-   [x] Созданы proposal/design/spec/tasks; `spec_validate` PASS.
-   [x] Narrow `LeakCheckSettingsSnapshot`.
-   [x] Убран полный `LiveTelemetry` clone.
-   [x] Убран clone всего DNS address array.
-   [x] Base report JSON object перемещается без deep clone.
-   [x] Добавлены tests settings/default DNS/first DNS address/payload
    preservation/Main store-leaf fallback.
-   [x] PR #680 открыт Draft.
-   [x] Исправлены два Clippy замечания и rustfmt.
-   [ ] Дождаться полного CI.
-   [ ] Проверить lock duration редкого store-leaf fallback; при
    необходимости отдельная оптимизация.
-   [ ] Не заявлять количественный выигрыш без benchmark.

## P1 --- следующие оптимизации, подготовленные аудитом

### CLI DNS benchmark / fuzzer dispatch

Beads: `hl4252bdf-htx`

-   [x] Подтверждено, что `execute_cli_part_dns_fuzzer_boxed` получает
    только method/rest/state/core и не требует
    `RouterStoreData`/`LiveTelemetry`.
-   [x] Подтверждены отдельные match arms без пересечения с
    early/components handlers.
-   [ ] Перенести этот dispatch перед full store/live clones в
    `execute_pure_rust_tachyon_cli`.
-   [ ] Добавить regression tests для DNS benchmark status и fuzzer
    command routing.
-   [ ] Оформить отдельный узкий PR после завершения #680.

### Core telemetry metadata snapshot

Beads: `hl4252bdf-7lr`\
Dependency: `hl4252bdf-wiv` (PR #675 / AdGuard narrow inputs)

-   [x] Подтверждено, что `build_pure_rust_core_telemetry` клонирует
    полный store перед 9 параллельными Core запросами.
-   [x] Определён минимальный metadata read-set для tag
    display/failover: sections, balancers, sources, server labels.
-   [x] Выявлена зависимость feature `adguard-hosts` от narrow
    `InlineRulesInputSnapshot` в ветке PR #675.
-   [ ] После интеграции #675 вынести `TelemetryDisplaySnapshot` и узкий
    ingestion API.
-   [ ] Сравнить tag maps, failover groups и итоговый telemetry payload
    на одинаковых fixtures.
-   [ ] Не удерживать read guard через `tokio::join!` или `await`.

## P1 --- очистить Beads и историю старых PR

-   [x] Проверить #659--#668; #659--#666 закрыты как
    интегрированные/дублирующие, #667/#668 --- сторонние issues.
-   [x] Добавить evidence в Beads notes.
-   [ ] Завершить #659--#666 только штатным `workflow_finish`; прямой
    `task_close` блокируется `HOLD_USE_WORKFLOW_FINISH`.
-   [ ] Не закрывать задачу только потому, что PR исчез из открытого
    списка.

## P2 --- дальнейший аудит копирования

-   [ ] Проверить `handle_clash_set_group_proxy`: store clone до Clash
    `/proxies` request; mutation semantics требуют отдельного дизайна.
-   [ ] Проверить `handle_config_validate`: полный clone нужен для
    `spawn_blocking`; оценить возможность immutable prepared config
    snapshot.
-   [ ] Проверить `build_show_config_payload`: clone перед
    форматированием; сравнить lock hold vs detached redacted DTO.
-   [ ] Проверить `handle_pure_rust_uci_with_sync`: clone при resync
    path.
-   [ ] Для каждого кандидата проследить точный read-set, fallback и
    lock duration до написания кода.

## P2 --- методика измерения

-   [ ] Для каждого изменения фиксировать, какие поля перестали
    копироваться.
-   [ ] Где возможно, измерять snapshot time, lock hold time и размер
    коллекций на воспроизводимом fixture.
-   [ ] Не заявлять проценты ускорения без benchmark.
-   [ ] Проверять supported targets и ARM/MIPS compatibility.

## P2 --- Google Policy Layer (отдельная линия)

-   [ ] Разделять Google AI, Google Identity, обычные Google-сервисы и
    Google Meet.
-   [ ] Не использовать широкий `clients6.google.com` как AI-only
    правило.
-   [ ] Не включать автоматически весь `google_services` в проксируемую
    секцию.
-   [ ] Сначала спецификация, тесты и отдельный PR; роутер не менять.
-   [ ] Возобновлять после разрешения source-root workflow и только в
    рамках отдельной задачи.

## P3 --- роутер

-   [ ] Только read-only диагностика при новой регрессии Google.
-   [ ] Не менять DNS/WireGuard/Tachyon Core без отдельного
    согласования.
-   [ ] Старые `HOLD`/диагностические записи не считать текущим
    состоянием без новой проверки.

## Журнал обновлений

### 2026-12-04 07:20--07:28 UTC

-   Восстановлены статусы #669--#678; CI #670 и #674 исправлен и
    полностью прошёл.
-   Создана Beads задача `hl4252bdf-kua`.

### 2026-12-04 07:38--07:46 UTC

-   Upstream main advanced to `c0d973c`; main CI and Release Build PASS.
-   #669--#678 теперь отстают от main на 1--2 commits.
-   OpenSpec `ubus-leak-check-narrow-snapshot` создан и валидирован.
-   PR #680 создан Draft на базе `c0d973c`.

### 2026-12-04 07:46--07:55 UTC

-   В #680 добавлены tests Main store-leaf fallback и payload
    preservation.
-   Исправлены Clippy too_many_arguments, rustfmt и Clippy
    field_reassign_with_default.
-   Latest head `07fc7e76`; CI `47292743849`: formatting, Clippy,
    Frontend/Locale, ShellCheck/Packager PASS; Rust unit tests ещё
    выполнялись.
-   Созданы Beads `hl4252bdf-htx` (CLI DNS/fuzzer dispatch) и
    `hl4252bdf-7lr` (Core telemetry metadata snapshot, зависит от PR
    #675).
-   Home Lab local source root остаётся
    `CANDIDATE_ROOT_REVIEW_REQUIRED`; source index freshness
    `HOLD_INVALID_INDEX_RECEIPT`. Локальные source writes не делались.
-   Роутер и Tachyon Core runtime не изменялись.

### 2026-12-04 07:57 UTC --- CI и sequencing

-   PR #680 run `47292743849`: unit tests, service-probe prerequisites,
    Pure-Rust audit, MIPS32 compatibility, formatting, Clippy,
    Frontend/Locale, ShellCheck/Packager PASS; musl cross-compilation
    IN_PROGRESS; ARMv6/ARMv7 package build PENDING.
-   `hl4252bdf-htx` формально зависит от `hl4252bdf-kua`: не начинать
    CLI dispatch изменения до завершения #680, чтобы не параллелить
    правки `src/ubus_bridge.rs`.
-   `hl4252bdf-7lr` зависит от `hl4252bdf-wiv` / PR #675: сначала
    интеграция narrow AdGuard inputs, затем telemetry metadata snapshot.
-   OpenSpec `ubus-leak-check-narrow-snapshot` повторно валидирован
    после обновления tasks; PASS.

### 2026-12-04 07:59 UTC

-   PR #680 CI `47292743849`: musl cross-compilation PASS; ARMv6/ARMv7
    release package build still IN_PROGRESS. Formatting, Clippy, tests,
    service prerequisites, Pure-Rust audit, MIPS32, Frontend/Locale and
    ShellCheck/Packager PASS.


## Актуальный checkpoint — 2026-12-04 (после очистки PR #681)

### PR #681 — устранение цикла `store/config_gen`

- Статус: **Ready for review**, открыт, не слит.
- PR: https://github.com/Dushnilin/tachyon/pull/681
- Fork branch: `codex/modular-architecture-geo-boundary`.
- HEAD: `de2de59a6f25eea79ef7110a42215f0dbde8ed50`.
- Upstream `main` на момент проверки: `2a4e07610d7a6a27d358c7d1fbb3a45c4748110a`; PR ahead 17 / behind 6, GitHub сообщает `mergeable=true`.
- Финальный diff — только `src/config_gen.rs`, `src/geo.rs`, `src/main.rs`, `src/store.rs`.
- По прямому запросу пользователя `ARCHITECTURE.md` и `ROADMAP.md` удалены из PR; инженерная документация хранится отдельно в Library `/VPN/Tachyon/`.
- CI `47300497805` — **SUCCESS**: formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit, MIPS32, musl, ARMv6/ARMv7, Frontend/Locale, ShellCheck/Packager.
- Review threads отсутствуют. Merge/deployment не выполнялись.

### Состояние соседних оптимизационных PR

| PR | Область | HEAD | CI на HEAD | GitHub mergeability |
|---|---|---|---|---|
| [#680](https://github.com/Dushnilin/tachyon/pull/680) | Ubus leak check (`src/ubus_bridge.rs`) | `07fc7e76cc607c1485a7253d7865563aef38b4ea` | `47292743849` SUCCESS | mergeable=true |
| [#675](https://github.com/Dushnilin/tachyon/pull/675) | AdGuard/DNS telemetry (`src/adguard_hosts.rs`) | `22ce6d38bc27e43a1e634ae74e72745b7e90fbce` | `47285339947` SUCCESS | mergeable=true |
| [#678](https://github.com/Dushnilin/tachyon/pull/678) | Smart Detect tick (`src/smart_detect.rs`) | `347f9ad077d231528c4011f72aae964ab4072788` | `47284764152` SUCCESS | mergeable=true |

Эти PR открыты и не слиты. Их ветки отстают от текущего `main`; перед merge нужно повторно проверить CI на актуальной базе. Последний commit upstream после `c4247e0` меняет frontend/locales и `src/net_stack.rs`, не файлы этих трёх PR. Не выполнять массовый rebase и не сливать автоматически.

### Следующая архитектурная задача — `hl4252bdf-yfv`

Перенос `PortableAtomicU64` из `store.rs` в нейтральный `sync_primitives.rs` подготовлен на уровне source audit и OpenSpec; реализация ещё не начата. Подтверждённая область изменений: `src/sync_primitives.rs` (новый), `src/main.rs`, `src/store.rs`, `src/platform.rs`, `.github/workflows/ci.yml`.

Ключевые условия:
- сохранить `store::PortableAtomicU64` через `pub use`, чтобы остальные callers не переписывать;
- перевести только `platform.rs` на `crate::sync_primitives::PortableAtomicU64`;
- перенести тест native/fallback implementation в новый модуль, не расширяя видимость `FallbackAtomicU64`;
- перенести исключение MIPS32 CI guard с `src/store.rs` на `src/sync_primitives.rs`;
- сохранить `Ordering` в `store.rs`, так как он используется с `AtomicBool`;
- не добавлять unsafe/зависимости и сохранить MIPS32 Mutex fallback.

Beads: `hl4252bdf-yfv`, зависит от `hl4252bdf-6eu`. OpenSpec `portable-atomic-neutral-module` обновлён и валиден. Начать реализацию после принятия/интеграции #681; не создавать дублирующий PR с повторным geo diff.

### Следующая задача после неё

`hl4252bdf-eh3` — отвязать Smart Detect от Ubus compatibility bridge. Остаётся заблокированной зависимостью от `hl4252bdf-6eu`; реализацию не начинать параллельно с изменениями `main.rs` в первой серии.

### Постоянные ограничения

- Не менять production router, Tachyon Core runtime, DNS, WireGuard, маршрутизацию, firewall или работающие сервисы.
- Не выполнять merge, deployment, package promotion или release без отдельного разрешения.
- Не заявлять количественные performance gains без воспроизводимых benchmark.
- Home Lab project `VPN` сохраняет `HOLD_INVALID_INDEX_RECEIPT`; локальные source writes/index refresh не выполнять и admission gate не обходить.



### Stacked implementation branch — `hl4252bdf-yfv`

- Fork branch: `codex/portable-atomic-neutral-module`.
- Base: PR #681 HEAD `de2de59a6f25eea79ef7110a42215f0dbde8ed50`.
- Current branch HEAD: `f22466489e1c910a2a8f52dab0daf596f9242644` (5 commits ahead of the base).
- Diff: `.github/workflows/ci.yml`, `src/main.rs`, `src/platform.rs`, `src/store.rs`, new `src/sync_primitives.rs` (5 files, +99/-84).
- Moved `PortableAtomicU64` and fallback tests into `sync_primitives.rs`; retained `store::PortableAtomicU64` re-export; switched platform usage; moved the MIPS32 CI exception to the new module.
- Static source checks pass. No CI run exists for this stacked branch and no Rust compile/test run has been performed.
- No PR opened yet: wait for #681 integration, then run full CI and open a focused PR that excludes the already-integrated geo diff.


### Уточнение следующего этапа — Smart Detect / UCI compatibility

Read-only audit подтвердил, что `smart_detect.rs` использует `ubus_bridge` только для трёх вызовов: batch/single sync `user_domains` и sync `settings.smart_detect_exclude`. Обратных вызовов `ubus_bridge -> smart_detect` нет; текущая связь однонаправленная.

Следующий этап после `hl4252bdf-yfv` — выделить `uci_compat.rs` как единственного владельца JSON/UCI compatibility state. Переносить нужно не только две Smart Detect функции, иначе новый модуль продолжит зависеть от `ubus_bridge` через общий cache.

В `uci_compat.rs` должны перейти `JSON_SECTIONS_STORE`, `LAST_UCI_MTIME_NS`, `json_sections_path`, `json_sections_store`, `persist_json_sections`, `serialize_json_sections_to_uci`, `file_mtime_ns`, get/set JSON section snapshots и Smart Detect sync helpers. `ubus_bridge` сохраняет старые пути через re-export для внутренних и внешних callers.

Оставить в `ubus_bridge`: UCI CLI dispatcher, `PURE_UCI_LOCK`, `sync_uci_to_rust_store_inner`, transport handlers и пока `sync_telegram_section_to_json`. Сохранить порядок Smart Detect: transaction commit → JSON/UCI compatibility sync → Core apply/reload. Не менять синхронный lock/I/O режим в этой задаче.

Beads `hl4252bdf-eh3` зависит от `hl4252bdf-6eu` и `hl4252bdf-yfv`; source changes не начаты.

## 2026-12-04 — upstream 2.0.0 integration and router deployment

### Completed

- Updated fork mirror `2.0` to upstream `2a4e07610d7a6a27d358c7d1fbb3a45c4748110a`.
- Created two-parent integration merge `679a964f842281887dcb17a6cb7ced9f1c695d01` (upstream first parent, product second parent); product history remains intact.
- Merged PR #35; closed superseded dirty sync PRs #33/#34.
- Ported TorrServer dashboard slot/test, update-card persistence, sysupgrade keep paths, APK/IPK payload checks and product qualification CI to current upstream structure.
- Qualification CI rebuilt and committed generated frontend assets on `qualification/product-upstream-20261204` (`e29c8b9`).

### P0 — finish qualification before promotion

1. Complete CI run `47323314083` (run 176). At checkpoint: ShellCheck/package/service-hook tests PASS, frontend PASS, Rust unit tests PASS; musl target checks and ARM64 candidate still pending.
2. Inspect candidate APK/IPK, SHA256SUMS, AArch64 ELF machine type, static linkage/no interpreter, package version, file list, postinst/prerm behavior and preservation of `/opt/torrserver/` plus `/opt/torrserver-silo/`.
3. Only after all checks pass, promote `qualification/product-upstream-20261204` to `product` using a fast-forward/merge that preserves the upstream mirror `2.0` as pure upstream.

### P0 — router deployment (explicitly requested, not yet performed)

1. Reconcile the canonical VPN source admission hold before adding a generic `openwrt_admin_tachyon_install.sh`: tracked `openwrt/ROADMAP.md` and `openwrt/STATUS.md` are dirty, 17 untracked files exist, and the task workflow returned `HOLD_DELETION_NOT_TRACKED`.
2. Admit and test one model-agnostic SHA-pinned installer. It must detect `apk` versus `opkg` and architecture at runtime; it must not contain router-model assumptions.
3. Read-only preflight: current package/version, package manager, service enabled/running state, free overlay, current binary/init script, `/etc/config/tachyon`, `/etc/config/tachyon-core`, `/opt/torrserver`, `/opt/torrserver-silo`.
4. Back up package/binary/init/config and local service data. Install only the new Tachyon package; do not update Core, change DNS/WireGuard/routing/firewall, disable services or reboot.
5. Verify package version, service enabled/running state, config hashes, Core version/process and TorrServer data. Keep rollback material until verification passes.

Beads: `hl4252bdf-n6v` — universal installer and deployment. The router is still on Tachyon `2.0.0-rc.5`, Core running, `aarch64`; no deployment has occurred.

### Router capacity facts from read-only preflight

- Target is `aarch64`; Tachyon `2.0.0-rc.5`, Core and TorrServer processes are running.
- `/overlay` has 30,248 KiB free (84% used); `/tmp` has 193,852 KiB free; RAM available is 257,624 KiB.
- Installer must detect `apk`/`opkg`, download/extract under `/tmp`, calculate installed/unpacked size, and refuse installation if overlay headroom is insufficient. Never stage the package in `/overlay`.
- Preflight was read-only; no router state changed.

### Router-local overlay preservation checkpoint

- Read-only audit passed for board `netcraze,nc-1012` / target `mediatek/filogic`.
- Current router has a model-neutral local UI overlay plus APK commit hook `/etc/apk/commit_hooks.d/95-tachyon-local-ui`. The hook must be allowed to run after package commit; use APK package, not IPK.
- Local UI overlay is outside the Tachyon package and remains managed by Home Lab VPN. Do not overwrite its files. The audit confirmed Core/network/other hooks unchanged, no restart and no reboot.
- Optional follow-up: consolidate the local overlay source into the Tachyon fork only after exporting the exact router files through the admitted Home Lab workflow; avoid duplicating the router-local overlay now.


### 2026-12-04 12:51 UTC — fork architecture checkpoint

- Подтверждён exact sync: `Joka-kun/tachyon:2.0` = upstream `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Продуктовая ветка `product` пока не синхронизирована; qualification — актуальная проверочная база.
- Создан fork PR #37 на актуальной qualification, только geo dependency extraction, 4 файла.
- Candidate commit `62ffbc231ff40f88094e6c120c502767884e44e7`; CI `47338054728` ещё выполняется.
- Beads `hl4252bdf-6eu` обновлён; `hl4252bdf-yfv` и `hl4252bdf-eh3` остаются заблокированными до интеграции текущего шага.
- Роутер и Tachyon Core не изменялись.

## 2026-12-04 — продолжение архитектурной квалификации

### PR #37 — geo boundary

- PR: https://github.com/Joka-kun/tachyon/pull/37; base `qualification/product-upstream-20261204`, head `qualification/product-upstream-architecture-20261204`.
- Текущий head после CI-generated locale metadata commit: `a4c70edd3d38c9c5a25a0e0ea3259a01a353f62f`.
- Четыре исходных Rust-файла содержат реализацию; CI дополнительно обновил четыре locale metadata-файла только с временными заголовками генерации. Переводимые строки не менялись.
- Workflow `47338054728`: formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust/musl dependency audit, MIPS32 atomic guard, ShellCheck/Packager и Frontend/Locale Sync прошли. ARMv6/ARMv7 release package build ещё выполнялся на последней проверке.
- PR остаётся Draft; review submissions и inline threads отсутствуют. Не сливать и не продвигать `product` без отдельного разрешения.

### Проверка upstream

- `Joka-kun/tachyon:2.0` совпадает с `Dushnilin/tachyon` HEAD `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Qualification отстаёт от `2.0` на 0 коммитов и опережает его на 90 коммитов.
- Fork `main` не имеет общей истории с `2.0`; не использовать его для этой линии без отдельной миграции истории.

### Следующая задача — `hl4252bdf-yfv`

Перенос `PortableAtomicU64` в `sync_primitives.rs` остаётся следующей P1-задачей, но заблокирован завершением и интеграцией #37. Старая ветка `codex/portable-atomic-neutral-module` основана на устаревшем geo head и не должна переиспользоваться целиком. После интеграции #37 заново применить только узкие изменения к свежему qualification head:

1. добавить `src/sync_primitives.rs` с native AtomicU64 и MIPS32 Mutex fallback;
2. перенести тест fallback/native в новый модуль;
3. сохранить `store::PortableAtomicU64` через `pub use`;
4. переключить только `platform.rs` на `crate::sync_primitives::PortableAtomicU64`;
5. разрешить прямой `AtomicU64` в CI MIPS32 guard только внутри `src/sync_primitives.rs`;
6. проверить full/light, Clippy, unit tests, MIPS32, musl и ARMv6/ARMv7.

### Границы

Никаких изменений роутера, Tachyon Core, DNS, WireGuard, firewall, маршрутизации, работающих сервисов, package promotion или deployment. Не заявлять измеримый выигрыш производительности без benchmark.

## P1 — PortableAtomicU64 neutral module (Beads hl4252bdf-yfv)

- [x] Повторно проверить актуальную qualification base и не использовать stale branch как основу.
- [x] Создать stacked branch `qualification/product-upstream-portable-atomic-20261204` от PR #37 HEAD.
- [x] Перенести wrapper/fallback и unit test в `src/sync_primitives.rs`.
- [x] Сохранить `store::PortableAtomicU64` compatibility re-export; оставить Ordering для AtomicBool.
- [x] Перевести platform на neutral module; обновить MIPS32 CI guard.
- [x] Проверить static invariants и открыть Draft PR #39: https://github.com/Joka-kun/tachyon/pull/39.
- [ ] Дождаться push CI run `47341290129` (на checkpoint pending).
- [ ] Дождаться ARM64 qualification в PR #37 run `47338054728`.
- [ ] После интеграции #37 перенести base #39 на общую qualification branch, проверить final diff и повторить CI.
- [ ] Не сливать без отдельного разрешения; роутер/Core не трогать.

### Checkpoint 2026-12-04 13:12 UTC

PR #39 HEAD `650c7f4e9b94f61b5f7dec4a8b11b606ddb30a62`, 5 files (+99/-85), Draft/mergeable. Push CI `47341290129` pending. PR #37 core CI PASS; ARM64 package qualification still in progress.

> **Канонический источник:** этот документ поддерживается в GitHub, каталог `docs/project/`, ветка Tachyon qualification/product. 
> **Архив:** одноимённая копия в ChatGPT Library `/VPN/Tachyon/` сохранена как снимок на дату миграции и больше не является рабочим источником.
> **История:** старые записи и checkpoint-ы ниже сохранены; самый новый checkpoint в конце документа имеет приоритет над более ранними статусами.


---

## GitHub source-of-truth migration — 2026-12-04

- Engineering documentation is being moved from the Library-only workflow into this repository under `docs/project/`.
- The active Tachyon 2.0 work base is `qualification/product-upstream-20261204`; repository default branch `main` has a separate history and is not a valid base for this work.
- Upstream `Dushnilin/tachyon` HEAD and fork mirror `Joka-kun/tachyon:2.0` are both `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Qualification compares to `2.0` as 90 commits ahead / 0 behind.
- PR #37 (geo boundary): open Draft, head `a4c70edd3d38c9c5a25a0e0ea3259a01a353f62f`, base `qualification/product-upstream-20261204`; not merged.
- PR #39 (PortableAtomicU64): open Draft, head `0d621397bb48c320729c2c2425e6456169ffbb9b`, base `qualification/product-upstream-architecture-20261204`; not merged.
- GitHub Actions run/status data for those exact current heads was not returned by the connected GitHub interface at this checkpoint. Treat CI for the exact current heads as **unverified**; older CI results do not qualify newer commits.
- No merge, product promotion, release, deployment, router change, Tachyon Core runtime change, DNS/WireGuard/firewall/routing change was performed as part of this documentation migration.


## Documentation migration PR #42 — 2026-12-04

- PR: https://github.com/Joka-kun/tachyon/pull/42
- Branch: `docs/project-source-of-truth-20261204`.
- Base: `qualification/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`.
- Scope: four new files under `docs/project/` and engineering-documentation links in root `README.md`.
- GitHub reports PR open, not merged, not Draft, and mergeable. Use the PR metadata for the live head SHA and current diff; those values change as these self-updating documents are revised.
- No runtime or router files changed. Do not merge automatically; merge remains a separate approval gate.

---

## 2026-12-04 13:32 UTC — актуальный checkpoint

### Источник истины и базовые ветки

- Upstream `Dushnilin/tachyon:main` и fork mirror `Joka-kun/tachyon:2.0` совпадают на `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Рабочая qualification base: `qualification/product-upstream-20261204` = `3820165767c77011d4fcd39957b8ed8322f09f80`.
- `product` не продвигается; `main` не используется как база этой линии.
- Каноническая документация ведётся в `docs/project/` на ветке `docs/project-source-of-truth-20261204`, PR #42. PR открыт, не слит; Library-копии — архив миграции, параллельно не обновлять.
- В PR #38 и stacked PR #41 пока присутствует отдельный root `ROADMAP.md`. Это дублирует канонический `docs/project/ROADMAP.md`; до слияния code PR нужно удалить root-дубликат либо заменить его короткой ссылкой на канонический файл.

### Проверенное состояние архитектурных PR

| PR | Ветка / текущий HEAD | Состояние и CI |
|---|---|---|
| #37 | `qualification/product-upstream-architecture-20261204` / `a4c70edd3d38c9c5a25a0e0ea3259a01a353f62f` | Open, Draft. CI `47338054728` SUCCESS на кодовом commit `62ffbc231ff40f88094e6c120c502767884e44e7`. Текущий HEAD — только автоматический `[skip ci]` commit с timestamp-only изменениями четырёх PO/POT-файлов. |
| #38 | `qualification/product-upstream-20261204-architecture-v1` / `a3bda6651f04f67ee0c92c2d8502b864543e34ad` | Open, Draft. CI `47339577809` SUCCESS на кодовом commit `7dd744b3664e6cf23135fd7375f0b74c10acddf3`. Текущий HEAD — только автоматический timestamp-only PO/POT commit. |
| #39 | `qualification/product-upstream-portable-atomic-20261204` / `0c3c692ccdfecd57941c09895a49e2955e0d82de` | Open, Draft, stacked поверх #37. Исправление rustfmt опубликовано в `a2ef3eadc942437035d60bbf3b34c5da9d38cfb9`; CI `47344422726` выполняется на этом кодовом commit. Текущий HEAD дополнен только автоматическим timestamp-only PO/POT commit. |
| #41 | `qualification/product-upstream-20261204-ubus-exit-country` / `2f3d7043a74b5cac2edb0d0190250ee1ac28c021` | Open, Draft, stacked поверх #38. CI `47342819973` выполняется; Frontend/Locale и ShellCheck/Packager PASS, Rust fmt/Clippy/tests/service prerequisites/musl/MIPS32 PASS; ARMv6/ARMv7 package build ещё выполняется. |
| #40 | — | Closed, duplicate of #41. |
| #42 | `docs/project-source-of-truth-20261204` / `19f2ce95d7651701021c4a2d300dd19f235fc4f1` | Documentation-only PR, open, not Draft, mergeable; reviews/threads отсутствуют. |

CI PASS относится только к указанным точным кодовым commits. Автоматические timestamp-only PO/POT commits помечены `[skip ci]`; не переносить результат на новые изменения кода.

### P0 — следующие действия

1. Дождаться завершения ARMv6/ARMv7 package build в #39 и #41.
2. Повторно проверить актуальные refs, CI run IDs и полный diff перед переводом PR из Draft.
3. Сохранить #39 и #41 stacked; не выполнять merge, promotion, release или deployment.
4. Устранить дублирование root `ROADMAP.md` и `docs/project/ROADMAP.md` до слияния code PR.
5. После квалификации #41 начать следующий узкий перенос из UBUS Bridge: UI/static assets/translations в `src/ubus_bridge/ui.rs`. Сначала зафиксировать call graph, внешние API entrypoints и тестовые зависимости; затем перемещать реализацию без переписывания.
6. Последующие границы — UBUS RPC/file operations, CLI/rulesets, Clash/metadata, telemetry/conntrack, firewall/DNS diagnostics и UCI persistence. Каждую выделять отдельно.

### Постоянные ограничения

- Tachyon Core не изменять.
- Не менять router runtime, DNS, WireGuard, firewall, маршрутизацию или production-конфигурацию.
- Никакой установки на роутер в рамках этой архитектурной серии.
- Не заявлять performance gain без воспроизводимого benchmark.
- Merge, product promotion, release и deployment остаются отдельными approval gates.

---

## 2026-12-04 — ревизия архитектурных веток и консолидация PR

### Итог

- Проверены ветки `qualification/product-upstream-20261204-architecture`, `codex/geo-boundary-qualification-20261204` и `qualification/product-upstream-20261204-architecture-clean`.
- Выбран существующий интеграционный кандидат `qualification/product-upstream-portable-atomic-20261204`: он содержит узкий geo extraction с итератором без промежуточного `Vec<char>` и перенос `PortableAtomicU64` в нейтральный `sync_primitives.rs`.
- PR #39 перенесён с stacked base на общую qualification base `qualification/product-upstream-20261204`. Текущий HEAD: `0c3c692ccdfecd57941c09895a49e2955e0d82de`; base: `3820165767c77011d4fcd39957b8ed8322f09f80`; compare: 13 commits ahead / 0 behind, 11 files (+304/-249). PR остаётся Draft, не слит.
- PR #37 закрыт как superseded/duplicate; его geo изменения уже входят в PR #39. Отдельно #37 не объединять.

### Отклонённые варианты

- `qualification/product-upstream-20261204-architecture`: отклонена как чрезмерно широкая граница модуля; в `geo.rs` попали XHTTP transport/parser helpers, не относящиеся к географии.
- `qualification/product-upstream-20261204-architecture-clean`: функционально дублирует выбранную реализацию, но сохраняет allocation через `Vec<char>` и добавляет корневой `ROADMAP.md`, дублирующий канонический `docs/project/ROADMAP.md`.
- `codex/geo-boundary-qualification-20261204`: полезный geo-only предшественник, уже включён в историю PR #39 через прежнюю ветку PR #37.
- Неиспользуемые ветки сохранены для истории; автоматическое удаление refs через доступный GitHub интерфейс не поддерживается. Не переписывать и не удалять их вручную без отдельного инструмента.

### CI checkpoint

- Workflow run [47344422726](https://github.com/Joka-kun/tachyon/actions/runs/47344422726) выполняется на кодовом commit `a2ef3eadc942437035d60bbf3b34c5da9d38cfb9`; финальный HEAD `0c3c692` отличается только временными заголовками четырёх сгенерированных PO/POT-файлов.
- На последней проверке PASS: rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 atomic guard, musl cross-checks, Frontend/Locale Sync, ShellCheck/Packager.
- ARMv6/ARMv7 release package build ещё выполнялся. До его завершения и полного CI PASS PR остаётся Draft.
- Предыдущий run `47341290129` завершился только на rustfmt; форматирование исправлено в `a2ef3ead`, повторный run прошёл этот этап.

### Следующий шаг

1. Дождаться завершения ARMv6/ARMv7 package build в run `47344422726` и перепроверить результат.
2. Проверить итоговый diff PR #39 на точном HEAD и оставить его Draft до полного CI PASS.
3. После квалификации отдельно обновить этот roadmap, PR #39 и инженерные заметки; merge, promotion, release и deployment не выполнять без отдельного согласования.

### Инварианты

Tachyon Core, router runtime, DNS, WireGuard, firewall, маршрутизация, production-конфигурация и работающий роутер не изменялись. Не выполнялись merge, release promotion, package install или deployment.

## Follow-up — закрытие дублирующего PR #38

- PR #38 закрыт как duplicate/superseded после проверки его полного diff: он повторял geo + `PortableAtomicU64` extraction и добавлял корневой `ROADMAP.md`, тогда как каноническая документация ведётся в `docs/project/`.
- PR #37 также закрыт как duplicate/superseded; обе реализации входят в единый PR #39.
- PR #41 оставлен открытым Draft как отдельный exit-country follow-up. Его base branch `qualification/product-upstream-20261204-architecture-v1` теперь устарела; не объединять PR #41 до переноса только exit-country изменений на актуальную qualification base после интеграции #39.
- Ветка PR #41 и её код не изменялись. Никаких merge, deployment, router/Core или network changes не выполнялось.

## CI update — 2026-12-04

Workflow run [47344422726](https://github.com/Joka-kun/tachyon/actions/runs/47344422726) advanced: ShellCheck/Packager, Frontend/Locale Sync and the full Rust Check/Test/Pure-Rust Audit are now **SUCCESS**. The Rust job also completed ARMv6/ARMv7 release package builds. The only remaining work is the separate **Qualified product ARM64 package** job: `Build package using existing packager` is running; exact package/ELF evidence binding and artifact upload are pending. PR #39 remains Draft until this ARM64 qualification completes and the exact diff is reviewed.

---

## 2026-12-04 13:50 UTC — UBUS UI boundary audit and latest CI

- PR #37 and #38 are closed as superseded. PR #39 is the consolidated geo + sync_primitives qualification PR; it remains open/Draft.
- PR #41 remains open/Draft on its old base branch `qualification/product-upstream-20261204-architecture-v1` (the base of closed #38). Its current code must not be merged as-is; after #39 ARM64 qualification passes, rebase/reapply only exit-country on the consolidated #39 head and rerun CI.
- PR #41 run `47342819973` is fully SUCCESS, including qualified ARM64 package. This result applies to current #41 code HEAD `2f3d7043a74b5cac2edb0d0190250ee1ac28c021` on its current base.
- PR #39 run `47344422726`: Rust, Frontend/Locale and ShellCheck/Packager jobs SUCCESS; the separate qualified ARM64 package job remains in progress at `Build package using existing packager`. Package/ELF evidence binding and artifact upload are pending.
- PR #42 remains open, not Draft, documentation-only. Current documentation branch HEAD: `c29df12e95c8164b6a0896623f2914ec967c0466`.

### Next implementation boundary — UI/static assets

The source-backed call graph is complete. After PR #39 qualifies and #41 is reapplied to its base, move the UI/static block to `src/ubus_bridge/ui.rs`: login HTML, LuCI shell, favicon, subview sanitization, translation PO/JS/ETag caches, static asset lookup and MIME mapping. Keep HTTP request handling, cache-control headers, conditional ETag handling and streaming in `api.rs`. Preserve the existing bridge API names with narrow re-exports. Keep shared `file_mtime_ns` in the parent bridge; do not duplicate it. Do not mix this extraction with UBUS RPC/file operations.

No merge, product promotion, release, deployment, router or Tachyon Core changes.

---

## 2026-12-04 13:53 UTC — следующий Beads task зарегистрирован

- Создана задача `hl4252bdf-mee`: **Tachyon architecture: extract UI/static assets and translations from UBUS Bridge**.
- Статус: `open`, priority 2.
- Dependency: `hl4252bdf-mee` depends on `hl4252bdf-yfv` (PortableAtomicU64 / consolidated PR #39).
- Не начинать до завершения ARM64 qualification PR #39 и переноса/requalification exit-country PR #41 на актуальную base #39.
- Scope: UI/login/LuCI shell/favicon, subview sanitization, translation PO/JS/ETag, static asset resolution and MIME mapping. HTTP transport/cache headers/304/streaming remain in `api.rs`; shared `file_mtime_ns` remains in parent bridge.



---

## Checkpoint 2026-12-04 13:56 UTC — router-local import, CI and next integration boundary

### Текущая топология
- Upstream `Dushnilin/tachyon:main` и fork mirror `Joka-kun/tachyon:2.0` совпадают на `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Qualification `qualification/product-upstream-20261204` остаётся на базе `3820165767c77011d4fcd39957b8ed8322f09f80`, 90 commits ahead / 0 behind `2.0`.
- `2.0` — чистое upstream-зеркало. `product` не продвигать.
- Документация ведётся в PR #42, ветка `docs/project-source-of-truth-20261204`; текущий HEAD на момент checkpoint: `83a95ac644500a2ea4f89613f0bcbdd67e64ba22`. PR открыт, не Draft, mergeable, не слит.

### P0 — PR #43: завершить квалификацию router-local import
- PR: https://github.com/Joka-kun/tachyon/pull/43
- Branch: `qualification/product-upstream-router-local-import-20261204`.
- Base: `qualification/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`.
- Current HEAD: `8902bb3e51350f11107d47da24e9086e2fe02248`; 8 commits, 21 files, +2660/-851. PR остаётся Draft.
- Workflow run `47346915545` выполняется на code HEAD `114c5bf8b911cc572961aed65faefb3728a33e49`; последующий `8902bb3` — автоматический `[skip ci]` commit синхронизации generated frontend/locales.
- Frontend CI & Locale Sync — SUCCESS; ShellCheck & Packager Check — SUCCESS; Rust Check/Test/Pure-Rust Audit — IN_PROGRESS на ARMv6/ARMv7 package step. Полная квалификация PR #43 ещё не завершена; ARM64 job пока не подтверждён.
- TypeScript source `fe-app-tachyon/src/views/settings.ts` имеет четыре независимых visibility entries: `tachyon`, `tachyon_core`, `torrserver`, `openwrt`; все `defaultVisible: true`, `fixed: false`.
- Generated LuCI `settings.js` синхронизирован и содержит те же четыре entries; blob SHA `5f0a490e5b97b1a0bc6533cdbb4b68ef44edc8b1`. TypeScript source blob SHA `44f89e69c4c6659367e43c147a336004c9711d5f`.
- Не переводить PR из Draft и не сливать до полного CI, проверки точного diff и package boundary.

### P0 — PR #39: consolidated geo + sync_primitives
- PR #39: Open, Ready for review (не Draft), base — актуальная qualification; HEAD `0c3c692ccdfecd57941c09895a49e2955e0d82de`.
- Run `47344422726` завершился SUCCESS: ShellCheck/Packager, Frontend/Locale, Rust Check/Test/Pure-Rust Audit и Qualified product ARM64 package — все 4 jobs PASS.
- Run относится к code commit `a2ef3eadc942437035d60bbf3b34c5da9d38cfb9`; текущий HEAD `0c3c692` содержит только timestamp-only PO/POT metadata commit поверх проверенного code commit.
- PR не слит. Требуется отдельное review/approval; не выполнять merge автоматически.

### P1 — PR #41: exit-country extraction
- PR #41 остаётся Open/Draft, HEAD `2f3d7043a74b5cac2edb0d0190250ee1ac28c021`.
- Run `47342819973` завершился SUCCESS (4/4 jobs), включая ARM64 package.
- Base всё ещё `qualification/product-upstream-20261204-architecture-v1`, то есть branch закрытого PR #38. PR #38 закрыт как superseded; его комментарий требует после квалификации #39 перенести только exit-country изменения на актуальную базу.
- Не сливать #41 с устаревшей base. Следующий безопасный шаг — reapply только exit-country diff поверх #39/актуальной qualification, затем полный CI.

### P1 — импортированный UI: что можно и нельзя делать
- `openwrt/router-local/` — точный source bundle для аудита; не готовый пакет и не разрешение на установку.
- `build.sh` и `tools/build_openwrt_pkg.py` не ссылаются на `openwrt/router-local`; эти файлы не входят в APK/IPK payload.
- UI firmware card получает `board_name` и `release.target` через RPC `system.board`, выбирает catalog только по точной паре board+target; fallback на другую плату отсутствует.
- Firmware install action в UI заблокирован ранним `return`; reference backend при этом содержит активный `firmware-upgrade` handler/worker и жёсткий адрес `192.168.2.1`. Backend/init/hook остаются reference-only.
- TorrServer UI вызывает отдельный `/cgi-bin/tachyon-torrserver-manager` endpoint; он не входит в пакет и не может быть интегрирован отдельно от проверенного API/backend.
- Legacy hook использует отсутствующие в текущем upstream dashboard/notification anchors и содержит отдельный патч native Core version picker. Не копировать hook целиком и не патчить Core.
- Следующая реализация должна быть отдельным узким port: текущие LuCI entrypoints, явный API contract, board/target fixtures, read-only firmware check, без flash и без host-specific backend.

### Home Lab source admission
- AI-Dev project `VPN`: index freshness остаётся `HOLD_INVALID_INDEX_RECEIPT`; index metadata показывает baseline `f377450fb2f0967d4e1a9c84fe2522a9a1862694`, committed index snapshot `216afde37c427e147130c2f595be52d876be6fdb`, но admission receipt не признан валидным.
- Local worktree: branch `main`, HEAD `0f4e53e3d55ff95dcfc3c67b5c7f485ef00c244a`; изменены `openwrt/ROADMAP.md`, `openwrt/STATUS.md`, 27 untracked entries.
- Не писать в этот worktree, не очищать и не принимать его файлы автоматически. Сначала восстановить admission/index и сверить preimages.

### Неизменяемые ограничения
- Tachyon Core, router runtime, DNS, WireGuard, firewall, маршрутизация и production-конфигурация не изменяются.
- Никакой установки, sysupgrade, firmware flash или reboot.
- Не merge, не release, не product promotion и не deployment без отдельного разрешения.


---

## CI update — PR #43, 2026-12-04 13:59 UTC

Run `47346915545` advanced on source code commit `114c5bf8b911cc572961aed65faefb3728a33e49`; PR branch HEAD is `8902bb3e51350f11107d47da24e9086e2fe02248`. The latter is the workflow-generated `[skip ci]` locale timestamp sync commit. Rust Check/Test/Pure-Rust Audit, Frontend CI & Locale Sync and ShellCheck & Packager Check are now SUCCESS. The separate Qualified product ARM64 package job has started: exact source identity/native architecture verification PASS; `Build package using existing packager` is IN_PROGRESS; package/ELF evidence binding and artifact upload are pending. Keep PR #43 Draft until the ARM64 job completes and the exact diff is reviewed.


---

## 2026-12-04 14:05 UTC — architecture continuation / PR #44

### Consolidated parent PR #39

- PR #37 is closed, not merged; its geo-boundary work is consolidated into PR #39. PR #38 is also closed, not merged.
- PR #39 remains open Draft and mergeable against `qualification/product-upstream-20261204`; current head `0c3c692ccdfecd57941c09895a49e2955e0d82de`.
- CI run `47344422726` completed SUCCESS across Rust formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit, MIPS32, musl, ARMv6/ARMv7, Frontend/Locale, ShellCheck/Packager and the qualified ARM64 package job.
- Qualified ARM64 artifact: `product-openwrt-aarch64-2.0.0-ci-a2ef3eadc942437035d60bbf3b34c5da9d38cfb9`, artifact ID `15848391345`, 8,351,597 bytes. Its embedded source identity is the code commit `a2ef3eadc942437035d60bbf3b34c5da9d38cfb9`; the current PR head `0c3c692` adds only the four generated PO/POT timestamp-header updates.
- PR #39 is not merged and no package was deployed.

### New architecture extraction — Beads `hl4252bdf-gxe`, PR #44

- Branch: `qualification/product-upstream-diagnostics-boundary-20261204`.
- PR: https://github.com/Joka-kun/tachyon/pull/44, open Draft, mergeable; base is the current PR #39 branch at `0c3c692ccdfecd57941c09895a49e2955e0d82de`.
- Current PR #44 head: `53a645bb5ef660abc680cc0b9676683fb37580c9`. The code-fix commit is `a7dd56fd2fcec7706262a60d407f662321284043`; the later head commit is generated locale timestamp metadata only.
- Code diff: `src/core_mgr.rs`, `src/diagnostics.rs`, new `src/dns_packet.rs`, `src/main.rs`, `src/updater.rs`, `src/ubus_bridge.rs`. Four additional PO/POT files currently contain timestamp-only generated metadata changes.
- Static checks: zero `crate::diagnostics` references in `core_mgr.rs`; zero `crate::diagnostics` references in `updater.rs`; DNS packet helpers are owned by `dns_packet.rs`; list path policy is owned by `updater.rs`; scheduler directly calls `updater::run_list_updates_if_due`.
- CI history: `47347961706` failed formatting and was corrected; `47348428419` passed formatting but failed compilation on two missed `ubus_bridge.rs` call sites. Those call sites were corrected in `a7dd56f`. Latest run `47348826446`: ShellCheck/Packager PASS, Frontend/Locale PASS, Rust unit tests IN_PROGRESS at last check. Do not mark the PR ready until all jobs, including package qualification if scheduled, pass on the final code head.

### PR #41 sequencing and next work

- PR #41 (exit-country extraction) remains open Draft, but its base is the closed #38 branch. Its prior CI `47342819973` passed, but that result does not qualify a reapplication onto the current branch.
- PR #45 already re-applies the exit-country extraction onto the current consolidated PR #39 base as a sibling of PR #44; do not create another reapplication. Keep the existing CI improvement from #41 that ignores timestamp-only POT/PO metadata differences.
- The UI/static assets extraction task `hl4252bdf-mee` remains blocked by both `hl4252bdf-gxe` and `hl4252bdf-vd2`; do not start it before both sibling PRs are qualified and integrated.
- No merge, promotion, release, deployment, router, Tachyon Core runtime, DNS policy, WireGuard, firewall, routing or production configuration changes.



---

## Latest checkpoint — 2026-12-04 14:06 UTC — consolidated architecture stack

### Repository topology
- Upstream `Dushnilin/tachyon:main` and fork mirror `Joka-kun/tachyon:2.0` remain identical at `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Qualification base remains `qualification/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`, 90 commits ahead / 0 behind `2.0`.
- `product` remains divergent from upstream (79 ahead / 143 behind); do not promote it.
- Documentation remains canonical under `docs/project/` in PR #42. PR #42 is open, non-Draft, documentation-only, mergeable and not merged; this checkpoint updates that branch.

### Active PR / CI matrix
| PR | State / base | Code head | Latest verified CI |
|---|---|---|---|
| #39 | Open, Ready for review; qualification base | `0c3c692ccdfecd57941c09895a49e2955e0d82de` | Run `47344422726`: all 4 jobs SUCCESS, including qualified ARM64 package. Not merged. |
| #44 | Open Draft; stacked on #39 | `a7dd56fd2fcec7706262a60d407f662321284043` (branch HEAD `53a645bb5ef660abc680cc0b9676683fb37580c9` adds timestamp-only PO/POT metadata) | Run `47348826446`: ShellCheck/Packager and Frontend/Locale SUCCESS; Rust job passed fmt, Clippy, unit tests, service prerequisites, Pure-Rust audit, MIPS32 and musl; ARMv6/ARMv7 packaging IN_PROGRESS. ARM64 is gated on Rust job completion. |
| #45 | Open Draft; stacked on #39 | `0cdb2421a4accf828c6aadf9db2a1a063c2125b4` | Run `47348663102`: ShellCheck/Packager and Frontend/Locale SUCCESS; Rust job IN_PROGRESS at ARMv6/ARMv7 package build. ARM64 qualification pending. |
| #43 | Open Draft; qualification base | `114c5bf8b911cc572961aed65faefb3728a33e49` (branch HEAD `8902bb3e51350f11107d47da24e9086e2fe02248` is timestamp-only generated metadata) | Run `47346915545`: Rust, Frontend/Locale and ShellCheck/Packager SUCCESS; qualified ARM64 package build IN_PROGRESS, artifact/evidence binding pending. |
| #41 | Open Draft; stale base from closed #38 | `2f3d7043a74b5cac2edb0d0190250ee1ac28c021` | Historical run `47342819973` passed, but does not qualify the reapplication. Superseded by PR #45; do not merge #41. |
| #42 | Open, non-Draft, documentation-only | Updated by this checkpoint | No runtime or router code changes. |
| #37 / #38 / #40 | Closed, not merged | — | Historical duplicates / superseded branches. |

### Beads dependency graph
- `hl4252bdf-yfv`: PortableAtomicU64 / consolidated PR #39; remains in progress pending review/integration.
- `hl4252bdf-gxe`: remove `core_mgr/updater -> diagnostics`; in progress, PR #44; depends on `gxe`.
- `hl4252bdf-vd2`: reapply exit-country extraction to consolidated base; open, PR #45; depends on `gxe`.
- `hl4252bdf-mee`: UI/static assets and translations extraction; open and blocked by `vd2`, which depends on `gxe` (and transitively `yfv`). Do not start before PRs #44 and #45 pass and their stack is reviewed.

### P0 — finish current qualifications
1. Complete PR #44 full CI, including ARMv6/ARMv7 and qualified ARM64 package; review the final diff on the exact code head.
2. Complete PR #45 full CI, including ARMv6/ARMv7 and qualified ARM64 package; verify the preserved HTTP/JSON contract and cache invariants.
3. Complete PR #43's qualified ARM64 package build, bind exact package/ELF evidence and review that router-local reference sources remain outside APK/IPK payload.
4. Keep PR #41 as superseded; close it only after PR #45 is fully qualified and reviewed.
5. No merge, product promotion, release, deployment or router operation without separate approval.

### Next architecture boundary
After PR #39/#44/#45 have passed exact-head qualification and the stack is reviewed, continue with `hl4252bdf-mee`: extract only UBUS Bridge UI/static assets/translations into `src/ubus_bridge/ui.rs`. Keep HTTP transport, response/cache-control/304 handling and streaming in `api.rs`; retain narrow bridge re-exports and shared `file_mtime_ns`. Do not combine with RPC/file operations.

### Safety invariants
Tachyon Core, router runtime, DNS policy, WireGuard, firewall, routing and production configuration remain unchanged. No install, restart, reboot, firmware action, merge or deployment was performed.


### Follow-up checkpoint — 2026-12-04 14:07 UTC

- PR #44 latest CI run `47348826446`: formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit and MIPS32 checks have passed; ShellCheck/Packager and Frontend/Locale passed. ARMv6/ARMv7 package build is still in progress. ARM64 qualification/artifact for PR #44 is not yet confirmed. Keep Draft.
- Existing Beads task `hl4252bdf-vd2` tracks PR #45, an exit-country reapplication on the consolidated PR #39 base. PR #45 is a sibling of PR #44, not stacked on it.
- Dependency graph: `hl4252bdf-yfv` (consolidated PR #39) is the parent for two sibling PRs: `hl4252bdf-gxe` (PR #44) and `hl4252bdf-vd2` (PR #45). UBUS UI/static assets task `hl4252bdf-mee` depends on both.
- PR #41's old branch is based on closed #38; its earlier CI success is not a qualification of the reapplication. Reapply only the source module extraction and timestamp-only locale CI fix after PR #44 CI is green. Do not copy root ROADMAP.md or docs/ubus-bridge-architecture.md into the PR; keep engineering documentation under docs/project/.
- No merges, release promotion, deployment, router or Tachyon Core runtime/config/network changes.


### Correction — PR #45 already exists (2026-12-04 14:10 UTC)

- Canonical exit-country reapplication is Beads `hl4252bdf-vd2` / PR #45, not a new task. PR #45 is open Draft/mergeable, head `0cdb2421a4accf828c6aadf9db2a1a063c2125b4`, based on PR #39 head `0c3c692ccdfecd57941c09895a49e2955e0d82de`.
- PR #45 diff: `.github/workflows/ci.yml`, `docs/ubus-bridge-architecture.md`, `src/ubus_bridge.rs`, `src/ubus_bridge/exit_country.rs`; +749/-638. CI run `47348663102`: ShellCheck/Packager and Frontend/Locale PASS; Rust job at ARMv6/ARMv7 packaging at last check; ARM64 pending.
- PR #45 is a sibling of PR #44; both target PR #39. PR #41 remains the old-base predecessor and must not be merged.
- `hl4252bdf-mee` depends on both `hl4252bdf-gxe` and `hl4252bdf-vd2`. Accidental duplicate `hl4252bdf-hot` was closed and removed from the dependency graph.


## Архитектурная ревизия с нуля — 2026-12-04 (после checkpoint 14:10 UTC)

Проверено непосредственно через GitHub API: upstream main и зеркало 2.0 совпадают на `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`. Fork main = `dc2f08a1e26bd716f75df4baad090f338a276c05`; compare upstream main...fork main возвращает 404 No common ancestor. Не считать README старого main описанием Rust 2.0. Источник ревизии — qualification ветки с exact SHA.

- PR #39: open/ready/mergeable, head `0c3c692ccdfecd57941c09895a49e2955e0d82de`, run 47344422726 completed SUCCESS на code commit `a2ef3eadc942437035d60bbf3b34c5da9d38cfb9`.
- PR #44: open Draft, run 47348826446 in_progress на `a7dd56fd2fcec7706262a60d407f662321284043`; #45 open Draft, run 47348663102 in_progress на `0cdb2421a4accf828c6aadf9db2a1a063c2125b4`. Оба остаются sibling branches.
- PR #43 run 47346915545 **completed SUCCESS** на `114c5bf8b911cc572961aed65faefb3728a33e49`; PR body содержит SHA256 и описание инспекции APK/IPK. Снимки router-local — reference-only; не активировать backend.
- PR #46 CLOSED без merge: UI extraction преждевременна; не использовать закрытый draft как основание. #41 остаётся старым predecessor #45.
- Home Lab VPN index: HOLD_INVALID_INDEX_RECEIPT; не обходить admission gate.

### Целевая гипотеза и решение build/adopt

Сохранить оригинальный Tachyon Core и один Rust-бинарник оркестратора. На квалифицированной ветке #39 прочитаны Cargo.toml и src/sync_primitives.rs: 9 прямых зависимостей, full/light feature set, 3 операции PortableAtomicU64 (load/store/fetch_add), std AtomicU64 и Mutex fallback с тестом wraparound. Сравнить готовый portable-atomic (https://docs.rs/portable-atomic/latest/portable_atomic/) с существующим небольшим std-only wrapper. Предварительное решение: оставить wrapper в нейтральном модуле, пока реальный MIPS32 build, размер бинарника, семантика памяти и benchmark не докажут преимущество новой зависимости. Не вводить новый runtime ради модульности.

Три варианты: A — минимальный upstream delta и внутренние модули (рекомендован для проверки); B — замена конкретных вторичных механизмов штатными OpenWrt procd/ubus/UCI и APK/IPK (только после проверки контрактов); C — отдельные процессы для UI/диагностики/обновлений (отклонён по умолчанию: больше IPC, памяти и lifecycle, выгода не измерена). Источник штатного service lifecycle: https://github.com/openwrt/procd/blob/main/README.md. Не заменять Core или сетевые алгоритмы.

### Следующий проход (без параллельного редактирования bridge)
1. Проверить завершение CI #44/#45 и артефакты exact source SHA. После отдельного разрешения интегрировать #39, затем #44, повторно проверить #45 на новой базе. 
2. После интеграции провести source-based inventory входов/выходов UBUS/CLI/API, UCI/JSON state ownership и package hooks; использовать готовые OpenWrt механизмы вместо дубликатов только при эквивалентности поведения. Не начинать #46 повторно до снятия зависимостей Beads.
3. Для каждого кандидата сравнить golden JSON/UCI fixtures, clean install/upgrade/rollback, cross-target builds (ARM64/ARMv7/MIPS32), число процессов/зависимостей, RSS/PSS, размер APK/IPK, cold start и задержки API. Не заявлять выигрыша до измерений.
4. Для UI, TorrServer и обновлений составить contract matrix; не переносить IP конкретного роутера, legacy hook, board-specific файлы в пакет. Сначала нативные package-manager lifecycle и обнаружение возможностей.
5. Свернуть устаревшие повторяющиеся записи в читаемый текущий статус с сохранением Git history после согласования; не плодить новые roadmap файлы.

В этом проходе сделана ревизия исходников и документации, а не новая реализация. Router/Core/production, merge, release и deployment не затронуты.


2026-12-04 14:13 UTC: Beads canonical-task reconciliation: `hl4252bdf-vd2` is the canonical task for PR #45 and depends on `hl4252bdf-gxe`; `hl4252bdf-hot` is closed as its duplicate. UI task `hl4252bdf-mee` remains blocked by `vd2` (transitively by `gxe` and `yfv`).


### Архитектурный checkpoint — 2026-12-04 14:13 UTC

- Проверены GitHub refs: upstream main = fork 2.0 = 0d3109340aad4ccbbce6602b6c9bac3f1a555e13; integration/product-upstream-20261204 = 3820165767c77011d4fcd39957b8ed8322f09f80 (90 ahead / 0 behind, 12 изменённых файлов по compare). Fork main dc2f08a1e26bd716f75df4baad090f338a276c05 содержит legacy ucode; cross-fork compare вернул No common ancestor. Не использовать main как Rust baseline и не переписывать историю.
- CI PR #43 run 47346915545, source head 114c5bf8b911cc572961aed65faefb3728a33e49: completed SUCCESS; все четыре jobs (Rust, Frontend, ShellCheck, Qualified product ARM64 package) SUCCESS. Проверка содержимого артефакта и привязка ELF/metadata ещё нужны. PR #44 run 47348826446 и PR #45 run 47348663102 всё ещё in_progress на момент проверки.
- Новый Beads hl4252bdf-2is8: проверить Full/Light asset identity и locked builds. Координировать с hl4252bdf-bgp; не менять production. Основной архитектурный путь #39 → #44/#45 → hl4252bdf-mee остаётся прежним.


---

## 2026-12-04 14:14 UTC — first-principles reassessment / ready-made solutions

### Проверенные факты
- Upstream `Dushnilin/tachyon:main` и fork `2.0` идентичны на `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`. Fork `main` (`dc2f08a1e26bd716f75df4baad090f338a276c05`) не имеет общего предка с upstream; содержит legacy ucode, а не актуальный Rust control plane. Integration и qualification base совпадают на `3820165767c77011d4fcd39957b8ed8322f09f80` (+90/-0). Не менять default branch или переписывать историю.
- Проверены Cargo.toml, src/main.rs, src/platform.rs, openwrt/tachyon.init, frontend package.json, package builder и tests по исходным файлам. Runtime: один Rust daemon и официальный отдельный Core; Cargo features full/light уже существуют. Не вводить новые демоны, плагины или альтернативные ядра.
- PR #39: 4/4 CI PASS, ready, not merged. PR #44: Rust дошёл до post-cache, ShellCheck/Packager и Frontend/Locale SUCCESS, ARM64 ещё не подтверждён. PR #45: первые 3 jobs SUCCESS, ARM64 build IN_PROGRESS. PR #43: все 4 jobs SUCCESS, включая ARM64 (run 47346915545); остаётся review точного payload и универсальности UI, не выпускать из Draft автоматически. PR #41 superseded; PR #42 canonical docs.
- Home Lab VPN checkout dirty, admission/index HOLD_INVALID_INDEX_RECEIPT. Не писать в локальный checkout.

### Build vs adopt — исследовательский backlog
- **P1 / Beads hl4252bdf-jtiy (open)**: сравнить текущий 1095-строчный Python packager с официальным OpenWrt SDK package recipe / штатным APK/IPK tooling. Текущий builder сам реализует архивные форматы, lifecycle hooks, ABI validation и packaging manifest. Не заменять до сравнительного CI на одном exact ELF: payload, mode, ABI, dependencies, install/upgrade/uninstall, enabled/disabled preservation, config migration, rollback, determinism, signatures, CI cost. Сначала эксперимент без изменения runtime. Source: https://github.com/openwrt/openwrt/blob/main/package/Makefile ; SDK wiki при прямом открытии недоступен.
- **P2**: firmware UI — предпочесть штатные Attended Sysupgrade / owut при наличии и совместимости конкретного target; только read-only discovery, явная board/target validation, без автоматического flash или отдельного firmware worker. Источник: https://github.com/openwrt/asu . Router-local reference остаётся вне payload, пока не доказана универсальность.
- **P2**: PortableAtomicU64 в #39 — 93 строки, std native atomic + Mutex fallback, без новой dependency; сравнить с https://docs.rs/portable-atomic/latest/portable_atomic/ только если появится измеримый выигрыш. Не блокировать уже квалифицированный PR из-за гипотетической замены.
- **P2**: оставить существующий procd lifecycle и full/light feature gating; доказать необходимость каждого собственного watchdog/compatibility path до удаления; не переносить сетевую политику в новые сервисы.

### Следующий шаг
Сначала завершить квалификацию #44/#45 и review #43, затем согласовать интеграцию #39. Параллельное isolated build-vs-adopt исследование jtiy разрешено без production modifications; готовность к замене packager не установлена. Никаких merge, deployment, release, router/Core changes. Performance claims отсутствуют.


---

## Critical CI finding — ARM64 artifact provenance (2026-12-04 14:14 UTC)

### Independent artifact check
- Downloaded and unpacked PR #43 artifact `15849572187`.
- Artifact ZIP `SHA256SUMS` verified. APK and IPK payloads are structurally valid, AArch64 ELF, and contain the four visibility toggles.
- Both package payloads contain the same `usr/bin/tachyon` binary: SHA256 `40a84b3097896bce596db9aaec6234409ed97c8e007bc9698dde96ccf7a3cdfb`, size 5,140,216 bytes.
- Artifact `build-info.txt` reported `binary_sha256=08e7ab9073ce8569cb75d440e7154aba46e1c3da8e53d580cd3c2fe0b7094187`, which does not match the binary inside either package.
- Artifact name included source commit `114c5bf8...`, while `build-info.source_commit` reported `8902bb3e...`. Do not treat the artifact as deployment-qualified.

### Root cause
- `build.sh` defaults to `TACHYON_EDITIONS="full light"` and builds both editions for the same target path.
- The package builder correctly copies the full binary into the full APK/IPK, then the light build overwrites `target/aarch64-unknown-linux-musl/release/tachyon`.
- The workflow subsequently hashed/readelf'd that final target path, so metadata described the light binary while the artifact contained the full binary.
- The workflow also named the artifact with event `github.sha`, while the ARM64 job checks out the latest exact branch HEAD after generated frontend sync.

### Fix tracked in PR #47
- PR: https://github.com/Joka-kun/tachyon/pull/47
- Branch: `qualification/product-upstream-arm64-package-payload-binding-20261204`; base current qualification.
- Current HEAD: `720f2648c7f9d13722ba48c46922a749d28fa7b7`; one workflow file changed; PR Draft, mergeable.
- Run `47351639659`: ShellCheck/Packager PASS; Rust and Frontend jobs IN_PROGRESS; ARM64 qualification waits on these jobs.
- Fix sets `TACHYON_EDITIONS=full`, captures the exact checkout SHA for the artifact name, extracts `usr/bin/tachyon` from APK and IPK, compares both payloads with each other and the source target binary, and derives hash/ELF evidence from the packaged binary.
- Keep PR #47 Draft until the new artifact's source SHA, package SHA, ELF evidence and checksums all agree.

### Consequence for PR #43
PR #43 source changes and its CI checks passed, but artifact `15849572187` has incorrect binary provenance metadata. Do not install or distribute it. After PR #47's workflow fix is integrated, rerun ARM64 qualification on PR #43's exact branch HEAD so the artifact includes the four visibility toggles and correctly bound metadata.


## 2026-12-04 — следующий архитектурный checkpoint: неизменяемый CI source

- PR #45 run [47348663102](https://github.com/Joka-kun/tachyon/actions/runs/47348663102) completed SUCCESS, все 4 jobs; source `0cdb2421a4accf828c6aadf9db2a1a063c2125b4`. Это подтверждает workflow, но не заменяет проверку корректности payload metadata после обнаружения #47.
- PR #44 run 47348826446 in_progress на последней проверке; #39 ready/unmerged; #43 artifact metadata требует повторной qualification после #47.
- PR #47 / Beads `hl4252bdf-bgp`: fixes full/light payload hash and immutable package source. Canonical head на последней проверке `4c5e377e3ad0997e3a6b0aa1baccc57d21a8831f`. Frontend validates original GITHUB_SHA, stages explicit generated assets, exports exact commit as job output; ARM64 job checks out that SHA, not mutable branch HEAD. Full CI и независимая проверка APK/IPK evidence обязательны.
- В этом проходе независимо реализован вариант PR #49 (`19df79026ee1deea03cfc5a877be0ce8fa0db5ae`) с дополнительной проверкой direct parent и allowlist. Локальный изолированный Git fixture 5/5 PASS: exact source, generated direct child, rejection of second generation, rejection of Rust source changes, pinned SHA unaffected by later branch commits. Параллельно #47 получил основное исправление; #49 CLOSED without merge как дубликат, не интегрировать. Дополнительный guard оценивать после #47 CI, не вводить лишнее.
- PR #48 — отдельный draft MASQUE extraction на базе #39; не дублировать. Проверить Rust/API compatibility и отсутствие новых зависимостей по exact source.
- Следующие gates: #47 полный CI, извлечь usr/bin/tachyon из обоих пакетов и сравнить с metadata и SHA имени artifact, затем перенести canonical fix на актуальные qualification ветки с повторным CI. Не считать старые artifact hashes пригодными для установки без проверки. После интеграции #39/#44/#45 вернуться к единственному UCI/JSON state owner и UI extraction; не создавать параллельный bridge diff.
- Beads hl4252bdf-bgp обновлён. No merge, no deployment, no production router/Core changes.


---

## Final CI checkpoint — 2026-12-04 14:15 UTC

### Consolidated parent PR #39

- PR #39 is open, Ready for review, mergeable, not merged; head `0c3c692ccdfecd57941c09895a49e2955e0d82de`.
- CI run `47344422726` fully SUCCESS, including qualified ARM64 package.
- ARM64 artifact: `product-openwrt-aarch64-2.0.0-ci-a2ef3eadc942437035d60bbf3b34c5da9d38cfb9`, artifact ID `15848391345`, 8,351,597 bytes; source-bearing code commit `a2ef3eadc942437035d60bbf3b34c5da9d38cfb9`. Current head adds only four generated PO/POT timestamp-header updates.

### CoreManager / Diagnostics boundary — PR #44

- PR #44 is open, Ready for review, mergeable, not merged; branch `qualification/product-upstream-diagnostics-boundary-20261204`, head `53a645bb5ef660abc680cc0b9676683fb37580c9`, base PR #39 head `0c3c692ccdfecd57941c09895a49e2955e0d82de`.
- Source-bearing code commit: `a7dd56fd2fcec7706262a60d407f662321284043`. Current head differs only by timestamp headers in four generated PO/POT files.
- CI run `47348826446` fully SUCCESS: formatting, Clippy, tests, service prerequisites, Pure-Rust audit, MIPS32, musl, ARMv6/ARMv7, Frontend/Locale, ShellCheck/Packager and Qualified product ARM64 package.
- ARM64 artifact: `product-openwrt-aarch64-2.0.0-ci-a7dd56fd2fcec7706262a60d407f662321284043`, artifact ID `15850599819`, 8,351,478 bytes; generated frontend artifact ID `15850260873`, 959 bytes.
- Diff: six source files plus four timestamp-only generated PO/POT files; +200/-199. No review threads. No merge/deployment.

### Exit-country extraction — PR #45

- PR #45 is open, Ready for review, mergeable, not merged; branch `qualification/product-upstream-20261204-ubus-exit-country-v2`, head `0cdb2421a4accf828c6aadf9db2a1a063c2125b4`, based on the same PR #39 head.
- Diff: four files, +749/-638: CI timestamp-only locale filter, dedicated `src/ubus_bridge/exit_country.rs`, facade update in `src/ubus_bridge.rs`, and `docs/ubus-bridge-architecture.md`.
- CI run `47348663102` fully SUCCESS, including qualified ARM64 package. Review threads: 0.
- ARM64 artifact: `product-openwrt-aarch64-2.0.0-ci-0cdb2421a4accf828c6aadf9db2a1a063c2125b4`, artifact ID `15850616830`, 8,351,684 bytes; generated frontend artifact ID `15850405519`, 961 bytes.
- PR #44 and #45 are sibling branches off PR #39 and modify separate functional regions of `ubus_bridge.rs`. Review both before integrating; recheck the second branch against the updated qualification head after the first integration.

### Documentation and superseded PRs

- Documentation PR #42 is open, Ready for review, mergeable, not merged. It contains the canonical engineering docs under `docs/project/` and root README links.
- PR #37, #38, #41 and #46 are closed unmerged/superseded; do not merge or reuse their stale branches. PR #45 is the current exit-country reapplication.
- UBUS UI/static-assets extraction remains blocked until PR #44 and #45 are reviewed and integrated. PR #46 was an unqualified scratch candidate and must not be reused; re-audit and create a fresh branch after the two current PRs land.
- No merges, product promotion, release, deployment, router/Tachyon Core runtime, DNS policy, WireGuard, firewall, routing or production configuration changes.


### 2026-12-04 14:19 UTC — Full/Light build contract

- PR #44 CI 47348826446 on a7dd56fd2fcec7706262a60d407f662321284043 and PR #45 CI 47348663102 on 0cdb2421a4accf828c6aadf9db2a1a063c2125b4: completed SUCCESS, all four jobs. This does not resolve the earlier package provenance issue; requalify exact artifacts after #47.
- PR #47 latest observed run 47352267611 on 4c5e377e3ad0997e3a6b0aa1baccc57d21a8831f in progress; parent branch subsequently advanced. Earlier 47351639659 cancelled. Keep old #43 artifact HOLD.
- Beads hl4252bdf-2is8: new Draft PR #50 https://github.com/Joka-kun/tachyon/pull/50, source 8ed7b5125b6d9d99b53a10e27a6019f1489341f5, stacked on #47. Changes only build.sh, .github/workflows/ci.yml, tools/test_openwrt_pkg.py. build.sh now validates selected edition assets before Cargo, rejects missing Light or server.js/parental.js in Light, removes fallback to Full, requires --locked. CI Rust job consumes frontend artifact generated once by existing frontend job; scheduling now serializes Rust behind frontend, trade-off to revisit if CI latency matters. No new dependencies/services.
- Regression tests use fake Cargo: missing Light and stale Full-only files fail before compilation; valid Full/Light pass correct feature arguments and --locked. CI 47352386818 ShellCheck & Packager Check SUCCESS, including Python package tests; frontend in progress at last observation. Current branch observed 01a06a20c365b4eb67b0694b80b596a3436e6024. Additional duplicate --locked guard attempted but GitHub returned GraphQL error; inspect branch before retrying. Actual package Full/Light parity, merged-stack CI, metadata and resource benchmarks remain pending. #47 parent advanced, reconcile before integration; no PR merge or deployment.
- Existing architecture work remains #39 then #44/#45, UI extraction hl4252bdf-mee after prerequisites. No Core, router, DNS, firewall or production changes. Update this checkpoint in next request.


### 2026-12-04 — Beads jtiy / native IPK proof

- #44 run 47348826446 and #45 run 47348663102: all four jobs SUCCESS; do not promote artifacts until #47 metadata fix and exact-head requalification.
- Executed verified OpenWrt 24.10 scripts/ipkg-build (blob 6abcc588322dca15ad4070af1aea7b4a4e022c42) twice with SOURCE_DATE_EPOCH=0 against synthetic inert fixture. Compared to reproduced fork archive logic: 3 payload files equal bytes/mode/uid/gid, 3 no-op hooks equal bytes/mode, native builds reproducible. Installed-Size 63 vs 10240 (raw content sum vs uncompressed tar). Detailed result in PROJECT_STATUS.md and Beads hl4252bdf-jtiy. No real ELF or install test.
- Next: pinned SDK, actual ELF, APK mkpkg, default lifecycle wrapper parity, offline install/upgrade/uninstall/rollback, Full/Light identity. Keep current packager until all gates pass. No merge/deploy/router/Core changes.


### 2026-12-04 14:20 UTC — independent native IPK verification and SDK migration constraints

- Beads `hl4252bdf-jtiy` remains open. Independently repeated the native IPK proof using exact OpenWrt 24.10 `scripts/ipkg-build` Git blob `6abcc588322dca15ad4070af1aea7b4a4e022c42` (git hash-object matched before execution). Fixture uses host /bin/true as inert usr/bin/tachyon, a no-op executable init/postinst, and keep.d entry; no real Tachyon or package installation.
- Two runs with `SOURCE_DATE_EPOCH=1700000000 fakeroot bash ipkg-build -m '/usr/bin/tachyon:root:root:0755' <fixture> <output>` generated byte-identical IPKs SHA256 `0ac69cdfee9d126cadbb17450c4ac94865b290a4538546ca201ac455baacb667`. Extracted payload binary SHA256 `b381cc8c55ec524b9fa92897f0882e855357468b4a763519cec47e05994d61ff`, matched input; mode 0755, uid/gid 0, CONTROL excluded, executable postinst PASS. Installed-Size was 51200 (uncompressed tar size); do not compare this value directly with custom sum-of-file-bytes semantics.
- Official OpenWrt `include/package-pack.mk` uses `ipkg-build` for IPK and `apk mkpkg` for APK, native default_postinst/default_prerm wrappers, conffile manifests, RSTRIP and optional signatures. See https://github.com/openwrt/openwrt/blob/main/include/package-pack.mk and https://github.com/openwrt/openwrt/blob/openwrt-24.10/scripts/ipkg-build . APK v3/ADB may not be readable by PR #47 tar extraction; use format-appropriate native verification in SDK experiment, preserve exact ELF-byte binding and check SDK stripping behavior.
- Next acceptance gate: pin SDK per release/target, feed real identical ELF and selected edition asset tree to current and native packagers; compare normalized payload and metadata; test real clean install, upgrade of disabled/running service, uninstall, offline package-list behavior, and rollback in disposable OpenWrt root/VM. No apk/opkg or Docker in local test sandbox and outbound DNS unavailable, so no native APK or lifecycle result yet.
- PR #47 old run 47351639659 cancelled; latest observed run 47352267611 on 4c5e377e3ad0997e3a6b0aa1baccc57d21a8831f in progress. #44/#45 full CI PASS per subsequent checkpoint; no artifact promotion before provenance gate. Full/Light PR #50 exists; avoid duplicate changes.
- No application source changes, merge, release, router/Core modification or deployment in this independent pass. Keep current packager until comparative acceptance passes.

- Последняя сверка открытых PR после записи: #39/#44/#45/#43 сейчас Draft, CI #39/#44/#45/#43 ранее прошёл; статус review и статус CI не смешивать. #47 HEAD `f4a228e1f210cca720e540e75644af1190eb4be9` продвинулся, прежний run не квалифицирует новый HEAD. Уже открыты #48 (MASQUE parsing), #50 (Full/Light), #51 (locale commits); не начинать дублирующие ветки. #42 остаётся канонической документацией. Проверка новых HEAD и их CI — следующий шаг.


## 2026-12-04 — Backup/Rollback integrity checkpoint

- New Draft PR [#52](https://github.com/Joka-kun/tachyon/pull/52), Beads `hl4252bdf-40ze`, depends on `hl4252bdf-yfv` (#39). Code SHA `5b8170e0a74e4d71ea1d5bfdd2478d9b3bff7a11`, base `0c3c692ccdfecd57941c09895a49e2955e0d82de`. GitHub compare confirms only src/snapshots.rs (+21/-3).
- Root cause: backup_binary skipped copying on matching meta.json hash/size without validating stored binary. rollback_binary did validate actual bytes, so same-length corruption could persist undetected until rollback.
- Introduced one binary_matches helper over existing streaming SHA256, shared by backup/rollback. Cache hit now requires verified bytes and length; damaged copy is rebuilt via existing path. No new dependencies, storage format, service or full-file heap allocation. Cost: one additional sequential hash read on metadata hit; no performance gain claimed.
- Regression fixture extends existing Rust test: corrupt same-length backup, rollback rejects without overwriting target, backup repairs it, subsequent rollback succeeds. Static review complete; Rust toolchain unavailable in local sandbox, no local Rust execution. CI [47353153447](https://github.com/Joka-kun/tachyon/actions/runs/47353153447) in progress at observation, PR open Draft/mergeable. Do not mark accepted before full CI and final exact diff.
- Further source-backed durability audit: platform.rs has sibling create_new temporary file, file sync, rename and best-effort parent fsync; snapshots.rs stream_copy_executable uses PID-only temporary filename, File::create, and non-atomic fallback copy if rename fails. Investigate shared streaming durable replace with explicit permission, cleanup and concurrent writer behavior, source mutation/TOCTOU and power-loss fixtures; do not claim atomicity in #52. Separate task after review of #52; no full-binary RAM allocations.
- #44 run 47348826446 and #45 run 47348663102 completed SUCCESS; #39/#44/#45 remain unmerged. Earlier package evidence still needs canonical #47 fix. #47 run 47352267611 pending at observation; #48 MASQUE run 47352624272 pending after earlier failure; #50 Full/Light assets run 47352386818 pending; #51 locale idempotence run 47352749811 pending. Existing PRs cover these areas; avoid duplicates. #52 independent from bridge and config_gen edits.
- Next: qualify #47/#50/#51 and #52; recheck all stacked CI and artifacts after authorized integration; then evaluate shared durable file primitive, UCI/JSON state ownership and bridge/UI boundaries. No merge, router changes, Core changes, release or deployment.


### 2026-12-04 14:23 UTC — build contract follow-up and UBUS boundary audit

- Beads hl4252bdf-2is8 / PR #50: published e8721de0c65f6051b45e4908351e47e2b14e3b94 via non-force expected-SHA branch update, modifying build.sh and tools/test_openwrt_pkg.py only. Cargo --locked now inserted in extra args only if absent, so existing caller-supplied --locked is not repeated; fake Cargo test checks exactly one flag. Initial CI 47352386818 cancelled after new commit (previous ShellCheck/Frontend had passed). New run 47353108633 on e8721de0: ShellCheck & Packager Check and Frontend CI SUCCESS; Rust job in_progress. Latest observed PR head 30a1ac878dc55cda52db6aaa2be96ed605601a25; compare before accepting generated follow-up. PR #50 Draft, mergeable=false; reconcile with #47 (parent now includes immutable frontend-qualified source SHA) after parent stabilizes, then repeat full qualification. No merge or force-push.
- PR #47 run 47352929806 cancelled; 47352267611 observed in_progress. Existing #39/#44/#45 CI green is insufficient for package acceptance: Beads yfv records confirmed #39 payload mismatch too (artifact 15848391345, metadata 8d5da8c9... vs payload da2956ad...). All old provenance-affected artifacts remain HOLD. PR #51 locale idempotence and #48 MASQUE are already open; do not duplicate them.
- Read-only audit for Beads hl4252bdf-mee on PR #45 head 0cdb2421a4accf828c6aadf9db2a1a063c2125b4 / src/ubus_bridge.rs blob 428101282e14cc3b37059d9f91e602d9ea2e34e5: UI block lines 448–1645 inclusive (1198 lines), plus TRANSLATIONS_RU_JS and TRANSLATIONS_RU_ETAG OnceLocks. Preserve the doc comment for handle_ubus_post in parent; previous closed scratch #46 failed for orphaned doc comment. Move TACHYON_FAVICON_SVG, serve_login_page, serve_luci_shell, translations_etag, serve_translations_js, resolve_static_asset_in_roots, resolve_static_asset with narrow re-exports; tests can remain on facade or move with private sanitizer. Only shared dependencies: platform paths, store version, crypto_gen hex and shared file_mtime_ns. HTTP response/streaming/cache-control/304/auth remain in api.rs. Keep single owner of file_mtime_ns (uci_compat prerequisite), unchanged root order/ETag/MIME/locale fallback. Existing tests: EN/RU shell, mobile viewport, sanitizer, Entware asset roots, path traversal and nested subviews. Build-time PO parser in build-views.js and Rust runtime fallback are duplicate implementations; evaluate eliminating runtime fallback only after package/legacy/offline translation parity is measured, not in extraction. No new dependencies. 
- Beads hl4252bdf-mee actual graph returned five prerequisites including eh3 (single JSON/UCI owner), gxe, yfv and both hot/vd2 exit-country tasks despite older notes claiming duplicate closed. Reconcile canonical task before dependency mutations; no parallel source writes while blocked. Both tasks hl4252bdf-2is8 and hl4252bdf-mee updated with evidence. Next: finish #47 and independent artifact inspection, reconcile #50 exact source stack, qualify #39/#44/#45 on corrected workflow, resolve eh3 then UI. No changes to production/router/Tachyon Core.


### 2026-12-04 14:25 UTC — release archive reproducibility

- New independent Draft PR [#53](https://github.com/Joka-kun/tachyon/pull/53), Beads `hl4252bdf-ahyf`, commit `173d2bc92a5c8e1a0a016b4264ca5e54598d152a`, base `3820165767c77011d4fcd39957b8ed8322f09f80`. Scope: only .github/workflows/build.yml (+9/-1). Both Python packagers already use SOURCE_DATE_EPOCH but Release Build did not pass it; use Git checkout commit timestamp and validate HEAD == TACHYON_BUILD_COMMIT before calling build.sh. No new dependencies, no new packaging implementation.
- Isolated Git/bash fixture: bash -n PASS, two gzip archives of identical input produced 1s apart match SHA256 `e37ca56c03f60b93db29e26dc161bc6a3f32b4a7f8cdbe2a45c1a2285ade94f3`; stale commit SHA rejected before archive generation. This does not prove complete Rust/frontend/SDK/release reproducibility. Actual CI run `47353566583` in progress on source SHA; release matrix not executed, no release publish. Require real APK/IPK/Entware two-build comparison and review with #47/#50 before acceptance.
- Active architecture tracks: #39 geo/sync, #44 diagnostics boundary, #45 exit-country, #48 MASQUE, #52 backup integrity. Packaging tracks #47 exact payload provenance, #50 edition/lock contract, #51 locale idempotence, #53 release epoch. Avoid duplicating active branches. Existing provenance-affected artifacts remain HOLD; no deploy.
- Next: qualify canonical #47, independently inspect payload/metadata, reconcile #50 and #51, verify #53 release workflow with nonpublishing test. Then review #52 durable replacement and resume single JSON/UCI owner and UI bridge work when dependencies allow. Keep SDK comparison task jtiy open until native APK and actual lifecycle parity. No merge, router/Tachyon Core modifications, release or production deployment.


### 2026-12-04 — reconcile #50 with canonical #47

- Published non-force branch synchronization commit [add0773](https://github.com/Joka-kun/tachyon/commit/add0773e450440c6f176b1e2e858d76fc9d2129f) on PR #50. Parents: 30a1ac878dc55cda52db6aaa2be96ed605601a25 (#50) and 5b66667c1c8b85e4b939904d1c198ce80bfefd0e (#47). This is an internal branch merge commit, not a PR merge or integration into product. The exact parent tree preserves immutable source SHA/direct-parent checks, tested_source_commit metadata, APK/IPK payload checks, timestamp normalization and dashboard comment-only formatting; child build.sh and regression tests retained by exact blob SHA. No force-push. GitHub compare vs #47 shows 0 behind and precisely three changed files: .github/workflows/ci.yml +17/-0, build.sh +22/-5, tools/test_openwrt_pkg.py +57/-0. GitHub PR #50 mergeable=true, clean, Draft at observation.
- CI workflow now uploads both editions' assets only after the parent frontend verification steps, then Rust package test job downloads them. This avoids duplicate npm builds and prevents bypassing #47 provenance controls. Cost remains frontend->Rust scheduling dependency; performance not measured. No new dependencies or services. New run [47354065081](https://github.com/Joka-kun/tachyon/actions/runs/47354065081) on add0773: ShellCheck in_progress, frontend queued. Parent run [47353874639](https://github.com/Joka-kun/tachyon/actions/runs/47353874639) in progress, ShellCheck passed. Older runs do not qualify the new source. Parent may advance; recheck refs before accepting. Beads hl4252bdf-2is8 updated, remains open.
- New active PRs already present: #52 backup integrity and #53 SOURCE_DATE_EPOCH; do not duplicate. #51 locale idempotence may overlap #47 timestamp handling, compare before combining. #39/#44/#45 old package provenance HOLD; no artifacts accepted until exact payload/metadata verification. Next gate: finish #47 and #50 CI, independently inspect APK/IPK and Full/Light assets, then reconcile #51/#53 with release workflow. Blocked application work: single JSON/UCI compatibility owner eh3 then UBUS UI mee. No router, Tachyon Core, production config, release, or deployment changes.


### 2026-12-04 — release output isolation (Beads hl4252bdf-vh6j, PR #55)

- Source audit: `build.sh` on qualification base `3820165767c77011d4fcd39957b8ed8322f09f80` and current PR #50 computes SHA256SUMS over all matching files in OUTPUT_DIR, regardless of build version/targets. Local isolated reproduction of original checksum block included a v1.9.9 APK in a v2.0.0-ci manifest. This is a separate issue from #47 payload provenance and #50 edition asset identity.
- Draft PR #55 https://github.com/Joka-kun/tachyon/pull/55, branch `qualification/product-upstream-fresh-output-20261204`, head `fb9acd98fecd62bd64312a7c4b56a26761b8a623`, mergeable at last inspection. Changes only build.sh and existing tools/test_openwrt_pkg.py. Before frontend/Cargo, reject reserved prior release artifacts (APK/IPK/Entware, install/uninstall scripts, SHA256SUMS), including dangling symlinks. No deletion, unrelated files permitted, no new dependencies. Isolated execution of exact guard 8/8 PASS; full build-entrypoint regression with fake Cargo added to existing unittest suite. CI push run 47354136039 IN_PROGRESS; not yet qualified. New behavior: callers must use fresh output directory for each build/target group; single writer required. Check official release workflow compatibility and stacked #50 before integration. Not a real build or package installation.
- Beads vh6j updated with exact SHA, reproduction, tests, acceptance. #47 head advanced to 6e4ccfeeb82fd31a286fe3443c9b80cb1b6f8d02; #50 head add0773e450440c6f176b1e2e858d76fc9d2129f was not mergeable, so coordinate before merging. Existing #48 MASQUE, #51 locale and #52 backup integrity are separate active PRs; no duplicate implementation. #39/#44/#45 previous green CI does not qualify artifact provenance; maintain HOLD until #47 and exact-head requalification.
- Next: verify #55 CI, review release output callers; if shared output is required, use explicit per-invocation staging/manifest contract rather than deleting files. Reconcile #47/#50/#55 in one qualification run, then resume native SDK parity task jtiy and architecture stack. No merge, release, deploy, router/Core/network changes.


## 2026-12-04 — shared durable writer checkpoint

- New Draft [PR #54](https://github.com/Joka-kun/tachyon/pull/54), code commit `a993ae894226236aeaf0e8ee94c06a4de75b244c`, base #52 head `7d0a1ec8a0b071cea300e948e9c3248187d77761`. Beads `hl4252bdf-f4dh` depends on `hl4252bdf-40ze`. GitHub compare exactly platform.rs +13/-2 and snapshots.rs +60/-21.
- Extracted existing platform::replace_file_durable(path, FnOnce(&mut File) -> io::Result<()>), shared by unchanged-byte-aware config writer and streaming executable copy. Existing create_new + unique sequence + sync_all + rename + cleanup + best-effort parent fsync preserved. Removed PID-only temp name, ignored chmod, and non-atomic fallback overwrite from snapshots.rs.
- SHA256 and length checked on the actual copied stream before rename against expected hash/size; executable permissions 0755 set before file sync, failures propagated. 64 KiB buffer retained. No new dependency, service, format or whole binary allocation.
- New regression test: expected hash from original source, replace source with equal-length changed bytes, copy rejects and preserves destination, no leftover temp files, subsequent valid copy succeeds with 0755. Existing #52 corrupt-backup regression retained. No local Rust compiler/cargo available (checked); test implementation not yet executed. CI [47354117360](https://github.com/Joka-kun/tachyon/actions/runs/47354117360) in_progress at observation, no full PASS.
- Limitations: parent fsync is best-effort, as before; individual atomic file replace is not atomic transaction of binary + meta.json, and does not serialize concurrent backup/rollback. Next design audit: identify all callers and locking scope, decide whether native package-manager rollback or one per-component serialized transaction is sufficient; avoid changing metadata layout unless demonstrated necessary. Verify failure before rename, power interruption between binary/meta, concurrency, disk exhaustion and valid cache-hit no writes on fixtures. No performance claim.
- Other work: #52 run 47353153447 still in_progress when checked; #53 separate Draft SOURCE_DATE_EPOCH reproducibility, #51 locale idempotence, #50 edition asset separation, #47 artifact binding, #48 MASQUE. Do not duplicate or integrate pending stack automatically. #44/#45 full CI previously passed, older ARM64 evidence still subject to #47 requalification. #39 unmerged.
- Next: qualify #52/#54 exact code heads, review formatting/compile/tests and update artifacts on authorized integrated base. Continue source-backed atomicity/caller audit and UCI/JSON boundary after prerequisites. No merge, Core, router, release, or deployment changes.


- Follow-up #55 CI run 47354136039: ShellCheck & Packager Check SUCCESS, including service hooks, ShellCheck and packaging tests. Rust at Clippy and frontend at locale/CI remained IN_PROGRESS at last check; ARM64 not yet confirmed. Keep Draft.


### 2026-12-04 14:29 UTC — shared atomic writer for streamed backup / rollback

- Implemented independent stacked Draft PR [#56](https://github.com/Joka-kun/tachyon/pull/56), Beads `hl4252bdf-8u92` depends on `hl4252bdf-40ze` (#52). Code commit `93f15c2889fbbb3377dcb1df9b394ed8d7b6ee57`; base #52 exact `7d0a1ec8a0b071cea300e948e9c3248187d77761`. GitHub compare confirms precisely two files: src/platform.rs +13/-2, src/snapshots.rs +69/-21. No new dependencies.
- Previous stream_copy_executable used PID-only temp, File::create, ignored chmod errors, synced before chmod, and on rename error fell back to non-atomic copy. Precomputed hash did not bind bytes actually staged.
- New platform::write_file_durable_with reuses existing create_new collision handling, sibling temp, sync_all, rename, temp cleanup and best-effort parent fsync. Existing write_file_if_changed_durable retains same-content shortcut. Backup/rollback streams 64 KiB buffer, checks SHA-256 and length before publish, sets permissions on the open staged file before sync, propagates rename failure instead of direct overwrite. Existing metadata/API unchanged; no full-binary heap buffer.
- Added Rust regression fixture: same-length changed source rejects and preserves existing destination, successful verified copy preserves bytes and 0755, failed rename to directory leaves directory and removes temp. Existing #52 repair/rollback fixture remains. Static source and exact diff inspected; rustc/cargo unavailable locally, tests not executed locally. CI [47354254145](https://github.com/Joka-kun/tachyon/actions/runs/47354254145) in progress at observation; keep Draft.
- Remaining limitations: individual file rename is atomic on supporting filesystem, not the binary+meta.json pair. Parent directory sync remains best-effort; do not claim power-loss durability or serialized concurrent backup publication. Investigate existing transaction/lifecycle ownership and metadata binding before further abstraction. Verify #52 + #56 on combined exact source and current #47 provenance workflow before admission.
- Next: qualify #47/#50/#51/#53 packaging stack, #39/#44/#45/#48 architecture stack, #52/#56 backup stack. Keep jtiy native SDK comparison open. No merge, release, deployment, router or Tachyon Core changes.

- #56 CI 47354254145: ShellCheck/Packager PASS, Rust stopped at formatting (one test path expression, verified job log 145114447014); Clippy/unit tests not run. Applied exact rustfmt diff in commit `7f9ed9d9cb4a04b2079bcdd270f050023a2a2804`; no logic changes. Recheck new CI on corrected source; keep Draft.


## PR #48 ARM64 provenance gate — 2026-12-04 14:30 UTC

PR #48's Rust checks are progressing, but its ARM64 job uses mutable `github.ref_name` in the current base workflow. Frontend CI has already advanced the branch from code commit `eba8aee7bf6af98f790f90b64cf2e35970d2cde0` to generated-only HEAD `474badac6ce8da9f2d997a36170398a32a27931a`; the artifact name still uses the event SHA. Therefore a green ARM64 job from this run must not be accepted as exact-source provenance. PR #47 contains the immutable source-SHA handoff and package-payload binding; current run `47354132407` is still in progress. **Gate:** integrate/rebase #47's correction into the qualification stack, preserve #39/#44/#45 workflow changes, then rerun combined CI before artifact qualification. No duplicate workflow implementation, merge or deployment in this step.

### 2026-12-04 — eliminate overlapping implementations and validate locale guard

- Independent local Git fixture (temporary repo, no project/router writes) tested exact CI `git diff -I "POT-Creation-Date" -I "PO-Revision-Date" --quiet`. Header-only change ignored as intended; substantive PO body change from `"POT-Creation-Date: original\\n"` to `"POT-Creation-Date: substantive translation change\\n"` also returned zero: confirmed false negative. #47 exact head a411a83e6fb1cd7037729cc8ce23c02e14049f50 still has both broad -I guards. Review comment https://github.com/Joka-kun/tachyon/pull/47#issuecomment-7414461791. #51 source-level header normalization explicitly tests body changes, retains bytes/mtime, mirrors canonical files. Its run 47353517308 ShellCheck and Frontend PASS, Rust in progress. After #51 full qualification, remove broad -I/restore from combined CI (also review #45) and rely on exact diff; do not introduce a second parser. No changes to locale code in this pass.
- Compared competing #54 and #56, both based on #52 7d0a1ec8a0b071cea300e948e9c3248187d77761. Same production design: one existing platform durable writer, streamed SHA256/size, permissions before fsync, no fallback overwrite. #56 includes destination-directory rename failure plus platform writer tests. #54 run 47354117360 failed Rust formatting; frontend/ShellCheck passed, ARM64 skipped. #56 head 1848248d36abf90a1986fea55afc4635431bfc4e run 47354730455 pending, ShellCheck PASS. Prefer #56 as single candidate subject to full CI; do not integrate both; keep both Draft until qualification and then mark duplicate superseded. Reviews: https://github.com/Joka-kun/tachyon/pull/54#issuecomment-7414473551 and https://github.com/Joka-kun/tachyon/pull/56#issuecomment-7414482942. Beads f4dh and 8u92 updated.
- #55 release caller audit: build.yml on qualification base invokes build.sh once per isolated architecture runner, dist/release-final, uploads only package globs; separate publish job downloads pkg-* into release-assets and computes manifest. Fresh output requirement compatible with these observed callers; local reused directories must change, concurrent writer race remains outside guard. No real release executed. Beads vh6j updated.
- #47 parent continues moving: latest observed a411a83e6fb1cd7037729cc8ce23c02e14049f50 run 47354763600 in_progress; 47354132407 cancelled. #50 add0773e450440c6f176b1e2e858d76fc9d2129f run 47354065081 ShellCheck and Frontend PASS, Rust pending at observation; prior reconciliation was exact for #47 5b66667c, not latest. Avoid repeatedly cancelling CI by syncing on every parent advance; re-sync once #47 is stable and qualified. #57 stale-candidate test active; no duplicate UCI implementation. Beads bgp updated. Next gates: complete #47/#50/#51, resolve duplicate #54/#56, qualify #55/#53 nonpublishing, then UCI owner and UI extraction. No source commits this pass, no merge, release, deployment, router or Core changes.

## 2026-12-04 — A/B performance qualification (hl4252bdf-deyn)

- Verified upstream 0d3109340aad4ccbbce6602b6c9bac3f1a555e13 vs qualification 3820165767c77011d4fcd39957b8ed8322f09f80: 90 ahead/0 behind, 12 changed files; identical src tree, Cargo manifest/lock, build.sh, install.sh and openwrt tree. No proven runtime gain. Draft PRs excluded.
- Read-only router snapshot: 2.0.0-rc.5, Core running, MemTotal 494912 kB, MemAvailable 258716 kB, overlay available 30248 kB; native health probe failed and exact live SHA unknown. No matched A/B.
- Next benchmark same Core SHA/config/edition/hardware/toolchain, repeated controlled throughput, RTT, DNS p50/p95, CPU, RSS/PSS, startup/reload, UI and package size. Qualify payload provenance before measurement; staging first, no live switch without approval. Engineering notes commit 89a14549c61a5c59dc57730e377c0c95b056634e. No deployment.


## PR #47 — latest exact-head CI correction (2026-12-04)

- Current branch/PR head: `346afae3eba0182bdca6320629ff01f08a94805f`; PR remains Draft and mergeable.
- Latest exact-head run: [47355151541](https://github.com/Joka-kun/tachyon/actions/runs/47355151541). ShellCheck/Packager SUCCESS; Frontend CI & Locale Sync and Rust Check/Test are IN_PROGRESS; ARM64 package qualification remains gated. No new ARM64 artifact is available.
- Earlier run `47354763600` on prior head `a411a83e6fb1cd7037729cc8ce23c02e14049f50` was cancelled after the branch advanced; do not use it as qualification evidence.
- The current workflow checks Prettier before and after the existing frontend CI script. The `render.ts` delta is whitespace-only relative to qualification base and is not part of the generated-frontend auto-commit.
- Keep #47 Draft until run `47355151541` (or a newer exact-head run) passes all jobs and a new artifact independently proves source identity, APK/IPK payload equality, package binary SHA and ELF metadata.


---

## PR #47 current qualification checkpoint — 2026-12-04 14:34 UTC

- PR #47 current HEAD: `346afae3eba0182bdca6320629ff01f08a94805f`; Open Draft, mergeable; 6 changed files. Run `47355151541` is active on this exact HEAD.
- ShellCheck/Packager PASS. Frontend `Actualize locales and run frontend CI` is in progress; Rust unit tests are in progress. ARM64 package job has not started because it depends on these jobs.
- Current workflow: full edition only; exact frontend-qualified source SHA handoff and lineage check; APK/IPK/source binary byte comparison; package-derived binary hash and ELF evidence; exact source SHA in artifact name.
- Dashboard `render.ts` was changed only by Prettier comment indentation. A formatting-only source commit is retained, `prettier --check src` runs before/after frontend CI, and source files are excluded from generated asset commit allowlist.
- The previous runs 47351639659, 47352267611, 47352929806, 47353603256, 47353874639 and 47354132407 were cancelled or failed before producing an accepted artifact. Do not treat them as qualification.
- PR #47 changes the same CI workflow as #39/#45 and must be reconciled with those branches; #50 is stacked on #47, while #51/#53 are parallel CI/build fixes. Avoid duplicate workflow edits and avoid repeated branch syncs that cancel CI.
- All pre-fix ARM64 artifacts #39/#43/#44/#45 are quarantined because their build-info binary SHA does not match packaged `usr/bin/tachyon`. PR #43's source import remains Draft; its old artifact must not be installed/distributed.
- Next gate: finish run 47355151541, inspect the new artifact's source/tested-source SHA, APK/IPK/source binary equality, binary_sha256 and ELF evidence; then reconcile the CI stack before requalifying PR #43. No merge, release, install or router/Core change.




### 2026-12-04 14:36 UTC — four-artifact payload audit and qualification gate

- Independently downloaded and unpacked ARM64 artifacts for PRs #39, #43, #44 and #45. In every artifact the APK and IPK contain the same binary, but the payload SHA-256 differs from `build-info.binary_sha256`. All four are quarantined; do not install or distribute them.
- PR #39/#43/#44/#45 source-code CI jobs passed, but that does not qualify their ARM64 package evidence. PR #41 is now closed; #39/#43/#44/#45 remain Draft pending workflow correction and fresh artifact runs.
- PR #47 current HEAD `346afae3eba0182bdca6320629ff01f08a94805f`; run `47355151541`: Frontend/Locale and ShellCheck/Packager SUCCESS; Rust is at musl cross-compilation; ARM64 job is gated. Previous runs `47352929806` and `47354763600` were cancelled during workflow iteration and do not qualify the current head.
- The dashboard `render.ts` issue is resolved by a separate source-formatting commit `f9863bf59ab208be86eb7689af210cd605fff397`; current generated-asset allowlist keeps source files out, and the strict frontend guard passes.
- PR #51 locale idempotence is the required companion: run `47353517308` has Frontend/Locale and ShellCheck SUCCESS; Rust is building ARMv6/ARMv7. It replaces broad date-line ignoring with exact header normalization and regression coverage for substantive translation changes. PR #47's current broad `git diff -I` guard has a demonstrated false negative; do not accept it until this is removed/replaced by #51's exact handling.
- PR #50 edition identity / `--locked`: run `47354065081`, Frontend and ShellCheck SUCCESS; Rust is at ARMv6/ARMv7. Its branch is stacked on #47 and must be synchronized once #47 is stable.
- PR #55 fresh-output isolation: run `47354136039`, Frontend and ShellCheck SUCCESS; Rust is at ARMv6/ARMv7. It requires a fresh output directory and avoids mixing old release artifacts into the manifest.
- Next gates: finish #47 and #51; complete #50 and #55 on stable parent commits; then rebuild all package candidates and inspect actual APK/IPK payloads against source ELF and metadata. No merge, release, install, deployment, router or Core changes.


## 2026-12-04 — native Google service filter and Yandex Ads integration

Design only; source baseline 3820165767c77011d4fcd39957b8ed8322f09f80. Read-only router inventory confirmed LastDep Google subscription, auto-refresh 12h, full_tunnel, native DNS pass, running Tachyon; LEGACY_ADS_ACTION=block, LEGACY_ADS_CONDITION=cond_ads_light, option names enabled/name/rule_set/community_subnets. Exact ads entries not yet exported; local openwrt text search did not locate them. No claim of exact migration or coverage.

- Google service compatibility / admission (Beads hl4252bdf-fqh): integrate reusable opt-in service profile at OutboundSource subscription / BalancerConfig membership. Historical generic adapter PR #1 (53ae666) not integrated in current qualification. Preserve raw nodes and other groups; use identity-bound results, last-known-good and explicit unknown state, timestamp only full nonempty checks. Reuse existing subscription refresh scheduling, bounded async checks outside store lock, verify identities before transactional commit. Avoid duplicating scheduler or hardcoding LastDep/account/router. No claims of account eligibility. Prefer reuse of existing native probe primitives; audit adapter before port.
- Google domain routing (hl4252bdf-w4q): existing TrafficCondition and RoutingSection, community/local .trs, routed DNS. Separate AI, identity and ordinary Google; do not blindly import generic clients6.google.com or auto-expand google_services. Preserve owner-configured choices, test actual compiled route/DNS order. Current Google reported working; no live changes.
- Yandex Ads (new Beads hl4252bdf-tkmf): existing block section/cond_ads_light, exact rule_set/community_subnets inventory and exceptions required first. Native routing block is baseline for Full/Light; Full supports adguard-hosts, Light does not (Cargo.toml). Optional DNS NXDOMAIN via existing adguard_hosts compiler only when needed and derived from same canonical list, not a separately maintained list or extra daemon. Check DNS exceptions vs route block precedence and shared domains; no blanket Yandex domain blocking or HTTPS interception. DNS cannot distinguish ads from content on same host.
- UI: subscription/service filter settings and existing routing/conditions; status only on dashboard, no separate app. Existing updater/transaction/config compiler; no additional permanently running process. Acceptance: idempotent migration, positive/negative domain fixtures, DNS A/AAAA, IPv4/IPv6, cached IP/direct route, Google partial/empty/stale results, no changes to Global group, Full/Light and disabled. Measure CPU/RSS and DNS latency. Preserve original Tachyon Core, no router/merge/deployment changes.


## 2026-12-04 14:41 UTC — transaction lost-update reproduced

- Diagnostic PR #57 / Beads hl4252bdf-0fvm: run 47354593425 Rust job = 780 passed / 1 failed. Target test test_stale_candidate_cannot_silently_erase_committed_edit failed exactly at transaction.rs:1159: expected "first committed edit", actual "baseline label". The second stale candidate was accepted and overwrote the first edit in live state. This confirms a real lost-update regression; it is not merely a static risk.
- The test's persisted-store and Core-config assertions are after the first failing assertion and were not reached. Add independent assertions/fixtures before claiming disk/Core behavior reproduced. Frontend job separately failed on dashboard/render.ts formatting/generated-file drift; unrelated to the Rust result. ShellCheck passed. Diagnostic branch has no ARM64/package job and must not be merged.
- Source audit: commit_transaction_boxed_in_history_dir acquires commit_lock after callers have built raw candidates and does not check the generation from which a candidate was cloned. Serializing commits therefore does not prevent stale-snapshot overwrite. API CRUD routes, Smart Detect, subscription refresh, node selection, Warp source, rate limits, Telegram, watchdog and UCI import contain partial-edit candidate paths; config import, known-good restore and rollback paths are intentional full replacements and must remain explicit.
- Generation audit: save_locked increments store_generation when persisted bytes change; reload increments while holding the data write lock. CoreManager's memory-only section update currently drops the write lock before bump_generation, leaving a window where state changed but cache generation is stale.
- Compatibility persistence audit: persist_json_sections returns no result and ignores directory creation, JSON write and legacy UCI write failures; it updates LAST_UCI_MTIME_NS even after a failed UCI write. set_json_sections_snapshot and sync_from_store_to_json_and_cache are void; JSON cache lock poisoning is silently converted to defaults/ignored. Several API, Smart Detect, Telegram and UCI paths cannot observe mirror persistence errors. Some UCI mutation paths discard sync_uci_to_rust_store_inner errors; CoreManager component actions, Telegram/watchdog commits, UCI rollback and language save also ignore errors.
- Next: complete writer/callsite inventory, classify partial edits versus full replacement, then design one checked snapshot/edit API using existing commit lock and generation. Capture generation atomically with the store clone; verify it under the data write lock; move every generation bump into the same write-lock critical section. Fault-inject JSON and UCI destinations separately, surface partial failures, and do not advance mtime/cache receipts on failure. Coordinate with hl4252bdf-asj and blocked hl4252bdf-eh3. No production code change in this checkpoint.


## 2026-12-04 — Google/Yandex deeper integration seam review

Exact baseline 3820165767c77011d4fcd39957b8ed8322f09f80. This supersedes earlier recommendation to own Google membership in BalancerConfig. Design only, no source or router change.

- Google membership belongs to existing OutboundGroup (store.rs:3229+) rather than OutboundSource (raw nodes) or BalancerConfig (selection algorithm). Native seam config_gen.rs:22288 build_outbound_group_map_with_outbounds, after existing apply_server_filter_spec before map.insert. Callers: PreparedSources::build 15480, compile_core_config_with_rt_dir 16062, build_all_section_balancer_caches_with_prepared 23253. Candidate map must share exact identity resolution across raw and effective graph (tag dedup and context changes); no tag/name-only authorization. Optional profile ref/identity state, keep feature off by default, avoid exposing raw identity inputs or credentials. Prefer no persistent duplicate regex list. Keep Global/manual groups untouched.
- Strict semantics require additional audit of resolve_section_outbound 22386+: dashboard narrowed-empty ignored at 22466; balancer filtered-empty returns original candidates 22733, pool-empty fallback 22751; priority tiers can reference other groups, fallback_section can append members, selector unions candidates and balancer members. Empty candidates can become direct at 22687-22690/22900-22907 unless explicit fail policy. is_fail_closed_section removes direct but does not establish that every nested member is admitted. UI cache mirrors fallback 23398/23416; resolve_section_allowed_member_tags_with_prepared 15544 and final Core graph must agree. Require explicit managed section references, fail policy and end-to-end closed membership through selector/priority/fallback; use last-known-good only for unchanged identity and bounded freshness; distinguish unknown/empty/reject. Do not blanket-change default behavior.
- Reuse existing Core probe first: ubus_bridge.rs:18290 handle_probe_outbound_url_batch uses /tachyon/delay-batch (chunks 24), fallback GET /proxies/{tag}/delay; delay only, not service semantics. core_mgr.rs:5000 probe_single_node_rtt falls back to TCP connect to node endpoint, unsuitable as compatibility proof. ubus_bridge.rs:17141 service_http_outcome + 17229 service_probe_curl_args + 17459 probe_service_target provide strict HTTPS completion and explicit proxy/no direct fallback; reusable after extraction if necessary, presently IPv4-only and section/proxy-based, not proof of exact leaf identity. BalancerConfig has testing_urls/multi_url_strategy/health_urls, but build_balancer_outbound 22993 emits single testing_url; multi-url fields appear in cache, not established native behavior. First characterize real Core API with exact binary fixtures; avoid new runner if sufficient. If semantic checking required, reuse HTTPS probe via bounded isolated per-leaf path; no credentials/account eligibility assertions. Reuse subscription refresh scheduling/transaction after fetch, not blocking store locks or compile. 
- Historical provider_admission.rs at 53ae666 (PR #1) restricts identity to independent VLESS without detour, binds resolver/direct context, computes regex list and post-mutates specific AUTO/selector tags, launches external helper. Preserve proven state/partial-results semantics, do not port whole adapter blindly; native group seam avoids two membership sources. Need exact identity canonicalization incl transport/resolver/detour, scoped snapshot and stale-response rejection. 
- Yandex: TrafficCondition store.rs:2288 has rule_set, domains, exclude_domains, user_subnets, exclude_subnets. Existing cond_ads_light / action block inventory known; exact local rule bytes and exceptions still unavailable (desktop VPN tree search 56 files no cond_ads_light match). Use this native condition + RoutingSection block, before catchall as compiled/tested; no new backend. Full AdGuard optional same canonical domain list with explicit precedence (static hosts, DNS exceptions, A/AAAA, FakeIP) and no duplicates; Light lacks adguard-hosts. DNS cannot distinguish same-host content/ads; no blanket domain/IP/CIDR block. Verify imported entries, exact/suffix semantics, user overrides, ordinary Yandex services, cached IP and IPv6, no accidental DNS bootstrap denial.
- Acceptance: Core check exact generated config; fixture groups disabled, all pass/reject, partial/unknown, duplicate tags, same name changed credentials/endpoint, expiry, user edit during probe, empty group, priority/fallback/selector, unaffected Global and dashboard parity. Native API proof of per-leaf path and service outcome; DNS/route fixture positive/negative domain matrix Full/Light; A/B RSS/CPU/DNS p95 and count of processes/reloads. No live switch; router/Core untouched. Beads hl4252bdf-fqh, hl4252bdf-w4q, hl4252bdf-tkmf. Next: read-only export of exact legacy ads policy and offline native Core capability qualification, then minimal isolated PR. 


## 2026-12-04 — обязательная проверка пакета установщиком (Beads hl4252bdf-fbsk)

- Source baseline 3820165767c77011d4fcd39957b8ed8322f09f80. install.sh: verify_bundle_checksum returned success if SHA256SUMS could not be downloaded; shared verify_sha256_file also returned success without sha256sum. The orchestrator release workflow build.yml already emits SHA256SUMS. Package integrity must not degrade silently.
- Draft PR #59 https://github.com/Joka-kun/tachyon/pull/59, source HEAD 05ac1852d6c7dd7661ced52f9cbbb66f4deccc21. Changes install.sh and existing tools/test_openwrt_pkg.py only. Require sha256sum and successful manifest fetch in verify_bundle_checksum; check marker write; reuse existing digest verifier; no changes to Core updater or shared verifier. Five fixture cases extract actual shell functions: valid checksum, missing manifest, missing tool, mismatch, missing entry. CI push 47357669429 pending at observation; tests added, not yet verified.
- Compatibility decision: old releases without manifest or systems without sha256sum now fail closed for orchestrator. Verify OpenWrt/Entware and legacy tags; checksum is integrity only, not a signature. Coordinate existing universal installer task n6v. No router operations, deploy, merge or Core changes.
- Queue recheck: #55 prior run 47354136039 frontend/Rust/ShellCheck SUCCESS, ARM64 in progress; current head fafc4d1b2a4dd1f564e7330c72cc9494d4e2064f needs source-equivalence check. #47 exact head 83eb9486452649ebb6c57579a7906d2e5fa6d979 run 47356893401 reports failure but job list empty; cause unconfirmed. #50 head 43f7e48784625d5fa2176377d03cc83a2bc313cb not mergeable. #54/#56 overlap, prefer one after CI. #57 diagnostic test reproduces lost in-memory edit per prior checkpoint; do not merge red test without repair; avoid duplicate transaction implementation.
- Next: verify #59 package tests and full CI, reconcile #47/#50/#51/#53/#55 on stable base, preserve all prior quarantine gates, continue transaction/state owner task and native SDK packaging parity. Avoid duplicate PRs and premature promotion.


### 2026-12-04 — recover malformed CI and synchronize edition branch

- Exact failed runs #47 47356893401 and #50 47356908805 completed failure with zero jobs. Source inspection revealed malformed duplicated YAML, not a Rust regression: #47 at 3671fd1557b59010270f2f1756b19c0165ea3c93 contained 1076 split lines and five copies of product_arm64, #50 at 43f7e48784625d5fa2176377d03cc83a2bc313cb contained 1177 split lines and five copies. Restored first complete intended #47 workflow, removed malformed trailing duplicates (729 lines), verified one each of rust/frontend/shellcheck/product_arm64 and retained exact source/lineage, tested_source_commit, APK/IPK byte identity and package SHA/ELF guards. No broad git diff -I remains. Non-force expected-SHA commit b16c6ca86b41e18d3c86a385bef5dc4082a4b68c, 347 split lines. New exact run [47357540720](https://github.com/Joka-kun/tachyon/actions/runs/47357540720) has real jobs: ShellCheck & Packager SUCCESS, Rust/Frontend in_progress. GitHub accepted workflow, complete CI/artifact proof pending. Do not equate removed duplicated YAML with runtime size reduction.
- #50 concurrently advanced to d1b5821c30d6543427a953d8046e743f940b83d8. Published non-force two-parent branch sync d248544440c466c6518aaf9ec0b9969aa857f437 from exact repaired #47 tree plus existing child build.sh/test blob SHAs and 17 added workflow lines. Compare against repaired parent: 0 behind, exactly ci.yml +17/-0, build.sh +22/-5, tools/test_openwrt_pkg.py +57/-0. Both PRs mergeable=true, Draft. New [47357617354](https://github.com/Joka-kun/tachyon/actions/runs/47357617354) pending at observation; not yet qualified. No PR merge into product, no force push.
- #51 source head 858a5979f745cf042b7e3ce555d1a9dc2c799b2d run [47353517308](https://github.com/Joka-kun/tachyon/actions/runs/47353517308) completed SUCCESS all four jobs. Its source-level exact locale normalization is not yet incorporated into #47; old package provenance remains HOLD. Strict nonqualification diff on #47 may reject timestamp churn until #51 is incorporated. Integrate exact reviewed locale scripts in the combined qualification branch after #47 stabilizes; avoid reintroducing broad line ignore or cancelling active CI repeatedly. #52 code run 47353153447 SUCCESS; #56 run 47354939688 Rust/Frontend/ShellCheck SUCCESS, ARM64 still running; #54 duplicate formatting failure. #57 lost-update regression confirmed, not merged; prioritize checked snapshot/edit API after inventory and coordinate asj/0fvm. Beads bgp and 2is8 updated. No Core, router, deployment, release or production changes.


### 2026-12-04 14:48 UTC — обязательная резервная копия перед обновлением

- Draft PR [#58](https://github.com/Joka-kun/tachyon/pull/58), Beads hl4252bdf-cehc depends on hl4252bdf-8u92 (#56). Code e9649a49814f1d03963c67a62443e0dc78f25038, parent 564da599c87c96dcc2870be4d8e2bf481f173c47. Exact compare only src/updater.rs +69/-14; no dependencies.
- Audited snapshots, platform, core_mgr, updater, ubus_bridge and api source at parent. Both updater install paths discarded nested spawn_blocking backup result. Shared create_required_backup now propagates JoinError and backup error, cleans staging and returns existing component_error_payload before service stop/binary swap. Retain backup-enabled + existing regular file condition, first install and disabled semantics. Tokio fixture tests failure on data_dir regular file for both components, source unchanged, recovery succeeds. Fixture unexecuted locally (no Rust toolchain); CI [47357597291](https://github.com/Joka-kun/tachyon/actions/runs/47357597291) active. End-to-end install fault injection still required.
- Separate source findings: updater automatic rollback discards result, writes old version marker and reports rollback even on failure; edition marker/pkg DB can disagree after rollback. core_mgr component_action also pre-backs-up before dispatch and ignores result; map actual entrypoints before eliminating duplicate work. read_backup_meta checks presence only, not integrity. Failed meta.json write after binary rename can invalidate old backup; simultaneous callers can interleave metadata and binary. Single-file atomicity is not a transaction. Evaluate existing component-job ownership/serialization and content-addressed staged backup with one durable manifest pointer only after storage/migration/compatibility audit. No extra DB or service. Check inaccessible path vs absent (is_file suppresses errors).
- #54/#56 overlap, prefer #56 subject to qualification; do not integrate both. #47/#50/#45 runs 47356893401/47356908805/47356921335 failed; later heads advanced, recheck exact-head CI. #57 diagnostic lost-update reproduction remains P0 state-owner work.
- Next: verify current provenance CI and quarantine gates, qualify backup stack #52/#56/#58, then fix truthful rollback outcomes with tests and investigate concurrent backup publication/metadata recovery. Continue #57 generation-checked transaction design separately. No merges, actual Core changes, router modification, release or installation.


## 2026-12-04 — native policy characterization PR #62

- New Draft [PR #62](https://github.com/Joka-kun/tachyon/pull/62), exact source `e0864534c6b97c8dc5a2b104c95b73c3a647e29c`, base `3820165767c77011d4fcd39957b8ed8322f09f80`. GitHub compare exactly src/config_gen.rs +144/-0; test-only.
- Three synthetic fixtures: native OutboundGroup membership isolation and empty-result preservation of raw/global groups; characterization of existing resolve_priority_balancer_named_tiers widening via unrelated priority pool; local ads ruleset registration/block before catchall and disabled section. No production rules or subscription credentials. The priority test documents baseline behavior, not desired strict admission semantics; future opt-in path must reject expansion outside eligible identities.
- CI [47358532223](https://github.com/Joka-kun/tachyon/actions/runs/47358532223) in_progress at observation, no passed tests claimed. Require full/light Rust qualification and exact generated graph parity. Local toolchain unavailable in earlier work; no local Rust run this pass.
- Parallel #60 checked subscription transaction and #61 Smart Detect transaction changes now open; avoid competing refresh merge implementation. Integrate future qualification result via checked transaction path after review. Exact native Core per-leaf semantics, identity mapping and fresh approved policy export remain prerequisites. Existing ads rule bytes still missing; synthetic fixture is not migration.
- Next: qualify #62; if baseline assumptions fail, correct fixture from observed generated config. Then opt-in OutboundGroup membership state, strict section/priority/fallback/selector intersection and UI parity, using existing native probe if proven sufficient. Keep original Core and router untouched. Beads hl4252bdf-fqh, hl4252bdf-w4q, hl4252bdf-tkmf. No production changes, merge or deployment.


### 2026-12-04 — canonical durable writer and shared checked transaction review

- #56 run [47354939688](https://github.com/Joka-kun/tachyon/actions/runs/47354939688) completed SUCCESS all four jobs, source 80c04acf218ce0eb02139bdb924c388417a200f3. Compared exact source to current head 564da599c87c96dcc2870be4d8e2bf481f173c47: only four PO/POT timestamp header updates. Canonical durable streaming writer with rename-failure and platform tests. Verified no open PR used #54 branch as base; closed duplicate [#54](https://github.com/Joka-kun/tachyon/pull/54) without merge, review comment 7414981467, preserved branch/history. #56 remains Draft, integrated-stack CI and corrected package provenance still HOLD. Beads f4dh/8u92 updated; #58 depends on #56, its prior run 47357597291 failed Rust formatting, Frontend/Packager passed. No source or runtime writes.
- Reviewed #60 subscription (observed head b7d77934463fce9e96c5e718cbc136340c35be63) and #61 Smart Detect (4047cf12bf31a0d47c8743aa43d95ac1c29ffc0a). Both duplicate ExpectedStore generation+exact compact JSON bytes and commit_transaction_checked in transaction.rs. Use a single shared implementation after #60 formatting/qualification; #61 should retain only Smart Detect callsites and unique nested unversioned mutation/ABA regressions. capture must be available in Light for subscriptions (do not retain Smart Detect-only cfg). Both verify before compile and under data write lock before publication; #60 also moves memory-only generation bump under lock and updates accepted attempt timestamps. #61 still syncs precomputed sync_list after commit, so postcommit mirror race and ignored persistence errors remain separate eh3 work. Need complete partial-writer migration, explicit full replacements, measured serialization/lock/RSS cost. No global lost-update fix claim. #60 run 47358202126 formatting failure at observation. Review posted https://github.com/Joka-kun/tachyon/pull/61#issuecomment-7414987042; Beads 0fvm updated. No second shared API or new PR created.
- #47 head observed 22a14801cf7836d035084f6a327c310b3546d3f8, run 47357803615 on 93ae6a903bccde941fba9de3df57c5804c608438 ShellCheck/Frontend PASS, Rust pending. #50 observed head 4f14ee0caaa5b6b26d175bc0f9e03f1592a7b47d, run 47357617354 on d248544440c466c6518aaf9ec0b9969aa857f437 ShellCheck/Frontend PASS, Rust pending; parent moved again, PR mergeable=false. Do not repeatedly cancel CI; reconcile stable exact heads. #51 all4 PASS, ready for review, source helper still must be reconciled with provenance stack. #52 all4 PASS, old package evidence HOLD. Next: finish package provenance proof, review/qualify #58 and #60/#61 common API, then JSON/UCI owner and UI, no merge into product, release, install, deployment or router/Core changes.


## 2026-12-04 14:53 UTC — verified installer transport and transaction consolidation

- #59 source 05ac1852d6c7dd7661ced52f9cbbb66f4deccc21; current head 151fb5e3e8477d3f8400feff496748443e0c19bf differs by four PO/POT timestamp files per diff. Run 47357669429: ShellCheck & Packager SUCCESS (includes new installer checksum fixtures), Frontend SUCCESS; Rust pending. Keep Draft; ARM64 provenance separate. 
- Source audit install.sh: download_file_once wget retry used --no-check-certificate for both orchestrator package and SHA256SUMS; the shared download path also accepted custom HTTP mirrors. Hash equality is not publisher authentication. 
- New Draft PR #63 https://github.com/Joka-kun/tachyon/pull/63 / Beads hl4252bdf-nmnb, exact source 14b675bab996778b7088b54591531a39d06b93c9, base #59 head 151fb5e3e8477d3f8400feff496748443e0c19bf; mergeable=true at readback. Only install.sh and tools/test_openwrt_pkg.py changed. Existing downloader accepts explicit strict policy from orchestrator package and manifest callers; reject initial non-HTTPS URL, curl --proto =https --proto-redir =https, wget IPv4/retry retains certificate checks. Legacy Core calls unchanged, no new dependencies or duplicated downloader. Eight fake curl/wget cases plus caller policy assertions added, not locally executed. Run 47358596312 queued at first check. 
- Compatibility caveat: orchestrator HTTP custom mirrors and devices lacking valid CA may fail instead of silently degrading. HTTPS mirrors remain trusted third parties; wget redirect behavior depends on implementation, so this is not end-to-end provenance or a release signature. Validate OpenWrt BusyBox/uclient-fetch/curl in disposable environment, and eventually evaluate signed manifests/native package signatures without adding runtime services. No actual network tests or installation.
- State architecture: #60 subscription (c9d9faf74c6724bee8e1e9f10f96b702318111a7) and #61 Smart Detect (4047cf12bf31a0d47c8743aa43d95ac1c29ffc0a) independently introduce the same ExpectedStore and commit_transaction_checked in transaction.rs from #39. #61 includes nested-unversioned and ABA tests. Review https://github.com/Joka-kun/tachyon/pull/60#issuecomment-7415008036: choose one checked transaction implementation after CI, transfer only other callsites, retain generation+bytes until direct writers are versioned, then measure/simplify. Capture plus two full JSON serializations under locks can increase CPU/RSS and cause conservative map-order conflicts; not measured. JSON/UCI mirror errors/post-commit race remain open. No parallel third implementation.
- CI checkpoint: #47 current head 93ae6a903bccde941fba9de3df57c5804c608438 run 47357803615 Frontend/ShellCheck PASS, Rust ongoing; older run 47357540720 cancelled. #50 older 47357617354 Frontend/ShellCheck PASS, Rust ongoing, current branch conflict with #47; avoid repeated resync during CI. #55 run 47354136039 three jobs PASS, ARM64 ongoing at check. #56 run 47354939688 three jobs PASS, ARM64 ongoing; #58 previous run 47357597291 failed formatting, latest head differs, recheck. #60 run 47357858220 cancelled after branch iteration, not qualified. #42 docs branch not mergeable at initial check, docs append remains scoped to existing branch.
- Next: verify #63 package tests and full CI, reconcile #59/#63 once green; stabilize #47/#50/#51/#53/#55; converge #60/#61 on one transaction implementation and #54/#56 on one writer; requalify exact APK/IPK evidence. Keep old artifacts quarantined. No merges, release, deployment, router/Tachyon Core modifications.


- #63 CI follow-up: run 47358596312 ShellCheck & Packager Check SUCCESS; frontend and Rust still in progress at last inspection. Keep Draft; no package deployment qualification.



## 2026-12-04 14:55 UTC — expanded ARM64 artifact audit and workflow recovery

### Artifact qualification matrix
- Independent extraction now covers PRs #39, #43, #44, #45, #51, #55 and #56. All seven artifacts have APK/IPK payload binaries equal to each other within the package, but their payload SHA-256 does not equal `build-info.binary_sha256`; all seven are quarantined.
- PR #50 is the only additional passing artifact: run `47354065081`, artifact `15852233188`, source commit `add0773e450440c6f176b1e2e858d76fc9d2129f`. APK/IPK payload SHA-256 equals `build-info.binary_sha256` and artifact-name source SHA equals `build-info.source_commit`. This is valid for that exact run commit only; PR #50 has since advanced to `4f14ee0caaa5b6b26d175bc0f9e03f1592a7b47d` and its parent PR #47 has advanced, so it is not current-head qualification.
- PR #47 has not yet produced a current-head ARM64 artifact.

### Current PR #47 workflow state
- Current PR #47 head: `22a14801cf7836d035084f6a327c310b3546d3f8` (generated frontend commit); source workflow commit: `93ae6a903bccde941fba9de3df57c5804c608438`.
- Run `47357803615` on `93ae6a9`: Frontend/Locale and ShellCheck/Packager SUCCESS; Rust Check/Test/Pure-Rust Audit still in musl cross-compilation; ARM64 package job gated.
- Runs `47356068643`, `473563...`, `47356455516` and `47356893401` failed before jobs were provisioned. The cause was duplicate YAML job blocks in the workflow; commit `b16c6ca86b41e18d3c86a385bef5dc4082a4b68c` removed the duplicate blocks. Current run `47357803615` has real jobs and is the first useful requalification after that repair.
- Current workflow no longer uses `git diff -I` or restores locale files based on a broad hunk filter. Generated locale metadata changes remain explicit in the generated commit, avoiding the earlier translation-hiding risk.
- The dashboard `render.ts` formatting change is isolated in source commit `f9863bf59ab208be86eb7689af210cd605fff397`; it is not part of generated assets.

### Related packaging and integrity PRs
- PR #50: full/light preflight rejects missing selected assets rather than falling back; Cargo gets `--locked` exactly once. Run `47354065081` package payload matched metadata for `add0773e`; branch now needs parent sync and a fresh run.
- PR #51: exact locale-header normalization/idempotence; all CI jobs passed in run `47353517308`. Its artifact still fails payload-to-metadata binding because it used the old package workflow. It remains a useful churn-reduction improvement, not a prerequisite for the current PR #47 safety guard.
- PR #55: fresh output-directory guard; all CI jobs passed in run `47354136039`. Reviewed against `.github/workflows/build.yml`: release matrix uses a fresh runner and invokes `build.sh` once per target into `dist/release-final`, so the guard is compatible with the existing release workflow. Its artifact used the old package workflow and is quarantined.
- PR #56: shared durable atomic writer; all CI jobs passed in run `47354939688`. Reuses a unique sibling temp file, hashes while streaming, sets executable mode before sync, fsyncs, atomically renames and best-effort syncs the parent directory; no new dependencies. The earlier rustfmt failure was fixed in `7f9ed9d9`; the artifact still used the old package workflow and is quarantined.

### Beads consistency
Two open Beads IDs, `hl4252bdf-hot` and `hl4252bdf-vd2`, currently describe the same exit-country reapplication and both are dependencies of `hl4252bdf-mee`. Concurrent task edits have not stabilized a single canonical ID; do not close or reassign either again in this checkpoint. GitHub PR #45 is the source of truth for the code change; task deduplication remains administrative follow-up.

### Next gates
1. Complete run `47357803615` on PR #47 and inspect the newly generated ARM64 artifact from its exact frontend-qualified source SHA.
2. Re-run all affected package candidates on the corrected workflow; keep the seven invalid artifacts quarantined.
3. Rebase PR #50 only after PR #47 is stable, then rerun and inspect its exact current-head artifact.
4. Keep PR #51 as an optional idempotence improvement; do not reintroduce broad diff-ignore or restore logic.
5. No merge, release, install, deployment, router or Tachyon Core changes.


### 2026-12-04 14:56 UTC — verified automatic rollback bound to current backup

- New Draft PR [#64](https://github.com/Joka-kun/tachyon/pull/64), Beads hl4252bdf-9scp depends on hl4252bdf-cehc (#58). Initial source bdb315367cb77ca04cede9b61ff078464678ef7c; corrected/synchronized head c88ab0c595d243f9a0742765f16308b8fc6af252 on exact latest observed #58 parent ff7c83686228c696e34ef5e476b8cf623a6a5b12. Non-force expected-SHA branch sync preserved parent generated locale assets. Compare: 0 behind, two files only src/snapshots.rs +36/-2, src/updater.rs +89/-38. No dependency or service.
- Source issue: install_core_binary_release ignored rollback result, unconditionally wrote old version marker and ignored restart result. It also read mutable backup metadata at rollback time, potentially restoring unrelated prior backup. create_required_backup now returns existing BinaryBackupMeta; automatic rollback uses captured receipt (SHA256/size), shares rollback_binary_from_meta with manual path. No new copy algorithm. No automatic rollback without a receipt from this update (including backup disabled/first install). If backup is overwritten with another binary, reject before publishing destination. Old version marker written only after verified restoration; errors logged. Separate rollback_status values not_attempted, failed, binary_restored_restart_failed, binary_restored_started; success remains false for failed update, latest_version is target, changed reflects binary replacement only. Do not equate start Ok with complete network health.
- Regression fixture: create backup v1, overwrite backup with same-length v2, v1 receipt rejects and leaves target intact, v2 receipt restores exact bytes. Static source reviewed; Rust toolchain unavailable locally, fixture not executed. Initial CI 47358790784 ShellCheck/Packager SUCCESS; Rust failed rustfmt (job 145130370960), no Clippy/unit tests; corrected exact formatting and inherited parent formatting fix. Run [47358987943](https://github.com/Joka-kun/tachyon/actions/runs/47358987943) pending at observation. Keep Draft pending full CI and staged update/restart fault injection.
- Limits: APK DB, edition markers, installed-build manifest, runtime version cache and actual Core health are not a single transaction. Current rollback receipt protects bytes, not concurrent ownership of the entire update. Existing backup binary+meta pair remains non-atomic across crash. Next audit shared component job lock and state/metadata publication, verify exact version/edition identity and package manager behavior before consolidating duplicate pre-backup calls. No extra DB or services; retain manual rollback compatibility.
- Queue: #60 subscription checked transaction, #61 Smart Detect checked transaction, #62 native Google/Yandex integration fixtures, #63 installer TLS verification are already open; do not duplicate. #51 ready, run 47353517308 SUCCESS per previous verified checkpoint. #47/#50 moving heads still require final provenance/combined CI; old artifacts HOLD. #54/#56 duplicate alternatives; #52/#56/#58/#64 stacked backup path. No merge into product, release, actual Tachyon Core changes or router deployment.


## 2026-12-04 — reusable native URL probe boundary PR #65

- New Draft [PR #65](https://github.com/Joka-kun/tachyon/pull/65), code `b25ad7fe84f18bc991140ff79468367f8630ddf3`, base `3820165767c77011d4fcd39957b8ed8322f09f80`. GitHub compare exactly core_mgr.rs +62/-0, ubus_bridge.rs +3/-50. No new dependency.
- Extracted existing handle_probe_outbound_url_batch transport block into CoreManager::probe_outbound_url_delays(self: &Arc<Self>, targets, target_url, timeout_ms). UBUS still owns target collection, display metadata, sorting and response schema. Preserved 24-target chunks, timeout clamp 1000..10000, native POST /tachyon/delay-batch, individual GET /proxies/{tag}/delay fallback only if batch response unavailable, missing/zero result handling. No direct TCP fallback or telemetry mutation. Do not equate positive delay with Google service/account eligibility. This is a preparatory boundary, not a feature implementation or proven improvement in throughput.
- [CI 47359231337](https://github.com/Joka-kun/tachyon/actions/runs/47359231337) in_progress at observation, no local Rust execution. #62 baseline run 47358532223 still in_progress; ShellCheck & Packager and Frontend jobs success, Rust running when checked. No test PASS claim beyond completed jobs.
- Integration sequencing: #44/#45 modify diagnostics/bridge and #60 subscription transaction; recheck diff/rebase and exact-source CI after authorized integration. Do not duplicate #60 checked transaction. Next qualify native Core URL API response semantics and per-leaf path, then implement identity-bound opt-in OutboundGroup membership with strict nested priority/fallback/selector intersection and dashboard parity. Exact Yandex ads rules remain unavailable; no fabricated list or live export bypass. See tasks hl4252bdf-fqh, hl4252bdf-w4q, hl4252bdf-tkmf.
- Core, upstream, working router unchanged; no merge, release or deployment.


### 2026-12-04 — checked REST settings/sections candidate (#66)

- Source inventory on #60 exact source c29a27167e8f893325ae576043d93b2fe2bcf8bd: src/api.rs contains 30 dispatch calls to commit_and_sync (including 3 full replacement calls: PUT/store or wizard, profile restore and raw restore; 27 partial or legacy-import calls). Do not apply snapshot CAS indiscriminately to explicit replacement paths. Restore currently changes compatibility snapshot/certificates before transaction validation and ignores pre-restore snapshot error; requires separate staging/rollback design. No claim of restore fix.
- New Draft [PR #66](https://github.com/Joka-kun/tachyon/pull/66), source [3b33951](https://github.com/Joka-kun/tachyon/commit/3b33951bc54d994e9492be0ad8b178d9969a37cf), parent c29a27167e8f893325ae576043d93b2fe2bcf8bd (#60). Exact compare only src/api.rs +75/-6. Reuses existing ExpectedStore/commit_transaction_checked; one capture_partial_edit under a data read lock returns expected plus boxed candidate, one checked helper retains source=save and calls shared sync_committed_store after successful commit. Migrate settings/save (+agent/v1/config/set alias), sections/save, sections/delete. Keep existing HTTP 400/error envelope and no blind retry; 24 partial/import calls and 3 replacement calls remain unchanged. Preserve launcher/reload success behavior. Mirror clone/sync race and ignored persistence errors remain separate eh3; no full concurrency or REST contract qualification claim. Regression test changes independent section label and generation after capturing candidate, asserts conflict, live label survives, persisted bytes unchanged. No local Rust execution; CI [47359521696](https://github.com/Joka-kun/tachyon/actions/runs/47359521696) active. Parent #60 advanced to 94b26b17728123585d1dce94c75e6f2b21d05624; compare exact parent changes only four PO/POT date headers, PR #66 mergeable=true, Draft. Beads 0fvm updated. 
- #47 run 47357803615 Frontend/ShellCheck PASS, Rust pending at observation; head 22a14801 differs from tested 93ae6a9 only four date headers. #50 run 47357617354 Frontend/ShellCheck PASS, Rust pending; parent conflict remains after advance, wait for stable exact CI before branch reconciliation. #51 source helper not merged into #47. #60 and #61 active CI; shared primitive consolidation pending, do not port duplicate transaction.rs. #64 automatic rollback and #65 native CoreManager URL probe already active; no duplicate implementation. Prior #54 closed unmerged, #56 canonical. Next: qualify #60 and #66, migrate remaining partial callers in batches, preserve explicit full replacement semantics, measure serializer/lock costs, coordinate #61 and eh3. No production/router/Core change, merge, release or deployment.



### PR #47 frontend artifact inspection — 2026-12-04 14:58 UTC

Downloaded generated-frontend artifact `15852478243` from run `47357803615`. Its `SHA256SUMS` validates. `source-commit.txt` records tested source `93ae6a903bccde941fba9de3df57c5804c608438`. The generated patch changes only the two gettext date headers (`POT-Creation-Date` and `PO-Revision-Date`) in four PO/POT files; no translation message body or frontend bundle changed. The frontend job then qualified package source commit `22a14801cf7836d035084f6a327c310b3546d3f8`.

This confirms the current no-filter approach is safe but still creates timestamp-only generated commits. PR #51's locale idempotence helper can remove that churn after its full CI review. PR #47 run `47357803615` remains in progress in Rust ARMv6/ARMv7 release build; ARM64 package artifact has not yet been uploaded.


## 2026-12-04 — проверка консолидации checked transactions (PR #60/#61)

- #60 run 47359210948 failed only rustfmt (job 145131960578, core_mgr.rs:6050; collapse expected.ensure_current onto one line). #61 run 47358048035 progressed to ARMv6/ARMv7 after frontend and shell PASS. Prepared exact two-parent integration candidate 6d6fc8283811cf20b1279c14d0fa4187fcaff490, compare against #61: only core_mgr, removal of capture cfg gate, generated locale headers. Before publication #60 advanced concurrently from 94b26b1 to 2051a7a6a29cb392d13941d151ae294b21aca19c; stopped, no ref update. Do not publish obsolete candidate.
- Verified already-published #60 source 2051a7a: one ExpectedStore and commit_transaction_checked, capture ungated, smart_detect blob 8079c1134739b2da81c3f8a05c747a29b4cc0a29 exactly #61; core_mgr blob 517c653117724618b353d2e917a18de8a0126a38 equals prepared corrected subscription code. Three regression functions nested unversioned, optimistic/ABA, stale candidate; combined CI 47359602326 in progress. #60 is preferred single candidate pending tests/review, not yet qualified. Review https://github.com/Joka-kun/tachyon/pull/61#issuecomment-7415154928 and Beads 0fvm updated. Keep #61 independent evidence until integrated result; #66 REST partial writers stacked on older #60, reconcile stable parent and avoid duplicate primitives. Remaining REST/UBUS/UCI/Telegram/watchdog and postcommit mirror durability, performance measurement unresolved.
- Prior CI checks: #55 run 47354136039 all four SUCCESS; old artifact quarantined. #50 run 47354065081 all four SUCCESS; docs report independent payload match for that exact older source only. #50 current head 4f14ee0 remains conflicted with #47. #47 source run 47357803615 Frontend/ShellCheck SUCCESS Rust ongoing, new exact evidence required. #59 47357669429 and #63 47358596312 Frontend/ShellCheck SUCCESS, Rust ongoing. #54 verified closed without merge; #56 single durable-writer candidate. #64 verified rollback PR active, #62 native policy fixtures active; avoid duplicates.
- No merge, branch overwrite, release, install, router or Core changes in this pass. Next: finish combined #60 CI, migrate #66 and remaining writers to one checked API; close superseded #61 only after integrated review; qualify #47 artifact and reconcile packaging stack. 



### PR #53 — deterministic release timestamps

PR #53 sets `SOURCE_DATE_EPOCH` once from the checked-out source commit in the existing release matrix, after verifying `HEAD == TACHYON_BUILD_COMMIT`. Both existing package builders already honor the variable. OpenWrt package tests verify stable APK/IPK bytes despite source-file mtime changes and verify that changing the epoch changes package metadata; existing Entware tests already exercise deterministic tarball output with a fixed epoch. No new dependencies or runtime changes.

Run `47353943397` passed on code commit `4ff3b4c448b7bc6e5ea9a9205dea7feb790970d3`; current PR head `84494a6992a7fa336cac7ea48ae6356553a1ba90` is a generated PO/POT timestamp-only [skip ci] child. The actual release matrix was not executed, so keep PR #53 Draft until a controlled release-workflow dry run verifies all architecture outputs.


### 2026-12-04 — reconcile checked REST with consolidated subscription/Smart Detect

- Exact #66 run 47359521696 on 3b33951bc54d994e9492be0ad8b178d9969a37cf: Frontend and ShellCheck/Packager SUCCESS; Rust failed Check formatting, ARM64 skipped. Read raw job 145132985390: only api.rs assertion multiline and inherited core_mgr.rs:6050 expected.ensure_current formatting differences; no Rust tests executed in this run.
- Published non-force two-parent synchronization [2f721d32](https://github.com/Joka-kun/tachyon/commit/2f721d32b14966d3a9f431caab502296a636bf4b) on #66 from child 64f6d805c0a6900900ffd01c14ebfc2905e4b2ad and #60 f895202f05c76268261fb9a576fb68f20dc35dc3. Parent contains consolidated subscription + Smart Detect shared ExpectedStore and corrected core_mgr formatting; parent api.rs blob identical to original #66 base. Child REST code retained, exact rustfmt assertion correction only. GitHub compare vs latest parent: 0 behind, exactly src/api.rs +78/-6. PR mergeable=true, Draft. New CI [47360078480](https://github.com/Joka-kun/tachyon/actions/runs/47360078480) active; no qualification claim. Beads 0fvm updated. No new dependencies/PRs. #60 run 47359602326 on 2051a7a6a29cb392d13941d151ae294b21aca19c frontend/shell PASS, Rust ongoing at observation; current f895202f differs only four locale date headers by compare. #61 independent run 47358048035 ongoing; do not close before combined result. Remaining 24 partial REST calls, JSON/UCI mirror errors, explicit restore side effects and serializer cost remain open. Avoid further migration until shared base tested.
- Package evidence: ROADMAP records older #50 run 47354065081 artifact 15852233188 independently verified exact payload/source binding, not current-head acceptance; seven other old artifacts quarantined. #47 run 47357803615 and #50 run 47357617354 Rust ongoing, frontend/shell PASS at observation. Do not repeatedly cancel active CI or force branch updates. #50 needs stable parent reconciliation after result. Next: qualify #60/#66, retire duplicate #61 only after integrated proof, then extend REST incrementally and continue compatibility owner eh3. No merge into product, release, install, router or Tachyon Core changes.


### 2026-12-04 15:01 UTC — shared in-process binary lifecycle admission

- New Draft PR [#67](https://github.com/Joka-kun/tachyon/pull/67), Beads hl4252bdf-hyyi depends on hl4252bdf-9scp (#64). Initial source f9cecdeee2f23304a151e3bd125610cae9cef546, exact base #64 409c0de445a98cbf933b7253e6cd3851811e5ff7. Compare exactly src/updater.rs +124/-24, src/core_mgr.rs +20/-1. First run 47359922464 ShellCheck/Packager SUCCESS; Rust failed at formatting only (job 145134409320), no tests executed. Applied exact rustfmt change in 9c28a15ed70c145acc97f149e2eb0ac058a6e77b. Recheck new CI, no new dependencies/services.
- Source inventory: updater start_component_action and run_component_job directly dispatch release installation; switch_edition (spawned) and switch_edition_cli directly invoke both installers, previously write preferences before job creation. REST /api/components/action and UBUS fallback directly call CoreManager::component_action (manual backup/rollback, stop/restart/reload, set_variant and legacy pre-backup). Existing AUTO_UPDATE_IN_FLIGHT/LIST_UPDATE_IN_FLIGHT protect only respective schedulers, not all binary lifecycle operations. Component job IDs were component/action/second and could collide on status/log/staging.
- Reuse AtomicBool + existing RAII ResetBoolOnDrop, nonblocking admission before actual install spawn and edition preference writes, move guard into async worker. Direct CoreManager binary action admits through same owner except read-only check. Background fallback calls CoreManager without holding an install guard, avoiding recursive acquisition. One install predicate drives both admission and dispatch; preserve install_version tag only, existing aliases. Busy returns explicit failure; no queue. Job IDs reuse existing crypto_gen::generate_hex(8) and bounded sanitized action (24 chars, <=80 chars with fixed prefixes), reduce same-second collision risk. Existing status schema otherwise retained.
- Added local flag test (duplicate rejected, release allows retry), install predicate aliases and same-second job ID/sanitizer checks. Local Rust unavailable; CI compilation and tests pending. Need real concurrent dispatch/backup/edition fixture, verify frontend/job ID consumers, check cancellation while spawn_blocking is running and cross-process CLI/package manager exclusion. This is an in-process admission guard, not a transaction across files or a cross-process lock; direct stop/start/reload outside component_action and background network actions remain out of scope. Busy response compatibility and false success in manual rollback still need verification. Avoid claiming all updates serialized or performance improved.
- #54 duplicate closed since previous checkpoint; #56 remains canonical candidate. #64 current parent code may advance; recheck before integration. #60/#61/#66 cover checked state transactions, #62/#65 policy/probe, #59/#63 installer integrity; no duplicate implementation. Existing package artifacts quarantine applies; no merge/release/router/Core modification.
- Next: qualify #67 and its #52/#56/#58/#64 stack; audit existing component owner/cancellation and package-manager coordination before selecting cross-process locking strategy; remove redundant prebackup only after entrypoint parity. Stabilize #47/#50 and exact package evidence; continue single state owner and policy integration. 


## 2026-12-04 — native policy fixture correction and probe regression

- PR #62 initial CI 47358532223 completed failure: 777 passed, 2 failed. Formatting and Clippy passed. Priority-pool widening characterization passed. Failures were synthetic service group membership (actual [] vs NodeA) and ads block ordering (first rule using FixtureNode was not necessarily catchall). Source prefix_matches_tag matches source ID/name/prefix or bracket/space/underscore forms, not bare node name; existing bypass fixture also distinguishes catchall from scoped routes.
- Corrected only tests in PR #62 commit `d044e4b72c914c329783c3ed84288e04c7965022`: anchored include_regex and outbound/action-only unconditional catchall assertion. New CI [47360082098](https://github.com/Joka-kun/tachyon/actions/runs/47360082098) in_progress. Do not claim corrected fixtures pass yet.
- PR #65 test commit `2f94658c4222c768580cf4eb2fd09175d5a230cd`: reused existing local mock Clash server; positive delay, zero, missing, unexpected tag; no individual fallback for valid partial batch, fallback to individual Core API for absent results map, no telemetry mutation. New CI [47360270294](https://github.com/Joka-kun/tachyon/actions/runs/47360270294) pending; initial #65 47359231337 still in_progress. This fixture verifies orchestration, not actual Core service semantics or leaf-path proof. No local Rust execution.
- Beads hl4252bdf-fqh updated; ads task hl4252bdf-tkmf remains gated on exact existing rule export. Do not implement strict group admission until baseline tests qualified; no parallel duplicate subscription transaction (#60) or REST transaction (#66). Next qualify real Core per-leaf API, identity/freshness model, strict group/priority/fallback/selector intersection and dashboard parity. No router/Core/production changes, no merge/deployment.


## 2026-12-04 — REST transaction migration: device metadata, UI preferences, quota and assignment

- Current #66 was already synchronized in parallel from 2f721d32 to 4f8abcf2c3726f7927a66399f2e2588d2d9254ff, with reorder/toggle and condition save/delete migrated; did not duplicate.
- Published own commit 18bbcc1b7ce5aeb1cccd2f21db21f240e8e230c6 on existing Draft PR #66 https://github.com/Joka-kun/tachyon/pull/66 (base #60 f895202f05c76268261fb9a576fb68f20dc35dc3 at observation). Compare against 4f8abcf2: exactly src/api.rs +65/-8; new blob 730fefc32e1715dde40a4b3e3a1f8a9e279912ca. Migrated /api/devices/meta, /api/ui/prefs, /api/profiles/quota and /api/devices/assign to existing capture_partial_edit and commit_and_sync_checked. Preserve request validation, existing error envelope/status, quota action, feature gates, reload behavior, no automatic retry. Added fixture test_ui_preferences_edit_preserves_concurrent_device_metadata: stale preferences candidate must reject when independent device_registry entry changes without generation bump, preserving live edit, original disk bytes and absence of LKG. No new dependency or new PR. Readback confirms all four use checked path, no unchecked call in those arms. At exact source: 11 of 30 dispatch commit_and_sync calls checked, 19 unchecked (3 intentional full replacements, 16 partial/import). Counts are callsites, not all project writers. CI 47360542522 pending; tests added, not executed locally. PR mergeable=true, Draft.
- #60 combined run 47359602326 Frontend/ShellCheck PASS; Rust at unit tests. #66 old 47359521696 formatting failure, run 47360078480 cancelled; new exact CI necessary. #47 run 47357803615 Frontend/ShellCheck PASS; Rust ARMv6/v7 packaging ongoing; no promotion. #67 binary operation owner active, avoid duplicate.
- Compatibility audit exact parent: json_sections_store external UCI reload captures mtime before read and takes cache write lock later; replaces cache and advances receipt before ignoring JSON write failure (ubus_bridge.rs:175–195). persist_json_sections ignores both output failures (201–218). sync_uci_to_rust_store_inner (15910+) captures compatibility snapshot then separately clones live store, imports it and unchecked commits; caller uci add (2450+) ignores sync error and returns 0. A CAS on live store alone cannot reject an old mirror snapshot captured before a newer live edit; need single compatibility revision/ownership and checked publication, not just another lock or unconditional retry. Do not mix this change into already blocked eh3 extraction; design/test deterministic two-phase interleavings and injected path failures, do not claim reproduction from static audit. Preserve external UCI edit compatibility and explicit full replacement.
- Next: qualify #60/#66 and update exact heads; migrate remaining 16 partial/import REST callsites in scoped batches, maintain explicit 3 replacements; consolidate mirror ownership and error propagation after eh3 prerequisites. No merge, release, deploy, router/Core changes.


- #66 CI follow-up: run 47360542522 ShellCheck/Packager SUCCESS; Rust failed cargo fmt before tests (job 145136699989). Log identified only quota handler send_json wrapping and existing LKG assertion wrapping. Exact formatting-only correction `0c2c358e328957688eeddf894e6a0c8f5149efad`, source blob `952988a1901118711bd898589f4f02677895f2e8`; no logic changes. New CI required. No local Rust test PASS or full qualification claim.


## 2026-12-04 15:06 UTC — checked transaction consolidation and REST migration

- PR #60 is now the canonical combined checked-transaction branch: subscription refresh + Smart Detect share one ExpectedStore implementation. Run 47359602326: Frontend/Locale, ShellCheck/Packager, Rust fmt, Clippy, unit tests, Pure-Rust audit, MIPS32 and musl all PASS; ARMv6/ARMv7 packaging is still running; ARM64 is gated; no artifact yet.
- PR #61 is marked superseded by #60 and remains Draft as a source reference until #60 exact-head CI completes. Do not merge it independently.
- PR #66 is stacked on #60 and now applies checked snapshots to 11 REST route arms: settings/save + agent/config/set alias; sections save/delete/reorder; section toggle; conditions save/delete; device registry; UI preferences; profile quota; device-to-profile/section assignment. Current HEAD 0c2c358e328957688eeddf894e6a0c8f5149efad; run 47360824346 is in progress (ShellCheck PASS; Frontend/Rust Clippy in progress). Previous run 47360286620 was cancelled before Rust steps and is not qualification evidence.
- PR #57 evidence run 47357465368 now confirms the complete lost update: accepted=true; live_label and persisted_label both reverted to baseline; live_quic and persisted_quic became all; core_unchanged=false. The stale candidate changed live RouterStore, persisted store and generated Core config. This is confirmed data loss.
- New mirror-authority hazard: a checked live-store snapshot alone cannot reject an old JSON/UCI mirror snapshot if the importer later clones a fresh live store and overlays the stale mirror data. Track mirror source revision/mtime/content and distinguish explicit external edits from self-generated mirrors before importing. Preserve external UCI/JSON edit semantics; do not blindly suppress imports.
- Next: finish exact-head CI for #60 and #66; consolidate PR66 on the canonical #60 branch; complete inventory of remaining partial REST writers plus UBUS/Telegram/watchdog/UCI; design mirror version/authority and persistence-failure handling with eh3. No merge/deployment or router/Core changes.


### 2026-12-04 — REST coverage verification and remaining stale-input/mirror boundaries

- Exact #66 0c2c358e328957688eeddf894e6a0c8f5149efad initially had 11/27 partial calls checked. Parallel changes advanced to 95a91b79e2dfe9c415a7b8ecdbc12b2c118c2add (18 checked) and 2d2175073b51ec10f74392d67fd209ebc23e779c (25 checked). Recounted exact api.rs, 30 total dispatch commits, 25 checked, 2 unchecked partial/import (telegram/save and system/import-legacy), 3 explicit replacements (store/wizard and two restore paths). Stopped prepared migration before any duplicate source commit or ref mutation. Counts reflect source coverage, not tested concurrency or all application writers.
- Source/save on 2d217507 captures ExpectedStore after awaited parse_subscription_payload_via_core_or_fallback, allowing same-source edit/delete during parse to be overwritten by earlier request payload before CAS capture. Static source risk, not yet reproduced. Review https://github.com/Joka-kun/tachyon/pull/66#issuecomment-7415353921 asks capture before first await (after cheap validation), keep lock released during parse, deterministic same-ID mutation/deletion fixture. Global revision may conservatively reject unrelated edits during parsing; measure before per-source revision complexity. Stale client payload requires separate revision/precondition contract. No automatic retry.
- Telegram/save calls general commit_and_sync then separate sync_telegram_section_to_json(saved_tg) using pre-commit copy. Generic converter store.rs:9392 struct_to_json_section emits admin_ids as scalar array, omits empty strings, preserves unknown legacy aliases; bridge.rs:250–320 specialized mapping uses CSV admin_ids, explicit empty strings and removes allowed_chat_ids/admin_id/polling_interval. Repeated sync can create different representations and reapply old fields after newer commit. Do not remove specialized writer blindly: audit bridge callers 14522/14546, API, frontend/UCI parser, preserve compatibility and define one canonical mapping with round-trip, idempotence and stale-write tests. Coordinate eh3; no new serializer or DB. Legacy import reads UCI and cached sources into candidate (store.rs:5155–5193); check import semantics separately from explicit full replacements, no live import. Beads 0fvm updated.
- #47 run 47357803615 and #50 run 47357617354 Rust/Frontend/ShellCheck SUCCESS at observation, both ARM64 jobs in_progress. #47 source 93ae6a9/current generated 22a14801; #50 run source d248544/current 4f14ee0 conflicted with moving parent; finish artifact verification before sync. #60 run 47359602326 Frontend/ShellCheck PASS, Rust ongoing at observation. #66 run 47360824346 on older 0c2c358 ShellCheck PASS, Rust/Frontend pending at observation; parallel advances require exact-head CI recheck. Next: qualify consolidated stack, finish two remaining partial calls, fix pre-capture source race, consolidate Telegram/Smart Detect mirror ownership and error propagation; preserve old artifact quarantine. No new source commit, no duplicate PR, no merge, release, install, router or Core changes in this pass.


## 2026-12-04 — Core probe semantic audit and CI correction

- PR #62 retry 47360082098 failed only cargo fmt --all --check before unit tests; exact rustfmt diff applied to src/config_gen.rs in `a34c6457985edd8bce55e5c32209443070cd2e33`. [CI 47361027116](https://github.com/Joka-kun/tachyon/actions/runs/47361027116) in_progress. Previous 777 passed/2 failed remains the last completed unit run. No runtime change.
- PR #65 47359231337 cancelled, newer 47360270294 in_progress; Frontend and ShellCheck/Packager passed, Rust running. No full PASS.
- Read original Dushnilin/tachyon-core main exact `2bb66892840edcc0c54e92618085997b041f4414` (not confirmed installed binary revision). crates/core-runtime/src/clash_api.rs:1469 delay_test uses router.connect_index(index,target), TLS probe, HEAD, then accepts second whitespace token of response without checking status class; positive delay can occur on HTTP 403. outbound/urltest.rs:384 probe_once requires status.starts_with('2') after GET headers; this is group health selection, not identity-bound service admission. Existing TLS tests cover trusted/untrusted certificates, not Google semantics. Manual RTT probe cannot be sole admission authority.
- Core docs/04-api-and-cli/clash-and-tachyon-api.md advertise POST /tachyon/connection-test with explicit outbound override and dns/rule/outbound/detour/resolve/tcp/tls/http stages, plus delay-batch. Candidate for native semantic probe, but corresponding handlers not found in inspected main clash_api.rs; docs alone are not capability proof. Need exact installed/release Core version/hash and isolated fixture for explicit leaf, 2xx/403/429/redirect/timeout/TLS failure, no direct fallback or selector mutation. If unavailable, reuse existing strict service HTTPS helper through bounded isolated per-leaf path; no additional permanent daemon, no Core patch. Do not equate transport reachability with account eligibility. Prefer one shared bounded probe primitive.
- Read-only router core-health: running telemetry 80 outbounds, RSS 36986880 bytes, FakeIP v4 2469/16384, evictions 0. No exact live Core SHA, no A/B or semantic success claim. No network probe or config change on router.
- Next: qualify #62/#65, confirm native connection-test capability at exact release, then implement identity-bound opt-in OutboundGroup strict membership with UI parity. Yandex existing policy bytes still not exported. Beads hl4252bdf-fqh, hl4252bdf-w4q, hl4252bdf-tkmf. No merge/release/deployment.


### 2026-12-04 15:08 UTC — unify streamed executable installation

- New Draft PR [#68](https://github.com/Joka-kun/tachyon/pull/68), Beads hl4252bdf-vnt0 depends on hl4252bdf-hyyi (#67). Initial code b6b3777d0f313e382d6e24576c7a1d5446f6f6bc, exact parent #67 942be0d2aec07129f7c1a3d986e4621f670f31a2. Compare only snapshots.rs +3/-3 and updater.rs +47/-46. Removed separate atomic_swap_binary; reuse existing snapshot streaming SHA/size, binary_matches and verified stream_copy_executable via platform writer. Entware previously read whole binary into heap; new copy uses 64 KiB buffer, extra hash pass adds I/O. Preserve Entware skip identical contents and repair mode (propagate chmod error), OpenWrt always replaces. No dependencies or services. SHA here binds staged source to copied bytes, not independent package authenticity.
- Extended existing BUG007 fixture: byte equality, executable mode, no leaked temp, identical Entware inode retained with permission repair, rename error preserves destination directory. Local Rust unavailable, tests not executed locally. CI 47361220820 ShellCheck/Packager SUCCESS; Rust failed rustfmt only on widened visibility function signature (job 145138951088). Exact formatting correction 5b90c1910bc3dc3d6cd352278a72f6818818c5d0, no logic changes. Recheck new CI. Need real OpenWrt/Entware, symlink/overlay and RSS/I/O measurement; no overall performance gain claimed.
- #64 CI 47358987943 confirmed Full 784 passed, Light 616 passed/1 failed: ubus_bridge::tests::masque_node_rename_persists_active_selected_tag_across_save_and_apply_sync at line 22307:70 (Main); ShellCheck/Frontend passed, package skipped. Failure in unrelated-looking area is not established flaky or caused by rollback; investigate test isolation and rerun, do not mark #64 qualified. #67 run 47360158411 active at inspection. #54 closed; #56 canonical candidate. #60/#66 checked transactions and #62/#65 policy/probe active; avoid duplicates.
- Cross-process audit: inspected updater, platform, core_mgr, Cargo manifest, install.sh and OpenWrt init; no shared binary lifecycle filesystem lock found in those Rust/installer paths (install.sh flock string only legacy hotplug cleanup). No rust-version field/toolchain manifest found in inspected checkout. Do not select lock API until minimum toolchain, runtime lock path, CLI/service/packager cooperation and cancellation semantics tested. Legacy CoreManager component_action still pre-backs-up update/install/reinstall before dispatch; fallback unsupported binary actions, REST behavior must be mapped before deleting. No change to this path this cycle.
- Next: qualify #64/#67/#68; isolate Light test failure and review package provenance #47/#50. Evaluate native cross-process advisory lock (without extra daemon) and explicit updater ownership of legacy direct calls; remove prebackup only after parity. Metadata/edition/package database consistency still open. No merge, release, actual router/Core changes.


### 2026-12-04 — independent package qualification and Full/Light reconciliation

- Exact #47 run [47357803615](https://github.com/Joka-kun/tachyon/actions/runs/47357803615) and #50 run [47357617354](https://github.com/Joka-kun/tachyon/actions/runs/47357617354) both completed SUCCESS all four jobs. Downloaded actual artifacts 15854139068 and 15855287203 via GitHub, independently parsed ZIP and tar archives in disposable container, verified archive SHA256 against GitHub digest, each SHA256SUMS entry, APK usr/bin/tachyon and IPK data.tar.gz ./usr/bin/tachyon byte equality, metadata binary SHA256, ELF64 little-endian e_machine=183 AArch64, no PT_INTERP. Did not execute binary. Both 5140216 bytes, Full edition. #47 ZIP SHA256 5d29a6bea8e0217166b07813e7f1dd80419318517055bdfe21cf87de73522c35; binary 77e59f7dacffe025262745929b7036c52e0e316d87e4e18450cdddce9aac5c62; tested 93ae6a903bccde941fba9de3df57c5804c608438, package 22a14801cf7836d035084f6a327c310b3546d3f8. #50 ZIP SHA256 159405bdc511888bd23f62aa013b84f04a23ec9e944e6912bd79d2ec8a62c736; binary e09e443f057bea0392f5d0b7f7f6d5c36f80a149a833846737502ddfa2e1b9e2; tested d248544440c466c6518aaf9ec0b9969aa857f437, package 4f14ee0caaa5b6b26d175bc0f9e03f1592a7b47d. Artifact name and source metadata agree in both, exact-head lineage date-only per earlier compare. Both report Cargo.lock SHA256 c30fbb37c2733cec026f228b4fd84b169c6cc179119dbf8ac165d73534771e27. Exact package evidence PASS; not release signature, real device lifecycle test or runtime performance proof; prior mismatched artifacts remain HOLD.
- After both runs finished, reconciled #50 via non-force expected-SHA two-parent merge commit [8b96506](https://github.com/Joka-kun/tachyon/commit/8b96506f74d92be1e84aa7503148c0e657538334), child 4f14ee0 and parent #47 22a14801. Exact parent tree plus preserved build/test blobs and 17 CI lines; compare 0 behind, ci.yml +17/-0, build.sh +22/-5, tools/test_openwrt_pkg.py +57/-0. PR #50 mergeable=true, Draft. New [47361995943](https://github.com/Joka-kun/tachyon/actions/runs/47361995943) in_progress. Requalify new exact package, do not transfer prior PASS to new commit. No PR merge/promotion. Beads bgp/2is8 updated.
- REST #66 head 6feeccf200f6a53bf38b45f03d6839d0f60fcbc9: source inspection counts all 27/27 partial/import dispatch calls now checked and only three deliberate full replacements unchecked. Source/save still captures after awaited parse; prior review open. Telegram double sync still present, new capture uses ? on error (verify response compatibility). Run 47361240018 on ba3678d73d49e75e431b860e2d6c9154fb226337 Frontend/ShellCheck PASS, Rust ongoing at observation. #60 run 47359602326 Frontend/ShellCheck PASS, Rust ongoing; no final qualification yet. Next: verify current #50 artifact after CI, combine #51 source-level idempotence and release output/epoch improvements in stable qualification branch only after review; finish #60/#66 qualification, source pre-capture and single mirror ownership. No Core, router, release, install or deployment changes.


## 2026-12-04 — checked client ticket import and independent ARM64 provenance proof

- Current #66 head ba3678d73d49e75e431b860e2d6c9154fb226337 independently read: 27/27 partial/import dispatch callsites using commit_and_sync_checked, remaining 3 calls through unchecked commit_and_sync are intentional PUT/store/wizard and two /api/restore replacements. This is coverage of that helper's callsites, not all project writers. Run 47361240018 Frontend/ShellCheck SUCCESS, Rust at unit tests; do not interrupt. #60 run 47359602326 Frontend/ShellCheck PASS, Rust ARMv6/v7 packaging ongoing. Auth direct mutation/save, snapshot/ticket paths, JSON/UCI mirror authority and postcommit errors remain separate.
- New Draft PR #69 https://github.com/Joka-kun/tachyon/pull/69 / Beads hl4252bdf-qkih, initial commit 194f1441daf41f0d053469e56f6a7de3dc58b4ca on exact #60 f895202f05c76268261fb9a576fb68f20dc35dc3. One file src/snapshots.rs +101/-18. Client ticket is additive merge, not a full replacement: stage_client_transfer_ticket reuses identical staging logic, capture ExpectedStore under same read lock as boxed candidate, commit checked with source=ticket_import; original response/error schema and existing roundtrip retained. New deterministic fixture stages ticket, simulates independent section edit, asserts conflict, no imported subscription, unchanged persisted bytes and absent LKG. No new dependency/service, no change to profile merge/replace, certificate restoration or postcommit mirrors. CI 47361732440 ShellCheck/Packager SUCCESS; Rust failed solely rustfmt assertion wrapping (job 145140782213); corrected exact hunk in b99f50cd0863deab8b80653770f26804336132c1 on generated locale child 4cde188c. Full CI still required; no local Rust execution. Stacked independently on #60, not touching active #66.
- Independent artifact qualification: #47 run 47357803615 all four jobs SUCCESS, workflow source 93ae6a903bccde941fba9de3df57c5804c608438, package source 22a14801cf7836d035084f6a327c310b3546d3f8 (current PR head at check), compare only four PO/POT date changes. Downloaded exact artifact 15854139068 ZIP; digest 5d29a6bea8e0217166b07813e7f1dd80419318517055bdfe21cf87de73522c35 matches API. All 6 SHA256SUMS entries OK. Extracted APK usr/bin/tachyon and IPK data.tar.gz usr/bin/tachyon, cmp identical, 5140216 bytes, both SHA256 77e59f7dacffe025262745929b7036c52e0e316d87e4e18450cdddce9aac5c62 matches build-info.binary_sha256. Artifact-name commit matches source_commit and tested_source_commit matches run. readelf confirms ELF64 AArch64 EXEC little endian, no INTERP/dynamic section. Beads bgp updated and independent evidence posted https://github.com/Joka-kun/tachyon/pull/47#issuecomment-7415489548. No execution/installation. Exact artifact only; seven old invalid artifacts remain quarantined. No claim of performance or full runtime compatibility.
- Next: reconcile #50 on stable #47 exact source and requalify packaging stack, then requalify affected candidates. Review/qualify #60/#66/#69, preserve explicit replacement semantics, audit snapshot profile merge/cert side effects and direct auth state mutation, JSON/UCI revision/ownership and failures after eh3 dependencies. No production/router/Core change, no merge/release/deploy.


## 2026-12-04 15:11 UTC — ARM64 artifact independently verified

- PR #47 run 47357803615 completed all jobs successfully: Frontend/Locale, ShellCheck/Packager, Rust fmt/Clippy/unit tests, Pure-Rust, MIPS32, musl, ARMv6/ARMv7 and qualified ARM64 packaging.
- Downloaded artifact 15854139068 and independently inspected it. build-info source_commit = 22a14801cf7836d035084f6a327c310b3546d3f8 (package source/current PR head); tested_source_commit = 93ae6a903bccde941fba9de3df57c5804c608438 (workflow trigger). binary_sha256 = 77e59f7dacffe025262745929b7036c52e0e316d87e4e18450cdddce9aac5c62.
- Independently extracted usr/bin/tachyon from APK and nested IPK data.tar.gz: both binaries are byte-identical and match build-info.binary_sha256. SHA256SUMS passed; ELF is AArch64 and has no PT_INTERP. Artifact ZIP SHA256 = 5d29a6bea8e0217166b07813e7f1dd80419318517055bdfe21cf87de73522c35.
- This is the first independently verified ARM64 full-package artifact. PR #47 remains Draft pending integration/rebase with the other CI workflow changes. No merge, installation, deployment or release.
- PR #50 also produced an independently verified artifact for its own tested commit (run 47357617354, artifact 15855287203, payload SHA matches metadata); it is valid only for that run's source and does not qualify the current combined branch. Final integrated exact-head CI remains required.
- Old artifacts #39/#43/#44/#45 remain quarantined. No router/Core runtime change.


### 2026-12-04 15:13 UTC — native cross-process binary lifecycle lock

- New Draft PR [#70](https://github.com/Joka-kun/tachyon/pull/70), Beads hl4252bdf-1s8m depends on hl4252bdf-vnt0 (#68). Source 774bd91c0fd6658136c017f443aeee58c5cb0571, exact parent #68 73171bf7437e07887107993915970d8511817729. Compare exactly updater.rs +78/-39 and core_mgr.rs +14/-12. No dependency or daemon. CI [47362131653](https://github.com/Joka-kun/tachyon/actions/runs/47362131653) ShellCheck/Packager SUCCESS; Rust/Frontend in progress at observation.
- Official Rust std documentation https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock and https://doc.rust-lang.org/std/fs/enum.TryLockError.html: File::try_lock stabilized 1.89, Unix currently flock LOCK_EX|LOCK_NB; released with file handle closure. Current observed CI stable 1.100.1, release nightly-2026-10-30; older developer toolchains need >=1.89 for this API, no minimum toolchain compatibility claim. Prefer standard primitive over fs2, libc/unsafe, external flock dependency, or custom stale PID algorithm.
- Replace #67 binary AtomicBool and try_acquire_flag only; retain scheduler flags. File handle stays in existing worker/CLI scope. On Linux lock at installation root etc/tachyon/.binary-operation.lock (default /etc/tachyon or /opt/etc/tachyon), not dynamically selected tmpfs or overridden data dir; non-Linux uses platform data dir. Open without truncation, mode 0600 on creation Unix, reject observed nonregular path, propagate IO error separately from busy. Never unlink the inode. Assumes admin-controlled installation dir; pre-open symlink check is not hostile-directory race protection. Same installation root required. Main is_local_cli_subcommand includes edition, so CLI genuinely executes separately. Updater itself calls apk --no-scripts; do not introduce lock ordering deadlock with package hooks.
- Independent local Python fcntl.flock fixture executed: competing second process denied, SIGKILL owner, reacquire succeeds, lock inode retained. System primitive proof only, not Rust application/platform test. Rust fixture added for separate handles, release/reacquire and invalid directory path; local rustc/cargo unavailable, Rust CI needed. No actual router changes.
- Remaining: external apk/opkg/install.sh do not participate, cleanup must not unlink live lock, separate root overrides and service credentials, cancellation while spawn_blocking runs, daemon/CLI stale state loaded before admission, package database/edition/backup metadata atomicity. Need real process/installation fixtures before production. Scope advisory only, no claim of global exclusion or crash-transaction guarantee. #68 parent source advanced through generated locale commit; exact current-head CI and #47 provenance still mandatory. Avoid duplicating active #60/#66/#69 transactions or #62/#65 policy/probe.
- Next: qualify #70 with full stack, inspect package manager and service ownership/lock order, audit/remove unsupported legacy prebackup side effects only after entrypoint compatibility tests; consolidate branches once CI stable. No merge, release, actual Core modification, or router deployment.


### 2026-12-04 — capture source state before asynchronous parsing (#73)

- New Draft [PR #73](https://github.com/Joka-kun/tachyon/pull/73), exact source [fdcb79a](https://github.com/Joka-kun/tachyon/commit/fdcb79ae292dc5490309298961caf01a9eb7dbb1), parent #66 6feeccf200f6a53bf38b45f03d6839d0f60fcbc9. Compare exactly src/api.rs +57/-10, mergeable=true. Implements review 7415353921: validate proxy links before capture, capture existing ExpectedStore + boxed candidate before first async parser call, release read lock during parse. Preserve original parsed node/cache/response/reload behavior. No second transaction mechanism, new dependency or service. Separate child branch deliberately avoids cancelling active #66 CI. Regression test models same-ID source deletion after capture, stages older edit, expects checked conflict and no resurrect, unchanged persisted bytes and absent LKG. This is a deterministic state interleaving fixture, not end-to-end parser execution or complete protection against stale client payload. Full-store conflicts may increase during parsing; measure before per-source revision complexity. Local cargo/rustfmt unavailable; CI [47362660627](https://github.com/Joka-kun/tachyon/actions/runs/47362660627) active, no test PASS claim. Beads 0fvm updated.
- Reviewed #71 Telegram CLI candidate, which uses same checked API for language/start/stop, avoids no-op clones, reports transaction failure and syncs current state after successful edit. Prior run 47362255724 failed rustfmt only at checked transaction invocation (job 145142643552), head advanced to 16fc0378702f75ca32b22930bb53973d9f545b4c; recheck exact CI. Shared JSON/UCI owner and persistence errors remain unresolved, runtime override ordering also needs concurrency test. #69 additive client ticket import and #72 snapshot/certificate diagnostic are already active; #70 native file lock in updater stack is active; avoid duplicate implementations. #50 synchronized run 47361995943 Frontend/ShellCheck PASS, Rust ongoing at observation, current generated head e37b12a18783f98a2229b205a94f0a80e504d780, mergeable=true. #60 run 47359602326 and #66 47361240018 Frontend/ShellCheck PASS, Rust ongoing. #47 exact artifact qualified in prior checkpoints. Next: qualify #73 and #66, consolidate child correction into same REST implementation after stable CI, then common mirror owner and explicit snapshot/restore semantics; review native lock stack and requalify #50 artifacts. No source changes outside api.rs, no upstream/Core/router change, merge into product, release or deployment.


## 2026-12-04 — stable Core source and shared HTTPS probe boundary PR #74

- Original Core GitHub stable release v0.7.0 published 2026-12-03T20:52:20Z; annotated tag 75b834f60d053ab1682e588a5394661a2d03b155 resolves to `2bb66892840edcc0c54e92618085997b041f4414`, same as prior inspected main. The source tree has no separate connection-test handler path found; advertised endpoint capability still not established from inspected source. Manual delay_test accepts status token without requiring 2xx. Do not equate release source to installed binary. Router status reports orchestrator 2.0.0-rc.5, Core running, not Core version/hash.
- Draft [PR #74](https://github.com/Joka-kun/tachyon/pull/74), exact source `b7bdd8b6b2e04fb3e682745d21075983cd103fea`, base `3820165767c77011d4fcd39957b8ed8322f09f80`. GitHub compare src/main.rs +1; src/service_probe.rs +565; src/ubus_bridge.rs +1/-556. Extracted existing sanitize_probe_host, service_http_outcome, service_probe_curl_args, probe_service_target and both test modules. Verified original contiguous probe block identical after removing pub(crate) on entry point; no behavior/dependency changes intended. Two exported functions, original UI JSON retained. Existing curl-based approach is IPv4, not pure-Rust TLS, and has no proof of exact leaf identity behind supplied proxy. No claim of actual service admission or performance gain.
- CI [47362704750](https://github.com/Joka-kun/tachyon/actions/runs/47362704750) in_progress. #62 47361027116 and #65 47360270294 still in_progress at observation. No local Rust execution, no full PASS.
- Home Lab fixed google native-preflight executed; final evidence HOLD, exit 1, NATIVE_RECOVERY_PREFLIGHT_HOLD NATIVE_SOURCE_MISSING; live_verified=false. Do not bypass source admission, replace running Core, or treat historical receipt as current service qualification. Existing router left running.
- Next: qualify #62/#65/#74, verify integration of #65/#71 on common base, then exact Core per-leaf transport proof and identity-bound opt-in OutboundGroup strict membership. Exact Yandex Ads rules not exported; preserve current configuration. Beads hl4252bdf-fqh, hl4252bdf-w4q, hl4252bdf-tkmf. No merge, deployment, or changes to original Core.


### 2026-12-04 15:17 UTC — remove obsolete prebackup on rejected binary actions

- New Draft PR [#75](https://github.com/Joka-kun/tachyon/pull/75), Beads hl4252bdf-1d2k depends on hl4252bdf-1s8m (#70). Code d8f2518d51dbbe8d9ddbe3e03b8631f2571f2033, exact parent #70 b797808cf965481441af3804aa7d92f80b449227. Compare only src/core_mgr.rs +57/-34; no dependencies. CI [47362887559](https://github.com/Joka-kun/tachyon/actions/runs/47362887559) ShellCheck/Packager SUCCESS, Rust/Frontend in progress at observation.
- Direct source audit: REST /api/components/action and /api/updates/run plus UBUS legacy fallback call CoreManager::component_action; its match has no binary update/install/reinstall arm, default returns explicit updater-required error. Yet pre-dispatch backup_enabled block copied current binary for those rejected actions and discarded errors, potentially destroying useful rollback state without an installation. Removed block and unnecessary settings read. Skip binary lock for these three rejected actions; keep live job tracking and same error envelope. Actual install via updater and explicit backup/rollback unchanged. Do not silently route legacy requests to real installations (separate API migration decision).
- Regression fixture uses temporary state and previous backup of both components, changes installed fixture, invokes 4 component names x 3 rejected actions, checks explicit error and byte-identical binary + meta.json for both copies. No local Rust execution; exact CI and API compatibility verification pending.
- Package-manager boundary audit on #70 parent: updater sync_apk_pkg_db invokes apk add --allow-untrusted --no-network --repositories-file /dev/null --force-overwrite --force-reinstall --no-scripts, not a metadata-only API. It runs after binary swap, before Core startup/auto rollback; install.sh also performs independent apk/opkg transactions. Thus package payload and database may be rewritten after the verified copy; an auto rollback can restore old binary but leave new package DB and edition marker. Do not add a blocking package hook acquiring the Tachyon lock inside updater's apk child (self-deadlock); external installer still uncoordinated. Need exact native package lifecycle isolated fixture, compare archive and post-install hash/edition, map package manager ownership and failure/rollback before choosing single installation path. No actual apk/opkg execution or router mutation this checkpoint. Existing install.sh legacy --scripts=no differs from updater --no-scripts; verify supported APK versions separately rather than assume parity.
- Provenance checkpoint: #47 all jobs SUCCESS and artifact 15854139068 independently validated in prior checkpoint, #50 older artifact valid only exact source; new #50 run 47361995943 active. #70 run 47362131653 active, no full lock qualification. #71/#72/#73/#74 already active, avoid duplicate transaction/policy work. No merge, release, actual Core change or deployment.
- Next: qualify #75 with #52/#56/#58/#64/#67/#68/#70; address remaining false success in manual rollback and fallback to LKG with explicit contract, then package lifecycle/metadata consistency and cancellation/lock ownership. Consolidate only after exact-head evidence, preserve old artifact quarantine.


## 2026-12-04 — scoped authentication settings update (PR #76)

- #50 reconciled on verified #47 head 22a14801; observed #50 head e37b12a18783f98a2229b205a94f0a80e504d780 mergeable, run 47361995943 Frontend/ShellCheck SUCCESS, Rust at unit tests. Do not reapply parent reconciliation. Exact newly integrated artifact pending; previous verified #47/#50 evidence applies only to those exact runs. #60 run 47359602326 and #66 run 47361240018 frontend/shell SUCCESS, Rust ARMv6/v7 packaging ongoing; #69 run 47362026280 frontend/shell SUCCESS, Rust musl cross-compilation ongoing. Keep active CI, no qualification promotion. #71 Telegram, #72 rejected snapshot cert diagnostic, #73 source save preparse capture, #70 native lock already active; no duplicate.
- New Draft #76 https://github.com/Joka-kun/tachyon/pull/76 / Beads hl4252bdf-8nlc. Exact base #66 6feeccf200f6a53bf38b45f03d6839d0f60fcbc9, code f10b91f9cc42d652bb211ffd4df30df65e5c1e3e + c297498a025dea4a1de1224b05b2c7956816dd0f; readback mergeable=true, compare only src/api.rs +185/-43 including tests. Old handle_update_credentials validated credentials separately, directly changed live auth fields then released write guard before state.save. New scoped PanelAuthFields holds enabled/mode/user/hash/salt only; shared verify_panel_auth_fields validates the same captured credential snapshot (preserves LuCI verification and fallback), prepare new hash outside data lock, compare captured fields under existing write lock, persist via save_locked, restore prior live auth fields on save error. If changed but disk bytes already identical, bump generation inside lock. No full store clone, Core compilation, new dependencies or separate lock. Conflict returns existing-style HTTP 400 error envelope; disk failure returns generic 500; session update only after successful save. Login verifier shares same helper. No sensitive field logging.
- Test fixture covers stale auth edit rejected, injected destination directory save error restores five live fields without generation advance, unrelated section edit preserved by successful scoped update. Test source added, not run locally; CI 47363049290 pending. Scope does not establish atomicity across session invalidation, external processes/LuCI auth changes, auth ABA/session epoch, or failure after disk publication; HTTP endpoint/session interleavings and actual platform tests remain required. Avoid migrating auth changes via full network config transaction merely for uniformity; reuse data lock and persistence primitive.
- Next: qualify #76, assess other direct metadata writes for scoped edit vs full checked network transaction, integrate #71/#73/#76 after stable #66; continue mirror authority and snapshot side-effect diagnostics with eh3. Requalify #50 exact payload; old invalid artifacts remain quarantined. No merge, release, actual router/Core modifications or deployment.


- #76 CI follow-up: run 47363049290 ShellCheck & Packager SUCCESS; Rust formatting passed, Clippy in progress, Frontend ongoing. No Rust unit test or full qualification claim.


### 2026-12-04 — repository cleanup inventory and unused README asset (#81)

- Exact qualification base 3820165767c77011d4fcd39957b8ed8322f09f80 recursive tree complete: 634 tracked blobs, no matched temporary/archive/package/log/cache paths. SHA grouping found exactly two identical pairs: fe-app-tachyon/locales/tachyon.pot and luci-app-tachyon/po/templates/tachyon.pot (513254 bytes each); fe-app-tachyon/locales/tachyon.ru.po and luci-app-tachyon/po/ru/tachyon.po (706968 bytes each). Preserve active translation source/mirror, prebuilt JS, tests, contracts, platform support; .gitignore already covers build/cache/artifact outputs. No global git-history rewrite.
- New Draft [PR #81](https://github.com/Joka-kun/tachyon/pull/81) exact source dbe150954c24db34fb0b7a2bac7bf0739d60d5c2. Only removed assets/readme/divider_stream.svg (202 bytes, 3 lines; old blob 9d5a8be5cd73257f1a1b8097c9a22e6aa5d6a164). Checked both root READMEs, 38 EN/RU docs pages, docs hooks/template/CSS/JS, mkdocs config, screenshot tool, packaging/build workflows and frontend package/build views; no reference found in inspected paths. Not exhaustive all-blob git grep or external link check. Reversible deletion; no source behavior change. PR mergeable=true, [CI 47363640937](https://github.com/Joka-kun/tachyon/actions/runs/47363640937) in progress. No merge/deploy. Do not equate cosmetic cleanup with runtime gain.
- Parallel #78 already consolidates #47/#50/#51/#53/#55, removes unreachable if false in CI; run 47363207451 active. Parallel #80 removes obsolete tracked LuCI LMO (364404 bytes) plus exact ignore rule, run 47363633622 active, Beads hl4252bdf-4k09. Independently reviewed #78 parent: build_openwrt_pkg.py _collect_view_assets and optional PO, Entware _collect_view_assets, ubus_bridge.rs:1405–1452 PO fallback and i18n_ru.js, install/uninstall/postinst legacy LMO cleanup. No active LMO consumer identified in inspected paths; keep migration removal on devices. #80/#81 together remove 364606 bytes of tracked file contents, not proven installed footprint or Git-history reduction. Do not duplicate #80 or #78. Qualify exact current CI/combined tree and docs, then evaluate eliminating duplicate generated PO mirrors only after changing build/release/runtime fallback contract and testing both editions/OS targets. No broad deletion of generated frontend, documentation, tests, Entware assets or compatibility files.
- Next: use one canonical build stack #78/#80, verify package contents and UI parity, consolidate independent cleanup #81 after review, continue checked state/JSON-UCI consolidation (#79 already active), remove proven obsolete implementations rather than adding another owner. Core, router, product/release unchanged.


### 2026-12-04 15:21 UTC — repository cleanup and build consolidation checkpoint

- User explicitly requested cleanup alongside architecture optimization. Inventory exact qualification base 3820165767c77011d4fcd39957b8ed8322f09f80: untruncated Git tree, 634 tracked blobs, total raw file bytes 29,675,522 (28.30 MiB; not Git clone size or package size). fe-app-tachyon 427/8,957,725 bytes; src 31/6,779,698; docs 84/6,597,793; luci-app-tachyon 20/5,927,645; entware 24/775,236; remaining 48/637,425. No tracked build/dist/target/node_modules, zip/apk/ipk, *.bak/*.old or temporary/log candidates in this tree by name scan. Exact duplicate blobs: POT 513,254 bytes, RU PO 706,968 bytes, each in fe-app-tachyon/locales and luci-app-tachyon/po; retain now because generator/distribute-locales, CI and runtime fallback use paths. Git already deduplicates identical objects; deleting one path would reduce checkout bytes, not necessarily history size. Do not remove docs assets, source, tests, contracts, prebuilt JS, Entware LuCI base or active translation files merely because they are large.
- Published Draft [PR #80](https://github.com/Joka-kun/tachyon/pull/80), Beads hl4252bdf-4k09, exact parent consolidated build #78 0d6221e95f59684df4cc1efeb8fafbc35589a487, code be12d3d35f85fd338c4290ebe863b7aaf97e49df. Removed tracked luci-app-tachyon/po/ru/tachyon.ru.lmo (blob 2e3de6a1e91debc2bc065d3386bfa3589df117f4, 364,404 bytes); narrow path ignore with explanatory comment (3 lines). Exact compare only .gitignore and removed binary; tree 635 -> 634 blobs vs parent, five active locale paths unchanged. OpenWrt/Entware packagers collect compiled views, build-views.js precompiles PO into i18n_ru.js, ubus_bridge.rs serves precompiled JS and PO fallback. install.sh, uninstall.sh and OpenWrt postinst remove legacy installed LMO; those compatibility cleanup commands retained. No runtime change or new dependencies. No Git history rewrite. CI [47363633622](https://github.com/Joka-kun/tachyon/actions/runs/47363633622) ShellCheck/Packager SUCCESS, frontend ongoing; full CI/package payload and device migration verification pending.
- Parallel architecture consolidation already active: #78 combines #47/#50/#51/#53/#55, run 47363207451 ShellCheck/Frontend SUCCESS, Rust Clippy in progress. Do not duplicate or merge before exact integrated artifact proof. #67 run 47360158411 all four jobs SUCCESS on 9c28a15ed70c145acc97f149e2eb0ac058a6e77b, current head 942be0d2aec07129f7c1a3d986e4621f670f31a2 compare four locale files only; artifact provenance not independently verified, old workflow quarantine applies. #68 run 47361413250, #70 47362131653, #75 47362887559: Frontend/ShellCheck SUCCESS, Rust ARMv6/v7 packaging in progress at observation. Do not interrupt these runs. #79 JSON/UCI receipts active, no duplicate state-owner work. No new architecture PR this checkpoint besides file cleanup; prior updater stack and parallel build consolidation retained.
- Next: verify #80 CI and combined #78 package artifacts; audit duplicated translation ownership after canonical build stable, with offline/full/light and runtime fallback compatibility tests before deleting any more locale paths; inventory docs links and generated contract dependencies before cleanup, retain source of truth. Continue prior manual rollback/package metadata audit and consolidation instead of adding independent competing implementations. No merge, release, actual Core changes or router deployment.


## 2026-12-04 15:24 UTC — repository cleanup, preserve build/runtime contracts

- Exact qualification baseline 3820165767c77011d4fcd39957b8ed8322f09f80 recursive tree not truncated: 634 tracked blobs, 29,675,522 bytes (sum of blob sizes, not git checkout/history/package size). Exact SHA duplicates: frontend/locales/tachyon.pot and LuCI templates/tachyon.pot (513254 bytes each); frontend/locales/tachyon.ru.po and LuCI ru/tachyon.po (706968 bytes each). Preserve all four: distribute-locales produces LuCI copies, CI tracks them, src/ubus_bridge.rs load_tachyon_ru_po_from_disk uses PO fallback. Keep compiled active i18n_ru.js, fixtures, docs, licenses and migration hooks. Do not delete duplicates by hash alone.
- Parallel cleanup #80 (Beads hl4252bdf-4k09) already removes obsolete LuCI binary dictionary tachyon.ru.lmo (364404 bytes) on #78; verified source references are legacy removal commands, no LMO consumer in inspected Rust/package paths. #81 already removed unreferenced README divider SVG (202 bytes). Do not duplicate those changes. Own non-force expected-SHA commit 841274b26f6b4d67fc0a8a23d688cb22254c083b in existing #81 https://github.com/Joka-kun/tachyon/pull/81 from 50fea3df9f846f3365cf92696d78a6fe633d44b1: exact diff one removed fe-app-tachyon/.env.example (397 bytes, 16 lines). Checked 18 build/workflow/package/README entrypoints, all 31 Rust source files, 16 additional documentation/generator/platform entrypoints for SFTP vars and .env.example; no consumer in inspected files. npm scripts/dependencies no SFTP deploy, LOCAL_DIR_BIN/LIB old tachyon/files directory absent. No users' config, credentials, SSH or installed files touched. Full frontend/external-script reference search not done; confirm before release. Comment https://github.com/Joka-kun/tachyon/pull/81#issuecomment-7415775331; Beads hl4252bdf-wjhx. No new PR for this removal. #81 CI 47364197284 ShellCheck/Packager SUCCESS; Rust/Frontend in progress. #80 run 47363633622 frontend/shell PASS, Rust tests ongoing. Potential combined removal 3 files/365003 bytes, not merged and not a measured runtime improvement.
- Qualification status at observation: #78 unified build candidate active; #50 47361995943 ARMv6/v7 packaging ongoing; #60 combined transactions 47359602326 all 4 jobs SUCCESS, artifact still needs corrected workflow/exact independent provenance; #66 47361240018 first 3 jobs SUCCESS, ARM64 building; #69 47362026280 and #76 47363049290 frontend/shell PASS, Rust ARMv6/v7 packaging ongoing. #79 JSON/UCI persistence errors and #77 bypass already active, do not duplicate. Old quarantined artifacts remain HOLD. 
- Next: qualify #78/#80 and #81, integrate cleanup with stable stack, check remaining generated/derived asset consumers and avoid deleting user-facing docs or active translation copies without a replacement contract. Continue one compatibility state owner and eliminate duplicated transaction/config work, then native package lifecycle and measured performance. No merge, release, install, router or original Core changes.


### 2026-12-04 15:27 UTC — stacked cleanup, SFTP template retirement, CI triage

- Replaced noisy #81 with stacked Draft [#82](https://github.com/Joka-kun/tachyon/pull/82) based on #80 head `be12d3d35f85fd338c4290ebe863b7aaf97e49df`, which itself stacks on #78/#51. #81 closed as superseded because frontend sync injected timestamp-only PO/POT edits. #82 initially deleted only divider SVG; automated cleanup commit `6fc20c3019956927bb369460edb88ce31cc999f1` also deleted `fe-app-tachyon/.env.example` (legacy SFTP template). Audited its content: hardcoded private LAN endpoint/root user and LOCAL/REMOTE_DIR variables. Checked root README EN/RU, frontend package scripts, build-views.js, tsup.config and .gitignore; no SFTP/env example consumer or SFTP deploy script found. Treat deletion as intentional retirement of obsolete insecure deployment template; CI pending. Current #82 changed files two deletions only: divider SVG and .env.example. #80 LMO deletion separate, 364404 bytes; #82 divider+SFTP template additional. No runtime/package logic change. Beads 4k09 updated.
- #78 combined build candidate run 47363207451: ShellCheck/Packager and Frontend/Locale PASS; Rust job first attempt failed one unit test `ubus_bridge::tests::masque_node_rename_persists_active_selected_tag_across_save_and_apply_sync` (608 passed, 1 failed, 776 other tests passed). Panic: expected `Main` section missing after second UCI sync. Candidate source diff is build/locale only, not this Rust test; failure is not attributable to changed files without reproduction. Reran failed job; new attempt still running at observation. Do not mark #78 qualified until rerun passes or test isolation is fixed. Test uses process-global UCI JSON store and test-only lock; only six tests take that lock, so cross-test shared-state race is a plausible hypothesis, not proven. Investigate all writers/tests before changing lock scope.
- #73 rustfmt failure on first run 47362660627 was exactly one assertion-formatting difference. Formatting-only fix committed `fc3a9ad2ada0d0f92a5e83a02bc1b2f780b39623`; branch later received CI-generated locale snapshot cleanup commits. Latest observed PR head `ae3e46b465e882fae12fd12aa0715357bfc74516`, run [47365315311](https://github.com/Joka-kun/tachyon/actions/runs/47365315311) was active on merge snapshot 8c0c5738e2723ff72e0482b00c06d0fa98ee5d2b. Source change still only api.rs plus timestamp-only locale noise. Beads 0fvm updated. Recheck latest head after run.
- #79 compatibility persistence PR body explicitly scopes work to successful UCI mtime receipt, independent JSON/UCI write outcomes and logging; caller error propagation/reconciliation intentionally separate. Its latest diff includes source helper plus timestamp-only PO/POT noise from frontend sync. Do not overstate that UBUS callers now report persistence errors; they still have legacy success envelopes and need a later dedicated contract decision. #79 run 47364575988 active. #80 run 47363633622 and #82 run 47365236027 active; #73 run 47365315311 active. No merges, release, Core/router edits or deployment.
- Next: qualify #78 rerun, #80/#82 Full/Light package and locale; verify #73 source race test; then make a dedicated design decision for UCI partial-commit acknowledgements and single JSON/UCI compatibility owner. Preserve generated PO/POT mirrors until the runtime fallback and package builder contracts are deliberately changed. Do not delete the 36 docs screenshots until all Markdown references are indexed; their usage has not yet been exhaustively proven.


## 2026-12-04 15:50 UTC — package provenance verified; cleanup and parser modularization

### Exact release-candidate evidence (do not generalize to other commits)
- Parent candidate PR #78 head 0d6221e95f59684df4cc1efeb8fafbc35589a487; run [47363207451](https://github.com/Joka-kun/tachyon/actions/runs/47363207451) all four jobs SUCCESS. Artifact 15858486207, archive SHA256 ae9e6265d13a8a838ceccb85dfe0de492637927735b538a3dfd529c14b746822. build-info: status QUALIFIED_FOR_OWNER_DEPLOYMENT, edition full, source_commit=tested_source_commit exact head; metadata binary SHA f41891461e9dde6b4208cb4ebe811b530c8fd8270cc6f1571058a70c90b2531b. Independently extracted usr/bin/tachyon from APK and IPK; both hashes exactly equal metadata.
- PR #80 exact head be12d3d35f85fd338c4290ebe863b7aaf97e49df; run [47363633622](https://github.com/Joka-kun/tachyon/actions/runs/47363633622) all four jobs SUCCESS. Artifact 15856724970, archive SHA256 a0a5896e145da346ca8dcd6670f5e22c2e0759c3c1e0efc1b49624f01060a8b6. Full edition; source_commit=tested_source_commit exact head; metadata binary SHA 0c42b48d2fb2c704a47c640e9ff7e6d31d190e8a9714beb305dc52ba0d74c352; independent APK and IPK payload hashes match metadata and each other. Verified no .lmo entry in either package. This exact artifact is package-provenance verified; no deployment performed. Comment 7416355925 on #80 and Beads hl4252bdf-4k09 updated.
- #78/#80 evidence closes the previously known full/light binary metadata mismatch for these exact runs only. Never reuse this conclusion for other artifact IDs/source SHAs.

### Cleanup
- #82 [cleanup PR](https://github.com/Joka-kun/tachyon/pull/82) is now the active stacked cleanup PR over #80. Exact head 6fc20c3019956927bb369460edb88ce31cc999f1 removes assets/readme/divider_stream.svg and fe-app-tachyon/.env.example (old SFTP/LAN host + obsolete ../tachyon/files paths); #80 separately removes luci-app-tachyon/po/ru/tachyon.ru.lmo. Run [47365236027](https://github.com/Joka-kun/tachyon/actions/runs/47365236027): Frontend/Locale and ShellCheck/Packager SUCCESS; Rust checks/cross-target packaging SUCCESS; Qualified product ARM64 package still in progress at observation. Do not mark #82 package-qualified until its own exact artifact is independently checked.
- #83 [tmp note cleanup](https://github.com/Joka-kun/tachyon/pull/83) removes only root tmp_msg.txt (862 bytes, 10 lines) from main; rationale retained in PR description, no code references found. No runtime change and no CI triggered for this branch. Beads hl4252bdf-royp.
- PR #81 is closed/superseded; use #82 for the active cleanup stack. Beads hl4252bdf-wjhx records SFTP template removal.

### Architecture
- #84 [DNS selftest CLI dedup](https://github.com/Joka-kun/tachyon/pull/84) latest head b28bed71c90557eb6f46eb22fac7cddfc37dfc7b; run [47366985635](https://github.com/Joka-kun/tachyon/actions/runs/47366985635) Frontend/ShellCheck SUCCESS, Rust ARMv6/ARMv7 packaging active. Previous CI caught &AppState vs required &Arc<AppState>; helper signature corrected. Beads hl4252bdf-4wz3.
- New Draft #87 [WDTT/CSQTT parser module](https://github.com/Joka-kun/tachyon/pull/87), latest head d6646576f302e569c60aa24a781a8deb2b7e2465, stacked on #48. Moves 972 lines to src/config_gen/wdtt.rs; config_gen.rs retains narrow facade/re-exports. Normalized moved code verified identical (31,790 chars) after stripping only pub(super) visibility qualifiers. Existing parser tests remain in parent test module; no dependency/runtime/API changes. First CI failed rustfmt only, formatting corrected; run [47368577838](https://github.com/Joka-kun/tachyon/actions/runs/47368577838) active at observation. Beads hl4252bdf-rzzd.
- #39/#44/#45/#48 architecture stack remains on original qualification base. A direct retarget of #39 to #78 was tested then reverted because five files overlap (ci.yml and four generated PO/POT files); blind retarget is not safe. Future rebase must selectively carry source changes and merge CI workflow changes while regenerating locale metadata once.
- Largest remaining source modules from current inventory: config_gen.rs ~38,252 lines (1.4 MB) and ubus_bridge.rs ~22,911 lines (891 KB). #48 extracts 516-line MASQUE parser; #87 extracts WDTT/CSQTT parser; #44 extracts DNS packet parsing and list-update path ownership; #45 extracts exit-country workflow. Avoid splitting large compile_core_config_with_rt_dir (3,188 lines) or CLI dispatcher parts (605–1,263 lines) without a call-graph/dependency audit. Next useful boundary review: remaining parser families in config_gen and UBUS command modules, after current tests and stack qualification.
- No merge, release, install, router change, Core replacement or deployment. Keep Drafts until source tests and exact artifact provenance pass on final integrated stack.


### 2026-12-04 15:50 UTC — cleanup qualification and manual rollback receipt

- [PR #80](https://github.com/Joka-kun/tachyon/pull/80) removes only the obsolete tracked compiled LuCI LMO dictionary (364,404 bytes) and ignores that exact path. Five active PO/POT/i18n_ru.js locale paths remain unchanged. Exact tree comparison: 635 -> 634 blobs vs #78 parent. CI run [47363633622](https://github.com/Joka-kun/tachyon/actions/runs/47363633622) all four jobs SUCCESS: ShellCheck/Packager, Frontend/Locale, Rust/Clippy/unit/Pure-Rust audit, qualified product ARM64 package. No runtime change or dependency. No router deployment.
- [PR #78](https://github.com/Joka-kun/tachyon/pull/78) combined build candidate run 47363207451 attempt 2: ShellCheck, Frontend/Locale, Rust/Clippy/unit/Pure-Rust all SUCCESS; qualified product ARM64 package still in progress at checkpoint. Attempt 1 had one intermittent test failure: ubus_bridge::tests::masque_node_rename_persists_active_selected_tag_across_save_and_apply_sync (608 pass / 1 fail; panic at Main section lookup); attempt 2 passed. Beads hl4252bdf-sngr created to audit global JSON_SECTIONS_STORE/TACHYON_DATA_DIR test isolation; do not disable parallel tests without root cause.
- Earlier updater stack qualified: #68 streamed install run 47361413250 SUCCESS; #70 native file lock run 47362131653 SUCCESS; #75 rejected-command prebackup cleanup run 47362887559 SUCCESS. Drafts remain unmerged; these results apply to exact tested SHAs and do not equal router qualification/deployment.
- Locale timestamp churn diagnosis: CI's qualification-branch job commits generated PO/POT/view assets. Existing idempotent writeLocaleIfChanged + copyLocaleIfChanged and locales-utils.node-check.js tests already exist in #78 (from #51); sibling source PRs #73/#77/#79 are based on earlier #66/#71 branches and therefore do not inherit that fix. Their frontend CI can still auto-commit timestamp-only locale changes. Do not repeatedly reset those generated files or add duplicate helper. After #78 is qualified and integrated, rebase/stack the sibling PRs on the common base so they inherit #51. Current #73 run 47365315311 SUCCESS on source 8c0c5738; #77 run 47365106810 SUCCESS on source ec88c676; #79 run 47364575988 still in progress. Current branch heads can include subsequent CI-generated PO/POT date-only commits; no functional locale content change asserted.
- New [PR #88](https://github.com/Joka-kun/tachyon/pull/88), Beads hl4252bdf-pvqp depends on #75 task hl4252bdf-1d2k. Source now 58cba17b0fc8a037616fdc6aa6a541124649cfe6, parent includes #75 branch ac373f98776ecded4a16c8befa4e73af9176455c. It fixes manual LKG rollback false success: commit and apply receipts separated; commit/apply/load failures reported truthfully; core binary rollback requires stop/start success; daemon binary rollback advertises restart_required. Four pure response tests. First two CI runs failed only cargo fmt due helper indentation; formatting corrected in 58cba. Latest run 47369120049 queued at checkpoint; no functional test result yet. Draft, not merged.
- Repository cleanup remains conservative: exact base inventory 634 tracked blobs / 29,675,522 bytes; no tracked build/target/node_modules/archive/temp/backup candidates by tree scan. Duplicate POT and PO pairs are identical blobs but actively used by generator, distribution, CI and runtime fallback; keep until a tested canonical-source migration. Do not remove docs, frontend prebuilt JS, Entware LuCI base or platform hooks based on size alone.
- Next: qualify #88 latest SHA; finish #78 ARM64 package and independently verify artifact payload; investigate the one flaky UCI snapshot test; consolidate/rebase #73/#77/#79 after #78; continue APK/OPKG database-vs-binary rollback consistency. No merge, release, actual Core modification or router deployment.


### Follow-up CI and exact artifact checks — 2026-12-04 15:53 UTC
- PR #82 exact head 6fc20c3019956927bb369460edb88ce31cc999f1, run [47365236027](https://github.com/Joka-kun/tachyon/actions/runs/47365236027) all 4 jobs SUCCESS. Artifact 15857969216 archive SHA256 53bc1f1ca36b90e4673de23211cdb1142d4310c195cdec2b11895bf66c297574; source_commit=tested_source_commit exact; full edition; build-info binary SHA f54e2bd1ed766e18a2cbdeda284ff5631d6c74d5b557f558d9f9da80b22fb666 matches independent APK/IPK payload SHA. Both package payloads contain no .lmo, .env.example or SFTP entries. Comment 7416520737, Beads hl4252bdf-wjhx updated. No deployment.
- PR #84 run [47366985635](https://github.com/Joka-kun/tachyon/actions/runs/47366985635): Frontend/Locale, ShellCheck/Packager and full Rust/Clippy/tests/Pure-Rust/cross-target checks SUCCESS; exact ARM64 package job remains in progress. Comment 7416532707. Do not mark package-qualified until artifact payload verified.
- PR #87 current head 021969f5cb3c34bfd0da33eb6d300b2fbd2cd661. CI [47368577838](https://github.com/Joka-kun/tachyon/actions/runs/47368577838) passed rustfmt but Clippy found child-item visibility widening caused by pub(super) re-export. Replaced with private facade import; current run [47369259449](https://github.com/Joka-kun/tachyon/actions/runs/47369259449) Frontend/Locale and ShellCheck/Packager SUCCESS; Rust Clippy in progress. Comment 7416533787, Beads hl4252bdf-rzzd updated.


### Repository residue scan and UBUS UI boundary — 2026-12-04 15:57 UTC
- Recursive Git tree for exact cleanup candidate #82 head 6fc20c3019956927bb369460edb88ce31cc999f1 is complete/non-truncated: 632 blobs, 29,331,080 bytes. Filename scan found no remaining tracked temp/backup/log/swap/archive/package/LMO residue (.tmp/.bak/.orig/.old/.log/.DS_Store/*.apk/*.ipk/*.zip/*.tar.gz/*.lmo). The only exact duplicate blobs are the active PO/POT source-to-LuCI mirrors; retain them because locale distribution, Rust fallback, and CI use both paths. No further safe filename-only deletions identified.
- PR #85 (duplicate removal of divider_stream.svg) closed as superseded by fuller #82; comment 7416574133. No unique changes lost.
- New Draft #86 [UI/static assets extraction](https://github.com/Joka-kun/tachyon/pull/86), based on #45. Moves ~1,200 lines (login page, LuCI shell, subview validation, translation PO fallback/cache, ETag, MIME lookup and static asset resolution) into src/ubus_bridge/ui.rs. Parent retains existing public facade/re-exports; ui module depends on one shared parent helper file_mtime_ns and crypto/platform/store, no duplicate helper. Tests for path sanitization/static-root traversal move to module; HTTP shell contract tests remain parent. Docs map updated. Source commit 084356d78271a8af45e08253c3ea88c45e30bad7; CI run [47370148990](https://github.com/Joka-kun/tachyon/actions/runs/47370148990) Frontend in progress, Rust formatting in progress, ShellCheck/Packager SUCCESS. Beads hl4252bdf-97i9. Keep Draft pending complete Full/Light CI and final stack package provenance.
- PR #87 current branch commit 021969f5cb3c34bfd0da33eb6d300b2fbd2cd661; run 47369259449 Frontend/ShellCheck SUCCESS, Rust Clippy in progress. Visibility issue corrected with private facade import; no compile/test result yet.
- PR #84 run 47366985635 source checks all SUCCESS; exact ARM64 package job still in progress.

### 2026-12-04 — reconciliation: canonical integration, cleanup CI and branch discipline

- Fresh GitHub comparison: product (20d8ddb73cae127b2b1bc0b3d2be6f2437f849d5) → integration/product-upstream-20261204 is ahead 154 / behind 0, 265 changed paths. Dushnilin:2.0 (0d3109340aad4ccbbce6602b6c9bac3f1a555e13) → integration is ahead 90 / behind 0, 12 changed paths at observation; this establishes ancestry, not latest release or deployed identity. Product Cargo.toml version 2.0.0-rc.6 vs integration 2.0.0 with Full/Light feature split. Do not equate old main README with product architecture.
- Fresh Actions jobs readback: runs 47363207451 (#78), 47363633622 (#80), 47365236027 (#82), 47366985635 (#84), 47364931873 (#85) each report all four jobs SUCCESS. #82 artifact 15857969216 is not expired, name product-openwrt-aarch64-2.0.0-ci-6fc20c3019956927bb369460edb88ce31cc999f1, GitHub digest sha256:53bc1f1ca36b90e4673de23211cdb1142d4310c195cdec2b11895bf66c297574. No independent extraction/hash validation performed in this checkpoint; do not promote from metadata alone. Recheck exact current PR head before using run evidence.
- Source review of integration CI confirms locked Full/Light Rust tests, generated frontend and locale sync, cross-target checks, package evidence generation; npm locales:actualize explicitly distributes PO/POT. Keep generated mirrors until build/runtime migration is tested. Existing stack #78/#80/#82 already handles cleanup; avoid new parallel PRs for the same paths. #84/#85 also have completed CI, not independent package qualification.
- Home Lab VPN local HEAD 0f4e53e3d55ff95dcfc3c67b5c7f485ef00c244a; tracked dirty openwrt/ROADMAP.md and openwrt/STATUS.md; 27 untracked entries reported. Index HOLD_INVALID_INDEX_RECEIPT. No local file deletions, index repair, deployment, Core changes, merges or product promotion. GitHub docs branch is canonical working source pending PR #42; no duplicate Library documents.
- Next: independently inspect #82 APK/IPK payload identity against its build-info, then reconcile latest heads and overlapping cleanup stacks; retain a single qualification path. Resolve local index and dirty journal ownership before local engineering writes. Continue scoped config transaction and package lifecycle ownership work only on consolidated tested base. No new dependencies or source edits in this reconciliation.
