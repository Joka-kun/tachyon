# Tachyon Fork — project status

Last updated: 2026-12-04 19:25 UTC

> Snapshot of the GitHub project at the time of this update. Generated PO/POT timestamp commits can move branch heads without changing source behavior; use the exact current PR head before any action.

## Repository and source of truth

- Fork: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- Rust integration baseline: `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80` (90 ahead / 0 behind upstream at recorded baseline).
- Upstream `2.0` mirror: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Default `main` is the historical ucode line; do not use it as the Rust 2.0 integration base. `product` is a separate diverged line.
- Canonical docs are maintained in PR #42 on `docs/project-source-of-truth-20261204`; PR #42 remains open and unmerged.

## Architecture invariants

- One Tachyon control-plane daemon plus separate upstream Tachyon Core.
- OpenWrt uses `procd`, UCI and ubus; Entware retains its init integration.
- REST, UBUS, MCP and Telegram are adapters over shared domain operations.
- One checked transaction owner for mutable state; one lifecycle owner for install/backup/rollback; explicit OpenWrt and Entware platform boundaries.
- UCI files and mtime/pending-reload state are compatibility boundaries for LuCI batch edit/apply and external UCI edits.
- No changes to Core, config JSON, routing, DNS, WireGuard or firewall behavior without dedicated compatibility tests.

## Current PR and CI state

| PR | Focus | Current head | Base head | Latest known evidence |
|---|---|---|---|---|
| #47 | Package provenance | `22a14801cf7836d035084f6a327c310b3546d3f8` | `3820165767c77011d4fcd39957b8ed8322f09f80` | Draft. Artifact payload/source binding remains a release gate. |
| #48 | MASQUE module | `c0cdf9043e2e9a23fead40bf3171898608cdf684` | `0c3c692ccdfecd57941c09895a49e2955e0d82de` | Ready for review. Code-bearing run `47383046180` passed 4/4; latest head is PO/POT timestamp-only. ARM64 artifact provenance is not accepted. |
| #80 | Remove stale `.lmo` | `0779925a6abcdf5900e64699ad1b2927b3097468` | `0d6221e95f59684df4cc1efeb8fafbc35589a487` | Draft. Run `47375805717` passed 4/4. |
| #82 | Safe file cleanup | `08bd4145664e8329786c709434af3ec4a9731b42` | `0779925a6abcdf5900e64699ad1b2927b3097468` | Draft. Run `47390790507` passed 4/4, including ARM64 package. |
| #84 | CLI DNS self-test dedup | `7badeca9f72532febdb6f10fec7b0721d190be5b` | `08bd4145664e8329786c709434af3ec4a9731b42` | 4/4 SUCCESS including ARM64 package. Current parent for #93; #93 remains 13 commits behind. |
| #87 | WDTT/CSQTT parser | `78aad7cced35eed4a287b866cde4dc190d229ad4` | `c0cdf9043e2e9a23fead40bf3171898608cdf684` | Draft. Current #48 is an ancestor (32/0); latest commit is PO/POT-only. Code-bearing run `47386666727` passed 4/4 before timestamp-only commits; exact current-head CI still required. |
| #88 | Rollback receipts | `a5d8cda3aa373a8b1377f3f687f0c84d67998b74` | `ac373f98776ecded4a16c8befa4e73af9176455c` | Draft; exact current-head CI and full failure-path qualification required. |
| #89 | Geo allocation | `642e206b746e32834ab3239e346b2038c5b45d7a` | `c0cdf9043e2e9a23fead40bf3171898608cdf684` | Draft. Current #48 is an ancestor (17/0); latest commit is PO/POT-only. Code-bearing run `47386686685` passed 4/4 before timestamp-only commits; exact current-head CI still required. |
| #90 | Lazy/narrow CLI snapshots | `b0d79e07132e3f937ca3cffb9f388db954648e53` | `7badeca9f72532febdb6f10fec7b0721d190be5b` | Run `47400565214` passed 4/4 including ARM64 package. |
| #91 | AdGuard/Smart Detect snapshots | `a94878361b84fc7bdbdaf034598db48d64acafb6` | `b0d79e07132e3f937ca3cffb9f388db954648e53` | Run `47400725982` passed 4/4 including ARM64 package. |
| #92 | Incremental HTTP header scan | `27c67d53dfac9fe21003acc64e3298cebb12a1b9` | `c0cdf9043e2e9a23fead40bf3171898608cdf684` | Draft. Current #48 is an ancestor (10/0); latest commit is PO/POT-only. Code-bearing run `47386836135` passed 4/4 before timestamp-only commits; exact current-head CI still required. |
| #93 | UBUS CLI extraction | `39250a24a3bead909c7d07fa14b829a194213504` | `4bd6a88800eab6c7be5c60465a629decd08e1d06` | Run `47395048572` passed 4/4; 52 ahead / 13 behind current #84. Rebase and combined-head CI required. |
| #94 | Duplicate geo extraction | `57e0c0a52968476b40d9986d0d59144378c87a49` | `6fc20c3019956927bb369460edb88ce31cc999f1` | Draft duplicate of geo extraction already present in #39/#89; do not merge separately. |
| #95 | URI dispatcher | `4ced63b0b4260cf7ad05aad452e4a9076df88c9f` | `78aad7cced35eed4a287b866cde4dc190d229ad4` | Draft. Current #87 to #95 is diverged 15/4. Code-bearing run `47386479775` passed 4/4 before later commits; exact current-head CI still required. |
| #96 | Telegram/AI Doctor snapshots | `152bf7fe77f32b03e183742ec966da9914937da5` | `b0d79e07132e3f937ca3cffb9f388db954648e53` | Run `47400831544` passed 4/4; overlaps #99 in `src/tg_bot.rs`. Combined-head CI required. |
| #97 | Doctor/Leak/FakeIP snapshots | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `32f02512a21747563db645be098367ffec24384e` | 4/4 SUCCESS on exact head; still 24/43 diverged from current #90. Parent rebase and combined-head CI required. |
| #98 | UBUS leak-check snapshot | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `2e8e91fb11b7ed91929ca5c924dd4f3a7c834b6a` | 4/4 SUCCESS on exact head; still 20/42 diverged from current #90. Parent rebase and combined-head CI required. |
| #99 | Pure-Rust telemetry snapshot | `5ed0ab88fccfab8834033b8f42725e22b6c0b204` | `d38745b49600e9b88c718caaaae4d6425ba86c6a` | Run `47407906612` in progress: ShellCheck PASS, Frontend/Locale running, Rust pending. Compile and rustfmt fixes are present; latest commit also removes the full-store clone from Telegram node selection. 38 ahead / 103 behind current #91. |
| #100 | API bootstrap snapshot | `ab107d3fbc969070fc43e66385296146f1a6720d` | `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4` | Run `47392969543` passed 4/4; still 3 ahead / 52 behind current #90. Rebase and combined-head CI required. |
| #101 | Duplicate inert settings constructor | `d71a5275a5cc429fab60e9fbd324732a2df6abeb` | `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` | Closed; superseded by the shared inert projection base in #90/#91/#96/#99. Do not reopen. |

