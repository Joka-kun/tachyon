# ROADMAP — Tachyon Fork

Last updated: 2026-12-04

> Current action list only. Historical checkpoints and prior drafts remain in this branch's Git history and pull-request discussions. Revise this file instead of appending the same status to multiple documents.

## Baseline

- Repository: [Joka-kun/tachyon](https://github.com/Joka-kun/tachyon); upstream: [Dushnilin/tachyon](https://github.com/Dushnilin/tachyon).
- Upstream mirror `2.0`: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Integration base: `integration/product-upstream-20261204`, `3820165767c77011d4fcd39957b8ed8322f09f80`; 90 commits ahead / 0 behind upstream, 12 changed paths and no Rust source changes in that fork delta.
- Default `main` is the historical ucode line; `product` is diverged. Do not use either as the Rust 2.0 integration base.
- Router snapshot: ARM64/aarch64, Tachyon `2.0.0-rc.5`, Core running; 494,912 KiB RAM total, 254,528 KiB available, Core RSS 38,043,648 bytes, overlay 84% used with 30,132 KiB available. Installed source commit/hash is not yet verified.
- Router audit is held with `SERVICE_RUNNING_HOLD`. Do not stop services to bypass the hold.

## P0 — finish one verified integration line

1. **Build/cleanup stack:** #78 → #80 → #82 are stacked and each exact-head CI run passed all four jobs. #84 is now explicitly stacked on #82 via merge commit `4bd6a88800eab6c7be5c60465a629decd08e1d06`; its diff relative to #82 is only `src/main.rs` (DNS self-test argument/dispatch deduplication). Combined CI run `47373433526` is in progress. Keep #84 Draft until every required job and the combined ARM64 package gate passes.
2. **WDTT/CSQTT parser:** #87 is stacked on #48. Current code-bearing head `5a0d85ea7c4b07bfb71f32e739695ee6ea9c2662` includes shared Base64/URI helper extraction, five URI helper regression tests, single-pass CSQTT query normalization, a no-intermediate-Vec fast path for plain URI components and the corrected crate-level helper visibility. Run `47375948974` is active on this exact head; ShellCheck and rustfmt SUCCESS, Clippy/Full-Light tests and remaining gates in progress. No final package qualification yet.
3. **Manual rollback receipts:** #88 is stacked on #75. Current branch head `3a91425e63cd668416a1cebd5c07ca2ca7be5a4e`; code-bearing parent `2ce53732463564c163570483ec02c67694a2f383`. Run `47370522160` completed all four jobs SUCCESS. It produced exact-source ARM64 APK/IPK qualification artifact `15859443278` with ELF, package SHA and toolchain evidence. No package was installed and no router was deployed.
4. **Geo allocation change:** #89 is a sibling of #87 on #48. Current code-bearing head `ca21a24c09196ede72d53d7764a8164112cf3372` includes the regression-test import fix; run `47376023912` is active on the exact head; ShellCheck SUCCESS, Rust formatting/Clippy and Frontend in progress. ASCII country labels avoid temporary lowercase/uppercase Strings while non-ASCII labels retain the existing Unicode lowercase path. Do not claim runtime performance gain without a same-device benchmark.
5. **Branch hygiene:** 46 open PRs and 142 branches were observed. Reconcile existing stacks before creating more branches. Hold the separate `qualification/product-upstream-20261204-architecture-clean` line because it overlaps #39. #83 targets legacy `main`; `tmp_msg.txt` is absent from the 2.0 integration tree.

6. **State and transaction correctness:** baseline source scan found 31 ignored Core apply results in `api.rs`, 13 ignored UCI-sync results in `ubus_bridge.rs`, and a compatibility persistence helper that discards file-write errors. Reconcile #57 → #60 → #66 → #73 and #79 before creating another transaction branch. Define one canonical store plus explicit UCI staging/reconciliation, compare-and-swap partial edits, explicit full-replacement semantics, and truthful persisted/applied/verified/rollback receipts. Add failure-injection and restart-recovery tests; do not mechanically replace ignored results.

## P1 — optimize the fork-owned delta first

1. **Package builder:** prototype OpenWrt-native `ipkg-build` and `apk mkpkg` for archive assembly. Keep custom staging, lifecycle scripts, metadata, ELF/ARM ABI validation and package verification unless native equivalents pass exact payload and upgrade tests. Keep the Entware tarball path separate.
2. **MCP:** run a bounded proof of concept for official Rust `rmcp` 3.12.1. The current custom server advertises `2024-11-05`; the official SDK supports stable `2026-07-28`, stdio and Streamable HTTP. Measure minimal feature graph, cross-target builds, binary size, RAM, conformance and existing tool/resource compatibility.
3. **OpenWrt HTTP/UBUS:** evaluate `uhttpd-mod-ubus`/rpcd as an OpenWrt-only adapter, not a universal replacement. It does not cover the current REST/MCP API or Entware/Keenetic/Merlin targets.
4. **Internal Rust boundaries:** preserve the upstream base and keep fork-only patches narrow. Split `config_gen.rs`, `ubus_bridge.rs`, `store.rs` or `core_mgr.rs` only after a call-site/side-effect map proves an independently owned boundary; file size alone is insufficient.
5. **HTTP and regex:** keep the custom Tokio HTTP server and Thompson-NFA matcher until fuzzing, compatibility tests and target resource benchmarks show a net benefit from Hyper/Axum or `regex-lite`.

6. **Request-path allocations and lock duration (#90):** in-place JSON redaction avoids rebuilding owned JSON object/array trees; MCP borrows request params; API responses release store read guards before redaction/send; `route_explain` uses a route-only snapshot and releases the guard before rule-set file I/O. Exact head `839afdc461c5f73ea65751d906f2475c6a788ba8`, run `47375748880`: ShellCheck/Packager SUCCESS, Frontend in progress, Rust job not yet reported. No measured router performance claim yet.
7. **Background worker snapshots (#91):** narrow AdGuard inline-host and Smart Detect worker snapshots instead of cloning all `RouterStoreData`. Exact head `d8b39d2630b904fd040c40009e5ac28857b07588`, run `47375390184`: Frontend and ShellCheck/Packager SUCCESS; Rust formatting and Clippy SUCCESS, unit tests/cross-checks still running. Verify output parity and telemetry consistency.
8. **Incremental HTTP header scan (#92):** scan only the three-byte overlap after each TCP read and reduce the initial per-connection buffer from 16 KiB to 8 KiB; the 2 MiB request cap is unchanged. Code-bearing SHA `017ece9864194d4ad9e06b47ab8c6c4ad08574c0`, run `47373755811` was cancelled during the ARMv6/ARMv7 package gate after fmt, Clippy, unit tests and static checks passed; current branch HEAD `f16ecdd50fc78f16d4bdee9f1202ac90a81d00df` is a generated locale-only `[skip ci]` child. The PR is based on #48, unlike #90/#91, so reconcile the stack and qualify the combined API head before merge.

## P2 — cleanup and maintainability

- #80 removes the obsolete compiled LuCI LMO; #82 removes the unreferenced divider SVG and stale SFTP `.env.example`. Both have successful exact-head four-job CI. #84 now carries its own change on top of that stack.
- Keep duplicate PO/POT mirrors: the same blobs are consumed by different frontend and LuCI packaging paths. Keep referenced documentation images and generated Full/Light assets.
- No further safe orphan deletion is established. Audit references, generators, tests, package inputs and runtime consumers before every removal.
- Keep ROADMAP and PROJECT_STATUS concise. Git history is the activity log; do not duplicate request history across documents.

## Acceptance gates

- Full and Light Rust tests, rustfmt, Clippy, pure-Rust dependency audit and required musl cross-checks.
- Frontend tests/build and locale sync; ShellCheck; OpenWrt/Entware package tests.
- Exact-head ARMv6/ARMv7 and ARM64 package qualification; independent archive payload, file mode, metadata and SHA-256 verification.
- Regression tests for REST/UBUS/MCP, generated Core JSON, URI parsing, checked store transactions, backup/rollback and service recovery.
- Read-only on-device version/provenance, RAM and flash checks before any deployment decision.
- For any claimed performance improvement, before/after benchmark on the same target hardware and workload.

## Safety boundary

No merge, release, install, production deployment, router configuration change, service interruption or Tachyon Core modification without explicit authorization. A passing parent or sibling PR does not qualify a combined head.

## 2026-12-04 — performance and lock-boundary work

- **#90 — JSON copies and read-lock duration:** current head `839afdc461c5f73ea65751d906f2475c6a788ba8`, Draft, stacked on #82. Borrows MCP params/arguments; uses a route-only snapshot; redacts owned JSON in place across MCP, diagnostics, REST and UBUS; moves network sends outside store read guards. Run `47375748880` is active on the exact head; ShellCheck/Packager SUCCESS, Frontend in progress, Rust job not yet started. A previous run failed only rustfmt spacing; fixes are in the current head. Route-result parity tests now cover global exclusion, LAN bypass, domain bypass, default section and full-tunnel fallback; extend condition/parental-specific cases if the matcher contract changes. Require exact-head Full/Light/ARM64 qualification before promotion.
- **#91 — background snapshots:** current head `d8b39d2630b904fd040c40009e5ac28857b07588`, Draft, sibling of #90 on #82. Narrows AdGuard/DNS telemetry inputs, Smart Detect 30-second worker snapshots and Smart Detect status construction. Includes snapshot/status regression tests. Run `47375390184` is active on the exact head; Frontend and ShellCheck jobs in progress, Rust job not yet started. Exact-head qualification remains pending.
- Both changes are structural memory/lock reductions; no numeric speedup is claimed until a same-device workload benchmark passes. Keep them Draft; do not merge or deploy.
- Baseline proof: upstream 2.0 commit `0d3109340aad4ccbbce6602b6c9bac3f1a555e13` and fork cleanup head `6fc20c3019956927bb369460edb88ce31cc999f1` have identical 31-file `src/` trees and identical Cargo.toml/Cargo.lock blobs. Fork build and package scripts differ; package sizes from different workflows are not a valid runtime benchmark.
