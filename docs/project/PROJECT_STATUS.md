# Tachyon Fork — project status

Last updated: 2026-12-04 17:26 UTC

## Repository and documentation source of truth

- Fork: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`. Rust integration baseline: `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80` (90 ahead / 0 behind upstream at the recorded baseline). Upstream `2.0` mirror: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Default `main` is the historical ucode line; do not use it as the Rust 2.0 integration base. `product` is a separate diverged line.
- Canonical engineering documents live in PR #42 on `docs/project-source-of-truth-20261204`. PR #42 is open and unmerged; keep updating this branch rather than parallel copies.

## Architecture facts and invariants

- One Tachyon control-plane daemon plus separate Tachyon Core. No microservices, second supervisor or parallel store.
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

| PR | Current head | Base head | State and latest evidence |
|---|---|---|---|
| #47 package provenance | `22a14801cf7836d035084f6a327c310b3546d3f8` | `3820165767c77011d4fcd39957b8ed8322f09f80` | Draft. Artifact payload/source binding remains an independent release gate. |
| #48 MASQUE module | `2f6194e9fb687caed05e97c09a578e4256c9219a` | `0c3c692ccdfecd57941c09895a49e2955e0d82de` | Open, Ready for review. Earlier run `47352624272` passed 4/4; artifact not accepted as deployment evidence. Current head includes later CI/frontend commits and needs exact-head qualification. |
| #80 remove stale `.lmo` | `0779925a6abcdf5900e64699ad1b2927b3097468` | `0d6221e95f59684df4cc1efeb8fafbc35589a487` | Draft. Run `47375805717` passed 4/4. |
| #82 safe file cleanup | `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` | `0779925a6abcdf5900e64699ad1b2927b3097468` | Draft, aligned on #80. Run `47379867917` completed 4/4 SUCCESS including ARM64 package qualification. |
| #84 DNS CLI parser | `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80` | `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` | Draft, aligned on #82. Run `47380146614` completed 4/4 SUCCESS including ARM64 package qualification. |
| #87 WDTT/CSQTT parser | `73374c9044e212bce658ac250e4bd66333189e12` | `2f6194e9fb687caed05e97c09a578e4256c9219a` | Draft, rebased and mergeable. Previous run `47377349206` passed 4/4 before rebase; exact post-rebase CI still pending. |
| #88 rollback receipts | `a5d8cda3aa373a8b1377f3f687f0c84d67998b74` | `ac373f98776ecded4a16c8befa4e73af9176455c` | Draft; run `47379344906` 4/4 SUCCESS. Artifact `15864386839` verified: source/tested-source ancestry is exact, APK/IPK payload hashes match build-info and each other; no install/deployment. |
| #89 geo allocation | `18faf25e14d26c6e874a772758a2366f6a4a3e3c` | `2f6194e9fb687caed05e97c09a578e4256c9219a` | Draft, rebased and mergeable. Previous run `47376023912` passed 4/4 before rebase; exact post-rebase CI still pending. |
| #90 JSON copies / lock duration | `59ae7d8f7050933f58ea5a3595207a67c164a7cb` | #82 head `6fc20c3019956927bb369460edb88ce31cc999f1` | Draft; current run `47386300865` in progress. Previous head `96d2a1b` passed 4/4 including qualified ARM64 package. New CLI dispatch gates full snapshots by command class; exact-head CI pending. Not merged or deployed. |
| #91 AdGuard / Smart Detect snapshots | `d38745b49600e9b88c718caaaae4d6425ba86c6a` | #82 head `6fc20c3019956927bb369460edb88ce31cc999f1` | Draft; exact-head run `47380505668` completed SUCCESS 4/4, including ARMv6/ARMv7 and qualified ARM64 package/ELF artifact. Not merged or deployed. |
| #92 incremental HTTP header scan | `6dd96d2b5afd108859d289fd3056e42ea453bee2` | MASQUE parent `2f6194e9fb687caed05e97c09a578e4256c9219a` | Draft, rebased/mergeable on current MASQUE parent. Previous code SHA `bfa5038b6ea8a29cf37fe69e84d954e99a8f59f7` passed 4/4 including ARM64; current merged-base head has no CI run yet. Requalify. |
| #93 UBUS CLI extraction | `1277aff18d3b9aca2a117c6deb252e105a76fe69` | older #84 head `4bd6a88800eab6c7be5c60465a629decd08e1d06` | Draft; run `47383478547` active after explicit-import and rustfmt fixes; exact-head result pending. Rebase on current #84 and review behavior parity. |
| #94 duplicate geo extraction | `57e0c0a52968476b40d9986d0d59144378c87a49` | #82 head `6fc20c3019956927bb369460edb88ce31cc999f1` | Draft duplicate of #39; exact-head run `47378623008` SUCCESS. Do not merge separately; #89 contains the optimized geo implementation. |
| #95 URI dispatcher | `dae4be747299d3c0c21c5daa644275e13137724b` | WDTT parent `b96cf3b3e44d007c86165b565decec04cefb0553` | Draft, rebased on WDTT parent; current head is generated `[skip ci]` locale child of code-bearing merge `b1fced2376f755de34d0decda0d3a13cfe7f3f6e`. No CI on the rebased code-bearing merge yet. |
| #96 Telegram / AI Doctor snapshots | `9cd4d517a9f1cbb6ac46fc9c467a82449f131d41` | #82 head `6fc20c3019956927bb369460edb88ce31cc999f1` | Draft; run `47386186751` in progress. Previous run `47384246940` failed 1/778 on a default-generated admin hash; latest projection clears default credentials and copies only observer inputs. Exact-head qualification pending. |
| #97 Doctor/Leak/FakeIP snapshots | `1653da44c5307135c90e322ae0ef73259e7854b5` | older #90 ancestry `32f02512a21747563db645be098367ffec24384e` | Draft; run `47384471544` active. ShellCheck passed, Frontend/Locale in progress. Projection preserves selective-TProxy inputs and referenced condition matcher emptiness; base is stale relative to #90 `96d2a1b`, so rebase before combined qualification. |
| #98 UBUS leak-check snapshot | `238a1ab33fc09a3054965099ba3df64b73d94bdd` | #90 ancestry `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4` | Draft; run `47384915573` in progress after `empty_base()` route fix and borrowed DNS address. #90 has since advanced to `59ae7d8`; verify/reconcile parent before combined qualification. |
| #99 Pure-Rust telemetry snapshot | `93c7b3ae49cbe102179155ce02978fb3333435e2` | #91 current head `d38745b49600e9b88c718caaaae4d6425ba86c6a` | Draft; stacked on #91. Run `47385107209` active. Follow-up narrows balancers to fields plus member counts and adds failover output-parity coverage; Rust/target/package gates pending. Custom JSON still has a Value/serialize/parse round trip. |

All PRs above remain unmerged. A successful parent/sibling run is not evidence for a newer or combined HEAD.

## Branch DAG and integration blockers

- Cleanup: #80 → #82 → #84 is aligned. #93 is based on an older #84 commit; current #84 vs #93 comparison is diverged 15/3.
- Parser: #48 → #87 → #95, with #89 and #92 as siblings of #87. #87 and #89 are rebased onto current #48 and mergeable, but their previous green runs predate the rebase. #92 is now rebased onto #48 and has a fresh CI run in progress. #95 remains based on the old #87 head.
- Performance: #90/#91/#96 are siblings based on old #82 head `6fc20c3019956927bb369460edb88ce31cc999f1`; current #82 head is `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d`. Comparisons are 28/2, 5/2 and 4/2 ahead/behind.
- Latest repository inventory: 52 open PRs and 153 branches. Freeze new PR/branch creation; prioritize rebase, duplicate removal and exact-head CI on existing stacks.
- Freeze new promotion branches until these stacks are reconciled. Rebase/base changes require fresh combined exact-head CI.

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

## Pure-Rust telemetry snapshot follow-up — PR #99

- Draft PR #99 is stacked on qualified #91 head `d38745b49600e9b88c718caaaae4d6425ba86c6a`; exact head `4a634c1f77b3ef432ccf01c70d39284f793fcc14`.
- One-file change `src/ubus_bridge.rs`: replaces a full store clone in Pure-Rust Core telemetry aggregation with a purpose-built partial RouterStoreData snapshot. It preserves tag/section/balancer/server display resolution and AdGuard inline rules while omitting credentials, subscription URLs, passwords and unrelated store state.
- Snapshot uses side-effect-free `RouterStoreData::empty_base()`; no legacy migration/file import.
- Exact-head CI run `47383145877` pending. PR is Draft, unmerged and undeployed.

## Performance work — 2026-12-04 17:20 UTC

| PR | Scope | Current exact-head status |
|---|---|---|
| #90 | MCP borrowed JSON, route-only snapshot, in-place redaction, API lock boundaries | Head 38c54c1b5e8509a2f3a96b36f8260504a102bf03; run 47384778748: ShellCheck PASS, Frontend in progress. Previous head 96d2a1b passed 4/4 incl. ARM64 package |
| #91 | AdGuard/DNS telemetry and Smart Detect narrow snapshots | Head d38745b49600e9b88c718caaaae4d6425ba86c6a; run 47380505668 4/4 SUCCESS incl. ARM64 package |
| #96 | Telegram observer + AI Doctor narrow snapshots | Head 66d4f149aca4712ca91a38f176f7949bd0a80e11; run 47384246940: Frontend/ShellCheck PASS, Rust unit tests running |
| #97 | Local Doctor, Leak Check, FakeIP Probe, AI Doctor snapshots | Head 1653da44c5307135c90e322ae0ef73259e7854b5; run 47384471544: Frontend/ShellCheck PASS, Clippy running |
| #98 | UBUS leak-check snapshot | Head 238a1ab33fc09a3054965099ba3df64b73d94bdd; run 47384915573 active; stacked on #90 |
| #100 | GET /api/bootstrap snapshot | Head `ed32099e94f5ccc510f579c9741e24cace7b95c4`; run `47387932191` active after prior head `1b366061` passed 4/4 incl. ARM64. Current commit adds YACD/GitHub credential redaction tests. |

- #91 is the first current performance PR with all four gates green. #90 previous head also passed 4/4, but current head added a test-only assertion change and must be requalified.
- #94 closed as duplicate; use the canonical #39 → #48 → #89 geo line. #39 CI success is not sufficient for promotion while its APK/IPK build-info hash mismatch remains unresolved.
- #99 is a parallel Pure-Rust telemetry snapshot stacked on #91 and touches ubus_bridge.rs; combine it with #98 carefully before a final integration build.
- All listed changes remain Draft/unmerged/undeployed. No quantitative speedup claim without same-device measurements.


## Latest exact-head checkpoint — 2026-12-04 17:26 UTC

| PR | Current head | Base / dependency | Exact-head CI and status |
|---|---|---|---|
| #48 | `c0cdf9043e2e9a23fead40bf3171898608cdf684` | portable-atomic parent | No push/PR workflow run found for this exact SHA in the checked event queries; parent qualification required. |
| #82 | `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` | #80 | Earlier run `47379867917` passed 4/4; later `47386259340` was cancelled. |
| #84 | `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80` | #82 | Run `47380146614` passed 4/4. |
| #87 | `994f8ca282776d320fb8c46242140e57c4d25469` | old #48 head `2f6194e` | Diverged 30/2 from current #48; no exact-head run observed. |
| #89 | `bdb01958c28214b8066365a7f00f7f4f63900393` | old #48 head `2f6194e` | Diverged 15/2 from current #48; no exact-head run observed. |
| #90 | `59ae7d8f7050933f58ea5a3595207a67c164a7cb` | old #82 head `6fc20c3` | Run `47386300865` active; ShellCheck PASS, Frontend running. Diverged 32/2 from current #82. |
| #91 | `d38745b49600e9b88c718caaaae4d6425ba86c6a` | old #82 head `6fc20c3` | Run `47380505668` passed 4/4 including ARM64 package. Diverged 5/2 from current #82. |
| #92 | `6dd96d2b5afd108859d289fd3056e42ea453bee2` | old #48 head `2f6194e` | Diverged 8/2 from current #48; no exact-head run observed. |
| #93 | `bab036282b44f91c2fc7b544f100be1d42812557` | old #84 head `4bd6a88` | Run `47385576041` failed only rustfmt after imports were resolved; formatted current head has pending run `47386212327`. Diverged 23/3 from current #84. |
| #95 | `2f9186000c51417aaa5e28dd2e7eddc88052509b` | #87 current head | Ahead 14 / behind 0 of current #87; no exact-head CI observed. |
| #96 | `2f1272095d7ef6dfb378943afc27d6708e86631a` | old #82 head `6fc20c3` | Run `47386567342` pending; current PR unmergeable and diverged 16/2 from #82. |
| #97 | `2771f88a14df3169753f41c259b1f38e49892256` | old #90 ancestry | Run `47387697758`: ShellCheck PASS, Frontend/Locale running. Three diagnostic settings snapshots now use `GlobalSettings::empty_base()`; exact-head Rust/package gates pending. |
| #98 | `238a1ab33fc09a3054965099ba3df64b73d94bdd` | old #90 ancestry | Run `47384915573` active at ARMv6/ARMv7 package build; diverged 7/3 from current #90. |
| #99 | `93c7b3ae49cbe102179155ce02978fb3333435e2` | #91 current head | Run `47385107209` active at ARMv6/ARMv7 package build; ahead 4 / behind 0 of #91. |
| #100 | `1b36606102c7de6355437aea7aa386210bdbc8da` | old #90 head | Run `47383839721` active at ARMv6/ARMv7 package build; only `src/api.rs` changed. |

- PR #94 is closed as a duplicate of the canonical geo implementation; do not reopen it.
- PR #100's memory reduction has a lock-duration tradeoff: serialization of the complete bootstrap store/live payload now occurs under read guards. Benchmark read-lock hold time, writer wait and peak RSS before claiming a latency improvement.
- No merge, release, install, package promotion, router mutation or service interruption was performed. No additional file deletion was justified by source/build/runtime evidence.


## Latest continuation checkpoint — 2026-12-04 17:28 UTC

| PR | Current code/head | Exact-head CI / qualification |
|---|---|---|
| #90 | `c6be4fad770476d2c34b30fd1859e00fd25610eb` | Run `47386964445` pending. Previous head `96d2a1b` passed 4/4 including ARM64; current head adds inert credential-free settings and deferred CLI snapshots, so it needs fresh qualification. |
| #91 | `d38745b49600e9b88c718caaaae4d6425ba86c6a` | Run `47380505668` 4/4 SUCCESS including ARM64. Artifact `15866995645` independently verified: source/tested SHA exact; APK/IPK binary payloads identical, 5,162,472 bytes, SHA256 `cc104995a8ac41cf082b3e8bc35c43a9b7db5893f69d2eafd91a3b07400a9a51`. |
| #87 | Code SHA `2b8cc935acc8fe8c9bb350de61a3606a03fce0a4`; branch head `994f8ca` is generated locales only | Run `47384013322` on code SHA: ShellCheck/Frontend PASS; Rust/cross-target/package checks pending after branch update. |
| #93 | `bab036282b44f91c2fc7b544f100be1d42812557` | Explicit imports completed; missing imports and rustfmt wrapping corrected. Run `47386212327` pending. |
| #95 | Code SHA `b1fced2376f755de34d0decda0d3a13cfe7f3f6e`; branch head `dae4be7` is generated locales only | Run `47384308903`: ShellCheck/Frontend PASS; Rust/ARM package gates pending. |
| #96 | `47e075e7ca32874692b43bf57bc311e033462d03` | Run `47387082190` pending after inert credential-free observer projection and removal of LAN-interface discovery from empty-base settings. |
| #97 | `1653da44c5307135c90e322ae0ef73259e7854b5` | Run `47384471544` active; selective-TProxy and referenced FakeIP condition inputs preserved. |
| #98 | `238a1ab33fc09a3054965099ba3df64b73d94bdd` | Run `47384915573` active; rebased onto an older #90 head, so another base reconciliation is required. |
| #99 | `93c7b3ae49cbe102179155ce02978fb3333435e2` | Run `47385107209` active; stacked on qualified #91. |
| #100 | `1b36606102c7de6355437aea7aa386210bdbc8da` | Run `47383839721` active; based on an older #90 head. |
| #94 | Closed | Duplicate geo extraction; canonical implementation is in #39/#89. |

All active PRs remain Draft. No merge, release or router deployment has occurred.


## Follow-up status — 2026-12-04

| PR | Latest head | Latest exact-head CI |
|---|---|---|
| #90 | `1d50cfb72b5eb7e5cfb165d7ef08068b841d65f8` | `47388446721` queued; prior `47387684122` failed formatting only. |
| #93 | `79e9699471e939d3cf823eba63c9c881663928d8` | `47388440761` pending after feature-gated explicit imports. |
| #96 | `94ff86a29607841047f9e948baf2807e1c6857de` | `47388640329` active; previous formatting-only issue corrected. |
| #97 | `9a009847cee28ca0df7964350963b47cfbacc28e` | `47388393386` active after formatting correction. |
| #98 | `a790daa3a7d937fdf0b9407293969824c28cbc8e` | `47388491973` active after formatting correction; base reconciliation remains. |

These are Draft component branches. Earlier green runs do not qualify newer heads.


## Latest head correction — 2026-12-04

| PR | Latest head | CI |
|---|---|---|
| #90 | `21d3441c234a32f4d1d501a4d541d692c6959dee` | `47388789767` in progress. Projection settings now share `build_default(false, false)`; real defaults use `build_default(true, true)`. |
| #93 | `79e9699471e939d3cf823eba63c9c881663928d8` | `47388440761` pending after feature-gated explicit imports. |
| #96 | `94ff86a29607841047f9e948baf2807e1c6857de` | `47388640329` active. |
| #97 | `9a009847cee28ca0df7964350963b47cfbacc28e` | `47388393386` active. |
| #98 | `a790daa3a7d937fdf0b9407293969824c28cbc8e` | `47388491973` active. |



## 2026-12-04 17:38 UTC — telemetry and bootstrap security refresh

| PR | Current head | Exact-head CI | Integration note |
|---|---|---|---|
| #90 | `cd7a817a45c5f2cfa37863be69f195b7219b8474` | `47388689280` active | Latest dispatcher/snapshot changes; previous formatting-only failures corrected. Still based on old #82. |
| #93 | `b9732b3fd8d0d67956bda3bf17da706144538fb9` | `47388530340` active | Feature-gated imports fixed; still based on old #84. |
| #96 | `6e9970fd03fe81610dc5ddeaf6261b7efae6f343` | `47388718369` pending | Extra blank line in `store.rs` fixed; still based on old #82. |
| #97 | `9a009847cee28ca0df7964350963b47cfbacc28e` | `47388393386` active | Uses `GlobalSettings::empty_base()` for all three diagnostic projections; regression assertions added. |
| #98 | `bf3b141ff5e61347b56f7d5ace64a26248e699cb` | `47389010190` pending | Latest UBUS leak-check snapshot; based on old #90 and currently unmergeable. |
| #99 | `f2bba959113f5d1b579358c455771da53ea88514` | `47388919514` active | Pure-Rust telemetry snapshot stacked on #91; balancer member-count projection and parity test retained. |
| #100 | `ed32099e94f5ccc510f579c9741e24cace7b95c4` | `47387932191` active | `/api/bootstrap` memory reduction plus YACD/GitHub credential redaction; based on old #90 and currently unmergeable. |

- #100's predecessor passed all four CI gates; current head adds coverage for `yacd_secret_key` and `github_token`, which the original bootstrap redactor omitted. The new exact-head run remains in progress.
- No merges, releases, installs, package promotion or router/service changes.


- **#90 latest:** `9f30bdc4321d77e0999391e4aab5505c886ddaae`; run `47389074838` active. This is a formatting-only child of the projection-base refactor; exact-head gates remain pending.
