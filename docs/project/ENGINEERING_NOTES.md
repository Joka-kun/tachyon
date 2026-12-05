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

The mirror/cache path uses an owned `RouterStoreData::mirror_sync_projection()`, not a full Store clone. The projection deliberately omits the LAN device registry and other state that neither JSON/UCI serialization nor section-cache generation reads. Capture the source `base_revision` separately because process-local revision metadata is intentionally reset in projections.

The canonical full-sync order is:

1. Acquire the per-AppState `mirror_sync_lock` to serialize full mirror/cache publications.
2. Capture the compact mirror projection and source `base_revision` under a short Store read guard; release that guard.
3. Reacquire the Store read guard immediately before JSON publication. If its `base_revision` differs, refresh the projection from that guard and retry.
4. Publish the managed JSON/UCI map while the matching Store revision is pinned. For ordinary syncs, read the current map and replace it under one global write-lock scope; do not split the read and replacement.
5. Release the Store and global map locks before per-section cache generation and per-section filesystem I/O. Keep the mirror mutex until cache publication completes.

This prevents an older detached Store projection from overwriting newer managed values and prevents ordinary map updates from being lost between a detached read and replacement. Explicit `MirrorSectionsSeed` values are generation-ordered replacements; their producers and every partial map writer must be audited to ensure that concurrent updates are either represented by a newer seed or intentionally superseded.

External restore/import/reset maps must be registered only after their Store transaction succeeds. A failed transaction must leave the existing JSON/UCI mirror untouched. The per-AppState mirror mutex orders full publications; the global JSON-section write lock protects map read/merge/replace.

Test-only detached sync helpers may remain behind `#[cfg(test)]`. Production callers should use `sync_app_state_to_json_and_cache` or the cache-only variant. Do not hold the Store read guard through section-cache generation or per-section file I/O.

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