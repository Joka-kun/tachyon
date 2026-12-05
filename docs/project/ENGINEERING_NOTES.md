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

A detached clone can publish stale JSON/UCI state after a newer transaction. The mirror gate now serializes publishers and seeded replacement commits. A seeded transaction releases the global commit gate before waiting for the mirror gate, then reacquires the commit gate and rechecks the Store revision under the final write guard. It registers the replacement seed before releasing the mirror gate.

State-aware publication captures only `mirror_sync_projection` under a short Store read guard. Serialization, persistent JSON/UCI writes and section-cache generation happen after the Store guard is released, while the mirror gate remains held. This allows ordinary Store writers to proceed during file/cache work without allowing two publishers to reorder their snapshots.

Snapshot/profile import and UCI synchronization use `capture_store_and_json_sections_seed` to capture a Store candidate and its extension-field map under the same mirror gate. A concurrent seeded commit therefore cannot make the candidate combine one Store revision with another mirror revision. Ticket import is a normal checked partial transaction and does not carry a redundant replacement seed.

UCI rollback baselines capture Store and JSON/UCI sections together. The baseline revision is advanced only when it exactly matches the pre-commit revision of the UCI transaction; otherwise rollback remains stale and is rejected rather than erasing an intervening writer.

Replacement seeds are registered only by the transaction that commits them. The canonical mirror flush accepts no detached seed argument, so REST, UBUS and Telegram callers cannot re-register an old seed after a newer commit. A failed transaction leaves the pending mirror seed untouched.

The raw JSON snapshot setter is private. The detached Store-to-JSON helper is test-only; production callers use the state-aware publisher. Continue auditing direct JSON-section mutators and ensure their updates are not lost to a concurrent publication.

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

## JSON/UCI mirror serialization boundary

The JSON/UCI mirror is shared by UCI commands, Store-backed publishers, snapshot imports, UI preference writes and watchdog/DNS settings. These paths must not observe the intermediate state between a JSON edit and its corresponding Store commit.

- Canonical lock order is **global UCI transaction gate → per-AppState mirror gate**. Never acquire the UCI gate after holding the mirror gate.
- Public snapshot/capture and full-publish entry points acquire both gates. Private `*_uci_locked` helpers are only for callers that already own the UCI gate; they acquire the mirror gate but never recursively acquire UCI.
- UCI command handlers, UCI HTTP actions, UI preferences, lite mode, language changes, DNS recommendation apply, desync strategy and watchdog mutations retain the UCI gate across JSON persistence and Store synchronization.
- A cache-only refresh with no pending replacement seed acquires only the mirror gate and uses the narrow section-cache projection. If a pending seed exists, it is a JSON publisher and must acquire UCI then mirror.
- Store read guards are released after creating the owned projection; JSON serialization, persistence and cache generation do not retain the Store lock.
- Regression tests cover publisher/capture waiting behind UCI, pending-seed refresh serialization, the cache-only fast path, the already-UCI-locked publisher path and bounded retry after a concurrent Store revision change.

The UCI gate closes the stale-base window for UCI edits. The publisher separately pins mirror/cache output to the Store revision: it checks the revision after blocking work, retries against the latest projection a bounded number of times, and leaves unstable work unacknowledged so a queued publisher can publish the newer state.

**Store-writer boundary:** production `StoreDataLock::write()` acquires the same per-AppState mirror gate used by publication, and transaction commits acquire that gate explicitly before taking the Store write lock. This prevents a Store mutation from crossing an in-flight snapshot-to-persistence window. The gate only serializes access: direct Store mutations still need their existing explicit save/mirror-publication path, and must not be described as automatically persisted or published. Synchronous `blocking_write()` remains test-only and does not participate in the async gate.