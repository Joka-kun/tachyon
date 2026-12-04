# ROADMAP — Tachyon Fork

Last updated: 2026-12-04 17:26 UTC

> Актуальный план действий. Полные SHA, CI run IDs, source-level доказательства и история решений находятся в `PROJECT_STATUS.md` и `ENGINEERING_NOTES.md`. Историю запросов здесь не дублировать.

## Baseline

- Fork: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`. Rust integration baseline: `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80` (90 ahead / 0 behind upstream at recorded baseline). Upstream `2.0` mirror: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`. Default `main` is the historical ucode line.
- Target shape: one Tachyon control-plane daemon plus separate upstream Tachyon Core. Reuse OpenWrt `procd`, UCI and ubus; retain Entware init. No microservices or parallel control plane.
- Canonical docs are maintained on `docs/project-source-of-truth-20261204` in PR #42 until merged. Update this roadmap and project status on every continuation.

## P0 — reconcile existing branches and qualify one integration line

### 1. Parser/config-generation stack

- #48 is the MASQUE extraction parent, current head `5fe781b6a37c2c935120c6f05fab5d1017752666`. Run `47383046180`: ShellCheck/Frontend SUCCESS; Rust job is still building/packaging ARMv6/ARMv7. Earlier artifact provenance warning remains; no deployment evidence.
- #87 (WDTT/CSQTT) head `73374c9044e212bce658ac250e4bd66333189e12` still uses old #48 base `2f6194e9fb687caed05e97c09a578e4256c9219a`; current #48 is `5fe781b6a37c2c935120c6f05fab5d1017752666`. DAG comparison: 28 ahead / 1 behind. Run `47377349206` passed before the rebase; no post-rebase exact-head run. Sync the one base-only commit and rerun.
- #89 head `18faf25e14d26c6e874a772758a2366f6a4a3e3c` and #92 head `bd17f90c2da59ce77a6f7258b007b5c89d77db63` still use old #48 base `2f6194e9`; current #48 is `5fe781b6`. DAG comparisons: #89 13/1 and #92 5/1 ahead/behind. #89 has no current-head run; #92 run `47383228361` has ShellCheck/Frontend PASS but Rust/ARM64 jobs were cancelled. Rebase both onto current #48 and rerun.
- #92 has now been rebased onto current #48: head `bd17f90c2da59ce77a6f7258b007b5c89d77db63`, ahead 5 / behind 0, mergeable. New run `47383228361`: Frontend/ShellCheck PASS; Rust unit tests in progress. Do not rely on the earlier pre-rebase run `47376015091`.
- #95 (URI dispatcher) remains based on old #87 head `b96cf3b3e44d007c86165b565decec04cefb0553`; current #87 is `73374c9044e212bce658ac250e4bd66333189e12`, so the branches are diverged 9/4 and #95 is unmergeable. Code commit `50452c48c26e2d2c3639e6d8e97269e3693c66be` replaces `use super::*` with explicit imports; current branch head `5b84c2fded32477e29064376ed56e193a50ce4c9` is a generated PO/POT-only child. No current-head CI run; rebase after #87 exact-head qualification.

### 2. Performance/snapshot stack

