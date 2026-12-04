# ROADMAP — Tachyon Fork

Last updated: 2026-12-04 19:25 UTC

> This is the single current plan, not an activity log. GitHub branches are being updated concurrently; the SHAs and CI run IDs in `PROJECT_STATUS.md` are a point-in-time snapshot. Recheck a PR head before rebasing or merging.

## Product and architecture target

- Keep one Tachyon control-plane daemon and a separate upstream Tachyon Core.
- Reuse OpenWrt-native `procd`, UCI and ubus; retain the Entware init integration.
- REST, UBUS, MCP and Telegram remain adapters over shared domain operations, not separate state owners.
- Preserve config JSON, routing, DNS, WireGuard, firewall, transaction, backup/rollback and restart behavior.
- Prefer mature existing implementations over custom replacements. Do not add microservices, another supervisor, a second store or speculative dependencies.
- Keep Tachyon Core upstream-owned and unchanged.

## Current execution checkpoint — 2026-12-04 19:15 UTC

The following exact-head evidence was refreshed from GitHub Actions:

- #82 cleanup base: run `47390790507`, 4/4 SUCCESS.
- #84 DNS CLI parser deduplication: run `47394511412`, 4/4 SUCCESS.
- #90 JSON-copy/lock-scope optimization: run `47395217062`, 4/4 SUCCESS.
- #91 AdGuard/Smart Detect snapshots: run `47395344882`, 4/4 SUCCESS.
- #96 Telegram/AI Doctor snapshots: run `47395592676`, 4/4 SUCCESS.
- #93 UBUS CLI module extraction: run `47395048572`, 4/4 SUCCESS, but still 13 commits behind current #84; its green run does not qualify a reconciled head.
- #97, #98 and #100 each have 4/4 exact-head runs on older #90 ancestry. Rebase and combined-head CI are still required.
- #103 latency-reason diagnostics: run `47398290924`, 4/4 SUCCESS on its recorded exact head. Keep separate from runtime backend work and retain Draft/review gates.

### #99 — current HOLD

- Run `47399220566` failed at `cargo fmt --all --check` on commit `f2b44fc193e2a4d602561eb32d81fe6cf20f06de`; the failure was three extra blank lines in `src/ubus_bridge.rs`. Clippy/tests/package steps were skipped.
- The branch `qualification/product-upstream-pure-rust-telemetry-snapshot-20261204` has since advanced four commits beyond that failed SHA. Its current PR file list contains `src/adguard_hosts.rs`, `src/store.rs`, `src/tg_bot.rs`, `src/tg_bot/menus.rs` and `src/ubus_bridge.rs`, whereas the PR description still claims a one-file scope.
- The current branch's exact HEAD and exact-head CI have not yet been established. Do not treat the old failure as current, but do not treat the newer branch as qualified either. Reconcile the actual diff and PR description, then run CI against the exact current SHA.
- The branch is not a clean child of PR #96 (comparison: 41 ahead / 50 behind); do not infer parent synchronization from overlapping filenames.

### Execution order

1. Preserve the completed #82/#84/#90/#91/#96 evidence and do not rerun unchanged jobs.
2. Resolve #99's current head, unexpected scope expansion and exact-head CI before any rebase or promotion.
3. Reconcile #93 onto current #84; rerun combined-head CI.
4. Rebase #97/#98/#100 onto the qualified current #90 and rerun combined-head CI.
5. Reconcile #99 against the current #91 stack only after its scope and head are clear; run combined-head CI.
6. Continue the source-backed architecture work in `ARCHITECTURE.md`; do not open additional optimization branches until this branch graph is stable.

The Rust 2.0 integration line remains the intended workstream; the local `VPN` source checkout is still on legacy `main` with pre-existing modified/untracked files and is not being used for writes. No merge, release, package promotion, install, router change, Core change or deployment occurred in this session.

## P0 — stabilize the branch graph before merging

### 1. Parser/config-generation stack

- #48 is the MASQUE extraction parent. Current head: `c0cdf9043e2e9a23fead40bf3171898608cdf684`. Its last code-bearing run `47383046180` passed 4/4, but the ARM64 artifact is not accepted as deployment evidence until source/artifact provenance is independently verified.
- #87, #89 and #92 contain the current #48 head in their ancestry (compare current #48 to their heads: 32/0, 17/0 and 10/0 ahead/behind). Their latest commits are `[skip ci]` PO/POT timestamp-only changes; prior code-bearing CI runs are recorded in PROJECT_STATUS. Do not rebase them repeatedly for timestamp-only churn.
- #95 extracts `parse_proxy_uri` into `src/config_gen/proxy_uri.rs` and keeps the existing public entry point. Code-bearing run `47386479775` passed on `2f9186000c51417aaa5e28dd2e7eddc88052509b`; current head `4ced63b0b4260cf7ad05aad452e4a9076df88c9f` differs only in four generated PO/POT timestamp files. Current #87 to #95 remains diverged 15/4; reconcile after the parser parent is stable.

### 2. Cleanup and CLI stack

- #80 removes the proven obsolete compiled LuCI `.lmo`. #82 removes the proven orphan divider SVG and stale SFTP `.env.example`.
- Keep the inert projection builder with its first production consumer rather than adding an unused helper to cleanup-only #82. The parent retains its existing `RouterStoreData::empty_base()` behavior; #90 introduces `GlobalSettings::projection_base()` and makes its projection path credential- and platform-probe-free while preserving full `Default` semantics.
- #84 now includes current #82 head (8/0 ahead/behind); qualify its exact head before rebasing #93.
- #93 extracts UBUS CLI handlers into four modules with explicit feature gates. Current head `39250a24a3bead909c7d07fa14b829a194213504`; run `47395048572` passed 4/4 including ARM64 package. It remains 52 ahead / 13 behind current #84 and overlaps #90 in `src/ubus_bridge.rs`; parent reconciliation and combined-head CI are still required.

