# Cleanup Audit — Tachyon Fork

Last audited: 2026-12-04

## Confirmed cleanup candidates

- **PR #80 — compiled LuCI LMO:** removes the obsolete `luci-app-tachyon/po/ru/tachyon.ru.lmo` (364,404 bytes) and adds the ignore rule. Exact-head run `47363633622`: 4/4 jobs PASS.
- **PR #82 — stale assets:** removes the unreferenced `assets/readme/divider_stream.svg` and stale `fe-app-tachyon/.env.example` SFTP template. Exact-head run `47365236027`: 4/4 jobs PASS.
- **PR #84 — CLI dedup:** now explicitly stacked on #82; its diff relative to #82 is only `src/main.rs`. Combined run `47373433526` is in progress, so this change is not yet qualified.
- **PR #83 — `tmp_msg.txt`:** targets legacy `main`; the path is absent from the Rust 2.0 integration tree. Do not transplant this deletion into the 2.0 line.

## Keep intentionally

- Duplicate PO/POT blobs: each exact pair is consumed from separate frontend and LuCI packaging paths.
- Documentation screenshots and remaining README images: referenced by documentation/build consumers.
- `Cargo.lock`, manifests, build/install/uninstall scripts, package hooks, generated Full/Light UI assets, tests, fixtures, RPC contracts and OpenWrt/Entware platform files.

## Evidence

- Integration tree: 634 blobs / 29,675,522 bytes.
- Only two exact duplicate-blob groups were found: the PO and POT locale mirrors.
- No additional safe orphan deletion is established by the current tree/reference audit.
- OpenWrt package builder and Entware package builder are functional build inputs, not disposable files. Evaluate native archive tooling before removing custom packaging code.

## Removal rule

A file is removable only after checking tracked references, generators, tests, build/package inputs, install/uninstall scripts and runtime consumers on the exact candidate commit. No bulk deletion by filename, age or duplicate content.
