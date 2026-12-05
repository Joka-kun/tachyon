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

PR #180 now captures `RouterStoreData::mirror_sync_projection()` instead of cloning the full Store. It copies settings, sections, conditions, outbound sources, balancers, outbound groups, servers, profiles, schedules, guest mode, Telegram and applied migration markers; it excludes the LAN device registry and process-local revision. The projection is a source-derived read set, not a runtime speedup claim; preserve output parity in Full and Light builds.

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

## Canonical JSON/cache publication and blocking-pool boundary

PR #180 is the canonical state-backed JSON/UCI and section-cache publisher. It captures the audited `mirror_sync_projection()` under a short Store read guard, then releases the Store guard before serialization, persistence and cache generation. The per-AppState `mirror_sync_lock` remains held across the complete publication operation so a later snapshot cannot overtake an earlier one.

PR #222 moves the synchronous publication work in `sync_app_state_to_json_and_cache` and `sync_app_state_section_cache` to `tokio::task::spawn_blocking`:

- Move the owned projection, pending mirror seed and base-section snapshot into the blocking closure.
- Keep the per-AppState mirror gate held across the await; this is an operation-ordering lock, not a Store data lock.
- Mark a pending seed generation as published only after the blocking task reports successful persistence.
- If the blocking task fails or panics, the helper returns without marking the generation; the pending seed remains available for a later retry.
- Do not hold a Store data guard across the await and do not add another global ordering mutex.

PR #217 is an alternative branch based on #205. It adds a separate global ordering/write-lock design around a similar projection and blocking path. Do not merge it as a second production publisher. Compare its call-site changes against #180/#222 and port only unique, required behavior after exact diff review. The canonical design should have one operation-ordering mechanism and one state-backed publication boundary.

The synchronous JSON-map lock remains necessary for protecting the map update and persistence ordering inside the publisher. It is distinct from the per-AppState operation gate. Keep direct partial writers on the three-way merge path and preserve the regression test for a partial write racing with full publication.

No numeric CPU, RSS or latency improvement is established by moving work to `spawn_blocking`; measure p50/p95, lock wait/hold, CPU, RSS and allocations on the same supported device and dataset.

## Bounded DEFLATE decoder and fixed tables

PR #214 extracts the bounded RFC 1950 zlib / RFC 1951 DEFLATE / Qt `qCompress` decoder into `src/deflate.rs`. Preserve the output limit, exact Qt length, zlib header/window validation and Adler-32 check. LZ77 back-references use bulk `Vec::extend_from_within` copies; overlapping distances 1, 2 and 3 and invalid distances have focused tests. PR #216 caches the fixed Huffman tables with `OnceLock` and separates dynamic-table construction. Current head is `f006331e`; its last exact-head run `47495562579` was cancelled before Rust qualification, so a fresh run is required. No dependency or unsafe-code additions; do not claim a speedup without target benchmarks.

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

## Ready-made DEFLATE alternative assessment

The upstream Tachyon source already owns a bounded RFC 1950/1951 and Qt `qCompress` decoder. PR #214 extracts that implementation into a reviewable module; #216 optimizes fixed Huffman table reuse. A mature alternative was checked before adding any dependency:

- `miniz_oxide 0.9.1` is a pure-Rust DEFLATE/zlib implementation with no unsafe code and an output-limited zlib helper. It uses `adler2` and is a plausible backend candidate.
- The convenience function `decompress_to_vec_zlib_with_limit` returns the decoded bytes/error but not the exact number of input bytes consumed. Strict trailing-input rejection therefore needs the low-level streaming API, which does expose input consumption.
- The upstream decoder also validates Qt's four-byte length prefix, exact declared output length, zlib CINFO/window constraints, Adler-32, and the maximum output size. A replacement must preserve all of these semantics. The miniz_oxide core validates the zlib header and supports a caller-sized wrapping window, but a direct one-shot substitution is not equivalent.
- The dependency and adapter cost, target binary size, and performance impact have not been measured on the supported router hardware.

