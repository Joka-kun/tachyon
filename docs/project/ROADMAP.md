# ROADMAP — Tachyon Fork

Last updated: 2026-12-05

> Action plan, not an append-only log. Exact refs and CI belong in PROJECT_STATUS.md; design evidence belongs in ARCHITECTURE.md and ENGINEERING_NOTES.md; deletion provenance belongs in CLEANUP_AUDIT.md.

## Target architecture

- One Rust control-plane daemon and a separately managed, upstream-owned tachyon-core data plane.
- Native OpenWrt procd/UCI/ubus integration; retain Entware and firmware-specific boundaries.
- REST, UBUS, MCP and Telegram remain thin adapters over shared domain operations.
- One canonical state owner, one checked mutation/transaction path and one lifecycle owner for install, backup and rollback.
- Preserve config JSON, routing, DNS, WireGuard, firewall, UCI/LuCI batch apply, backup/rollback, upgrade and restart behavior.
- Prefer mature components only when compatibility, security, target footprint and operational cost are demonstrated. No speculative frameworks, brokers, databases, microservices or second supervisors.
- Do not modify upstream Tachyon Core or the production router.

## P0 — transaction publication correctness

- Existing correctness risk: callers clone/edit whole-store candidates before entering `commit_transaction_boxed_in_history_dir`. The global `commit_lock` serializes validation/publication but does not compare the candidate's source revision under the store write lock. Existing `store_generation` is not yet a safe in-memory revision: `save_locked()` advances it only when disk bytes change, and disk reload advances it separately; it is not guaranteed to advance for every in-memory mutation/publication. A candidate from revision N can therefore publish after N+1 and overwrite newer changes.
- Before replacing full candidates with deltas or removing mutation clones, add a dedicated monotonic in-memory revision. Advance it for every `RouterStoreData` mutation/publication while holding the write lock; capture it atomically with the read-locked clone; validate it under the write lock immediately before swap; return a conflict without changing disk/Core/LKG when stale. Do not reuse `store_generation` until its semantics are widened and every writer is audited.
- Add a deterministic regression test with two candidates from one revision: the first succeeds; the second conflicts and cannot erase the first change. Audit every in-memory writer, external reload, Smart Detect, subscription update, rollback, import, reset and known-good restore. Intentional full replacements need a separate explicit overwrite policy.
- Keep existing checked whole-store candidates until the versioned contract and all call-site migrations are proven.

## P0 — stabilize the qualification graph

1. **Keep the parent stack intact.** #105 → #125 → #119 remains the canonical stack. #119 head 411f4d8 was exact-head qualified 4/4; new head e851fc7 adds #97 diagnostics and #98 UBUS snapshots and is under exact-head run [47435173331](https://github.com/Joka-kun/tachyon/actions/runs/47435173331). Do not treat the new head as qualified until its own Full/Light, cross-target and package gates finish.
2. **Reconcile PR #99 onto #119.** #99 head 4c5cb822391f2ab53b2caef223ab16d98bc49372 passed exact-head run [47427285511](https://github.com/Joka-kun/tachyon/actions/runs/47427285511), including Full/Light Rust, tests, service-probe, Pure-Rust/musl, MIPS32, cross-targets, ARMv6/ARMv7 and ARM64 packaging. But #119 → #99 is diverged 41 ahead / 154 behind from common ancestor 33e61a5. The #119 branch ref is now e851fc7; GitHub's #99 PR metadata still reports the old base SHA 411f4d8, so refresh the PR base after #119 qualification before final conflict reconciliation. Map and port the 41 unique commits with function-level conflict resolution; do not copy whole files or force-push.
3. **Keep PR #138 as a child of #99.** Original source head b87645a3fa73eec425446de133386d70f4d93a3f, run [47429563614](https://github.com/Joka-kun/tachyon/actions/runs/47429563614), passed 4/4 including ARMv6/ARMv7 and ARM64 package qualification. ARM64 artifact 15894500279 has verified source/tested SHA, AArch64 ELF, static linking and checksums. The three duplicated docs have since been removed; current head is 1a2ba68751059175ce50a1cd9dbb81349d33be49; exact-head cleanup run [47432938522](https://github.com/Joka-kun/tachyon/actions/runs/47432938522) has Frontend/Locale and ShellCheck/Packager PASS, while the Rust job is still building ARMv6/ARMv7 packages.
4. **Keep #139 stacked on #138.** It ports the previously qualified diagnostics and UBUS snapshots by exact matching hunks. Wait for #138 and #139 exact-head CI before further stack changes.
5. **Keep #137 closed unmerged.** Its stale geo/sync work is superseded by #119; revive only if a unique behavior is proven missing.
6. Freeze new sibling optimization branches. The repository currently has 58 open PRs and at least 100 listed branches. Close or consolidate a branch only after proving all unique behavior is retained.

