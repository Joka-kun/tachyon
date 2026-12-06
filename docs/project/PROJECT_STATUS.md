# Tachyon Fork — Project Status

Last updated: 2026-12-06 (UTC)

## Git and PR state

- Repository: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- Active fork source of truth: `product` at `1d4a2ff4952866b5be17229274547b9520c87fe8`.
- Remote branch inventory: **3 branches** — `main`, `product`, and `qualification/product-upstream-config-plan-projection-20261206`.
- The qualification branch contains candidate commit `f74412d` (`perf(api): use narrow snapshot for config-plan`), is unprotected and has no PR. Its workflow [47699079930](https://github.com/Joka-kun/tachyon/actions/runs/47699079930) is in progress; keep the branch until qualification passes and the change is integrated.
- `main` remains the default branch. Keep it: it has a separate history from `product` and no merge base was found for a direct branch consolidation.
- Open pull requests: **0**. No stacked-PR queue remains; the only outstanding branch cleanup is the redundant qualification ref above.
- PR #286 is merged. PR #273 is closed unmerged, but its head commit `f083b28a8ab719e768c534476ba48633587626ba` remains an ancestor of `product`; its code history is preserved.
- Closed PR records are historical audit data; there is no open PR backlog to close.

## Architecture and correctness boundary

- Store mutations use revision-checked transaction candidates; full replacements use explicit expected-revision semantics.
- JSON/UCI publication uses compact projections. Mutation candidates remain full and revision-bound where required.
- The Telegram route-trace handler deliberately retains its full Store snapshot because Core route-check reconciliation consumes fields outside the narrower route-matching projection.
- Tachyon Core remains an external, unchanged component. The live router, deployed services, mini-PC and packages were not modified.

## Performance and simplification work integrated

- Telegram DNS, notification, fuzzer-apply, bot-settings, quick-toggle and proxy-menu paths use narrow read projections; settings updates avoid a redundant second Store clone.
- Firewall quick-toggle uses `network_stack_projection`; Telegram settings/proxy menus no longer nest Store and runtime locks.
- WARP registration now builds a compact transport snapshot instead of cloning the full Store. Fallback ordering and duplicate-port behavior are covered by tests.
- Subscription CLI and service-health commands now use field-level Store projections; tests verify selector resolution parity and identical service-health target output compared with the full Store.
- Smart Detect compiles the probe plan and resolves live leaf outbounds once per tick, then reuses that plan across candidate domains.
- LKG persistence runs on the blocking pool and keeps the Store snapshot revision-stable during promotion.
- Telegram snapshot file reads use Tokio filesystem I/O rather than synchronous reads on runtime workers.
- These changes reduce copying, repeated API work and blocking I/O. No matched-device benchmark has been run; no CPU/RAM percentage improvement is claimed.

## Exact-tree hygiene audit

- Recursive tree: **745 entries**, **647 tracked files**, **28,788,176 bytes**.
- Source inventory: 42 Rust files, 373 TypeScript/TSX files and 82 JavaScript files.
- Cargo manifest: 10 direct dependencies; Cargo.lock: 58 package records.
- Duplicate blob groups: 0. No suspicious temporary/backup paths or tracked `node_modules`, `target`, `dist` or `coverage` directories were found.
- No tracked file was deleted: no safe orphan was established by source, generator, Full/Light, package, CI and downstream-consumer evidence.

## Verification and release boundary

- Exact source-head workflow: [run 47697983136](https://github.com/Joka-kun/tachyon/actions/runs/47697983136), for `1d4a2ff`. Frontend, ShellCheck/packager, formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 atomic compatibility and musl cross-target checks have passed; ARMv6/ARMv7 package build is in progress.
- The prior `f6ba629` run exposed a compile error in the WARP compact-snapshot failure hint; commit `74efa1d` fixes the stale field access.
- No release, package promotion, installation or deployment was performed.
