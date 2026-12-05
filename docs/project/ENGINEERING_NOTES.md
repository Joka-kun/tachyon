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

## Mirror seed commit order and rollback

A `MirrorSectionsSeed` captured during preparation is a payload, not a commit-order token. The transaction boundary must reissue its generation only after validation, while holding the per-AppState mirror gate and global commit gate, immediately before Store publication. This makes generation order follow the serialized successful commit order. It also makes an old UCI rollback baseline safe to reuse: when the rollback transaction commits, the seed receives a fresh generation rather than being rejected as older than the already-published apply seed.

The UCI rollback baseline must capture Store and JSON/UCI sections as one consistent pair under `mirror_sync_lock`; use `capture_store_and_json_sections_seed`, not two separate captures.

Publishers must read a clone through `pending_mirror_sections_seed()`, perform publication, and mark the generation published only after the publication helper returns. Do not remove the pending seed before attempting publication; a panic or early failure must leave it available for retry.

The current candidate has a regression for apply → publish → rollback with the original baseline seed. It still requires a deterministic test for direct partial JSON writers racing a full publisher. Keep the #193/#194 three-way/atomic-publication branches as alternatives until this pending-seed path is proven; do not combine multiple competing publishers.

## Async source parsing and revision pinning

For any partial mutation that awaits external parsing before building its candidate, capture `state.data.revision()` before the first await. It is valid to clone the latest Store after parsing to preserve unrelated fields, but the candidate must retain the pre-await revision in `base_revision`. The transaction engine then rejects the candidate if any writer committed during preparation. Do not stamp it with the post-parse clone revision.

The source-save path follows this rule for `POST /api/sources/save`: capture before Core proxy-link parsing, clone after parsing, assign the captured revision, then use the normal transaction path. A stale result returns a transaction conflict rather than silently including concurrent state.

## Panel-auth scoped compare-and-apply

Authentication changes are a field-scoped mutation, not a Core configuration replacement.

- Capture the complete `PanelAuthFields` set once and use that same snapshot to verify the current password and prepare the requested update.
- Under the Store write lock, compare the current auth fields with the captured set. If they differ, return a conflict; do not overwrite newer credentials.
- If unrelated Store fields changed, preserve them and apply only the auth fields. Do not use a whole-Store revision check for this scoped operation.
- Persist with `save_locked` while the Store write guard is held. If persistence fails, restore only the prior auth fields and preserve unrelated current edits.
- Keep the login verification path on the same immutable auth projection.

## Subscription refresh conflict scope

Subscription refreshes already retain a request snapshot and compare the current source with `subscription_request_unchanged` before applying fetched results. Prefer this source-scoped guard over a whole-Store revision check for memory-only telemetry updates: unrelated routing/settings writes should not invalidate an unchanged subscription refresh.

A source-scoped path must still avoid overwriting newer telemetry. For fields such as upload/download counters, merge fetched values only when the current field still matches the pre-fetch value; otherwise preserve the newer current value. Persistent full-store candidates remain protected by the transaction engine's revision checks. Use deterministic race tests for both same-source edits and unrelated Store writes before choosing the final policy.

## JSON/UCI mirror publication

A detached snapshot without publication ordering permits this bug: an older commit clones revision N, a newer commit publishes N+1, then the old clone publishes N over the mirror.

The current candidate PR #180 uses a per-`AppState` `mirror_sync_lock`:

1. Acquire the mirror lock before selecting a Store snapshot.
2. Capture the latest committed `RouterStoreData` under a short Store read guard, then release that guard.
3. Rebase caller-supplied import/restore section maps against the captured current Store so managed fields are regenerated while frontend-only and unknown fields are preserved.
4. Build the JSON/UCI map, Telegram compatibility representation and derived section caches after releasing the Store guard.
5. Publish the map and cache files while retaining only the mirror lock; release it after the entire publication is complete.

A later publisher waits for the mirror lock and then captures the latest Store revision. This prevents an older publisher from finishing after a newer publication, provided every relevant state-changing path uses the state-aware helper. The Store lock is not held during cache generation or filesystem I/O, so ordinary Store writers can proceed during that work.

The no-pending-seed path must call the production `sync_from_store_to_json_and_cache_with_existing` helper. The shorter `sync_from_store_to_json_and_cache` wrapper is `#[cfg(test)]` only and must never be referenced by production code.

