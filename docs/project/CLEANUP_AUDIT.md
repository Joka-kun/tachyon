# Cleanup Audit — Tachyon Fork

Last audited: 2026-12-06 (UTC)

## Exact integrated baseline

- Repository: `Joka-kun/tachyon`
- Branch: `product`
- Source commit: `b4a0ecaf048dd3888f014f1ce86c2c25da84c7aa`
- Recursive Git tree: **745 entries**, **647 tracked blobs**, **28,797,987 bytes**
- Source inventory: **42 Rust**, **373 TypeScript/TSX**, **82 JavaScript**
- Cargo manifest: **10 direct dependencies**
- Cargo.lock: **58 package records**

## Repository hygiene results

- Duplicate blob groups: **0**
- Temporary/backup/scratch/old/unused/deprecated/log/archive path matches: **0**
- Tracked `node_modules/`, `target/`, `dist/` or `coverage/` directories: **0**
- Remote branches: **3** (`main`, `product`, `qualification/product-upstream-config-plan-projection-20261206`).
- The workflow-managed qualification branch has no PR; its config-plan `startup_projection` change is integrated into `product` at `70a7edf`. Validation run `47699377570` remains active; retain the staging ref until completion and confirm the frontend/package workflow no longer references it before removal.
- Open pull requests: **0**
- Default branch: `main`; retained because its history is separate from the integrated `product` line.
- No safe tracked-file deletion candidate was established. **No tracked file was deleted.**

## Keep — required source and build inputs

- `Cargo.toml`, `Cargo.lock`, `build.rs`, `build.sh`, `install.sh` and `uninstall.sh`.
- OpenWrt and Entware package builders, package metadata, service scripts and platform adapters.
- Full and Light generated LuCI JavaScript/view assets consumed by package builds.
- TypeScript sources and view generators under `fe-app-tachyon`.
- PO/POT locale sources and generated package outputs; frontend and LuCI packaging consume separate locale mirrors.
- Tests, fixtures, snapshots, migration inputs, API/RPC contracts and compatibility re-exports.
- Documentation screenshots and README assets referenced by the documentation.

## Deletion gate

A file is removable only after all of the following are checked against the exact `product` tree:

1. No source, test, fixture, import, dynamic path or runtime reference.
2. No generator, build script, locale pipeline or Full/Light consumer.
3. No package manifest, install/uninstall hook, platform adapter or downstream consumer.
4. No documentation or migration/rollback contract depends on it.
5. Removing it does not break exact-head CI or package provenance.

The old candidate paths `tachyon.ru.lmo`, `divider_stream.svg`, `fe-app-tachyon/.env.example` and `tmp_msg.txt` are already absent; do not recreate or delete similarly named files without a new reference audit.

## Verification and safety boundary

- Exact-head CI for source commit `b4a0eca`: [workflow run 47700059391](https://github.com/Joka-kun/tachyon/actions/runs/47700059391). Frontend, ShellCheck/packager, formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 atomic compatibility and musl cross-compilation passed; ARMv6/ARMv7 package build is in progress.
- No matched-device benchmark was run; no CPU/RAM percentage improvement is claimed.
- This is a repository-only audit. It does not touch Tachyon Core, the live router, running services, the mini-PC or deployed packages.
