# Tachyon Fork — Project Status

Last updated: 2026-12-07 (UTC)

## Git and PR state

- Repository: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- Active fork source of truth: `product`; verified code baseline `c91a67d05cf7b0b4957f2948e9d72dac3e0a6b58`.
- Remote branch inventory: **3 branches** — `main`, `product`, and `qualification/product-upstream-config-plan-projection-20261206`.
- The qualification branch has no PR. It is 97 commits behind `product` and 2 ahead; its unique code changes are already represented in `product`. ARM64 qualification now runs on `product`, and no active run depends on the old ref. It is stale and safe to delete, but the current GitHub connection has no delete-ref action.
- `main` remains the default branch. Keep it: it has a separate history from `product` and no merge base was found for a direct branch consolidation.
- Open pull requests: **0**. The old stacked-PR queue is gone. No new branches were created; the only redundant ref is the inert qualification staging branch. `main` and `product` are the two branches to retain.
- PR #286 is merged. PR #273 is closed unmerged, but its head commit `f083b28a8ab719e768c534476ba48633587626ba` remains an ancestor of `product`; its code history is preserved.
- Closed PR records are historical audit data; there is no open PR backlog to close.

## Architecture and correctness boundary

- Store mutations use revision-checked transaction candidates; full replacements use explicit expected-revision semantics.
- JSON/UCI publication uses compact projections. Mutation candidates remain full and revision-bound where required.
- REST mutation helpers serialize Store commit and mirror publication with the native UCI gate. Profile, snapshot and reset replacements hold the same gate from paired capture through commit, preventing native UCI writes from interleaving.
- Telegram route trace now uses `core_config_projection()` rather than cloning the full Store; regression coverage verifies engine route-source metadata is retained.
- Tachyon Core remains an external, unchanged component. The live router, deployed services, mini-PC and packages were not modified.

## Performance and simplification work integrated

- Telegram DNS, notification, fuzzer-apply, bot-settings, quick-toggle and proxy-menu paths use narrow read projections; settings updates avoid a redundant second Store clone.
- Firewall quick-toggle uses `network_stack_projection`; Telegram settings/proxy menus no longer nest Store and runtime locks.
- WARP registration now builds a compact transport snapshot instead of cloning the full Store. Fallback ordering and duplicate-port behavior are covered by tests.
- Subscription CLI and service-health commands now use field-level Store projections; tests verify selector resolution parity and identical service-health target output compared with the full Store.
- Smart Detect compiles the probe plan and resolves live leaf outbounds once per tick, then reuses that plan across candidate domains.
- Automatic and manual LKG promotion share an async helper that moves file persistence to the blocking pool while preserving revision-stable promotion semantics.
- The config-plan API uses `startup_projection()` and `spawn_blocking`; parity tests compare the full/projected report, compiled Core JSON and nftables output.
- Route-trace reconciliation uses `core_config_projection()` and preserves source metadata while avoiding a full Store snapshot.
- Subscription tags `direct` and `block` are renamed on collision with built-in outbounds; relay detour references are rewritten to the renamed tags.
- Profile import propagates transaction failures; staged UCI extension edits are covered by merge regression, and a competing-writer test verifies the shared UCI transaction gate.
- UCI import no-op detection serializes only importer-mutated fields, excluding the unrelated device registry from the comparison.
- CoreManager component actions propagate transaction, apply/reload and stop failures; persisted-but-not-applied outcomes are reported distinctly.
- UBUS config-plan, engine-plan and inbound-check work is offloaded to blocking workers using compact startup projections.
- JSON inbound arrays are expanded into deduplicated firewall listeners with stable array-index metadata.
- Telegram snapshot/quick-fix paths no longer perform duplicate mirror publication after their commit-and-publish helpers have completed.

## P0 source-to-runtime findings — implemented 2026-12-07

- Google routing is separated: the AI wizard preset contains only `ai_all` and `google_ai`; ordinary `google_services` is exposed as a direct-bypass option and is selected in direct quick presets. The legacy `ai_lists_1_8` migration no longer infers `google_services` from `google_ai`; explicit user selections are preserved.
- The direct Google exclusion set is the exact 21-domain intersection of current `google_ai.lst` and `google_services.lst` under Core suffix matching, down from 58 entries.
- The wizard's generated `AdBlock_Tachyon` policy includes `android_ads_block` through the existing ruleset pipeline.
- Telegram `community_subnets=false` no longer injects implicit DC CIDRs into Core route rules or Selective TProxy; explicit `rule_set_with_subnets` remains honored.
- Route trace uses the compact Core-config projection; subscription outbounds cannot shadow built-in `direct`/`block` tags.
- Exact-head CI: [run 47780035967](https://github.com/Joka-kun/tachyon/actions/runs/47780035967) on code head `c91a67d0`. Frontend/locale, ShellCheck/packager, Rust formatting, Clippy, unit tests, service-probe, Pure-Rust/musl dependency audit, MIPS32 and six musl cross-target checks passed; ARMv6/ARMv7 packaging is in progress and the product ARM64 job is pending.

## Upstream compatibility

- Upstream release baseline: `v2.0.1-rc.12` at `a00ca8c6`; the fork has **100 upstream-only commits** not yet integrated. Do not merge the full divergent history wholesale. Triage correctness fixes first; treat YAML persistence, new protocol modules, WARP Auto and the separate `tachyon-stream` runtime as separate compatibility decisions.

- Telegram snapshot file reads use Tokio filesystem I/O rather than synchronous reads on runtime workers.
- These changes reduce copying, repeated API work and blocking I/O. No matched-device benchmark has been run; no CPU/RAM percentage improvement is claimed.

## Exact-tree hygiene audit

- Recursive tree: **745 entries**, **647 tracked blobs**, **28,860,426 bytes**.
- Source inventory: 42 Rust files, 373 TypeScript/TSX files and 82 JavaScript files.
- Cargo manifest: 10 direct dependencies; Cargo.lock: 58 package records.
- Duplicate blob groups: 0. No suspicious temporary/backup paths or tracked `node_modules`, `target`, `dist` or `coverage` directories were found.
- No tracked file was deleted: no safe orphan was established by source, generator, Full/Light, package, CI and downstream-consumer evidence.

## Verification and release boundary

- Exact-head workflow: [run 47780035967](https://github.com/Joka-kun/tachyon/actions/runs/47780035967) on `c91a67d0`. Frontend/locale, ShellCheck/packager, Rust formatting, Clippy, unit tests, service-probe, Pure-Rust/musl dependency audit, MIPS32 and six musl cross-target checks passed. ARMv6/ARMv7 packaging is in progress; the `product_arm64` job is scheduled on the product branch. Generated frontend assets are auto-committed on `product`.
- The prior `f6ba629` run exposed a compile error in the WARP compact-snapshot failure hint; commit `74efa1d` fixes the stale field access.
- No release, package promotion, installation or deployment was performed.