- #90, #91 and #96 are siblings based on old cleanup head `6fc20c3019956927bb369460edb88ce31cc999f1`; current #82 head is `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d`. Comparisons are diverged: #90 28/2, #91 5/2, #96 4/2 ahead/behind. Reconcile onto current #82 before promotion.
- #90 current head `59ae7d8f7050933f58ea5a3595207a67c164a7cb`; run `47386300865` is in progress. Previous head `96d2a1b` passed 4/4 including qualified ARM64 package. New CLI dispatch avoids full store/live snapshots for DNS/Fuzzer commands, uses store-only state for components and a two-field live projection for early commands; only route/state commands clone full LiveTelemetry. Route projections use `RouterStoreData::empty_base()`. The PR remains based on old #82 and needs branch reconciliation before promotion.
- #91 current head `d38745b49600e9b88c718caaaae4d6425ba86c6a`; run `47380505668` completed 4/4 SUCCESS, including ARM64 package qualification. Smart Detect projections use `empty_base()` instead of side-effectful `Default`.
- #96 current head `9cd4d517a9f1cbb6ac46fc9c467a82449f131d41`; run `47386186751` is in progress. Previous run `47384246940` failed 1/778 because a settings default populated `admin_pass_hash`; the latest snapshot starts from `RouterStoreData::empty_base()`, clears default-generated credential fields and copies only observer inputs. Telegram observer uses a typed notification projection; review lock duration after exact-head CI.
- #97 Doctor/Leak/FakeIP snapshots: current head `7f3d183c8cfa01fb9d68b40855a0fa06739770cd`. DAG comparison against current #90 head `96d2a1b` is 6 ahead / 0 behind, so the parent fix is now included despite stale PR base metadata. Run `47383632725`: ShellCheck SUCCESS, Frontend in progress; Rust/package jobs not yet complete. Latest commit fixes rustfmt in the new condition-snapshot test. Selective-TProxy inputs and referenced-condition matcher emptiness are preserved.
- #98 UBUS leak-check snapshot: current head `238a1ab33fc09a3054965099ba3df64b73d94bdd`; run `47384915573` is in progress after the branch added the route `empty_base()` correction and the borrowed first-DNS-address helper. Earlier run `47381941389` failed the inherited route-snapshot test before that correction. Verify the branch is based on the latest #90 head `59ae7d8` before combined qualification; it must also inherit the CLI dispatch snapshot-gating change.
- #99 Pure-Rust Core telemetry projection: current head `93c7b3ae49cbe102179155ce02978fb3333435e2`, stacked on #91 head `d38745b49600e9b88c718caaaae4d6425ba86c6a`. Previous run `47383145877` failed rustfmt only; `80949cf` fixed formatting. Follow-up commit `93c7b3a` replaces full balancer-config clones with `id`/`enabled`/`name`/`balancer_type`/`mode` plus a compact member-count map, and adds failover-output parity tests. New run `47385107209` is active. Remaining review: custom JSON is parsed into a Value tree, serialized to a tag-only string, then parsed again for the tag map; measure lock duration before optimizing this path further.
- All active snapshot PRs remain Draft. Structural copy/lock reductions are not numeric performance claims; require same-device before/after benchmarks after exact-head and combined-base qualification.

### 3. Cleanup and CLI stack

- Cleanup chain is aligned: #80 head `0779925a6abcdf5900e64699ad1b2927b3097468` removes the obsolete compiled LuCI `.lmo` and run `47375805717` passed four jobs; #82 is based on #80 and current head is `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d`; #84 is based on #82 and current head is `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80`.
- Current #82 run `47379867917` and #84 run `47380146614` both completed 4/4 SUCCESS, including ARMv6/ARMv7 and native ARM64 package qualification. The cleanup chain is now qualified end-to-end at these exact heads.
- #82 removes only the verified orphan divider SVG and stale SFTP `.env.example`. #93 (UBUS CLI extraction) current head `1277aff18d3b9aca2a117c6deb252e105a76fe69` is based on old #84 head `4bd6a888`; current #84 is `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80`. DAG comparison: 13 ahead / 3 behind. All four extracted modules now use explicit imports. Previous run `47382870069` failed rustfmt; commit `1277aff` corrected import wrapping. Current run `47383478547` is pending; rebase onto current #84 and rerun.
- #94 duplicates the geo extraction already present in #39; do not merge or promote it separately.

### 4. Updater and artifact provenance

- #88 keeps rollback receipts truthful when config commit, apply, binary restore or service restart fails. Run `47379344906` completed 4/4 SUCCESS. Artifact `15864386839` is independently verified: `source_commit=a5d8cda3`, `tested_source_commit=be0806f`, APK/IPK embedded binaries are identical and both match `binary_sha256=a3411a03…`; the package source is one generated PO/POT-only child of the tested commit. Full-only packaging also fixes the earlier Full/Light output-path hash mismatch. Keep Draft pending owner review; no install or deployment.
- Keep #47 package-source/payload provenance work and #48's ARM64 artifact acceptance separate from source-refactor CI. An all-green build is insufficient until metadata, APK payload, IPK payload and exact source SHA identify the same binary.