All PRs remain unmerged. A successful parent/sibling run is not evidence for a newer or combined HEAD.

## Branch graph and blockers

- Parser: #48 → #87 → #95; #89 and #92 are siblings of #87. #87/#89/#92 include current #48 in their ancestry; #95 is stale relative to current #87.
- Cleanup: #80 → #82 → #84. #84 is stale relative to current #82.
- Performance: #82 → #84 → #90, with #91 and #96 as sibling children of #90. #90/#91/#96 each pass 4/4 on their exact heads, but the combined head is not yet qualified.
- CLI: #93 remains 52/13 diverged from current #84 and overlaps #90 in `src/ubus_bridge.rs`; rebase and combined-head CI are mandatory.
- Children of performance branches: #97/#98/#100 remain stale against current #90 (24/52, 20/51 and 3/52 ahead/behind). #99 remains stale against current #91 (38/103) and overlaps #96 in `src/tg_bot.rs`; #96→#99 is 43/120. Reconcile parent-first and rerun combined CI.
- Freeze new promotion branches. Rebase in dependency order, then run combined exact-head CI.

## Router snapshot — last recorded read-only observation

> This device snapshot is historical and was not refreshed in this documentation update; preserve the previously recorded `SERVICE_RUNNING_HOLD` until a separately authorized read-only audit.

- ARM64/aarch64; reported Tachyon `2.0.0-rc.5`; Core running.
- RAM total 494,912 KiB; available 254,528 KiB. Core RSS 38,043,648 bytes.
- Overlay 84% used; 30,132 KiB available.
- Installed source/package SHA is not matched to a GitHub artifact. Router audit returned `SERVICE_RUNNING_HOLD`; general health probe failed. Do not stop/restart services or deploy to bypass this hold.

## State ownership and transaction integrity

- Baseline lexical scan found 31 ignored `core.apply_or_reload()` results in `api.rs`, 13 ignored UCI-sync results in `ubus_bridge.rs`, and `persist_json_sections()` discarding JSON/UCI write errors. These are source call-site counts, not runtime counts.
- PR #57 adds stale-candidate regression coverage; #60 adds `ExpectedStore` generation/snapshot checks; #66 applies checked commits to 27 partial REST mutation paths; #73 captures source state before async parsing; #79 adds compatibility persistence receipts. These are staged PR changes, not all merged baseline behavior.
- Remaining work: define overwrite/revision semantics for full replacement/import/restore, propagate persistence/apply receipts, reconcile UCI staging with canonical `RouterStoreData`/`tachyon.json`, and test restart recovery.
- Preserve intentional candidate clones used by checked transactions.

## Cleanup evidence

- Audited PR #90 source snapshot: 632 tracked blobs / 29,345,251 bytes; no tracked temp, backup, log, `.DS_Store`, `.env` or compiled `.lmo` artifacts found.
- The 36 EN/RU documentation screenshots and README illustrations are referenced.
- PO/POT mirrors share identical Git blobs but are consumed from separate frontend/LuCI paths. Timestamp-only metadata commits create branch churn without source behavior changes.
- `platform_keenetic.rs` is referenced by `sys_info.rs`. #80 removes the proven obsolete `.lmo`; #82 removes the proven orphan divider SVG and stale SFTP `.env.example`. No additional deletion is justified.

## Local workspace hold

> This is the last recorded local workspace state; it was not inspected or modified during this update.

- Home Lab VPN working copy: branch `main`, HEAD `0f4e53e3d55ff95dcfc3c67b5c7f485ef00c244a`; tracked edits in `openwrt/ROADMAP.md` and `openwrt/STATUS.md`, 27 untracked entries, index `HOLD_INVALID_INDEX_RECEIPT`.
- Preserve all of it. No `git clean`, bulk deletion, index repair or source write until ownership and manifest are reconciled.

## Constraints

- No Tachyon Core changes; no router configuration changes, service interruption, merge, release, package promotion, install or deployment without explicit authorization.
- No broad cleanup; no deleting generated assets, package inputs, translations, documentation images or referenced modules without source/build/runtime proof.
- No performance claim without reproducible same-device before/after measurement.
- Do not bypass `SERVICE_RUNNING_HOLD` by stopping or restarting services.


## 2026-12-04 17:45 UTC — current implementation and verification

### Shared settings/snapshot base

The six snapshot branches #90/#91/#96/#97/#98/#99 now share `src/store.rs` blob `26a612f03e3fb13d74c7854a53083a9706af947a`.

- `GlobalSettings::projection_base()` uses `build_default(false, false)`; it avoids runtime credentials, expensive password hashing and platform/interface discovery.
- `GlobalSettings::default()` still uses `build_default(true, true)`; `RouterStoreData::default()` and `factory_defaults()` retain the real runtime defaults.
- The projection test checks empty auth/API secrets and empty platform paths; the default test checks admin identity, credentials, paths and source interfaces.
- The route, Smart Detect, Telegram/AI Doctor, Doctor/Leak/FakeIP, UBUS Leak Check and Pure-Rust telemetry snapshots now use this shared projection-safe construction path.
- No benchmark numbers yet; the change removes avoidable work, but measured latency/CPU/RSS claims remain gated on same-device tests.

### Exact-head CI ledger

