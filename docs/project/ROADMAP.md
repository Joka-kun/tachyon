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
- **#82** — cleanup plus the shared inert projection base. PR HEAD last fetched `06bcead0309cff5605cad537a040b2afa46423f8`; the live branch comparison is now 10 ahead / 0 behind #80. Run `47389569899` is in progress. `RouterStoreData::empty_base()` calls private `GlobalSettings::build_default(false, false)` through `base_with_settings()`: no credentials, platform paths or LAN probe, and no double settings initialization. Tests cover these guarantees.
- **#84** — DNS self-test dedup. HEAD `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80`; 7 ahead / 7 behind current #82. Run `47380146614` passed 4/4 on this old head only; rebase and rerun.
- **#101** — credential-free empty settings proposal. HEAD `d71a5275a5cc429fab60e9fbd324732a2df6abeb`; 6 ahead / 7 behind current #82; run `47389213420` is in progress. Superseded by #82's private `GlobalSettings::build_default(false, false)` path; do not merge a second constructor.
- **#93** — UBUS CLI extraction. HEAD `a7a9b47b6de8a3b859ba83ed3f2f4c5dc83921e9`; 37 ahead / 3 behind current #84. Run `47389296884` is in progress. All four extracted modules now use explicit imports; earlier Clippy/import and rustfmt failures were addressed. Rebase after #84 is synchronized.

### 2. MASQUE / URI / HTTP stack

- **#48** — MASQUE parser parent, HEAD `c0cdf9043e2e9a23fead40bf3171898608cdf684`. No workflow run was found for this exact head in the checked push/PR event queries; qualify this head before using it as the parser parent.
- **#87** — WDTT/CSQTT parser, HEAD `78aad7cced35eed4a287b866cde4dc190d229ad4`; 32 ahead / 0 behind current #48. Rebased and mergeable, but no exact-head run is visible.
- **#89** — country-detection allocation reduction, HEAD `642e206b746e32834ab3239e346b2038c5b45d7a`; 17 ahead / 0 behind current #48. Rebased and mergeable, but no exact-head run is visible.
- **#92** — incremental HTTP header scan, HEAD `27c67d53dfac9fe21003acc64e3298cebb12a1b9`; 10 ahead / 0 behind current #48. Rebased and mergeable, but no exact-head run is visible.
- **#95** — URI dispatcher, HEAD `4ced63b0b4260cf7ad05aad452e4a9076df88c9f`; 15 ahead / 4 behind current #87 HEAD `78aad7c`. Reconcile with #87 before qualification. Keep the public `parse_proxy_uri` API/re-export stable and preserve protocol golden tests.
- **#94** duplicates the geo boundary already covered by #39/#89; do not promote separately.

### 3. Performance and snapshot stack

The current common base is moving. Compare commit DAGs, not just PR metadata or GitHub's `mergeable` flag.

- **#90** — JSON copies, MCP borrowed params, route/CLI snapshots. HEAD `18653599366bac0e5fc6547d91d778f034158f8d`; 47 ahead / 5 behind current #82. Run `47389313509` is in progress. Older exact heads passed, but do not qualify this branch.
- **#91** — AdGuard / Smart Detect snapshots. HEAD `f472ecc85c74dfbb946b56d52eb2176fe5625a86`; 17 ahead / 4 behind current #82. Run `47389328815` is in progress. Earlier head `d38745b` passed 4/4; current head is not yet qualified.
- **#96** — Telegram observer / AI Doctor snapshots. HEAD `c5d85c860e8dfc572ebbd1097f43bbe4619f6a74`; 32 ahead / 9 behind current #82. Run `47389394877` is in progress. The snapshot clears generated credentials and copies only observer inputs; after rebase onto #82, remove redundant field clears if tests prove the inert base is sufficient.
- **#97** — Doctor / Leak Check / FakeIP snapshots. HEAD `07b74ef513754ee4824a725fce030d920f60a825`; 19 ahead / 23 behind current #90. Run `47389356236` is in progress. Previous head failed rustfmt; rebase this highly diverged child before further review.
- **#98** — UBUS leak-check snapshot. HEAD `8a6f5d5a2adbd03213848248f37d89068a358bea`; 16 ahead / 22 behind current #90. Run `47389369492` is in progress. It borrows the first DNS address; recheck resolver lock duration after rebase.
- **#99** — Pure-Rust Core telemetry snapshot. HEAD `7eabb0d1c4f6ca9a645872c25d1380ffa28a1cf2`; 13 ahead / 17 behind current #91. Run `47389384756` is in progress. Compact balancer counts and parity tests are present; custom-JSON conversion remains a measurement target.
- **#100** — API bootstrap snapshot. HEAD `ed32099e94f5ccc510f579c9741e24cace7b95c4`; 2 ahead / 23 behind current #90. Run `47387932191` is in progress. Review full-store JSON serialization under the read guard and sequential store/live sampling.
- **#101** is superseded by #82's `RouterStoreData::empty_base()` implementation; do not add another empty-settings API.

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