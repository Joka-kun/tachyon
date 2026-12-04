# Tachyon Fork — project status

Last checked: 2026-12-05

> Live GitHub snapshot. Recheck exact refs and CI before rebasing, merging, promoting or deploying. Historical evidence is retained in ENGINEERING_NOTES.md and PR discussions.

## Repository

- Fork: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- Upstream mirror `2.0`: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Rust integration baseline: `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`, 90 commits ahead / 0 behind upstream `2.0`.
- `main` is the historical ucode line; `product` is separate and diverged. Neither is the default Rust 2.0 integration base.
- Canonical engineering docs live in PR #42, branch `docs/project-source-of-truth-20261204`; use the live PR head rather than pinning a self-referential SHA here.

## Architecture invariants

- One Rust control-plane daemon; separate upstream-owned `tachyon-core`.
- OpenWrt uses procd/UCI/ubus; Entware and other firmware integrations remain supported.
- REST, UBUS, MCP and Telegram are adapters over shared domain operations.
- One canonical persistent state owner and validated/rollback-capable transaction path; stale-candidate conflict protection for Telegram menu mutations remains an explicit audit item.
- Preserve config JSON, routing, DNS, WireGuard, firewall, UCI/LuCI batch apply, backup/rollback, upgrade and restart semantics.
- No Core changes, router writes or service restarts.

## Active and qualified PRs

