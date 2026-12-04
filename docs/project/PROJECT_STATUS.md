# Tachyon Fork — project status

Last updated: 2026-12-04 16:47 UTC

## Repository and upstream

- Fork: [Joka-kun/tachyon](https://github.com/Joka-kun/tachyon); upstream: [Dushnilin/tachyon](https://github.com/Dushnilin/tachyon).
- Upstream mirror `2.0`: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Rust integration/qualification base: `qualification/product-upstream-20261204`, previously measured at `3820165767c77011d4fcd39957b8ed8322f09f80` (90 commits ahead / 0 behind upstream; 12 changed paths, no Rust source paths in that fork delta).
- `main` is the historical ucode line; `product` is diverged. Neither is the Rust 2.0 qualification base.
- Canonical documentation branch: `docs/project-source-of-truth-20261204`; documentation PR #42 remains open and unmerged. This update changes documentation only.

## Current PR and CI state

| PR | Current head | Verified state |
|---|---|---|
| #90 JSON/MCP/route performance | `32f02512a21747563db645be098367ffec24384e` | Previous head `c6e62401d11bcd21141a6134f72454a55ad21b7b` failed Clippy on test-only dead code in `explain_route_from_state`. Added a test-only `dead_code` allowance without changing production cfg. No workflow run is yet visible for the new head; not qualified. |
| #91 AdGuard/Smart Detect snapshots | `d8b39d2630b904fd040c40009e5ac28857b07588` | Run `47375390184` completed 4/4 SUCCESS, including ARM64 package. Draft; not merged. |
| #96 Telegram/AI Doctor telemetry snapshots | `a64f2fcb034f0a68f93c8d4c642b97455a2a4609` | Run `47378947452`: Frontend/Locale and ShellCheck/Packager SUCCESS; Rust job in progress at last check. |
| #88 manual rollback receipts | `be0806f76c434576d679410b9c79049443d9c3a1` | Run `47379344906` in progress; ShellCheck passed, Frontend and Rust active. |
| #93 UBUS CLI module extraction | `9283f9a19860dbc0642f0d511814c88f07eb48b2` | Run `47378354695` in progress; Frontend and ShellCheck passed, Rust active. Structural refactor only. |
| #94 duplicate geo extraction | `57e0c0a52968476b40d9986d0d59144378c87a49` | Run `47378623008` in progress at last check. Duplicate of geo boundary already carried by #39; do not merge separately. |
| #87 WDTT/CSQTT parser | `b96cf3b3e44d007c86165b565decec04cefb0553` | Open Draft; no current-head workflow run found. |
| #95 URI dispatcher extraction | `d2debc8c86b5c4fc8fb516b4cab2e22397989a03` | Open Draft; no current-head workflow run found. |
| #92 incremental HTTP header scan | `dbb48c7f25dc290c02b697f5f6ba6328df010a99` | Open Draft; no current-head workflow run found. Reconcile with #90 because both touch `api.rs`. |
| #80 LMO cleanup | `0779925a6abcdf5900e64699ad1b2927b3097468` | Run `47375805717` SUCCESS. |
| #82 repository cleanup | `6fc20c3019956927bb369460edb88ce31cc999f1` | Earlier run `47365236027` SUCCESS; later reruns cancelled. Stack still needs reconciliation with #80. |
| #84 DNS self-test dedup | `4bd6a88800eab6c7be5c60465a629decd08e1d06` | Run `47373433526` SUCCESS; later rerun cancelled. Draft and not merged. |

Workflow runs are recorded against exact commit SHAs. Generated PO/POT-only commits may make branch HEAD differ from the code-bearing SHA; a parent/sibling PASS does not qualify a combined head.

## Architecture and performance findings

- Target shape remains one Rust control-plane daemon plus the separate official `tachyon-core` process, with native OpenWrt and Entware adapters. No new daemon/database/framework is justified.
- #90 reduces owned JSON-tree copies, borrows MCP request params, shortens selected read-lock lifetimes and uses a route-only snapshot. Its new lint fix still requires fresh exact-head CI.
- #91 narrows AdGuard inline-rule inputs and Smart Detect worker/status snapshots. Its exact-head CI passed all four jobs.
- #96 narrows the live telemetry copied by AI Doctor and Telegram. Source review found one remaining whole-store clone in `tg_bot.rs::observe_and_notify_events`: `state.data.read().await.clone()`. This still duplicates unrelated store data, including outbound-source/cache and other large collections. The helper call graph (`build_telemetry_tag_display_map`, `resolve_telemetry_tag_display_name`, notification helpers and section/Clash observers) must be mapped before replacing it with a narrow snapshot.
- These are structural allocation/lock reductions. No numerical CPU, RSS, throughput or latency improvement has been measured.

## Cleanup evidence

- #80 removes the proven obsolete generated LuCI `.lmo` artifact and adds a generic `*.lmo` ignore rule.
- #82 removes the unreferenced README divider SVG and stale SFTP `.env.example`.
- Keep duplicate PO/POT mirrors: separate frontend/LuCI packaging consumers exist. Keep referenced screenshots/assets and `src/platform_keenetic.rs` (used by `src/sys_info.rs`).
- Latest cleanup audit found no additional proven orphan files. No further deletion is currently justified.

## Router and Core safety

- Router snapshot remains read-only: ARM64/aarch64, reported Tachyon `2.0.0-rc.5`, Core running. Exact installed package/source SHA is not tied to a repository artifact.
- Router audit previously returned `SERVICE_RUNNING_HOLD`; do not stop services to bypass the hold.
- No router package install, service restart, reboot, configuration change, firmware operation, or Tachyon Core modification occurred in this work cycle.
- No merge, promotion, release or production deployment occurred.