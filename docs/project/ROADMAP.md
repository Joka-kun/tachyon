# ROADMAP — Tachyon Fork

Last updated: 2026-12-04

> Актуальный план действий. Полные SHA, CI run IDs, source-level доказательства и история решений находятся в `PROJECT_STATUS.md` и `ENGINEERING_NOTES.md`. Историю запросов здесь не дублировать.

## Baseline

- Fork: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`. Rust integration baseline: `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80` (90 ahead / 0 behind upstream at recorded baseline). Upstream `2.0` mirror: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`. Default `main` is the historical ucode line.
- Target shape: one Tachyon control-plane daemon plus separate upstream Tachyon Core. Reuse OpenWrt `procd`, UCI and ubus; retain Entware init. No microservices or parallel control plane.
- Canonical docs are maintained on `docs/project-source-of-truth-20261204` in PR #42 until merged. Update this roadmap and project status on every continuation.

## P0 — reconcile existing branches and qualify one integration line

### 1. Parser/config-generation stack

- #48 is the MASQUE extraction parent, current head `2f6194e9fb687caed05e97c09a578e4256c9219a`, Ready for review. Earlier run `47352624272` passed four jobs, but its ARM64 artifact is not accepted as deployment evidence because source/artifact provenance was not independently valid. Current head includes later CI/frontend commits and still needs exact-head qualification.
- #87 has been rebased onto current #48: base `2f6194e9fb687caed05e97c09a578e4256c9219a`, current branch head `73374c9044e212bce658ac250e4bd66333189e12`, mergeable. Its previous run `47377349206` passed four jobs before the rebase; no post-rebase exact-head run has been observed.
- #89 has also been rebased onto current #48: current head `18faf25e14d26c6e874a772758a2366f6a4a3e3c`, mergeable. Previous run `47376023912` passed four jobs before the rebase; no post-rebase exact-head run has been observed.
- #92 has now been rebased onto current #48: head `bd17f90c2da59ce77a6f7258b007b5c89d77db63`, ahead 5 / behind 0, mergeable. New run `47383228361`: Frontend/ShellCheck PASS; Rust unit tests in progress. Do not rely on the earlier pre-rebase run `47376015091`.
- #95 (URI dispatcher) remains based on old #87 head `b96cf3b3e44d007c86165b565decec04cefb0553`; current #87 is `73374c9044e212bce658ac250e4bd66333189e12`, so the branches are diverged 9/4 and #95 is unmergeable. Code commit `50452c48c26e2d2c3639e6d8e97269e3693c66be` replaces `use super::*` with explicit imports; current branch head `5b84c2fded32477e29064376ed56e193a50ce4c9` is a generated PO/POT-only child. Earlier run `47380112087` failed rustfmt on the pre-fix commit; no CI run on the corrected code SHA has been observed. Rebase after #87 is qualified.

### 2. Performance/snapshot stack

