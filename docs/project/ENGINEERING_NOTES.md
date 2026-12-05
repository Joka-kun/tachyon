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

## Constrained async stack

AI Doctor v4 assembles a comparatively large async analysis future. Heap-pin that future at entry points and test call sites so it does not inflate caller stack frames on targets and CI runs using a 512 KiB thread stack. Do not mask stack regressions by increasing `RUST_MIN_STACK` or ignoring the tool-loop test.

## Read models and performance

- Read-only diagnostics should copy only the fields required by the view, not full `RouterStoreData` or `LiveTelemetry`.
- Telegram device lists use compact `DeviceViewEntry` rows and build detail-only indexes only for detail screens.
- Device callbacks carry stable IP identity, not a sorted-vector index; missing devices must fail closed.
- Keep filesystem discovery, Core requests, sorting and expensive rendering outside store/live lock scopes.
- Do not infer a runtime speedup from source-level clone counts. Record same-device CPU, RSS, allocations and lock wait/hold measurements.

## Snapshot metadata must stay streaming

Snapshot listing and retention need only a small metadata header. Large `store_data` and `config_sections` payloads should be consumed as `IgnoredAny`, not materialized into a second object tree.

- Do not use `#[serde(untagged)]` for the direct/wrapped header envelope. In the locked `serde_derive 1.0.229` implementation, untagged deserialization first builds a `Content` tree through `ContentVisitor`, defeating field-level `IgnoredAny` for large payloads.
- Use a custom streaming `MapAccess` visitor to detect wrapped profiles without buffering the enclosing object.
- Parse the wrapped inner header with the normal `SnapshotProfileHeader` struct deserializer. For direct profiles, retain only the small metadata fields and skip payload values.
- Keep the full compatibility parser for legacy and incomplete formats. Direct, wrapped and legacy fixtures must preserve existing list/retention behavior.
- A test-only allocation counter guards direct and wrapped reads of separate 4 MiB `store_data` and `config_sections` payloads; each metadata read must stay below 512 KiB of allocations.
- Treat this allocation bound as a regression guard, not a complete runtime benchmark. Benchmark representative snapshots on the same target hardware.

## JSON redaction and ownership

- Keep sensitive-key matching and redaction semantics identical across borrowed and in-place APIs.
- The in-place redactor should use an explicit work stack for objects and arrays; recursion makes stack usage proportional to untrusted JSON nesting depth.
- If the caller already owns the JSON context, call `redact_json_value_in_place` directly. Do not construct a second complete redacted tree.
- Sensitive values and arrays under sensitive keys are redacted as whole values/elements; do not descend into them.
- Keep parity tests and a deep-nesting regression test. The borrowed `redact_json_value` API remains unchanged for callers that cannot transfer ownership.

## Store lock accessors in tests

Blocking `StoreDataLock` read/write helpers exist only under `#[cfg(test)]` and should be `pub(crate)`, not part of the production API. Production handlers and mutations must use the async lock interface. Do not add a synchronous production escape hatch to simplify tests.

## Component CLI snapshot boundary

Dispatch component CLI commands that do not need persistent `RouterStoreData` before cloning the full store. Keep an explicit classification/test for every command alias that uses this path. Commands that need store data retain the safe snapshot fallback; do not pass an incomplete placeholder store into them.

## Cleanup policy

Before deleting any file, verify references in Rust/frontend source, build scripts, packaging manifests, CI, docs, tests and downstream compatibility paths. Retain tests, migration fixtures, provenance and compatibility re-exports unless a separate removal proof exists.

- `copyToClipboard.ts` still has live modal/dashboard imports; do not delete it before both consumers migrate.
- LuCI PO/POT files are generated mirrors from `fe-app-tachyon/distribute-locales.js`; retain the packaging targets unless the build pipeline is changed.

## Known qualification constraints

- Parent PR #119 at HEAD `e3a85107fab63ae4a9b634c5e530ef191bdbb419` passed exact-head run 47448913835, but remains Draft and unmerged.
- PR #182 passed exact-head run 47450522505, including ARM64 package qualification. PR #186 head `66c45b30` has exact-head CI pending after reopen. PR #170 and #183 remain independent candidates.
- PRs #160 and #177 were superseded; PR #186 is the canonical code-only streaming snapshot PR. The architecture/roadmap content from PR #150 has been consolidated into this canonical documentation tree through PR #189; PR #150 is closed.
- A passing historical CI run qualifies only its exact commit tree, not later rebases or commits.
- Tachyon Core, the live router, service state and deployed packages are out of scope for this architecture-only work.