| PR | Head | Run | Current result |
|---|---|---|---|
| #90 | Lazy/narrow CLI snapshots | `5f053de447b6190d7de0873aa7346baa51234f2a` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (60/0). Run `47395217062`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #91 | AdGuard/Smart Detect snapshots | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (27/0). Run `47395344882`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #93 | UBUS CLI extraction | `39250a24a3bead909c7d07fa14b829a194213504` | `7badeca9f72532febdb6f10fec7b0721d190be5b` | Draft; still diverged 52/13 from current #84. Feature fallback helper/import gates corrected. Run `47395048572`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #96 | Telegram/AI Doctor snapshots | `0ab91d78578ffc4b1df38445f972a9e508140c76` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (39/0). Run `47395592676`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #97 | Doctor/Leak/FakeIP snapshots | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `5f053de447b6190d7de0873aa7346baa51234f2a` | Draft; based on older #90 ancestry (24/43 diverged). Run `47393619910`: Frontend/ShellCheck/Rust PASS; ARM64 package in progress. |
| #98 | UBUS leak-check snapshot | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `5f053de447b6190d7de0873aa7346baa51234f2a` | Draft; based on older #90 ancestry (20/42 diverged). Run `47393635533`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #99 | Pure-Rust telemetry snapshot | `68e5e55cedbcf64ab06436b79174a245dcca2408` | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | Draft; based on older #91 ancestry (27/33 diverged). Typed tag-only projection and AdGuard-copy avoidance implemented. Run `47396673342`: ShellCheck PASS; Frontend/Locale in progress; Rust pending. |
| #100 | API bootstrap snapshot | `ab107d3fbc969070fc43e66385296146f1a6720d` | `5f053de447b6190d7de0873aa7346baa51234f2a` | Draft; based on older #90 ancestry (3/43 diverged). Run `47392969543` passed 4/4, including ARM64 package. |

Previous failures and their corrections:
- #91: rustfmt requested a final newline in `smart_detect.rs`; corrected.
- #93: Clippy rejected one unused `requires_full_json` import; removed. Fuzzer/server-inbounds/Telegram imports are feature-gated.
- #96: rustfmt requested final newlines in `store.rs` and `tg_bot.rs`; corrected.

### Branch inventory and integration

- Current inventory: **54 open PRs / 155 branches**.
- DAG comparisons: #90 vs #82 50/6; #91 vs #82 21/5; #96 vs #82 33/10; #97 vs #90 20/26; #98 vs #90 17/25; #99 vs #91 14/21; #93 vs #84 38/3 (ahead/behind).
- #87/#89/#92 are 32/17/10 ahead and 0 behind current #48; #95 is diverged 15/4 from current #87.
- Some PRs report `mergeable=true`, but branch DAG comparisons still show divergence. Do not merge based on that flag alone.
- No PR merged; no release/package promotion/install; no router, service or Core changes; no new file deletions.


## 2026-12-04 17:50 UTC — latest Light-build and CI checkpoint

- Shared settings constructor now uses a single `runtime_defaults` mode instead of two booleans. Projection mode skips secrets, password hashing and platform/interface discovery; real defaults retain all of them.
- `projection_base()` and `RouterStoreData::empty_base()` have narrow dead-code allowances because their call sites are edition/feature-gated and absent in Light builds. #98's previous Clippy failure was exactly these two intentionally unused methods; current head includes the correction.
- Common `src/store.rs` blob: `f05288a4aaaf60c31eeefa027b85e5a2231732b0` across #90/#91/#96/#97/#98/#99.
- #93's previous rustfmt failure was a missing final newline in `cli_routes.rs`; corrected in the current head.

| PR | Current head | Run | Latest state |
|---|---|---|---|
| #90 | Lazy/narrow CLI snapshots | `5f053de447b6190d7de0873aa7346baa51234f2a` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (60/0). Run `47395217062`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #91 | AdGuard/Smart Detect snapshots | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (27/0). Run `47395344882`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #93 | UBUS CLI extraction | `39250a24a3bead909c7d07fa14b829a194213504` | `7badeca9f72532febdb6f10fec7b0721d190be5b` | Draft; still diverged 52/13 from current #84. Feature fallback helper/import gates corrected. Run `47395048572`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #96 | Telegram/AI Doctor snapshots | `0ab91d78578ffc4b1df38445f972a9e508140c76` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (39/0). Run `47395592676`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #97 | Doctor/Leak/FakeIP snapshots | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `5f053de447b6190d7de0873aa7346baa51234f2a` | Draft; based on older #90 ancestry (24/43 diverged). Run `47393619910`: Frontend/ShellCheck/Rust PASS; ARM64 package in progress. |
| #98 | UBUS leak-check snapshot | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `5f053de447b6190d7de0873aa7346baa51234f2a` | Draft; based on older #90 ancestry (20/42 diverged). Run `47393635533`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #99 | Pure-Rust telemetry snapshot | `68e5e55cedbcf64ab06436b79174a245dcca2408` | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | Draft; based on older #91 ancestry (27/33 diverged). Typed tag-only projection and AdGuard-copy avoidance implemented. Run `47396673342`: ShellCheck PASS; Frontend/Locale in progress; Rust pending. |
| #100 | API bootstrap snapshot | `ab107d3fbc969070fc43e66385296146f1a6720d` | `5f053de447b6190d7de0873aa7346baa51234f2a` | Draft; based on older #90 ancestry (3/43 diverged). Run `47392969543` passed 4/4, including ARM64 package. |

- Repository inventory: 53 open PRs / 155 branches.
- Current branch comparisons: #90/#91/#96 vs #82 = 53/7, 24/6, 37/11; #97/#98 vs #90 = 22/29, 19/28; #99 vs #91 = 17/24; #93 vs #84 = 39/3. #87/#89/#92 remain 32/17/10 ahead and 0 behind #48; #95 remains 15/4 diverged from #87.
- These stacks remain separate and unmerged. Some PRs are marked mergeable despite large divergence; parent-first reconciliation and combined-head CI remain required.
- No router/Core/service changes, no releases, no installs, no merges and no additional file deletions.


## 2026-12-04 17:56 UTC — Rust qualification progress