### 3. Store/telemetry performance stack

- #90, #91 and #96 have individually passed 4/4 exact-head CI, including ARM64 package jobs. They are not yet qualified as one combined head; #91 and #96 are sibling children of #90.
- #90 defers store/telemetry snapshots until a selected CLI branch needs them, uses narrow snapshots for status-only commands, and uses an inert store base for read-only projections. The core-health payload accepts only `core_running` and `core_version`, avoiding a full `LiveTelemetry` clone for early CLI commands. Current head `b0d79e07132e3f937ca3cffb9f388db954648e53`; run `47400565214` passed 4/4. Preserve credential-generating `Default` semantics for real store creation.
- #91 narrows AdGuard/Smart Detect projections. Its recurring Smart Detect worker uses `GlobalSettings::projection_base()` rather than `Default`, avoiding the 10,000-round SHA-256 password-hash loop and random credential generation on each worker snapshot. Current head `a94878361b84fc7bdbdaf034598db48d64acafb6`; run `47400725982` passed 4/4. Its current head is the intended parent for #99 reconciliation.
- #96 narrows Telegram observer and AI Doctor snapshots. It excludes admin hashes/salts, session secrets, API tokens, Telegram bot tokens, admin IDs and webhook secrets. Current head `152bf7fe77f32b03e183742ec966da9914937da5`; run `47400831544` passed 4/4. It overlaps #99 in `src/tg_bot.rs`; combine and test both changes before promotion.
- #97, #98 and #100 remain based on older #90 ancestry. Against current #90 head `b0d79e0`, comparisons are #97 24 ahead / 52 behind, #98 20/51, and #100 3/52. Their earlier exact-head CI is green but does not qualify a rebased or combined head.
- #99 is based on an older #91 head. Current head `5ed0ab88fccfab8834033b8f42725e22b6c0b204`; run `47407906612` is in progress (ShellCheck passed, Frontend/Locale running, Rust not yet reported). Against current #91 head `a948783`, it is 38 ahead / 103 behind. The compile regression was fixed in `6c86535`; the rustfmt-only failure was fixed in `c3cc11f`; commit `5ed0ab8` additionally removes the full `RouterStoreData` clone from Telegram node selection by constructing a typed tag snapshot under a short read lock. #99 overlaps #96 in `src/tg_bot.rs`; parent reconciliation and combined-head CI remain mandatory.
- #99's typed telemetry projection retains only identity/display/association fields and a scalar balancer member count; custom-source JSON is parsed into a tag-only structure. Tag-display-only paths do not copy AdGuard inline rules. The production ingest API now accepts only the detached `InlineRulesInputSnapshot`; store-shaped adapters are test-only.

### 4. Integration order
1. Keep #82/#84 as the qualified cleanup/CLI base; their recorded exact-head CI is green.
2. Treat #90, #91 and #96 as individually qualified only. Reconcile #91 and #96 on top of current #90, then run combined-head CI.
3. Reconcile #93 onto current #84 and combine it with #90 carefully because both modify `src/ubus_bridge.rs`.
4. Rebase #97/#98/#100 onto current #90. Rebase #99 onto current #91 only after #91/#96 integration; resolve the shared `src/tg_bot.rs` changes explicitly.
5. Run exact combined-head Full/Light CI after each parent-first reconciliation. Do not treat green child CI on stale ancestry as promotion evidence.
6. Keep all PRs Draft until combined CI, artifact provenance and review gates pass. Do not open more sibling optimization branches.
7. Benchmark snapshot/telemetry changes on the same target device and workload before claiming quantitative performance gains.
### 5. Branch-churn control

- Generated PO/POT commits currently update only `POT-Creation-Date` and `PO-Revision-Date`, often with `[skip ci]`. They create noisy child commits without changing translations or source behavior.
- Avoid repeated rebases for timestamp-only changes. Prefer changing the generation workflow so unchanged catalogs do not produce timestamp-only commits; preserve real translation updates and separate frontend/LuCI packaging paths.
- Freeze new qualification branches until the current DAG is reconciled. Extend an existing stack rather than opening another sibling branch.

## P1 — measured optimization and adoption

- After branch reconciliation, profile remaining full-store and telemetry clones. Preserve candidate clones used by checked transactions; do not replace them with long-lived writer-blocking locks.
- Keep route-explain snapshots complete. The engine path reads DNS/IPv6/firewall/TUN settings and outbound-source metadata; do not replace it with a matcher-only snapshot.
- Keep protocol decoder extraction incremental, with explicit imports and golden tests per decoder family.
- Evaluate existing solutions before custom code: official Rust `rmcp` for MCP only after adapter/feature/cross-target/RAM checks; `uhttpd-mod-ubus` only as an OpenWrt-specific adapter; native `ipkg-build` and `apk mkpkg` for package assembly. Retain the current Tokio HTTP host and regex implementation until alternatives pass compatibility and resource benchmarks.
- Do not claim a performance improvement from fewer clones alone. Measure same-device p50/p95 latency, peak RSS and CPU under identical workload and configuration.

## P2 — cleanup and maintainability

- Continue deleting only files proven unused across source references, generators, tests, packaging and runtime consumers.
- Preserve duplicate PO/POT paths because frontend and LuCI packaging consume separate paths; preserve referenced documentation screenshots, README images, generated Full/Light assets and `platform_keenetic.rs` (used by `sys_info.rs`).
- No additional safe deletion candidate is currently established. Do not run broad cleanup or rewrite Git history.
- Keep this roadmap concise; put detailed evidence and decision history in ENGINEERING_NOTES.

