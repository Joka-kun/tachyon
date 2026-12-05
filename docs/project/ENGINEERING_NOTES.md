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

Current PR #180 head is `5e8d1a4d`; exact-head run 47497358194 passed all jobs, including ARM64 package qualification. Keep #180 as the canonical parent; evaluate child optimizations without duplicating its per-AppState ordering gate.

PR #226 adds route-level regression coverage on the #180 branch. Request preparation captures the Store revision before deserialization and awaited subscription parsing; commit/response is a separate stage. Tests cover a successful full `PUT /api/store` replacement with matching JSON/UCI publication and a concurrent Store write during preparation that must return HTTP 400 without changing either mirror.

The alternate publishers #217 and #222 are closed and unmerged. Do not revive the global ordering-lock design from #217 or treat #222's `spawn_blocking` branch as canonical. If later target measurements justify offloading synchronous cache work, create one focused follow-up that preserves #180's per-AppState operation gate, pending-seed semantics and three-way merge; do not add a second global ordering mutex.

The current #180 branch has no production direct `sync_from_store_to_json_and_cache` callsites left in `src/core_mgr.rs`; remaining direct calls in `src/ubus_bridge.rs` are test-only. Keep this invariant in future call-site audits.

No numeric CPU, RSS or latency improvement is established by moving work to a blocking pool; measure p50/p95, lock wait/hold, CPU, RSS and allocations on the same supported device and dataset.

## JSON/UCI writer serialization — PR #253

The direct JSON/UCI writer audit found a race between a full Store-backed publisher and a UCI operation that has changed the JSON map but has not yet imported the matching Store state. A publisher could capture that intermediate map as its baseline and overwrite the UCI edit with the old Store revision.

PR #253 establishes one lock order: **global UCI transaction gate -> per-AppState mirror gate**. Public seed captures and full publishers acquire both. UCI handlers use private `*_uci_locked` variants to avoid recursive acquisition. Fast UI preferences, lite mode, language, DNS recommendation, desync strategy and watchdog writes retain UCI serialization through JSON persistence and Store synchronization. A cache-only refresh with no pending replacement seed remains mirror-only and uses the narrow projection; a pending-seed refresh is treated as a publisher and takes both gates.

The regression suite verifies that full publication and Store/JSON capture wait behind UCI, pending-seed refresh waits, cache-only refresh does not wait when no seed is pending, and the already-UCI-locked publisher does not reacquire the global gate.