Decision: retain the extracted upstream decoder for now. Reopen the replacement only if an isolated proof-of-concept passes the existing malformed/truncated/trailing-input/window/Qt fixtures and matched-device benchmarks show a clear improvement in throughput, CPU or binary size. References: [miniz_oxide crate](https://docs.rs/miniz_oxide/0.9.1/miniz_oxide/), [bounded zlib helper](https://docs.rs/miniz_oxide/0.9.1/miniz_oxide/inflate/fn.decompress_to_vec_zlib_with_limit.html), [low-level decompressor](https://docs.rs/miniz_oxide/0.9.1/miniz_oxide/inflate/core/fn.decompress.html).


### UCI rollback baseline regression found in PR #234

The no-pending rebase candidate used the current JSON mirror as both the three-way merge base and current value, then preferred Store-derived fields. That overwrote unapplied UCI edits which had not yet been committed into Store. Exact-head tests exposed selected-tag and time-format regressions. PR #234 was closed; do not reuse this approach for rollback capture. A true three-way rebase requires a distinct last-published base/generation. Otherwise rollback capture must preserve the exact current JSON mirror.

### Current mirror offload candidate — PR #231

The latest candidate adds an owned mirror-gate transfer into `spawn_blocking` and a bounded Store-revision-pinned retry loop. Preserve both. The remaining unresolved case is persistence failure on a no-pending publication: the in-memory map/cache can be updated while disk persistence fails, with no pending generation or retry marker. Also retain a retry signal when the bounded revision retry limit is exhausted. Do not claim disk convergence until failure is propagated or guaranteed to be retried.

### REST regression stack budget — PR #237

The canonical API test branch runs success, stale-conflict and failed-restore route tests on a dedicated 2 MiB stack rather than an 8 MiB workaround. This keeps the test budget closer to the normal runtime thread stack while avoiding the 512 KiB test-harness thread. Exact-head Rust and package qualification remains pending; rebase after #180's current head stabilizes.

### qCompress boundary tests — PR #229

The four-byte Qt qCompress prefix is an initial output-size hint; the application output limit remains authoritative. Tests cover size hints that differ from actual output and explicitly reject the four-byte empty Qt frame at the VPN-payload boundary. Preserve the zlib Adler-32 verification and strict trailing-input rejection.


### Important correction for current PR #231

Although PR #234 was closed, its rollback-only no-pending rebase implementation remains in the current #231 branch. `capture_store_and_rebased_json_sections_seed` still uses the current JSON mirror as both merge base and current input, then chooses Store-derived values for Store-managed fields. That loses unapplied UCI edits before they are imported. The #234 CI failures for selected-tag rename and 12-hour format are concrete evidence. Keep the revision-pinned publication retry, but remove this rollback rebase unless a distinct last-published base/generation is introduced and tested.


### 08:38 UTC exact-head dependency update

- #230 has now passed all checks including ARM64 package qualification. Keep its child #236 stacked on the exact #230 head.
- #231 and #237 were created against earlier #180 head `5e8d1a4d`; #231 has since rebased onto #180's current head `a36063fc`, while #237 still needs the same rebase. Do not compare their check results against the older base as final qualification.
- #180's previous head passed the full matrix; the new test-only path change at `a36063fc` is still being qualified.


### Mirror-offload successor — PR #259

PR #259 supersedes #231 and is based on the current #180 head. It keeps the owned gate and revision-pinned retry for the main publisher. Three paths still need proof/fixes:

1. Pending-seed capture must also pin Store revision and seed generation; the current capture helper can clone Store before reading a newer pending seed, then acknowledge that seed against the older snapshot.
2. Rollback-only no-pending rebase must be tested through an actual failed import/rollback. The current capture-only test does not prove that unapplied UCI edits survive restoration; #234's selected-tag and 12-hour regressions are still relevant.
3. No-seed persistence failure and retry-limit exhaustion need a retry-pending state or propagated error, otherwise disk and in-memory mirrors can diverge indefinitely.

Do not mark #259 qualified until all three are addressed and exact-head tests/packages pass.
