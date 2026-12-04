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

## Current PR and CI state

| Work | Current evidence |
|---|---|
| #78 build consolidation | Run 47363207451 — 4/4 PASS |
| #80 legacy LMO cleanup | Run 47363633622 — 4/4 PASS |
| #82 cleanup stacked on #80 | Run 47365236027 — 4/4 PASS |
| #84 DNS self-test dedup, now stacked on #82 | Head `4bd6a88800eab6c7be5c60465a629decd08e1d06`; run 47373433526 in progress; ShellCheck passed, Frontend in progress |
| #87 WDTT/CSQTT extraction | Code-bearing SHA `cc2ebada8baac39aebafeb60269920bb4d3c6b9b`; run 47371924064 cancelled after ShellCheck/Frontend passed; Rust/ARM64 incomplete, rerun required |
| #88 manual rollback receipts | Code-bearing SHA `2ce53732463564c163570483ec02c67694a2f383`; run 47370522160 in progress; Rust/ShellCheck/Frontend passed, ARM64 package in progress |
| #89 geo allocation reduction | Code SHA `2d0c58efc1852191d5f040cb3c950573f88ffc46`; run 47371848455 cancelled; no qualification or runtime benchmark |
| #74 service-probe boundary | Draft; no exact-head workflow run observed |

Generated PO/POT timestamp-only commits can make the branch HEAD differ from the code-bearing SHA. Always record both and inspect the exact workflow run. None of these PRs is merged or deployed.

## Integration structure

- #78 → #80 → #82 → #84 is now one explicit stack. #84's diff relative to #82 is only `src/main.rs`.
- #39 → #48 → #87 is the parser/geo architecture stack; #89 is a separate child of #48.
- #88 is stacked on the updater ownership/backup sequence ending at #75.
- 43 open PRs and 142 branches were observed. Keep the existing branch DAG; do not create parallel promotion lines.
- PR #42 is the open, unmerged documentation source-of-truth PR on `docs/project-source-of-truth-20261204`.

## Constraints

- Preserve essential features and the separate Tachyon Core binary.
- No Core source changes, router deployment, service interruption, merge or release without explicit authorization.
- No bulk file deletion; generated assets and package inputs must be checked before removal.
- No performance claim without a reproducible same-device benchmark.
