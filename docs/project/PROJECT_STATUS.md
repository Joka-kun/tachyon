# Tachyon Fork — project status

Last updated: 2026-12-04 18:18 UTC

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
| #82 | Safe file cleanup | `08bd4145664e8329786c709434af3ec4a9731b42` | `0779925a6abcdf5900e64699ad1b2927b3097468` | Draft. Run `47390790507` passed 4/4, including ARM64 package build. |
| #84 | DNS CLI parser | `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80` | `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` | Draft. Run `47380146614` passed 4/4 on an older base; current #82 to #84 is diverged 7/6. Rebase required. |
| #87 | WDTT/CSQTT parser | `78aad7cced35eed4a287b866cde4dc190d229ad4` | `2f6194e9fb687caed05e97c09a578e4256c9219a` | Draft. Current #48 is an ancestor (32/0); latest commit changes only PO/POT timestamps. Code-bearing run `47386666727` was still running at last check. |
| #88 | Rollback receipts | `a5d8cda3aa373a8b1377f3f687f0c84d67998b74` | `ac373f98776ecded4a16c8befa4e73af9176455c` | Draft; exact current-head CI and full failure-path qualification required. |
| #89 | Geo allocation | `642e206b746e32834ab3239e346b2038c5b45d7a` | `2f6194e9fb687caed05e97c09a578e4256c9219a` | Draft. Current #48 is an ancestor (17/0); latest commit changes only PO/POT timestamps. Code-bearing run `47386686685` was still running at last check. |
| #90 | Lazy/narrow CLI snapshots | `5f053de447b6190d7de0873aa7346baa51234f2a` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft. Run `47395217062`: Frontend/ShellCheck PASS; Rust checks in progress. Now directly based on current #82. |
| #91 | AdGuard/Smart Detect snapshots | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft. Run `47395344882`: Frontend/ShellCheck PASS; Rust checks in progress. Now directly based on current #82. |
| #92 | Incremental HTTP header scan | `27c67d53dfac9fe21003acc64e3298cebb12a1b9` | `2f6194e9fb687caed05e97c09a578e4256c9219a` | Draft. Current #48 is an ancestor (10/0); latest commit changes only PO/POT timestamps. Code-bearing run `47386836135` was in progress at last check. |
| #93 | UBUS CLI extraction | `c62121dfb775ff2f4b3eb58930c24e321affbfbd` | `4bd6a88800eab6c7be5c60465a629decd08e1d06` | Draft. #84→#93 diverged 47/3. Run `47394344802`: ShellCheck PASS; Frontend/Locale running; Rust pending. Explicit feature-gated imports retained. |
| #94 | Duplicate geo extraction | `57e0c0a52968476b40d9986d0d59144378c87a49` | `6fc20c3019956927bb369460edb88ce31cc999f1` | Draft duplicate of geo extraction already present in #39/#89; do not merge separately. |
| #95 | URI dispatcher | `4ced63b0b4260cf7ad05aad452e4a9076df88c9f` | `b96cf3b3e44d007c86165b565decec04cefb0553` | Draft. Current #87 to #95 is diverged 15/4. Explicit imports replaced `use super::*`; code-bearing run `47386479775` was in progress before latest PO/POT-only commit. |
| #96 | Telegram/AI Doctor snapshots | `0ab91d78578ffc4b1df38445f972a9e508140c76` | `08bd4145664e8329786c709434af3ec4a9731b42` | Draft. Run `47395592676`: Frontend/ShellCheck PASS; Rust checks in progress. Now directly based on current #82. |
| #97 | Doctor/Leak/FakeIP snapshots | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `32f02512a21747563db645be098367ffec24384e` | Draft. #90→#97 diverged 24/34. Run `47393619910`: ShellCheck/Frontend PASS; Rust qualification running. Still needs parent rebase. |
| #98 | UBUS leak-check snapshot | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `2e8e91fb11b7ed91929ca5c924dd4f3a7c834b6a` | Draft. #90→#98 diverged 20/33. Run `47393635533`: ShellCheck/Frontend PASS; Rust qualification running. Still needs parent rebase. |
| #99 | Pure-Rust telemetry snapshot | `842bcc4bef589844ae17d9ae5b4ad89fdd28a4e8` | `d38745b49600e9b88c718caaaae4d6425ba86c6a` | Draft. Run `47396036028`: ShellCheck PASS; frontend in progress; Rust pending. Still based on old #91. |
| #100 | API bootstrap snapshot | `ab107d3fbc969070fc43e66385296146f1a6720d` | `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4` | Draft. #90→#100 diverged 3/34. Run `47392969543`: ShellCheck/Frontend PASS; Rust qualification running. |
| #101 | Duplicate inert settings constructor | `d71a5275a5cc429fab60e9fbd324732a2df6abeb` | `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` | Closed; superseded by the shared inert projection base in #90/#91/#96/#99. Do not reopen. |