## P1 — architecture and performance

- At #99 head, Telegram read-only menu paths contain zero full-store clones and zero full-LiveTelemetry clones. Twenty-three full-store clones remain only in checked mutation/transaction paths; preserve them until a delta-transaction design proves equivalent concurrency, persistence and rollback.
- #138 consolidates device read models and releases the store guard before copying live LAN devices; collection, discovery, merge and sorting happen after the read guards are released. It narrows lock overlap, not the number of LAN-vector copies.
- Capture the store and live snapshots together using the established `data` → `live` read-lock order. Clone only the raw registry/section inputs required by the selected view plus `live.lan_devices`; release both guards before building route/exclusion/label indexes, merging/sorting devices or rendering. Build detail-only exclusions/labels/visible-section data only for the device-detail path.
- The shared device snapshot also builds detail-only indexes on list/WOL paths. Measure before splitting it into multiple projections; avoid extra abstractions without a demonstrated benefit.
- Core config projection omits UI/runtime collections and copies only `telegram.bot_proxy_section` from Telegram config, but it still clones `GlobalSettings` wholesale. The compiler directly reads 58 settings fields plus helper-mediated inputs from a 229-field settings object; do not claim a minimal settings projection. A narrower DTO requires a complete transitive field audit and populated Full/Light parity tests.
- #97 diagnostics projections and #98's UBUS LeakCheckSettingsSnapshot are now ported into #119 head e851fc7 by exact-context hunks. #119's existing store helpers and route-explain implementation were retained; no older store.rs was copied. Static source counts: diagnostics full-store clones 11 → 7 and full-live clones 3 → 0; UBUS full-store clones 16 → 15 and full-live clones 3 → 2. New exact-head CI is pending; these counts do not prove runtime speedup. Once #119 is qualified, close #97/#98 as superseded only after confirming their unique tests/behavior are present. #100 remains deferred until store read-lock wait/hold is benchmarked.
- Split large modules only along cohesive ownership boundaries with explicit dependencies and characterization/golden tests. File length alone is not a reason to split.
- Build-versus-adopt decision (source-reviewed): `rmcp` 3.12.1 is the official, actively maintained Rust MCP SDK, but it is not a drop-in for Tachyon's 2024-11-05 POST/stdio subset: 3.x targets Streamable HTTP and intentionally omits the legacy 2024-11-05 HTTP+SSE transport. Its server/HTTP feature set also adds a materially larger dependency surface (including `schemars`, `uuid`, `tokio-util`, `futures`, `indexmap`, `http-body*`, `sse-stream`, and duplicate `sha2`/`base64`/`rand` versions) and has Rust 1.88 MSRV. Keep the current small MCP adapter until a feature-gated prototype proves protocol parity, MIPS32/musl compatibility, and lower total maintenance/resource cost. `uhttpd-mod-ubus` is an OpenWrt HTTP/JSON-RPC proxy, not a replacement for the Rust domain UBUS adapter or Entware path. Keep native `ipkg-build`/`apk mkpkg` as packaging validators; set `SOURCE_DATE_EPOCH` explicitly because `ipkg-build` falls back to wall-clock time when it is unset.
- Next bounded candidate: move UBUS check_fakeip ahead of the generic full-store/full-telemetry CLI snapshots; it consumes only FakeIP settings, section flags and two live scalars. Reuse the new FakeIP projection, preserve REST/UBUS payload parity, and test that the early dispatch does not change command routing.
- No numeric runtime speedup is claimed without same-device A/B measurements: CPU, allocations, RSS, lock wait/hold and p50/p95 latency.

