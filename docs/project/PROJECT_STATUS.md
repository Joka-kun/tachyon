# Tachyon Fork — project status

Last checked: 2026-12-05

> Point-in-time snapshot. Recheck live refs before any rebase, merge, package promotion or deployment. Historical implementation details remain in [ENGINEERING_NOTES.md](ENGINEERING_NOTES.md).

## Repository and branch model

- Fork: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- `2.0` is the upstream mirror at `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Rust integration baseline: `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`; 90 commits ahead / 0 behind upstream `2.0` at the last recorded comparison.
- `main` is the historical ucode line, not the Rust 2.0 integration base. `product` is a separate diverged line.
- PR #42 is the canonical documentation migration. The separate root-roadmap PR #150 was closed in favor of this `docs/project/` set.
- The installed HomeLab is not the source of truth for Tachyon's target architecture; no local installation is treated as the canonical implementation.

## Architecture invariants

- One Rust control-plane daemon; separately managed upstream `tachyon-core` data plane.
- OpenWrt: procd, UCI and ubus. Entware: retain its init integration.
- REST, UBUS, MCP and Telegram are adapters over shared domain operations.
- One canonical state owner, checked mutation path and lifecycle owner for install/backup/rollback.
- Preserve UCI/LuCI batch-edit/apply, external UCI-change detection, config JSON, routing, DNS, WireGuard, firewall, backups, rollback and restart behavior.
- No Core changes or behavior changes without dedicated compatibility tests.

## Parent qualification

- Parent: [PR #119](https://github.com/Joka-kun/tachyon/pull/119), Draft, based on [PR #125](https://github.com/Joka-kun/tachyon/pull/125).
- Current observed parent head: `e3a85107fab63ae4a9b634c5e530ef191bdbb419`; base head: `15877bf2b6f4e42f69e6080e60665ee2d5b862d0`.
- Exact-head run [47448913835](https://github.com/Joka-kun/tachyon/actions/runs/47448913835): Frontend/Locale PASS; ShellCheck/Packager PASS; Rust Check/Test/Pure-Rust Audit queued or running at last observation. No complete qualification or ARM package provenance is claimed yet.
- Earlier run [47447294930](https://github.com/Joka-kun/tachyon/actions/runs/47447294930) passed formatting and Clippy but the Full unit-test run overflowed the stack in the AI Doctor v4 tool-loop test under `RUST_MIN_STACK=524288`.
- Parent commit `4b043a9` heap-pins the AI Doctor v4 analysis future at the public wrapper and direct test callsites. The 512 KiB limit and test remain enabled. The exact current parent run is the only evidence that can qualify this fix.
- #119 also contains the process-local `base_revision` conflict guard, geo/portable-atomic boundaries, Telegram/device projections, UBUS config-validation projection and Route Explain snapshot path.

## Active child PRs

All children below remain Draft and require their own exact-head qualification after rebasing onto the qualified #119 parent.

| PR | Scope | Head SHA | Base SHA at last check | Required next action |
|---|---|---|---|---|
| [#167](https://github.com/Joka-kun/tachyon/pull/167) | Lazy component-CLI Store snapshot | `88d0a3d80311bc62927c4ecbf08b9e8ee0e91fac` | `377f8a4788bb55539ed3a11f8f6db636f67d828c` | Rebase onto the qualified parent; verify the four Store-dependent commands retain their snapshot. |
| [#169](https://github.com/Joka-kun/tachyon/pull/169) | Source-only node-status snapshot | `fa4ed06bdee06988f59d1e025a6dcec3d7453be8` | `377f8a4788bb55539ed3a11f8f6db636f67d828c` | Rebase and rerun exact-head formatting/Full/Light CI; previous run reported a rustfmt diff. |
| [#177](https://github.com/Joka-kun/tachyon/pull/177) | Streaming snapshot metadata envelope (stacked on #160) | `00f88cf78e5e783e3bb3170f3609ff25e2c3068e` | `b110fb73cfd9fb96e6430c86aec8fb97e329470c` | Keep stacked on #160; verify large-payload skip and native/wrapped/legacy parity. |
| [#178](https://github.com/Joka-kun/tachyon/pull/178) | Narrow config-validation settings projection | `0625b660d4fa576187951c33de1f5e5a84473104` | `e3a85107fab63ae4a9b634c5e530ef191bdbb419` | Run exact-head Full/Light tests; verify projected/full compiler output and diagnostics parity. |
| [#179](https://github.com/Joka-kun/tachyon/pull/179) | Config-validation projection documentation | `0c80fe74419f7b2d34518d209f869e6ebd857a0e` | `e3a85107fab63ae4a9b634c5e530ef191bdbb419` | Docs-only duplicate; ported here and close without merge. |
| [#168](https://github.com/Joka-kun/tachyon/pull/168) | Serialize mirror sync outside the Store read lock | `69a867474e7d6cf277387d345b30e9aff90ee23f` | `4b043a9beb87969512ebded619edbd80c2b1db4b` | Review ordering, stale-publication prevention and lock duration before accepting the change. |
| [#170](https://github.com/Joka-kun/tachyon/pull/170) | Narrow StoreDataLock blocking accessors | `dc887107fd15858ca0d3038a1f5b85593301e682` | `377f8a4788bb55539ed3a11f8f6db636f67d828c` | Confirm test-only/config-history feature gates and rebase. |
| [#174](https://github.com/Joka-kun/tachyon/pull/174) | Rebase imported UCI section maps on current Store | `8c219d6aab38e09a705cc58bf46234d4117e7252` | `4b043a9beb87969512ebded619edbd80c2b1db4b` | Rebase; integrate with #168's mirror lock and test stale imported-map interleavings. |
| [#148](https://github.com/Joka-kun/tachyon/pull/148) | fw4 flow-offload settings projection | `e2ffa0d5b740ea57551014c2b9047580a64ff04e` | `8f6c6e22f408745c3ffd23ccc5820f031f6d0590` | Rebase and run parity tests on the exact head. |
| [#160](https://github.com/Joka-kun/tachyon/pull/160) | Snapshot-listing metadata fast path | `b110fb73cfd9fb96e6430c86aec8fb97e329470c` | `634fa3c7758cd669d48a0c907678a667df9d4013` | Rebase; verify metadata parsing and listing parity without loading profile payloads. |
| [#156](https://github.com/Joka-kun/tachyon/pull/156) | Bounded Telegram observer deduplication | `6c93d6002e3576026cc7dcc883e294521fc0b773` | `f2cc79a266c8264c4ba554a6ea06a8c5fd9a143b` | Rebase; measure/inspect Live-lock hold time and preserve notification ordering. |
| [#161](https://github.com/Joka-kun/tachyon/pull/161) | Scoped panel-auth compare-and-persist | `65f9f707e1f0b1b783f583b6271fc984bf049c0e` | `c967830b2b6be84a7757d49d02b0a58768f1abaf` | Rebase; preserve the revision guard and only the targeted auth-field snapshot. |
| [#157](https://github.com/Joka-kun/tachyon/pull/157) | Subscription/panel-auth revision reuse | `d0525272d66c2a31a46cd56b1e652e4342499c17` | `862f7ce2f7f57ed7f1bad77e4a137a15d74854a1` | Rebase; keep unique retry bookkeeping and avoid another full-store JSON serialization. |

Older overlapping candidates #153 and #154 are not integration targets as written; retain only unique behavior after comparing them with #157/#161. Closed duplicate branches are retained for audit, not merged.

#179 is a docs-only duplicate of this canonical documentation update and is to be closed without merge. Code PRs #174 and #177 still contain documentation edits; port any required notes here and remove duplicate roadmap/status edits before promotion.

## Verified performance and cleanup evidence

- API, AI Doctor and UBUS Route Explain callsites use the shared state-based snapshot helper; MCP uses the corresponding state-based route explanation helper. The earlier roadmap item claiming three full-store Route Explain clones is obsolete.
- UBUS `handle_config_validate` uses `core_config_projection()` and reuses the planner's compiled Core config.
- #178 further narrows the transitive settings copied for config validation and includes a projected-versus-full compiler parity test; exact-head CI remains pending.
- #177 adds a streaming metadata-envelope parser and large-payload parity fixtures; it remains stacked on #160 and is not yet qualified.
- The full-store clone in `build_nodes_status_report` remains in the parent; PR #169 changes it to snapshot only `outbound_sources`. No numeric speedup is claimed until exact-head tests and matched-device measurements complete.
- Cleanup audit: 634 tracked blobs / 29,508,148 bytes; duplicate-content groups are active frontend/LuCI locale catalogs. No additional safe orphan is established.
- No product files or dependencies were deleted in this continuation. The #169 optimization remains a Draft child PR; documentation was consolidated in this PR. See [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Next actions

1. Let #119 run [47448913835](https://github.com/Joka-kun/tachyon/actions/runs/47448913835) reach a terminal result. If it fails, fix the exact reported blocker and rerun the new exact head.
2. Freeze the qualified parent SHA, then rebase one child PR at a time; do not batch overlapping changes.
3. Qualify each child independently across Full/Light Rust, tests, portability, package and frontend/shell gates.
4. Run same-device before/after benchmarks for accepted performance changes: CPU, RSS, allocations, lock wait/hold and p50/p95 latency.
5. Delete files only when the exact candidate commit proves they are unused by source, generators, tests, packaging, install/uninstall and runtime consumers.

## Operational constraints

- No production router writes, service restart, package install, release, deployment or Tachyon Core modification.
- No merge, product promotion, force-push or destructive history rewrite without separate approval.
- Never record credentials, API keys, tunnel secrets or sensitive router configuration in project documentation.
