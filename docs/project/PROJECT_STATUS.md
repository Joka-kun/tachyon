# Tachyon Fork — project status

Last updated: 2026-12-04

## Repository and documentation source of truth

- Fork: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- Rust integration baseline: `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80` (90 ahead / 0 behind upstream at the recorded baseline). Upstream mirror `2.0`: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Default `main` is the historical ucode line; do not use it as the Rust 2.0 integration base. `product` is a separate diverged line.
- Canonical engineering documents live in PR #42 on `docs/project-source-of-truth-20261204`. PR #42 is open and unmerged; keep updating this branch rather than parallel Library copies.

## Architecture facts and invariants

- One Tachyon control-plane daemon plus the separate Tachyon Core process. No microservices, second supervisor or parallel store.
- OpenWrt uses `procd`, UCI and ubus; Entware retains its init integration. REST, UBUS, MCP and Telegram should remain adapters over shared domain operations.
- One checked transaction owner for mutable state; one lifecycle owner for install/backup/rollback; explicit OpenWrt and Entware platform boundaries.
- Tachyon Core is upstream-owned and must remain unchanged. Preserve existing config JSON, API, routing, DNS, WireGuard and firewall behavior.
- Add no dependency without a documented compatibility, security, binary-size, RAM or maintenance benefit. Prefer mature upstream/native solutions over duplicate implementations.

## Read-only router snapshot

- ARM64/aarch64; reported Tachyon `2.0.0-rc.5`; Core running.
- RAM total 494,912 KiB; available 254,528 KiB. Core RSS 38,043,648 bytes.
- Overlay 84% used; 30,132 KiB available. Installed source/package SHA is not yet matched to a GitHub artifact.
- Router audit returned `SERVICE_RUNNING_HOLD`; the general health probe failed. Do not stop/restart services or deploy to bypass this hold.

## Current PR and CI state

| PR | Current head | Base head at PR creation/current base | State and latest evidence |
|---|---|---|---|
| #47 package provenance | `22a14801cf7836d035084f6a327c310b3546d3f8` | `3820165767c77011d4fcd39957b8ed8322f09f80` | Draft. Artifact payload/source binding remains an independent release gate. |
| #48 MASQUE module | `2f6194e9fb687caed05e97c09a578e4256c9219a` | `0c3c692ccdfecd57941c09895a49e2955e0d82de` | Open, Ready for review. Run `47352624272` passed 4/4 on the earlier source head; its ARM64 artifact is not deployment evidence. Current branch includes later CI/frontend commits and needs exact-head qualification. |
| #80 remove stale `.lmo` | `0779925a6abcdf5900e64699ad1b2927b3097468` | `0d6221e95f59684df4cc1efeb8fafbc35589a487` | Draft. Run `47375805717` passed 4/4. |
| #82 safe file cleanup | `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` | `0779925a6abcdf5900e64699ad1b2927b3097468` | Draft; correctly stacked on #80. Run `47379867917`: Frontend/ShellCheck PASS; Rust cross-target checks in progress. |
| #84 DNS CLI parser | `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80` | `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` | Draft; correctly stacked on #82. Run `47380146614`: Frontend/ShellCheck PASS; Rust cross-target checks in progress. |
| #87 WDTT/CSQTT parser | `73374c9044e212bce658ac250e4bd66333189e12` | `2f6194e9fb687caed05e97c09a578e4256c9219a` | Draft; now based on current #48 head. No workflow run on this exact head; earlier run `47377349206` passed on a previous code head and does not qualify this commit. |
| #88 rollback receipts | `a5d8cda3aa373a8b1377f3f687f0c84d67998b74` | `ac373f98776ecded4a16c8befa4e73af9176455c` | Draft; exact current-head CI and full failure-path qualification still required. |
| #89 geo allocation | `08b966b03d1ca13d2c2b8bd17ba826ded7b11953` | `474badac6ce8da9f2d997a36170398a32a27931a` | Draft, unmergeable against current #48. Run `47376023912` passed 4/4, but branch must be rebased and requalified. |
| #90 JSON copies / lock duration | `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4` | `6fc20c3019956927bb369460edb88ce31cc999f1` | Draft; based on old #82. Run `47381539881`: Frontend/ShellCheck PASS; Rust in progress. Previous run `47380386891` failed one route snapshot fixture test (778 passed / 1 failed); current head switches projection and fixture to `RouterStoreData::empty_base()`. |
| #91 AdGuard / Smart Detect snapshots | `d38745b49600e9b88c718caaaae4d6425ba86c6a` | `6fc20c3019956927bb369460edb88ce31cc999f1` | Draft; based on old #82. Run `47380505668`: Frontend/ShellCheck PASS; Rust cross-target checks in progress. Earlier head passed 4/4, but the newer head needs its own qualification. |
| #92 incremental HTTP header scan | `dbb48c7f25dc290c02b697f5f6ba6328df010a99` | `474badac6ce8da9f2d997a36170398a32a27931a` | Draft, unmergeable against current #48. Run `47376015091` passed 4/4; rebase and combined-head CI still required. |
| #93 UBUS CLI extraction | `9283f9a19860dbc0642f0d511814c88f07eb48b2` | `4bd6a88800eab6c7be5c60465a629decd08e1d06` | Draft; based on old #84. Run `47378354695` completed 4/4 SUCCESS, including ARM64 package qualification; rebase onto current #84 and rerun combined CI. Review broad `use super::*` imports. |
| #94 duplicate geo extraction | `57e0c0a52968476b40d9986d0d59144378c87a49` | `6fc20c3019956927bb369460edb88ce31cc999f1` | Draft duplicate of geo extraction in #39; run `47378623008` passed 4/4, but do not merge separately. |
| #95 URI dispatcher | `5b84c2fded32477e29064376ed56e193a50ce4c9` | `b96cf3b3e44d007c86165b565decec04cefb0553` | Draft, stacked on #87. Code commit `50452c4` adds explicit imports after a rustfmt-only failure on the earlier commit; no run on the corrected code SHA observed. |
| #96 Telegram / AI Doctor snapshots | `86c532508fc7eefaace3cc9289c55b8fada20e86` | `6fc20c3019956927bb369460edb88ce31cc999f1` | Draft; based on old #82. Run `47381610217`: Frontend/ShellCheck PASS; Rust in progress. Latest commit replaces two read-only AI Doctor full `LiveTelemetry` clones with borrowed guards; Telegram still has one full `RouterStoreData` clone. |