## P2 — cleanup

- Latest audited #99 tree: 632 tracked blobs / 29,419,092 bytes. No additional orphan is established; duplicate PO/POT locale mirrors are active frontend/LuCI inputs.
- The three documentation files formerly duplicated in #138 have been removed from its feature branch; canonical copies remain in PR #42.
- Keep only proven cleanup removals: obsolete compiled Russian .lmo, unreferenced README divider SVG and stale SFTP .env.example. tmp_msg.txt is legacy-main only.
- Preserve generated Full/Light assets, translations, tests, fixtures, screenshots, platform adapters, install scripts and package inputs.
- Delete only after checking tracked references, generators, tests, package consumers and runtime paths on the exact candidate commit.

## Acceptance

- Exact combined-head Full/Light formatting, Clippy, unit/integration tests and feature gates.
- Service-probe, Pure-Rust/musl audit, MIPS32 atomics and required cross-compilation.
- ARMv6/ARMv7 and ARM64 packages with exact source SHA, payload identity, ELF checks and verified checksums.
- Frontend/locale, ShellCheck, packager and service-hook checks.
- Golden/regression tests for config JSON, REST/UBUS/MCP, transactions, backup/rollback and restart recovery.
- Same-device before/after benchmarks with identical target, binary, Core, config, edition, workload and warm-up.

## Safety

No merge, release, package promotion, install, deployment, router configuration change, service interruption, force-push, destructive history rewrite or Tachyon Core modification without separate explicit authorization. Never bypass a service-running or workspace-integrity hold.


## Next P1 — SOURCE_DATE_EPOCH reproducibility task

- Set a stable package timestamp from the exact source commit in `build.sh` / release workflow; provide a deterministic fallback for source archives and direct packager use.
- Add a two-build byte-identity test for IPK and APK. Keep the existing Entware repeat-build test.
- Verify IPK `Installed-Size` semantics against upstream before changing metadata.
- Evaluate official OpenWrt `ipkg-build` and `apk mkpkg` as pinned compatibility validators before considering a packager replacement. Do not add SDK dependencies or change the packaging contract without a measured benefit.


## 2026-12-05 — diagnostics snapshot integration checkpoint

- PR #138 remains the device/config projection parent at head `1a2ba68751059175ce50a1cd9dbb81349d33be49`; exact-head run `47432938522`: Frontend and ShellCheck/Packager passed, Rust qualification was still building ARMv6/ARMv7 release binaries at last poll.
- PR #139 is a code-only child of #138: head `d9d807cba2bf5f3f48e4fc6378fa7905c81fe3a9`, base exactly `1a2ba68751059175ce50a1cd9dbb81349d33be49`. Its run `47435244396`: ShellCheck/Packager passed; Frontend/Locale was running; Rust job had not yet reported at last poll.
- #139 ports the applicable Local Doctor, AI Doctor, Leak Check and FakeIP read-model changes from previously CI-green #97, plus the UBUS Leak Check settings/DNS snapshot from previously CI-green #98. Historical CI is not evidence for the combined #139 head.
- Porting was hunk-based: 19 applicable #97 diagnostics hunks and all 7 #98 UBUS hunks applied. Three superseded Route Explain hunks and their two tests were deliberately omitted; current Route Explain code was preserved. Existing `projection_base()` / `empty_base()` helpers were reused, not duplicated.
- Do not merge #139 before its exact-head Full/Light, frontend, packaging, cross-target and artifact checks finish and #138 is qualified. Keep the stack #119 → #99 → #138 → #139; no sibling fork or force-push.
- The diagnostic read models are still compatibility projections into `RouterStoreData`, with sentinel entries for collections consumed only via `is_empty()`. A future typed DTO refactor must first isolate helper contracts and preserve behavior parity.
- Store and live snapshots are acquired separately, not atomically. Treat their combined view as eventually consistent; do not extend lock lifetime across network, filesystem or blocking work.
- No dependency, schema, package contract or runtime configuration change was made. No file was deleted, moved or archived.

