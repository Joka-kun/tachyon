# ROADMAP — Tachyon Fork

Last updated: 2026-12-04 18:12 UTC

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
- #95 extracts `parse_proxy_uri` into `src/config_gen/proxy_uri.rs` and keeps the existing public entry point. It is still based on an older #87 head; current #87 to #95 is diverged 15/4. Rebase after #87's code-bearing CI is qualified.

### 2. Cleanup and CLI stack

- #80 removes the proven obsolete compiled LuCI `.lmo`. #82 removes the proven orphan divider SVG and stale SFTP `.env.example`.
- Keep the inert projection builder with its first production consumer rather than adding an unused helper to cleanup-only #82. The parent retains its existing `RouterStoreData::empty_base()` behavior; #90 introduces `GlobalSettings::projection_base()` and makes its projection path credential- and platform-probe-free while preserving full `Default` semantics.
- #84 is based on an older #82 head; current #82 to #84 is diverged 7/6. Rebase #84 onto the current #82 only after #82's queued CI passes.
- #93 extracts UBUS CLI handlers into four modules with explicit imports. It overlaps #90 in `src/ubus_bridge.rs`; rebase and resolve the combined module boundary after #84 and #90 stabilize.

### 3. Store/telemetry performance stack

- #90, #91 and #96 are siblings based on an older #82 head. Current comparisons against #82 head `08bd4145664e8329786c709434af3ec4a9731b42`: #90 53/7, #91 24/6, #96 37/11 ahead/behind. Reconcile histories after current exact-head CI, then run combined CI.
- #90 defers store/telemetry snapshots until a selected CLI branch needs them, uses narrow snapshots for status-only commands, and uses an inert store base for read-only projections. The core-health payload now accepts only `core_running` and `core_version`, so early CLI snapshots do not need a full `LiveTelemetry`. Preserve `Default` semantics: normal store creation must still generate credentials and platform paths.
- #91 narrows AdGuard/Smart Detect projections. Its recurring Smart Detect worker now uses `GlobalSettings::projection_base()` rather than `Default`, avoiding the 10,000-round SHA-256 password-hash loop and random credential generation on each worker snapshot.
- #96 narrows Telegram observer and AI Doctor snapshots. It must not copy admin hashes/salts, session secrets, API tokens, Telegram bot tokens, admin IDs or webhook secrets. Its tests seed sentinel credentials and assert the projection excludes them.
- #97 and #98 are children of older #90 heads; current #90 comparisons are diverged 19/23 and 16/22. #100 is also based on an older #90 head (2/23). Rebase these only after #90 is stable.
- #99 is based on an older #91 head; current #91 to #99 is diverged 17/24. Rebase after #91 is stable.
- #99's balancer projection retains identity/display fields and a parallel ordered member-count vector; nested balancer configuration vectors are not cloned. A parity test checks that failover telemetry remains unchanged.

### 4. Integration order

1. Finish #82 exact-head CI; rebase and qualify #84.
2. Reconcile #90, #91 and #96 with current #82 in dependency order. Keep `projection_base()` with the first production consumer, and preserve credential-generating `Default` for real configurations.
3. Rebase #93 onto current #84 and integrate its UBUS changes with #90. Run exact combined-head CI.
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
| src/ubus_bridge.rs | 912,405 B | Active decomposition: CLI handler groups are being extracted; preserve feature-gated imports and test tail. |
| src/store.rs | 651,825 B | Shared projection/default constructor simplified; next audit should separate schema/default/persistence only where ownership is cohesive. |
| src/diagnostics.rs | 488,574 B | Snapshot reductions underway; defer module split until route/doctor/leak/fakeip responsibilities and tests stabilize. |
| src/core_mgr.rs | 486,394 B | Candidate for a focused lifecycle/telemetry boundary audit after current branches qualify. |

Generated LuCI bundles, locale mirrors, contract files and UI assets are large by design and remain build/runtime inputs; size alone is not deletion evidence. Do not create another decomposition branch while the current stacked snapshot/parser branches are still being qualified. Prefer finishing/reconciling current work, then take the smallest cohesive extraction with regression tests.
## 2026-12-04 18:02 UTC — source integrity and current qualification

### Source-integrity recovery

