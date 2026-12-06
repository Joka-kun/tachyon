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
- Treat data-lock-across-await or data-lock-across-I/O as a correctness and latency hazard. Distinguish shared-state data locks from operation-serialization mutexes that intentionally span an operation: Core `reload_lock`, subscription `sub_refresh_lock`, AdGuard `update_lock`, `DNSMASQ_INIT_LOCK` and Fuzzer `start_gate` require explicit ordering/idempotency rationale and race tests.
- These source changes reduce copied state or lock hold duration structurally. Do not claim a numeric speedup until same-device before/after measurements include lock wait/hold, p50/p95 latency, CPU, RSS and allocations.

## Cleanup policy

Before deleting any file, verify references in Rust/frontend source, build scripts, packaging manifests, CI, docs, tests and downstream compatibility paths. Retain tests, migration fixtures, provenance and compatibility re-exports unless a separate removal proof exists.

- `copyToClipboard.ts` still has live modal/dashboard imports; do not delete it before both consumers migrate.
- LuCI PO/POT files are generated mirrors from `fe-app-tachyon/distribute-locales.js`; retain the packaging targets unless the build pipeline is changed.

## Known qualification constraints

- Parent PR #119 at HEAD `e3a85107fab63ae4a9b634c5e530ef191bdbb419` passed exact-head run 47448913835, but remains Draft because parent PR #125 is also Draft.
- PR #182 passed exact-head run 47450522505, including ARM64 package qualification; PR #181 passed exact-head run 47450409223.
- PR #186 passed exact-head run 47452570319 across Frontend/Locale, ShellCheck, Full/Light format, Clippy, the 4 MiB allocation guard, Pure-Rust, MIPS32, musl, ARMv6/ARMv7 and ARM64 package qualification.
- PR #183 passed exact-head run 47453039003 across Frontend/Locale, ShellCheck, Full/Light format, Clippy, deep-nesting/parity tests, Pure-Rust, MIPS32, musl, ARMv6/ARMv7 and ARM64 package qualification.
- PR #180 is the canonical mirror-publication candidate; current head `1815b8ca` has ShellCheck passed, Frontend/Locale running and Rust qualification pending in run 47455309151. The no-pending-seed path must use the production mirror helper, not the `#[cfg(test)]` wrapper.
- PR #190's exact-head run 47454064849 passed Frontend/Locale and ShellCheck; Rust target qualification is in progress. PR #178's runs 47453815616/47454133408 passed Frontend/Locale and ShellCheck; Rust tests and target qualification are in progress.
- PRs #160 and #177 were superseded; PR #186 is the canonical code-only streaming snapshot PR. The architecture/roadmap content from PR #150 has been consolidated into this canonical documentation tree through PR #189; PR #150 is closed.
- A passing historical CI run qualifies only its exact commit tree, not later rebases or commits.
- Tachyon Core, the live router, service state and deployed packages are out of scope for this architecture-only work.

## Mirror publication concurrency — current review, 2026-12-05

The current #180 branch is the parent candidate, but its per-`AppState` `mirror_sync_lock` alone does not close every publication race. Do not equate the presence of a mirror gate with complete writer serialization.

- **Revision pinning:** PR #194 adds a revision-pinned publisher. A detached Store snapshot must not publish managed JSON fields after a newer Store revision has committed. Recheck the revision under a Store read guard; recapture/retry if it changed. Hold that guard through JSON-map merge and persistence only, then release it before section-cache generation. PR #194 is still based on closed #215 and must be rebased and requalified.
- **UCI writers:** PR #208 proposes the lock order UCI transaction mutex → per-AppState mirror gate, with a UCI-already-held helper for call sites already inside a UCI transaction. Its branch is based on closed #168 and is too far behind to merge. Port the behavior, not the stale branch, after #194 is reconciled.
- **Required lock order:** UCI transaction mutex → per-AppState mirror gate → Store read/write lock → JSON sections write lock. Cache-only publication takes the mirror gate and a narrow Store projection; it must not acquire the UCI mutex or mutate JSON sections. Audit every production `persist_json_sections` writer and add an interleaving test for every uncovered path.
- **Persistence failure:** the in-memory JSON map may already have changed before disk persistence fails. A seed capture must return the actual current in-memory map and leave the pending seed unacknowledged for retry. Never return an older pre-publication seed as if it represented current state.
- **No second global gate:** do not add `JSON_SYNC_ORDER_LOCK` / `JSON_SYNC_LOCK` to compensate for missed writers. Fix writer coverage and use the single documented order.

