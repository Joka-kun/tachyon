# ROADMAP — Tachyon Fork

Last updated: 2026-12-04 18:19 UTC

> This is the single current plan, not an activity log. GitHub branches are being updated concurrently; the SHAs and CI run IDs in `PROJECT_STATUS.md` are a point-in-time snapshot. Recheck a PR head before rebasing or merging.

## Product and architecture target

- Keep one Tachyon control-plane daemon and a separate upstream Tachyon Core.
- Reuse OpenWrt-native `procd`, UCI and ubus; retain the Entware init integration.
- REST, UBUS, MCP and Telegram remain adapters over shared domain operations, not separate state owners.
- Preserve config JSON, routing, DNS, WireGuard, firewall, transaction, backup/rollback and restart behavior.
- Prefer mature existing implementations over custom replacements. Do not add microservices, another supervisor, a second store or speculative dependencies.
- Keep Tachyon Core upstream-owned and unchanged.

## P0 — stabilize the branch graph before merging

### 1. Parser/config-generation stack

- #48 is the MASQUE extraction parent. Current head: `c0cdf9043e2e9a23fead40bf3171898608cdf684`. Its last code-bearing run `47383046180` passed 4/4, but the ARM64 artifact is not accepted as deployment evidence until source/artifact provenance is independently verified.
- #87, #89 and #92 contain the current #48 head in their ancestry (compare current #48 to their heads: 32/0, 17/0 and 10/0 ahead/behind). Their latest commits are `[skip ci]` PO/POT timestamp-only changes; prior code-bearing CI runs are recorded in PROJECT_STATUS. Do not rebase them repeatedly for timestamp-only churn.
- #95 extracts `parse_proxy_uri` into `src/config_gen/proxy_uri.rs` and keeps the existing public entry point. Code-bearing run `47386479775` passed on `2f9186000c51417aaa5e28dd2e7eddc88052509b`; current head `4ced63b0b4260cf7ad05aad452e4a9076df88c9f` differs only in four generated PO/POT timestamp files. Current #87 to #95 remains diverged 15/4; reconcile after the parser parent is stable.

### 2. Cleanup and CLI stack

- #80 removes the proven obsolete compiled LuCI `.lmo`. #82 removes the proven orphan divider SVG and stale SFTP `.env.example`.
- Keep the inert projection builder with its first production consumer rather than adding an unused helper to cleanup-only #82. The parent retains its existing `RouterStoreData::empty_base()` behavior; #90 introduces `GlobalSettings::projection_base()` and makes its projection path credential- and platform-probe-free while preserving full `Default` semantics.
- #84 now includes current #82 head (8/0 ahead/behind); qualify its exact head before rebasing #93.
- #93 extracts UBUS CLI handlers into four modules with explicit feature gates. Current head `39250a24a3bead909c7d07fa14b829a194213504`; run `47395048572` has ShellCheck/Frontend PASS and Rust Clippy in progress. It remains diverged 52/13 from current #84 and overlaps #90 in `src/ubus_bridge.rs`.

### 3. Store/telemetry performance stack

- #90, #91 and #96 now all include current #82 head `08bd4145664e8329786c709434af3ec4a9731b42` (60/0, 27/0 and 39/0 ahead/behind). Finish their exact-head CI, then qualify the combined head.
- #90 defers store/telemetry snapshots until a selected CLI branch needs them, uses narrow snapshots for status-only commands, and uses an inert store base for read-only projections. The core-health payload accepts only `core_running` and `core_version`, avoiding a full `LiveTelemetry` clone for early CLI commands. Current head `5f053de447b6190d7de0873aa7346baa51234f2a`; run `47395217062` is in Rust cross-compilation. Preserve credential-generating `Default` semantics for real store creation.
- #91 narrows AdGuard/Smart Detect projections. Its recurring Smart Detect worker uses `GlobalSettings::projection_base()` rather than `Default`, avoiding the 10,000-round SHA-256 password-hash loop and random credential generation on each worker snapshot. Current head `05f3590fb8f88445e0eea8f3a4bb176268eaf92e`; run `47395344882` is in Rust cross-compilation.
- #96 narrows Telegram observer and AI Doctor snapshots. It excludes admin hashes/salts, session secrets, API tokens, Telegram bot tokens, admin IDs and webhook secrets. Current head `0ab91d78578ffc4b1df38445f972a9e508140c76` now includes current #82 (39/0); run `47395592676` is in Rust unit tests.
- #97 and #98 are children of older #90 heads; current #90 comparisons are diverged 24/43 and 20/42. #100 is also based on older #90 ancestry (3/43). Rebase only after #90 is stable. #97/#98 now share the `src/store.rs` projection constructor blob `26a612f03e3fb13d74c7854a53083a9706af947a` with #90/#91/#96/#99.
- #99 is based on older #91 ancestry; current #91 to #99 is diverged 26/33. Rebase after #91 is stable. Its typed `TelemetryStoreSnapshot` separates tag-display-only snapshots from the full AdGuard inline-rule snapshot.
- #99's typed telemetry projection retains only identity/display/association fields and a scalar balancer member count; custom-source JSON is parsed into a tag-only structure. Tag-display-only paths do not copy AdGuard inline rules; regression tests cover balancer and inline-rule parity.