- PR #90's earlier exact-head CI run `47392150661` failed at `cargo fmt --all --check` because `src/ubus_bridge.rs` ended mid-call at line 20,004. The root cause was a full-file replacement built from an incomplete 20,000-line fetch range, not an intended code change.
- Restored the missing 3,565-line tail from the PR's base branch `qualification/product-upstream-readme-cleanup-stacked-20261204`, beginning at the corresponding base-file line 19,977. The latest file tail contains the complete tests and module closing braces.
- PR #90 current head: `72e1010d44420bcfb491330e36703924fd37d7d8`; exact-head CI run `47393350714` is in progress. Current comparison to its base is diverged 57/7 (ahead/behind). The `src/ubus_bridge.rs` diff is now 52 additions / 24 deletions, not a multi-thousand-line deletion.
- Process guard: never replace a large source file from a partial fetch. Fetch and assemble all ranges, verify the expected tail and final newline, then inspect the exact PR diff for unexpected deletion counts before committing.

### Current architecture work

- PR #93 current head: `73ca15adbdc2d101c3d33f016873d97acb547bad`; run `47393371690` is in progress. Its UBUS split is an intentional extraction: four child modules add 3,676 lines while the parent removes 3,663 lines. The parent file's tail and closing braces are present. Current base comparison is diverged 43/3.
- PR #93 keeps explicit feature boundaries: `mcp` for `requires_full_json`, `fuzzer` for desync helpers and UCI lock, `server-inbounds` for inbound inspection, and `tg-bot` for Telegram sync. Do not replace these with wildcard imports.
- PR #99 current head: `74a88945669fd5434b55782158455ef6934d781a`; run `47393320060` is in progress. Its telemetry projection now deserializes custom-source JSON into a tag-only struct instead of materializing a general `serde_json::Value`; it trims and rejects empty tags while retaining the same compact projection output. Current comparison to its parent branch is diverged 20/26.
- PR #90/#91/#96 retain the credential-free projection base; real `Default` constructors still generate runtime credentials and platform defaults. Keep the existing regression tests that assert this boundary.

### Next gates

1. Finish exact-head CI for #90, #91, #93, #96, #97, #98 and #99; fix failures on the current head only.
2. Reconcile the stacked branch DAG parent-first and run combined-head CI before any promotion.
3. Benchmark snapshot and telemetry changes on the same target device/config/workload before claiming quantitative speedups.
4. Continue deletion only when tracked references, generators, tests, packaging and runtime consumers prove a file is orphaned.

No PR was merged or promoted. No release, installation, router write, service interruption or Tachyon Core change was performed.

## 2026-12-04 18:06 UTC — latest CI and feature-gate fixes

| PR | Exact head | Run | Latest verified state |
|---|---|---|---|
| #90 | 255dd444fd2c55d2616b7b3515fa439f14f487d2 | 47394118859 | ShellCheck/packager PASS; frontend/locale running; Rust pending |
| #91 | cafabf175b8149fa95de490e403d4f4988c127a7 | 47392537075 | ShellCheck/frontend PASS; ARMv6/ARMv7 package step running |
| #93 | c62121dfb775ff2f4b3eb58930c24e321affbfbd | 47394344802 | New exact-head run queued/running; prior Clippy import warnings corrected with precise feature gates |
| #96 | 9ff35dba93e486e789d1c0038784a4765a1f210e | 47392200837 | ShellCheck/frontend PASS; ARMv6/ARMv7 package step running |
| #97 | 156517fdfdb93fea1d32f5c13c0bab04aaf09ea0 | 47393619910 | ShellCheck/frontend PASS; Rust unit tests running |
| #98 | 8e71835dc22eb2db7c793b5a215704ef00f2db05 | 47393635533 | ShellCheck/frontend PASS; Rust unit tests running |
| #99 | 74a88945669fd5434b55782158455ef6934d781a | 47393320060 | ShellCheck/frontend PASS; musl cross-target checks running |

- #90's previously truncated ubus_bridge.rs tail was restored by e65ec78; compare against its base now shows only 52 additions/24 deletions in that file, not the earlier accidental 3,589-line deletion. Current exact-head CI is running.
- #93's prior Clippy failures were unused requires_full_json imports. The fuzzer fallback import is now gated by mcp AND not(fuzzer); the routes fallback import by mcp AND not(adguard-hosts). This matches the cfg-gated call sites without lint suppression.
- #97/#98 previous failing/cancelled runs are stale; current exact-head runs 47393619910/47393635533 are in progress. Do not mark either green until their Rust jobs finish.
- No new source deletions, merge, release, package promotion, install, router/Core/service change or deployment.


## 2026-12-04 18:06 UTC — exact-head checkpoint and next optimization sequence

### Current qualification heads

