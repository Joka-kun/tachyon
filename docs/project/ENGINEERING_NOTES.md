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

A detached Store snapshot is useful for moving expensive section-cache generation and filesystem I/O outside the Store lock, but it must not be published blindly: a newer Store writer may commit after the snapshot is captured.

The canonical full-sync path follows this order:

1. Acquire the per-AppState `mirror_sync_lock` so full mirror/cache publications are serialized.
2. Capture an owned Store snapshot and its `base_revision` under a short read guard; release that guard.
3. Reacquire the Store read guard immediately before JSON publication. If `base_revision` changed, replace the owned snapshot with the new revision and retry.
4. While the matching revision is pinned, acquire the global `json_sections_store` write lock, merge managed fields from the committed Store with the latest map (or an explicit restore/import seed), and persist the merged map.
5. Release the Store and global map locks before building per-section caches and performing their filesystem I/O. Keep the per-AppState mirror mutex until cache publication finishes.

This gives two distinct guarantees: the revision check prevents an older Store snapshot from overwriting newer managed values; the global map write lock makes the read/merge/replace operation atomic with partial UCI/UI map writers. Ordinary syncs merge against the latest map. Explicit restore/import/reset maps remain authoritative seeds for extension fields, while managed fields are regenerated from the current committed Store.

Do not hold the Store read guard through section-cache generation or per-section file I/O. Do not split map read and replacement into separate lock scopes. A failed Store transaction must never publish a supplied restore/import map.

Test-only detached sync helpers may remain behind `#[cfg(test)]`; production publication should go through `sync_app_state_to_json_and_cache` or the cache-only variant. Continue auditing all partial map writers and every commit path that needs a full mirror refresh versus a cache-only refresh.

## Constrained async stack

AI Doctor v4 assembles a comparatively large async analysis future. Heap-pin that future at entry points and test call sites so it does not inflate caller stack frames on targets and CI runs using a 512 KiB thread stack. Do not mask stack regressions by increasing `RUST_MIN_STACK` or ignoring the tool-loop test.

## Read models and performance

- Read-only diagnostics should copy only the fields required by the view, not full `RouterStoreData` or `LiveTelemetry`.
- Telegram device lists use compact `DeviceViewEntry` rows and build detail-only indexes only for detail screens.
- Device callbacks carry stable IP identity, not a sorted-vector index; missing devices must fail closed.
- Keep filesystem discovery, Core requests, sorting and expensive rendering outside store/live lock scopes.
- Do not infer a runtime speedup from source-level clone counts. Record same-device CPU, RSS, allocations and lock wait/hold measurements.

## Cleanup policy

Before deleting any file, verify references in Rust/frontend source, build scripts, packaging manifests, CI, docs, tests and downstream compatibility paths. Retain tests, migration fixtures, provenance and compatibility re-exports unless a separate removal proof exists.

## Known qualification constraints

- PR #119 remains Draft and stacked on an architecture parent that still requires reconciliation.
- PR #143 is superseded by #119; do not duplicate its implementation.
- A passing historical CI run qualifies only its exact commit tree, not later rebases or commits.
- Tachyon Core, the live router, service state and deployed packages are out of scope for this architecture-only work.