**Scope limit:** this protects JSON/UCI operations against in-flight UCI transactions. It does not serialize every non-UCI Store commit. Revision-pinned publication for those writers remains a separate required invariant (#194/#252). PR #253 is currently a sibling of the #231 offload stack; integrate/rebase it into the selected mirror stack rather than maintaining competing publisher protocols.

## Bounded DEFLATE decoder and backend comparison

PR #214 extracts the custom bounded RFC 1950 zlib / RFC 1951 DEFLATE / Qt `qCompress` decoder into `src/deflate.rs`. It bulk-copies overlapping LZ77 matches, treats Qt's four-byte prefix as a bounded capacity hint (max 64 KiB, not exact output length), recognizes Qt framing at offset four even for nonzero-leading hints, and preserves the independent output cap, zlib window validation, Adler-32 and malformed/truncated-input checks. New exact-head CI is pending; run 47494954777 predates these compatibility fixes.

PR #216 adds fixed-Huffman table reuse with `OnceLock` and carries the same Qt size-hint/header-detection correction. Its previous run 47495667741 predates these changes; fresh exact-head Full/Light and ARM64 qualification is pending. Do not claim a speedup before target benchmarking.

Historical PR #228 was the initial non-wrapping `miniz_oxide` prototype and is closed/superseded by #229. It is not an integration candidate: the non-wrapping output buffer bypassed the zlib CINFO-advertised history window. The active adapter uses a caller-sized wrapping ring buffer instead.

The first prototype reduced the decoder module from 419 to 196 lines and introduced one direct dependency plus two locked packages, but it was not qualified and is superseded. Do not use its measurements or merge it. Backend selection remains blocked on exact-head CI and matched-device release-size, decode-latency, CPU and peak-RSS comparison.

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
- PR #180 is the canonical mirror-publication parent; exact-head run 47497358194 passed Frontend/Locale, ShellCheck, Rust Full/Light, Clippy, tests, Pure-Rust audit and ARM64 package qualification. The parent publisher remains synchronous.
- PR #190's exact-head run 47454064849 passed Frontend/Locale and ShellCheck; Rust target qualification is in progress. PR #178's runs 47453815616/47454133408 passed Frontend/Locale and ShellCheck; Rust tests and target qualification are in progress.
- PRs #160 and #177 were superseded; PR #186 is the canonical code-only streaming snapshot PR. The architecture/roadmap content from PR #150 has been consolidated into this canonical documentation tree through PR #189; PR #150 is closed.
- A passing historical CI run qualifies only its exact commit tree, not later rebases or commits.
- Tachyon Core, the live router, service state and deployed packages are out of scope for this architecture-only work.

## DEFLATE implementation evaluation — PR #229

PR #229 is the active Draft alternative backend on the architecture base, separate from the custom #214/#216 chain. It uses `miniz_oxide 0.9.1`'s bounded low-level `decompress_with_limit` API with a power-of-two wrapping ring buffer sized from zlib CINFO. It detects raw zlib versus Qt framing, treats Qt's four-byte prefix as a bounded capacity hint rather than an exact output-length assertion, enforces the caller's output cap with a one-byte sentinel, validates Adler-32 and rejects trailing input.

The adapter adds two locked packages (`miniz_oxide`, `adler2`) and a per-call ring buffer up to 32 KiB alongside the output Vec. Regression coverage includes exact output limits, trailing bytes, bad Adler-32, 513-byte back-references against 512/1024-byte windows, repeated wraps with a 256-byte window, Qt size-hint variations and a 255-byte Qt payload. Current head `ac9644ba`; exact-head run 47498623008 is in progress. Do not call #229 faster or more memory-efficient until the same target router and payload corpus are used to compare decode p50/p95, CPU, peak RSS, allocations and release binary size. Keep it as an alternative to #216; never merge both backends.

## Ready-made DEFLATE alternative assessment

The miniz_oxide alternative is no longer only a paper assessment: Draft PR #229 implements a bounded streaming adapter and tests output limits, trailing bytes, bad Adler-32, Qt framing and size-hint semantics, advertised-window enforcement and repeated ring-buffer wraps. It uses `miniz_oxide 0.9.1` with default features disabled; the only additional locked packages are `miniz_oxide` and `adler2`.

The high-level `decompress_to_vec_zlib_with_limit` helper alone is insufficient because it does not expose exact input consumption. Qt's official `qUncompress` contract treats the four-byte big-endian expected-size field as an initial output-buffer hint, not an exact output-length assertion; the adapter must clamp this hint and keep the application output cap independent. The low-level streaming API does, and the caller-sized ring buffer preserves the zlib CINFO window. The adapter therefore keeps the important semantics of the existing decoder rather than substituting a one-shot decompressor blindly.

Decision: keep #214/#216 as the custom baseline and #229 as a non-mergeable alternative until #229 passes Full/Light, Clippy, portability and ARM64 package checks. Then compare binary size, p50/p95 decode latency, CPU and peak RSS on the same target router and payload corpus. No performance winner is established yet.

## Mirror publication review — current qualification

PR #180 is the qualified ordering parent, with last fully green exact head `5e8d1a4d`. Current head `a36063fc` is requalifying after a test-only JSON-section path change.

### Consolidated publisher candidate: PR #257

PR #257 is the preferred single mirror candidate. It combines:
- one per-AppState publication gate transferred as an owned guard into the blocking worker, so caller cancellation cannot let a later publisher overtake an in-flight write;
- a narrow four-collection projection for cache-only refreshes;
- blocking-pool JSON/UCI persistence and derived-cache generation;
- bounded Store-revision retries for normal publication and pending-seed capture;
- separate semantics for ordinary UCI import (preserve unapplied external edits) and detached rollback-baseline capture.

Current head `1ecb7b4b`, based on current #180 head `a36063fc`; exact-head workflow 47500075885 is queued. This is still a Draft candidate, not an accepted production path.

### Required complementary lock order: PR #253

PR #253 defines the lock order **global UCI transaction gate → per-AppState mirror gate**. It serializes JSON/UCI partial writers, public seed captures and full publishers, while preserving a mirror-only cache refresh when there is no pending seed. This closes a different race from the Store-revision retry in #257: a UCI edit must not be overwritten by a publisher that captured an intermediate JSON map before the corresponding Store import.

PR #253 is based on an older #180 head and must be rebased/integrated into #257 before promotion. Verify that both owned guards remain cancellation-safe when work moves to the blocking pool, that no path acquires UCI after mirror, and that cache-only refreshes do not take the global UCI gate unnecessarily.

### Subscription and REST regressions

PR #256 adds a Store-revision guard for memory-only subscription refreshes and avoids empty-result Store clones. It is currently based on superseded #231; rebase it onto #257 or incorporate the guard into the consolidated branch.

PR #237 replaces closed #226 with route-level Store replacement and restore regressions: success parity, deterministic stale-revision HTTP 400 with unchanged JSON/UCI mirrors, and validation-failure rollback. Its current base is older #180 head `5e8d1a4d`; rebase it before final qualification.

PR #231/#234/#242/#244/#247/#248/#252 are superseded or closed alternatives. Do not merge competing publisher implementations.

### Selection rule

Keep one publisher implementation. The intended integration is #257 + #253 + the necessary #256 guard + #237 tests, after rebasing all children to the same current #180 parent. Require exact-head race tests, UCI import/rollback parity, cancellation safety, persistence-failure handling, lock wait/hold, executor responsiveness, CPU and peak RSS. If the combined lock/gate model adds more contention than it removes, prefer the simpler qualified #180 path.

## CLI Store snapshot bypasses — PRs #182, #220, #230 and #233

- PR #182 passed exact-head run 47450522505, including ARM64 package qualification. PR #233 is stacked on #182 and moves Store-independent early diagnostics/state handlers before the full Store clone; current head `4323ed4e`, exact-head run 47498486451 is in progress after a Clippy-only unused-variable fix.
- PR #220 introduces method-specific LiveTelemetry read models; current head `8a427812`, exact-head run 47497199540 is in progress. PR #230 is stacked on #220 and moves event/job read and mutation commands ahead of the Store snapshot; current head `c9d16974`, exact-head run 47498258352 is in progress after an earlier proxy-cache unit-test failure.
- Keep the two chains separate until each passes exact-head output-parity, Full/Light, Clippy, portability and package checks. No numeric speedup is claimed without matched-device measurements.
- No numeric performance claim is supported until the same target device and payload corpus are used for baseline and candidate measurements.


## Revision-pinned mirror publication and cancellation

The closed PR #194 demonstrated a second invariant beyond publisher serialization: an unseeded Store writer can commit while a detached snapshot is being published. A mirror worker must capture a Store revision and projection under a short read lock, release the lock before JSON/UCI and cache work, then compare the revision after publication. If it changed, recapture and retry while retaining the same per-AppState mirror gate. The loop belongs inside the `spawn_blocking` closure that owns the `OwnedMutexGuard`; putting the retry only in the async waiter leaves a cancellation window after the worker finishes.

The current PR #231 has cancellation-safe gate ownership and includes the no-pending Store/JSON rebase, but it still needs this revision-pinned retry loop for full publication, section-cache publication and seed capture. `capture_store_and_json_sections_seed` must return a Store snapshot paired with the final stable seed. Port the invariant from #194, not the closed branch implementation.

## Persistence failure in no-pending baseline capture

The no-pending rebase helper updates the in-memory JSON map and calls `persist_json_sections`, but currently discards its boolean result. If persistence fails, the returned seed can look successful while the on-disk mirror remains stale and no pending generation guarantees a retry. The helper should return the persistence outcome and the caller should surface/log the failure or arrange a retryable publication. The blocking worker already provides a place to propagate this result without holding the Store read lock.

## Qt qCompress size-prefix semantics

The four-byte big-endian qCompress prefix is an initial output-size hint, not a strict equality assertion. Qt's implementation grows the output buffer when the hint is too small; the application must still enforce its own hard decompressed-output limit. The current #229 bounded adapter follows that model and caps the allocation hint. Qt also represents an empty qCompress payload as a four-byte zero header; the VPN payload boundary intentionally rejects empty output, so retain an explicit regression test documenting that application-level choice.



## Latest continuation — 2026-12-05 08:32 UTC

## Combined mirror publication invariant

- The current #231 candidate keeps the per-AppState mirror gate owned by the blocking worker for the entire synchronous JSON/UCI and cache operation. The guard is returned with the result, so a successful pending generation is acknowledged before another publisher can acquire the gate.
- Capture Store revision and the required projection under a short read guard; do not hold Store locks across serialization, cache generation or disk persistence.
- After each blocking publish, compare the atomic Store revision. If an unseeded writer committed during the operation, recapture and retry. The retry count is bounded at two retries; an unstable final result is not acknowledged, allowing the writer's queued publisher to catch up without starving later publishers.
- The new deterministic regression pauses the first blocking publish, commits an unseeded Store write while the worker holds only the mirror gate, resumes it, and asserts the final JSON/UCI map reflects the new Store revision.
- Normal UCI import must capture the live JSON/UCI map unchanged because it can contain external edits not yet applied to Store. Only rollback baseline capture uses a detached pure Store-to-JSON rebase; it must not mutate the live map or persist during capture.
- The narrow section-cache projection remains limited to sections, outbound sources, outbound groups and balancers. Keep the broader mirror projection separate.
- PR #242 is now an alternative/reference only. Its synchronous async-worker I/O and unbounded retry loop are not suitable for promotion; keep one canonical publisher after #231 qualifies.
- No tracked file was removed: cleanup PR #243 was closed without merge. Do not delete fixtures, generated frontend assets or tracked compatibility files without a reference/dependency proof.

## Decoder qualification update

- PR #229 now includes a regression for the empty Qt qCompress payload boundary in addition to CINFO-sized ring-buffer wrap, output-limit, trailing-data and Adler-32 tests.
- Keep the decompressor's zlib window bound derived from CINFO, enforce a strict application output cap independently of Qt's size hint, and reject trailing bytes and invalid checksums.
- Backend choice remains measurement-driven. Compare #229 against #214/#216 on the same target with representative VPN payloads, recording CPU, throughput, peak RSS, allocations and binary size.


## Stack correction — 2026-12-05 08:43 UTC

## Mirror candidate consolidation

- #257 is the preferred integrated candidate: cancellation-safe blocking publication plus Store-revision retry and seed-baseline rebasing. It returns the owned mirror guard with the blocking result, and acknowledges the seed generation before releasing that guard.
- #259 is an offload-only alternative. It is not a second publisher to merge alongside #257. Use it only as a fallback if the integrated revision-retry candidate cannot qualify.
- A capture that retries to a newer Store revision may return a Store candidate captured at the older revision. This is safe only because `commit_transaction_boxed_in_history_dir_with_mirror_seed` checks `candidate.base_revision` against the current Store revision and rejects stale candidates before commit. Preserve that guard and test it; do not silently commit a mixed-revision Store/JSON pair.
- The retry seed is rebased onto the actual in-memory JSON map produced by the previous publication attempt before retrying. This prevents a second pass from interpreting its own first publication as a new external edit and preserves extension fields while refreshing Store-managed fields.
- PR #243 was closed without merge. The tracked temporary message file remains; no cleanup deletion has been accepted.
