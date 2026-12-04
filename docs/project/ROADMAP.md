# ROADMAP — Tachyon Fork

Last updated: 2026-12-04

> Актуальный план действий. Подробные source-backed доказательства, полные SHA, CI run IDs и история решений находятся в `PROJECT_STATUS.md` и `ENGINEERING_NOTES.md`. Не дублировать историю запросов здесь.

## Baseline

- Fork: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- Rust integration base: `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80` (90 commits ahead / 0 behind upstream at the recorded baseline). Mirror `2.0` remains `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`; default `main` is the historical ucode line.
- Target shape: one Tachyon control-plane daemon plus the separate upstream Tachyon Core process. Reuse OpenWrt `procd`, UCI and ubus; retain Entware init support. No microservices or parallel control plane.
- Canonical docs are maintained on `docs/project-source-of-truth-20261204` in PR #42 until that documentation PR is merged. Update this roadmap and project status on every continuation.

## P0 — reconcile existing branches and qualify one integration line

### 1. Parser and config-generation stack

- #48 is the MASQUE extraction parent, current head `2f6194e9fb687caed05e97c09a578e4256c9219a`, Ready for review. Its earlier run `47352624272` passed four jobs, but its ARM64 artifact is not accepted as deployment evidence because source/artifact provenance was not independently valid. The current head includes later CI/frontend commits and still needs exact-head qualification.
- #87 (WDTT/CSQTT) now targets current #48 head `2f6194e9fb687caed05e97c09a578e4256c9219a`. Its current head `73374c9044e212bce658ac250e4bd66333189e12` has no workflow run yet; the earlier `47377349206` 4/4 PASS belongs to a prior code head and does not qualify this commit. #95 remains based on the older #87 head `b96cf3b3e44d007c86165b565decec04cefb0553` and must be reconciled after #87 qualification.
- #89 (geo allocation) and #92 (incremental HTTP header scan) are also based on the older #48 head: respectively 11/2 and 4/2 ahead/behind. Their earlier runs `47376023912` and `47376015091` passed four jobs, but both branches require base reconciliation and a new combined exact-head run.
- #95 (URI dispatcher) is stacked on #87. `parse_proxy_uri` is isolated in `src/config_gen/proxy_uri.rs`; the parent keeps the compatible `pub use` entry point. Explicit imports replaced `use super::*` in code commit `50452c48c26e2d2c3639e6d8e97269e3693c66be` after review comment `7418022956`; branch head `5b84c2fded32477e29064376ed56e193a50ce4c9` adds generated locale files. No workflow run is visible on the current head; its base is old #87 head `b96cf3b3e44d007c86165b565decec04cefb0553`, so reconcile after #87 qualification. Keep Draft.

### 2. Performance and snapshot stack

- #90, #91 and #96 are siblings based on old cleanup head `6fc20c3019956927bb369460edb88ce31cc999f1`; current #82 head is `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d`. Comparisons are diverged: #90 26/2, #91 5/2, #96 3/2. Reconcile all three onto the current #82 line before promotion.
- #90 current head `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4`; run `47381539881` has Frontend/ShellCheck PASS and Rust/Full/Light in progress. The side-effect blocker was fixed after review ID `6193085691`: route projection now uses `RouterStoreData::empty_base()` and the test fixture uses the same inert base. Exact-head qualification remains pending.
- #91 current head `d38745b49600e9b88c718caaaae4d6425ba86c6a`; run `47380505668` has ShellCheck PASS and Frontend/Rust setup in progress. The latest change uses `RouterStoreData::empty_base()` for the Smart Detect projection to avoid `Default` legacy-file import/migration side effects; current exact-head qualification is pending.
- #96 current head `86c532508fc7eefaace3cc9289c55b8fada20e86`; run `47381610217` has ShellCheck PASS and Frontend in progress; Rust checks have not yet appeared. Its source is ported from upstream PRs #676/#677; the latest commit also replaces two read-only AI Doctor full LiveTelemetry clones with borrowed guards, preserving the JSON response.
- No numeric performance improvement is claimed for these structural copy/lock reductions. Require same-device before/after benchmarks after exact-head qualification.

### 3. Cleanup and CLI stack

- Cleanup stack is now aligned: #80 head `0779925a6abcdf5900e64699ad1b2927b3097468` removes the obsolete compiled LuCI `.lmo` and has four-job CI PASS (`47375805717`); #82 is based on #80 and current head is `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d`; #84 is based on #82 and current head is `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80`.
- Current #82 run `47379867917` and #84 run `47380146614`: Frontend/ShellCheck PASS; Rust cross-target qualification is still running.
- #82 removes only the verified orphan divider SVG and stale SFTP `.env.example`. #93 (UBUS CLI extraction) is based on an older #84 head `4bd6a88800eab6c7be5c60465a629decd08e1d06`; comparison with current #84 is diverged 9 ahead / 3 behind. Run `47378354695` completed 4/4 SUCCESS, including ARM64 package qualification. Rebase onto current #84 and rerun combined CI. Review its broad `use super::*` imports before promotion; this is organization, not runtime optimization.
- #94 duplicates the geo extraction already present in #39; run `47378623008` completed 4/4 SUCCESS, but this does not change the duplicate decision. Do not merge or promote it separately.

### 4. Updater and artifact provenance

- #88 keeps rollback receipts truthful when config commit, apply, binary restore or service restart fails. It remains Draft; qualify the exact current head before promotion.
- Keep #47 package-source/payload provenance work and #48's ARM64 artifact acceptance separate from source-refactor CI. An all-green build is not sufficient until metadata, APK payload, IPK payload and exact source SHA identify the same binary.

### 5. Branch policy

- Freeze new parallel qualification branches until the existing stacks above are reconciled. Prefer extending one existing stack over opening another branch.
- Do not infer combined qualification from parent or sibling PRs. Every promoted stack needs CI on its exact combined HEAD.
- Keep all PRs Draft until their own gates and their current base-stack gates pass. No automatic PR merge.

## P1 — measured optimization and adoption

- After #90/#91/#96 are rebased and qualified, profile remaining read-only full-store/telemetry clones. Preserve candidate clones used for checked transactions; do not trade allocations for longer writer-blocking locks.
- #96 follow-up: the two `execute_readonly_tool` full LiveTelemetry clones were replaced by borrowed read guards in head `86c5325` after comment `7418113287`; validate exact-head CI and preserve JSON output. The full `RouterStoreData` clone in Telegram `observe_and_notify_events` remains; map its reads and build a typed projection with output-parity tests only after the current stack stabilizes.
- Do not narrow engine route trace using the matcher-only snapshot from #90: the engine path also reads DNS/IPv6/firewall/TUN settings and outbound-source metadata, and currently calls the full core-config compiler through outbound-tag resolution. Expand only with a complete consumer map and output-parity tests.
- After #95 stabilizes, extract protocol decoder families one at a time behind explicit imports and golden tests. Do not move all decoders in one change.
- Continue build-versus-adopt evaluation: OpenWrt-native `ipkg-build` / `apk mkpkg` for archive assembly; official Rust `rmcp` for MCP only after adapter, feature graph, cross-target, binary-size and RAM checks; `uhttpd-mod-ubus` only as an OpenWrt-specific adapter. Keep the current Tokio HTTP host and regex implementation until alternatives pass compatibility and resource benchmarks.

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