### Blocking offload status

PR #219 and its duplicate variants #217/#221/#222/#224 were closed unmerged. The cancellation-safe `OwnedMutexGuard` pattern and `spawn_blocking` publisher are experiments only; neither is in #180. The narrow four-field `section_cache_projection` from closed #197 is also not accepted in the parent. Do not claim these optimizations are implemented.

If blocking offload is reopened, the gate must be owned by the worker (or returned with its result) so cancellation of the awaiting async task cannot release publication ordering while the blocking task is still running. Mark a pending generation published only after successful persistence and before releasing the gate. Keep Store data guards out of serialization and filesystem work.

### DEFLATE build-versus-adopt

The custom bounded decoder is existing functionality extracted into `src/deflate.rs`, not wholly new code. #214/#216 pass exact-head CI, including ARM64 package qualification. `flate2` with its explicit `miniz_oxide` backend is a viable pure-Rust alternative; `bufread::ZlibDecoder` plus `Read::take(limit + 1)` and checking `into_inner()` after EOF can preserve output bounds and trailing-byte rejection. It is not accepted yet: the current lockfile has no compression crate, and no same-device ARMv6/ARMv7 latency, allocation or binary-size comparison has been run. Retain the custom decoder until that evidence exists.

### Qualification and deployment boundary

- PR #180's last fully green exact head is `5e8d1a4d`; current head `a36063fc` is requalifying after a test-only JSON-section path change.
- PR #194 and #208 are candidates, not accepted changes.
- PR #214/#216's earlier green runs predate the Qt size-hint/header-detection corrections; fresh exact-head qualification is pending.
- No PR merge, package promotion, install, service restart, live-router modification or deployment is authorized by this work.


### PR #194 review follow-up — 2026-12-05 08:24 UTC

- Previous exact-head run `47497599858` failed during Rust qualification, including a stack overflow in `trace_rules_json_dispatch_uses_two_mode_analyzer` and mirror/seed tests that were not fully reported before process abort. A test-only writable temp path was added in `e6354b7`; latest head is `aa0cde01ff16fed7f3968b61c325b982b9a016fc`, run `47498623438` is in progress.
- Correction: `rebase_json_sections_from_store` is a pure in-memory merge; it does not call `persist_json_sections`. The earlier review wording that described disk I/O in this helper was incorrect and is superseded.
- Correction: the current revision-pinned publisher no longer holds the Store read guard through JSON persistence. It uses a revision recheck/retry loop. The earlier Store-lock-duration comment applied to a previous revision and is superseded.
- Remaining gates: the retry loop is still unbounded while holding the per-AppState mirror gate; JSON merge/persistence and cache projection still run synchronously on the Tokio worker. If moved to `spawn_blocking`, transfer an owned mirror gate into the worker so cancellation cannot release ordering while publication continues.
- PR #180 exact head `5e8d1a4d806d8676f1536fcb8c745790781c0c21` passed all four required CI jobs, but review found that ordinary Store writes can commit after snapshot capture because they do not all take the mirror gate. The publisher does not recheck the Store revision before releasing the gate. Do not merge #180 until revision recheck or complete writer participation in the gate is implemented and tested.


### REST full replacement and restore invariants — PR #226

- Capture the Store revision before parsing the replacement body or awaiting subscription parsing. The expected revision is an optimistic concurrency token, not a value to refresh after preparation.
- Build/validate the replacement outside the Store write lock; commit only if the captured revision is still current. A stale request must return HTTP 400 and must not overwrite the concurrent Store write or publish stale JSON/UCI mirrors.
- A failed restore validation must leave the canonical Store revision/data, JSON section map and serialized UCI representation unchanged. Snapshot-file creation before validation is not permission to mutate the live mirrors.
- Regression coverage should exercise successful `PUT /api/store`, deterministic stale-write interleaving, and invalid `POST /api/restore` through the route. Compare serialized Store values when the Store type intentionally does not implement `PartialEq`.
- PR #226 is Draft and still needs rebase onto the final #180 head plus exact-head Full/Light, Clippy, tests and package qualification.

### Direct bounded miniz_oxide candidate — PR #229