External section maps from restore/import/reset are supplied only after the Store transaction succeeds. A failed transaction must leave the existing JSON/UCI mirror untouched. PR #180 incorporates the current-store merge behavior from closed PR #174; do not merge a second competing implementation.

The current mirror snapshot is still a full `RouterStoreData` clone. This bounds Store lock duration and gives cache builders a consistent owned view, but it does not prove a runtime speedup. A narrower mirror projection is a follow-up only after a transitive field audit and output-parity tests. Closed PR #188 was not merged; no narrow mirror projection is part of the parent baseline.

## Constrained async stack

AI Doctor v4 assembles a comparatively large async analysis future. Heap-pin that future at entry points and test call sites so it does not inflate caller stack frames on targets and CI runs using a 512 KiB thread stack. Do not mask stack regressions by increasing `RUST_MIN_STACK` or ignoring the tool-loop test.

## Read models and performance

- Read-only diagnostics should copy only the fields required by the view, not full `RouterStoreData` or `LiveTelemetry`.
- Telegram device lists use compact `DeviceViewEntry` rows and build detail-only indexes only for detail screens.
- Device callbacks carry stable IP identity, not a sorted-vector index; missing devices must fail closed.
- Keep filesystem discovery, Core requests, sorting and expensive rendering outside store/live lock scopes.
- LAN client responses should capture the union of excluded client IPs into a `HashSet` under the Store read lock, then release the lock before DHCP/ARP/Keenetic discovery; preserve exact string matching and response order.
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

## Config-validation settings projection

`GlobalSettings` has 229 fields. PR #178's source audit identified 79 settings fields read transitively by config validation/compilation. The validation path should use `config_validation_projection()` before moving work to `spawn_blocking`; preserve the full-settings projection only for consumers that demonstrably need it. Keep field-level copy tests and compare validation errors, warnings and compiled output against the full Store in both supported feature configurations.

- `download_lists_via_proxy` and `download_lists_via_proxy_section` are compiler inputs via `resolve_lists_download_outbound_tag`; both must be copied. The parity fixture enables list-download proxying through a concrete proxy section/source so omitting either setting changes the compiled result.
- `server_subscription_host` is intentionally excluded: the only production read in `config_gen.rs` is in `build_router_subscription_payload` (subscription export), not in the config-validation/compiler path. The other unprojected settings references found by the source scan (`dns_local_cache`, `disable_quic`, `hosts_list_urls`, `selective_tproxy`) are test fixtures, not production compiler reads.

## Config-plan reference indexes

The transaction planner builds borrowed ID indexes once per planning call. Reuse the outbound-source map for both reference-existence checks and later source lookup instead of allocating a second ID set. For outbound groups, preserve the current first-match behavior when duplicate IDs exist; for balancers, preserve the current any-enabled-match behavior. These semantics are deliberately different and have regression coverage. The index build is O(n) and reference checks are average O(1); do not claim a numeric speedup without same-device measurements.

## Async lock lifetime and read-path projections

- PR #202 narrows the Clash group resolver snapshot to exactly `sections`, `outbound_sources`, `balancers` and `outbound_groups`. The transitive read set is `resolve_clash_group_for_target` -> `collect_store_section_leaf_tags` -> `collect_section_sources_with_owner` -> `config_gen::build_all_source_outbounds`; the final helper consumes `outbound_sources`.
- Preserve the existing snapshot-before-Core-GET timing in `handle_clash_set_group_proxy`; do not move the snapshot after the network request without a separate consistency analysis. The projection is detached and read-only; the canonical Store remains the source of truth.
- PR #202 also scopes the `handle_clash_get_proxy_latencies` group resolver read guard so it is dropped before Core's delay request.
- PR #204 reads the Live core-running flag and releases that guard before awaiting `CoreManager::has_spawned_child`; it also awaits each JoinSet probe result without holding the LiveTelemetry write lock, then takes a short write guard to publish the result.
- PR #205 materializes owned REST response values while Store/Live state is guarded and releases the guard before writing to the client socket. The existing mirror-sync call remains unchanged and is not included in this lock-lifetime claim.
- PR #210 reads/parses Smart Detect cooldowns before taking the runtime write lock. A dedicated one-time load gate serializes initialization; the shared runtime lock is used only to publish the loaded map and mark initialization complete. Missing/corrupt files retain the previous empty/no-overwrite behavior.
- PR #210 moves Telegram LKG existence/read/parse work to `spawn_blocking` before acquiring Store or Live locks, then reads language and live status in separate short scopes.
- Treat data-lock-across-await or data-lock-across-I/O as a correctness and latency hazard. Distinguish shared-state data locks from operation-serialization mutexes that intentionally span an operation: Core `reload_lock`, subscription `sub_refresh_lock`, AdGuard `update_lock`, `DNSMASQ_INIT_LOCK` and Fuzzer `start_gate` require explicit ordering/idempotency rationale and race tests.
- These source changes reduce copied state or lock hold duration structurally. Do not claim a numeric speedup until same-device before/after measurements include lock wait/hold, p50/p95 latency, CPU, RSS and allocations.

