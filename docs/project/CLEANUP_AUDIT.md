# Cleanup Audit — Tachyon Fork

Last audited: 2026-12-05 (UTC)

## Exact baseline

- Repository: `Joka-kun/tachyon`
- Architecture parent: PR #119, exact inspected commit `e3a85107fab63ae4a9b634c5e530ef191bdbb419`
- Recursive Git tree: 637 tracked blobs
- Rust source files: 34
- TypeScript/TSX source files: 373
- Cargo.lock package records: 56
- Direct Cargo dependencies: 9

This audit describes the exact baseline above. A candidate branch or later commit must be re-audited before deletion.

## Result

**No safe tracked-file deletion was established. No files were deleted.**

The recursive tree contains no tracked paths matching the obvious temporary/backup/build-output patterns checked:

- `.bak`, `.tmp`, `.old`, `.orig`, `.swp`
- `*.lmo`
- `*.env.example`
- `tmp_msg.txt`
- `assets/readme/divider_stream.svg`
- tracked `node_modules/`, `target/` or `dist/` directories

Their absence is not a request to recreate or remove similarly named files on another branch. Verify the exact target tree before acting.

## Keep — required source and build inputs

- `Cargo.toml`, `Cargo.lock`, `build.rs`, `build.sh`, `install.sh` and `uninstall.sh`.
- OpenWrt and Entware package builders, package metadata, service scripts and platform adapters.
- Full and Light generated LuCI JavaScript/view assets that are consumed by package builds.
- TypeScript sources and view generators under `fe-app-tachyon`.
- PO/POT locale sources and their generated package outputs. The frontend and LuCI packaging paths consume separate locale mirrors; identical blob content does not make either path redundant.
- Tests, fixtures, snapshots, migration inputs, API/RPC contracts and compatibility re-exports.
- Documentation screenshots and README assets that are referenced by the documentation.

## 2026-12-05 exact duplicate-content recheck

- Exact tree inspected: PR #202 source tree based on parent `e3a85107fab63ae4a9b634c5e530ef191bdbb419`; 637 tracked blobs / 29,549,443 bytes.
- The only duplicate blob groups are:
  - `fe-app-tachyon/locales/tachyon.pot` and `luci-app-tachyon/po/templates/tachyon.pot`.
  - `fe-app-tachyon/locales/tachyon.ru.po` and `luci-app-tachyon/po/ru/tachyon.po`.
- These are active frontend/LuCI locale mirrors, not orphan copies. `.github/workflows/ci.yml` runs `npm run locales:actualize` and explicitly checks the frontend and LuCI PO/POT paths; `fe-app-tachyon/distribute-locales.js` generates the mirrored outputs.
- No tracked temp/backup/cache/build-output or secret/key path matched the audited patterns. No file or dependency was deleted.

## Dependency audit boundary

- The manifest has nine direct dependencies: `anyhow`, `base64`, `num-bigint`, `rand`, `serde`, `serde_json`, `sha2`, `tokio` and `x25519-dalek`.
- Cargo.lock has 56 package records. It contains two locked `syn` versions (2.0.119 and 3.0.10). This is a transitive version split, not proof that either dependency is unused.
- Do not remove a dependency based on package-name duplication alone. Inspect `cargo tree -i`, feature-specific dependency paths, Full/Light builds and the Pure-Rust audit before proposing a removal.
- No dependency was removed by this audit.

## Source-size policy

Large Rust modules are a maintainability signal, not a deletion signal. Split or extract code only when a cohesive responsibility, stable interface and regression coverage are established. Do not remove code or split modules solely to reduce line count.

## Deletion gate

Before deleting any tracked path, verify all of the following against the exact candidate commit:

1. Rust, TypeScript, scripts and configuration references.
2. Generators and generated-output consumers.
3. Full and Light build paths.
4. OpenWrt and Entware packaging manifests and payload lists.
5. Install, upgrade, rollback and uninstall scripts.
6. CI workflows, tests, fixtures and migration compatibility.
7. README/docs references and downstream/upstream ownership.
8. Exact-head Full/Light tests, portability checks and package provenance after deletion.

A filename that looks temporary, a duplicate blob, an old timestamp or a successful CI run on another commit is not sufficient evidence.

## Operational safety

This is a repository-only audit. It does not authorize deleting files on the user's PC, mini-PC, router, HomeLab deployment or any other working tree. Do not run `git clean`, broad recursive deletion, reset, index repair or backup relocation as part of repository cleanup.

## Re-audit triggers

Repeat this audit after:
- upstream synchronization or a major base-branch change;
- generated frontend or locale pipeline changes;
- package builder or install/uninstall changes;
- removal of a dependency or platform adapter;
- any proposed deletion of generated assets, tests, fixtures or migration files.


## Latest check against the active architecture stack

- The exact #119 architecture branch does not contain root `tmp_msg.txt`; the similarly named file remains only on the legacy `main` branch, which is not the active product baseline. Do not remove it from legacy `main` as part of this work.
- No newly identified unreferenced source, configuration, migration, test or generated asset is safe to delete from the active #119 baseline. No files were removed.
- Draft PR #228 adds one direct dependency and two locked packages on an experimental child branch. Re-run the dependency and package-footprint audit if that backend is selected; do not count it as part of the current #119 baseline.


## 2026-12-05 follow-up — Node module marker and target-tree check

- On the default main tree, tools/package.json contains only "type": "module". The scripts tools/generate_rpc_contract.js and tools/generate_rpc_surface.js use ESM imports and import.meta.url; the marker defines their Node module scope. Retain it when those scripts are present.
- The current #180 target tree does not contain tools/package.json or tmp_msg.txt. Do not create a duplicate deletion PR against that target. The presence/absence of these paths differs by branch and must be checked against the exact candidate tree.
- No new safe orphan was established and no file was deleted.
