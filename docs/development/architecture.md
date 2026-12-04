# Tachyon 2.0 — Engineering Architecture

Source-derived architecture map for the `Joka-kun/tachyon` fork. Baseline: PR #119 architecture stack, parent SHA `8f6c6e22f408745c3ffd23ccc5820f031f6d0590`; this branch adds the flow-offload projection described below.

## System shape

Tachyon is a single Rust 2024 executable with Full and Light feature configurations. The controller manages Tachyon Core as a separate process; this fork's architecture work does not modify Core.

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

| Area | Primary source files | Responsibility |
|---|---|---|
| Process entry and lifecycle | `src/main.rs` | CLI forwarding, daemon startup, graceful shutdown, runtime markers. |
| State and domain model | `src/store.rs` | `AppState`, persistent `RouterStoreData`, runtime `LiveTelemetry`, bounded telemetry collections and persistence. |
| Mutation safety | `src/transaction.rs` | Candidate validation, transactional commits, config-plan analysis and rollback-oriented state transitions. |
| Core configuration | `src/config_gen.rs` | Compile router state into Tachyon Core configuration; parse and normalize supported inputs. |
| Core lifecycle | `src/core_mgr.rs` | Control and observe the separate Tachyon Core process. |
| Network integration | `src/net_stack.rs`, `src/net_stack_iptables.rs` | OpenWrt nftables and Entware/iptables network-stack compilation and reconciliation. |
| Platform boundaries | `src/platform.rs`, `src/platform_keenetic.rs`, `src/sys_info.rs` | Platform paths, capabilities, device/system information and platform-specific behavior. |
| External control surfaces | `src/api.rs`, `src/ubus_bridge.rs`, `src/mcp.rs`, `src/tg_bot.rs` | REST, LuCI/UBUS compatibility, MCP and Telegram command surfaces. |
| Operations and diagnostics | `src/diagnostics.rs`, `src/ai_doctor.rs`, `src/smart_detect.rs`, `src/watchdog.rs` | Health checks, route explanations, diagnostics, detection and recovery behavior. |
| Snapshots and updates | `src/snapshots.rs`, `src/updater.rs`, `src/config_history.rs`, `src/switch_history.rs` | Profile import/export, binary backup/rollback, component updates and history. |
| Small shared boundaries | `src/geo.rs`, `src/sync_primitives.rs`, `src/simple_regex.rs` | Pure helpers and portable primitives with limited dependency direction. |

## State and concurrency model

- `AppState.data` is an async `RwLock<RouterStoreData>` for persistent configuration and domain objects.
- `AppState.live` is a separate async `RwLock<LiveTelemetry>` for volatile runtime state and observations.
- Read-only handlers should capture the smallest projection they need, release guards, and only then perform slow I/O.
- Mutations continue through the established candidate/validation/transaction path. A read projection is not a persisted mutation candidate.
- `StoreDataLock` advances an in-memory revision on mutable guards; transaction candidates carry their base revision and are rejected if stale before or after validation. External replacement APIs require a revision captured before the source is loaded.
- Avoid holding state guards across filesystem, subprocess, network, or Telegram operations.
- Preserve the established lock order wherever multiple state guards are acquired.

## Snapshot/projection pattern

A projection is an immutable, purpose-specific value assembled under a short read guard. It should contain only fields consumed by the operation.

- Telegram observer projections separate persistent-store facts from selected runtime telemetry and keep delivery policy outside the observer domain snapshot.
- Device list/detail projections separate list-row data from detail-only indexes; the child PR #143 is a separately qualified candidate, not part of the #119 parent tree.
- The flow-offload guard uses `FlowOffloadGuardSnapshot`: five strings and three booleans are copied from `GlobalSettings`. It includes the three IPv6 inputs needed to preserve the existing effective-IPv6 resolver semantics.
- The quick-fix caller releases `AppState.data` before WAN probing, filesystem writes, and nftables commands.
- Public store-based compiler/synchronizer entry points remain compatibility wrappers around the projection-based implementation.
- Transactional mutations intentionally retain full candidate state where validation and commit semantics require it; explicit replacement commits prevent stale snapshots from overwriting concurrent writes.

## Build and portability model

- `Cargo.toml` defines Full and Light feature configurations; both must compile and test after shared-source changes.
- The project supports targets without native 64-bit atomics through `src/sync_primitives.rs`; do not introduce direct `AtomicU64`/`AtomicI64` usage outside that boundary.
- Prefer existing dependencies and standard-library functionality. Add a crate only for a concrete, measured requirement.
- Preserve OpenWrt, Entware, MIPS32, musl and ARM package behavior.

## Architectural pressure points

- `src/ubus_bridge.rs` is a large compatibility/control-plane module. Extract command groups only along stable protocol boundaries and reconcile stacked branches parent-first.
- `src/store.rs` is a large state/model module. Separate persistent domain state from volatile telemetry and mutation behavior only where ownership becomes clearer.
- `src/config_gen.rs` compiles multiple related outputs. Share pure input projections where they remove duplicate field selection without obscuring feature-specific behavior.
- `src/snapshots.rs` combines profile snapshots, import/export, transfer tickets and binary backup/rollback. Review lock duration and ownership before extracting modules.

## Design rules

1. Prefer one process and existing platform mechanisms unless measured requirements justify more services.
2. Keep the Core controller and secondary adapters independently replaceable at explicit boundaries.
3. Do not add abstractions around every function; introduce them where they remove coupling or make a real replacement possible.
4. Preserve upstream compatibility and keep fork-only changes small and easy to rebase.
5. Prefer a maintained implementation over a custom subsystem after checking compatibility, maintenance, security, resource cost and operational burden.
6. Treat documentation as a description of the source tree, not proof that an implementation exists.