## JSON/cache synchronization projection and blocking-pool boundary

PR #217 adds a detached `json_sync_projection()` for the transitive inputs of Store-to-JSON serialization and section-cache generation: settings, sections, conditions, outbound sources, balancers, outbound groups, servers, profiles, schedules, guest mode, Telegram and applied migration markers. It deliberately excludes device registry and the process-local revision. The parity test compares projected and full-store JSON section exports.

The state-backed path captures the projection under a short Store read guard, releases that guard, then runs synchronous JSON/cache generation and file writes through `spawn_blocking`. An async ordering mutex serializes state-backed publishers; a separate synchronous mutex protects the JSON map and persistence. Before promotion, verify every production writer uses a compatible lock order, no path holds the synchronous JSON mutex while awaiting the async ordering mutex, and UCI/partial writers cannot interleave with a full publication. The current helper uses `.expect("store JSON/cache sync task panicked")` on the blocking-task join result; decide whether this failure should be surfaced/logged without panicking the request task. Exact-head run 47495661479 is in progress on head `2ea84244`.

**Integration invariant:** PR #217 is currently stacked on #205/#119, not on #180. Its global `JSON_SYNC_ORDER_LOCK` does not coordinate with #180's per-`AppState` `mirror_sync_lock` or commit-ordered seed generations. When combining them, an old #217 projection can be captured, a newer #180 transaction can publish, and then the old blocking task can acquire `JSON_SYNC_LOCK` and overwrite the newer managed fields. `JSON_SYNC_LOCK` serializes writes but does not establish Store commit order. Do not retain two independent publisher protocols: reuse the #180 gate/seed path or add revision/generation validation with retry, and add a deterministic paused-publisher/newer-commit race test. This is a correctness gate, not a measured performance issue.

## Bounded DEFLATE decoder and fixed tables

PR #214 extracts the bounded RFC 1950 zlib / RFC 1951 DEFLATE / Qt `qCompress` decoder into `src/deflate.rs`. Preserve the output limit, exact Qt length, zlib header/window validation and Adler-32 check. LZ77 back-references use bulk `Vec::extend_from_within` copies; overlapping distances 1, 2 and 3 and invalid distances have focused tests. PR #216 caches the fixed Huffman tables with `OnceLock` and separates dynamic-table construction. Its previous head failed with E0597 because the fixed-table fallback borrowed a local binding; current head `aac6fa99` uses explicit dynamic/fixed selection and awaits run 47495667741. No dependency or unsafe-code additions; do not claim a speedup without target benchmarks.

## Narrow section-cache and config-plan read models

- PR #197's section-cache projection is limited to `sections`, `outbound_sources`, `outbound_groups` and `balancers`, matching the audited transitive builder inputs. Its current base is 85 commits behind #180; rebase and rerun the parity test against the final mirror parent.
- PR #203 builds borrowed source/group/balancer indexes once per config-plan analysis. Preserve duplicate semantics: first matching group wins; balancer existence accepts any enabled match. Exact-head run 47495027498 is in progress. Structural O(n) index construction and average O(1) lookup are not a measured runtime speedup.

## Mirror follow-up branch freshness

PR #194's base is 106 commits behind current #180; PR #197's base is 85 commits behind; PR #213 and #215 still target #180 head `3501a90f`, one commit behind current `0347ef6e`. PR #194's current CI failed on stale mirror-test APIs, #213's failed Rust formatting, and #215 is currently non-mergeable. Do not repair these by merging overlapping publishers or by trusting GitHub's mergeable flag. Rebase only after #180 has one stable green exact-head run, then review each complete diff and rerun Full/Light checks and package provenance.

