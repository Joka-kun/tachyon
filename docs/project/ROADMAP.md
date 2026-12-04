# ROADMAP — Tachyon Fork

Last updated: 2026-12-04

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
- #82's production build must not carry unused projection constructors. `RouterStoreData::empty_base` is test-only in #82; the production projection constructor belongs with its first runtime consumer in #90. This keeps the cleanup parent Clippy-clean without hiding dead code.
- #84 is based on an older #82 head; current #82 to #84 is diverged 7/6. Rebase #84 onto the current #82 only after #82's queued CI passes.
- #93 extracts UBUS CLI handlers into four modules with explicit imports. It overlaps #90 in `src/ubus_bridge.rs`; rebase and resolve the combined module boundary after #84 and #90 stabilize.

### 3. Store/telemetry performance stack

- #90, #91 and #96 are siblings based on an older #82 head. Current #82 comparisons: #90 47/4, #91 17/3, #96 32/8 ahead/behind. Rebase them onto current #82 in a controlled sequence and run combined CI.
- #90 defers store/telemetry snapshots until a selected CLI branch needs them, uses narrow snapshots for status-only commands, and uses an inert store base for read-only projections. Preserve `Default` semantics: normal store creation must still generate credentials and platform paths.
- #91 narrows AdGuard/Smart Detect projections.
- #96 narrows Telegram observer and AI Doctor snapshots. It must not copy admin hashes/salts, session secrets, API tokens, Telegram bot tokens, admin IDs or webhook secrets. Its tests seed sentinel credentials and assert the projection excludes them.
- #97 and #98 are children of older #90 heads; current #90 comparisons are diverged 19/23 and 16/22. #100 is also based on an older #90 head (2/23). Rebase these only after #90 is stable.
- #99 is based on an older #91 head; current #91 to #99 is diverged 13/17. Rebase after #91 is stable.
- #99's balancer projection should retain only the fields needed for telemetry and member counts; do not clone nested balancer configuration wholesale.

### 4. Integration order

1. Finish #82 exact-head CI; rebase and qualify #84.
2. Rebase #90, #91 and #96 onto current #82. Resolve the shared `empty_base`/default-settings boundary once; preserve credential-generating `Default`.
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


## 2026-12-04 17:45 UTC — projection-base hardening and branch refresh

### Shared projection constructor

- The common `src/store.rs` implementation is now synchronized across snapshot branches #90, #91, #96, #97, #98 and #99 (blob `3b248ac0a56a926c72c060febc6c73f507b774cf`).
- `GlobalSettings::projection_base()` calls `build_default(false, false)`: no password hashing, random auth/API token generation, platform-path probing or LAN-interface discovery.
- `GlobalSettings::default()` calls `build_default(true, true)`; `RouterStoreData::default()` and `factory_defaults()` use that full constructor. `RouterStoreData::empty_base()` uses `base_with_settings(projection_base())`, avoiding duplicate settings construction.
- Tests assert that projection stores contain no generated credentials, no platform paths and no source-interface defaults, while `GlobalSettings::default()` still creates the administrator, secrets, paths and interface defaults.
- Snapshot call sites now use the shared base: #90 route explain; #91 Smart Detect; #96 Telegram/AI Doctor; #97 Doctor/Leak/FakeIP; #98 UBUS Leak Check; #99 Pure-Rust telemetry.
- This removes repeated PBKDF2/password hashing, random-token generation and platform discovery from read-only snapshots. It is a structural/CPU-work reduction; no numerical speedup is claimed until same-device benchmarks are run.

### Latest exact-head CI

