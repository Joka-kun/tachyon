# Tachyon Fork — Engineering Notes

Last updated: 2026-12-05

## Store revision and transaction contract

`RouterStoreData.base_revision` is process-local metadata (`serde(skip)`) and therefore becomes zero after JSON/LKG deserialization. It must never be treated as an implicit permission to replace the current store.

- `StoreDataLock` advances its revision when a mutable write guard is dropped.
- Ordinary `commit_transaction*` rejects revision zero and rejects a candidate whose revision differs from the current store.
- The candidate is checked before expensive validation/compilation and again under the final store write lock before publication.
- `commit_transaction_replacement*` is the explicit path for externally loaded replacement data. The caller must capture the expected revision before loading or parsing the replacement and pass that exact revision through.
- Do not stamp a replacement with the current revision immediately before commit: that would conceal writes that happened during preparation.

## Replacement call-site rules

Use explicit replacement semantics for REST full-store import/restore, UBUS config import, LKG/history rollback, snapshot restore, factory reset and other operations that intentionally replace the whole store.

Use ordinary checked transactions for partial mutations cloned from `state.data`; the clone carries its original revision and will conflict if another writer commits first.

`/api/store` and `/api/wizard/apply` capture the revision before deserialization and inline subscription parsing. `/api/restore` captures it before the pre-restore snapshot and parsing. Both profile and raw JSON restore use the explicit replacement API.

## JSON/UCI mirror publication

### Serialized publication protocol

State-aware mirror publication uses a per-`AppState` `mirror_sync_lock`:

1. Acquire the mirror lock before selecting a snapshot.
2. Read and clone the latest `RouterStoreData` under a short `state.data.read()` guard.
3. Drop the Store read guard immediately after the ownership copy.
4. Build `PreparedSources`, per-section metadata and subscription caches, apply Telegram's compatibility serializer when enabled, and perform filesystem writes while retaining only the mirror lock.
5. Release the mirror lock only after the JSON/UCI map and derived cache publication are complete.

A later publisher waits for the current publisher, then re-reads the latest Store. It must not reuse a candidate or detached snapshot captured before acquiring the mirror lock. This prevents an older publisher from finishing after and overwriting a newer publication, provided every relevant state-changing path uses the state-aware helper.

Production state-aware paths in REST, UBUS, CoreManager, startup/reload and Telegram Bot commit/restore/import/quick-fix now use the shared helpers. Low-level `sync_from_store_to_json_and_cache`, `sync_section_cache` and `set_json_sections_snapshot` remain implementation primitives for the helpers and local test fixtures; do not call them directly from new production paths.

External section maps from restore/import/reset must be supplied only after the store transaction succeeds. The full publication helper applies the supplied map, regenerates the JSON/UCI representation from the latest owned Store snapshot, then publishes derived caches. A failed transaction must leave the existing mirror untouched.

### Snapshot trade-off and next optimization

The current owned snapshot is a full `RouterStoreData` clone. This bounds Store read-lock duration and gives the cache builders a consistent owned view, but it adds one full clone per mirror publication. It is an interim correctness/lock-duration trade-off, not a proven performance win.

### First-pass cache input audit

The current call graph suggests a smaller cache-only projection than `RouterStoreData`:

- `sync_section_cache` directly reads `settings` and `outbound_sources`.
- `PreparedSources::build` reads `outbound_sources` and `outbound_groups`.
- `collect_section_sources_with_owner` reads `sections`, `outbound_sources`, `outbound_groups` and `balancers`.
- `build_all_section_balancer_caches_with_prepared` reads `sections`, `outbound_sources`, `outbound_groups` and `balancers`.
- Metadata/subscription generation uses the same source/section inputs plus settings.

Candidate cache projection: `settings`, `sections`, `outbound_sources`, `outbound_groups`, `balancers`. This is a first-pass field map, not a final contract; verify every transitive helper and feature-gated path.

The generic JSON/UCI map builder consumes a wider configuration surface (including settings, Telegram, guest mode, sections, conditions, sources, balancers, groups and migration metadata). The follow-up should build that owned JSON map separately under the short Store read guard, capture only the cache projection, release the guard, then persist the map and build/write caches. Apply Telegram's compatibility mapping before publishing the map. Do not deep-clone the whole store merely to carry it across filesystem work.

The existing `core_config_projection` is reusable evidence but is broader than this cache-only candidate: it also copies conditions, servers, profiles, schedules and the Telegram bot-proxy field. Do not treat it as the minimal cache projection without parity tests.

Measure same-device CPU, peak RSS, allocations and Store/mirror lock wait/hold times before claiming improvement.


## Constrained async stack

AI Doctor v4 assembles a comparatively large async analysis future. Heap-pin that future at entry points and test call sites so it does not inflate caller stack frames on targets and CI runs using a 512 KiB thread stack. Do not mask stack regressions by increasing `RUST_MIN_STACK` or ignoring the tool-loop test.

## Read models and performance

- Read-only diagnostics should copy only the fields required by the view, not full `RouterStoreData` or `LiveTelemetry`.
- Telegram device lists use compact `DeviceViewEntry` rows and build detail-only indexes only for detail screens.
- Device callbacks carry stable IP identity, not a sorted-vector index; missing devices must fail closed.
- Keep filesystem discovery, Core requests, sorting and expensive rendering outside store/live lock scopes.
- Do not infer a runtime speedup from source-level clone counts. Record same-device CPU, RSS, allocations and lock wait/hold measurements.

## Cleanup policy

Before deleting any file, verify references in Rust/frontend source, build scripts, packaging manifests, CI, docs, tests and downstream compatibility paths. Retain tests, migration fixtures, provenance and compatibility re-exports unless a separate removal proof exists. The latest tracked-tree scan covered 637 paths and found no obvious generated, backup, temporary or binary artifacts; retain the canonical Cargo and frontend package lockfiles.

## Known qualification constraints

- PR #119 remains Draft and stacked on an architecture parent that still requires reconciliation.
- PR #168 and documentation PR #184 are separate Draft branches based on the current PR #119 head; neither is merged or qualified.
- PR #143 is superseded by #119; do not duplicate its implementation.
- A passing historical CI run qualifies only its exact commit tree, not later rebases or commits.
- Tachyon Core, the live router, service state and deployed packages are out of scope for this architecture-only work.