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
| #82 | SVG + stale SFTP template cleanup; `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` | Based on current #80 head; ShellCheck PASS, Frontend in progress; full Rust/ARM64 gates not yet confirmed |
| #87 | WDTT/CSQTT parser module; `b96cf3b3e44d007c86165b565decec04cefb0553` | Base is old #48 SHA `474badac6ce8da9f2d997a36170398a32a27931a`; current #48 head is `2f6194e9fb687caed05e97c09a578e4256c9219a`; GitHub reports not mergeable; no check runs on current head |
| #90 | MCP/JSON/route snapshots; `8edf5508b9fdbc49364f9af132399bbf3d6b252b` | ShellCheck PASS; Frontend in progress; earlier Rust/ARM64 attempt cancelled after HEAD changed; exact-head Rust/package qualification pending |
| #91 | AdGuard/Smart Detect snapshots; `d8b39d2630b904fd040c40009e5ac28857b07588` | 4/4 exact-head checks SUCCESS: Frontend, ShellCheck, Rust/Full/Light and qualified ARM64 package |
| #92 | Incremental HTTP header scan; `dbb48c7f25dc290c02b697f5f6ba6328df010a99` | Based on old #48 SHA; GitHub reports not mergeable; no check runs on current head |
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
- Keep transaction changes coordinated: #57 → #60 → #66 → #73 and #79. UCI is a compatibility/staging adapter, not disposable duplication.
- No new dependencies, daemons, databases, wholesale framework replacement or mass module rewrites without a measured benefit and compatibility proof.
- No additional cleanup deletion is currently justified beyond #80/#82. Preserve PO/POT mirrors, screenshots, generated Full/Light assets, tests, fixtures, package scripts and platform files.
- No numeric performance claim without same-device, same-workload before/after benchmark.
- No merge, release, install, deployment, Core change, router write or service interruption without separate authorization.
