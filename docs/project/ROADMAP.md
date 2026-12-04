# ROADMAP — Tachyon Fork

Last updated: 2026-12-04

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
- #90 current head `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4`; run `47381539881` completed 4/4 SUCCESS, including qualified ARM64 package. Route projections and fixtures use `RouterStoreData::empty_base()`. The PR is still based on old #82 and needs branch reconciliation before promotion.
- #91 current head `d38745b49600e9b88c718caaaae4d6425ba86c6a`; run `47380505668` completed 4/4 SUCCESS, including ARM64 package qualification. Smart Detect projections use `empty_base()` instead of side-effectful `Default`.
- #96 current head `66d4f149aca4712ca91a38f176f7949bd0a80e11`; run `47384246940`: ShellCheck/Frontend SUCCESS, Rust in progress. `BotEventObserverStoreSnapshot` now replaces the periodic Telegram observer's full `RouterStoreData` clone with a typed `empty_base()` projection; AI Doctor fallback reads also borrow selected live fields. The snapshot still derives counters and parses custom JSON under the store read guard; review lock duration after CI.
- #97 Doctor/Leak/FakeIP snapshots: current head `7f3d183c8cfa01fb9d68b40855a0fa06739770cd`. DAG comparison against current #90 head `96d2a1b` is 6 ahead / 0 behind, so the parent fix is now included despite stale PR base metadata. Run `47383632725`: ShellCheck SUCCESS, Frontend in progress; Rust/package jobs not yet complete. Latest commit fixes rustfmt in the new condition-snapshot test. Selective-TProxy inputs and referenced-condition matcher emptiness are preserved.
- #98 UBUS leak-check snapshot: current head `c97feb07de12fa6fef884babbdd92440521fee6d`; DAG comparison against current #90 head `96d2a1b` is 3 ahead / 3 behind. Run `47381941389` failed Rust tests (782 passed / 1 failed): inherited `route_explain_snapshot_copies_only_routing_inputs` saw `sec_media_desync` instead of `vpn` because the branch lacks the #90 `empty_base()` correction. Rebase onto current #90 and rerun; do not duplicate the parent fix.
- #99 Pure-Rust Core telemetry projection: current head `80949cf3d2f0e37b78b7fe4df9606bea97dc8901`, stacked 2 commits ahead / 0 behind #91 head `d38745b49600e9b88c718caaaae4d6425ba86c6a`. Previous run `47383145877` failed rustfmt only; commit `80949cf` applies rustfmt. Current run `47383761421`: ShellCheck/Frontend SUCCESS; Rust formatting, Clippy, unit tests, service-probe, Pure-Rust and MIPS checks SUCCESS; musl target check in progress and ARMv6/ARMv7 package pending. The snapshot omits credentials, passwords, subscription URLs and unrelated store state. Remaining review: `balancers.clone()` still copies full balancer configs although consumers read selected fields/counts, and custom JSON is parsed/sanitized before being parsed again for the tag map. Measure before adding more projection complexity.
- All three remain Draft. Structural copy/lock reductions are not numeric performance claims; require same-device before/after benchmarks after exact-head and combined-base qualification.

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
- The two additional AI Doctor fallback clones identified in review are now removed in #96 head `86c5325`: `get_core_health` borrows the required health fields and `get_config_diff` borrows drift/digest fields. Keep regression coverage for output shape and lock lifetime.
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

- New Draft [PR #99](https://github.com/Joka-kun/tachyon/pull/99), stacked on #91 head `d38745b49600e9b88c718caaaae4d6425ba86c6a`. Current head `80949cf3d2f0e37b78b7fe4df9606bea97dc8901`; exact-head run `47383761421` is in progress after a rustfmt-only correction.
- Removes the full `RouterStoreData` clone in `build_pure_rust_core_telemetry`; snapshots only section/tag inputs, balancers, server labels, static hosts and enabled section DNS-host rules. Custom outbound JSON is reduced to its display tag; credentials, passwords, subscription URLs and unrelated store collections are omitted.
- Uses `RouterStoreData::empty_base()`, not `Default::default()`, to prevent legacy file imports/migrations in a read-only projection.
- Regression tests compare full-store and snapshot telemetry labels plus AdGuard inline-rule output and assert omitted fields. Current Rust unit tests are in progress; no numeric benchmark or promotion.

## 2026-12-04 17:20 UTC — performance series checkpoint

- **#90 — MCP/JSON/route and read-lock reductions:** current head 38c54c1b5e8509a2f3a96b36f8260504a102bf03; run 47384778748 has ShellCheck PASS and Frontend in progress. Previous head 96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4 passed 4/4 including qualified ARM64 package (run 47381539881). Current delta is a stable-ID route-test assertion; exact-head qualification is pending.
- **#91 — AdGuard/DNS/Smart Detect narrow snapshots:** current head d38745b49600e9b88c718caaaae4d6425ba86c6a; run 47380505668 passed 4/4 including qualified ARM64 package. Smart Detect projection uses RouterStoreData::empty_base() to avoid legacy import/migration side effects.
- **#96 — Telegram observer + AI Doctor:** current head 66d4f149aca4712ca91a38f176f7949bd0a80e11; run 47384246940: Frontend/ShellCheck PASS, Rust unit tests in progress. Latest branch includes a detached Telegram observer store projection plus narrow live/AI snapshots.
- **#97 — Local Doctor, Leak Check, FakeIP Probe and AI Doctor snapshots:** current head 1653da44c5307135c90e322ae0ef73259e7854b5; run 47384471544: Frontend/ShellCheck PASS, Rust Clippy in progress. Snapshot retains only referenced FakeIP matcher conditions and selective-TProxy inputs.
- **#98 — UBUS leak-check snapshot:** current head 238a1ab33fc09a3054965099ba3df64b73d94bdd; run 47384915573 is active. Stacked on #90; diff relative to its base is one file, src/ubus_bridge.rs. #99 is a separate Pure-Rust telemetry snapshot on the #91 line and also touches ubus_bridge.rs; reconcile both function-level changes before combined promotion.
- **#100 — API bootstrap snapshot:** current head 1b36606102c7de6355437aea7aa386210bdbc8da; run 47383839721: Frontend/ShellCheck PASS, Rust cross-target qualification in progress. Stacked on #90; only src/api.rs changes.
- **Geo extraction:** #94 was closed as a duplicate. Canonical work is #39 → #48 → #89; #39 passed CI but retains an ARM64 artifact/build-info provenance hold, and #89 is being requalified on its latest head. Do not revive the duplicate #94 branch.
- All active PRs remain Draft. No merge, release, install, router change or deployment. Structural copy/lock reductions are not numeric speedup claims; matched device benchmarks remain required.
