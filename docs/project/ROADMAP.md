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

1. **Build/cleanup stack:** #78 and #82 have exact-head 4/4 CI PASS. #80 adds the generalized `*.lmo` ignore rule and removes the tracked compiled dictionary; current head `0779925a6abcdf5900e64699ad1b2927b3097468`, run `47375805717`: Frontend/ShellCheck, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit and MIPS32 audit PASS; musl cross-compilation is in progress and package build is pending. #84 is stacked on #82 via merge commit `4bd6a88800eab6c7be5c60465a629decd08e1d06`; its diff relative to #82 is only `src/main.rs`. Run `47373433526`: Frontend/ShellCheck, all Rust checks/tests, musl cross-compilation and ARM64 package gate PASS. Artifact `15860744410` was independently inspected: source/tested-source SHA and extracted APK/IPK binary SHA match; expected UI asset is present and removed files are absent. No package installed or router touched. Keep both #80 and #84 Draft until exact-head qualification completes.
2. **WDTT/CSQTT parser:** #87 is stacked on #48. Current exact HEAD `5a0d85ea7c4b07bfb71f32e739695ee6ea9c2662` includes shared Base64/URI helper extraction, five URI helper regression tests, single-pass CSQTT query normalization and the plain-URI no-intermediate-Vec path. Run `47375948974` is active on this exact head; Frontend and ShellCheck PASS, Rust unit tests are running after formatting/Clippy. No final cross-target/package qualification yet.
3. **Manual rollback receipts:** #88 is stacked on #75. Code-bearing SHA `2ce53732463564c163570483ec02c67694a2f383` passed run `47370522160` (4/4) and produced ARM64 artifact `15859443278`. Current HEAD `9ae96bed612967ab2b8d973cbd5020ed6330043a` adds a `.github/workflows/ci.yml` change (+60/-13) and generated locale/frontend timestamps; it has no exact-head run. The artifact qualifies the code-bearing parent, not the latest branch head. No package was installed and no router was deployed.
4. **Geo allocation change:** #89 is a sibling of #87 on #48. Current exact HEAD `ca21a24c09196ede72d53d7764a8164112cf3372`; run `47376023912` is active. ShellCheck PASS; Rust Clippy and Frontend locale/CI are running. ASCII labels avoid temporary case-conversion Strings while non-ASCII labels retain the Unicode path. Do not claim runtime performance gain without a same-device benchmark.
5. **Branch hygiene:** retain the existing PR DAG and avoid new parallel promotion lines. #83 targets legacy `main`; `tmp_msg.txt` is absent from the Rust 2.0 integration tree. Reconcile sibling stacks before merge.

6. **State and transaction correctness:** baseline source scan found 31 ignored Core apply results in `api.rs`, 13 ignored UCI-sync results in `ubus_bridge.rs`, and a compatibility persistence helper that discards file-write errors. Reconcile #57 → #60 → #66 → #73 and #79 before creating another transaction branch. Define one canonical store plus explicit UCI staging/reconciliation, compare-and-swap partial edits, explicit full-replacement semantics, and truthful persisted/applied/verified/rollback receipts. Add failure-injection and restart-recovery tests; do not mechanically replace ignored results.

## P1 — optimize the fork-owned delta first

1. **Package builder:** prototype OpenWrt-native `ipkg-build` and `apk mkpkg` for archive assembly. Keep custom staging, lifecycle scripts, metadata, ELF/ARM ABI validation and package verification unless native equivalents pass exact payload and upgrade tests. Keep the Entware tarball path separate.
2. **MCP:** evaluate official Rust `rmcp` 3.12.1 (released 2026-12-02), which implements stable `2026-07-28` and remains compatible with earlier stable versions. The SDK's `server` feature brings `schemars`, `uuid`, `pastey` and additional core crates; Streamable HTTP adds `http`, `http-body`, `http-body-util`, `bytes`, `sse-stream`, `tokio-stream`, `rand` and Tower service support. Tachyon currently owns a raw Tokio TCP HTTP server, so RMCP's Tower service is not a drop-in replacement. Do not add the dependency until the adapter/HTTP-host design, feature graph, cross-target builds, binary size, RAM and tool/resource compatibility are proven.
3. **OpenWrt HTTP/UBUS:** evaluate `uhttpd-mod-ubus`/rpcd as an OpenWrt-only adapter, not a universal replacement. It does not cover the current REST/MCP API or Entware/Keenetic/Merlin targets.
4. **Internal Rust boundaries:** preserve the upstream base and keep fork-only patches narrow. Split `config_gen.rs`, `ubus_bridge.rs`, `store.rs` or `core_mgr.rs` only after a call-site/side-effect map proves an independently owned boundary; file size alone is insufficient.
5. **HTTP and regex:** keep the custom Tokio HTTP server and Thompson-NFA matcher until fuzzing, compatibility tests and target resource benchmarks show a net benefit from Hyper/Axum or `regex-lite`.

