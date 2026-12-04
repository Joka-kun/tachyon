# Tachyon Fork — project status

Last updated: 2026-12-04

## Repository and upstream

- Fork: [Joka-kun/tachyon](https://github.com/Joka-kun/tachyon); upstream: [Dushnilin/tachyon](https://github.com/Dushnilin/tachyon).
- Upstream mirror `2.0`: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Integration base `integration/product-upstream-20261204`: `3820165767c77011d4fcd39957b8ed8322f09f80`; 90 ahead / 0 behind, 12 changed paths, none in Rust source.
- Fork-specific delta is currently concentrated in CI, frontend, packaging and generated assets. Large Rust modules measured on this baseline are upstream-shared code, not fork-owned changes.
- Default `main` is legacy ucode; do not use it as the Rust 2.0 base. The separate `product` branch is diverged.

## Live router snapshot — read-only

- Architecture: ARM64/aarch64.
- Reported Tachyon version: `2.0.0-rc.5`; Core is running.
- RAM: 494,912 KiB total; 254,528 KiB available.
- Core RSS: 38,043,648 bytes.
- Overlay: 84% used; 30,132 KiB available.
- Exact installed source commit/package hash is not yet tied to a repository artifact.
- Router audit returned `SERVICE_RUNNING_HOLD`; general router health probe failed. No service was stopped and no router files/configuration were changed.

## Architecture facts

- One Rust control-plane daemon and a separate external `tachyon-core` data-plane process.
- OpenWrt `procd` service integration is already present; Entware has its own init/firmware hooks.
- OpenWrt nftables and Entware iptables/ipset are separate platform adapters.
- `Cargo.toml`: 9 direct Rust dependencies; `Cargo.lock`: 56 packages.
- Frontend `package.json`: no runtime dependencies.
- Qualification source tree: 634 blobs / 29,675,522 bytes. Two exact duplicate blob groups are PO/POT locale mirrors consumed from different packaging paths.
- Rust source under `src/`: 31 files, 6,779,698 bytes. Top five source files account for 59.2%; these are cohesion-review signals, not proof of runtime cost or fork divergence.

## State ownership and transaction integrity

Source scan of the integration baseline `qualification/product-upstream-20261204` (`3820165767c77011d4fcd39957b8ed8322f09f80`):

- `api.rs`: 31 direct call sites discard `core.apply_or_reload()` results.
- `ubus_bridge.rs`: 13 call sites discard `sync_uci_to_rust_store_inner()` results.
- `persist_json_sections()` returns no result and discards JSON/UCI file-write errors (25 textual occurrences including the definition).
- The baseline transaction API accepts whole candidate snapshots without an expected revision. #57 adds a stale-candidate regression; #60 adds `ExpectedStore` compare-and-swap; #66 adopts it for 27 partial REST mutation paths; #73 captures source state before async parsing; #79 adds compatibility persistence receipts. These are separate stacked/open changes, not yet integrated into the baseline.
- `RouterStoreData`/`tachyon.json` and the UCI/LuCI staging mirror need explicit ownership and reconciliation semantics. Runtime apply/verification is separate from persistence commit; responses need to distinguish persisted, applied, verified, rolled back and recovery-required states.
- Do not create a competing transaction/store refactor. Reconcile #57 → #60 → #66 → #73 and #79 first; then add endpoint-level failure-injection and restart-recovery tests. Static counts are investigation signals; classify each best-effort call before changing it.

## Current PR and CI state

| Work | Current evidence |
|---|---|
| #78 build consolidation | Run 47363207451 — 4/4 PASS |
| #80 legacy LMO cleanup | Head `0779925a6abcdf5900e64699ad1b2927b3097468`; run 47375805717: Frontend/ShellCheck, rustfmt, Clippy, tests, service-probe, Pure-Rust, MIPS32, musl and ARMv6/ARMv7 package checks PASS; separate ARM64 package gate queued |
| #82 cleanup stacked on #80 | Run 47365236027 — 4/4 PASS |
| #84 DNS self-test dedup, now stacked on #82 | Head `4bd6a88800eab6c7be5c60465a629decd08e1d06`; run 47373433526: all CI jobs SUCCESS. ARM64 artifact `15860744410` independently verified: source/tested-source and extracted APK/IPK binary hashes match; no install/deployment |
| #87 WDTT/CSQTT extraction | Code head `f7126d4e477d8b9b3a4144d2d621ebf139cbdede`; run 47377349206: Frontend/ShellCheck, rustfmt, Clippy, tests, service-probe, Pure-Rust, MIPS32 and musl PASS; ARMv6/ARMv7 package step in progress. Branch is 2 commits behind current #48 base; reconcile before promotion |
| #88 manual rollback receipts | Current branch HEAD `fce2edc980143bdf55f162ff369102a199765217` is a generated PO/POT-only child of code SHA `9ae96bed612967ab2b8d973cbd5020ed6330043a`, which adds CI formatting/Prettier checks and frontend comment formatting. Run 47376817167 attempt 2 active on code SHA: Frontend/ShellCheck PASS; Rust unit tests running. Older rollback artifact `15859443278` qualifies only the earlier code SHA `2ce53732463564c163570483ec02c67694a2f383`; not installed or deployed |
| #89 geo allocation reduction | Code SHA `ca21a24c09196ede72d53d7764a8164112cf3372`; current HEAD `08b966b03d1ca13d2c2b8bd17ba826ded7b11953` is generated locale-only. Run 47376023912: Frontend/ShellCheck, rustfmt, Clippy, tests, service-probe, Pure-Rust, MIPS32 and musl PASS; ARMv6/ARMv7 package build in progress. Branch is 2 commits behind current #48 base; no qualification or runtime benchmark yet |
| #90 JSON/MCP/route snapshot performance | Exact HEAD `e8c5d9dc71e53e2c202072c988030522acf5d7f8`; run 47378280559 active. ShellCheck/Packager and Frontend PASS; Rust toolchain setup in progress. Earlier rustfmt and Clippy test-fixture issues were corrected; condition and parental route-snapshot parity tests are included. Current exact-head result pending |
| #91 AdGuard/Smart Detect snapshot narrowing | Exact HEAD `d8b39d2630b904fd040c40009e5ac28857b07588`; run 47375390184: Frontend/ShellCheck, formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit, MIPS atomics, musl and ARMv6/ARMv7 package checks SUCCESS; separate ARM64 package gate is in progress |
| #92 incremental HTTP header scan | Code SHA `bfa5038b6ea8a29cf37fe69e84d954e99a8f59f7`; current HEAD `dbb48c7f25dc290c02b697f5f6ba6328df010a99` is generated locale-only. Run 47376015091 active: Frontend/ShellCheck and Rust tests/static checks PASS; ARMv6/ARMv7 package build in progress. Previous run 47373755811 was cancelled at package gate. Not fully qualified |
| #93 UBUS CLI module extraction | Head `9283f9a19860dbc0642f0d511814c88f07eb48b2`; run 47378354695 active. ShellCheck PASS; Frontend running; Rust pending. Moves ~3.6k CLI lines into four private submodules; structural only, no runtime performance claim |
| #94 geo helper extraction duplicate | Head `57e0c0a52968476b40d9986d0d59144378c87a49`; run 47378623008 active. `src/geo.rs` blob SHA matches #39 exactly (`e1bc52e2c5f1673adc409b293d024a326f6c7cad`); #89 already builds on #48 → #39 and contains the optimized version. Duplicate; do not merge separately. |
| #74 service-probe boundary | Draft; no exact-head workflow run observed |

Generated PO/POT timestamp-only commits can make the branch HEAD differ from the code-bearing SHA. Always record both and inspect the exact workflow run. None of these PRs is merged or deployed.

## Integration structure

- Intended stack is #78 → #80 → #82 → #84. #80 advanced by one `.gitignore`-only commit after #82 was based: compare of current #80 and #82 refs is diverged (2 commits on #82, 1 on #80; merge base `be12d3d35f85fd338c4290ebe863b7aaf97e49df`). #82's diff remains only the two reviewed deletions; reconcile the branch before promotion. #84's diff relative to #82 remains only `src/main.rs`.
- #39 → #48 → #87 is the parser/geo architecture stack; #89 is a separate child of #48. Current #48 base drift is recorded in ROADMAP; #87/#89 require reconciliation before promotion.
- #88 is stacked on the updater ownership/backup sequence ending at #75.
- #90 and #91 are sibling performance PRs based on #82; #92 is based on #48 and changes a separate part of `api.rs`; #93 is based on #84 and splits CLI handlers out of `ubus_bridge.rs`. Reconcile the branch DAG and run combined-head CI before merge; do not infer combined qualification from individual PR runs.
- #94 is a duplicate of the geo extraction already present in #39; retain the #89 optimized implementation and avoid a second geo module branch. Latest repository listing: 47 open PRs / 148 branches; freeze new branch creation until consolidation.
- 46 open PRs and 146 branches were observed at the latest repository listing. Keep the existing branch DAG; do not create parallel promotion lines.
- PR #42 is the open, unmerged documentation source-of-truth PR on `docs/project-source-of-truth-20261204`.

## Constraints

- Preserve essential features and the separate Tachyon Core binary.
- No Core source changes, router deployment, service interruption, merge or release without explicit authorization.
- No bulk file deletion; generated assets and package inputs must be checked before removal.
- No performance claim without a reproducible same-device benchmark.

## Performance work — 2026-12-04

| PR | Scope | Exact-head CI |
|---|---|---|
| #90 | Borrow MCP JSON params; route-only state snapshot; in-place JSON redaction in MCP/diagnostics/REST/UBUS; shorten read-lock lifetime | Head `e8c5d9dc71e53e2c202072c988030522acf5d7f8`; run `47378280559` active. ShellCheck/Packager PASS; Frontend running; Rust queued |
| #91 | Narrow AdGuard/DNS telemetry and Smart Detect worker/status snapshots | Head `d8b39d2630b904fd040c40009e5ac28857b07588`; run `47375390184` active. Frontend/ShellCheck, Rust formatting, Clippy, Full/Light tests, service-probe, Pure-Rust, MIPS atomics, musl targets and ARMv6/ARMv7 packages PASS; qualified ARM64 package build in progress |
| #92 | Incremental HTTP header scan; initial buffer 16 KiB → 8 KiB | Code SHA `bfa5038b6ea8a29cf37fe69e84d954e99a8f59f7`; run `47376015091` active. ShellCheck/Frontend PASS; ARMv6/ARMv7 package build in progress |

Both PRs are Draft and stacked as siblings on cleanup #82. Structural copy/lock reductions are reviewed; numeric performance gains remain unmeasured. #90 requires route-result parity coverage and final Full/Light/ARM64 gates. Neither PR is merged, released or deployed.

## Baseline and local workspace

- Upstream commit `0d3109340aad4ccbbce6602b6c9bac3f1a555e13` and fork #82 head `6fc20c3019956927bb369460edb88ce31cc999f1`: identical 31-file `src/` tree; Cargo.toml and Cargo.lock blobs also identical. `build.sh` and `tools/build_openwrt_pkg.py` differ, so package byte sizes from separate workflows are not comparable performance evidence.
- Fork #82 artifact 15857969216 was independently inspected: APK and IPK each contain the same 5,140,216-byte `usr/bin/tachyon`, SHA256 `f54e2bd1ed766e18a2cbdeda284ff5631d6c74d5b557f558d9f9da80b22fb666`, matching build-info. No runtime A/B test was run.
- Home Lab VPN working copy: branch `main`, HEAD `0f4e53e3d55ff95dcfc3c67b5c7f485ef00c244a`; tracked edits in `openwrt/ROADMAP.md` and `openwrt/STATUS.md`, 27 untracked entries, index `HOLD_INVALID_INDEX_RECEIPT`. Preserve all of them; no git clean, bulk deletion, index repair or source write until ownership and manifest are reconciled.