| PR | Current head | Latest exact-head run | State |
|---|---|---|---|
| #90 | `255dd444fd2c55d2616b7b3515fa439f14f487d2` | `47394118859` | ShellCheck PASS; Frontend/Locale in progress; Rust pending |
| #91 | `cafabf175b8149fa95de490e403d4f4988c127a7` | `47392537075` | ShellCheck/Frontend PASS; ARMv6/ARMv7 package qualification in progress |
| #93 | `f80364be84b40b2a5d7f09bd161aa92b2f01a9ad` | `47394203652` | ShellCheck PASS; Frontend/Locale in progress; Rust pending |
| #96 | `9ff35dba93e486e789d1c0038784a4765a1f210e` | `47392200837` | ShellCheck/Frontend PASS; ARMv6/ARMv7 package qualification in progress |
| #97 | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `47393619910` | ShellCheck/Frontend PASS; Rust unit tests in progress |
| #98 | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `47393635533` | ShellCheck/Frontend PASS; Rust unit tests in progress |
| #99 | `74a88945669fd5434b55782158455ef6934d781a` | `47393320060` | ShellCheck/Frontend PASS; musl cross-compilation in progress |
| #100 | `ab107d3fbc969070fc43e66385296146f1a6720d` | `47392969543` | ShellCheck/Frontend PASS; ARMv6/ARMv7 package qualification in progress |

### Branch graph: do not merge on green component CI

- Current #82 head: `08bd4145664e8329786c709434af3ec4a9731b42`; current #84 head: `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80`.
- Ahead/behind comparisons: #82→#90 58/7; #82→#91 26/6; #82→#96 38/11; #90→#97 24/34; #90→#98 20/33; #91→#99 20/26; #90→#100 3/34; #84→#93 45/3.
- #90/#91/#96 still target an older #82 base. #93 still targets an older #84 base. #97/#98/#100 and #99 are children of older #90/#91 heads. Reconcile one parent at a time after the parent's exact-head CI passes, then rerun combined-head CI.
- Keep Draft status. Freeze new qualification branches until this DAG is reconciled; do not delete branches as part of file cleanup.

### New source-backed changes

- #91 removes the rustfmt-only EOF discrepancy in `smart_detect.rs`; its current exact-head run is still active.
- #93 now gates the MCP helper import by the actual feature combination in `cli_dns_fuzzer.rs`; exact-head CI is active. The module extraction remains structural, not a claimed runtime speedup.
- #97/#98 reuse `RouterStoreData::base_with_settings(GlobalSettings::default())` directly in normal constructors. This avoids constructing an inert projection base only to replace its settings, while retaining full runtime defaults.
- #100 releases the live telemetry read guard before sending the HTTP response. JSON serialization still occurs while the guard is held; benchmark lock duration before claiming lower writer wait.
- #100's earlier head `ed32099e94f5ccc510f579c9741e24cace7b95c4` passed 4/4, but current head `ab107d3` adds a telemetry change and must pass its own run.

### Next work after this queue stabilizes

1. Reconcile #82 → #90/#91/#96 and #84 → #93; then reconcile #90 → #97/#98/#100 and #91 → #99.
2. Audit remaining full-store clones by semantics. Preserve candidate clones used by checked transactions; prioritize read-only paths only after confirming required fields and output parity.
3. API follow-up candidates: `commit_and_sync` clones a committed store only to call a helper that accepts `&RouterStoreData`; removing the clone would hold the read guard during JSON/cache synchronization, so measure writer wait first. `run_route_trace` also clones the full store, but the current route projection omits `outbound_sources` and `settings.proxy_mode`, both read by engine reconciliation; extend the projection and parity tests before reuse.
4. Keep cleanup evidence-based. The current audit establishes no additional safe orphan beyond the already documented candidates. No broad deletion, no history rewrite.
5. No numeric performance claim without same-device p50/p95, CPU, peak RSS and lock-duration measurements under identical workload/configuration.

No merge, release, package promotion, install, router/Core/service change or deployment was performed.

## 2026-12-04 18:10 UTC — latest branch refresh

| PR | Current head | Run | State |
|---|---|---|---|
| #90 | 2232c180298492a1f652a7be4ea8a0c12a485354 | 47394676099 | ShellCheck/packager PASS; frontend/locale running; Rust pending. New head follows the prior rustfmt-only failure and source-tail repair. |
| #91 | cafabf175b8149fa95de490e403d4f4988c127a7 | 47392537075 | ShellCheck/frontend PASS; ARMv6/ARMv7 package step running. |
| #93 | 0850ccb47b55a546ef0a6a31dc5fdf675aaba589 | 47394710460 | New exact-head run started; ShellCheck and frontend jobs running. |
| #96 | 9ff35dba93e486e789d1c0038784a4765a1f210e | 47392200837 | ShellCheck/frontend PASS; ARMv6/ARMv7 package step running. |
| #97 | 156517fdfdb93fea1d32f5c13c0bab04aaf09ea0 | 47393619910 | ShellCheck/frontend PASS; musl cross-target checks running. |
| #98 | 8e71835dc22eb2db7c793b5a215704ef00f2db05 | 47393635533 | ShellCheck/frontend PASS; musl cross-target checks running. |
| #99 | 159f44534efe891b7d30147858d7a16eaf77f060 | 47394631891 | ShellCheck PASS; frontend/locale running. |

