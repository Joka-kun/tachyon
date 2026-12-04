# Tachyon Fork — project status

Last updated: 2026-12-04 (UTC)

> Live GitHub snapshot. Recheck exact refs and CI before rebasing, merging, promoting or deploying. Historical evidence is in ENGINEERING_NOTES.md and PR discussions.

## Repository

- Fork: `Joka-kun/tachyon`.
- Upstream: `Dushnilin/tachyon`.
- Upstream mirror `2.0`: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Rust integration baseline: `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`; 90 commits ahead / 0 behind upstream at the recorded comparison.
- `main` is the historical ucode line. `product` is a separate product branch. Neither is the default base for the current Rust 2.0 qualification work.
- Canonical engineering docs are maintained in PR #42, branch `docs/project-source-of-truth-20261204`; PR remains open/unmerged.

## Invariants

- One Tachyon control-plane daemon and separate upstream Tachyon Core.
- OpenWrt uses native procd/UCI/ubus/networking; Entware and other firmware adapters remain supported.
- One canonical persistent store and one checked mutation/transaction owner.
- REST, UBUS, MCP and Telegram are adapters over shared operations.
- Preserve config, routing, DNS, WireGuard, firewall, backup/rollback, update and restart semantics.
- No Tachyon Core changes, router writes, service restarts, package promotion or deployment.

## Active and qualified PRs

| PR | Purpose | Exact head | CI evidence | State |
|---|---|---|---|---|
| [#99](https://github.com/Joka-kun/tachyon/pull/99) | Pure-Rust telemetry and narrow read snapshots | `4c5cb822391f2ab53b2caef223ab16d98bc49372` | Run [47427285511](https://github.com/Joka-kun/tachyon/actions/runs/47427285511): Frontend, ShellCheck, rustfmt, Clippy, tests, service-probe, Pure-Rust, MIPS32 and musl cross-target gates PASS; ARMv6/ARMv7 package build running | Draft; stale base; non-mergeable |
| [#138](https://github.com/Joka-kun/tachyon/pull/138) | Unified Telegram device projections and populated Core-config parity fixture | `b87645a3fa73eec425446de133386d70f4d93a3f` | Run [47429563614](https://github.com/Joka-kun/tachyon/actions/runs/47429563614): ShellCheck/Packager PASS; Frontend/Locale running; Rust/package gates pending | Draft; based on current #99 |
| [#137](https://github.com/Joka-kun/tachyon/pull/137) | Geo and portable synchronization boundaries | `7914893e994a650a86d9fbc041d4fcf270469a5a` | Run [47426566459](https://github.com/Joka-kun/tachyon/actions/runs/47426566459): ShellCheck/Frontend PASS; Rust compile failed on stale parent APIs/fixtures | Draft; stale base; non-mergeable |
| [#119](https://github.com/Joka-kun/tachyon/pull/119) | Integrated geo/sync boundary on older telemetry stack | `411f4d83271227398341a1663647505361e25280` | Run [47421169815](https://github.com/Joka-kun/tachyon/actions/runs/47421169815): 4/4 PASS on this exact head | Draft; based on older #125/#99 parent |
| [#125](https://github.com/Joka-kun/tachyon/pull/125) | Telegram telemetry stack on combined snapshot parent | `15877bf2b6f4e42f69e6080e60665ee2d5b862d0` | Run [47418416011](https://github.com/Joka-kun/tachyon/actions/runs/47418416011): 4/4 PASS on this exact head | Draft; contains older #99 head `33e61a5` |
| [#105](https://github.com/Joka-kun/tachyon/pull/105) | Combined AdGuard + Telegram snapshot parent | `253032fbdacc70ab12dbe6ed0c033445e6a90250` | Run [47411287623](https://github.com/Joka-kun/tachyon/actions/runs/47411287623): 4/4 PASS, ARM64 artifact provenance verified | Draft; qualified parent |
| [#42](https://github.com/Joka-kun/tachyon/pull/42) | Canonical engineering documentation | Branch `docs/project-source-of-truth-20261204` | Docs-only changes; current branch head is rechecked separately | Open, unmerged |

A successful historical run applies only to its exact head. It does not qualify current descendants, rebases or combined branches.

## Branch graph

- #99 current head `4c5cb822391f2ab53b2caef223ab16d98bc49372` is based on `d38745b49600e9b88c718caaaae4d6425ba86c6a`; GitHub reports the PR non-mergeable.
- #138 is 11 commits ahead / 0 behind current #99 and is the current Telegram device follow-up.
- #137 is based on older #99 head `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef`; compared with current #99 it is diverged (10 ahead / 14 behind).
- #125 is a qualified integration parent, but current #99 compared with #125 is diverged (41 ahead / 149 behind). Use range-diff and source-level reconciliation; do not blindly merge.
- #119 is a qualified geo/sync integration candidate on the older #125/#99 parent. It is not qualification of the current #99 head.
- Repository snapshot: 59 open PRs and at least 100 listed branches. Freeze new optimization branches until this graph is reduced and reconciled.

## Current architecture evidence

- The Telegram read-only menu path has 0 full `RouterStoreData` clones and 0 full `LiveTelemetry` clones at the current #99 parent. Twenty-three full-store clones remain in checked mutation/transaction paths and are intentionally retained.
- PR #138 consolidates the device list/detail snapshots. It copies only `lan_devices` from live telemetry and builds route/exclusion/label indexes in one pass. Registry overlays, first-match route precedence, live-MAC precedence, sorting and six-section truncation are covered by regression tests.
- `core_config_projection()` retains the fields consumed by Core config generation; Telegram contributes only `bot_proxy_section`. Bot token, webhook secret, admin IDs and unrelated Telegram state are excluded.
- Structural copy/allocation reductions are not measured runtime speedups. Same-device benchmarks remain outstanding.
- No new Cargo dependency, store schema change or Core change is introduced by the current projection work.

## Cleanup

- The verified cleanup stack removes the obsolete compiled Russian `.lmo`, orphan README divider SVG and stale SFTP `.env.example` from the qualification ancestry.
- `tmp_msg.txt` cleanup is isolated to legacy `main`; it is absent from the Rust 2.0 integration baseline.
- PO/POT locale mirrors, generated frontend/LuCI assets, screenshots, tests, fixtures, platform adapters and package inputs are retained.
- No new file deletion is justified by #99/#138. No bulk deletion or history rewrite.

## Local workspace and router safety

- The Home Lab VPN working copy previously reported `HOLD_INVALID_INDEX_RECEIPT`, 27 untracked entries and two modified journal files. This workspace has not been inspected or modified in this update; preserve it.
- Last router snapshot is historical and was not refreshed. Preserve `SERVICE_RUNNING_HOLD`; do not stop/restart services or deploy to bypass it.
- No router configuration writes, service interruption, Tachyon Core changes, merge, release, install or deployment are authorized by this project request.