All PRs remain unmerged. A successful parent/sibling run is not evidence for a newer or combined HEAD.

## Branch graph and blockers

- Parser: #48 → #87 → #95; #89 and #92 are siblings of #87. #87/#89/#92 include current #48 in their ancestry; #95 is stale relative to current #87.
- Cleanup: #80 → #82 → #84. #84 is stale relative to current #82.
- Performance: #82 → #90/#91/#96. Current #82 comparisons are diverged 58/7, 26/6 and 38/11 ahead/behind.
- CLI: #84 → #93 (47/3 diverged from current #84), with overlap in `src/ubus_bridge.rs` against #90.
- Children of performance branches: #90 → #97/#98/#100; #91 → #99. #99 remains diverged 26/33 from current #91; #97/#98/#100 still target earlier #90 ancestry. Reconcile only after each parent qualifies.
- Freeze new promotion branches. Rebase in dependency order, then run combined exact-head CI.

## Router snapshot — read-only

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

- Home Lab VPN working copy: branch `main`, HEAD `0f4e53e3d55ff95dcfc3c67b5c7f485ef00c244a`; tracked edits in `openwrt/ROADMAP.md` and `openwrt/STATUS.md`, 27 untracked entries, index `HOLD_INVALID_INDEX_RECEIPT`.
- Preserve all of it. No `git clean`, bulk deletion, index repair or source write until ownership and manifest are reconciled.

## Constraints

- No Tachyon Core changes; no router configuration changes, service interruption, merge, release, package promotion, install or deployment without explicit authorization.
- No broad cleanup; no deleting generated assets, package inputs, translations, documentation images or referenced modules without source/build/runtime proof.
- No performance claim without reproducible same-device before/after measurement.
- Do not bypass `SERVICE_RUNNING_HOLD` by stopping or restarting services.


## 2026-12-04 17:45 UTC — current implementation and verification

### Shared settings/snapshot base

The six snapshot branches #90/#91/#96/#97/#98/#99 now share `src/store.rs` blob `3b248ac0a56a926c72c060febc6c73f507b774cf`.

- `GlobalSettings::projection_base()` uses `build_default(false, false)`; it avoids runtime credentials, expensive password hashing and platform/interface discovery.
- `GlobalSettings::default()` still uses `build_default(true, true)`; `RouterStoreData::default()` and `factory_defaults()` retain the real runtime defaults.
- The projection test checks empty auth/API secrets and empty platform paths; the default test checks admin identity, credentials, paths and source interfaces.
- The route, Smart Detect, Telegram/AI Doctor, Doctor/Leak/FakeIP, UBUS Leak Check and Pure-Rust telemetry snapshots now use this shared projection-safe construction path.
- No benchmark numbers yet; the change removes avoidable work, but measured latency/CPU/RSS claims remain gated on same-device tests.

### Exact-head CI ledger

