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
- Exact-head run [47448913835](https://github.com/Joka-kun/tachyon/actions/runs/47448913835): all four jobs PASS — Frontend/Locale, ShellCheck/Packager, Rust Check/Test/Pure-Rust Audit, and Qualified product ARM64 package. Parent `e3a85107` is fully CI-qualified; no merge or deployment has been performed.
- Earlier run [47447294930](https://github.com/Joka-kun/tachyon/actions/runs/47447294930) passed formatting and Clippy but the Full unit-test run overflowed the stack in the AI Doctor v4 tool-loop test under `RUST_MIN_STACK=524288`.
- Parent commits `4b043a9`/`e3a8510` heap-pin the AI Doctor v4 analysis future at the public wrapper and direct test callsites. The 512 KiB limit remains unchanged; the test passed in exact-head run `47448913835`.
- #119 also contains the process-local `base_revision` conflict guard, geo/portable-atomic boundaries, Telegram/device projections, UBUS config-validation projection and Route Explain snapshot path.

## Active child PRs

All children below remain Draft and require their own exact-head qualification after rebasing onto the qualified #119 parent.

| PR | Scope | Head SHA | Base SHA at last check | Required next action |
|---|---|---|---|---|
| [#182](https://github.com/Joka-kun/tachyon/pull/182) | Lazy component-CLI Store snapshot | `b66889c29a85cf47e7beb366cf68937b22439542` | `e3a85107fab63ae4a9b634c5e530ef191bdbb419` | All four exact-head jobs PASS, including Rust/Pure-Rust/MIPS32/cross-target and Qualified product ARM64 package. Draft pending review/authorization. |
| [#181](https://github.com/Joka-kun/tachyon/pull/181) | Source-only node-status snapshot | `316eb9accdeee6f235714b56033156f725f84949` | `e3a85107fab63ae4a9b634c5e530ef191bdbb419` | All four exact-head jobs PASS, including Rust/Pure-Rust/MIPS32/cross-target and Qualified product ARM64 package. Draft pending review/authorization. |
| [#186](https://github.com/Joka-kun/tachyon/pull/186) | Combined snapshot metadata fast path + streaming envelope | `66c45b3068e906e3630cdcf1fabf36fb60649fcc` | `e3a85107fab63ae4a9b634c5e530ef191bdbb419` | Current-parent replay of #160/#177; only `src/snapshots.rs` differs from parent. Adds a bounded-allocation test for two 4 MiB ignored payloads (<512 KiB allocation threshold). ShellCheck PASS; Frontend running; Rust/package checks pending after latest test commit. |
| [#178](https://github.com/Joka-kun/tachyon/pull/178) | Narrow config-validation settings projection | `b817966aae24e7eadfee720d05c2ca56962aa8c5` | `e3a85107fab63ae4a9b634c5e530ef191bdbb419` | Restored unconditional `core_config_projection` for default builds while retaining the narrow validation projection. Frontend/ShellCheck PASS; Rust Check/Test/Pure-Rust Audit in progress. |
| [#168](https://github.com/Joka-kun/tachyon/pull/168) | Serialize mirror sync outside the Store read lock | `01091359e0d49c1a8c0fdd27cbbf5d2f3d9b2b7f` | `4b043a9beb87969512ebded619edbd80c2b1db4b` | Review ordering, stale-publication prevention and lock duration before accepting the change. |
| [#170](https://github.com/Joka-kun/tachyon/pull/170) | Narrow StoreDataLock blocking accessors | `dc887107fd15858ca0d3038a1f5b85593301e682` | `377f8a4788bb55539ed3a11f8f6db636f67d828c` | Confirm test-only/config-history feature gates and rebase. |
| [#174](https://github.com/Joka-kun/tachyon/pull/174) | Rebase imported UCI section maps on current Store | `035a4c6c060bf771576dae3b50e2258e6781aed0` | `4b043a9beb87969512ebded619edbd80c2b1db4b` | Rebase; integrate with #168's mirror lock and ensure cache file I/O does not hold the Store read guard. |
| [#148](https://github.com/Joka-kun/tachyon/pull/148) | fw4 flow-offload settings projection | `e2ffa0d5b740ea57551014c2b9047580a64ff04e` | `8f6c6e22f408745c3ffd23ccc5820f031f6d0590` | Rebase and run parity tests on the exact head. |

| [#156](https://github.com/Joka-kun/tachyon/pull/156) | Bounded Telegram observer deduplication | `6c93d6002e3576026cc7dcc883e294521fc0b773` | `f2cc79a266c8264c4ba554a6ea06a8c5fd9a143b` | Rebase; measure/inspect Live-lock hold time and preserve notification ordering. |
| [#161](https://github.com/Joka-kun/tachyon/pull/161) | Scoped panel-auth compare-and-persist | `65f9f707e1f0b1b783f583b6271fc984bf049c0e` | `c967830b2b6be84a7757d49d02b0a58768f1abaf` | Rebase; preserve the revision guard and only the targeted auth-field snapshot. |
| [#157](https://github.com/Joka-kun/tachyon/pull/157) | Subscription/panel-auth revision reuse | `d0525272d66c2a31a46cd56b1e652e4342499c17` | `862f7ce2f7f57ed7f1bad77e4a137a15d74854a1` | Rebase; keep unique retry bookkeeping and avoid another full-store JSON serialization. |

Older overlapping candidates #153 and #154 are not integration targets as written; retain only unique behavior after comparing them with #157/#161. PR #159, #167 and #169 are closed as superseded by current-parent replays #182 and #181; PR #172 is superseded by #174; PR #173 and #179 were closed as duplicates after equivalent changes/documentation were absorbed. Closed branches are retained for audit, not merged.

#179 is a docs-only duplicate of this canonical documentation update and is to be closed without merge. Code PR #174 still contains documentation edits; port any required notes here and remove duplicate roadmap/status edits before promotion. PRs #160 and #177 were closed as superseded by current-parent combined PR #186.

## Current review findings

- #168 and #174 touch the same JSON/UCI publication boundary. #168 serializes publishers and moves section-cache filesystem work outside the Store lock, but its supplied-section path must merge managed fields against the captured current snapshot and avoid double persistence. #174 merges stale supplied maps correctly, but currently holds the Store read guard while `sync_section_cache` performs file I/O. Target design: mirror mutex, short owned snapshot capture, pure merge plus a narrow prepared cache plan, release Store guard, then publish the map and cache once while retaining the mirror mutex.
- #173's helper-based stack fix is closed as redundant: the current parent has direct `Box::pin` at the production wrapper and all three test call sites. The exact-head parent run remains the verification gate.
- #186's streaming envelope explicitly rejects duplicate `profile` keys (including null/object and object/null) before wrapped-profile precedence; regression fixtures preserve the single-wrapper precedence rule.
- #178's config-validation projection has manually maintained field-copy and test inventories. Keep the compiler transitive read-set explicit so new config_gen inputs cannot be omitted from both lists.

## Verified performance and cleanup evidence

- API, AI Doctor and UBUS Route Explain callsites use the shared state-based snapshot helper; MCP uses the corresponding state-based route explanation helper. The earlier roadmap item claiming three full-store Route Explain clones is obsolete.
- UBUS `handle_config_validate` uses `core_config_projection()` and reuses the planner's compiled Core config.
- #178 further narrows the transitive settings copied for config validation and includes a projected-versus-full compiler parity test; exact-head CI remains pending.
- #186 combines the metadata-only fast path and streaming envelope on the current parent in one source-only PR; exact-head run `47451940405` has ShellCheck PASS, Frontend in progress and Rust not yet observed.
- The full-store clone in `build_nodes_status_report` remains in the parent; PR #181 changes it to snapshot only `outbound_sources` and updates all UBUS call sites. No numeric speedup is claimed until exact-head tests and matched-device measurements complete.
- Cleanup audit: 634 tracked blobs / 29,508,148 bytes; duplicate-content groups are active frontend/LuCI locale catalogs. No additional safe orphan is established.
- No product files or dependencies were deleted in this continuation. The node-status optimization is now represented by current-parent Draft PR #181; the old #169 branch is closed as superseded. Documentation was consolidated in this PR. See [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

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
