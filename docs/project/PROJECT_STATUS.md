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
| #80 | Legacy LMO cleanup; `0779925a6abcdf5900e64699ad1b2927b3097468` | Run 47375805717: 4/4 SUCCESS, including ARM64 package |
| #82 | SVG + stale SFTP template cleanup; `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` | Current run 47379867917: ShellCheck PASS, Frontend in progress; Rust/ARM64 pending |
| #84 | DNS self-test dedup; `4bd6a88800eab6c7be5c60465a629decd08e1d06` | Run 47373433526: 4/4 SUCCESS; artifact 15860744410 independently checked |
| #87 | WDTT/CSQTT; HEAD `b96cf3b3e44d007c86165b565decec04cefb0553`, code SHA `f7126d4e477d8b9b3a4144d2d621ebf139cbdede` | Run 47377349206: Frontend/ShellCheck, Rust checks and cross-target pass; ARM64 package in progress. Old #48 base; reconcile |
| #88 | Manual rollback receipts; HEAD `a5d8cda3aa373a8b1377f3f687f0c84d67998b74`, code SHA `be0806f76c434576d679410b9c79049443d9c3a1` | Run 47379344906: ShellCheck/Frontend pass; ARMv6/ARMv7 package in progress |
| #89 | Geo allocation reduction; HEAD `08b966b03d1ca13d2c2b8bd17ba826ded7b11953`, code SHA `ca21a24c09196ede72d53d7764a8164112cf3372` | Run 47376023912: 4/4 SUCCESS including ARM64. Old #48 base; reconcile |
| #90 | JSON/MCP/route snapshots; `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4` | Run 47381539881: ShellCheck/Frontend PASS; Rust/Full/Light in progress. `route_explain_snapshot` now uses `RouterStoreData::empty_base()`; no-seed regression updated; exact-head result pending |
| #91 | AdGuard/Smart Detect snapshots; `d38745b49600e9b88c718caaaae4d6425ba86c6a` | Run 47380505668: ShellCheck PASS; Frontend/Rust setup in progress. Previous head d8b39d passed 4/4 but does not qualify current head |
| #92 | Incremental HTTP header scan; HEAD `dbb48c7f25dc290c02b697f5f6ba6328df010a99`, code SHA `bfa5038b6ea8a29cf37fe69e84d954e99a8f59f7` | Run 47376015091: 4/4 SUCCESS including ARM64. Old #48 base; reconcile |
| #93 | UBUS CLI modules; `9283f9a19860dbc0642f0d511814c88f07eb48b2` | Run 47378354695: Frontend/ShellCheck and Rust checks pass; ARMv6/ARMv7 package in progress. Structural only |
| #94 | Duplicate geo extraction; `57e0c0a52968476b40d9986d0d59144378c87a49` | Duplicates #39/#89 geo boundary; do not promote separately |
| #95 | URI dispatcher; HEAD `5b84c2fded32477e29064376ed56e193a50ce4c9`, code SHA `50452c48c26e2d2c3639e6d8e97269e3693c66be` | Run 47380474142: Frontend/ShellCheck PASS; Rust in progress. Explicit import list replaces `use super::*`; prior rustfmt import-order issue fixed |
| #96 | Telegram/AI Doctor snapshots; `86c532508fc7eefaace3cc9289c55b8fada20e86` | Run 47381610217: ShellCheck PASS; Frontend in progress; Rust checks not yet reported. Two remaining AI Doctor LiveTelemetry clones replaced with borrowed guards; Telegram's full RouterStoreData clone remains a follow-up |
| #42 | Documentation source of truth | Open, unmerged; only active documentation branch |


### Branch graph and qualification rules

- Cleanup: #78 → #80 → #82 → #84 → #93. #82 has advanced to `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d`; its current exact-head CI is not complete.
- #90, #91 and #96 are siblings based on the older #82 head `6fc20c3019956927bb369460edb88ce31cc999f1`; reconcile onto current #82 before combined qualification.
- CLI #93 is based on #84. It overlaps UBUS/API surfaces with #90; run combined-head tests after reconciliation.
- Parser: #48 → #87 → #95. #87 and #95 are based on the old #48 SHA; #92 is also based on the old #48. GitHub reports the parent parser stack as not mergeable until base drift is reconciled.
- #89 is based on #48 → #39 and has full component CI success; it still needs base reconciliation. #94 duplicates the geo boundary already present in #39/#89.
- #88 remains stacked on the updater ownership/backup sequence ending at #75.
- Current repository observation: 50 open PRs / 150 branches. Do not create additional branches until these stacks are reconciled.
- Generated PO/POT timestamp commits can change branch HEAD without changing product code. Record code SHA separately from branch HEAD and bind every CI claim to its exact run.


## Architecture facts and working constraints

- One Rust control-plane daemon and a separate external Tachyon Core data-plane process.
- OpenWrt procd and Entware init/firmware hooks remain separate platform integrations.
- OpenWrt nftables and Entware iptables/ipset remain distinct adapters.
- Baseline Cargo.toml has 9 direct Rust dependencies; Cargo.lock has 56 packages; frontend package.json has no runtime dependencies.
- Large upstream-shared source files are cohesion-review signals, not proof of runtime cost or fork-owned divergence.
- Snapshot rule: `RouterStoreData::default()` imports legacy files, may seed defaults and runs migrations. Projection builders must use side-effect-free `RouterStoreData::empty_base()`; #91 correction is in `d38745b`, #90 correction is in `96d2a1b`. Both current exact-head CI runs remain pending.
- Keep transaction changes coordinated: #57 → #60 → #66 → #73 and #79. UCI is a compatibility/staging adapter, not disposable duplication.
- No new dependencies, daemons, databases, wholesale framework replacement or mass module rewrites without a measured benefit and compatibility proof.
- No additional cleanup deletion is currently justified beyond #80/#82. Preserve PO/POT mirrors, screenshots, generated Full/Light assets, tests, fixtures, package scripts and platform files.
- No numeric performance claim without same-device, same-workload before/after benchmark.
- No merge, release, install, deployment, Core change, router write or service interruption without separate authorization.