- The candidate uses `DecompressorOxide` and `decompress_with_limit` with a caller-owned ring output buffer sized from the zlib CINFO window. Keep the ring buffer power-of-two, at least the advertised window, preserve it unchanged between calls, and wrap the output position only at the buffer boundary.
- Retain zlib header validation, Adler-32 verification, strict output limit (including a one-byte overflow sentinel), Qt qCompress size-hint semantics with an independent output cap, truncation rejection and trailing-input rejection. Do not disable checksum validation to accommodate a bad test fixture.
- The `Hello, zlib!` fixture's correct Adler-32 trailer is `0x1b650413`; the former `0x1b650419` value was invalid and correctly rejected by the library.
- Direct `miniz_oxide` is a candidate, not an accepted replacement. Compare p50/p95 decode time, peak allocation/RSS, release binary size and dependency footprint against the custom #214/#216 path on the same ARM target before choosing one.

### Mirror blocking-offload boundary after #180

- The previous #219 offload branch was closed unmerged. The current #180 publisher still performs its derived JSON/cache work synchronously from async call paths.
- A future blocking-pool implementation must transfer an `OwnedMutexGuard` into the blocking closure and return it to the async caller only after publication, so cancellation cannot release the per-AppState mirror gate early and generation marking cannot be overtaken.
- Apply the same ownership rule to pending-seed capture, not only the ordinary full publisher and cache-only path. Keep the gate until `mark_mirror_sections_published` completes. Preserve the corrected seed rebase/deferred-generation semantics already present in the current #180 parent.


## Repository cleanup audit — 2026-12-05

A tracked-tree scan of the current #180 branch found 637 blobs and no obvious transient build/cache artifacts (`target/`, `node_modules/`, `dist/`, `__pycache__/`, `.pyc`, `.tmp`, `.bak`, editor swap files or OS metadata).

Two byte-identical locale pairs are intentional distribution outputs, not safe deletion candidates:
- `fe-app-tachyon/locales/tachyon.pot` is the canonical source copied by `fe-app-tachyon/distribute-locales.js` to `luci-app-tachyon/po/templates/tachyon.pot`.
- `fe-app-tachyon/locales/tachyon.ru.po` is copied to `luci-app-tachyon/po/ru/tachyon.po`.

The 2.19 MB `luci-app-tachyon/htdocs/luci-static/resources/view/tachyon/main.js` is a tracked runtime UI bundle; removing it without changing the packaging/build contract would break the LuCI application. Keep it until the build pipeline proves it is regenerated and included in every package.

No tracked files were deleted. The locale mirror parity guard already exists in `fe-app-tachyon/locales-utils.node-check.js` and is included in the frontend `ci` script; retain this check as a required guard rather than adding a duplicate workflow.


### Exact-head qualification checkpoint — PR #180

- At head `5e8d1a4d806d8676f1536fcb8c745790781c0c21`, all required CI checks passed, including ARMv6/ARMv7 package construction and the qualified ARM64 package job.
- The seed-gate regression fixture must use the same captured JSON section map for the seed base and current mirror when asserting a replacement against the current mirror. An empty base with a non-empty current map exercises a different three-way merge (concurrent addition/deletion) and invalidates the intended gate test.
- This is technical qualification only. Keep the PR Draft pending review; do not merge, promote or deploy without the separate approval step.


## Consolidated mirror and CLI architecture review — 2026-12-05 08:42 UTC

### Mirror publisher

PR #257 is the preferred consolidated publisher candidate: one per-AppState gate transferred as an owned guard into the blocking worker; bounded Store-revision retries; pending-seed retry; and separate ordinary UCI import versus detached rollback-baseline capture.

PR #253 supplies the complementary proposed UCI transaction gate → per-AppState mirror gate lock order. Integrate the lock-order invariant into #257 before promotion; do not retain two competing publisher implementations. Justify the process-global UCI gate or narrow it to AppState ownership. Ensure no path acquires UCI after mirror, both owned guards remain cancellation-safe through blocking publication, and cache-only refreshes without pending seeds retain the narrow mirror-only path.

PR #256 adds a Store-revision guard for memory-only subscription refreshes and should be rebased onto #257. PR #237 supplies the REST full-replacement, stale-conflict and restore-failure regressions and must be rebased onto the final mirror parent.

### CLI snapshot elimination

The active work is deliberately split into narrow stacks:
- #220 → #230 → #236 → #254: method-specific LiveTelemetry, filesystem metadata and AppState routes before the full Store clone.
- #182 → #233: early CLI dispatch with an optional Store snapshot and a required-snapshot fallback.

