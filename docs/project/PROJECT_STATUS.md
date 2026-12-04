# Tachyon Fork — project status

Last verified: 2026-12-04

## Repository and upstream

- Fork: [Joka-kun/tachyon](https://github.com/Joka-kun/tachyon); upstream: [Dushnilin/tachyon](https://github.com/Dushnilin/tachyon).
- Upstream mirror 2.0: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Rust integration base: `integration/product-upstream-20261204`, `3820165767c77011d4fcd39957b8ed8322f09f80`; 90 ahead / 0 behind upstream; 12 changed paths, no Rust source changes in that original fork delta.
- Default `main` is the historical ucode line. The `product` branch is diverged. Do not use either as the Rust 2.0 integration base.
- Engineering documentation is maintained only in PR #42 branch `docs/project-source-of-truth-20261204`; PR remains open and unmerged.

## Router snapshot — read-only, unchanged

- ARM64/aarch64; reported Tachyon `2.0.0-rc.5`; Core running.
- RAM: 494,912 KiB total / 254,528 KiB available.
- Core RSS: 38,043,648 bytes.
- Overlay: 84% used / 30,132 KiB available.
- Installed source commit/package hash is not matched to a repository artifact.
- Router audit remains `SERVICE_RUNNING_HOLD`; general health probe failed. No service stopped; no router files/configuration changed.

## Current PR and CI state

All PRs below are open; code PRs remain Draft unless stated. None of the listed code changes has been merged, released, installed or deployed.

| PR | Scope / HEAD | Current evidence |
|---|---|---|
| #80 | Legacy LMO cleanup; `0779925a6abcdf5900e64699ad1b2927b3097468` | Stacked on build consolidation; cleanup change remains isolated |
| #82 | SVG + stale SFTP template cleanup; `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` | Run `47379867917` on exact HEAD: Frontend/ShellCheck SUCCESS; Rust musl cross-target checks in progress; package gate pending |
| #88 | Manual rollback receipts; branch HEAD `a5d8cda3aa373a8b1377f3f687f0c84d67998b74` (generated locale-only child) | Code SHA `be0806f76c434576d679410b9c79049443d9c3a1`; run `47379344906`: Frontend/ShellCheck SUCCESS; Rust job in ARMv6/ARMv7 package build; ARM64 pending |
| #89 | Geo allocation reduction; branch HEAD `08b966b03d1ca13d2c2b8bd17ba826ded7b11953` (generated locale-only child) | Code SHA `ca21a24c09196ede72d53d7764a8164112cf3372`; run `47376023912` completed 4/4 SUCCESS including qualified ARM64 package. Reconcile old #48 base before promotion |
| #87 | WDTT/CSQTT parser module; branch HEAD `b96cf3b3e44d007c86165b565decec04cefb0553` (generated locale-only child) | Code SHA `f7126d4e477d8b9b3a4144d2d621ebf139cbdede`; run `47377349206`: Frontend/ShellCheck, Rust formatting, Clippy, tests, service-probe, Pure-Rust, MIPS32 and musl SUCCESS; qualified ARM64 package in progress. Base still needs reconciliation with current #48 |
| #90 | MCP/JSON/route snapshots; `2e8e91fb11b7ed91929ca5c924dd4f3a7c834b6a` | Run `47380386891` on exact HEAD: Frontend/ShellCheck SUCCESS; Rust Clippy in progress. Review blocker: route snapshot still uses `..Default::default()`, which imports legacy files and runs migrations; replace with `RouterStoreData::empty_base()` before promotion |
| #91 | AdGuard/Smart Detect snapshots; `d38745b49600e9b88c718caaaae4d6425ba86c6a` | Previous HEAD `d8b39d2` passed 4/4 including ARM64. Current commit switches the Smart Detect projection to side-effect-free `RouterStoreData::empty_base()`; run `47380505668` active, Frontend/ShellCheck SUCCESS and Rust setup in progress |
| #92 | Incremental HTTP header scan; `dbb48c7f25dc290c02b697f5f6ba6328df010a99` | Code SHA `bfa5038b6ea8a29cf37fe69e84d954e99a8f59f7`; run `47376015091` completed 4/4 SUCCESS including ARMv6/ARMv7 and qualified ARM64 package. Reconcile old #48 base before promotion |
| #93 | UBUS CLI submodules; `9283f9a19860dbc0642f0d511814c88f07eb48b2` | Frontend/ShellCheck PASS; Rust/Full/Light job in progress |
| #94 | Geo helper extraction; `57e0c0a52968476b40d9986d0d59144378c87a49` | Duplicate of existing #39/#89 geo extraction; do not promote independently |
| #95 | URI dispatcher extraction; `d2debc8c86b5c4fc8fb516b4cab2e22397989a03` | Stacked on #87; no check runs on current head; wait for parent reconciliation |
| #96 | Telegram/AI Doctor snapshots; `a64f2fcb034f0a68f93c8d4c642b97455a2` | Frontend/ShellCheck PASS; Rust/Full/Light job in progress |
| #42 | Documentation source-of-truth PR | Open, not merged; this branch is the only active docs location |

### Branch graph and qualification rules

- Cleanup: #78 → #80 → #82. #82 has moved to `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d`; its current exact-head CI is not complete.
- Performance: #90, #91 and #96 are based on the earlier cleanup head `6fc20c3019956927bb369460edb88ce31cc999f1`; rebase/reconcile against #82 before combined qualification.
- CLI: #93 is based on #84; its UBUS changes must be reconciled with #90 before integration.
- Parser: #48 → #87 → #95. #87/#92 use the old #48 base SHA and need reconciliation against current #48.
- #94 duplicates the geo module already present in #39/#89.
- #42 is a documentation-only branch based on the integration base. Its current head is dynamic while ROADMAP/status are updated.

Generated PO/POT or formatting commits can change branch HEAD and cancel previous workflow runs. Always record the code-bearing SHA separately from the branch HEAD and attach CI evidence to the exact commit.

## Architecture facts and working constraints

- One Rust control-plane daemon and a separate external Tachyon Core data-plane process.
- OpenWrt procd and Entware init/firmware hooks remain separate platform integrations.
- OpenWrt nftables and Entware iptables/ipset remain distinct adapters.
- Baseline Cargo.toml has 9 direct Rust dependencies; Cargo.lock has 56 packages; frontend package.json has no runtime dependencies.
- Large upstream-shared source files are cohesion-review signals, not proof of runtime cost or fork-owned divergence.
- Snapshot rule: `RouterStoreData::default()` imports legacy files, may seed defaults and runs migrations. Projection builders must use side-effect-free `RouterStoreData::empty_base()`; #91 is corrected in `d38745b`, #90 remains blocked pending the same correction.
- Keep transaction changes coordinated: #57 → #60 → #66 → #73 and #79. UCI is a compatibility/staging adapter, not disposable duplication.
- No new dependencies, daemons, databases, wholesale framework replacement or mass module rewrites without a measured benefit and compatibility proof.
- No additional cleanup deletion is currently justified beyond #80/#82. Preserve PO/POT mirrors, screenshots, generated Full/Light assets, tests, fixtures, package scripts and platform files.
- No numeric performance claim without same-device, same-workload before/after benchmark.
- No merge, release, install, deployment, Core change, router write or service interruption without separate authorization.
