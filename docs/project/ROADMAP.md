# ROADMAP — Tachyon Fork

Last updated: 2026-12-04 17:40 UTC

## Operating rules and source of truth

- Fork: [Joka-kun/tachyon](https://github.com/Joka-kun/tachyon); upstream: [Dushnilin/tachyon](https://github.com/Dushnilin/tachyon).
- Clean upstream 2.0 mirror: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Integration base: `integration/product-upstream-20261204`, `3820165767c77011d4fcd39957b8ed8322f09f80` — 90 commits ahead / 0 behind upstream; 12 changed paths, no Rust source changes in the original fork delta.
- `main` is the historical ucode line; `product` is separately diverged. Neither is the Rust 2.0 integration base.
- PR #42 and this documentation branch remain the only engineering-documentation source of truth. Keep the Roadmap current; keep Engineering Notes append-only.
- Current inventory: **54 open PRs / 155 branches**. Freeze new branch creation until the current stacks are reconciled.
- No merge, release, install, router write, Core change, service interruption or deployment without separate authorization.

## P0 — stabilize the branch graph and exact-head CI

### 1. Cleanup and the common snapshot base

- **#80** — obsolete LMO cleanup. HEAD `0779925a6abcdf5900e64699ad1b2927b3097468`; run `47375805717` passed 4/4, including ARM64 package qualification.
- **#82** — cleanup plus the shared inert projection base. Current HEAD `a9abe5e510200944340c00d003abc335465c8149`; 7 ahead / 0 behind #80. Run `47388504695` is in progress. The branch now has private `GlobalSettings::projection_base()`, `RouterStoreData::base_with_settings()` and `RouterStoreData::empty_base()`: no password/token generation, no platform-path lookup, no LAN-interface probe, and no duplicate settings initialization. Tests cover these guarantees. An earlier run failed rustfmt only; the current head has the formatting correction.
- **#84** — DNS self-test dedup. HEAD `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80`; its run `47380146614` passed 4/4 on that head, but the branch is now 7 ahead / 4 behind current #82 HEAD `a9abe5e`. Rebase onto #82 and rerun before promotion.
- **#101** — credential-free empty settings proposal. HEAD `1b45a487602b1d4c4aed7a4039f886cc3220f7b8`; 4 ahead / 4 behind current #82; run `47388602358` cancelled. Its purpose is already implemented more narrowly and efficiently in #82's private `projection_base()`. It also exposes a duplicate public constructor. Treat #101 as superseded; do not merge it.
- **#93** — UBUS CLI extraction. HEAD `b9732b3fd8d0d67956bda3bf17da706144538fb9`; 30 ahead / 3 behind current #84. Run `47388530340` is in progress. All four extracted modules now use explicit imports; the earlier missing-import and rustfmt issues were corrected. Rebase only after #84 is synchronized with #82, then run combined CI.

### 2. MASQUE / URI / HTTP stack

- **#48** — MASQUE parser parent, HEAD `c0cdf9043e2e9a23fead40bf3171898608cdf684`. No workflow run was found for this exact head in the checked push/PR event queries; qualify this head before using it as the parser parent.
- **#87** — WDTT/CSQTT parser, HEAD `78aad7cced35eed4a287b866cde4dc190d229ad4`; 32 ahead / 0 behind current #48. Rebased and mergeable, but no exact-head run is visible.
- **#89** — country-detection allocation reduction, HEAD `642e206b746e32834ab3239e346b2038c5b45d7a`; 17 ahead / 0 behind current #48. Rebased and mergeable, but no exact-head run is visible.
- **#92** — incremental HTTP header scan, HEAD `27c67d53dfac9fe21003acc64e3298cebb12a1b9`; 10 ahead / 0 behind current #48. Rebased and mergeable, but no exact-head run is visible.
- **#95** — URI dispatcher, HEAD `4ced63b0b4260cf7ad05aad452e4a9076df88c9f`; 15 ahead / 4 behind current #87 HEAD `78aad7c`. Reconcile with #87 before qualification. Keep the public `parse_proxy_uri` API/re-export stable and preserve protocol golden tests.
- **#94** duplicates the geo boundary already covered by #39/#89; do not promote separately.

### 3. Performance and snapshot stack

The current common base is moving. Compare commit DAGs, not just PR metadata or GitHub's `mergeable` flag.

- **#90** — JSON copies, MCP borrowed params, route/CLI snapshots. HEAD `cd7a817a45c5f2cfa37863be69f195b7219b8474`; 42 ahead / 2 behind current #82. Run `47388689280` is in progress. Previous head `96d2a1b` passed 4/4, but does not qualify the current head. Current work gates expensive snapshots by CLI command class.
- **#91** — AdGuard / Smart Detect snapshots. HEAD `bbea55e3c3f4e3c5cbe4a418c6ec4802352b3f3a`; 13 ahead / 1 behind current #82. Run `47388685414` was cancelled. Previous head `d38745b` passed 4/4 including ARM64, but does not qualify this head.
- **#96** — Telegram observer / AI Doctor snapshots. HEAD `94ff86a29607841047f9e948baf2807e1c6857de`; 28 ahead / 6 behind current #82. Run `47388640329` was cancelled. The snapshot now clears generated credential material and copies only observer inputs. After rebasing onto #82, remove redundant per-field clears if the new inert base makes them unnecessary.
- **#97** — Doctor / Leak Check / FakeIP snapshots. HEAD `9a009847cee28ca0df7964350963b47cfbacc28e`; 16 ahead / 18 behind current #90. Run `47388393386` failed at rustfmt; ShellCheck and Frontend passed. Do not add more local parent-format work; reconcile the branch with #90 first.
- **#98** — UBUS leak-check snapshot. HEAD `a790daa3a7d937fdf0b9407293969824c28cbc8e`; 13 ahead / 17 behind current #90. Run `47388491973` is in progress. It uses a typed settings projection and borrows the first DNS address; review resolver lock duration after rebase.
- **#99** — Pure-Rust Core telemetry snapshot. HEAD `d5a5c22fbeb84a3b19411d25238dc311759a241f`; 9 ahead / 13 behind current #91. Run `47388509144` was cancelled. It replaces nested balancer-vector clones with compact member counts and has failover-output parity tests. The custom-JSON Value/serialize/parse round trip remains a measurement target.
- **#100** — API bootstrap snapshot. HEAD `ed32099e94f5ccc510f579c9741e24cace7b95c4`; 2 ahead / 18 behind current #90. Run `47387932191` is in progress. It adds redaction for YACD/GitHub credentials. Review the cost of serializing the full store to a JSON Value while holding the read guard, and the fact that store/live snapshots are sampled sequentially rather than atomically.
- **#101** is superseded by #82; do not create another empty-settings implementation.

### 4. Required integration order

1. Qualify current #82 and treat its `projection_base()` as the only shared empty-projection implementation.
2. Reconcile #84 with #82; then rebase and qualify #93.
3. Qualify #48; then exact-head CI for #87/#89/#92. Rebase #95 after #87.
4. Reconcile #90/#91/#96 onto current #82. Do not promote siblings using old-base CI.
5. Rebase #97/#98/#100 onto the current #90 line; rebase #99 onto current #91. Review overlapping files before combined CI.
6. Only after each parent chain is stable, run Full/Light Rust tests, Clippy, cross-target builds, package gates and artifact checks on the combined head.

## P1 — architecture and performance

- **Snapshots:** use typed/minimal projections. `RouterStoreData::default()` and `GlobalSettings::default()` are not projection constructors: they may generate credentials, resolve platform paths or probe interfaces. Use the #82 inert projection base.
- **Telegram observer:** preserve event ordering/deduplication and notification output. Avoid holding store locks across Core calls or notifications.
- **UBUS leak check:** `resolve_clash_group_for_target` is synchronous and may scan/build outbound data; measure read-lock duration.
- **API bootstrap (#100):** compare lock hold time, allocation count and response parity against the previous clone-then-redact path. Decide whether cross-store/live atomicity is part of the API contract.
- **Pure-Rust telemetry (#99):** preserve failover/balancer output parity. Measure the custom JSON conversion and lock hold time before further micro-optimization.
- **UBUS CLI (#93):** explicit imports and module boundaries improve cohesion, not necessarily runtime speed. Preserve command-output parity and Full/Light builds.
- **URI dispatcher (#95):** keep explicit imports and stable re-export. Split protocol decoders only in small PRs with golden tests.
- **Benchmark discipline:** no numeric speedup claims without same-device, same-Core, same-config, same-workload before/after measurements; report p50/p95 latency, CPU, peak RSS and lock duration.
- **Build-versus-adopt:** evaluate OpenWrt `ipkg-build` / `apk mkpkg` only for equivalent packaging; `rmcp` 3.12.1 only after feature/adapter/conformance/cross-target/RAM tests; `uhttpd-mod-ubus` only as an OpenWrt adapter; Hyper/Axum and `regex-lite` only after compatibility and resource benchmarks.

## P2 — repository cleanup

- Confirmed deletions: #80 obsolete generated LMO; #82 unused README divider SVG and stale SFTP `.env.example`.
- No additional safe orphan files are currently proven. Preserve PO/POT mirrors, screenshots, Full/Light assets, tests, fixtures, Cargo.lock, manifests, package hooks and platform files.
- Every deletion requires reference, generator, test, build-input, install/uninstall and runtime-consumer checks.

## Completion gates

- Full/Light Rust tests, rustfmt, Clippy, pure-Rust audit, musl/cross-target checks.
- Frontend tests/build, locale sync, ShellCheck, package-builder and service-hook tests.
- Exact-head ARMv6/ARMv7 and ARM64 qualification; independent APK/IPK payload SHA-256, modes and metadata verification.
- Regression parity for REST/UBUS/MCP, generated Core JSON, URI parsing, checked transactions, backup/rollback and recovery.
- Read-only router provenance/RAM/flash checks before any deployment decision.
- No deployment or performance claim without independent evidence.


## 2026-12-04 17:40 UTC — latest branch heads and CI

- #90 current head `9f30bdc4321d77e0999391e4aab5505c886ddaae`; run `47389074838` active (ShellCheck PASS, Frontend/Locale running). Current branch still derives from old #82 and GitHub reports it unmergeable; reconcile after the parent stack stabilizes.
- #93 current head `09a55145d4c21989adb1f25c6cf9d846611c3b06`; run `47389188695` queued (ShellCheck PASS, Frontend installing). Feature-specific imports are now gated; keep explicit imports and verify reduced-feature matrix.
- #96 current head `cf32847246af9cb07ed93a2b76d36d9164a14b33`; run `47389105634` active (ShellCheck PASS, Frontend running). It still targets old #82 and is unmergeable.
- #97 current head `c3edc56f6c4c29c059aac21d584bb38028016621`; run `47388997095` active (ShellCheck PASS, Frontend running). Includes the three `GlobalSettings::empty_base()` diagnostic snapshot fixes and credential/default-interface assertions.
- #98 current head `bf3b141ff5e61347b56f7d5ace64a26248e699cb`; run `47389010190` active (ShellCheck PASS, Frontend running). Its base is old #90; current PR is now mergeable but still requires base reconciliation.
- #99 current head `73d96ff4a8468b1a24e5aca93e270a2b4dfb5408`; the latest commit only removes a trailing blank line in `src/ubus_bridge.rs`. The code-bearing predecessor `f2bba959` had run `47388919514`, cancelled after this formatting-only push. No exact-head CI is visible for `73d96ff`; rerun before promotion. PR currently reports unmergeable.
- #100 current head `ed32099e94f5ccc510f579c9741e24cace7b95c4`; run `47387932191` active at real ARMv6/ARMv7 package build after Frontend/ShellCheck PASS. Adds YACD/GitHub credential redaction; previous code-only bootstrap snapshot head passed 4/4.
- #91 remains 4/4 green including qualified ARM64 package. #100's predecessor also passed 4/4; these results do not qualify newer heads or combined stacks.
- Keep the current integration order and safety boundary. No merge, package promotion, install, router change or service interruption. No further safe deletion is proven.