## Acceptance gates

- Exact combined-head Full/Light Rust tests, `rustfmt`, Clippy, Pure-Rust dependency audit, MIPS atomic audit and required musl cross-compilation.
- Frontend tests/build and locale sync, ShellCheck, package-builder/service-hook tests, OpenWrt and Entware package checks.
- Exact-head ARMv6/ARMv7 and ARM64 package qualification; independent archive metadata, payload SHA-256, file mode and source-commit verification.
- Regression/golden tests for URI parsing, generated Core JSON, REST/UBUS/MCP contracts, transactions, backup/rollback and restart recovery.
- Same-device before/after measurements for any performance claim: same binary/Core, config, edition, workload, warm-up and measurement window.
- Read-only device version/provenance, RAM and flash checks before any deployment decision.

## Safety boundary

No Tachyon Core changes, router configuration changes, service interruption, merge, release, install, production deployment or package promotion without explicit authorization. Do not stop services to bypass `SERVICE_RUNNING_HOLD`. A green parent/sibling CI does not qualify a combined branch.



## 2026-12-04 17:55 UTC — Light-build compatibility and latest CI

### Projection-base API simplification

- Replaced the two independent `build_default(generate_runtime_secrets, detect_platform_paths)` flags with one private `build_with_runtime_defaults(runtime_defaults)` switch. The only supported modes are projection-only (`false`) and real runtime defaults (`true`); there is no invalid mixed state.
- `projection_base()` and `RouterStoreData::empty_base()` carry narrow `#[allow(dead_code)]` annotations because their callers are edition/feature-gated and intentionally absent from Light builds. This addresses #98's Clippy `dead_code` failure without weakening linting globally.
- Real `RouterStoreData::default()` and `factory_defaults()` now call `base_with_settings(GlobalSettings::default())` directly, avoiding construction and immediate disposal of a projection settings object.
- The common `src/store.rs` blob is now `26a612f03e3fb13d74c7854a53083a9706af947a` across #90/#91/#96/#97/#98/#99.
- #93's final rustfmt issue was only a missing trailing newline in `cli_routes.rs`; corrected. Its latest run has ShellCheck/Frontend PASS and Rust checks running.

### Latest exact-head CI

| PR | Current head | Run | State |
|---|---|---|---|
| #82 | `08bd4145664e8329786c709434af3ec4a9731b42` | `47390790507` | Frontend/ShellCheck PASS; Rust in progress |
| #90 | `f78c3065e9bf7b259a2cd1825f20fe7a069a969d` | `47391252379` | ShellCheck PASS; Frontend/Locale in progress; Rust pending |
| #91 | `30ae2e4247eccd3e033d85d65a3fb7e1c3228910` | `47391267396` | ShellCheck PASS; Frontend/Locale in progress; Rust pending |
| #93 | `41958fe6c388968dc43230484b8b4597c87bb513` | `47391013765` | ShellCheck/Frontend PASS; Rust toolchain setup in progress |
| #96 | `15152a51c64921774e9d8549c37d6cb1850a734c` | `47391280384` | ShellCheck PASS; Frontend/Locale in progress; Rust pending |
| #97 | `1c6827307aa61946c8cafb670a757fe962ed8022` | `47391295398` | ShellCheck PASS; Frontend/Locale in progress; Rust pending |
| #98 | `4003163b87b5a43e9482090631c680d4c1fee855` | `47391307191` | ShellCheck PASS; Frontend/Locale in progress; Rust pending |
| #99 | `ba3ff0567f719960cd6e0f5a7aa9d4fa6f30c01b` | `47391323003` | ShellCheck PASS; Frontend/Locale in progress; Rust pending |
| #100 | `ed32099e94f5ccc510f579c9741e24cace7b95c4` | `47387932191` | 4/4 SUCCESS including ARM64 package build |

### Branch graph and safety

- Inventory refresh: **53 open PRs / 155 branches**.
- Current comparisons (ahead/behind): #90 vs #82 = 53/7; #91 vs #82 = 24/6; #96 vs #82 = 37/11; #99 vs #91 = 17/24. Reconcile before merge; green component CI does not qualify a combined branch.
- Parser stack remains #87/#89/#92 = 32/17/10 ahead and 0 behind current #48; #95 remains diverged 15/4 from current #87.
- PR mergeability can change as parent branches advance. Continue using commit-DAG comparisons and combined-head CI; do not merge based only on GitHub's mergeable flag.
- No new branch created, no merge/release/promotion/install, no router/Core/service change, and no new deletion.


## 2026-12-04 17:56 UTC — Rust qualification progress

### Exact-head CI

| PR | Current head | Run | Current evidence |
|---|---|---|---|
| #90 | `c56f7df1368fb7647c444464a76b48f86438ab16` | `47392150661` | ShellCheck PASS; Frontend in progress; Rust pending. Previous rustfmt failure in `ubus_bridge.rs` corrected. |
| #91 | `b5d3a246337da62b98fde8585e870dc731754810` | `47392185003` | ShellCheck/Frontend PASS; Rust setup/cache in progress. Previous smart-detect formatting issue corrected. |
| #93 | `8dde49e9e6cb2d3f1cc6fbcedc3ab9af96a7b943` | `47392295844` | ShellCheck PASS; Frontend in progress; Rust pending. MCP helper imports are now gated with `feature = "mcp"`. |
| #96 | `9ff35dba93e486e789d1c0038784a4765a1f210e` | `47392200837` | ShellCheck/Frontend PASS; Rust setup/cache in progress. |
| #97 | `6ad3d3b9f5ee27e637b0f28a156147c7841f59de` | `47391559915` | ShellCheck/Frontend, rustfmt, Clippy, unit tests, Pure-Rust musl/MIPS checks PASS; ARMv6/ARMv7 package build in progress. |
| #98 | `4003163b87b5a43e9482090631c680d4c1fee855` | `47391307191` | ShellCheck/Frontend, rustfmt, Clippy, unit tests, Pure-Rust musl/MIPS checks PASS; ARMv6/ARMv7 package build in progress. |
| #99 | `bd62975d50901c64aeeb25d65a5ec3d475675016` | `47392367125` | ShellCheck PASS; Frontend in progress; Rust pending. |
| #100 | `ed32099e94f5ccc510f579c9741e24cace7b95c4` | `47387932191` | 4/4 SUCCESS including ARM64 package build. |

