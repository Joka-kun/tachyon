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
