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

## CLI route/state LiveTelemetry projection — PR #220 candidate

The route/state CLI path previously cloned all of `LiveTelemetry` after the Store snapshot. That copied throughput history, LAN devices, recent logs, honeypot state, incidents and unrelated health collections for commands that read only a few fields.

The candidate `CliRouteLiveSnapshot` captures the scalar Core/LKG fields used by the handler and selects one read model by command:

- `event_query` / `event_tail`: copy only the requested tail (default 50, bounded to 1–200), preserving original event indices and newest-first order.
- `event_stats`: capture count, byte estimate and oldest/newest timestamps; do not copy event records.
- `emergency_status`: capture only the recovery/watchdog event count.
- `job_list`: copy display fields and the last message, not each job's full logs/result.
- `job_query`: clone only the matching job and its logs/result.
- `server_stats` / `server_query` / `server_best`: copy the node-latency map only for these commands.
- `stability_status` / `stability_report`: precompute event counters and latency aggregates; the full report copies only the ten newest warning/error events and job counts, not the event/job rings.

The Live read guard is released immediately after capture. Keep event IDs/order, default values, duplicate-job lookup behavior, response JSON shape and stability aggregation semantics unchanged. The regression test `cli_route_live_snapshot_captures_only_the_selected_read_model` protects the selected read sets and aggregate parity.

This is a structural copy/allocation reduction, not a measured speedup. Benchmark command latency, allocations, CPU/RSS and lock wait/hold on the same router and representative telemetry volume before making quantitative claims. The candidate remains separate from the inspected parent until exact-head Full/Light qualification passes.

### Remaining CLI Store snapshot

The current dispatcher still performs `state.data.read().await.clone()` before component, early and route/state dispatch. PR #220 removes only the later full `LiveTelemetry` clone. The next audit should identify the exact methods that do not read `RouterStoreData` (for example event/job operations) and dispatch those before the Store clone. Do not pass a partial/default `RouterStoreData` to handlers that depend on real configuration; classify command aliases explicitly and preserve the existing response/error contracts. Treat this as a separate follow-up after #220 qualification, because the handler currently shares a large match over both Store-dependent and Store-independent methods.

PR #182 already provides a working implementation pattern for component commands: `cli_component_requires_store(method)` and `Option<&RouterStoreData>`, with exact-head qualification run 47450522505 passing. Reuse that pattern rather than adding a second snapshot abstraction.

Initial route/state candidates found by direct match-arm inspection that do not use the detached Store parameter: `event_query`/`event_tail`, `event_stats`, `event_record`, `event_clear`, `job_list`, `job_query`, `job_cancel`/`job_request_cancel`/`job_gc`, `known_good`/`known_good_list`, `known_good_restore`, `known_good_clear`, `resolve_domain`, `hosts_list_update`, `snapshot_save`/`snapshot_restore`/`snapshot_delete`/`snapshot_diff`/`snapshot_export`/`snapshot_import`, `reset_settings`, and `wan_failover_status`/`wan_failover_check`. These methods may still read or mutate `AppState` directly; the finding is only that they do not need the prebuilt detached Store clone.

Keep `trace_rules`/`route_explain`, `hosts_list_status`, `toggle_client_bypass`, watchdog/Telegram commands, `known_good_promote`, escalation/emergency status, server statistics/probes and stability reports on the Store-dependent path. `probe_outbound_url` is mixed: its direct Core probe path does not need Store data, while the URL-batch path does. Split it only with separate parity tests.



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

## Canonical JSON/cache publication boundary

PR #180 remains the single canonical state-backed JSON/UCI and section-cache publisher. It captures the audited `mirror_sync_projection()` under a short Store read guard, then releases that guard before serialization, persistence and cache generation. The per-AppState `mirror_sync_lock` remains held across the complete publication operation so a later snapshot cannot overtake an earlier one.

Current PR #180 head is `0c67eeca`; exact-head run 47497056429 has Frontend/Locale and ShellCheck/Packager in progress, with Rust Full/Light and target qualification pending. Keep it Draft until all checks pass.

PR #226 adds route-level regression coverage on the #180 branch. Request preparation captures the Store revision before deserialization and awaited subscription parsing; commit/response is a separate stage. Tests cover a successful full `PUT /api/store` replacement with matching JSON/UCI publication and a concurrent Store write during preparation that must return HTTP 400 without changing either mirror.

The alternate publishers #217 and #222 are closed and unmerged. Do not revive the global ordering-lock design from #217 or treat #222's `spawn_blocking` branch as canonical. If later target measurements justify offloading synchronous cache work, create one focused follow-up that preserves #180's per-AppState operation gate, pending-seed semantics and three-way merge; do not add a second global ordering mutex.