### Latest corrections

- #90: rustfmt split the borrowed Core-health payload call and collapsed the `version_ok` expression; current head contains the formatter output.
- #91: current branch includes the corrected final-newline state for `smart_detect.rs`.
- #93: the prior Rust run exposed 15 unresolved `requires_full_json` calls. The helper is now `#[cfg(feature = "mcp")]` and imported only under the same feature in DNS-fuzzer and route modules. Fuzzer, inbound and Telegram helpers remain feature-gated. Current exact-head CI is running.
- #98: the Light-build dead-code issue is resolved by method-local allowances on the two intentionally feature-gated projection helpers; current Rust formatting, Clippy, unit tests and cross-target checks have passed.
- #97: its current Rust checks have passed through musl/MIPS; package qualification remains.

### Current branch graph

- Inventory remains **53 open PRs / 155 branches**.
- Ahead/behind: #90 vs #82 = 55/7; #91 vs #82 = 25/6; #96 vs #82 = 38/11; #97 vs #90 = 23/31; #98 vs #90 = 19/30; #99 vs #91 = 19/25; #93 vs #84 = 42/3; #100 vs #90 = 2/31.
- #87/#89/#92 remain 32/17/10 ahead and 0 behind current #48; #95 remains diverged 15/4 from current #87.
- Branch reconciliation remains a separate gate. No PR was merged or promoted; no new branch was created.

## 2026-12-04 17:56 UTC — latest snapshot/parser qualification checkpoint

### Exact-head work in progress

| PR | Current branch head | Latest run | State |
|---|---|---|---|
| #90 MCP/route-explain + in-place redaction | c56f7df1368fb7647c444464a76b48f86438ab16 | 47392150661 | ShellCheck/packager PASS; frontend/locale running; Rust not yet reported |
| #91 AdGuard/Smart Detect projections | b5d3a246337da62b98fde8585e870dc731754810 | 47392185003 | ShellCheck/packager PASS; frontend/locale running; Rust not yet reported |
| #96 Telegram/AI Doctor projections | 9ff35dba93e486e789d1c0038784a4765a1f210e | 47392200837 | ShellCheck/packager PASS; frontend/locale running; Rust not yet reported |
| #97 Doctor/Leak/FakeIP projections | 6ad3d3b9f5ee27e637b0f28a156147c7841f59de | 47391559915 | ShellCheck/frontend PASS; Rust unit tests running |
| #98 UBUS Leak Check projection | 4003163b87b5a43e9482090631c680d4c1fee855 | 47391307191 | Earlier Clippy failure was dead_code for feature-gated projection constructors; method-local lint allowances added; final exact-head confirmation pending |
| #93 UBUS CLI module split | 8dde49e9e6cb2d3f1cc6fbcedc3ab9af96a7b943 | 47392295844 | Exact-head CI running |

### Completed code-bearing checks, branch-head caveat

- #87 WDTT/CSQTT parser split: run 47386666727 passed all jobs on code-bearing SHA db919d2965d67d54c934400cb3d28c1efa05b254; branch subsequently advanced to 78aad7cced35eed4a287b866cde4dc190d229ad4. Requalify the new branch head before promotion.
- #89 geo country-detection allocation reduction: run 47386686685 passed on code-bearing SHA dfb102d676b84223d794fddc1218b05ea220b2cf; branch subsequently advanced to 642e206b746e32834ab3239e346b2038c5b45d7a. Requalify the new branch head.
- #92 incremental HTTP header scan: run 47386836135 passed on code-bearing SHA 1f0dacb12dfd2034d260a112fd4b2288efb9d84c; branch subsequently advanced to 27c67d53dfac9fe21003acc64e3298cebb12a1b9. Requalify the new branch head.
- #94 geo helpers extraction: run 47378623008 passed on recorded SHA 57e0c0a52968476b40d9986d0d59144378c87a49.
- #95 proxy URI dispatcher extraction: run 47386479775 passed on code-bearing SHA 2f9186000c51417aaa5e28dd2e7eddc88052509b; branch subsequently advanced to 4ced63b0b4260cf7ad05aad452e4a9076df88c9f. Requalify the new branch head.

### Regression findings and cleanup policy

- An older #97 run failed one new projection test because it expected outbound_sources to be empty. The latest head has a new exact-head run in progress; do not treat the older failure as current, and do not mark the test fixed until the latest Rust job completes.
- An older #98 run failed Clippy on feature-gated projection constructors. Narrow method-local allowances were added; no global lint suppression. Verify latest exact-head result before marking green.
- No new deletion is justified by the current audit. Keep generated frontend/locale inputs, packaging files, docs/screenshots and platform-specific modules. Do not use broad cleanup or delete branches.
- No merge, release, package promotion, install, router/Core/service change or deployment. Structural optimization is not a measured runtime speedup; same-device benchmarks remain required.

## 2026-12-04 18:03 UTC — follow-up CI refresh