- Treat all above as in progress, not green. The only current evidence is the completed jobs listed in the State column.
- The current PR #90 source diff has been restored to a small UBUS change after the earlier accidental tail truncation; the new head's Rust checks have not yet started.
- No additional source deletion or integration action. No merge, release, package promotion, install, router/Core/service change or deployment.


## 2026-12-04 18:11 UTC — CLI feature-gate correction

- #90 current head `2232c180298492a1f652a7be4ea8a0c12a485354`, run `47394676099`: ShellCheck/Frontend PASS; Rust Clippy in progress. The previous head `255dd44` failed only rustfmt on `version_ok`; current commit applies rustfmt's one-line form.
- #93 current head `39250a24a3bead909c7d07fa14b829a194213504`, run `47395048572`: ShellCheck PASS; Frontend/Locale in progress; Rust pending. The routes module EOF newline was restored in `17465da`.
- Correction to the earlier #93 note: `requires_full_json` is a parent fallback helper, not an MCP-only helper. Child imports are feature-gated to match the fallback call sites: `not(feature = "fuzzer")` in `cli_dns_fuzzer.rs`, and `any(not(feature = "adguard-hosts"), not(feature = "tg-bot"))` in `cli_routes.rs`. This avoids both unresolved imports and unused imports in reduced-feature builds.
- The current exact-head runs supersede the cancelled intermediate runs; keep both PRs Draft until Rust/Full/Light/cross-target checks complete.

## 2026-12-04 18:12 UTC — snapshot stack integrity and qualification checkpoint

| PR | Exact head | Run | State |
|---|---|---|---|
| #82 | `08bd4145664e8329786c709434af3ec4a9731b42` | `47390790507` | 4/4 SUCCESS, including ARM64 package build |
| #90 | `2232c180298492a1f652a7be4ea8a0c12a485354` | `47394676099` | ShellCheck PASS; frontend running; Rust pending |
| #91 | `cafabf175b8149fa95de490e403d4f4988c127a7` | `47392537075` | Formatting, Clippy, unit tests, service-probe prerequisites, musl and MIPS PASS; ARMv6/ARMv7 package build running |
| #96 | `9ff35dba93e486e789d1c0038784a4765a1f210e` | `47392200837` | Formatting, Clippy, unit tests, service-probe prerequisites, musl and MIPS PASS; ARMv6/ARMv7 package build running |
| #99 | `993c27aa63658eb9156e0435c61aa217f0c3f7b2` | `47394760432` | New run queued; no current-head qualification yet |

### Integrity and architecture decisions

- #90's src/ubus_bridge.rs was truncated by an earlier file-replacement operation at the end of a conntrack test. The complete file was restored; the current blob contains 23,570 lines. The current #90 head also carries the rustfmt correction for version_ok. Treat the new exact-head run as the only qualification evidence.
- PR #101 is closed and superseded. Do not reopen or duplicate its settings constructor: the inert projection base is already shared in the active performance branches.
- #90, #91 and #96 remain siblings against an older base; #99 is based on an older #91 head. Current ahead/behind comparisons: #82→#90 58/7; #82→#91 26/6; #82→#96 38/11; #91→#99 20/26; #90→#91 58/27; #90→#96 62/38. Parent-first reconciliation and combined-head CI remain mandatory.
- REST run_route_trace and AI Doctor explain_route still clone the full store. The existing route projection is only used by the MCP route path and is not yet a safe replacement: engine reconciliation also reads settings.proxy_mode and outbound-source metadata. Extend only the proven required fields and add engine-output parity tests before reusing it.
- Do not remove candidate clones from checked mutation/transaction paths based on a syntactic clone count. No additional file deletion is justified by the current audit.

### Next sequence

1. Finish exact-head CI for #90/#91/#96/#99.
2. Reconcile the snapshot branches parent-first; run combined CI before promotion.
3. Revisit the REST/AI Doctor route-trace snapshot only after proving which outbound-source fields are required by reconcile_route_trace_with_engine_check.
4. Consider a small typed Serde projection for custom-source tag extraction only after current telemetry branches stabilize; do not introduce a raw JSON scanner or new dependency.
5. Keep same-device p50/p95, CPU, peak RSS and lock-duration measurements as the performance acceptance gate.

No merge, release, package promotion, install, router/Core/service change or deployment was performed.