| PR | Head | Run | Current status |
|---|---|---|---|
| #90 | Lazy/narrow CLI snapshots | `5f053de447b6190d7de0873aa7346baa51234f2a` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (60/0). Run `47395217062`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #91 | AdGuard/Smart Detect snapshots | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (27/0). Run `47395344882`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #93 | UBUS CLI extraction | `39250a24a3bead909c7d07fa14b829a194213504` | `7badeca9f72532febdb6f10fec7b0721d190be5b` | Draft; still diverged 52/13 from current #84. Feature fallback helper/import gates corrected. Run `47395048572`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #96 | Telegram/AI Doctor snapshots | `0ab91d78578ffc4b1df38445f972a9e508140c76` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (39/0). Run `47395592676`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #97 | Doctor/Leak/FakeIP snapshots | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `5f053de447b6190d7de0873aa7346baa51234f2a` | Draft; based on older #90 ancestry (24/43 diverged). Run `47393619910`: Frontend/ShellCheck/Rust PASS; ARM64 package in progress. |
| #98 | UBUS leak-check snapshot | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `5f053de447b6190d7de0873aa7346baa51234f2a` | Draft; based on older #90 ancestry (20/42 diverged). Run `47393635533`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #99 | Pure-Rust telemetry snapshot | `68e5e55cedbcf64ab06436b79174a245dcca2408` | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | Draft; based on older #91 ancestry (27/33 diverged). Typed tag-only projection and AdGuard-copy avoidance implemented. Run `47396673342`: ShellCheck PASS; Frontend/Locale in progress; Rust pending. |
| #100 | API bootstrap snapshot | `ab107d3fbc969070fc43e66385296146f1a6720d` | `5f053de447b6190d7de0873aa7346baa51234f2a` | Draft; based on older #90 ancestry (3/43 diverged). Run `47392969543` passed 4/4, including ARM64 package. |

- #90's preceding rustfmt failure in `ubus_bridge.rs` is corrected in current head.
- #91's preceding rustfmt failure in `smart_detect.rs` is corrected in current head.
- #93's preceding compile failure was caused by missing feature-gated `requires_full_json` imports; current head adds matching MCP feature gates.
- #98's Clippy dead-code failure is corrected with method-local annotations; its Rust checks now pass through cross-target qualification.
- Repository inventory: **53 open PRs / 155 branches**.

Current DAG comparisons: #90/#91/#96 vs #82 = 55/7, 25/6, 38/11; #97/#98 vs #90 = 23/31, 19/30; #99 vs #91 = 19/25; #93 vs #84 = 42/3; #100 vs #90 = 2/31. #87/#89/#92 remain 32/17/10 ahead and 0 behind #48; #95 remains 15/4 diverged from #87.

No merges, releases, package promotions, installations, router/service changes, Core changes or new deletions.

## 2026-12-04 17:56 UTC — current work queue

- #90 current head c56f7df1368fb7647c444464a76b48f86438ab16, run 47392150661: ShellCheck/packager PASS; frontend/locale in progress; Rust pending.
- #91 current head b5d3a246337da62b98fde8585e870dc731754810, run 47392185003: ShellCheck/packager PASS; frontend/locale in progress; Rust pending. The previously qualified artifact belongs to an earlier source SHA and is not transferable.
- #96 current head 9ff35dba93e486e789d1c0038784a4765a1f210e, run 47392200837: ShellCheck/packager PASS; frontend/locale in progress; Rust pending.
- #97 current head 6ad3d3b9f5ee27e637b0f28a156147c7841f59de, run 47391559915: ShellCheck/frontend PASS; Rust unit tests in progress. An earlier head failed a projection-test assertion about outbound_sources; latest result is not yet known.
- #98 latest recorded head 4003163b87b5a43e9482090631c680d4c1fee855, run 47391307191: older Clippy failure on feature-gated projection helpers has been addressed with method-local allowances; final latest-head result still needs confirmation.
- #93 current head 8dde49e9e6cb2d3f1cc6fbcedc3ab9af96a7b943, run 47392295844: exact-head CI running.
- #87/#89/#92/#95 have prior successful code-bearing runs, but their branches advanced afterward. Their current heads require requalification before any promotion.
- #94 has successful run 47378623008 on recorded head 57e0c0a52968476b40d9986d0d59144378c87a49.

No new source deletion was made: no additional orphan is proven safe. No merge, release, package promotion, install, router/Core/service change or deployment. Performance gains remain unquantified until matched device benchmarks.

## 2026-12-04 18:03 UTC — latest exact-head CI

| PR | Current head | Run | State |
|---|---|---|---|
| #90 | Lazy/narrow CLI snapshots | `5f053de447b6190d7de0873aa7346baa51234f2a` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (60/0). Run `47395217062`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #91 | AdGuard/Smart Detect snapshots | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (27/0). Run `47395344882`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #93 | UBUS CLI extraction | `39250a24a3bead909c7d07fa14b829a194213504` | `7badeca9f72532febdb6f10fec7b0721d190be5b` | Draft; still diverged 52/13 from current #84. Feature fallback helper/import gates corrected. Run `47395048572`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #96 | Telegram/AI Doctor snapshots | `0ab91d78578ffc4b1df38445f972a9e508140c76` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (39/0). Run `47395592676`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #97 | Doctor/Leak/FakeIP snapshots | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `5f053de447b6190d7de0873aa7346baa51234f2a` | Draft; based on older #90 ancestry (24/43 diverged). Run `47393619910`: Frontend/ShellCheck/Rust PASS; ARM64 package in progress. |
| #98 | UBUS leak-check snapshot | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `5f053de447b6190d7de0873aa7346baa51234f2a` | Draft; based on older #90 ancestry (20/42 diverged). Run `47393635533`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #99 | Pure-Rust telemetry snapshot | `68e5e55cedbcf64ab06436b79174a245dcca2408` | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | Draft; based on older #91 ancestry (27/33 diverged). Typed tag-only projection and AdGuard-copy avoidance implemented. Run `47396673342`: ShellCheck PASS; Frontend/Locale in progress; Rust pending. |

#87/#89/#92/#95 have successful runs on their code-bearing SHAs; current heads add only generated PO/POT timestamp metadata. No runtime source changed in those follow-up commits. Keep exact source/artifact provenance explicit.

No new source deletion. No merge, release, package promotion, install, router/Core/service change or deployment. Runtime performance remains unmeasured pending same-device A/B.
## 2026-12-04 18:02 UTC — exact-head checkpoint