- #90 branch advanced after a failed formatting run: the failure was a truncated UBUS CLI test tail; commit e65ec78 restores the omitted test tail. Current head 72e1010d44420bcfb491330e36703924fd37d7d8, run 47393350714: ShellCheck PASS; frontend/locale running; Rust pending. Do not use the older failed run as current.
- #91 current head cafabf175b8149fa95de490e403d4f4988c127a7, run 47392537075: ShellCheck/frontend PASS; Rust unit tests running. Earlier qualified artifact remains tied to d8b39d2630b904fd040c40009e5ac28857b07588 only.
- #93 current head 73ca15adbdc2d101c3d33f016873d97acb547bad, run 47393371690: ShellCheck PASS; frontend/locale running. Prior rustfmt failure on 8dde49e was import ordering in cli_dns_fuzzer.rs; current file has the import in rustfmt order.
- #96 head 9ff35dba93e486e789d1c0038784a4765a1f210e, run 47392200837: ShellCheck/frontend PASS; Rust ARMv6/ARMv7 package step running.
- #97 head 6ad3d3b9f5ee27e637b0f28a156147c7841f59de, run 47391559915: ShellCheck/frontend PASS; Rust ARMv6/ARMv7 package step running. Its earlier snapshot assertion failure is not the latest result.
- #98 head 4003163b87b5a43e9482090631c680d4c1fee855, run 47391307191: ShellCheck/frontend PASS; Rust ARMv6/ARMv7 package step running; the previously observed Clippy/Light lint issues are no longer blocking this run.
- #99 head 74a88945669fd5434b55782158455ef6934d781a, run 47393320060: ShellCheck PASS; frontend/locale running.
- #87/#89/#92/#95 current heads differ from their successful code-bearing test SHAs only by a one-commit generated locale timestamp refresh (four PO/POT files, no Rust or runtime source changes). Record this as generated-only drift; avoid further timestamp-only commits.
- No new deletion is justified; no source files removed in this checkpoint. No merge, release, package promotion, install, router/Core/service change or deployment.

## Architecture inventory — next safe simplification targets

A recursive Git tree audit of the qualification baseline branch (tracked source blobs; byte sizes, not runtime memory) found the largest Rust modules:

| File | Size | Direction |
|---|---:|---|
| src/config_gen.rs | 1,473,417 B | Active decomposition: WDTT/CSQTT, geo helpers and proxy URI dispatcher are being extracted into cohesive private modules. |
| src/ubus_bridge.rs | 913,019 B | Active decomposition: CLI handler groups are being extracted; preserve feature-gated imports and test tail. |
| src/store.rs | 651,825 B | Shared projection/default constructor simplified; next audit should separate schema/default/persistence only where ownership is cohesive. |
| src/diagnostics.rs | 488,574 B | Snapshot reductions underway; defer module split until route/doctor/leak/fakeip responsibilities and tests stabilize. |
| src/core_mgr.rs | 486,394 B | Candidate for a focused lifecycle/telemetry boundary audit after current branches qualify. |

Generated LuCI bundles, locale mirrors, contract files and UI assets are large by design and remain build/runtime inputs; size alone is not deletion evidence. Do not create another decomposition branch while the current stacked snapshot/parser branches are still being qualified. Prefer finishing/reconciling current work, then take the smallest cohesive extraction with regression tests.
## 2026-12-04 18:20 UTC — base retarget and exact-head CI

### Current exact-head CI

| PR | Head | Base | Run | Latest verified state |
|---|---|---|---|---|
| #90 | `5f053de447b6190d7de0873aa7346baa51234f2a` | `08bd4145664e8329786c709434af3ec4a9731b42` | `47395217062` | ShellCheck/Frontend PASS; Rust qualification running |
| #91 | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `08bd4145664e8329786c709434af3ec4a9731b42` | `47395344882` | ShellCheck/Frontend PASS; Rust qualification running |
| #93 | `39250a24a3bead909c7d07fa14b829a194213504` | `4bd6a88800eab6c7be5c60465a629decd08e1d06` | `47395048572` | ShellCheck/Frontend PASS; Rust qualification running |
| #96 | `9ff35dba93e486e789d1c0038784a4765a1f210e` | `6fc20c3019956927bb369460edb88ce31cc999f1` | `47392200837` | Rust Check/Test/Pure-Rust PASS; ARM64 package job cancelled |
| #97 | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `32f02512a21747563db645be098367ffec24384e` | `47393619910` | ShellCheck/Frontend PASS; Rust qualification running |
| #98 | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `2e8e91fb11b7ed91929ca5c924dd4f3a7c834b6a` | `47393635533` | ShellCheck/Frontend PASS; Rust qualification running |
| #99 | `50ce05d5b73394408a80fe3027acb0199d556cd4` | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `47397367708` | ShellCheck/Packager PASS; Frontend/Locale running; Rust pending after dead-adapter cleanup |
| #100 | `ab107d3fbc969070fc43e66385296146f1a6720d` | `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4` | `47392969543` | All four CI jobs PASS, including ARM64 package qualification |

### Parent synchronization and branch graph

- PR #90 and #91 are now retargeted directly to current #82 head `08bd4145664e8329786c709434af3ec4a9731b42`; comparisons are 60/0 and 27/0 ahead/behind. Their exact-head Rust qualification remains active.
- #96 is still based on older cleanup head `6fc20c3`, diverged 38/11 from current #82. Its Rust tests pass, but its ARM64 package job was cancelled; requalify after parent sync.
- #93 remains 52/3 diverged from current #84. #97/#98/#100 remain children of an older #90 head; #99 remains a child of an older #91 head.
- Child comparisons: #90→#97 24/43; #90→#98 20/42; #91→#99 24/33; #90→#100 3/43. #100 has 4/4 CI on its current head but is still based on an older parent; do not merge on component CI alone.
- #90's complete `src/ubus_bridge.rs` remains restored; current merged file size is 913,019 bytes. Recovery commit `255dd444fd2c55d2616b7b3515fa439f14f487d2` remains in its ancestry.
- #99's rustfmt failure on head `842bcc4` was fixed in current head `68e5e55`; new exact-head run `47396673342` is active. The current snapshot keeps output-parity coverage.
- No new source deletion is justified. Freeze new qualification branches until parent-first reconciliation is complete.