The current #180 branch has no production direct `sync_from_store_to_json_and_cache` callsites left in `src/core_mgr.rs`; remaining direct calls in `src/ubus_bridge.rs` are test-only. Keep this invariant in future call-site audits.

No numeric CPU, RSS or latency improvement is established by moving work to a blocking pool; measure p50/p95, lock wait/hold, CPU, RSS and allocations on the same supported device and dataset.

## Bounded DEFLATE decoder and backend comparison

PR #214 extracts the custom bounded RFC 1950 zlib / RFC 1951 DEFLATE / Qt `qCompress` decoder into `src/deflate.rs`. It bulk-copies overlapping LZ77 matches and preserves the output cap, exact Qt length, zlib header/window validation, Adler-32 and malformed/truncated-input checks. Exact-head run 47494954777 passed all four jobs, including ARM64 package qualification.

PR #216 adds fixed-Huffman table reuse with `OnceLock`. Its exact-head run 47495667741 passed Frontend/Locale and Rust Full/Light; ARM64 package qualification is still in progress. Do not claim a speedup before target benchmarking.

Draft PR #228 is an alternative backend experiment stacked on #214. It replaces the hand-written bit reader, Huffman tables and match copier with `miniz_oxide 0.9.1`, default features disabled. The low-level `decompress_with_limit` API is used rather than the convenience Vec helper because exact input consumption is needed to reject trailing bytes. A power-of-two ring buffer sized from zlib CINFO preserves the advertised LZ77 window; the adapter retains Qt framing, exact declared length, Adler-32 validation and the application output limit. The decompressor state is heap-allocated to avoid inflating task stack usage.

The module falls from 419 to 196 lines; the dependency graph grows by one direct dependency and two locked packages. Exact-head run 47497097068 has ShellCheck passed and Frontend/Locale in progress; Rust Full/Light and ARM64 are pending. Do not merge #228 together with #216. Compare release package/binary size, decode p50/p95, CPU and peak RSS on the same router and corpus before choosing the custom or library backend.

## Narrow section-cache and config-plan read models

- PR #197's four-field section-cache projection candidate is closed and is not integrated into #180. Do not assume cache-only refreshes use that narrow projection.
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
- PR #180 is the canonical mirror-publication candidate; current head `5e8d1a4d` is under exact-head run 47497358194. ShellCheck passed; Frontend/Locale and Rust/target qualification are still running. The publisher remains synchronous.
- PR #190's exact-head run 47454064849 passed Frontend/Locale and ShellCheck; Rust target qualification is in progress. PR #178's runs 47453815616/47454133408 passed Frontend/Locale and ShellCheck; Rust tests and target qualification are in progress.
- PRs #160 and #177 were superseded; PR #186 is the canonical code-only streaming snapshot PR. The architecture/roadmap content from PR #150 has been consolidated into this canonical documentation tree through PR #189; PR #150 is closed.
- A passing historical CI run qualifies only its exact commit tree, not later rebases or commits.
- Tachyon Core, the live router, service state and deployed packages are out of scope for this architecture-only work.

## DEFLATE implementation evaluation — PR #228

PR #228 is a Draft alternative backend stacked on #214. It uses `miniz_oxide 0.9.1`'s low-level bounded streaming API rather than the convenience Vec helper, because exact input consumption is needed to reject trailing bytes. The adapter uses a power-of-two ring buffer sized from zlib CINFO, retains Qt framing and exact declared length, checks Adler-32 through zlib-header parsing, and enforces the application output limit.

The implementation reduces the decoder module from 419 to 196 lines but adds one direct dependency and two lock packages (`miniz_oxide`, `adler2`). The ring buffer is additional memory (up to 32 KiB) alongside the output Vec. Exact-head run 47497097068 has Frontend/Locale and ShellCheck passed while Rust Full/Light remains in progress. Do not call it faster or more memory-efficient until the same target router and payload corpus are used to compare decode p50/p95, CPU, peak RSS, allocations and release binary size. Keep it as an alternative to #216, never merge both backends.

## Ready-made DEFLATE alternative assessment

The miniz_oxide alternative is no longer only a paper assessment: Draft PR #228 implements a bounded streaming adapter and adds tests for exact output limits, trailing bytes, bad Adler-32, Qt qCompress framing and a back-reference larger than the advertised window. It uses `miniz_oxide 0.9.1` with default features disabled; the only additional locked packages are `miniz_oxide` and `adler2`.