6. **Request-path allocations and lock duration (#90):** in-place JSON redaction avoids rebuilding owned JSON object/array trees; MCP borrows request params; API responses release store read guards before redaction/send; `route_explain` uses a route-only snapshot. Exact head `23b81e105a9de87b3884e11e6a3916f07d0678cc`, run `47376577748` completed FAILURE at `cargo fmt --check` in `src/diagnostics.rs` (ShellCheck/Packager and Frontend PASS). Reformat and rerun before qualification. Added route-result parity coverage for global exclusion, LAN bypass, domain bypass, default section and full-tunnel fallback. No measured router performance claim yet.
7. **Background worker snapshots (#91):** narrow AdGuard inline-host and Smart Detect worker snapshots instead of cloning all `RouterStoreData`; Smart Detect status now builds its public payload from borrowed store state instead of cloning the full store. Exact head `d8b39d2630b904fd040c40009e5ac28857b07588`, run `47375390184`: Frontend and ShellCheck/Packager PASS; Rust formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit, MIPS atomics and cross-target checks PASS; ARMv6/ARMv7 package build is in progress. Added a public status-payload regression test.
8. **Incremental HTTP header scan (#92):** scan only the three-byte overlap after each TCP read and reduce the initial per-connection buffer from 16 KiB to 8 KiB; the 2 MiB request cap is unchanged. Code-bearing SHA `bfa5038b6ea8a29cf37fe69e84d954e99a8f59f7`; current HEAD `dbb48c7f25dc290c02b697f5f6ba6328df010a99` is generated locale-only. Run `47376015091`: ShellCheck/Frontend PASS; ARMv6/ARMv7 package build is in progress. Tests cover every two-chunk split and byte-at-a-time reads. Existing borrowed HTTP header/request-line parsing from upstream #657/#658 is already present; do not port it again. The PR is based on #48, unlike #90/#91, so reconcile the stack before merge.

## P2 — cleanup and maintainability

- #80 removes the generated LuCI `.lmo` artifact and now ignores generated `*.lmo` files generically; its current CI run is active (Frontend/ShellCheck PASS, Rust setup running). #82 removes the unreferenced divider SVG and stale SFTP `.env.example`; README.md/README.en.md contain no reference to the divider, and the frontend npm scripts do not consume the SFTP env template. #82 exact-head CI passed 4/4. #83 removes only a temporary note from legacy `main`; it is not part of the 2.0 integration line.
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

- **#90 — JSON copies and read-lock duration:** current HEAD `b2d4cf9e6544d8665eb35708400fbe9ae92c193e`, Draft, stacked on #82. Borrows MCP params/arguments; uses a route-only snapshot; redacts owned JSON in place across MCP, diagnostics, REST and UBUS; moves response sends outside store read guards. Exact-head run `47377342243` is active; ShellCheck/Packager SUCCESS; Frontend running; Rust job has not started yet. Earlier runs were cancelled or failed only rustfmt; do not transfer their results to the current head. Route-result parity tests cover global exclusion, LAN bypass, domain bypass, default section and full-tunnel fallback. Require exact-head Full/Light/ARM64 qualification before promotion.
- **#91 — background snapshots:** current HEAD `d8b39d2630b904fd040c40009e5ac28857b07588`, Draft, sibling of #90 on #82. Narrows AdGuard/DNS telemetry inputs, Smart Detect worker snapshots and status construction. Run `47375390184`: Frontend and ShellCheck SUCCESS; Rust formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit, MIPS atomic check and musl target checks SUCCESS; ARMv6/ARMv7 package build still running. Exact-head qualification remains pending.
- **#92 — incremental HTTP header scan:** based on #48, not #82. Code-bearing SHA `017ece9864194d4ad9e06b47ab8c6c4ad08574c0`; run `47373755811` was cancelled during ARMv6/ARMv7 package qualification after formatting, Clippy, unit tests and static checks passed. Current branch HEAD `f16ecdd50fc78f16d4bdee9f1202ac90a81d00df` is generated locale-only `[skip ci]`; it does not qualify the code-bearing commit. The incremental scanner uses a three-byte overlap and halves the initial per-connection header buffer from 16 KiB to 8 KiB; the 2 MiB request cap is unchanged.
- These are structural memory/lock reductions; no numeric speedup is claimed until same-device workload benchmarks pass. Keep the PRs Draft; do not merge or deploy. #92 and #90 both touch `api.rs` on different bases; reconcile the branch DAG and run combined-head CI.
- Remaining read-only full-store clone candidates: telemetry, doctor/leak probes and selected UBUS status paths. Keep transactional candidate clones. The current matcher-only route snapshot is not sufficient for engine route trace: the engine builder reads extra DNS/IPv6/firewall/TUN settings and outbound-source metadata, and calls `resolve_section_outbound_tags`, which currently invokes the full core-config compiler. See `ENGINEERING_NOTES.md` before attempting further narrowing.
- Baseline proof: upstream 2.0 commit `0d3109340aad4ccbbce6602b6c9bac3f1a555e13` and fork cleanup head `6fc20c3019956927bb369460edb88ce31cc999f1` have identical 31-file `src/` trees and identical Cargo.toml/Cargo.lock blobs. Fork build and package scripts differ; package sizes from different workflows are not a valid runtime benchmark.