The acceptance criterion is behavioral, not just fewer clones: preserve exact JSON output, exit codes, defaults and side effects; use lock-held timeout tests to prove independent commands do not wait on Store snapshot creation. Keep Store-dependent methods on the explicit fallback.

### Qt qCompress compatibility

Qt's four-byte big-endian prefix is an initial output-buffer size hint for qUncompress, not a reliable exact output-length assertion for arbitrary compatible streams. Clamp the initial hint to at most 64 KiB and enforce the application's decompressed-output limit independently. Detect the Qt zlib stream at offset four even when the size hint has a nonzero leading byte; prefer a valid raw-zlib header if both interpretations appear valid. The custom #214/#216 and library #229 branches now include regression coverage for these cases.

### Qualification boundary

All of these branches remain Draft. A green check qualifies only its exact commit. No backend or publisher is accepted until exact-head Full/Light tests, Clippy, portability, ARM package qualification and target-device measurements are complete.


## Subprocess timeout and cancellation contract — 2026-12-05

A Tokio timeout cancels the future waiting on a child process; it does not, by itself, guarantee that the operating-system child is terminated. For timeout-bounded `tokio::process::Command` operations, set `kill_on_drop(true)` on the command before `output()`, `status()` or `spawn()`, unless the code explicitly owns the child and kills/reaps it on every cancellation/timeout path.

- The shared `net_stack::run_status_with_timeout` helper already enforces `kill_on_drop(true)`; callers should use it for status-only commands when appropriate.
- The CoreManager bounded stdin/output runner and iptables stdin runner already combine kill-on-drop with explicit kill/wait handling.
- The 2026-12-05 audit scanned all 33 Rust source files under `src/`. Direct timeout-bounded command paths were corrected in API/UBUS authentication and neighbor lookup, nft/UCI/firewall/SQM operations, iptables diagnostics, diagnostic utilities, AI Doctor, WARP registration and WAN watchdog/route operations.
- Preserve existing timeout values, arguments, error responses and allowlists. Do not convert an intentional long-running daemon launch into a timeout-bound child.
- Re-run the exact-head Full/Light tests and ARM package qualification after any change to process lifecycle handling.


## UCI request cancellation and selector-mirror audit — 2026-12-05

PR #257 now detaches mutating UBUS UCI requests/batches and HTTP UCI apply actions from their HTTP callers. The detached task retains the UCI gate through JSON mutation and Store import; deterministic cancellation tests cover both UBUS and HTTP entry points. The same candidate uses the UCI transaction gate before the per-AppState mirror gate, transfers the owned mirror guard into blocking publication, bounds revision retries, and leaves cache-only/no-pending refresh on the narrow path.

The Clash group-proxy selection write was also moved behind the UCI gate and now publishes Store plus JSON/cache under the same transaction boundary; a regression test proves it cannot mutate Store while another UCI transaction owns the gate.

One remaining mirror audit item is intentionally unresolved: `CoreManager::restore_saved_selectors` and `sync_active_selectors_from_runtime` update `RoutingSection::active_selected_tag` while the Core reload lock is held, but do not publish the JSON mirror. Do not acquire UCI from inside those methods: UCI apply may hold UCI while awaiting Core reload, creating a lock cycle. The safe design must move publication to a post-reload-lock boundary (or otherwise make the lock order explicit) and test that the next UCI import does not restore a stale selected node. Keep #257 Draft until this is resolved or explicitly split with an accepted invariant.

### Projection work with exact-head evidence

- #267 narrows profile and transfer-ticket snapshots, uses inert `empty_base()` for routes-only exports, and replaces repeated vector membership scans with ordered HashSet membership. Exact-head run #47503447292 passed all four jobs. This is structural allocation/copy reduction, not a measured speedup.
- #272 uses borrowed `Cow<str>` for unescaped query values and one percent-triplet decode/UTF-8 conversion. Exact-head run #47503621164 passed all four jobs. Compatibility tests cover malformed escapes, lossy UTF-8, whitespace and case-insensitive booleans; no numeric speedup is claimed.
- #229's bounded `miniz_oxide 0.9.1` alternative passed exact-head run #47499970401 (all four jobs). It remains an alternative to #214/#216, not an accepted backend; target-device decode/CPU/RSS benchmarks still decide.
