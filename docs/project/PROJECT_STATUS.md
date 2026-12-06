# Tachyon Fork — Project Status

Last updated: 2026-12-06 (UTC)

## Git and PR state

- Repository: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- Active fork source of truth: `product` at `35b3516a573c467b9f9554e549c19669a16cba2c`.
- Remote branch inventory: **3 branches** — `main`, `product`, and `qualification/product-upstream-config-plan-projection-20261206`.
- The qualification branch has no PR. Its two unique commits contain the config-plan projection and parity test, both content-equivalent to the change integrated into `product` at `70a7edf`; `product` now includes stronger parity coverage. Run [47699377570](https://github.com/Joka-kun/tachyon/actions/runs/47699377570) passed. No active run depends on this specific ref; it is stale and safe to delete, but the current GitHub connection has no delete-ref action.
- `main` remains the default branch. Keep it: it has a separate history from `product` and no merge base was found for a direct branch consolidation.
- Open pull requests: **0**. The old stacked-PR queue is gone. The only redundant ref is the completed qualification staging branch; `main` and `product` are the two branches to retain.
- PR #286 is merged. PR #273 is closed unmerged, but its head commit `f083b28a8ab719e768c534476ba48633587626ba` remains an ancestor of `product`; its code history is preserved.
- Closed PR records are historical audit data; there is no open PR backlog to close.

## Architecture and correctness boundary

- Store mutations use revision-checked transaction candidates; full replacements use explicit expected-revision semantics.
- JSON/UCI publication uses compact projections. Mutation candidates remain full and revision-bound where required.
- REST mutation helpers serialize Store commit and mirror publication with the native UCI gate. Profile, snapshot and reset replacements hold the same gate from paired capture through commit, preventing native UCI writes from interleaving.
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
- Profile import propagates transaction failures; staged UCI extension edits are covered by merge regression, and a competing-writer test verifies the shared UCI transaction gate.
- UCI import no-op detection serializes only importer-mutated fields, excluding the unrelated device registry from the comparison.
- CoreManager component actions propagate transaction, apply/reload and stop failures; persisted-but-not-applied outcomes are reported distinctly.

## P0 source-to-runtime findings

- `google_services` is a DIRECT list in upstream `tachyon-lists`; `google_ai` is the separate AI/Proxy list and already includes Gemini/Antigravity domains.
- Current fork mismatch: `AI_PRESET_KEYS` in `communityListPicker.ts` includes `google_services`; `TRAFFIC_PRESETS.ai` reuses it and the wizard writes those lists into the connection section. Store migration `apply_ai_lists_1_8` independently adds `google_services` to proxy-only conditions. The wizard's `DIRECT_BYPASS_PRESETS` does not offer Google Services.
- The upstream `android_ads_block` list already includes Yandex advertising domains, but the wizard's `AdBlock_Tachyon` section currently selects only `ads_hagezi_pro`, `win_spy` and `xiaomi_smarttv_ads`.
- Next code change: keep `google_ai` in the proxy preset, route `google_services` directly by default, stop auto-inserting it into AI proxy conditions, expose the direct option in the wizard, and include `android_ads_block` in the AdBlock policy. Add Full/Light and compiled-route regression tests. Do not silently rewrite an existing explicit user route.

## Upstream compatibility

- Upstream release baseline: `v2.0.1-rc.11` at `7cc924b9`; the fork has **97 upstream-only commits** not yet integrated. Do not merge the full divergent history wholesale. Triage correctness fixes first; treat YAML persistence, new protocol modules, WARP Auto and the separate `tachyon-stream` runtime as separate compatibility decisions.

- Telegram snapshot file reads use Tokio filesystem I/O rather than synchronous reads on runtime workers.
- These changes reduce copying, repeated API work and blocking I/O. No matched-device benchmark has been run; no CPU/RAM percentage improvement is claimed.

## Exact-tree hygiene audit

- Recursive tree: **745 entries**, **647 tracked files**, **28,808,977 bytes**.
- Source inventory: 42 Rust files, 373 TypeScript/TSX files and 82 JavaScript files.
- Cargo manifest: 10 direct dependencies; Cargo.lock: 58 package records.
- Duplicate blob groups: 0. No suspicious temporary/backup paths or tracked `node_modules`, `target`, `dist` or `coverage` directories were found.
- No tracked file was deleted: no safe orphan was established by source, generator, Full/Light, package, CI and downstream-consumer evidence.

## Verification and release boundary

- Exact-head workflow: [run 47702856137](https://github.com/Joka-kun/tachyon/actions/runs/47702856137), for source baseline `35b3516`. ShellCheck/packager passed; frontend/locale checks are running; Rust checks and ARM64 qualification are pending.
- The prior `f6ba629` run exposed a compile error in the WARP compact-snapshot failure hint; commit `74efa1d` fixes the stale field access.
- No release, package promotion, installation or deployment was performed.
