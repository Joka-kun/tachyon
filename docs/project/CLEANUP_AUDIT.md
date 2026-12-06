# Cleanup Audit — Tachyon Fork

Last audited: 2026-12-07 (UTC)

## Last full inventory and current branch state

- Repository: `Joka-kun/tachyon`
- Branch: `product`
- Verified source/generated baseline: `d8113bbb7bbbf83b644caa26d52142a11ba1e1b9`; this status refresh changes documentation only.
- Recursive Git tree: **745 entries**, **647 tracked blobs**, **28,811,862 bytes**.
- No tracked paths were added or removed; the changes are limited to existing source, tests, workflow, generated frontend outputs and project documentation.
- Source inventory: **42 Rust**, **373 TypeScript/TSX**, **82 JavaScript**
- Cargo manifest: **10 direct dependencies**
- Cargo.lock: **58 package records**

## Repository hygiene results

- Duplicate blob groups: **0**
- Temporary/backup/scratch/old/unused/deprecated/log/archive path matches: **0**
- Tracked `node_modules/`, `target/`, `dist/` or `coverage/` directories: **0**
- Remote branches: **3** (`main`, `product`, `qualification/product-upstream-config-plan-projection-20261206`).
- The workflow-managed qualification branch has no PR; it is 50 commits behind `product` with two unique commits. Direct comparison confirms its `src/api.rs` `startup_projection` call and `src/store.rs` parity assertions are superseded by the current product implementation, which retains the projection path and adds config-validation projection parity; only its older `ROADMAP.md` differs otherwise. Validation run `47699377570` completed successfully and no active run depends on this ref. The branch is stale and safe to delete, but the current GitHub connection exposes no delete-ref operation; do not create another one.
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

- Exact-source CI: [workflow run 47707661691](https://github.com/Joka-kun/tachyon/actions/runs/47707661691). Frontend/locale, ShellCheck/packager, Rust formatting, Clippy, unit tests, service-probe, Pure-Rust dependency audit, MIPS32 atomics and six musl cross-target checks passed. ARMv6/ARMv7 packaging is in progress; the separate ARM64 job is skipped on push. The workflow now commits generated frontend assets directly on `product`.
- No matched-device benchmark was run; no CPU/RAM percentage improvement is claimed.
- This is a repository-only audit. It does not touch Tachyon Core, the live router, running services, the mini-PC or deployed packages.
