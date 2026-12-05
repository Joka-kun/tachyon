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
| [#178](https://github.com/Joka-kun/tachyon/pull/178) | Narrow config-validation settings projection | `69dffbbee79a1700fb04e56527fa25eb97d914f2` | `e3a85107fab63ae4a9b634c5e530ef191bdbb419` | `core_config_projection` is test-only; production uses the narrower validation projection and state-based route helpers. Frontend/ShellCheck PASS; Rust Check/Test/Pure-Rust Audit in progress (run `47453815616`). |
| [#180](https://github.com/Joka-kun/tachyon/pull/180) | Serialize mirror publication outside Store locks | `ca55948522d6b0059ae2a5d832e1ed328d2fd9d6` | `e3a85107fab63ae4a9b634c5e530ef191bdbb419` | Mirror lock/snapshot path updated; Telegram UCI serializer restored in the centralized merge path after a round-trip test exposed array-vs-CSV regression. Exact-head run `47454395055` is in progress. |
| [#183](https://github.com/Joka-kun/tachyon/pull/183) | Iterative in-place JSON redaction | `22d5289743a342285ba6ab08a6c4fb860f9bbde4` | `e3a85107fab63ae4a9b634c5e530ef191bdbb419` | ShellCheck and Frontend PASS; Rust Check/Test/Pure-Rust Audit in progress (run `47453039003`); exact-head package qualification pending. |
| [#190](https://github.com/Joka-kun/tachyon/pull/190) | LAN client bypass-IP snapshot and HashSet lookup | `8ccb68e703a052731d15785ed1468d5d387182ec` | `e3a85107fab63ae4a9b634c5e530ef191bdbb419` | Store guard released before DHCP/ARP discovery; response schema parity test added. Exact-head CI running (run `47454064849`). |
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

- #180 is the current mirror-publication successor to #168. Its design serializes publishers with a per-state mirror mutex and captures an owned Store snapshot before cache/file work. Exact-head qualification must preserve the Telegram UCI serializer: `admin_ids` is a comma-separated string and boolean fields are string-valued in the feature-enabled UCI section. The first run exposed a regression; the centralized merge path now reapplies the compatibility serializer and is being retested.
- #174 still overlaps the mirror boundary: imported UCI section maps must be merged against the current committed Store, and `sync_section_cache` filesystem writes must remain outside the Store read guard. Integrate its unique conflict/rollback behavior with #180 only after both exact-head diffs are reviewed.
- #190 addresses a separate read-path issue: `lan_clients` previously held the Store read guard while synchronous DHCP/ARP discovery ran and performed nested condition/IP scans. The new path copies only the excluded IP set and releases the guard before discovery.
- #183's iterative redactor is an owned-JSON path optimization and stack-safety improvement; preserve sensitive-key semantics and deep-nesting regression coverage.
- #173's helper-based stack fix is closed as redundant: the current parent has direct `Box::pin` at the production wrapper and all three test call sites. The exact-head parent run remains the verification gate.
- #186's streaming envelope explicitly rejects duplicate `profile` keys (including null/object and object/null) before wrapped-profile precedence; regression fixtures preserve the single-wrapper precedence rule.
- #178's config-validation projection has manually maintained field-copy and test inventories. Keep the compiler transitive read-set explicit so new config_gen inputs cannot be omitted from both lists.

## Verified performance and cleanup evidence

- API, AI Doctor and UBUS Route Explain callsites use the shared state-based snapshot helper; MCP uses the corresponding state-based route explanation helper. The earlier roadmap item claiming three full-store Route Explain clones is obsolete.
- UBUS `handle_config_validate` uses `core_config_projection()` and reuses the planner's compiled Core config.
- #178 further narrows the transitive settings copied for config validation and includes a projected-versus-full compiler parity test; exact-head CI remains pending.
- #186 combines the metadata-only fast path and streaming envelope on the current parent in one source-only PR; exact-head run `47451940405` has ShellCheck PASS, Frontend in progress and Rust not yet observed.
- #181 replaces the full-store clone in `build_nodes_status_report` with an owned `outbound_sources` snapshot; all four exact-head jobs pass. #182 also passes all four exact-head jobs with lazy component-CLI snapshots. No numeric speedup is claimed until same-device measurements complete.
- #190 changes only an existing Rust source file and adds a focused regression test; exact-head CI is pending. No new dependency or tracked path is introduced.
- Cleanup audit: 637 tracked blobs / 29,547,083 bytes; only the active frontend/LuCI PO/POT locale mirror pairs are exact duplicates. No suspicious temp/backup/cache paths or additional safe orphan is established.
- No product files or dependencies were deleted in this continuation. The node-status optimization is now represented by current-parent Draft PR #181; the old #169 branch is closed as superseded. Documentation was consolidated in this PR. See [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Next actions

1. Parent #119 is already qualified at exact head `e3a85107` by run [47448913835](https://github.com/Joka-kun/tachyon/actions/runs/47448913835); keep it Draft until explicit merge authorization.
2. Let current exact-head child runs finish: #178, #180, #183 and #190. Do not push into a running branch unless correcting a demonstrated failure; every new SHA needs a new full qualification.
3. Keep #181 and #182 as qualified Drafts pending review; do not merge them automatically.
4. Review #174 against #180 for one coherent mirror-publication design and close #168 only after the successor's exact-head checks pass.
5. Run same-device before/after benchmarks for accepted performance changes: CPU, RSS, allocations, lock wait/hold and p50/p95 latency.
6. Delete files only when the exact candidate commit proves they are unused by source, generators, tests, packaging, install/uninstall and runtime consumers.

## Operational constraints

- No production router writes, service restart, package install, release, deployment or Tachyon Core modification.
- No merge, product promotion, force-push or destructive history rewrite without separate approval.
- Never record credentials, API keys, tunnel secrets or sensitive router configuration in project documentation.
