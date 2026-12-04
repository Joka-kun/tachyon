# Tachyon 2.0 — Engineering Architecture

Source-derived architecture map for the `Joka-kun/tachyon` fork. Baseline: `qualification/product-upstream-architecture-stack-20261204` at `a510d77fba5be274433b974b8501e58dc6206dcc`.

## System shape

Tachyon 2.0 is a single Rust 2024 executable. The controller configures and observes the separately maintained Tachyon Core; the fork's architecture work does not modify Core.

```mermaid
flowchart TD
  CLI[main.rs / CLI / daemon] --> STATE[AppState]
  API[api.rs / REST] --> STATE
  UBUS[ubus_bridge.rs / LuCI + UBUS + CLI] --> STATE
  TG[tg_bot.rs / Telegram] --> STATE
  MCP[mcp.rs / MCP] --> STATE
  STATE --> STORE[RouterStoreData]
  STATE --> LIVE[LiveTelemetry]
  STORE --> TX[transaction.rs]
  STORE --> CFG[config_gen.rs]
  CFG --> CORE[CoreManager / Tachyon Core]
  CORE --> NET[net_stack.rs / net_stack_iptables.rs]
  PLATFORM[platform.rs / platform_keenetic.rs] --> NET
  DIAG[diagnostics.rs / AI Doctor] --> STATE
  UPDATE[updater.rs / watchdog.rs] --> CORE
  SNAP[snapshots.rs] --> STORE
```

## Responsibility map

| Area | Main source files | Responsibility |
|---|---|---|
| Entry and lifecycle | `src/main.rs` | CLI forwarding, daemon startup, graceful shutdown and runtime markers. |
| State and domain model | `src/store.rs` | `AppState`, persistent `RouterStoreData`, volatile `LiveTelemetry`, bounded telemetry collections and persistence. |
| Mutation safety | `src/transaction.rs` | Candidate validation, transactional commits, config-plan analysis and rollback-oriented state transitions. |
| Core configuration | `src/config_gen.rs` | Compile router state into Tachyon Core configuration and normalize supported inputs. |
| Core lifecycle | `src/core_mgr.rs` | Control and observe the separate Tachyon Core process. |
| Network integration | `src/net_stack.rs`, `src/net_stack_iptables.rs` | OpenWrt nftables and Entware/iptables network-stack compilation and reconciliation. |
| Platform boundaries | `src/platform.rs`, `src/platform_keenetic.rs`, `src/sys_info.rs` | Platform paths, capabilities, device/system information and platform-specific behavior. |
| Control surfaces | `src/api.rs`, `src/ubus_bridge.rs`, `src/mcp.rs`, `src/tg_bot.rs` | REST, LuCI/UBUS compatibility, MCP and Telegram command surfaces. |
| Operations and diagnostics | `src/diagnostics.rs`, `src/ai_doctor.rs`, `src/smart_detect.rs`, `src/watchdog.rs` | Health checks, route explanations, diagnostics, detection and recovery behavior. |
| Snapshots and updates | `src/snapshots.rs`, `src/updater.rs`, `src/config_history.rs`, `src/switch_history.rs` | Profile import/export, binary backup/rollback, component updates and history. |
| Shared low-level helpers | `src/geo.rs`, `src/sync_primitives.rs`, `src/simple_regex.rs` | Pure helpers and portable primitives with limited dependency direction. |

## State and concurrency model

- `AppState.data` is a versioned `StoreDataLock` around async read/write access to `RouterStoreData` for persistent configuration and domain objects. Mutable guards advance an in-memory revision.
- `AppState.live` is a separate async `RwLock<LiveTelemetry>` for volatile runtime state and observations.
- Read-only handlers should capture the smallest projection they need, release guards before slow I/O, and avoid cloning the full store or live telemetry when a small view will do. The parent includes `core_config_projection()` for Core/route-explanation paths.
- Mutations should continue through the established candidate/validation/transaction path. Transaction candidates capture a base revision and are rejected if stale before or after validation; external replacement paths use explicit revision-guarded commits. A read projection must never be reused as a persisted mutation candidate.
- Do not replace a short clone with serialization or network work while holding a read lock unless measured lock wait/hold data demonstrates that the trade-off is safe.
- Preserve the established lock order wherever multiple state guards are acquired.

## Build and portability model

- `Cargo.toml` defines a default `full` feature set and a `light` build with no default features.
- The manifest currently has nine direct dependencies: `anyhow`, `base64`, `num-bigint`, `rand`, `serde`, `serde_json`, `sha2`, `tokio`, and `x25519-dalek`.
- Full/Light compile and test gates are both required for shared source changes.
- The project explicitly supports targets without native 64-bit atomics through `src/sync_primitives.rs`; do not introduce direct `AtomicU64`/`AtomicI64` usage outside that boundary.
- Prefer existing standard-library and platform mechanisms over new crates unless a measured need justifies the dependency.

## Architectural pressure points

- `src/ubus_bridge.rs` (23,940 lines) is a large compatibility/control-plane module. Split it only along real command or protocol boundaries, preserve explicit imports and feature predicates, and qualify the combined branch.
- `src/store.rs` (16,667 lines) is a large state/model module. Separate persistent domain state from volatile telemetry and mutation behavior only where ownership becomes clearer.
- `src/snapshots.rs` (2,761 lines) combines profile snapshots, import/export, transfer tickets and binary backup/rollback. Review lock duration, file I/O and ownership before extracting modules.
- Existing PR #93 proposes extracting UBUS CLI command groups; it is based on an older branch and must be reconciled parent-first.
- Existing PR #95 proposes a proxy URI parser boundary; it also requires parent-first reconciliation.

## Current optimization candidates

### PR #147 — CLI lazy store snapshot

PR #147 proposes changing the UBUS component CLI dispatcher so independent commands run before cloning the full `RouterStoreData`. The detached snapshot remains for `subscription_update`, `subscription_update_async`, `subscription_update_if_due` and `service_health_check`. `component_action` uses `AppState` directly for its language update and does not need the dispatcher's snapshot.

### PR #148 — fw4 flow-offload projection

PR #148 adds `FlowOffloadGuardSnapshot`, a purpose-built eight-field projection for the `sync_flow_offload_guard` diagnostic quick fix. It preserves the existing store-based compiler/synchronizer interfaces as wrappers, extracts value-based IPv6 resolution, and releases the store read guard before WAN, filesystem and nftables I/O.

Both are Draft candidates, not part of the parent baseline. They reduce unnecessary full-store copies structurally; numerical latency, CPU or RSS improvements require matched-device benchmarks and exact-head qualification.

## Design rules

1. Prefer one process and existing platform mechanisms unless measured requirements justify more services.
2. Keep the controller core stable and secondary adapters replaceable at explicit boundaries.
3. Do not add abstractions around every function; introduce them where they remove coupling or make a real replacement possible.
4. Preserve upstream compatibility and keep fork-only changes small and easy to rebase.
5. Prefer a maintained existing implementation over a custom subsystem after checking compatibility, maintenance, security, resource cost and operational burden.
6. Treat documentation as a description of the source tree, not proof that an implementation exists.