The high-level `decompress_to_vec_zlib_with_limit` helper alone is insufficient because it does not expose exact input consumption. The low-level streaming API does, and the caller-sized ring buffer preserves the zlib CINFO window. The adapter therefore keeps the important semantics of the existing decoder rather than substituting a one-shot decompressor blindly.

Decision: keep #214/#216 as the custom baseline and #228 as a non-mergeable alternative until #228 passes Full/Light, Clippy, portability and ARM64 package checks. Then compare binary size, p50/p95 decode latency, CPU and peak RSS on the same target router and payload corpus. No performance winner is established yet.

## Mirror publication review — current qualification

- PR #180 remains the canonical parent candidate, but its current source still does not offload mirror/cache work to a blocking pool. Do not describe the async-worker performance objective as completed.
- PR #194 provides a revision-pinned publication alternative. It prevents publishing a stale Store revision by holding the Store read guard through JSON merge/persistence, but that moves filesystem latency into the Store-writer critical path. Measure p50/p95/p99 publish duration and Store-writer wait on the target router before accepting this trade-off.
- PR #194's no-pending baseline path calls `rebase_json_sections_from_store` synchronously from an async capture function; move that merge/persistence to a blocking worker while preserving the mirror gate, or explicitly defer it.
- PR #194's revision retry loop is unbounded while holding the per-AppState mirror gate. Add a bounded progress policy or a stable fallback path so continuous Store writes cannot starve later publishers.
- PRs #215, #219 and #222 are closed unmerged; do not treat their old heads as active candidates. The cancellation-safe offload implementation is WIP only and must be integrated with the selected revision-safe publisher before it can be qualified.
- No numeric performance claim is supported until the same target device and payload corpus are used for baseline and candidate measurements.


## Current architecture status override — 2026-12-05 08:06 UTC

This section supersedes earlier dated mirror-offload notes where they conflict with the current exact source tree.

- Current #180 HEAD is 5e8d1a4d806d8676f1536fcb8c745790781c0c21. It still has a per-AppState tokio::sync::Mutex<()> and synchronous JSON/UCI/cache publication. The offload candidates #217/#218/#219/#221/#222/#224 are closed and their code is not present in current #180.
- The former #215 commit 97475e6e6cabdf94eb127ff7efacf41b0996508e contained a no-pending Store-to-JSON rebase helper. That behavior is absent from current #180: the no-pending capture path returns the current JSON map without rebuilding Store-managed fields. Restore and test this correctness behavior before adding performance changes.
- The intended offload design remains: capture a detached Store projection under a short Store read lock; move an owned per-AppState mirror gate into the spawn_blocking closure so cancellation cannot release the gate while the worker is still publishing; mark a seed generation only after successful publication. Do not add a second global ordering mutex. This is a target design, not current implementation.
- PR #194's revision-pinned alternative holds the Store read guard while persist_json_sections writes JSON/UCI files. That can block Store writers on filesystem latency. Prefer a design that keeps Store locks short and protects publication ordering separately.
- Partial JSON writers still need a complete call-site and lock-order audit. Preserve the JSON-map write lock and three-way merge semantics; do not assume every partial writer takes the per-AppState mirror gate. Check UCI serialization and rollback paths before claiming all writers are ordered.
- No numeric runtime benefit is established by spawn_blocking; it changes executor responsiveness, not total work. Measure CPU, RSS, allocations, lock wait/hold and p50/p95 on the same target device.

## DEFLATE replacement proof-of-concept — PR #228

PR #228 replaces the custom DEFLATE implementation from #214 with miniz_oxide 0.9.1 behind a small application-specific adapter. The current branch is draft and its exact-head CI is still in progress; no target-hardware benchmark or replacement decision is complete.

The adapter uses the low-level decompress_with_limit API rather than the convenience one-shot helper so it can observe consumed input and reject trailing bytes. It derives a power-of-two wrapping window from zlib CINFO, uses the same buffer across calls, caps output, validates exact Qt length where present, and relies on zlib-header parsing for Adler-32 validation. The upstream API documents that a wrapping output buffer must be power-of-two and at least as large as the decompression window, and that input/output progress must be tracked across calls: [miniz_oxide core documentation](https://docs.rs/miniz_oxide/0.9.1/miniz_oxide/inflate/core/index.html), [low-level decompressor](https://docs.rs/miniz_oxide/0.9.1/miniz_oxide/inflate/core/fn.decompress.html).

Keep #214/#216 as the custom-decoder alternative until #228 passes malformed, truncated, trailing-input, bad-checksum, CINFO/window, Qt framing and output-limit tests and a matched-device benchmark compares throughput, CPU, RSS and package size. The current #228 manifest adds one direct dependency (miniz_oxide); adler2 is transitive. Do not merge both decoder implementations into the production path.
