# ROADMAP — Tachyon Fork

Last updated: 2026-12-05

> Execution plan, not an activity log. Live SHAs and CI belong in [PROJECT_STATUS.md](PROJECT_STATUS.md); design evidence belongs in [ARCHITECTURE.md](ARCHITECTURE.md) and [ENGINEERING_NOTES.md](ENGINEERING_NOTES.md); file-retention evidence belongs in [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Target architecture

- One Rust control-plane daemon; separately managed upstream `tachyon-core` data plane.
- Native OpenWrt procd/UCI/ubus integration; retain the Entware init boundary.
- REST, UBUS, MCP and Telegram remain thin adapters over shared domain operations.
- One canonical state owner, version-checked mutation transactions and one lifecycle owner for install, backup and rollback.
- Preserve config JSON, routing, DNS, WireGuard, firewall, UCI/LuCI batch-edit/apply, external UCI-change detection, backup/rollback and restart semantics.
- Do not add microservices, a database, broker, second supervisor, web framework or speculative abstraction. Do not modify upstream Core.
- Prefer mature existing components only when compatibility, security, target footprint and operational cost are demonstrated.

## P0 — qualify the parent-first stack

1. **Architecture parent #119.** Current head `8f6c6e22f408745c3ffd23ccc5820f031f6d0590`, based on #125 `15877bf2b6f4e42f69e6080e60665ee2d5b862d0`. Latest run `47443426547`: ShellCheck/Packager PASS; Frontend/Locale is running; Rust qualification is pending. Keep Draft until exact-head Full/Light tests, portability and package provenance finish.
2. **CLI component Store snapshot #147.** Current head `56e91802505e601e1faf23abfe2cc38593f368e8`, based on older #119 head `8f8d1676f35208df5e81c161bcb5661d16710d99`. Latest run `47441063518`: ShellCheck/Packager and Frontend/Locale PASS; Rust/Pure-Rust/ARM package job is still running. The parent has since advanced to `8f6c6e22f408745c3ffd23ccc5820f031f6d0590`; rebase this child parent-first after #119 qualification and rerun exact-head CI.
3. **UCI rollback revision chain #155.** Current head `c7f609c667ea00e57a6e463744d036409c10215a`, based on #119 `8f6c6e22f408745c3ffd23ccc5820f031f6d0590`. Latest run `47443446709`: ShellCheck/Packager PASS; Frontend/Locale is running; Rust/package gates are pending. It fixes a concurrency window in the versioned rollback contract.
4. **Device detail projection.** The substantive #143 lock-scope change is already present in #119: Store and Live snapshots are captured separately, and discovery/merge/sort run after guards are released. #143 was closed; its only remaining unique change was an unbenchmarked `Vec::with_capacity` tweak and was not ported.
5. **Source candidates #99/#138.** #99 telemetry/read projections and #138 device-detail source code are already incorporated into #119. Do not merge these source branches directly.
6. **Superseded candidates.** #137, #139, #140, #141, #142, #143, #144 and #145 are closed without merge; branches remain for audit. #139/#145 duplicated diagnostics/UBUS projections already in #119. #144 failed Clippy and was replaced by #147. #143's substantive lock-scope work was already in #119.
7. **Keep one stack.** Do not create sibling optimization branches. Rebase parent-first onto the latest #119 head; all child exact-head CI must run against the same parent SHA.

## P1 — architecture and performance

- **Read-model boundary:** prefer field-limited immutable projections; release Store/Live guards before network, filesystem, discovery, sorting, rendering or blocking work.
- **Telegram devices:** #119 already has the device-detail model and the important lock-scope boundary. Preserve source-order first-route precedence, registry overlays, empty-list discovery and sorting. Avoid unmeasured allocation micro-optimizations.
- **CLI Store snapshot:** #147 tries independent component commands before cloning `RouterStoreData`. Only `subscription_update`, `subscription_update_async`, `subscription_update_if_due` and `service_health_check` require the detached snapshot.
- **Versioned Store publication:** #119 adds a process-local Store revision, stamped into cloned candidates; mutable guards advance it; transactions check candidate revision before validation and again under the write lock immediately before publication. A stale-candidate regression covers competing candidates and direct writes.
- **UCI rollback:** #155 advances the saved rollback revision only from the exact candidate revision of a successful UCI sync. If another writer intervenes before or after the UCI commit, the rollback baseline is invalidated or rejected rather than overwriting the unrelated change.
- **Remaining transaction audit:** enumerate all intentional full replacements and any candidate with `base_revision == 0`; imports, snapshot restore, known-good restore and reset must explicitly capture the current revision. Preserve a clear distinction between conditional rollback and intentional overwrite.
- **Next bounded audit — CLI Live snapshot:** `execute_pure_rust_tachyon_cli` still clones the full `LiveTelemetry` for route/state commands. The handler reads selected scalars plus node latencies, event/job data; it does not need LAN devices, throughput history, recent logs, honeypot collections or unrelated telemetry. Design a typed `CliRouteLiveSnapshot` only after a transitive per-command field audit; precompute event/job aggregates and copy only requested job/recent incident data. Add full-vs-projection parity tests before changing the handler contract.
- **UBUS/config validation:** #119 uses `core_config_projection()` and reuses the planner's compiled config through `analyze_config_plan_with_compiled`; preserve Full/Light validation-report and compiled-JSON parity tests.
- **Observer policy:** keep delivery policy separate from the event-observer domain snapshot; pass notification flags explicitly rather than duplicating quiet-hours/notification policy state.
- **Module boundaries:** review #93 UBUS CLI command extraction and #95 URI parser extraction parent-first. Split large modules only along cohesive ownership boundaries with characterization/golden tests; file length alone is not a reason to split.
- **No numerical performance claim** without same-device A/B measurements: CPU, allocations, RSS, lock wait/hold and p50/p95 latency with identical binary, Core, config, edition, workload and warm-up.

## P2 — cleanup

- Latest tracked-tree audit at #119 head `8f6c6e22f408745c3ffd23ccc5820f031f6d0590`: `634` blobs / `29,527,435` bytes.
- Exact duplicate-blob groups remain mirrored PO/POT locale catalogs consumed by separate frontend and LuCI packaging paths; keep both.
- Preserve generated Full/Light assets, translations, tests, fixtures, screenshots, platform adapters, install scripts and package inputs.
- Existing cleanup candidates #80/#82 remain separate and require current-parent reference/package checks. Do not duplicate the divider SVG deletion already represented by the cleanup work.
- Delete only after checking tracked references, generators, tests, package consumers, install/uninstall scripts and runtime paths on the exact candidate commit.
- No source, generated asset, locale catalog or package input was deleted in this continuation.

## Acceptance gates

- Exact-head Full/Light formatting, Clippy, unit/integration tests and feature gates.
- Service-probe, Pure-Rust/musl audit, MIPS32 atomics and required cross-compilation.
- ARMv6/ARMv7 and ARM64 packages with exact source SHA, payload identity, ELF checks and verified checksums.
- Frontend/locale, ShellCheck, packager and service-hook checks.
- Golden/regression tests for config JSON, REST/UBUS/MCP, transactions, backup/rollback and restart recovery.
- Same-device before/after benchmarks with identical target, binary, Core, config, edition, workload and warm-up.

## Safety

No merge, release, package promotion, install, deployment, router configuration change, service interruption, force-push, destructive history rewrite or Tachyon Core modification without separate explicit authorization. Never bypass a service-running or workspace-integrity hold.