### 5. Branch policy

- Latest repository inventory: 52 open PRs and 153 branches. Freeze new parallel qualification branches until the existing stacks are reconciled. Prefer extending one existing stack over opening another branch.
- Do not infer combined qualification from parent or sibling PRs. Every promoted stack needs CI on its exact combined HEAD.
- Keep PRs Draft until their own gates and current base-stack gates pass. No automatic PR merge.

## P1 — measured optimization and adoption

- After #90/#96 are reconciled and qualified, profile remaining read-only full-store/telemetry clones. #91 has exact-head 4/4 evidence but still needs base reconciliation. Preserve candidate clones used by checked transactions; do not trade allocations for longer writer-blocking locks.
- The two additional AI Doctor fallback clones are removed: `get_core_health` borrows required health fields and `get_config_diff` borrows drift/digest fields. #96's Telegram observer also uses a typed projection with credential clearing and parity tests. In #90, DNS/Fuzzer CLI commands now dispatch before full snapshots; components use store-only state; early commands copy only `core_running`/`core_version`; only route/state commands copy full live telemetry.
- Do not narrow engine route trace using the matcher-only snapshot from #90: the engine path also reads DNS/IPv6/firewall/TUN settings and outbound-source metadata, and currently calls the full core-config compiler through outbound-tag resolution. Expand only with a complete consumer map and output-parity tests.
- After #95 stabilizes, extract protocol decoder families one at a time behind explicit imports and golden tests. Do not move all decoders in one change.
- Continue build-versus-adopt evaluation: OpenWrt-native `ipkg-build` / `apk mkpkg` for archive assembly; official Rust `rmcp` for MCP only after adapter, feature graph, cross-target, binary-size and RAM checks; `uhttpd-mod-ubus` only as an OpenWrt-specific adapter. Keep current Tokio HTTP host and regex implementation until alternatives pass compatibility and resource benchmarks.

## P2 — cleanup and maintainability

- Current tree audit found no additional safe deletion candidate. Preserve duplicate PO/POT paths because frontend and LuCI packaging consume separate paths; preserve referenced documentation screenshots, README images, generated Full/Light assets and `platform_keenetic.rs` (used by `sys_info.rs`).
- Continue deleting only files proven unused across source references, generators, tests, packaging and runtime consumers. Do not run broad cleanup or rewrite Git history.
- Keep ROADMAP and PROJECT_STATUS concise; use Git history and ENGINEERING_NOTES for detailed history and evidence.

## Acceptance gates

- Exact combined-head Full/Light Rust tests, `rustfmt`, Clippy, Pure-Rust dependency audit, MIPS atomic audit and required musl cross-compilation.
- Frontend tests/build and locale sync, ShellCheck, package-builder/service-hook tests, OpenWrt and Entware package checks.
- Exact-head ARMv6/ARMv7 and ARM64 package qualification; independent archive metadata, payload SHA-256, file mode and source-commit verification.
- Regression/golden tests for URI parsing, generated Core JSON, REST/UBUS/MCP contracts, transactions, backup/rollback and restart recovery.
- Same-device before/after measurements for any performance claim: same binary/Core, config, edition, workload, warm-up and measurement window; record p50/p95 latency, peak RSS and CPU.
- Read-only device version/provenance, RAM and flash checks before any deployment decision.

## Safety boundary

No Tachyon Core changes, router configuration changes, service interruption, merge, release, install, production deployment or package promotion without explicit authorization. Do not stop services to bypass `SERVICE_RUNNING_HOLD`. A green parent/sibling CI does not qualify a combined branch.

### 2026-12-04 — Pure-Rust telemetry snapshot follow-up

