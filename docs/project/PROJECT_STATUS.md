# Tachyon Fork — project status

Last checked: 2026-12-05

> Live GitHub snapshot. Recheck exact refs and CI before rebasing, merging, promoting or deploying. Historical evidence remains in ENGINEERING_NOTES.md and PR discussions.

## Repository

- Fork: Joka-kun/tachyon; upstream: Dushnilin/tachyon.
- Upstream mirror 2.0: 0d3109340aad4ccbbce6602b6c9bac3f1a555e13.
- Rust integration baseline: integration/product-upstream-20261204 at 3820165767c77011d4fcd39957b8ed8322f09f80, 90 commits ahead / 0 behind upstream 2.0.
- main is the historical ucode line; product is separate and diverged. Neither is the default Rust 2.0 integration base.
- Canonical engineering docs: PR #42, branch docs/project-source-of-truth-20261204, open and mergeable. This PR owns ROADMAP, PROJECT_STATUS, ARCHITECTURE, ENGINEERING_NOTES and CLEANUP_AUDIT.

## Architecture invariants

- One Rust control-plane daemon; separate upstream-owned tachyon-core.
- OpenWrt uses procd/UCI/ubus; Entware and other firmware integrations remain supported.
- REST, UBUS, MCP and Telegram are adapters over shared domain operations.
- One canonical persistent state owner, checked mutation path and lifecycle owner.
- Preserve config JSON, routing, DNS, WireGuard, firewall, UCI/LuCI batch apply, backup/rollback, upgrade and restart semantics.
- No Core changes, router writes or service restarts.

## Active and qualified PRs