### 4. Integration order

1. Finish #82 exact-head CI; rebase and qualify #84.
2. #90/#91/#96 now include current #82; finish their exact-head CI and run combined-head CI.
3. After #84 and #90 qualify, rebase #93 onto current #84 and integrate its UBUS split with #90. Run exact combined-head CI.
4. Qualify #90/#91/#96 combined on the current cleanup base.
5. Rebase #97/#98/#100 onto #90 and #99 onto #91; resolve same-file changes and run combined CI.
6. Rebase #95 onto current #87. Qualify #87/#89/#92/#95 on exact current code heads.
7. Only then consider PR promotion. Keep every PR Draft until its own exact-head and combined-base gates pass.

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
- The common `src/store.rs` blob is now `26a612f03e3fb13d74c7854a53083a9706af947a` across #90/#91/#96/#99.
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
## 2026-12-04 18:17 UTC — parent sync and exact-head qualification

### Current exact-head CI

| PR | Head | Run | Latest verified state |
|---|---|---|---|
| #90 | `5f053de447b6190d7de0873aa7346baa51234f2a` | `47395217062` | ShellCheck/Frontend PASS; Rust qualification queued |
| #91 | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `47395344882` | ShellCheck/Frontend PASS; Rust qualification running |
| #93 | `39250a24a3bead909c7d07fa14b829a194213504` | `47395048572` | ShellCheck/Frontend PASS; Rust qualification running |
| #96 | `9ff35dba93e486e789d1c0038784a4765a1f210e` | `47392200837` | ShellCheck/Frontend PASS; Rust qualification running |
| #97 | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `47393619910` | ShellCheck/Frontend PASS; Rust qualification running |
| #98 | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `47393635533` | ShellCheck/Frontend PASS; Rust qualification running |
| #99 | `842bcc4bef589844ae17d9ae5b4ad89fdd28a4e8` | `47396036028` | ShellCheck PASS; Frontend/Locale running; Rust pending |
| #100 | `ab107d3fbc969070fc43e66385296146f1a6720d` | `47392969543` | ShellCheck/Frontend PASS; Rust qualification running |

### Parent synchronization and branch graph

- #90 and #91 now include the current #82 head as a merge parent. Comparisons are #82→#90 60/0 and #82→#91 27/0 (ahead/behind); their latest exact-head CI is running.
- #96 remains diverged from current #82 by 38/11. #93 remains diverged from current #84 by 52/3.
- Child comparisons: #90→#97 24/43; #90→#98 20/42; #91→#99 24/33; #90→#100 3/43. These children still need parent-first reconciliation after the parents qualify.
- #97/#98 retain the older `src/store.rs` blob (`f05288a4aaaf60c31eeefa027b85e5a2231732b0`); #90/#91/#96/#99 share the newer blob (`26a612f03e3fb13d74c7854a53083a9706af947a`).
- #90's full `src/ubus_bridge.rs` was restored in commit `255dd444fd2c55d2616b7b3515fa439f14f487d2`; current merged head still has the full 913,019-byte file. The recovery commit remains in its ancestry.
- #93 keeps explicit feature-gated imports; its CLI module extraction is structural, not a measured runtime speedup.
- #99's typed telemetry projection retains only identity/display/association fields and a scalar balancer member count; custom-source JSON is parsed into a tag-only structure. Tag-display-only paths do not copy AdGuard inline rules; regression tests cover balancer and inline-rule parity.
- #99's previous rustfmt failure was on an older head; current head `842bcc4` has a new exact-head run `47396036028`.

### Next gates

1. Finish exact-head CI for #90/#91/#93/#96/#97/#98/#99/#100; fix only failures on the exact current head.
2. Reconcile #96 and #93 with their current parents after their own qualification; then reconcile children #97/#98/#100 and #99.
3. Benchmark snapshot and telemetry changes on the same target device/config/workload before claiming quantitative speedups.
4. Continue deletion only when tracked references, generators, tests, packaging and runtime consumers prove a file is orphaned.

No new source deletion, merge, release, package promotion, install, router/Core/service change or deployment was performed.


## 2026-12-04 18:17 UTC — package qualification and telemetry refinement

### Exact-head state

