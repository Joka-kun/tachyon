# Cleanup Audit — Tachyon Fork

Last audited: 2026-12-07 (UTC)

## Last full inventory and current branch state

- Repository: `Joka-kun/tachyon`
- Branch: `product`
- Current branch HEAD at audit update: `6e7c795e7e52fa8cca82312b35a942412fdd5e37`
- Last full tree inventory was measured at source commit `35b3516a573c467b9f9554e549c19669a16cba2c`; current `product` is 8 commits ahead and changes five existing files (one Rust formatting correction plus documentation). The inventory figures below are the last measured counts, not a fresh byte-level recount.
- Last measured recursive Git tree: **745 entries**, **647 tracked blobs**, **28,808,977 bytes**
- Source inventory: **42 Rust**, **373 TypeScript/TSX**, **82 JavaScript**
- Cargo manifest: **10 direct dependencies**
- Cargo.lock: **58 package records**

## Repository hygiene results

- Duplicate blob groups: **0**
- Temporary/backup/scratch/old/unused/deprecated/log/archive path matches: **0**
- Tracked `node_modules/`, `target/`, `dist/` or `coverage/` directories: **0**
- Remote branches: **3** (`main`, `product`, `qualification/product-upstream-config-plan-projection-20261206`).
- The workflow-managed qualification branch has no PR; its config-plan `startup_projection` change is integrated into `product` at `70a7edf`. Validation run `47699377570` completed successfully. Its two unique commits are content-equivalent to the integrated `product` config-plan projection and parity test; no active run depends on this specific ref. The workflow supports qualification refs by pattern, but this ref is stale and safe to delete. The current GitHub connection exposes no delete-ref operation, so it remains until branch deletion is available; do not create another one.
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

- Latest exact-source CI: [workflow run 47702856137](https://github.com/Joka-kun/tachyon/actions/runs/47702856137), source baseline `35b3516`. ShellCheck/packager and frontend/locale passed. Rust qualification failed only at `cargo fmt --all --check` for the multiline `uci_import_comparison_value` signature in `src/ubus_bridge.rs:16733`; Clippy, tests, portability checks and ARMv6/ARMv7 package build were skipped, and the separate ARM64 job was skipped. The signature is corrected in current `product`; a fresh full exact-head run remains required.
- No matched-device benchmark was run; no CPU/RAM percentage improvement is claimed.
- This is a repository-only audit. It does not touch Tachyon Core, the live router, running services, the mini-PC or deployed packages.