- New Draft [PR #99](https://github.com/Joka-kun/tachyon/pull/99), stacked on #91 head `d38745b49600e9b88c718caaaae4d6425ba86c6a`. Current head `93c7b3ae49cbe102179155ce02978fb3333435e2`; exact-head run `47385107209` is active after a follow-up that removes nested balancer-vector clones and adds failover parity coverage.
- Removes the full `RouterStoreData` clone in `build_pure_rust_core_telemetry`; snapshots only section/tag inputs, balancers, server labels, static hosts and enabled section DNS-host rules. Custom outbound JSON is reduced to its display tag; credentials, passwords, subscription URLs and unrelated store collections are omitted.
- Uses `RouterStoreData::empty_base()`, not `Default::default()`, to prevent legacy file imports/migrations in a read-only projection.
- Regression tests compare full-store and snapshot telemetry labels plus AdGuard inline-rule output and assert omitted fields. Current Rust unit tests are in progress; no numeric benchmark or promotion.

## 2026-12-04 17:20 UTC — performance series checkpoint

- **#90 — MCP/JSON/route and read-lock reductions:** current head 38c54c1b5e8509a2f3a96b36f8260504a102bf03; run 47384778748 has ShellCheck PASS and Frontend in progress. Previous head 96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4 passed 4/4 including qualified ARM64 package (run 47381539881). Current delta is a stable-ID route-test assertion; exact-head qualification is pending.
- **#91 — AdGuard/DNS/Smart Detect narrow snapshots:** current head d38745b49600e9b88c718caaaae4d6425ba86c6a; run 47380505668 passed 4/4 including qualified ARM64 package. Smart Detect projection uses RouterStoreData::empty_base() to avoid legacy import/migration side effects.
- **#96 — Telegram observer + AI Doctor:** current head 66d4f149aca4712ca91a38f176f7949bd0a80e11; run 47384246940: Frontend/ShellCheck PASS, Rust unit tests in progress. Latest branch includes a detached Telegram observer store projection plus narrow live/AI snapshots.
- **#97 — Local Doctor, Leak Check, FakeIP Probe and AI Doctor snapshots:** current head 1653da44c5307135c90e322ae0ef73259e7854b5; run 47384471544: Frontend/ShellCheck PASS, Rust Clippy in progress. Snapshot retains only referenced FakeIP matcher conditions and selective-TProxy inputs.
- **#98 — UBUS leak-check snapshot:** current head 238a1ab33fc09a3054965099ba3df64b73d94bdd; run 47384915573 is active. Stacked on #90; diff relative to its base is one file, src/ubus_bridge.rs. #99 is a separate Pure-Rust telemetry snapshot on the #91 line and also touches ubus_bridge.rs; reconcile both function-level changes before combined promotion.
- **#100 — API bootstrap snapshot:** current head `ed32099e94f5ccc510f579c9741e24cace7b95c4`; run `47387932191` active after the 4/4-qualified predecessor `1b36606102c7de6355437aea7aa386210bdbc8da`. The new commit adds redaction and regression assertions for `yacd_secret_key` and `github_token`; rebase onto current #90 after qualification.
- **Geo extraction:** #94 was closed as a duplicate. Canonical work is #39 → #48 → #89; #39 passed CI but retains an ARM64 artifact/build-info provenance hold, and #89 is being requalified on its latest head. Do not revive the duplicate #94 branch.
- All active PRs remain Draft. No merge, release, install, router change or deployment. Structural copy/lock reductions are not numeric speedup claims; matched device benchmarks remain required.


## Latest continuation checkpoint — 2026-12-04 17:26 UTC

### Current integration graph

- #48 current head: `c0cdf9043e2e9a23fead40bf3171898608cdf684`. No workflow run was found for this exact head in the checked push/PR event queries; qualify this exact head before treating it as the parser parent.
- #87 `994f8ca282776d320fb8c46242140e57c4d25469`, #89 `bdb01958c28214b8066365a7f00f7f4f63900393`, and #92 `6dd96d2b5afd108859d289fd3056e42ea453bee2` still target old #48 head `2f6194e9fb687caed05e97c09a578e4256c9219a`. Comparisons to current #48 are diverged 30/2, 15/2 and 8/2. Their current exact heads have no workflow runs observed. Reconcile to current #48 and rerun before promotion.
- #95 current head `2f9186000c51417aaa5e28dd2e7eddc88052509b` is ahead 14 / behind 0 of current #87 head `994f8ca282776d320fb8c46242140e57c4d25469`; it is stacked on the current #87 branch. It still inherits the #87-to-#48 base drift, so qualify the parent chain before promotion.
- Cleanup chain #80 → #82 → #84 remains aligned. #82 head `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` has an earlier exact-head 4/4 pass (`47379867917`); later run `47386259340` was cancelled. #84 head `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80` passed 4/4 (`47380146614`).
- #93 current head `b9732b3fd8d0d67956bda3bf17da706144538fb9` is based on old #84 head `4bd6a88800eab6c7be5c60465a629decd08e1d06`; comparison to current #84 is diverged 23/3. The four extracted modules now have explicit imports. Run `47385576041` compiled after the missing-import fixes and failed only rustfmt; import blocks were aligned. Exact-head run `47388530340` is active after feature-gated import fixes. Rebase to current #84 after exact-head qualification.

### Current performance/snapshot PRs

- #90 head `cd7a817a45c5f2cfa37863be69f195b7219b8474`; run `47388689280` is active. It is based on old #82 head `6fc20c3019956927bb369460edb88ce31cc999f1`; comparison to current #82 is diverged 32/2. Latest work gates full snapshots by CLI command class; only route/state commands retain the full live snapshot.
- #91 head `d38745b49600e9b88c718caaaae4d6425ba86c6a`; exact-head run `47380505668` passed 4/4 including qualified ARM64 package. It remains based on old #82 and compares 5/2 to current #82. This is the strongest current performance branch, but not yet integrated.
- #96 head `6e9970fd03fe81610dc5ddeaf6261b7efae6f343`; run `47388718369` pending. It is based on old #82 and compares 16/2 to current #82; GitHub currently reports it unmergeable. The prior AI Doctor snapshot test exposed a default-generated credential field; the branch now uses `RouterStoreData::empty_base()` and needs exact-head CI confirmation.
- #97 head `9a009847cee28ca0df7964350963b47cfbacc28e`; run `47388393386`: ShellCheck/Frontend PASS, Rust checks in progress. Added `GlobalSettings::empty_base()` to Local Doctor, Leak Check and FakeIP snapshots, removing unnecessary password hashing/token generation and default-interface detection. It is based on old #90 ancestry and still needs parent reconciliation.
- #98 head `bf3b141ff5e61347b56f7d5ace64a26248e699cb`; run `47389010190` pending. It remains based on old #90 ancestry and is currently unmergeable. It is based on old #90 ancestry and compares 7/3 to current #90. Its route snapshot uses `empty_base()` and its UBUS leak-check path copies only the required settings and first DNS address.
- #99 head `f2bba959113f5d1b579358c455771da53ea88514`; run `47388919514` active. It remains cleanly stacked on current #91. It is stacked cleanly on current #91 (4 ahead / 0 behind). Balancer projection now copies only labels/type/mode plus a compact member-count map; a failover-output parity test covers the changed projection.
- #100 current head `ed32099e94f5ccc510f579c9741e24cace7b95c4`; run `47387932191` is active. Previous head `1b36606102c7de6355437aea7aa386210bdbc8da` passed 4/4 including ARM64 package. Current change redacts YACD and GitHub credentials that the previous bootstrap redactor omitted; the PR remains stacked on an older #90 head.

### Review decisions and next actions

- PR #100 removes full `RouterStoreData`/`LiveTelemetry` clones, reducing duplicate object memory. However, it now serializes the full store and live telemetry under read guards; this trades peak memory for potentially longer reader lock duration. Review comment #7418905333 requests a matched lock-hold/writer-wait and RSS comparison, or explicit documentation of the tradeoff. Do not claim a latency win without measurement.
- Freeze new optimization PRs. First complete exact-head CI, then reconcile in dependency order: #48 → #87/#89/#92 → #95; #82 → #90/#91/#96 → #97/#98/#100; #91 → #99; #84 → #93.
- The #94 duplicate geo PR is closed. No further safe deletion candidate was proven; preserve translations, generated assets, screenshots, package inputs and referenced modules.
- No merges, releases, package promotion, install, router configuration changes or service interruption. No numeric speedup claims until same-device A/B benchmarks.


## Current continuation checkpoint — 2026-12-04 17:28 UTC

### Qualified component heads

- **#91 AdGuard / Smart Detect:** exact head `d38745b49600e9b88c718caaaae4d6425ba86c6a`; run `47380505668` passed all four jobs, including Full/Light Rust, cross-target, ARMv6/ARMv7 and qualified ARM64. Artifact `15866995645` has outer SHA256 `41924a63fa6d3f697dc637cd94cdfc5302ca84dd13804fa6ca8bfe980d3e0384`. Its build-info source/tested SHA matches the exact head; APK and IPK contain the same 5,162,472-byte binary SHA256 `cc104995a8ac41cf082b3e8bc35c43a9b7db5893f69d2eafd91a3b07400a9a51`. Component-qualified only; still Draft and unmerged.
- **#90 MCP / route / redaction:** previous code head `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4` passed 4/4 including qualified ARM64 in run `47381539881`; artifact `15865328812` independently verified (5,154,280-byte APK/IPK-identical binary, SHA256 `b36b6f9c03164cbb1ad4650d7b40ae62e06605e002dc737c6741842034680f1d`). Current head `c6be4fad770476d2c34b30fd1859e00fd25610eb` adds credential-free/inert settings initialization, removes LAN-interface discovery from projection initialization, and defers CLI snapshots; run `47386964445` is pending. Previous package evidence does not qualify this newer head.
- The #90 inert base keeps `GlobalSettings::default()` for real store/factory initialization (including bootstrap credentials and default LAN interface), while `GlobalSettings::empty_base()` performs neither credential generation/password hashing nor interface discovery. `RouterStoreData::empty_base()` is now built from that inert base.

### Active optimization lines

- **#87 WDTT/CSQTT:** code-bearing SHA `2b8cc935acc8fe8c9bb350de61a3606a03fce0a4`; branch head `994f8ca282776d320fb8c46242140e57c4d25469` adds only generated PO/POT timestamps. Run `47384013322` is on the code-bearing SHA; ShellCheck/Frontend passed, Rust/cross-target/package qualification was interrupted by branch updates and remains pending. Still based on old #48 head `2f6194e9`; current #48 is `c0cdf9043e2e9a23fead40bf3171898608cdf684` (DAG 30 ahead / 2 behind).
- **#95 URI dispatcher:** code-bearing SHA `b1fced2376f755de34d0decda0d3a13cfe7f3f6e`; branch head `dae4be747299d3c0c21c5daa644275e13137724b` is generated PO/POT-only. Run `47384308903` has ShellCheck/Frontend PASS; Rust/ARM package checks were interrupted and remain pending. Still based on old #87 head `b96cf3b3`; current #87 is `994f8ca2` (DAG 13 ahead / 1 behind).
- **#93 UBUS CLI extraction:** head `bab036282b44f91c2fc7b544f100be1d42812557`; all four extracted modules now use explicit imports. The first Clippy run exposed missing imports, which were added; the next formatting run exposed import wrapping, corrected in the current head. Run `47386212327` is pending. Still based on old #84 head `4bd6a888`; current #84 is `e7dfbaa3` (DAG 19 ahead / 3 behind).
- **#96 Telegram / AI Doctor:** current head `47e075e7ca32874692b43bf57bc311e033462d03`; run `47387082190` is pending. Telegram observer projection now starts from the inert base and explicitly clears unused credential material; the empty settings base no longer performs a runtime LAN-interface probe. Previous run `47384246940` failed a test because default-generated credentials were present in the projection; the fix is in the new head.
- **#97 Doctor / Leak / FakeIP:** head `1653da44c5307135c90e322ae0ef73259e7854b5`; run `47384471544` is active. The projection preserves selective-TProxy inputs and only referenced FakeIP matcher conditions. It contains #90 head `96d2a1b` but is behind the current #90 line; rebase after #90 stabilizes.
- **#98 UBUS leak-check:** head `238a1ab33fc09a3054965099ba3df64b73d94bdd`; run `47384915573` is active. It narrows settings to the fields used by leak-check, moves the report object instead of deep-cloning it, and reads only the first DNS address. It was rebased onto #90 head `38c54c1`, but current #90 has advanced; reconcile again after #90 stabilizes.
- **#99 Pure-Rust Core telemetry:** head `93c7b3ae49cbe102179155ce02978fb3333435e2`, stacked on qualified #91 head `d38745b4`; run `47385107209` is active. Balancer snapshots retain only the fields used by the report plus compact member counts; failover-output parity tests were added. Remaining candidate: avoid the custom-JSON Value → serialized tag-only JSON → parse round trip, but only after measuring lock duration.
- **#100 API bootstrap snapshot:** head `1b36606102c7de6355437aea7aa386210bdbc8da`; run `47383839721` is active. It is stacked on an older #90 head and must be reconciled after #90 qualification.

### Stack and cleanup policy

- #90/#91/#96 are siblings on old #82 head `6fc20c30`; current #82 is `1ef66bb3`. Reconcile the stacks only after component heads are qualified; do not merge on stale ancestry.
- #94 was closed as a duplicate because its `src/geo.rs` blob matches the canonical #39 implementation. Keep the #39 → #48 → #89 line; do not revive #94.
- #80/#82/#84 cleanup chain remains qualified at its current exact heads. No new safe orphan file has been established; preserve locales, generated bundles, test fixtures and referenced assets.
- No PR in this checkpoint is merged, released, installed or deployed. Package hashes prove build provenance, not runtime performance. No numeric speedup is claimed without same-device A/B measurements.


## Follow-up after the 17:28 checkpoint — 2026-12-04

- **#90** has advanced to `1d50cfb72b5eb7e5cfb165d7ef08068b841d65f8`; run `47388446721` is queued. Previous run `47387684122` failed formatting only. The current line includes the credential-free `GlobalSettings::empty_base()`, no LAN-interface probe in snapshot initialization, deferred CLI store/live snapshots and the latest route credential-omission assertions. Exact-head tests and ARM64 qualification remain pending.
- **#93** has advanced to `79e9699471e939d3cf823eba63c9c881663928d8`; run `47388440761` is pending. The prior run exposed feature-gated parent imports (`fuzzer`, `server-inbounds`, `tg-bot`) after replacing wildcard imports. These imports are now individually `#[cfg]`-gated; keep `requires_full_json` as a separate parent import so a missing optional helper cannot suppress the rest of the import list.
- **#96** current head `94ff86a29607841047f9e948baf2807e1c6857de`; run `47388640329` is active. The only previous exact-head failure was an extra blank line before `impl Default for GlobalSettings`; corrected in the current head.
- **#97** current head `9a009847cee28ca0df7964350963b47cfbacc28e`; run `47388393386` is active after a formatting-only correction.
- **#98** current head `a790daa3a7d937fdf0b9407293969824c28cbc8e`; run `47388491973` is active after a formatting-only correction. It still needs final reconciliation against the latest #90 branch before integration.
- No new cleanup deletion candidate has been identified. Do not merge any branch while its exact current head is unqualified.


## Latest implementation follow-up — 2026-12-04

- #90 current head is `21d3441c234a32f4d1d501a4d541d692c6959dee`; run `47388789767` is in progress. The projection-safe settings base has been consolidated as `GlobalSettings::projection_base() -> build_default(false, false)`. Real `Default` uses `build_default(true, true)`; one implementation now controls both secret generation and platform-path/interface discovery, while projection construction avoids both.
- `RouterStoreData::empty_base()` is explicitly documented as an inert base for projections/test fixtures; actual `Default` and factory defaults still build real settings and migrations.
- #93 current head remains `79e9699471e939d3cf823eba63c9c881663928d8`; run `47388440761` pending after feature-gated imports. #96 current head `94ff86a29607841047f9e948baf2807e1c6857de`, run `47388640329` active. #97 `9a009847cee28ca0df7964350963b47cfbacc28e`, run `47388393386` active. #98 `a790daa3a7d937fdf0b9407293969824c28cbc8e`, run `47388491973` active.
- No new deletion candidates; no branch promotion until exact-head CI and stack reconciliation.


### #90 exact-head refresh — 2026-12-04

- Current branch head `9f30bdc4321d77e0999391e4aab5505c886ddaae`; commit is rustfmt-only normalization after the projection-base refactor. Run `47389074838` is active on this head. The previous run `47388789767` was cancelled after the branch advanced. Do not treat either earlier package artifact as qualification for this current head.