| PR | Head | Run | Current result |
|---|---|---|---|
| #90 | `8ef92bf36d326710a1a5f83431d185dd890c2e13` | `47390061834` | ShellCheck PASS; Frontend in progress; Rust pending |
| #91 | `983cc10dca48791a4dc67a79ac8928ee974fc569` | `47390174369` | ShellCheck PASS; Frontend in progress; Rust pending |
| #93 | `6dfc66fd3ede9e2386a1259b1516956622dcfc48` | `47389937763` | ShellCheck PASS; Frontend in progress; Rust pending |
| #96 | `2b1b5e4a503c247c5d8cf01ba9ee11a65ca87ff4` | `47390090561` | ShellCheck PASS; Frontend in progress; Rust pending |
| #97 | `2e0bf6766272fc1c3867da5644851eb06070b87c` | `47390104463` | ShellCheck PASS; Frontend in progress; Rust pending |
| #98 | `b0f70d68b227243eb506e027779c4d2ef7a6bf1c` | `47390121578` | ShellCheck PASS; Frontend in progress; Rust pending |
| #99 | `cc4194e0908666c41478ab0c72617fadfce6f7d9` | `47390134536` | ShellCheck PASS; Frontend in progress; Rust pending |
| #100 | `ed32099e94f5ccc510f579c9741e24cace7b95c4` | `47387932191` | Frontend/ShellCheck/Rust PASS; ARM64 package build in progress |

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
| #90 | `f78c3065e9bf7b259a2cd1825f20fe7a069a969d` | `47391252379` | ShellCheck PASS; Frontend in progress; Rust pending |
| #91 | `30ae2e4247eccd3e033d85d65a3fb7e1c3228910` | `47391267396` | ShellCheck PASS; Frontend in progress; Rust pending |
| #93 | `41958fe6c388968dc43230484b8b4597c87bb513` | `47391013765` | ShellCheck/Frontend PASS; Rust toolchain setup in progress |
| #96 | `15152a51c64921774e9d8549c37d6cb1850a734c` | `47391280384` | ShellCheck PASS; Frontend in progress; Rust pending |
| #97 | `1c6827307aa61946c8cafb670a757fe962ed8022` | `47391295398` | ShellCheck PASS; Frontend in progress; Rust pending |
| #98 | `4003163b87b5a43e9482090631c680d4c1fee855` | `47391307191` | ShellCheck PASS; Frontend in progress; Rust pending |
| #99 | `ba3ff0567f719960cd6e0f5a7aa9d4fa6f30c01b` | `47391323003` | ShellCheck PASS; Frontend in progress; Rust pending |
| #100 | `ed32099e94f5ccc510f579c9741e24cace7b95c4` | `47387932191` | 4/4 SUCCESS including ARM64 package |

- Repository inventory: 53 open PRs / 155 branches.
- Current branch comparisons: #90/#91/#96 vs #82 = 53/7, 24/6, 37/11; #97/#98 vs #90 = 22/29, 19/28; #99 vs #91 = 17/24; #93 vs #84 = 39/3. #87/#89/#92 remain 32/17/10 ahead and 0 behind #48; #95 remains 15/4 diverged from #87.
- These stacks remain separate and unmerged. Some PRs are marked mergeable despite large divergence; parent-first reconciliation and combined-head CI remain required.
- No router/Core/service changes, no releases, no installs, no merges and no additional file deletions.


## 2026-12-04 17:56 UTC — Rust qualification progress

| PR | Head | Run | Current status |
|---|---|---|---|
| #90 | `c56f7df1368fb7647c444464a76b48f86438ab16` | `47392150661` | ShellCheck PASS; Frontend in progress; Rust pending |
| #91 | `b5d3a246337da62b98fde8585e870dc731754810` | `47392185003` | ShellCheck/Frontend PASS; Rust setup/cache in progress |
| #93 | `8dde49e9e6cb2d3f1cc6fbcedc3ab9af96a7b943` | `47392295844` | ShellCheck PASS; Frontend in progress; Rust pending |
| #96 | `9ff35dba93e486e789d1c0038784a4765a1f210e` | `47392200837` | ShellCheck/Frontend PASS; Rust setup/cache in progress |
| #97 | `6ad3d3b9f5ee27e637b0f28a156147c7841f59de` | `47391559915` | rustfmt, Clippy, unit tests, musl and MIPS checks PASS; ARMv6/ARMv7 package in progress |
| #98 | `4003163b87b5a43e9482090631c680d4c1fee855` | `47391307191` | rustfmt, Clippy, unit tests, musl and MIPS checks PASS; ARMv6/ARMv7 package in progress |
| #99 | `bd62975d50901c64aeeb25d65a5ec3d475675016` | `47392367125` | ShellCheck PASS; Frontend in progress; Rust pending |
| #100 | `ed32099e94f5ccc510f579c9741e24cace7b95c4` | `47387932191` | 4/4 SUCCESS including ARM64 package |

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
| #90 | 72e1010d44420bcfb491330e36703924fd37d7d8 | 47393350714 | ShellCheck PASS; frontend in progress; Rust pending. Earlier truncated UBUS test-tail issue restored in e65ec78. |
| #91 | cafabf175b8149fa95de490e403d4f4988c127a7 | 47392537075 | ShellCheck/frontend PASS; Rust unit tests running. |
| #93 | 73ca15adbdc2d101c3d33f016873d97acb547bad | 47393371690 | ShellCheck PASS; frontend in progress. Prior rustfmt import-order failure corrected. |
| #96 | 9ff35dba93e486e789d1c0038784a4765a1f210e | 47392200837 | ShellCheck/frontend PASS; ARMv6/ARMv7 package step running. |
| #97 | 6ad3d3b9f5ee27e637b0f28a156147c7841f59de | 47391559915 | ShellCheck/frontend PASS; ARMv6/ARMv7 package step running. |
| #98 | 4003163b87b5a43e9482090631c680d4c1fee855 | 47391307191 | ShellCheck/frontend PASS; ARMv6/ARMv7 package step running. |
| #99 | 74a88945669fd5434b55782158455ef6934d781a | 47393320060 | ShellCheck PASS; frontend in progress. |