### Next gates

1. Finish exact-head CI for #90/#91/#93/#96/#97/#98/#99; verify #100's passing artifacts against the intended source/base before promotion.
2. Reconcile #96 and #93 with current parents after their own CI; then rebase children #97/#98/#100 and #99 in dependency order.
3. Run combined-head CI after each parent/child reconciliation.
4. Benchmark snapshot and telemetry changes on the same target device/config/workload before claiming quantitative speedups.
5. Continue deletion only when tracked references, generators, tests, packaging and runtime consumers prove a file is orphaned.

No new source deletion, merge, release, package promotion, install, router/Core/service change or deployment was performed.

## 2026-12-04 18:21 UTC — latest Rust CI progress

- #90 run 47395217062: formatting, Clippy, unit tests, service-probe prerequisites, musl and MIPS all PASS; ARMv6/ARMv7 package build is running.
- #91 run 47395344882: same checks PASS; ARMv6/ARMv7 package build is running.
- #96 run 47395592676: same checks PASS; ARMv6/ARMv7 package build is running.
- #99 run 47396673342: rustfmt PASS after commit 68e5e55; Clippy is running. Unit tests and cross-target/package checks have not started yet.
- Keep all four branches open/Draft until their exact-head jobs complete. No merge or promotion based on partial CI.
## 2026-12-04 18:21 UTC — typed telemetry projections and parent alignment

- #82 exact-head CI `47390790507` is 4/4 SUCCESS, including ARM64 package build.
- #84 (`7badeca`) and #90 (`5f053de`), #91 (`05f3590`), #96 (`0ab91d7`) now include current #82 (`08bd414`) in their ancestry. These are branch-sync merge commits only; no PR was merged.
- #99 replaced the earlier broad store snapshot with typed `TelemetryStoreSnapshot` records. Tag-only operations use a projection without AdGuard inline-rule inputs; the full telemetry path retains the complete AdGuard snapshot.
- `TelemetryCustomSourceTag { tag: Option<String> }` extracts the one needed field and ignores unrelated nested JSON. The custom tag is retained as a typed `Option<String>`, avoiding reconstruction of a JSON string.
- #93's full-edition fallback helper is no longer incorrectly gated on MCP. Imports are gated by the features that actually disable the corresponding fuzzer, AdGuard and Telegram call sites.
- Exact-head CI remains active for #84/#90/#91/#93/#96/#97/#98/#99. #100 is 4/4 SUCCESS including ARM64 package. See PROJECT_STATUS for run IDs and branch topology.
- No new qualification branch, additional deletion, PR merge, release, install, router/Core/service change or deployment. No quantitative performance claim without same-device A/B measurement.

## 2026-12-04 — PR #99 dead-code cleanup

- Clippy on run 47396673342 identified two dead functions: the old ingest_core_telemetry_payloads_in(&RouterStoreData) adapter and ingest_core_telemetry_payloads_tracked_in. They became unreachable after telemetry switched to the detached InlineRulesInputSnapshot.
- Commit 50ce05d5b73394408a80fe3027acb0199d556cd4 removes those adapters, renames the live snapshot-taking entrypoint to ingest_core_telemetry_payloads_in, and updates the UBUS call site. The processing path remains ingest_core_telemetry_payloads_tracked_with_inputs_in.
- Exact-head run 47397367708: ShellCheck/Packager PASS; Frontend/Locale running; Rust pending. Do not mark qualified until Clippy, tests, cross-target checks and ARM packaging finish.
- No files deleted; this cleanup removes dead functions only. No merge, release, install or deployment.
## 2026-12-04 18:26 UTC — exact-head qualification refresh

- #84 head `7badeca9f72532febdb6f10fec7b0721d190be5b`, run `47394511412`: 4/4 SUCCESS, including ARM64 package.
- #97 head `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0`, run `47393619910`: 4/4 SUCCESS, including ARM64 package. It remains 24/43 ahead/behind current #90, so the green run does not qualify a rebased child.
- #98 head `8e71835dc22eb2db7c793b5a215704ef00f2db05`, run `47393635533`: 4/4 SUCCESS, including ARM64 package. It remains 20/42 ahead/behind current #90.
- #99 current head `f2b44fc193e2a4d602561eb32d81fe6cf20f06de`, run `47399220566`: ShellCheck PASS; Frontend/Locale running; Rust pending. Earlier Clippy failures exposed test-only adapter and dead-code cleanup issues; current head removes unused display wrappers and keeps store-shaped AdGuard adapters under `#[cfg(test)]` only.
- #90/#91/#96 are aligned with current #82; #84 is current and #93 remains 13 commits behind it. #97/#98/#100 still descend from older #90; #99 still descends from older #91.
- #90 (`47395217062`), #91 (`47395344882`), #93 (`47395048572`) and #96 (`47395592676`) have Frontend/ShellCheck/Rust PASS and are at ARM package qualification. #97 (`47393619910`) and #98 (`47393635533`) are 4/4 SUCCESS on their exact older-parent heads. #99 (`71294131774` / `47398191864`) is at Clippy.
- #100's 4/4 success and artifact `15873880853` remain verified for exact source SHA `ab107d3`; package checksums and APK/IPK binary equality pass. It is not promoted because it remains stale against current #90.