| PR | Head | Exact-head CI | State |
|---|---|---|---|
| [#99](https://github.com/Joka-kun/tachyon/pull/99) — telemetry/read projections | `4c5cb822391f2ab53b2caef223ab16d98bc49372` | [47427285511](https://github.com/Joka-kun/tachyon/actions/runs/47427285511): 4/4 PASS, including ARMv6/ARMv7 and ARM64 package | Draft; retargeted to #119; diverged/non-mergeable |
| [#138](https://github.com/Joka-kun/tachyon/pull/138) — device projection | `1a2ba68751059175ce50a1cd9dbb81349d33be49` | Previous code-bearing head `b87645a3` run `47429563614`: 4/4 PASS and ARM64 artifact verified; current docs-only head run `47432938522` in progress | Draft; code-only child of #99 |
| [#137](https://github.com/Joka-kun/tachyon/pull/137) — geo/sync boundaries | `7914893e994a650a86d9fbc041d4fcf270469a5a` | [47426566459](https://github.com/Joka-kun/tachyon/actions/runs/47426566459): compile/test API mismatches on stale base | Closed unmerged; superseded by #119 |
| [#97](https://github.com/Joka-kun/tachyon/pull/97) — Doctor/AI Doctor/FakeIP snapshots | `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` | [47393619910](https://github.com/Joka-kun/tachyon/actions/runs/47393619910): 4/4 PASS on older parent | Draft; rebase/requalify |
| [#98](https://github.com/Joka-kun/tachyon/pull/98) — UBUS Leak Check snapshot | `8e71835dc22eb2db7c793b5a215704ef00f2db05` | [47393635533](https://github.com/Joka-kun/tachyon/actions/runs/47393635533): 4/4 PASS on older parent | Draft; rebase/requalify |
| [#100](https://github.com/Joka-kun/tachyon/pull/100) — API bootstrap snapshot | `ab107d3fbc969070fc43e66385296146f1a6720d` | [47392969543](https://github.com/Joka-kun/tachyon/actions/runs/47392969543): 4/4 PASS on older parent | Draft; rebase/requalify |
| [#119](https://github.com/Joka-kun/tachyon/pull/119) — integrated geo/sync | `411f4d83271227398341a1663647505361e25280` | [47421169815](https://github.com/Joka-kun/tachyon/actions/runs/47421169815): 4/4 PASS on this exact head | Draft; older #125/#99 parent |
| [#125](https://github.com/Joka-kun/tachyon/pull/125) — telemetry integration | `15877bf2b6f4e42f69e6080e60665ee2d5b862d0` | [47418416011](https://github.com/Joka-kun/tachyon/actions/runs/47418416011): 4/4 PASS on this exact head | Draft; earlier #99 parent |
| [#105](https://github.com/Joka-kun/tachyon/pull/105) — combined snapshot parent | `253032fbdacc70ab12dbe6ed0c033445e6a90250` | [47411287623](https://github.com/Joka-kun/tachyon/actions/runs/47411287623): 4/4 PASS; ARM64 provenance verified | Draft; qualified parent |
| [#42](https://github.com/Joka-kun/tachyon/pull/42) — canonical docs | branch `docs/project-source-of-truth-20261204` | Docs-only migration; live head is tracked by PR | Open; unmerged |

### Artifact provenance — PR #99

- Qualified ARM64 artifact ID: `15893182138`.
- Artifact name: `product-openwrt-aarch64-2.0.0-ci-4c5cb822391f2ab53b2caef223ab16d98bc49372`.
- Artifact ZIP SHA-256: `ab747d9db44fe8411ecdec3c6d339c83b8866f0262d36d829d824708d68ff77c`.
- The job verified the tested-source binding, equality of APK/IPK embedded binaries to the built release binary, AArch64 ELF identity, static linking and SHA256SUMS. Artifact is qualification evidence only; it has not been promoted or installed.

## Branch graph blockers

- PR #99 now targets PR #119 head `411f4d83271227398341a1663647505361e25280`. Compare #119 → #99 is diverged, 41 ahead / 153 behind, merge base `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`. #119 is based on #125 head `15877bf2b6f4e42f69e6080e60665ee2d5b862d0`, which is based on qualified #105 head `253032fbdacc70ab12dbe6ed0c033445e6a90250`.
- Against the common ancestor, #99 has 41 unique commits and #125 has 149. #99-only files: `src/config_gen.rs`, `src/store.rs`, `src/tg_bot/menus.rs`; shared files requiring semantic merge: `src/tg_bot.rs`, `src/tg_bot/tests.rs`; #125-only files: `.github/workflows/ci.yml`, `.gitignore`, `src/ai_doctor.rs`, `src/api.rs`, `src/crypto_gen.rs`, `src/diagnostics.rs`, `src/mcp.rs`, `src/smart_detect.rs`, `src/ubus_bridge.rs`.
- #138 is 14 commits ahead / 0 behind #99 at current head `1a2ba68751059175ce50a1cd9dbb81349d33be49`. Its three documentation copies have been removed after prior exact-head run `47429563614` passed 4/4. Current PR diff is limited to `src/config_gen.rs`, `src/store.rs` and `src/tg_bot/menus.rs`; new exact-head run `47432938522` is in progress.

- #97/#98/#100 are older-parent snapshot branches. #97 changes diagnostics/store; #98 changes diagnostics/store/UBUS; #100 changes API only. #97/#98 overlap in the projection-base boundary and need a single reconciled implementation. Their old-parent 4/4 runs do not qualify a #119-based combined head.
- #137 is closed without merge: exact blob checks show its geo/sync and store/platform extraction is already in #119; the remaining workflow difference is comment-only and its menu diff is formatting-only. #119 is four commits ahead of #125 and passed 4/4 on its exact head, but must be reconciled with current #99 before promotion.
- Repository snapshot: 59 open PRs and at least 100 listed branches. Freeze new optimization branches until parent-first reconciliation is complete.

## Performance and cleanup evidence

- At #99 head, Telegram menus have 0 read-only full-store clones and 0 full-`LiveTelemetry` clones. Twenty-three full-store clones remain only in checked mutation/transaction paths (21 regular + 2 device).
- #138 narrows live telemetry copying to `lan_devices` and consolidates device indexes. Detail-only indexes are currently also built for list/WOL paths; benchmark/review before further complexity.
- No same-device runtime benchmark or numeric speedup is claimed.
- Cleanup audit: 632 tracked blobs / 29,419,092 bytes; no new orphan identified. Preserve locale mirrors, generated assets, tests, fixtures, screenshots, platform adapters and package inputs.
- No new tracked files were deleted in this continuation.

## Operational constraints

No router writes, service restarts, package install, release, promotion, deployment, merge, force-push, destructive history rewrite or Tachyon Core change without separate explicit authorization. Preserve the historical `SERVICE_RUNNING_HOLD` and local workspace integrity hold.

## 2026-12-04 21:45 UTC — parent branch retarget and divergence

- PR #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372`; base now points to PR #119 head `411f4d83271227398341a1663647505361e25280`. Exact compare: diverged, 41 ahead / 153 behind, merge base `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`. GitHub reports dirty/non-mergeable.
- Compare lists five overlapping Rust paths: `src/config_gen.rs`, `src/store.rs`, `src/tg_bot.rs`, `src/tg_bot/menus.rs`, `src/tg_bot/tests.rs`. Do not copy entire files or assume that a clean diff implies semantic compatibility.
- PR #119 head `411f4d83271227398341a1663647505361e25280`, base #125 head `15877bf2b6f4e42f69e6080e60665ee2d5b862d0`; Draft, clean/mergeable, with earlier #99 snapshot `33e61a5`.
- PR #99 exact-head CI remains 4/4 PASS on `4c5cb822...`; qualification is for that head only and does not qualify a rebased combined head.
- PR #138 remains based on #99 head `4c5cb822...`; keep it Draft until the parent is reconciled and its own ARM package job completes.
- Required next operation: parent-first Git rebase/port with conflict review, then full combined CI and package provenance. No merge, force-push, package promotion or deployment.

## 2026-12-04 21:47 UTC — overlap review

- PR #119 changes `config_gen.rs`, `store.rs`, `tg_bot/menus.rs`, and adds `geo.rs` and `sync_primitives.rs`; it also changes platform/main/CI wiring.
- PR #99 changes `config_gen.rs`, `store.rs`, `tg_bot.rs`, `tg_bot/menus.rs`, and `tg_bot/tests.rs` relative to #119.
- Conflict hotspots: `menus.rs` (schedule/server-client/guest/parental views), `store.rs`, and `config_gen.rs`. Preserve #119's new geo/sync modules and platform boundaries; preserve #99's later telemetry, notification-policy and menu snapshot work.

## 2026-12-04 21:50 UTC — #138 package qualification progress

- #138 exact-head run `47429563614`: ShellCheck/Packager, Frontend/Locale, Rust formatting, Clippy, unit tests, service-probe, Pure-Rust musl audit, MIPS32, musl cross-targets and ARMv6/ARMv7 package build all PASS.
- Separate ARM64 job `145388809171`: source identity and native architecture PASS; package build, ELF evidence and artifact upload are still in progress.
- #138 remains Draft and based on #99 head `4c5cb822...`. #99 is now based on #119 head `411f4d832...` but is diverged 41 ahead / 153 behind and dirty. Do not merge or rebase #138 before resolving the parent.


### Artifact provenance — PR #138 (previous code-bearing head)

- Artifact ID: `15894500279`; artifact name `product-openwrt-aarch64-2.0.0-ci-b87645a3fa73eec425446de133386d70f4d93a3f`.
- Artifact ZIP size: 8,391,925 bytes; ZIP SHA-256: `852c7c11a75f055ac469094fd6121087f6bd02f2ca0763a96b1e426b6dacd9cf`.
- `source_commit` and `tested_source_commit`: `b87645a3fa73eec425446de133386d70f4d93a3f`.
- Binary SHA-256: `6f334c3cebccf1c737fd9ed47bb5be733ad0f96606f92af49efd8342ff516e21`; payload size 5,174,728 bytes.
- APK SHA-256: `0e409490f2993115d85ed732275b1a634988fee84b15f126b190db1494428689`; IPK SHA-256: `cf03bf79c30935c27f0a0ff743fe29e56e6d58d243dce82a75d5889b0518b4ca`.
- Independent inspection confirmed APK/IPK embedded binaries are byte-identical, ELF is AArch64 with no dynamic interpreter, and every entry in `SHA256SUMS` matches.
- Current #138 head `1a2ba68751059175ce50a1cd9dbb81349d33be49` changes documentation scope only; the three code-file blob SHAs are identical to the artifact's code-bearing head. Exact-head run `47432938522` remains required before qualification is attributed to the new commit.