#87/#89/#92/#95 have successful runs on their code-bearing SHAs; current heads add only generated PO/POT timestamp metadata. No runtime source changed in those follow-up commits. Keep exact source/artifact provenance explicit.

No new source deletion. No merge, release, package promotion, install, router/Core/service change or deployment. Runtime performance remains unmeasured pending same-device A/B.
## 2026-12-04 18:02 UTC — exact-head checkpoint

| PR | Current head | CI run | Observed state |
|---|---|---|---|
| #90 | `72e1010d44420bcfb491330e36703924fd37d7d8` | `47393350714` | ShellCheck/packager PASS; frontend setup in progress; Rust pending |
| #91 | `cafabf175b8149fa95de490e403d4f4988c127a7` | `47392537075` | Frontend/ShellCheck PASS; Rust unit tests running |
| #93 | `73ca15adbdc2d101c3d33f016873d97acb547bad` | `47393371690` | ShellCheck PASS; frontend/locale running; Rust pending |
| #96 | `9ff35dba93e486e789d1c0038784a4765a1f210e` | `47392200837` | Frontend/ShellCheck PASS; ARMv6/ARMv7 package qualification running |
| #97 | `6ad3d3b9f5ee27e637b0f28a156147c7841f59de` | `47391559915` | Frontend/ShellCheck PASS; ARMv6/ARMv7 package qualification running |
| #98 | `4003163b87b5a43e9482090631c680d4c1fee855` | `47391307191` | Frontend/ShellCheck PASS; ARMv6/ARMv7 package qualification running |
| #99 | `74a88945669fd5434b55782158455ef6934d781a` | `47393320060` | ShellCheck PASS; frontend/locale running; Rust pending |

### Verified source changes and branch state

- #90: restored the complete `src/ubus_bridge.rs` tail after the previous run exposed an incomplete file. The latest exact-head file ends with the test/module closers. The current PR diff for that file is 52 additions / 24 deletions; the prior 3,568-line deletion was accidental and is no longer present.
- #93: four explicit CLI child modules contain the extracted handlers. The parent-file removal (3,663 lines) is matched by 3,676 lines added across the child modules; this is intentional code movement, not an orphan deletion. The parent file's final tests and braces are present.
- #99: the telemetry projection reads only the custom-source `tag` field through a small deserialization struct, avoiding a general JSON value tree for that projection.
- Current comparisons: #90 vs its base 57/7 ahead/behind; #93 vs its base 43/3; #99 vs its parent branch 20/26. These stacks remain diverged and require parent-first reconciliation plus combined-head CI.
- Inventory remains 53 open PRs / 155 branches at the latest inventory check.

All listed CI states are point-in-time observations and apply only to the exact SHAs above. No prior successful run or parent PR qualifies a newer head. No merge, release, package promotion, install, router/service write, deployment or Tachyon Core change was performed. No new file deletion was made.

## 2026-12-04 18:09 UTC — current exact-head ledger