## Cleanup policy

Before deleting any file, verify references in Rust/frontend source, build scripts, packaging manifests, CI, docs, tests and downstream compatibility paths. Retain tests, migration fixtures, provenance and compatibility re-exports unless a separate removal proof exists.

- `copyToClipboard.ts` still has live modal/dashboard imports; do not delete it before both consumers migrate.
- LuCI PO/POT files are generated mirrors from `fe-app-tachyon/distribute-locales.js`; retain the packaging targets unless the build pipeline is changed.

## Known qualification constraints

- Parent PR #119 at HEAD `e3a85107fab63ae4a9b634c5e530ef191bdbb419` passed exact-head run 47448913835, but remains Draft because parent PR #125 is also Draft.
- PR #182 passed exact-head run 47450522505, including ARM64 package qualification; PR #181 passed exact-head run 47450409223.
- PR #186 passed exact-head run 47452570319 across Frontend/Locale, ShellCheck, Full/Light format, Clippy, the 4 MiB allocation guard, Pure-Rust, MIPS32, musl, ARMv6/ARMv7 and ARM64 package qualification.
- PR #183 passed exact-head run 47453039003 across Frontend/Locale, ShellCheck, Full/Light format, Clippy, deep-nesting/parity tests, Pure-Rust, MIPS32, musl, ARMv6/ARMv7 and ARM64 package qualification.
- PR #180 is the canonical mirror-publication candidate; current head `0347ef6e` is under exact-head run 47495609516. Frontend/Locale and ShellCheck/Packager passed; Rust Full/Light formatting, Clippy, tests and target qualification are still running. The no-pending-seed path must use the production mirror helper, not the `#[cfg(test)]` wrapper.
- PR #190's exact-head run 47454064849 passed Frontend/Locale and ShellCheck; Rust target qualification is in progress. PR #178's runs 47453815616/47454133408 passed Frontend/Locale and ShellCheck; Rust tests and target qualification are in progress.
- PRs #160 and #177 were superseded; PR #186 is the canonical code-only streaming snapshot PR. The architecture/roadmap content from PR #150 has been consolidated into this canonical documentation tree through PR #189; PR #150 is closed.
- A passing historical CI run qualifies only its exact commit tree, not later rebases or commits.
- Tachyon Core, the live router, service state and deployed packages are out of scope for this architecture-only work.


## Canonical JSON/UCI/cache publication boundary — PRs #217 and #218

- Production code must publish JSON/UCI sections and derived section caches through `sync_from_state_to_json_and_cache` (or its replacement-sections variant). This path acquires the per-process JSON sync ordering mutex, captures a detached projection under a short Store read lock, releases the Store lock, then performs CPU-heavy JSON/cache generation and filesystem work on `spawn_blocking`.
- The operation-order mutex intentionally spans snapshot processing and publication. It is not a shared-state data lock: it prevents a later state-based publication from overtaking an earlier publication and replacing newer derived state with an older snapshot.
- PR #218 routes CLI reload/restart, daemon startup, CoreManager auto-rollback and persisted subscription refresh through that state-based boundary. Its memory-only subscription metadata path releases the Store write guard before publication, preserves the existing generation bump, then snapshots the current Store.
- Keep `sync_from_store_to_json_and_cache(&RouterStoreData)` behind `#[cfg(test)]`. It is a fixture/test helper only; do not restore it as a production API or pass detached caller-owned Store references into the publisher.
- If a new call site mutates Store state, complete the write scope first so the versioned Store write guard can advance the in-memory revision; then invoke the state-based publisher. Never await publication while holding a Store data guard.
- Keep the existing JSON write mutex and ordering mutex responsibilities distinct. The write mutex protects the synchronous JSON/cache mutation section; the async ordering mutex serializes state snapshot acquisition and publication. Do not remove either lock without a lock-order and stale-publication proof.
- PR #217 current head is `2ea842445b7dba247b37719cef7685ad6f119095`; child PR #218 head is `d6b6476aa6b539369ff5b8ad348c25e55b7186fc`. Both remain Draft pending exact-head qualification. PR #218 has ShellCheck/Packager PASS; Frontend/Locale is running and Rust/package qualification is pending.
- These changes reduce stale-publication paths and shared Store lock duration structurally. They do not establish a numeric CPU, RSS or latency improvement. Use matched same-device measurements before making performance claims.