| PR | Current head | CI run | Observed state |
|---|---|---|---|
| #90 | Lazy/narrow CLI snapshots | `5f053de447b6190d7de0873aa7346baa51234f2a` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (60/0). Run `47395217062`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #91 | AdGuard/Smart Detect snapshots | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (27/0). Run `47395344882`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #93 | UBUS CLI extraction | `39250a24a3bead909c7d07fa14b829a194213504` | `7badeca9f72532febdb6f10fec7b0721d190be5b` | Draft; still diverged 52/13 from current #84. Feature fallback helper/import gates corrected. Run `47395048572`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #96 | Telegram/AI Doctor snapshots | `0ab91d78578ffc4b1df38445f972a9e508140c76` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (39/0). Run `47395592676`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #97 | Doctor/Leak/FakeIP snapshots | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `5f053de447b6190d7de0873aa7346baa51234f2a` | Draft; based on older #90 ancestry (24/43 diverged). Run `47393619910`: Frontend/ShellCheck/Rust PASS; ARM64 package in progress. |
| #98 | UBUS leak-check snapshot | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `5f053de447b6190d7de0873aa7346baa51234f2a` | Draft; based on older #90 ancestry (20/42 diverged). Run `47393635533`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #99 | Pure-Rust telemetry snapshot | `68e5e55cedbcf64ab06436b79174a245dcca2408` | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | Draft; based on older #91 ancestry (27/33 diverged). Typed tag-only projection and AdGuard-copy avoidance implemented. Run `47396673342`: ShellCheck PASS; Frontend/Locale in progress; Rust pending. |

### Verified source changes and branch state

- #90: restored the complete `src/ubus_bridge.rs` tail after the previous run exposed an incomplete file. The latest exact-head file ends with the test/module closers. The current PR diff for that file is 52 additions / 24 deletions; the prior 3,568-line deletion was accidental and is no longer present.
- #93: four explicit CLI child modules contain the extracted handlers. The parent-file removal (3,663 lines) is matched by 3,676 lines added across the child modules; this is intentional code movement, not an orphan deletion. The parent file's final tests and braces are present.
- #99: the telemetry projection reads only the custom-source `tag` field through a small deserialization struct, avoiding a general JSON value tree for that projection.
- Current comparisons: #90 vs its base 57/7 ahead/behind; #93 vs its base 43/3; #99 vs its parent branch 20/26. These stacks remain diverged and require parent-first reconciliation plus combined-head CI.
- Inventory remains 53 open PRs / 155 branches at the latest inventory check.

All listed CI states are point-in-time observations and apply only to the exact SHAs above. No prior successful run or parent PR qualifies a newer head. No merge, release, package promotion, install, router/service write, deployment or Tachyon Core change was performed. No new file deletion was made.

## 2026-12-04 18:20 UTC — current exact-head ledger

| PR | Head | Base | Run | Latest verified state |
|---|---|---|---|---|
| #90 | Lazy/narrow CLI snapshots | `5f053de447b6190d7de0873aa7346baa51234f2a` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (60/0). Run `47395217062`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #91 | AdGuard/Smart Detect snapshots | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (27/0). Run `47395344882`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #93 | UBUS CLI extraction | `39250a24a3bead909c7d07fa14b829a194213504` | `7badeca9f72532febdb6f10fec7b0721d190be5b` | Draft; still diverged 52/13 from current #84. Feature fallback helper/import gates corrected. Run `47395048572`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #96 | Telegram/AI Doctor snapshots | `0ab91d78578ffc4b1df38445f972a9e508140c76` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; synchronized to current #82 (39/0). Run `47395592676`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #97 | Doctor/Leak/FakeIP snapshots | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `5f053de447b6190d7de0873aa7346baa51234f2a` | Draft; based on older #90 ancestry (24/43 diverged). Run `47393619910`: Frontend/ShellCheck/Rust PASS; ARM64 package in progress. |
| #98 | UBUS leak-check snapshot | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `5f053de447b6190d7de0873aa7346baa51234f2a` | Draft; based on older #90 ancestry (20/42 diverged). Run `47393635533`: Frontend/ShellCheck PASS; Rust ARMv6/ARMv7 packaging in progress. |
| #99 | Pure-Rust telemetry snapshot | `68e5e55cedbcf64ab06436b79174a245dcca2408` | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | Draft; based on older #91 ancestry (27/33 diverged). Typed tag-only projection and AdGuard-copy avoidance implemented. Run `47396673342`: ShellCheck PASS; Frontend/Locale in progress; Rust pending. |
| #100 | API bootstrap snapshot | `ab107d3fbc969070fc43e66385296146f1a6720d` | `5f053de447b6190d7de0873aa7346baa51234f2a` | Draft; based on older #90 ancestry (3/43 diverged). Run `47392969543` passed 4/4, including ARM64 package. |

### Current branch constraints

- #90/#91/#96 are aligned with current #82. #93 remains 13 commits behind current #84 and needs parent-first reconciliation after its current CI.
- #97/#98/#100 remain based on an older #90 head; #99 remains based on an older #91 head. Parent-first reconciliation and combined-head CI are mandatory.
- #100's 4/4 run qualifies only its exact current head, not its combined state with current #90.
- #99's formatting failure on head `842bcc4` is stale; current head `68e5e55` has a new run `47396673342`.
- #90's UBUS file remains complete after restoration. No new safe deletion is established.

No merge, release, package promotion, install, router/Core/service write or deployment was performed.

## 2026-12-04 18:21 UTC — latest exact-head Rust progress

- #90 `5f053de447b6190d7de0873aa7346baa51234f2a` / `47395217062`: formatting, Clippy, tests, service-probe prerequisites, musl and MIPS PASS; ARMv6/ARMv7 package running.
- #91 `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` / `47395344882`: same checks PASS; ARMv6/ARMv7 package running.
- #96 `0ab91d78578ffc4b1df38445f972a9e508140c76` / `47395592676`: same checks PASS; ARMv6/ARMv7 package running.
- #99 `68e5e55cedbcf64ab06436b79174a245dcca2408` / `47396673342`: rustfmt PASS after the two-line correction; Clippy running.
- All are still unmerged and unpromoted. No additional file deletion, merge, release, install, router/Core/service change or deployment.
## 2026-12-04 18:21 UTC — latest telemetry and branch-sync checkpoint

### Exact-head CI

