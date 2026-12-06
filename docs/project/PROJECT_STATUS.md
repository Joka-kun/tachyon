# Tachyon Fork — Project Status

Last updated: 2026-12-06 (UTC)

## Git and PR state

- Repository: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- Active fork source of truth: `product` at `b4a0ecaf048dd3888f014f1ce86c2c25da84c7aa`.
- Remote branch inventory: **3 branches** — `main`, `product`, and `qualification/product-upstream-config-plan-projection-20261206`.
- The workflow-managed qualification branch has no PR and contains the same config-plan projection now integrated into `product` at `70a7edf`. Its validation run [47699377570](https://github.com/Joka-kun/tachyon/actions/runs/47699377570) remains active; keep the staging ref until it completes.
- `main` remains the default branch. Keep it: it has a separate history from `product` and no merge base was found for a direct branch consolidation.
- Open pull requests: **0**. The old stacked-PR queue is gone; retain only the single workflow-managed qualification staging ref alongside `main` and `product` while the pipeline uses it.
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
- Automatic and manual LKG promotion share an async helper that moves file persistence to the blocking pool while preserving revision-stable promotion semantics.
- The config-plan API uses `startup_projection()` and `spawn_blocking`; parity tests compare the full/projected report, compiled Core JSON and nftables output.
- Profile import propagates transaction failures; a UCI merge regression covers staged JSON edits racing with concurrent extension-field changes.
- Telegram snapshot file reads use Tokio filesystem I/O rather than synchronous reads on runtime workers.
- These changes reduce copying, repeated API work and blocking I/O. No matched-device benchmark has been run; no CPU/RAM percentage improvement is claimed.

## Exact-tree hygiene audit

- Recursive tree: **745 entries**, **647 tracked files**, **28,800,078 bytes**.
- Source inventory: 42 Rust files, 373 TypeScript/TSX files and 82 JavaScript files.
- Cargo manifest: 10 direct dependencies; Cargo.lock: 58 package records.
- Duplicate blob groups: 0. No suspicious temporary/backup paths or tracked `node_modules`, `target`, `dist` or `coverage` directories were found.
- No tracked file was deleted: no safe orphan was established by source, generator, Full/Light, package, CI and downstream-consumer evidence.

## Verification and release boundary

- Latest code-equivalent workflow: [run 47700982615](https://github.com/Joka-kun/tachyon/actions/runs/47700982615), for source baseline `b4a0eca` (workflow head `4c3a23a`). ShellCheck passed; frontend is running. The previous run passed formatting, Clippy, unit tests, service-probe, Pure-Rust, MIPS32 and musl checks, then was cancelled during ARM packaging by the newer push.
- The prior `f6ba629` run exposed a compile error in the WARP compact-snapshot failure hint; commit `74efa1d` fixes the stale field access.
- No release, package promotion, installation or deployment was performed.