| PR | Head / parent | Exact-head evidence | State |
|---|---|---|---|
| [#105](https://github.com/Joka-kun/tachyon/pull/105) — combined snapshot parent | 253032fbdacc70ab12dbe6ed0c033445e6a90250 | [47411287623](https://github.com/Joka-kun/tachyon/actions/runs/47411287623): 4/4 PASS, ARM64 provenance verified | Draft; qualified parent |
| [#125](https://github.com/Joka-kun/tachyon/pull/125) — telemetry stack | 15877bf2b6f4e42f69e6080e60665ee2d5b862d0, based on #105 | [47418416011](https://github.com/Joka-kun/tachyon/actions/runs/47418416011): 4/4 PASS | Draft; qualified exact head |
| [#119](https://github.com/Joka-kun/tachyon/pull/119) — geo/sync + diagnostics snapshots | e851fc7d34c5d866aa8f9e1a67e93733d047e31d, based on #125 | [47421169815](https://github.com/Joka-kun/tachyon/actions/runs/47421169815): prior head 4/4 PASS; [47435173331](https://github.com/Joka-kun/tachyon/actions/runs/47435173331): Frontend/Locale + ShellCheck PASS, Rust job running | Draft; exact-head qualification pending |
| [#99](https://github.com/Joka-kun/tachyon/pull/99) — telemetry/read projections | 4c5cb822391f2ab53b2caef223ab16d98bc49372, targets #119 branch now at e851fc7 (PR metadata still says base 411f4d8) | [47427285511](https://github.com/Joka-kun/tachyon/actions/runs/47427285511): 4/4 PASS including ARMv6/ARMv7 and ARM64 | Draft; 41 ahead / 154 behind; dirty/non-mergeable |
| [#138](https://github.com/Joka-kun/tachyon/pull/138) — Telegram device projection | 1a2ba68751059175ce50a1cd9dbb81349d33be49, child of #99 | Previous source head b87645a, run [47429563614](https://github.com/Joka-kun/tachyon/actions/runs/47429563614): 4/4 PASS. Exact cleanup-head run [47432938522](https://github.com/Joka-kun/tachyon/actions/runs/47432938522): Frontend and ShellCheck PASS; Rust job still building ARMv6/ARMv7 packages at last poll | Draft; do not rebase before #99 |
| [#139](https://github.com/Joka-kun/tachyon/pull/139) — Doctor/FakeIP/UBUS snapshots | d9d807cba2bf5f3f48e4fc6378fa7905c81fe3a9, child of #138 at 1a2ba68751059175ce50a1cd9dbb81349d33be49 | [47435244396](https://github.com/Joka-kun/tachyon/actions/runs/47435244396): ShellCheck/Packager PASS; Frontend running; Rust job pending at last poll | Draft; mergeable at creation; exact-head CI pending |
| [#137](https://github.com/Joka-kun/tachyon/pull/137) — stale geo/sync candidate | 7914893e994a650a86d9fbc041d4fcf270469a5a | Superseded by #119 | Closed unmerged |
| [#42](https://github.com/Joka-kun/tachyon/pull/42) — canonical docs | branch docs/project-source-of-truth-20261204 | Documentation-only migration and current project evidence | Open; mergeable |

## Artifact provenance — PR #138 previous source head

- Artifact ID: 15894500279; name: product-openwrt-aarch64-2.0.0-ci-b87645a3fa73eec425446de133386d70f4d93a3f.
- ZIP SHA-256: 852c7c11a75f055ac469094fd6121087f6bd02f2ca0763a96b1e426b6dacd9cf.
- Embedded build metadata: source and tested source both b87645a3fa73eec425446de133386d70f4d93a3f; architecture aarch64-musl; binary SHA-256 6f334c3cebccf1c737fd9ed47bb5be733ad0f96606f92af49efd8342ff516e21.
- AArch64 ELF and static-link evidence inspected; all six entries in SHA256SUMS independently verified. Artifact is qualification evidence only, not promoted or installed.
- ARMv6/ARMv7 Full/Light OpenWrt and Entware packages were built successfully by run 47429563614.

## Branch graph blockers

- Stack order: #105 → #125 → #119 → #99 → #138.
- #119 → #99 is diverged: #99 is 41 commits ahead / 154 behind, merge base 33e61a5d2216928c8a23617a5a1142f6dcdb5e55. The #119 branch ref is e851fc7; #99 PR metadata still has stale base SHA 411f4d8. The diff touches five Rust files; refresh base after #119 CI, then preserve both sides through function-level conflict resolution.
- #138 is 14 commits ahead / 0 behind #99. Its current diff is code-only: src/config_gen.rs, src/store.rs, src/tg_bot/menus.rs. Its three duplicate documentation files have been removed.
- #97's diagnostics snapshots and #98's UBUS LeakCheckSettingsSnapshot are ported into #119 head e851fc7; the existing #119 projection_base()/empty_base() and route-explain changes were retained. Exact-head run 47435173331 is pending. #100 remains deferred until read-lock wait/hold is measured.
- #137 is closed unmerged; #119 is the canonical geo/sync candidate.
- Repository snapshot: 58 open PRs and at least 100 listed branches. Freeze new sibling optimization branches until parent-first reconciliation is complete.

## Performance and cleanup evidence

- At #99 head, Telegram menus have zero read-only full-store clones and zero full-LiveTelemetry clones. Twenty-three full-store clones remain only in checked mutation/transaction paths (21 regular + 2 device).
- #138 shortens lock overlap: store snapshot guard is released before live LAN-device copy; merge/discovery/sort/render occur after the guards. It does not reduce LAN-vector copy count.
- The read model must capture store inputs and `live.lan_devices` under both read guards in the established `data` → `live` order, then release both guards before building indexes, merging, sorting or rendering. Detail-only indexes belong only to `render_device_view`.
- The shared device snapshot also builds detail-only indexes for list/WOL paths. Benchmark before splitting or adding a second projection.
- The #138 store/live projection is not an atomic cross-store snapshot; UI/WoL eventual consistency and mutation-candidate behavior must be explicitly accepted or protected by a revision check.
- Transaction correctness risk: a candidate is cloned before the global commit mutex is acquired; publication does not validate its base revision. Existing `store_generation` is not yet sufficient: `save_locked()` bumps it only when persisted bytes change, not on every in-memory mutation/publication. Two concurrent mutations from the same revision can serialize and the later stale whole-store candidate can overwrite the first. This is pre-existing, not introduced by #138; keep full candidates and do not implement delta writes until a dedicated in-memory revision, all-writer audit and explicit restore/import overwrite semantics are tested.
- Static source scan after the #97/#98 port: diagnostics full-store clones 11 → 7 and full-live clones 3 → 0; UBUS full-store clones 16 → 15 and full-live clones 3 → 2. Structural counts only; no same-device runtime benchmark or numeric speedup is claimed.
- Cleanup audit at #99 head: 632 blobs / 29,419,092 bytes; no additional safe orphan found. Preserve active locale mirrors, generated assets, tests, fixtures, screenshots, platform adapters and package inputs.

## Operational constraints

No router writes, service restarts, package install, release, promotion, deployment, merge, force-push, destructive history rewrite or Tachyon Core change without separate explicit authorization. Preserve the historical SERVICE_RUNNING_HOLD and local workspace integrity hold.


## 2026-12-05 — PR #139 snapshot integration

- PR #99 exact head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run `47427285511`: all 4 jobs PASS, including ARMv6/ARMv7 and ARM64 package qualification. GitHub still reports #99 non-mergeable against its base; qualification does not resolve the divergent branch graph.
- PR #138 exact cleanup head `1a2ba68751059175ce50a1cd9dbb81349d33be49`, run `47432938522`: Frontend/Locale and ShellCheck/Packager PASS; Rust job still building ARMv6/ARMv7 release binaries at last poll. Earlier source head `b87645a` passed 4/4 but does not qualify the cleanup head.
- PR #139 head `d9d807cba2bf5f3f48e4fc6378fa7905c81fe3a9`, base #138 head `1a2ba68751059175ce50a1cd9dbb81349d33be49`. Compare: 2 commits ahead, 0 behind; only `src/diagnostics.rs` and `src/ubus_bridge.rs` changed. Run `47435244396`: ShellCheck/Packager PASS; Frontend running; Rust job pending at last poll.
- #139 reuses the already-present inert store projection helpers. It does not modify `src/store.rs`, add dependencies, alter serialized settings or change package/runtime contracts.
- No merge, release, install, router configuration change, service restart, package promotion or deployment occurred.
