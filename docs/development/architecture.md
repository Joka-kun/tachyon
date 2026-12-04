# Tachyon 2.0 — Engineering Architecture

Source-derived architecture map for the `Joka-kun/tachyon` fork. Baseline: branch `qualification/product-upstream-architecture-stack-20261204`, commit `8f8d1676f35208df5e81c161bcb5661d16710d99`.

## System shape

Tachyon 2.0 is a single Rust 2024 executable with Full and Light feature configurations. The controller manages the separately maintained Tachyon Core; this fork's architecture work does not modify Core.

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
| Core configuration | `src/config_gen.rs` | Compile the router store into Tachyon Core configuration and parse/normalize supported inputs. |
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
- Read-only handlers should capture the smallest projection they need, release guards before slow I/O, and avoid cloning the full store or live telemetry when a small view will do.
- Mutations should continue through the established candidate/validation/transaction path. A read projection must never be reused as a persisted mutation candidate.
- Do not replace a short clone with serialization or network work while holding a read lock unless measured lock wait/hold data demonstrates that trade-off is safe.
- Preserve the established lock order wherever multiple state guards are acquired.

## Build and portability model

- `Cargo.toml` defines a default `full` feature set and a `light` build with no default features.
- Full/Light compile and test gates are both required for shared source changes.
- The project explicitly supports targets without native 64-bit atomics through `src/sync_primitives.rs`; do not introduce direct `AtomicU64`/`AtomicI64` usage outside that boundary.
- The manifest currently has nine direct dependencies. Do not add a crate for functionality already available in the standard library or existing dependencies without a concrete measured benefit.

## Architectural pressure points

- `src/ubus_bridge.rs` is a large compatibility/control-plane module. Split it only along real command or protocol boundaries, preserve explicit imports and feature predicates, and qualify the combined branch rather than merging stale stacked branches.
- `src/store.rs` is a large state/model module. Separate persistent domain state from volatile telemetry and mutation behavior only where ownership becomes clearer; line count alone is not sufficient justification.
- `src/snapshots.rs` combines profile snapshots, import/export, transfer tickets, and binary backup/rollback. Review lock duration, file I/O, and ownership before extracting modules.
- Existing PR #93 proposes extracting four UBUS CLI command groups; it is based on an older branch and must be reconciled parent-first against the current architecture stack.
- Existing PR #95 proposes a proxy URI parser boundary; it also requires parent-first reconciliation.

## Current optimization boundary

The CLI component dispatcher previously cloned the entire `RouterStoreData` before attempting every component command. The current child qualification change first dispatches component commands that do not require the detached store. Only `subscription_update`, `subscription_update_async`, `subscription_update_if_due`, and `service_health_check` receive the detached snapshot. `component_action` uses `AppState` directly for its language update and does not require the dispatcher snapshot.

This change reduces unnecessary copies on those command paths. It does not by itself establish a numerical latency, CPU, or RSS improvement; those require matched-device benchmarks.

## Design rules for future changes

1. Prefer one process and existing platform mechanisms unless measured requirements justify more services.
2. Keep the core controller and secondary adapters independently replaceable at explicit boundaries.
3. Do not add abstractions around every function; introduce them where they remove coupling or make a real replacement possible.
4. Preserve upstream compatibility and keep fork-only changes small and easy to rebase.
5. Prefer an existing maintained implementation over a custom subsystem after checking compatibility, maintenance, security, resource cost, and operational burden.
6. Treat documentation as a description of the source tree, not as proof that an implementation exists.