Next: finish #90/#91/#93/#96/#99 exact-head CI; only then reconcile #93 to #84, #97/#98/#100 to #90, and #99 to #91, running combined-head CI after each parent-first update. No PR merge, release, install, package promotion, router/Core/service change or deployment occurred.


## 2026-12-04 18:30 UTC — integration discipline and latency diagnostics

### Current order

1. **#82 cleanup base:** exact-head run `47390790507` is 4/4 SUCCESS, including ARM64 package. Keep it as the parent integration base until the stack is reconciled.
2. **#90/#91/#96 snapshots:** finish exact-head CI first. #90 has Rust checks green and ARM64 package in progress; #91/#96 are still in cross-target/package qualification.
3. **#93 ubus module split:** finish exact-head CI, then reconcile its parent to current #84 before considering it qualified.
4. **#97/#98/#100 children of #90:** their existing 4/4 green runs are tied to older #90 ancestry. Rebase only after #90 is stable, then rerun the combined heads.
5. **#99 child of #91:** latest head `7da0cb4`, run `47397849078`; ShellCheck/Frontend green, Rust checks running. Reconcile only after #91 is stable.
6. **#103 latency reason fix:** child of #82; preserve the current retry/fallback behavior. Run `47398290924` is active after correcting the group-latency test fixture. It changes only the diagnostic source and its tests.
7. **#83 temporary-note cleanup:** now one-file-only deletion of `tmp_msg.txt`; keep separate from runtime changes.

### Execution discipline

- Stop opening additional optimization PRs until the current parent/child stack has been qualified and consolidated. Prefer adding tightly scoped fixes to the correct current branch.
- Do not copy entire files between `main` and qualification branches when their implementations differ. Port minimal hunks and preserve branch-specific behavior; the latency work exposed a retry/fallback regression in the main-based draft.
- Avoid force-pushing active branches or making repeated commits while CI is running. Batch compatible edits, then run exact-head CI once.
- Do not mark performance work complete from code inspection alone. Require same-device before/after measurements for CPU, allocations, RSS, lock wait/hold time, disk I/O and request latency where applicable.
- No merge, release, package promotion, install, router/Core/service change or deployment until exact-head CI, ancestry reconciliation and review are complete.


## 2026-12-04 18:35 UTC — exact-head qualification and telemetry cleanup

- #90 `5f053de447b6190d7de0873aa7346baa51234f2a` / `47395217062`: 4/4 SUCCESS including ARM64 package; base is current #82.
- #91 `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` / `47395344882`: 4/4 SUCCESS including ARM64 package; base is current #82.
- #93 `39250a24a3bead909c7d07fa14b829a194213504` / `47395048572`: 4/4 SUCCESS including ARM64 package; still 13 commits behind current #84.
- #96 `0ab91d78578ffc4b1df38445f972a9e508140c76` / `47395592676`: 4/4 SUCCESS including ARM64 package; aligned with current #82.
- #97 `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0`, #98 `8e71835dc22eb2db7c793b5a215704ef00f2db05`, and #100 `ab107d3fbc969070fc43e66385296146f1a6720d` each have 4/4 CI on their exact heads, but remain based on older #90 ancestry.
- #99 `f2b44fc193e2a4d602561eb32d81fe6cf20f06de` / `47399220566`: ShellCheck PASS; Frontend running; Rust pending. Its latest code removes dead display wrappers, replaces a feature-gated helper call with the direct tag-display snapshot constructor, and uses a cfg-safe struct update for inline rules.
- #99 production AdGuard ingestion now accepts a detached `InlineRulesInputSnapshot`; store-shaped compatibility adapters remain only under `#[cfg(test)]`. No `allow(dead_code)` suppression was added.
- #103 `78dd19baf37f24f6ba7e03fc9c9817c25d0dda90` is a new diagnostics-only draft against current #82; its initial CI run `47398290924` had ShellCheck PASS and Frontend running. It is not part of the backend snapshot stack.
- Current ancestry comparisons: #82→#90 60/0, #82→#91 27/0, #82→#96 39/0, #84→#93 52/13, #90→#97 24/43, #90→#98 20/42, #91→#99 32/33, #90→#100 3/43 (ahead/behind).
- No additional source files were deleted. No PR was merged, no package was promoted, and no router/Core/service change or deployment occurred.

## 2026-12-04 19:20 UTC — continuation: telemetry integration and branch reconciliation

### Current exact-head qualification

| PR | Current head | Run | Verified state |
|---|---|---|---|
| #90 | `b0d79e07132e3f937ca3cffb9f388db954648e53` | `47400565214` | 4/4 SUCCESS, including qualified ARM64 package |
| #91 | `a94878361b84fc7bdbdaf034598db48d64acafb6` | `47400725982` | 4/4 SUCCESS, including qualified ARM64 package |
| #96 | `152bf7fe77f32b03e183742ec966da9914937da5` | `47400831544` | 4/4 SUCCESS, including qualified ARM64 package |
| #93 | `39250a24a3bead909c7d07fa14b829a194213504` | `47395048572` | 4/4 SUCCESS on its exact head; still requires parent reconciliation |
| #97 | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `47393619910` | 4/4 SUCCESS on an older-parent head only |
| #98 | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `47393635533` | 4/4 SUCCESS on an older-parent head only |
| #99 | `6c86535e02a0d2ba39f9f0b1834b5dcea23d9351` | `47407046163` | ShellCheck PASS; Frontend running; Rust and ARM64 pending |
| #100 | `ab107d3fbc969070fc43e66385296146f1a6720d` | `47392969543` | 4/4 SUCCESS on an older-parent head only |
| #103 | `78dd19baf37f24f6ba7e03fc9c9817c25d0dda90` | `47398290924` | 4/4 SUCCESS, including qualified ARM64 package |