| PR | Head | Run | Current state |
|---|---|---|---|
| #82 | `08bd4145664e8329786c709434af3ec4a9731b42` | `47390790507` | 4/4 SUCCESS including ARM64 package |
| #84 | `7badeca9f72532febdb6f10fec7b0721d190be5b` | `47394511412` | Frontend/ShellCheck/Rust PASS; ARM64 package queued |
| #90 | `5f053de447b6190d7de0873aa7346baa51234f2a` | `47395217062` | Frontend/ShellCheck PASS; ARMv6/ARMv7 packaging in progress |
| #91 | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `47395344882` | Frontend/ShellCheck PASS; ARMv6/ARMv7 packaging in progress |
| #93 | `39250a24a3bead909c7d07fa14b829a194213504` | `47395048572` | Frontend/ShellCheck PASS; ARMv6/ARMv7 packaging in progress; Clippy passed after fallback-gate correction |
| #96 | `0ab91d78578ffc4b1df38445f972a9e508140c76` | `47395592676` | Frontend/ShellCheck PASS; ARMv6/ARMv7 packaging in progress |
| #97 | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `47393619910` | Frontend/ShellCheck/Rust PASS; ARM64 package in progress |
| #98 | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `47393635533` | Frontend/ShellCheck PASS; ARMv6/ARMv7 packaging in progress |
| #99 | `50ce05d5b73394408a80fe3027acb0199d556cd4` | `47397367708` | ShellCheck/Packager PASS; Frontend/Locale in progress; Rust pending after dead-adapter cleanup |
| #100 | `ab107d3fbc969070fc43e66385296146f1a6720d` | `47392969543` | 4/4 SUCCESS including ARM64 package |

### New implementation details

- #99's `TelemetryCustomSourceTag` uses Serde to extract only `tag`, avoiding a generic `serde_json::Value` tree and retaining the result as `Option<String>`.
- `TelemetryStoreSnapshot` uses dedicated section/source/balancer/server records rather than cloning the whole store. `from_store_for_tag_display()` deliberately skips `InlineRulesInputSnapshot::from_store()`; the full telemetry path still includes AdGuard inputs.
- The previous #99 run `47396036028` failed only `cargo fmt --all --check`; the reported helper/test formatting was corrected in commit `68e5e55`. New exact-head run `47396673342` is active.
- #93's `requires_full_json` helper is a generic disabled-feature response, not MCP-specific. It is now available in Light builds, and imports are gated by the actual disabled feature predicates (`fuzzer`, `adguard-hosts`, `tg-bot`).

### Parent sync and remaining work

- #84/#90/#91/#96 now include current #82 (`08bd414`) in their ancestry; branch-sync merge commits do not merge any PR.
- #93 remains 52/13 diverged from current #84. #97/#98/#100 remain stale against #90; #99 remains stale against #91. Reconcile child stacks only after parent exact-head CI completes.
- #100 has completed all four CI jobs including ARM64 package. #82 has completed all four jobs. #84's Rust qualification is green; ARM64 package job is queued.
- No additional file deletion, PR merge, release, package promotion, install, router/Core/service change or deployment.

## 2026-12-04 — PR #99 dead-code cleanup

- Current code head 50ce05d5b73394408a80fe3027acb0199d556cd4; run 47397367708 has ShellCheck/Packager PASS, Frontend/Locale in progress, Rust pending.
- Clippy identified two now-unused store-shaped AdGuard telemetry adapters after the caller switched to InlineRulesInputSnapshot. Both adapters were removed; the snapshot entrypoint retains the familiar ingest_core_telemetry_payloads_in name.
- No runtime benchmark yet; no file deletion, merge, package promotion, install or deployment.
## 2026-12-04 18:26 UTC — exact-head CI and cleanup update

| PR | Exact head | CI run | Current result |
|---|---|---|---|
| #84 | `7badeca9f72532febdb6f10fec7b0721d190be5b` | `47394511412` | 4/4 SUCCESS, including ARM64 package |
| #90 | `5f053de447b6190d7de0873aa7346baa51234f2a` | `47395217062` | Frontend/ShellCheck PASS; ARMv6/ARMv7 package qualification running |
| #91 | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `47395344882` | Frontend/ShellCheck PASS; ARMv6/ARMv7 package qualification running |
| #93 | `39250a24a3bead909c7d07fa14b829a194213504` | `47395048572` | Frontend/ShellCheck PASS; ARMv6/ARMv7 package qualification running |
| #96 | `0ab91d78578ffc4b1df38445f972a9e508140c76` | `47395592676` | Frontend/ShellCheck PASS; ARMv6/ARMv7 package qualification running |
| #97 | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `47393619910` | 4/4 SUCCESS, including ARM64 package |
| #98 | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `47393635533` | 4/4 SUCCESS, including ARM64 package |
| #99 | `50ce05d5b73394408a80fe3027acb0199d556cd4` | `47397367708` | ShellCheck/Frontend PASS; Rust Clippy running |
| #100 | `ab107d3fbc969070fc43e66385296146f1a6720d` | `47392969543` | 4/4 SUCCESS; artifact `15873880853` provenance and payload hashes verified |

#97/#98/#100 are green only for their exact older-parent heads; #99's previous Clippy failure is fixed in a new head but not yet requalified. No merge or deployment.


## 2026-12-04 18:30 UTC — diagnostics fix and cleanup split

### Temporary note and latency diagnostics

- PR #83 is now cleanup-only: exact HEAD `3785b40fd671e75efbca6ba7cdb0210cc2ef6aad`; changed-file list contains only `tmp_msg.txt`. Source and test files were restored to the PR base, so this deletion cannot silently carry an unqualified UI change. It remains Draft; no current exact-head run was reported after the cleanup-only reset.
- PR #103 is the actual feature fix, stacked on #82: HEAD `6fa4699bbe57ac9b2cf1c56d587b509445638451`; run `47398290924` is active. ShellCheck/Packager SUCCESS; Frontend CI/Locale running. Previous run `47397848616` failed one test because its fixture included a concrete outbound code and therefore exercised the proxy path rather than the group-latency path; the fixture was corrected.
- PR #103 changes only `runSectionsCheck.ts` and its test file. It preserves the #82 branch's `probeOutboundWithLiveRetry`, 10-second retry, fallback code and verified-latency fallback. It adds the missing Core `reason` to group-latency failures and VPN warnings, while continuing to ignore generic `message` text when no explicit reason is supplied.
- Do not copy the whole `runSectionsCheck.ts` from `main` onto #82: the versions differ, and the main-based draft removed the retry/fallback behavior. PR #102 was closed; PR #103 is the corrected branch-specific implementation.

### Current exact-head qualification snapshot