| PR | Current head | Exact-head run | State |
|---|---|---|---|
| #90 | `8ef92bf36d326710a1a5f83431d185dd890c2e13` | `47390061834` | ShellCheck PASS; Frontend/Locale in progress; Rust pending |
| #91 | `983cc10dca48791a4dc67a79ac8928ee974fc569` | `47390174369` | ShellCheck PASS; Frontend/Locale in progress; Rust pending |
| #93 | `6dfc66fd3ede9e2386a1259b1516956622dcfc48` | `47389937763` | ShellCheck PASS; Frontend/Locale in progress; Rust pending |
| #96 | `2b1b5e4a503c247c5d8cf01ba9ee11a65ca87ff4` | `47390090561` | ShellCheck PASS; Frontend/Locale in progress; Rust pending |
| #97 | `2e0bf6766272fc1c3867da5644851eb06070b87c` | `47390104463` | ShellCheck PASS; Frontend/Locale in progress; Rust pending |
| #98 | `b0f70d68b227243eb506e027779c4d2ef7a6bf1c` | `47390121578` | ShellCheck PASS; Frontend/Locale in progress; Rust pending |
| #99 | `cc4194e0908666c41478ab0c72617fadfce6f7d9` | `47390134536` | ShellCheck PASS; Frontend/Locale in progress; Rust pending |
| #100 | `ed32099e94f5ccc510f579c9741e24cace7b95c4` | `47387932191` | Frontend, ShellCheck and Rust PASS; ARM64 package build in progress |

- #91's preceding run failed formatting only because `smart_detect.rs` lacked a final newline; corrected in the current head.
- #93's preceding Clippy run failed on one unused `requires_full_json` import; removed from `cli_routes.rs`. Feature-specific helpers are gated by `fuzzer`, `server-inbounds` and `tg-bot`; parent helpers used by child modules have the narrow `pub(super)` visibility.
- #96's preceding formatting failure was limited to final-newline formatting in `store.rs` and `tg_bot.rs`; corrected in the current head.

### Branch graph and repository hygiene

- Inventory: **54 open PRs / 155 branches**. Freeze new branch creation; do not delete branches without explicit approval.
- Current DAG comparisons remain divergent despite some GitHub `mergeable=true` flags: #90 vs current #82 = 50 ahead / 6 behind; #91 = 21/5; #96 = 33/10; #97 vs #90 = 20/26; #98 vs #90 = 17/25; #99 vs #91 = 14/21; #93 vs #84 = 38/3.
- Parser stack: #87/#89/#92 are now 32/17/10 commits ahead of current #48 with 0 behind. #95 remains diverged 15/4 from current #87.
- Do not infer branch integration from a green component CI or GitHub's mergeable flag. Reconcile parent/child histories and rerun combined-head CI before promotion.
- #100 continues credential redaction for YACD/GitHub bootstrap paths; its ARM64 package job is still running.
- No merge, release, package promotion, install, router/Core/service change or additional deletion was performed. No further orphan file is proven safe to remove.


## 2026-12-04 17:50 UTC — Light-build compatibility and latest CI

### Projection-base API simplification

- Replaced the two independent `build_default(generate_runtime_secrets, detect_platform_paths)` flags with one private `build_with_runtime_defaults(runtime_defaults)` switch. The only supported modes are projection-only (`false`) and real runtime defaults (`true`); there is no invalid mixed state.
- `projection_base()` and `RouterStoreData::empty_base()` now carry narrow `#[allow(dead_code)]` annotations because their callers are edition/feature-gated and intentionally absent from Light builds. This addresses #98's Clippy `dead_code` failure without weakening linting globally.
- The common `src/store.rs` blob is now `f05288a4aaaf60c31eeefa027b85e5a2231732b0` across #90/#91/#96/#97/#98/#99.
- #93's final rustfmt issue was only a missing trailing newline in `cli_routes.rs`; corrected. Its latest run has ShellCheck/Frontend PASS and Rust checks running.

### Latest exact-head CI

| PR | Current head | Run | State |
|---|---|---|---|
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
- Current comparisons (ahead/behind): #90 vs #82 = 53/7; #91 vs #82 = 24/6; #96 vs #82 = 37/11; #97 vs #90 = 22/29; #98 vs #90 = 19/28; #99 vs #91 = 17/24; #93 vs #84 = 39/3.
- Parser stack remains #87/#89/#92 = 32/17/10 ahead and 0 behind current #48; #95 remains diverged 15/4 from current #87.
- PR mergeability can change as parent branches advance. Continue using commit-DAG comparisons and combined-head CI; do not merge based only on GitHub's mergeable flag.
- No new branch created, no merge/release/promotion/install, no router/Core/service change, and no new deletion.