| PR | Current head | Run | Latest verified state |
|---|---|---|---|
| #90 | `255dd444fd2c55d2616b7b3515fa439f14f487d2` | `47394118859` | ShellCheck/Frontend PASS; Rust qualification running |
| #91 | `cafabf175b8149fa95de490e403d4f4988c127a7` | `47392537075` | ShellCheck/Frontend PASS; Rust qualification running |
| #93 | `c62121dfb775ff2f4b3eb58930c24e321affbfbd` | `47394344802` | ShellCheck PASS; Frontend/Locale running; Rust pending |
| #96 | `9ff35dba93e486e789d1c0038784a4765a1f210e` | `47392200837` | ShellCheck/Frontend PASS; Rust qualification running |
| #97 | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `47393619910` | ShellCheck/Frontend PASS; Rust qualification running |
| #98 | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `47393635533` | ShellCheck/Frontend PASS; Rust qualification running |
| #99 | `74a88945669fd5434b55782158455ef6934d781a` | `47393320060` | ShellCheck/Frontend PASS; Rust qualification running |
| #100 | `ab107d3fbc969070fc43e66385296146f1a6720d` | `47392969543` | ShellCheck/Frontend PASS; Rust qualification running |

### Verified changes and constraints

- #90's complete `src/ubus_bridge.rs` is restored in commit `255dd444fd2c55d2616b7b3515fa439f14f487d2`; current blob is 913,027 bytes / 23,570 lines and the exact-base diff is 51 additions / 23 deletions.
- #93 retains explicit imports and feature gates; its latest head is c62121d and its current run supersedes the cancelled run on the prior head.
- #97/#98 are still stacked on older #90 commits and carry the older store blob; #99 is stacked on an older #91 commit. Do not merge or rebase these while parent exact-head CI is active.
- #99's balancer snapshot copies only the fields required for display/failover and computes member counts separately. It does not clone nested member vectors; an earlier review note was corrected.
- #100's live telemetry JSON serialization still occurs while holding the read guard; benchmark lock duration before calling this a performance improvement.
- No new source deletion is justified by the current reference/build/runtime audit.

All CI states are point-in-time and apply only to the exact SHAs above. No merge, release, package promotion, install, router/Core/service write or deployment was performed.

## 2026-12-04 18:12 UTC — snapshot stack integrity checkpoint

- #82 is 4/4 SUCCESS including ARM64 package qualification.
- #90 current head 2232c180298492a1f652a7be4ea8a0c12a485354 / run 47394676099: ShellCheck PASS, frontend running, Rust pending. The prior 255dd head failed only rustfmt; the current head corrects the version_ok expression.
- #90 src/ubus_bridge.rs is restored to the complete 23,570-line source; the earlier truncated test tail is no longer present. Do not accept the branch until the new exact-head Rust job passes.
- #91 and #96 have passed formatting, Clippy, unit tests, service-probe prerequisites, musl and MIPS; their ARMv6/ARMv7 package builds are running.
- #99 current head 993c27aa63658eb9156e0435c61aa217f0c3f7b2 / run 47394760432 is queued; no current-head qualification yet.
- #101 is closed and superseded; no duplicate constructor branch should be revived.
- Current branch comparisons: #82→#90 58/7; #82→#91 26/6; #82→#96 38/11; #91→#99 20/26; #90→#91 27/58; #90→#96 38/62. Reconcile parent-first and require combined-head CI.
- API run_route_trace and AI Doctor explain_route still use full-store clones. The existing MCP route projection omits settings.proxy_mode and outbound-source metadata consumed by engine reconciliation; extend only after field-level dependency analysis and parity tests.
- No additional safe file deletion, merge, release, package promotion, install, router/Core/service change or deployment. No performance percentage is claimed without same-device A/B.
## 2026-12-04 18:13 UTC — current qualification snapshot

| PR | Head | Latest run | State |
|---|---|---|---|
| #90 | 5f053de447b6190d7de0873aa7346baa51234f2a | 47395217062 | In progress; ShellCheck/Frontend PASS, Rust unit tests running; complete UBUS bridge file verified (23,569 lines). |
| #91 | cafabf175b8149fa95de490e403d4f4988c127a7 | 47392537075 | In progress; prior ShellCheck/Frontend jobs passed, ARM packaging still running. |
| #93 | 39250a24a3bead909c7d07fa14b829a194213504 | 47395048572 | In progress after feature-gating/import-order corrections. |
| #96 | 9ff35dba93e486e789d1c0038784a4765a1f210e | 47392200837 | In progress; prior ShellCheck/Frontend jobs passed, ARM packaging still running. |
| #97 | 156517fdfdb93fea1d32f5c13c0bab04aaf09ea0 | 47393619910 | In progress; prior ShellCheck/Frontend jobs passed, musl checks still running. |
| #98 | 8e71835dc22eb2db7c793b5a215704ef00f2db05 | 47393635533 | In progress; prior ShellCheck/Frontend jobs passed, musl checks still running. |
| #99 | 842bcc4bef589844ae17d9ae5b4ad89fdd28a4e8 | 47396036028 | Pending; latest formatting-only follow-up after exact-head rustfmt failure. |
| #100 | ab107d3fbc969070fc43e66385296146f1a6720d | 47392969543 | SUCCESS; all four jobs passed on exact head ab107d3. |

