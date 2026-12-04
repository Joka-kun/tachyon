# ROADMAP — Tachyon Fork

Last updated: 2026-12-05

> Execution plan, not an activity log. Live SHAs and CI belong in [PROJECT_STATUS.md](PROJECT_STATUS.md); design evidence belongs in [ARCHITECTURE.md](ARCHITECTURE.md) and [ENGINEERING_NOTES.md](ENGINEERING_NOTES.md); file-retention evidence belongs in [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Target architecture

- One Rust control-plane daemon; separately managed upstream `tachyon-core` data plane.
- Native OpenWrt procd/UCI/ubus integration; retain the Entware init boundary.
- REST, UBUS, MCP and Telegram remain thin adapters over shared domain operations.
- One canonical state owner, checked mutation transactions and one lifecycle owner for install, backup and rollback.
- Preserve config JSON, routing, DNS, WireGuard, firewall, UCI/LuCI batch-edit/apply, external UCI-change detection, backup/rollback and restart semantics.
- Do not add microservices, a database, broker, second supervisor, web framework or speculative abstraction. Do not modify upstream Core.
- Prefer mature existing components only when compatibility, security, target footprint and operational cost are demonstrated.

## P0 — qualify the parent-first stack

1. **Architecture parent #119.** Current head `fc02403a09f4492c56dada9bfa87c8e44297e3b5`, based on #125 `15877bf2b6f4e42f69e6080e60665ee2d5b862d0`. Latest run `47440879853`: ShellCheck/Packager and Frontend/Locale PASS; Rust qualification is running. Keep Draft until exact-head Full/Light tests, portability and package provenance finish.
2. **Telegram device child #143.** Current head `d5b19de52fef702fb8af75871d423a52c85d6aa6`, based on #119 `fc02403a09f4492c56dada9bfa87c8e44297e3b5`. Latest run `47440947139`: ShellCheck/Packager PASS; Frontend/Locale is running; Rust and package gates are pending. It is a one-file device-detail projection change in `src/tg_bot/menus.rs`.
3. **CLI component snapshot child #147.** Current head `56e91802505e601e1faf23abfe2cc38593f368e8`, based on #119 `fc02403a09f4492c56dada9bfa87c8e44297e3b5`. Latest run `47441063518`: ShellCheck/Packager PASS; Frontend/Locale is running; Rust and package gates are pending. It changes only `src/ubus_bridge.rs`; independent component commands now run before the full Store clone.
4. **Source candidates #138/#99.** #138 supplies the latest device-detail implementation now ported to #143. #99's telemetry/read-projection changes are already incorporated into #119; its exact-head run `47427285511` passed 4/4 including ARM64 package provenance. Do not merge these source branches directly.
5. **Superseded candidates.** #137, #139, #140, #141, #142, #144 and #145 are closed without merge; branches remain for audit. #139/#145 contained diagnostics/UBUS projections already present in #119. #144 failed Clippy and was replaced by the current code-only #147 with the let-chain fix and expanded classification tests.
6. **Keep one stack.** Do not create sibling optimization branches. Rebase parent-first onto the latest #119 head; all child exact-head CI must run against the same parent SHA.

## P1 — architecture and performance

- **Read-model boundary:** prefer field-limited immutable projections; release Store/Live guards before network, filesystem, discovery, sorting, rendering or blocking work.
- **Telegram devices:** #143 keeps detail-only exclusion/label/button indexes out of list and WoL paths; preserve source-order first-route precedence, registry overlays, empty-list discovery and sorting.
- **CLI Store snapshot:** #147 tries independent component commands before cloning `RouterStoreData`. Only `subscription_update`, `subscription_update_async`, `subscription_update_if_due` and `service_health_check` require the detached snapshot. Keep the existing snapshot for those branches and for all mutation paths.
- **Next bounded audit — CLI Live snapshot:** `execute_pure_rust_tachyon_cli` still clones the full `LiveTelemetry` for route/state commands. The route handler reads a limited set of scalars plus node latencies, event/job data; it does not need LAN devices, throughput history, recent logs, honeypot collections or unrelated telemetry. Design a typed `CliRouteLiveSnapshot` only after a transitive per-command field audit; precompute event/job aggregates and copy only requested job/recent incident data. Add full-vs-projection parity tests before changing the handler contract.
- **Transaction correctness:** full candidate clones in mutation paths remain until a versioned-candidate contract protects against stale writes. The global commit mutex serializes publication but does not itself prove a candidate was built from the latest store generation. Add deterministic stale-candidate conflict tests before introducing delta mutations.
- **UBUS/config validation:** #119 now uses `core_config_projection()` and reuses the planner's compiled config through `analyze_config_plan_with_compiled`; preserve Full/Light validation-report and compiled-JSON parity tests.
- **Observer policy:** keep delivery policy separate from the event-observer domain snapshot; pass notification flags explicitly rather than duplicating quiet-hours/notification policy state.
- **Module boundaries:** review #93 UBUS CLI command extraction and #95 URI parser extraction parent-first. Split large modules only along cohesive ownership boundaries with characterization/golden tests; file length alone is not a reason to split.
- **No numerical performance claim** without same-device A/B measurements: CPU, allocations, RSS, lock wait/hold and p50/p95 latency with identical binary, Core, config, edition, workload and warm-up.

## P2 — cleanup

- Latest tracked-tree audit at #119 head `8f8d1676`: 634 blobs; no new safe orphan or temporary artifact was established.
- The only exact duplicate-blob groups are mirrored PO/POT locale catalogs consumed by separate frontend and LuCI packaging paths; keep both.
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
