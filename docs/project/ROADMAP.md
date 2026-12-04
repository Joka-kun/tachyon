# ROADMAP — Tachyon Fork

Last updated: 2026-12-04 16:47 UTC

> Current action list. Historical checkpoints remain in Git history and PR discussions; do not duplicate them here.

## Goal and non-negotiable constraints

- Repository: [Joka-kun/tachyon](https://github.com/Joka-kun/tachyon); upstream: [Dushnilin/tachyon](https://github.com/Dushnilin/tachyon).
- Keep `2.0` as the clean upstream mirror (`0d3109340aad4ccbbce6602b6c9bac3f1a555e13`). Keep the Rust 2.0 work on the qualification/integration line, not legacy `main` or the diverged `product` branch.
- Preserve one Rust control-plane daemon and the separate official `tachyon-core` process. Do not modify Core, router runtime, DNS, WireGuard, firewall, routing, firmware, or running services.
- No merge, promotion, release, install, or deployment without separate authorization. No performance claim without reproducible same-device measurements.
- Prefer mature existing solutions; add no dependency, daemon, database, framework, or abstraction without a demonstrated benefit.
- Delete only files proven unused across source references, generators, tests, packaging and runtime consumers.

## P0 — stabilize the existing change graph

1. **Repair and qualify PR #90.** Previous head `c6e62401d11bcd21141a6134f72454a55ad21b7b` failed Rust Clippy because `explain_route_from_state` was dead-code in the unit-test build. The narrow test-only lint annotation is now committed as `32f02512a21747563db645be098367ffec24384e`. The old failure does not qualify the new head; no workflow run is yet visible for the new commit. Obtain a fresh exact-head CI run and require all four jobs.
2. **Preserve PR #91 as the qualified snapshot candidate.** Head `d8b39d2630b904fd040c40009e5ac28857b07588`; run `47375390184` completed 4/4 SUCCESS, including the ARM64 package job. Keep Draft; do not merge until the sibling performance changes and cleanup base are reconciled. Structural reduction only; no runtime benchmark.
3. **Finish PR #96.** Head `a64f2fcb034f0a68f93c8d4c642b97455a2a4609`; run `47378947452`: Frontend/Locale and ShellCheck/Packager SUCCESS; Rust job still in progress at last check. After this run completes, review the remaining full `RouterStoreData` clone in `tg_bot.rs::observe_and_notify_events`; first map helper consumers, then introduce a narrow snapshot with output-parity tests. Do not edit the branch while its CI is active.
4. **Finish PR #88 and #93.** #88 head `be0806f76c434576d679410b9c79049443d9c3a1`, run `47379344906` active (ShellCheck passed; Frontend and Rust active). #93 head `9283f9a19860dbc0642f0d511814c88f07eb48b2`, run `47378354695` active (Frontend/ShellCheck passed; Rust active). #93 is a structural move of CLI handlers, not a runtime optimization; review `use super::*` imports and command behavior before promotion.
5. **Resolve parser/geo branches without duplication.** #87 head `b96cf3b3e44d007c86165b565decec04cefb0553` and #95 head `d2debc8c86b5c4fc8fb516b4cab2e22397989a03` have no current-head workflow run visible. #94 duplicates the geo boundary already carried by #39; do not merge it separately. Keep the optimized geo allocation work on the single #39 → #48 → #89 line. #92 is based on #48 and must be reconciled with #90 because both touch `api.rs`.
6. **Reconcile the cleanup stack.** #80 head `0779925a6abcdf5900e64699ad1b2927b3097468` has run `47375805717` SUCCESS. #82 head `6fc20c3019956927bb369460edb88ce31cc999f1` had earlier run `47365236027` SUCCESS, while later reruns were cancelled. #84 head `4bd6a88800eab6c7be5c60465a629decd08e1d06` had run `47373433526` SUCCESS; a later rerun was cancelled. Reconcile #80 → #82 → #84 before treating the combined stack as qualified.
7. **Freeze new branches and avoid duplicate work.** There are many open, stacked Draft PRs. Do not create another branch for a small optimization. Reuse an existing stack only after confirming its base, current head, changed files and active CI.
8. **Continue state/transaction correctness only after reconciliation.** Preserve the #57 → #60 → #66 → #73 → #79 dependency chain. Keep explicit partial-edit compare-and-swap, full-replacement semantics, UCI staging/reconciliation, and truthful persisted/applied/verified/rollback receipts. Add failure-injection and restart-recovery tests; do not mechanically replace ignored results.

## P1 — measured architecture and performance

- Complete the safe request-path work in #90: borrowed MCP params, in-place redaction of owned JSON, shorter read-lock duration, and route-only snapshots. Require route-result parity and Full/Light/target CI.
- Complete background snapshot work in #91 and #96. Replace whole-store copies only where a consumer-specific field map proves parity; retain transactional candidate copies.
- Keep HTTP header scanning (#92), URI/CSQTT parsing (#87), geo allocation reduction (#89), and CLI module extraction (#93) separate until the branch DAG is reconciled and exact combined-head CI passes.
- Prototype native OpenWrt package tools (`ipkg-build`, `apk mkpkg`) against exact payload and upgrade tests; keep custom staging, lifecycle scripts, metadata, ABI checks and Entware packaging unless equivalence is proven.
- Evaluate official Rust `rmcp` and OpenWrt `uhttpd-mod-ubus` as adapters, not drop-in replacements. Do not add them until feature graph, API compatibility, cross-target builds, binary size and runtime memory are measured.
- Keep the custom Tokio HTTP server and Thompson-NFA matcher until fuzzing, compatibility tests and target benchmarks establish a net benefit from alternatives.

## P2 — cleanup and maintainability

- Existing proven cleanup: #80 removes the obsolete compiled LuCI `.lmo` artifact and ignores generated `*.lmo`; #82 removes the unreferenced README divider SVG and stale SFTP `.env.example`.
- Keep PO/POT mirrors, generated Full/Light assets, referenced documentation images and `platform_keenetic.rs`; each has a confirmed consumer or packaging role.
- The latest recursive-tree audit found no further proven orphan files. Do not delete based on age, filename, duplicate-looking content, or file size alone.
- Keep `ROADMAP.md` as the current action list, `PROJECT_STATUS.md` as verified repository/CI state, and `ENGINEERING_NOTES.md` as source-backed technical evidence.

## Acceptance gates

- Exact-head Full and Light Rust tests, `cargo fmt`, Clippy, pure-Rust dependency audit and required musl/architecture checks.
- Frontend/locale, ShellCheck, package-builder and service-hook tests.
- Exact-head ARMv6/ARMv7 and ARM64 package qualification; independent archive payload, file mode, metadata and SHA-256 verification.
- Regression tests for URI/config output, REST/UBUS/MCP behavior, state transactions, backup/rollback and service recovery.
- Same-device before/after benchmark for any performance claim: same Core binary, config, edition, workload, warm-up and measurement window; record p50/p95 latency, peak RSS and CPU.
- Read-only device provenance, RAM and flash checks before any deployment decision.

## Next action

Get a fresh exact-head CI run for #90's lint fix, allow the active #96/#88/#93 runs to finish, then reconcile the performance and cleanup branch DAG before any further source refactor or promotion.