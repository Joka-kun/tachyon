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

Publishing a detached clone after releasing the store guard permits this ordering bug: an older commit clones revision N, a newer commit publishes N+1, then the old clone publishes N over the mirror.

State-aware publication should read the current committed store and keep its read guard through synchronous JSON/UCI map and section-cache publication. This prevents a newer store write from interleaving between snapshot selection and mirror publication. Avoid cloning the full store solely to sync the mirror.

External section maps from restore/import/reset must be published only after the store transaction succeeds and while the committed store is guarded. A failed transaction must leave the existing JSON/UCI mirror untouched.

Continue auditing direct `set_json_sections_snapshot` and `sync_from_store_to_json_and_cache` callers. Test-only helpers may continue using detached fixtures; production callers should use a current guarded store snapshot.

## Config-validation read model

- Keep `core_config_projection()` as the full-settings detached snapshot: Telegram section views and route tracing consume presentation/runtime settings beyond the Core compiler inputs.
- Use `config_validation_projection()` only for config validation/compilation. It builds from inert projection defaults and copies the transitive settings inputs used by `compile_core_config_with_rt_dir`, its helpers, and `analyze_config_plan_with_compiled` (77 fields in the current audited tree).
- Preserve the existing collections and Telegram routing-section reference required by validation. Do not copy UI/session credentials, GitHub credentials or AI Doctor credentials into this validation snapshot.
- Core API credentials required to generate the Core configuration remain part of the projection.
- When the compiler or planner starts reading another `GlobalSettings` field, update the projection and field-level/parity tests in the same change. A field-count reduction is not proof of a runtime speedup; measure CPU, peak RSS and allocations on the same device.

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