| PR | Exact head | CI run | Current result |
|---|---|---|---|
| #82 | `08bd4145664e8329786c709434af3ec4a9731b42` | `47390790507` | 4/4 SUCCESS, including qualified ARM64 package |
| #90 | `5f053de447b6190d7de0873aa7346baa51234f2a` | `47395217062` | Rust checks SUCCESS; qualified ARM64 package build running |
| #91 | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `47395344882` | Frontend/ShellCheck SUCCESS; Rust ARM package qualification running |
| #93 | `39250a24a3bead909c7d07fa14b829a194213504` | `47395048572` | Rust checks SUCCESS; qualified ARM64 package build running |
| #96 | `0ab91d78578ffc4b1df38445f972a9e508140c76` | `47395592676` | Frontend/ShellCheck SUCCESS; Rust ARM package qualification running |
| #97 | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `47393619910` | 4/4 SUCCESS; still based on older #90 ancestry (24/43) |
| #98 | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `47393635533` | 4/4 SUCCESS; still based on older #90 ancestry (20/42) |
| #99 | `71294131774f33e499f62b8ef7f7cce769222047` | `47398191864` | ShellCheck/Frontend PASS; Rust Clippy running; #91→#99 diverged 30/33 |
| #100 | `ab107d3fbc969070fc43e66385296146f1a6720d` | `47392969543` | 4/4 SUCCESS; still based on older #90 ancestry |
| #103 | Group/VPN latency failure reasons | `78dd19baf37f24f6ba7e03fc9c9817c25d0dda90` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft; ShellCheck PASS, Frontend/Locale running in run `47398290924`; Rust/package not started. Diagnostics-only UI/tests. |

#97/#98/#100 green runs qualify only their exact older-parent heads; they still require parent-first rebase and combined-head CI. No PR was merged, no package promoted, and no router/Core/service was changed or deployed.


## 2026-12-04 18:35 UTC — exact-head qualification refresh

| PR | Current head | Run | Latest verified state |
|---|---|---|---|
| #90 | `5f053de447b6190d7de0873aa7346baa51234f2a` | `47395217062` | 4/4 SUCCESS including ARM64 package |
| #91 | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `47395344882` | 4/4 SUCCESS including ARM64 package |
| #93 | `39250a24a3bead909c7d07fa14b829a194213504` | `47395048572` | 4/4 SUCCESS including ARM64 package; 13 commits behind #84 |
| #96 | `0ab91d78578ffc4b1df38445f972a9e508140c76` | `47395592676` | 4/4 SUCCESS including ARM64 package |
| #97 | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `47393619910` | 4/4 SUCCESS on older-parent head |
| #98 | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `47393635533` | 4/4 SUCCESS on older-parent head |
| #99 | `f2b44fc193e2a4d602561eb32d81fe6cf20f06de` | `47399220566` | ShellCheck PASS; Frontend running; Rust pending |
| #100 | `ab107d3fbc969070fc43e66385296146f1a6720d` | `47392969543` | 4/4 SUCCESS; artifact hashes verified |
| #103 | `78dd19baf37f24f6ba7e03fc9c9817c25d0dda90` | `47398290924` | ShellCheck PASS; Frontend running; Rust/package pending |

#97/#98/#100 remain based on older #90 ancestry; #99 remains based on older #91. Green exact-head CI does not qualify combined parent/child state. No PR merged, no package promoted, and no deployment.

## 2026-12-04 19:20 UTC — verified continuation checkpoint

Repository: `Joka-kun/tachyon`. Canonical engineering docs remain in branch `docs/project-source-of-truth-20261204` under PR #42 (open, non-Draft, mergeable; not merged).

### Exact-head CI

- #90 head `b0d79e07132e3f937ca3cffb9f388db954648e53`, run `47400565214`: 4/4 SUCCESS.
- #91 head `a94878361b84fc7bdbdaf034598db48d64acafb6`, run `47400725982`: 4/4 SUCCESS.
- #96 head `152bf7fe77f32b03e183742ec966da9914937da5`, run `47400831544`: 4/4 SUCCESS.
- #93 head `39250a24a3bead909c7d07fa14b829a194213504`, run `47395048572`: 4/4 SUCCESS on exact head; parent synchronization remains.
- #97 head `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0`, run `47393619910`: 4/4 SUCCESS on older-parent head only.
- #98 head `8e71835dc22eb2db7c793b5a215704ef00f2db05`, run `47393635533`: 4/4 SUCCESS on older-parent head only.
- #99 current head `6c86535e02a0d2ba39f9f0b1834b5dcea23d9351`, run `47407046163`: ShellCheck/Packager SUCCESS; Frontend/Locale in progress at last inspection; Rust and ARM64 not yet reported.
- #100 head `ab107d3fbc969070fc43e66385296146f1a6720d`, run `47392969543`: 4/4 SUCCESS on older-parent head only; ancestry reconciliation remains.
- #103 head `78dd19baf37f24f6ba7e03fc9c9817c25d0dda90`, run `47398290924`: 4/4 SUCCESS.

### PR #99 recovery and branch state

Run `47402215434` on previous head `619fed312c6cdd62a82f7503ccca2692e3d3053c` failed in Rust compilation because `src/tg_bot.rs` still called five removed store-based telemetry display helpers. Commit `6c86535e02a0d2ba39f9f0b1834b5dcea23d9351` updates both Telegram switch-notification paths to use `telemetry_tag_display_snapshot`, `build_telemetry_tag_display_map_from_snapshot`, and `resolve_telemetry_tag_display_name_from_snapshot`. New run `47407046163` is the current exact-head qualification and remains pending.

Branch comparisons: #84→#90 = 61/0; #90→#91 = 28/0; #90→#96 = 40/0; #91→#99 = 36/103; #96→#99 = 41/120; #90→#99 = 41/80 (ahead/behind). #99 requires parent-first reconciliation with #91 and #96; standalone CI is not sufficient for promotion.

No PR merged, no package promoted, no release/install, and no router/Tachyon Core/service changes or deployment.



## 2026-12-04 19:20 UTC — exact-head refresh and telemetry API correction