All PRs above remain unmerged. A successful parent/sibling run is not evidence for a newer or combined HEAD.

## Branch DAG and integration blockers

- Cleanup: #80 → #82 → #84 is now aligned. #93 is based on an older #84 commit; current #84 vs #93 comparison is diverged 9 ahead / 3 behind.
- Parser: #48 → #87 → #95, with #89 and #92 as siblings of #87. #87 now targets current #48 head `2f6194e9fb687caed05e97c09a578e4256c9219a`; #89/#92 still use the older `474badac6ce8da9f2d997a36170398a32a27931a` base. #95 still targets the older #87 code head and needs reconciliation.
- Performance: #90/#91/#96 are siblings based on old #82 head `6fc20c3019956927bb369460edb88ce31cc999f1`; current #82 head is `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d`. Their comparisons are 26/2, 5/2 and 3/2 ahead/behind.
- Do not create additional promotion branches until these stacks are reconciled. Rebase/merge-base changes require fresh combined exact-head CI.

## State ownership and transaction integrity

- Baseline lexical scan found 31 ignored `core.apply_or_reload()` results in `api.rs`, 13 ignored UCI-sync results in `ubus_bridge.rs`, and `persist_json_sections()` discarding JSON/UCI write errors. These are call-site counts, not runtime counts.
- PR #57 adds stale-candidate regression coverage; #60 adds `ExpectedStore` generation/snapshot checks; #66 applies checked commits to 27 partial REST mutation paths; #73 captures source state before async parsing; #79 adds compatibility persistence receipts. These are staged PR changes, not all merged baseline behavior.
- Remaining work: define explicit overwrite/revision semantics for full replacement/import/restore, propagate persistence/apply receipts, reconcile UCI staging with canonical `RouterStoreData`/`tachyon.json`, and test restart recovery. Preserve intentional candidate clones used by checked transactions.
- UCI files and mtime/pending-reload state are compatibility boundaries for LuCI batch edit/apply and external UCI edits; do not delete or bypass them as dead duplication.

## Cleanup evidence

- Audited PR #90 source snapshot: 632 tracked blobs / 29,345,251 bytes; no tracked temp, backup, log, `.DS_Store`, `.env` or compiled `.lmo` artifacts found.
- The 36 EN/RU documentation screenshots and README illustrations are referenced. PO/POT mirrors share identical Git blobs but are consumed from separate frontend/LuCI paths; deleting one path does not save Git object storage and may break packaging.
- `platform_keenetic.rs` is referenced by `sys_info.rs`. #80 removes the proven obsolete `.lmo`; #82 removes the proven orphan divider SVG and stale SFTP `.env.example`. No additional deletion is justified.

## Local workspace hold

- Home Lab VPN working copy: branch `main`, HEAD `0f4e53e3d55ff95dcfc3c67b5c7f485ef00c244a`; tracked edits in `openwrt/ROADMAP.md` and `openwrt/STATUS.md`, 27 untracked entries, index `HOLD_INVALID_INDEX_RECEIPT`.
- Preserve all of it. No `git clean`, bulk deletion, index repair or source write until ownership and manifest are reconciled.

## Constraints

- No Tachyon Core changes; no router configuration changes, service interruption, merge, release, package promotion, install or deployment without explicit authorization.
- No broad cleanup; no deleting generated assets, package inputs, translations, documentation images or referenced modules without source/build/runtime proof.
- No performance claim without reproducible same-device before/after measurement.
- Do not bypass `SERVICE_RUNNING_HOLD` by stopping or restarting services.