All rows remain open/Draft and are not merge approvals. Do not reconcile child branches before parent-first CI and combined-head checks. No new source deletions, merges, releases, installs or router/Core/service changes.


## 2026-12-04 18:13 UTC — latest exact-head status

| PR | Head | Run | Latest state |
|---|---|---|---|
| #90 | `5f053de447b6190d7de0873aa7346baa51234f2a` | `47395217062` | ShellCheck PASS; Frontend/Locale running; Rust pending |
| #91 | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | `47395344882` | ShellCheck PASS; Frontend/Locale running; Rust pending |
| #93 | `39250a24a3bead909c7d07fa14b829a194213504` | `47395048572` | ShellCheck/Frontend PASS; Rust Clippy running |
| #96 | `9ff35dba93e486e789d1c0038784a4765a1f210e` | `47392200837` | ShellCheck/Frontend/Rust PASS; ARM64 package running |
| #97 | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | `47393619910` | ShellCheck/Frontend PASS; ARMv6/ARMv7 package running |
| #98 | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | `47393635533` | ShellCheck/Frontend PASS; ARMv6/ARMv7 package running |
| #99 | `54359f4e66438e71a36711d69d2e925678feaf9c` | `47395310835` | ShellCheck PASS; Frontend/Locale running; Rust pending |
| #100 | `ab107d3fbc969070fc43e66385296146f1a6720d` | `47392969543` | ShellCheck/Frontend/Rust PASS; ARM64 package running |

- #90 and #91 have merged the current cleanup parent #82 (`08bd414`) into their branch history; the merge commits are tree-neutral. Current #82 comparisons: #90 60/0, #91 27/0.
- Current branch comparisons: #82→#96 39/0; #90→#97 24/43; #90→#98 20/42; #91→#99 24/33; #90→#100 3/43; #84→#93 52/13.
- #93 is not yet reconciled with current #84. #97/#98/#100 are based on older #90 commits; #99 is based on an older #91 commit. Rebase children only after parent exact-head CI passes.
- #96 and #100 have passed Rust checks on their current heads; package qualification is still running. This is not a completed release/package promotion.
- #99 latest commit is formatting-only for the telemetry snapshot test. #93's feature fallback imports are now gated by the call-site feature predicates.

No additional file deletion, merge, release, package promotion, install, router/Core/service change or deployment.

## 2026-12-04 18:18 UTC — current parent-aligned snapshot queue

| PR | Head | Base | Run | Latest evidence |
|---|---|---|---|---|
| #82 | `08bd4145664e8329786c709434af3ec4a9731b42` | `0779925a6abcdf5900e64699ad1b2927b3097468` | `47390790507` | 4/4 SUCCESS including ARM64 package |
| #90 | `5f053de447b6190d7de0873aa7346baa51234f2a` | #82 head | `47395217062` | Frontend/ShellCheck PASS; Rust checks in progress |
| #91 | `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` | #82 head | `47395344882` | Frontend/ShellCheck PASS; Rust checks in progress |
| #96 | `0ab91d78578ffc4b1df38445f972a9e508140c76` | #82 head | `47395592676` | Frontend/ShellCheck PASS; Rust checks in progress |
| #99 | `842bcc4bef589844ae17d9ae5b4ad89fdd28a4e8` | old #91 head | `47396036028` | ShellCheck PASS; frontend in progress; Rust pending |

- #90 src/ubus_bridge.rs is complete at 23,569 lines; the prior truncated test tail is restored. The current head's exact CI is still required.
- #101 is closed and superseded; no duplicate constructor branch should be reopened.
- #90/#91/#96 are no longer behind #82. #99 still requires parent-first reconciliation onto current #91 after #91 CI passes.
- REST route-trace and AI Doctor still retain full-store clones until the matcher projection is extended with all engine-path inputs and parity tests.
- No further file deletion is justified. No merge, release, package promotion, install, router/Core/service change or deployment.