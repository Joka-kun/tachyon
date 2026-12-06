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


## Latest integration-aware cleanup note — 2026-12-05 08:42 UTC

- The active #119 baseline does not contain root `tmp_msg.txt`. PR #243 to remove the legacy-main copy was closed unmerged; no file was deleted. Its actionable latency-failure-reason requirement remains captured in diagnostics/tests in PR #103.
- The previous recursive audit was measured on #231 head `d7de9e1e`, before consolidated mirror PR #257 and the latest CLI snapshot branches. Treat its 637-blob / 29,598,803-byte inventory as historical, not current-tree proof.
- No safe deletion is authorized from the present evidence. Re-run the exact-tree, generator, Full/Light, packaging and downstream-consumer audit after #257/#253/#256/#237 and the CLI stacks are reconciled.
- Do not use `git clean`, broad recursive deletion, reset, index repair or backup relocation as a cleanup shortcut. No Core, router, service, mini-PC or deployment files are in scope.


## Source-aware dependency recheck — 2026-12-05

- Scanned all 28 top-level Rust modules against the nine direct Cargo dependencies; each dependency has at least one production source use.
- `num-bigint` is used by `config_gen.rs` for elliptic-curve scalar/field arithmetic; `x25519-dalek` is used by crypto and diagnostics paths.
- The two locked `syn` versions are not removable duplicates: `curve25519-dalek-derive`, `zerocopy-derive` and `zeroize_derive` use `syn 2.0.119`, while `serde_derive` and `tokio-macros` use `syn 3.0.10`.
- No direct dependency was removed and no safe version unification is established. Complete `cargo tree -i`, feature-specific dependency-path review and Full/Light verification before proposing any dependency removal.


## Exact-tree path audit — PR #271 head

- Audited tree for PR #271 head `9e235f7a715951b25a3eb3f9736b56900a60874f` (tree `c69ff5a3399fb1300086a9748d62de6320556517`): 637 tracked blobs, 33 Rust source files, complete recursive tree response.
- No tracked paths matched temporary/backup/old/unused/deprecated/scratch/test-output/coverage naming patterns. The only broad-name matches were intentional `.github/workflows/build.yml`, `build.rs` and `build.sh`.
- Root `tmp_msg.txt` is absent. PR #243 remains closed unmerged; its user-facing latency-failure-reason requirement remains in the diagnostics/test work, not as an orphan file.
- PR #271 changes existing `src/store.rs` and `src/ubus_bridge.rs`; it adds no new path. No deletion candidate is established by this path scan.
- Keep tests, fixtures, locale assets, generated frontend outputs, platform adapters, build scripts and packaging files until source/generator/Full-Light/package/downstream-consumer checks prove a specific path unused. No tracked file was deleted in this continuation.


## Exact-tree cleanup recheck — active baseline #119

The recursive Git tree for active baseline commit `e3a85107fab63ae4a9b634c5e530ef191bdbb419` was complete (735 tree entries).

- No tracked paths matched temporary, backup, swap, scratch, old/orphan, log, coverage or build-output naming patterns.
- `tmp_msg.txt`, `assets/readme/divider_stream.svg`, `fe-app-tachyon/.env.example` and the compiled Russian `.lmo` are already absent from this active baseline. Their legacy-main cleanup branches are not a reason to delete anything from the current product tree.
- `fe-app-tachyon/src/helpers/copyToClipboard.ts` is not orphaned: `renderModal.ts` imports it and calls it; `dashboard/initController.ts` imports it and calls it. Keep it until both consumers are migrated to a verified replacement.
- The large tracked `main.js` is a packaged LuCI frontend asset and `config_gen.rs` is production source; size alone is not deletion evidence.

No deletion is justified by this recheck. Repeat against the final integrated tree after the active PR stacks reconcile.


## Exact integrated product-tree audit — 2026-12-06

- Exact source tree inspected: `Joka-kun/tachyon`, branch `product`, commit `d3a3ea534b4b888193130dfb20a298cbb536e6ce`.
- Recursive tree: 745 entries, 647 tracked blobs, 28,761,454 bytes.
- Source inventory: 42 Rust files, 373 TypeScript/TSX files and 82 JavaScript files.
- Cargo manifest: 10 direct dependencies (`anyhow`, `base64`, `miniz_oxide`, `num-bigint`, `rand`, `serde`, `serde_json`, `sha2`, `tokio`, `x25519-dalek`); Cargo.lock: 58 package records.
- Duplicate blob groups: 0.
- No tracked paths matched the checked temporary/backup/scratch/old/unused/deprecated/log/archive patterns. No tracked `node_modules`, `target`, `dist` or `coverage` directories.
- Remote inventory: 2 branches (`main`, `product`) and 0 open PRs. `main` remains the default branch. PR #286 is merged; PR #273 is closed unmerged, but its head commit is an ancestor of `product` (327 ahead, 0 behind).
- No safe deletion candidate was established. No tracked file was deleted; generated frontend/LuCI assets, locale mirrors, tests, fixtures, package scripts and platform adapters remain protected by the consumer audit gate.
- No matched-device benchmark was run; no CPU/RAM percentage improvement is claimed.
- This remains a repository-only audit; it does not touch Tachyon Core, the live router, services, the mini-PC or deployed packages.