PR #99's previous head `619fed312c6cdd62a82f7503ccca2692e3d3053c` failed Rust compilation in run `47402215434`. The failure was caused by five remaining Telegram notification call sites referencing store-based tag-display helpers removed by the snapshot refactor. Commit `6c86535e02a0d2ba39f9f0b1834b5dcea23d9351` migrates those call sites to the typed snapshot API. The new exact-head run must finish 4/4 before #99 is called qualified.

### Branch graph and integration gate

Current comparisons (ahead/behind):

- #84 → #90: 61/0.
- #90 → #91: 28/0.
- #90 → #96: 40/0.
- #91 → #99: 36/103.
- #96 → #99: 41/120.
- #90 → #99: 41/80.

The #99 branch is substantially diverged from the current #91 and #96 heads. Its standalone exact-head CI, even if green, is not evidence that the combined parent/child stack is qualified. After #99's CI completes, reconcile the branch graph parent-first and resolve the overlapping `src/store.rs`, `src/adguard_hosts.rs`, and `src/tg_bot.rs` changes across #91, #96 and #99. Run full exact-head CI on the resulting combined branch. Do not merge any of these Draft PRs as a shortcut.

### Next actions

1. Finish run `47407046163` on exact #99 head `6c86535`; inspect any failure before editing.
2. Build one parent-first integration stack from the qualified #90 base, incorporating #91/#96 and then #99 in dependency order; reconcile overlapping files rather than copying whole files.
3. Run combined-head CI (Frontend/Locale, ShellCheck/Packager, Rust/Clippy/tests/Pure-Rust/cross-target and qualified ARM64 package).
4. Only after integration, consider same-device A/B benchmarks for CPU, allocations, RSS, lock wait/hold and request latency. No numeric performance improvement is claimed yet.
5. Keep new independent optimization branches and speculative file deletion frozen until the current stack is reconciled.

No PR merge, release, package promotion, install, router/Tachyon Core/service modification or deployment was performed.



## 2026-12-04 19:20 UTC — current telemetry stack checkpoint

- PR #90 (`b0d79e0`, run `47400565214`), #91 (`a948783`, run `47400725982`), #93 (`39250a2`, run `47395048572`), #96 (`152bf7f`, run `47400831544`) and #100 (`ab107d3`, run `47392969543`) have 4/4 exact-head CI success. #97/#98 also have green exact-head runs on older #90 ancestry.
- PR #99 head `619fed312c6cdd62a82f7503ccca2692e3d3053c` failed run `47402215434` at Rust compile: `src/tg_bot.rs` still called the removed store-shaped tag-display helpers. Commit `6c86535e02a0d2ba39f9f0b1834b5dcea23d9351` migrated both Telegram notification paths to `telemetry_tag_display_snapshot`, `build_telemetry_tag_display_map_from_snapshot` and `resolve_telemetry_tag_display_name_from_snapshot`.
- New exact-head run `47407046163` on `6c86535` is still running: ShellCheck/Packager passed; Frontend/Locale is in progress; Rust and package results are not yet available. Do not mark #99 qualified yet.
- Current DAG: #84→#93 = 52/13; #90→#97 = 24/52, #90→#98 = 20/51, #90→#100 = 3/52; #91→#99 = 36/103 (ahead/behind). #93/#90 overlap in `src/ubus_bridge.rs`; #96/#99 overlap in `src/tg_bot.rs`.
- No PR merge, release, package promotion, install, router/Core/service change, deployment or new source deletion. No quantitative speedup is claimed without matched-device benchmarks.

## 2026-12-04 19:23 UTC — PR #99 formatting correction and requalification

- PR #99 commit `6c86535` fixed the five unresolved telemetry helper calls from run `47402215434` by migrating Telegram notification consumers to the typed snapshot API.
- Exact-head run `47407046163` on `6c86535` then failed only `cargo fmt --all --check` in the two snapshot resolver assignments in `src/tg_bot.rs`. Commit `c3cc11f2e943ca8cf4e8699e836ca225a7bc8ba6` applies the rustfmt line wrapping.
- New exact-head run `47407602484` on `c3cc11f` is in progress: ShellCheck/Packager passed; Frontend/Locale is running; Rust and package results are pending.
- Current comparisons (ahead/behind): #91→#99 = 37/103, #96→#99 = 42/120, #90→#99 = 42/80. The #99 branch remains substantially diverged from all three parents and overlaps #91/#96 in `src/store.rs`, `src/adguard_hosts.rs` and `src/tg_bot.rs`. Do not rebase or merge while the current exact-head run is active; after it passes, reconcile #90→#91/#96 first, then #99, and rerun combined-head CI.
## 2026-12-04 19:25 UTC — PR #99 node-selection clone removal

- Commit `5ed0ab88fccfab8834033b8f42725e22b6c0b204` updates `src/tg_bot/menus.rs` `handle_sec_pick`: it removes `state.data.read().await.clone()` and constructs `telemetry_tag_display_snapshot(&store)` while holding the read guard, then releases the guard before building the display map and resolving the label.
- This keeps the operation on the narrow typed projection and avoids cloning unrelated store collections, credentials and caches. It adds no dependency and does not change the displayed label contract; performance benefit remains unquantified.
- Exact-head run `47407906612` on `5ed0ab8` is active: ShellCheck/Packager SUCCESS; Frontend/Locale running; Rust and package checks pending.
- Current #91→#99 comparison is 38 ahead / 103 behind; #96→#99 is 43 ahead / 120 behind. Reconcile #91/#96 before #99 and run combined-head CI.