- Integration baseline `3820165767c77011d4fcd39957b8ed8322f09f80` remains 90 ahead / 0 behind upstream `2.0`.
- #90 `b0d79e0` / `47400565214`, #91 `a948783` / `47400725982`, #93 `39250a2` / `47395048572`, #96 `152bf7f` / `47400831544` and #100 `ab107d3` / `47392969543`: 4/4 exact-head CI SUCCESS. #97 `156517f` and #98 `8e71835` also have 4/4 success on stale-parent heads.
- #99 previous head `619fed3` / run `47402215434` failed Rust compilation because `src/tg_bot.rs` retained five calls to removed store-shaped telemetry label helpers. Commit `6c86535` migrated the two notification paths to the snapshot factory and snapshot-based map/resolver APIs.
- #99 current run `47407046163` on `6c86535` is in progress. ShellCheck/Packager succeeded; Frontend/Locale is still running; Rust/package jobs have not yet reported. Do not mark the branch qualified.
- Current branch comparisons (ahead/behind): #84→#93 52/13; #90→#97 24/52, #90→#98 20/51, #90→#100 3/52; #91→#99 36/103. #93/#90 overlap in `src/ubus_bridge.rs`; #96/#99 overlap in `src/tg_bot.rs`.
- All PRs remain unmerged. No release, package promotion, install, router/Core/service change, deployment or new source deletion occurred. No quantitative runtime gain is claimed.

## 2026-12-04 19:15 UTC — refreshed CI, branch and workspace evidence

### Exact-head CI refresh

| PR | Recorded exact head | Run | Verified result |
|---|---|---:|---|
| #82 | `08bd4145664e8329786c709434af3ec4a9731b42` | `47390790507` | 4/4 SUCCESS |
| #84 | `7badeca9f72532febdb6f10fec7b0721d190be5b` | `47394511412` | 4/4 SUCCESS |
| #90 | `5f053de447b6190d7de0873aa7346baa51234f2a` | `47395217062` | 4/4 SUCCESS |
| #91 | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `47395344882` | 4/4 SUCCESS |
| #96 | `0ab91d78578ffc4b1df38445f972a9e508140c76` | `47395592676` | 4/4 SUCCESS |
| #93 | `39250a24a3bead909c7d07fa14b829a194213504` | `47395048572` | 4/4 SUCCESS; still 13 commits behind current #84 |
| #97 | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `47393619910` | 4/4 SUCCESS on older #90 ancestry |
| #98 | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `47393635533` | 4/4 SUCCESS on older #90 ancestry |
| #100 | `ab107d3fbc969070fc43e66385296146f1a6720d` | `47392969543` | 4/4 SUCCESS on older #90 ancestry |
| #103 | `78dd19baf37f24f6ba7e03fc9c9817c25d0dda90` | `47398290924` | 4/4 SUCCESS |

These results qualify only the listed exact commits. They do not automatically qualify a later branch head or a combined parent/child stack.

### PR #99 — exact-head reconciliation required

- Rust job in run `47399220566` failed at `cargo fmt --all --check` on `f2b44fc193e2a4d602561eb32d81fe6cf20f06de`. The diff was three extra blank lines in `src/ubus_bridge.rs`; Clippy, tests and packaging were skipped.
- The branch `qualification/product-upstream-pure-rust-telemetry-snapshot-20261204` is now four commits ahead of that failed SHA. Current PR #99 changed-file list: `src/adguard_hosts.rs`, `src/store.rs`, `src/tg_bot.rs`, `src/tg_bot/menus.rs`, `src/ubus_bridge.rs`.
- This does not match the PR body, which still describes a one-file `src/ubus_bridge.rs` change. The current branch HEAD and exact-head CI have not been independently established in this refresh.
- Comparison against PR #96's recorded head is diverged 41 ahead / 50 behind. Do not treat the branch as a synchronized child of #96. Review the current diff and update the PR scope before any rebase or promotion.

### Integration baseline and local workspace

- `integration/product-upstream-20261204` still compares 90 commits ahead / 0 behind upstream `Dushnilin/tachyon:2.0`, base `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Canonical local project registry entry is `VPN` at `/olympus/hermes-data/projects/VPN`. Its source checkout is on legacy `main`, HEAD `0f4e53e3d55ff95dcfc3c67b5c7f485ef00c244a`; `openwrt/ROADMAP.md` and `openwrt/STATUS.md` are modified and 27 untracked files are present. All were preserved untouched.
- Local project index reports `HOLD_INVALID_INDEX_RECEIPT`; the root audit is `CANDIDATE_ROOT_REVIEW_REQUIRED` and not exhaustive. Do not use this local checkout for source writes until admission/index reconciliation is completed.
- The documentation working copy remains the open, unmerged PR #42 branch `docs/project-source-of-truth-20261204`. This refresh added `docs/project/ARCHITECTURE.md` and linked it from `docs/project/README.md`; no runtime files were changed.

### Safety

No PR merge, release, package promotion, install, router configuration change, service interruption, Tachyon Core modification or deployment occurred.


## 2026-12-04 19:23 UTC — PR #99 formatting correction

- PR #99 current head: `c3cc11f2e943ca8cf4e8699e836ca225a7bc8ba6`; exact-head CI run `47407602484` is active. At last inspection, ShellCheck/Packager passed, Frontend/Locale was in progress, and Rust/package jobs had not yet reported.
- Previous exact-head run `47407046163` on `6c86535e02a0d2ba39f9f0b1834b5dcea23d9351` failed only `cargo fmt --all --check` in `src/tg_bot.rs`; commit `c3cc11f2` applies rustfmt's required line wrapping to the two snapshot resolver assignments. This is formatting-only.
- Current branch comparisons (ahead/behind): #90→#91 = 28/0; #90→#96 = 40/0; #91→#99 = 37/103; #96→#99 = 42/120; #90→#99 = 42/80. The #99 stack still needs parent-first reconciliation and combined-head CI.
- #90/#91/#96 remain 4/4 SUCCESS on their recorded exact heads; those results do not qualify the combined #99 stack. No merge, release, package promotion, install, router/Tachyon Core/service change or deployment occurred.

## 2026-12-04 19:25 UTC — PR #99 node-selection optimization

- Current PR #99 head `5ed0ab88fccfab8834033b8f42725e22b6c0b204`; exact-head run `47407906612` is in progress. ShellCheck/Packager passed; Frontend/Locale is running; Rust and package jobs have not yet reported.
- The previous run `47407046163` failed only rustfmt on `6c86535`; `c3cc11f` corrected formatting. The subsequent run `47407602484` was cancelled when the branch advanced to `5ed0ab8`.
- `5ed0ab8` removes a full `RouterStoreData` clone from Telegram `handle_sec_pick` and creates the tag-display projection directly under a read guard. No quantitative speedup is claimed.
- Current comparisons: #91→#99 38/103; #96→#99 43/120 ahead/behind. #99 remains Draft and needs parent-first reconciliation plus combined-head CI.