- #90, #91 and #96 are siblings based on old cleanup head `6fc20c3019956927bb369460edb88ce31cc999f1`; current #82 head is `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d`. Comparisons are diverged: #90 28/2, #91 5/2, #96 4/2 ahead/behind. Reconcile onto current #82 before promotion.
- #90 current head `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4`; run `47381539881`: ShellCheck, Frontend/Locale and Rust/Full/Light checks all PASS; qualified ARM64 package build is still in progress. Route projections and fixtures use `RouterStoreData::empty_base()` so read-only snapshots do not import legacy files or run migrations.
- #91 current head `d38745b49600e9b88c718caaaae4d6425ba86c6a`; exact-head run `47380505668` passed 4/4, including ARM64 package qualification. Smart Detect and AdGuard snapshots use `empty_base()` instead of side-effectful `Default`. The branch still needs reconciliation onto current #82 before promotion.
- #96 current head `66d4f149aca4712ca91a38f176f7949bd0a80e11`; run `47384246940`: ShellCheck/Packager PASS, Frontend/Locale PASS, Rust checks starting. Telegram `observe_and_notify_events` now uses `BotEventObserverStoreSnapshot` rather than cloning full `RouterStoreData`; it omits bot secrets and cached node payloads, derives subscription/parental/Smart Detect counts, and has output-parity tests. AI Doctor v4 plus two borrowed `LiveTelemetry` fallbacks are also covered. Reconcile onto current #82 after exact-head CI.
- #97 Doctor/Leak/FakeIP snapshots: current head `fc88ef55a743664c544f4abd3ec56b5670f2d2f9`; now based on current #90 head `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4` (ahead 9 / behind 0). The previous run `47383924189` was cancelled; no active exact-head run is visible. Projection review preserved selective-TProxy inputs and referenced-condition matcher emptiness; the first CI attempt exposed only a rustfmt issue, corrected in the newer head.
- #98 UBUS leak-check snapshot: current head `f7b012d87c9373b32af63e355801e4cb40a6aca7`; still diverged from current #90 by 5 ahead / 3 behind. Run `47384419421`: ShellCheck PASS, Frontend/Locale in progress, Rust pending. Earlier run `47381941389` failed the inherited route-snapshot fixture test because its parent lacked the #90 `empty_base()` correction. Reconcile the branch onto current #90 before trusting the new run.
- #99 Pure-Rust Core telemetry projection is stacked on #91 head `d38745b49600e9b88c718caaaae4d6425ba86c6a`; current head `80949cf3d2f0e37b78b7fe4df9606bea97dc8901`. The earlier run `47383145877` failed only `cargo fmt --check`; the corrected head's run `47383761421` has ShellCheck/Frontend PASS and Rust unit tests/cross-target checks in progress. Replaces a full `RouterStoreData` clone with a side-effect-free `empty_base()` projection; custom outbound JSON is reduced to its display tag. Tests compare tag maps and inline-rule output. No benchmark yet.
- All three remain Draft. Structural copy/lock reductions are not numeric performance claims; require same-device before/after benchmarks after exact-head and combined-base qualification.

### 3. Cleanup and CLI stack

- Cleanup chain is aligned: #80 head `0779925a6abcdf5900e64699ad1b2927b3097468` removes the obsolete compiled LuCI `.lmo` and run `47375805717` passed four jobs; #82 is based on #80 and current head is `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d`; #84 is based on #82 and current head is `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80`.
- Current #82 run `47379867917` and #84 run `47380146614` both completed 4/4 SUCCESS, including ARMv6/ARMv7 and native ARM64 package qualification. The cleanup chain is now qualified end-to-end at these exact heads.
- #82 removes only the verified orphan divider SVG and stale SFTP `.env.example`. #93 (UBUS CLI extraction) remains based on old #84 head `4bd6a88800eab6c7be5c60465a629decd08e1d06`; current #84 vs #93 is diverged 15/3. All four extracted modules now use explicit imports. The earlier run `47378354695` passed four jobs before the import cleanup; run `47383478547` is pending on the corrected head. Rebase onto current #84 before promotion.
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

- New Draft [PR #99](https://github.com/Joka-kun/tachyon/pull/99), stacked on qualified #91 head `d38745b49600e9b88c718caaaae4d6425ba86c6a`. Exact PR head `4a634c1f77b3ef432ccf01c70d39284f793fcc14`; one-file diff `src/ubus_bridge.rs`.
- Removes the full `RouterStoreData` clone in `build_pure_rust_core_telemetry`; snapshots only section/tag inputs, balancers, server labels, static hosts and enabled section DNS-host rules. Custom outbound JSON is reduced to its display tag; credentials, passwords, subscription URLs and unrelated store collections are omitted.
- Uses `RouterStoreData::empty_base()`, not `Default::default()`, to prevent legacy file imports/migrations in a read-only projection.
- Regression tests compare full-store and snapshot telemetry labels plus AdGuard inline-rule output and assert omitted fields. Exact-head CI run `47383145877` pending; no promotion or deployment.
