# Tachyon Fork — Project Status

Last updated: 2026-12-06 (UTC)

## Git state

- Repository: `Joka-kun/tachyon`; upstream: `Dushnilin/tachyon`.
- Active fork line: `product`, source baseline audited at `d3a3ea534b4b888193130dfb20a298cbb536e6ce`.
- Default branch `main` is retained. Remote inventory: exactly **2 branches** (`main`, `product`).
- Open pull requests: **0**.
- PR #286 is merged into `product`.
- PR #273 is closed unmerged, but its head `f083b28a8ab719e768c534476ba48633587626ba` is an ancestor of `product`; comparison confirms `product` is 327 commits ahead and 0 behind. The code history is preserved.
- No branch history rewrite or deletion of `main` is warranted.

## Integrated architecture and correctness boundary

- `product` is the integrated source of truth for current fork work.
- Store mutations use revision-checked transaction candidates; full replacements use explicit expected-revision semantics.
- JSON/UCI publication uses compact projections and keeps slow persistence/cache work outside the Store lock.
- Keep full Store snapshots where mutation candidates or route-engine reconciliation require them. A read projection must not be substituted unless every transitive consumer is proven to use only projected fields.
- Tachyon Core remains an external, unchanged component. The live router, deployed services, mini-PC and packages are outside this repository-only task.

## Performance work in this pass

- Telegram DNS, notification, fuzzer-apply, bot-settings, quick-toggle and proxy-menu rendering use narrow read projections rather than cloning the full Store.
- Telegram settings updates avoid a redundant second full Store clone after a successful transaction.
- Firewall quick-toggle application uses `network_stack_projection` rather than a full Store snapshot.
- Settings/proxy menus no longer hold Store and runtime locks simultaneously.
- The route-trace handler deliberately retains its full Store snapshot: the Core route-check reconciliation consumes fields outside the narrower route-matching projection. The attempted substitution was reverted to preserve correctness.
- These are allocation/copy and lock-lifetime reductions. No matched-device benchmark has been run; no CPU/RAM percentage improvement is claimed.

## Exact-tree hygiene audit

- Recursive tree: **745 entries**, **647 tracked files**, **28,761,454 bytes**.
- Source inventory: 42 Rust files, 373 TypeScript/TSX files and 82 JavaScript files.
- Cargo manifest: 10 direct dependencies; lockfile: 58 package records.
- Duplicate blob groups: 0. No suspicious temporary/backup paths or tracked `node_modules`, `target`, `dist` or `coverage` directories were found.
- No tracked file was deleted: no safe orphan was established by source/generator/Full-Light/package/CI/downstream-consumer evidence.

## Verification and release boundary

- Exact-head CI is required for qualification. At the source audit, workflow run `47689568564` for `d3a3ea5` was still running: ShellCheck/packager checks passed; frontend checks were in progress; Rust and package jobs had not yet completed.
- The documentation update itself creates a new commit and must be qualified on its own exact SHA. A green run on an earlier source SHA is not qualification of a later commit.
- No release, installation, package promotion or deployment was performed.
