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

A detached clone can publish stale JSON/UCI state after a newer transaction. The per-AppState mirror gate serializes publishers and seeded replacement commits. A seeded transaction releases the global commit gate before waiting for the mirror gate, then reacquires the commit gate and rechecks the Store revision under the final write guard. It registers the replacement seed before releasing the mirror gate.

The JSON section map and UCI config file are process-global resources. Their canonical lock order is **global UCI transaction gate → per-AppState mirror gate → Store lock**. Never acquire the UCI gate after holding the mirror gate.

- Public snapshot/capture and full-publish entry points acquire UCI, then mirror. Private `*_uci_locked` helpers are only for callers that already own the UCI gate; they acquire mirror but never recursively acquire UCI.
- Mutating UBUS UCI calls/batches and HTTP UCI apply/rollback/revert actions run in detached completion tasks. Cancelling the HTTP caller cannot drop the UCI gate between a JSON edit and its Store import. Regression tests abort the caller while Store import is blocked, then verify the transaction completes before the gate is released. A caller may lose the response while the transaction still completes; clients should refresh state before retrying non-idempotent operations such as anonymous section creation.
- UCI command handlers, UI preferences, lite mode, language changes, DNS recommendation apply, desync strategy and watchdog mutations retain the UCI gate across JSON persistence and Store synchronization.
- A cache-only refresh with no pending replacement seed acquires only mirror and uses the narrow section-cache projection. If a pending seed exists, it is a JSON publisher and must acquire UCI then mirror.
- State-aware publication captures only `mirror_sync_projection` under a short Store read guard. Store read guards are released before serialization, persistent JSON/UCI writes and section-cache generation.
- Blocking-pool publication retains the mirror gate until the worker finishes. The revision-pinned publisher checks the Store revision after blocking work, retries against the latest projection a bounded number of times, and leaves unstable work unacknowledged so a queued publisher can publish the newer state.

Snapshot/profile import and UCI synchronization capture a Store candidate and its extension-field map under the same UCI + mirror gate. A concurrent seeded commit therefore cannot make the candidate combine one Store revision with another mirror revision. Ticket import is a normal checked partial transaction and does not carry a redundant replacement seed.

UCI rollback baselines capture Store and JSON/UCI sections together. The baseline revision is advanced only when it exactly matches the pre-commit revision of the UCI transaction; otherwise rollback remains stale and is rejected rather than erasing an intervening writer.

Replacement seeds are registered only by the transaction that commits them. The canonical mirror flush accepts no detached seed argument, so REST, UBUS and Telegram callers cannot re-register an old seed after a newer commit. A failed transaction leaves the pending mirror seed untouched.

The raw JSON snapshot setter is private. The detached Store-to-JSON helper is test-only; production callers use the state-aware publisher. Under `cfg(test)`, `json_sections_path()` uses a process-local temporary file rather than the router's configured data directory.

**Boundary:** this covers UCI edits and normal Store writers that use the state-aware publication path. Direct Store mutations that bypass the transaction/publication path remain an audit target and must be routed through that boundary; do not claim that arbitrary direct writes are automatically mirrored.

## Constrained async stack

AI Doctor v4 assembles a comparatively large async analysis future. Heap-pin that future at entry points and test call sites so it does not inflate caller stack frames on targets and CI runs using a 512 KiB thread stack. Do not mask stack regressions by increasing `RUST_MIN_STACK` or ignoring the tool-loop test.

## Read models and performance

- Read-only diagnostics should copy only the fields required by the view, not full `RouterStoreData` or `LiveTelemetry`.
- CLI snapshot metadata and LiveTelemetry reads should use method-specific projections; avoid full Store clones for version/settings/status-only methods.
- Telegram device lists use compact `DeviceViewEntry` rows and build detail-only indexes only for detail screens.
- Device callbacks carry stable IP identity, not a sorted-vector index; missing devices must fail closed.
- Keep filesystem discovery, Core requests, sorting and expensive rendering outside store/live lock scopes.
- Do not infer a runtime speedup from source-level clone counts. Record same-device CPU, RSS, allocations and lock wait/hold measurements.

## Cleanup policy

Before deleting any file, verify references in Rust/frontend source, build scripts, packaging manifests, CI, docs, tests and downstream compatibility paths. Retain tests, migration fixtures, provenance and compatibility re-exports unless a separate removal proof exists.

## Qualification constraints

- Keep changes in separate reviewable branches and verify exact parent/head SHAs before stacking.
- A passing historical CI run qualifies only its exact commit tree, not later rebases or commits.
- Do not merge competing DEFLATE implementations together; choose one only after target-device latency, throughput, memory and package measurements.
- Tachyon Core, the live router, service state and deployed packages are out of scope for this architecture-only work.


## Network-stack read projections

OpenWrt/Entware watchdog and quick-fix paths should not clone the full `RouterStoreData` when they only compile firewall, DNS and network-stack inputs. `network_stack_projection()` copies settings, sections, conditions, outbound sources, servers, profiles and guest-mode state; it deliberately excludes balancers, outbound groups, schedules, Telegram, device metadata and migration history.

- Use this projection only for the network-stack compilers and consumers whose field reads are covered by the parity tests.
- Keep full Store snapshots for code paths that inspect any excluded collection.
- Regression checks compare compiled nftables, TUN guard and dnsmasq outputs between the full Store and the projection, and verify excluded UI/runtime state is not copied.
- Treat this as a reduction in copied state, not a measured latency claim; benchmark on the target router before quantifying performance.