| PR | Current head | Run | State |
|---|---|---|---|
| #90 | `5f053de447b6190d7de0873aa7346baa51234f2a` | `47395217062` | ShellCheck/Frontend PASS; Rust musl cross-compilation in progress |
| #91 | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `47395344882` | ShellCheck/Frontend PASS; Rust musl cross-compilation in progress |
| #93 | `39250a24a3bead909c7d07fa14b829a194213504` | `47395048572` | ShellCheck/Frontend PASS; ARMv6/ARMv7 package qualification in progress |
| #96 | `0ab91d78578ffc4b1df38445f972a9e508140c76` | `47395592676` | ShellCheck/Frontend PASS; Rust musl cross-compilation in progress |
| #97 | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `47393619910` | ShellCheck/Frontend PASS; ARMv6/ARMv7 package qualification in progress |
| #98 | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `47393635533` | ShellCheck/Frontend PASS; ARMv6/ARMv7 package qualification in progress |
| #99 | `842bcc4bef589844ae17d9ae5b4ad89fdd28a4e8` | `47396036028` | ShellCheck PASS; Frontend/Locale in progress; Rust pending |
| #100 | `ab107d3fbc969070fc43e66385296146f1a6720d` | `47392969543` | **4/4 SUCCESS**, including qualified ARM64 package; artifact `15873880853` |

### New source and qualification details

- #96 now includes current #82 as a tree-neutral parent merge plus the generated LuCI ignore rule `*.lmo`. PO/POT sources remain tracked. Exact-head cross-target qualification is still running.
- #99 splits the telemetry projection into a full telemetry snapshot and a tag-display-only snapshot. Tag-only callers no longer copy AdGuard inline-rule inputs; the full telemetry path retains the required inline-rule projection. The latest commit also applies rustfmt to the new tests.
- #100's current head `ab107d3` passed all four jobs. The ARM64 artifact `15873880853` is present and not expired. This is package CI qualification only, not owner deployment or release.
- #90/#91 have passed ShellCheck and Frontend after parent synchronization; Rust musl cross-compilation remains in progress. #93 has passed ShellCheck/Frontend and is at ARMv6/ARMv7 package qualification. #97/#98 are at the same package stage.

### Integration order

- #82→#90 60/0; #82→#91 27/0; #82→#96 39/0; #90→#97 24/43; #90→#98 20/42; #91→#99 24/33; #90→#100 3/43; #84→#93 52/13 (ahead/behind).
- #100 is component-qualified but remains stacked on an older #90 commit; do not merge until parent-first rebase and combined-head CI.
- #96 has the current #82 ancestry; #90 and #91 also have current #82 ancestry. #93, #97, #98, #99 and #100 still require parent reconciliation after their respective parent CI completes.

No new qualification branch, source deletion, merge, release, install, router/Core/service change or deployment.

## 2026-12-04 18:20 UTC — current snapshot qualification refresh

| PR | Head | Base | Run | Current evidence |
|---|---|---|---|---|
| #82 | `08bd4145664e8329786c709434af3ec4a9731b42` | `0779925a6abcdf5900e64699ad1b2927b3097468` | `47390790507` | 4/4 SUCCESS including ARM64 package |
| #90 | `5f053de447b6190d7de0873aa7346baa51234f2a` | #82 head | `47395217062` | Frontend/ShellCheck PASS; Rust tests, service prerequisites, musl and MIPS PASS; ARMv6/ARMv7 package running |
| #91 | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | #82 head | `47395344882` | Frontend/ShellCheck PASS; formatting, Clippy, unit tests, service prerequisites, musl and MIPS PASS; ARM package running |
| #96 | `0ab91d78578ffc4b1df38445f972a9e508140c76` | #82 head | `47395592676` | Frontend/ShellCheck PASS; formatting, Clippy, unit tests, service prerequisites, musl and MIPS PASS; ARM package running |
| #99 | `68e5e55cedbcf64ab06436b79174a245dcca2408` | old #91 head | `47396673342` | ShellCheck PASS; frontend running; Rust pending after rustfmt-only correction |

### Branch graph and next sequence

- #90/#91/#96 are now direct children of #82: ahead/behind #82→#90 60/0, #82→#91 27/0, #82→#96 39/0.
- #99 is still based on old #91 commit d38745b; against current #91 head it is diverged 27/33. After #91 package qualification passes, rebuild/rebase #99 on current #91 and run combined CI.
- #97/#98/#100 still target older #90 ancestry. Reconcile only after #90 qualifies.
- #101 is closed and superseded; no duplicate inert constructor should be reopened.

### Integrity, scope and performance gates

- #90 src/ubus_bridge.rs is complete at 23,569 lines. The earlier truncated tail and final rustfmt issue are repaired; exact-head CI remains the gate.
- #99 src/ubus_bridge.rs is complete at 23,770 lines. The two rustfmt corrections are in commit 68e5e55; run 47396673342 is the new exact-head check.
- Keep REST route-trace and AI Doctor full-store snapshots unchanged until the matcher projection includes all Core reconciliation inputs and passes full parity tests.
- No additional safe file deletion is justified. Preserve generated assets, package inputs, translations and referenced modules.
- No merge, release, package promotion, install, router/Core/service change or deployment. No numeric speedup claim without same-device A/B measurements.