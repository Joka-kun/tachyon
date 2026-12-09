# Tachyon Fork — Engineering Notes

Last updated: 2026-12-09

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

## UBUS UI module boundary — 2026-12-07

- `ubus_bridge.rs` owns RPC dispatch and UCI transaction flow; login/shell HTML, translation caching and static-asset resolution live in `ubus_bridge/ui.rs`.
- The parent module re-exports the existing public functions, so API call sites remain unchanged. Keep this compatibility surface stable while extracting further modules.
- The UI module must remain independent of Store mutation and UBUS transaction state; move only presentation, translation and static-file concerns into it.

## Read models and performance

### Periodic updater snapshots and failure backoff — 2026-12-07

- `maybe_run_auto_update_tick` must not clone the full `RouterStoreData` for update-notice eligibility. Compute both component-specific decisions under one short read guard, snapshot only the fields needed for Telegram delivery, then release the guard.
- `UpdateAvailableNoticeConfig` contains only Telegram enable/notify flags, bot token, admin IDs, language and quiet-hours settings. Do not copy `managed_routers` or unrelated Store collections for a notice.
- Keep update-cache file reads, outbox writes and bot wakeup outside the Store lock.
- Automatic update checks use per-component `PortableAtomicU64` retry-until timestamps. A failed check suppresses only that component's periodic retry for five minutes; a successful automatic check clears its backoff. Manual checks bypass this backoff. The state is process-local and resets on restart.
- Treat these as structural allocation/network-retry reductions, not measured speedups. Record same-device CPU, RSS, allocations, lock hold time and retry counts before making percentage claims.


- Read-only diagnostics should copy only the fields required by the view, not full `RouterStoreData` or `LiveTelemetry`.
- CLI snapshot metadata and LiveTelemetry reads should use method-specific projections; avoid full Store clones for version/settings/status-only methods.
- Telegram device lists use compact `DeviceViewEntry` rows and build detail-only indexes only for detail screens.
- Device callbacks carry stable IP identity, not a sorted-vector index; missing devices must fail closed.
- Keep filesystem discovery, Core requests, sorting and expensive rendering outside store/live lock scopes.
- Do not infer a runtime speedup from source-level clone counts. Record same-device CPU, RSS, allocations and lock wait/hold measurements.
- FPTN prefix detection uses ASCII-insensitive prefix comparison instead of allocating a lowercased copy of the complete token. Host/port duplicate detection borrows host strings from the decoded JSON for the set lifetime; preserve deduplication semantics by host plus port. Structural allocation reduction only; no runtime percentage measured.
- Configuration compilation should reuse one `DhcpSplitDnsContext` snapshot across server-isolation and local DNS generation. Keep the read lazy and consume the cached value when the second stage needs it; avoid repeated `/etc/config/dhcp` reads within one compile.
- Amnezia Xray normalization preserves Xray-first, sing-box fallback order; the fallback borrows the already-owned outbound slice rather than cloning the full JSON array.
- Amnezia source import iterates source strings by reference and keeps direct JSON/INI blocks as `Cow::Borrowed`; only compacted multiline `vpn://` payloads require owned strings. Detect ASCII section markers without materializing a lowercased copy.
- AmneziaWG/Phobos parser helpers live in `config_gen/amnezia.rs`; keep `B64_STD`/`B64_URL` and `split_host_port` dependencies explicit, expose only parent-required helpers, and retain exactly one definition of each parser.

## Configuration parser module boundaries — 2026-12-07

- Keep `config_gen.rs` as the orchestration and compatibility surface; protocol-specific parsing and subscription payload formats live in focused child modules.
- Re-export only functions required by existing parent callers. Keep helper functions `pub(super)` when they are used only by the parent module; do not broaden crate/public visibility without a consumer.
- AmneziaWG/Phobos parser helpers belong in `config_gen/amnezia.rs` alongside the existing VPN/Xray parser. During extraction, retain exactly one implementation of each function and preserve the old parser entry points.
- JSON and Clash YAML subscription payload parsing belongs in `config_gen/subscription.rs`; preserve the existing parent API and recursion-depth guard.

## Host RAM capacity detection — 2026-12-09

- `sys_info::read_total_ram_kb()` is the single source for physical `MemTotal`. It reuses `parse_proc_meminfo_bytes` rather than maintaining a second parser.
- Cache only a positive result in a Linux `OnceLock`; failed, missing or malformed reads are not cached, so a later call can retry.
- `CoreManager::read_total_ram_kb`, `CoreManager::use_low_ram_lists` and `config_gen/network_lists::is_low_ram_device` delegate to the shared helper. Preserve the strict `< 256 MiB` threshold; unknown memory must not activate the low-RAM list profile.
- This removes repeated `/proc/meminfo` reads from repeated rule-reference checks and avoids divergent thresholds. It is a structural I/O reduction, not a measured data-plane speedup.

## Cleanup policy

Before deleting any file, verify references in Rust/frontend source, build scripts, packaging manifests, CI, docs, tests and downstream compatibility paths. Retain tests, migration fixtures, provenance and compatibility re-exports unless a separate removal proof exists.

## Qualification constraints

- Keep one integration candidate; verify exact parent/head SHAs before promotion.
- A passing historical CI run qualifies only its exact commit tree, not later rebases or commits.
- Do not merge competing DEFLATE implementations together; choose one only after target-device latency, throughput, memory and package measurements.
- Tachyon Core, the live router, service state and deployed packages are out of scope for this architecture-only work.

**Store-writer boundary:** production `StoreDataLock::write()` acquires the same per-AppState mirror gate used by publication, and transaction commits acquire that gate explicitly before taking the Store write lock. This prevents a Store mutation from crossing an in-flight snapshot-to-persistence window. The gate only serializes access: direct Store mutations still need their existing explicit save/mirror-publication path, and must not be described as automatically persisted or published. Synchronous `blocking_read()` remains test-only; production writes use the async gate.

## Mirror seed commit order and rollback

Replacement seed generation belongs to the serialized successful commit, not preparation. Keep the pending seed until successful publication; rollback captures Store and JSON/UCI sections as one consistent pair under the documented gate order.

## Async source parsing and revision pinning

Capture the Store revision before asynchronous proxy-link parsing. Reject a changed revision before cloning or committing; never re-stamp an old request with a newer revision.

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

## Subscription refresh last-known-good guard — 2026-12-07

- Fetch results count parser issues and failed entries separately. A non-empty result is considered clean only when both counts are zero.
- For a source with cached nodes, preserve the last-known-good cache when the refresh returns no usable nodes, or when the previous cache has at least 3 nodes, the new result is non-empty, at least one parse/fetch issue occurred, and the new count is at most half the previous count.
- A clean shrink with no parse/fetch issues is accepted. Do not reject legitimate provider-side reductions.
- When the guard keeps the previous cache, preserve cached nodes, static metadata, usage counters and `last_updated_unix`; surface the refresh issue through `sub_last_error` and do not trigger a Core reload for the rejected partial result.
- The source-scoped refresh snapshot must carry both `last_updated_unix` and `sub_last_error`. Without these pre-fetch baselines, the memory-only three-way merge could mistake default values for unchanged fields and overwrite newer telemetry.
- Regression tests cover severe partial shrink, clean shrink, empty results, and persistent plus memory-only update paths.
- This is a data-integrity/reliability guard, not a measured runtime performance improvement.

## AI rule-list migration policy — 2026-12-07

- `google_ai` is proxy-oriented; `google_services` is an explicit direct-route choice.
- `apply_ai_lists_1_8` adds `qwen` and `kimi` only when at least two provider-specific AI lists are selected and `ai_all` is absent.
- Do not automatically infer or insert `google_services` from `google_ai` or provider-specific AI lists. Preserve explicit `google_services` selections; selecting AI proxy lists must not silently change regular Google services to direct routing.
- Do not reintroduce the older automatic `google_services` injection from the inert qualification ref; `product` is the canonical implementation.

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

Blocking `StoreDataLock` read helpers exist only under `#[cfg(test)]` and should be `pub(crate)`, not part of the production API. Production handlers and mutations must use the async lock interface. Do not add a synchronous production escape hatch to simplify tests.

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

## Subprocess timeout and cancellation contract — 2026-12-05

A Tokio timeout cancels the future waiting on a child process; it does not, by itself, guarantee that the operating-system child is terminated. For timeout-bounded `tokio::process::Command` operations, set `kill_on_drop(true)` on the command before `output()`, `status()` or `spawn()`, unless the code explicitly owns the child and kills/reaps it on every cancellation/timeout path.

- The shared `net_stack::run_status_with_timeout` helper already enforces `kill_on_drop(true)`; callers should use it for status-only commands when appropriate.
- The CoreManager bounded stdin/output runner and iptables stdin runner already combine kill-on-drop with explicit kill/wait handling.
- The 2026-12-05 audit scanned all 33 Rust source files under `src/`. Direct timeout-bounded command paths were corrected in API/UBUS authentication and neighbor lookup, nft/UCI/firewall/SQM operations, iptables diagnostics, diagnostic utilities, AI Doctor, WARP registration and WAN watchdog/route operations.
- Preserve existing timeout values, arguments, error responses and allowlists. Do not convert an intentional long-running daemon launch into a timeout-bound child.
- Re-run the exact-head Full/Light tests and ARM package qualification after any change to process lifecycle handling.


## Network-stack read projections

OpenWrt/Entware watchdog, quick-fix and reconciliation paths should not clone the full `RouterStoreData` when they only compile firewall, DNS and network-stack inputs. The owned projection copies settings, sections, conditions, outbound sources, servers, profiles and guest-mode state, while excluding unrelated UI/runtime metadata, balancers, outbound groups, schedules and migration history.

- Use the projection only where every transitive reader is covered by its copied fields; `fix_dnsmasq` also uses it because inline-host generation reads only settings and routing-section host rules.
- Keep full Store snapshots for code paths that inspect excluded collections.
- Regression checks compare compiled nftables, TUN guard, dnsmasq and iptables outputs, and verify feature-dependent fields are preserved while UI-only state is omitted.
- This reduces copied state at the source level; do not claim a runtime speedup until CPU, RSS, allocations and lock wait/hold time are measured on the target router.

## Selective TProxy completeness contract — 2026-12-07

`selective_tproxy_targets_if_complete(store, include_v6)` is the gate for selective interception. A partial kernel CIDR set must never be treated as a successful selective plan.

- Unsupported or unmaterialized active selectors (domain-IP lists, remote subnet lists, GeoIP/ASN, or custom `rule_set_with_subnets` that the local community-list resolver cannot materialize) mark the plan incomplete.
- Missing, invalid, truncated or over-budget cached `.trs/.lst` inputs mark the plan incomplete. The bounded CIDR budget is 4096; reaching the limit is treated conservatively as incomplete.
- Incomplete plans fall back to full TProxy, leaving Tachyon Core's routing rules authoritative instead of silently dropping traffic from the kernel target sets.
- nftables and iptables consume the complete-plan API. iptables builds one plan and reuses it across IPv4, IPv6 and router-originated OUTPUT rules; config generation passes the effective runtime IPv6 state.
- Full TProxy can use more router CPU than selective interception. Do not claim a performance improvement until same-device CPU/RSS/throughput measurements are available.

## Smart Detect indexing and TRS match cache — 2026-12-07

- Multi-section eligibility operations build one borrowed source-ID index and reuse it across sections. The index stores the first enabled source for each ID, matching the prior `iter().find(|source| source.enabled && source.id == source_ref)` behavior for duplicate IDs.
- One-off `is_section_eligible` calls retain a linear lookup to avoid allocating a HashMap for a single query. Both paths share the same eligibility predicate, and regression tests compare their results.
- The section-ID index is built only when a configured multi-target list exists; the ordinary fallback path does not allocate it.
- TRS exclusion matching uses a bounded 512-entry LRU for positive and negative results, keyed by hostname and ruleset path. Entries are invalidated when the ruleset file or matcher executable fingerprint changes; matcher failures and unavailable fingerprints are not cached.
- The matcher has a three-state contract: `Matched`, `NoMatch`, and `Unavailable`. Missing configured lists or matcher binaries, process errors, non-zero exits, timeouts and unrecognized non-empty output are unavailable—not a negative match. Only a successful explicit match or no-match (including the Core's empty no-match output) is cacheable.
- Unavailable exclusions fail closed: the Smart Detect tick pauses and records a rate-limited diagnostic event; domain-probe evaluation also treats unavailable as an exclusion reason and must not add a rule. Never silently convert unavailable into `NoMatch`.
- Regression coverage distinguishes matched, no-match, empty output, missing list, missing matcher, non-zero exit and unknown output.
- These are structural improvements only. Do not claim a throughput, CPU or latency percentage until same-device OpenWrt measurements are recorded.

## Tachyon Core RC13 compatibility backports — 2026-12-07

- Tachyon Core remains unchanged. Compatibility handling lives in the fork's CoreManager/config fallback layer only.
- Diagnostic index parsing accepts both closed `array[index]` and unclosed `array[index:` forms.
- An unimplemented DNS server is removed together with references to its tag/ID. Removal reports a change even when the server has no tag or ID.
- Unsupported `reject_unresolved_direct` is stripped from route rules. Unsupported `ip_is_local`/`source_ip_is_local` is removed only when another meaningful matcher remains; otherwise the affected rule is removed so it cannot become a catch-all.
- Unknown fields in individual route/DNS rules are removed only when another matcher remains.
- Broken remote rulesets fall back to a local source stub with remote-only fields removed (`delta_update`, `initial_path`, `mmap`, cache options and remote mode).
- Regression tests cover the colon-form diagnostic, DNS reference cleanup, missing server tags, safe rule removal and remote-ruleset fallback. The RC13 safe-minimal behavior was already present in the fork; it was not duplicated.

## CI concurrency — 2026-12-07

- Pushes to the integrated product branch no longer cancel an already-running qualification. Stale pull-request runs may still be cancelled. This prevents a sequence of product commits from repeatedly aborting Rust and ARM package checks.

## Core startup retry and early-exit probe — 2026-12-07

- If Core passes config check but exits during runtime start with a recognized unsupported optional field, CoreManager strips only that known field and retries once before using the existing quarantine/Safe Minimal fallback.
- The early-exit probe is 16 × 50 ms (800 ms), matching the upstream reliability window. This catches delayed startup exits beyond the previous 200 ms window but can add up to 600 ms to a successful start/reload check; treat it as a reliability tradeoff, not a speed improvement.
- A Unix regression test uses a mock Core process that exits after 350 ms to ensure the delayed failure is observed.

## DNS benchmark recommendation apply — 2026-12-07

- The benchmark writes its measured recommendation to `runtime_state_dir()/dns-benchmark-cache.json`.
- The UI keeps the selected recommendation and passes it as one JSON CLI argument to `dns_benchmark_apply`; the shell command timeout is 30 seconds. Legacy explicit `dns_type` / address arguments remain supported.
- Recommendation precedence is inline payload first, then the cached benchmark result, then conservative defaults. Explicit legacy type/address arguments override their corresponding values.
- Apply `dns_type`, `dns_upstream_mode`, `dns_server`, `bootstrap_dns_server` and `dns_fallback_server` together. Clear the legacy scalar `fallback_dns_server` so its default cannot leak into generated fallback DNS.
- Persist the JSON/UCI mirror while holding the existing UCI transaction gate, then import/commit through `sync_uci_to_rust_store_inner_uci_locked`. Keep this merge/revision path; do not bypass it with a second direct Store writer.
- On success, invalidate the LuCI UCI client cache and reload the page. Backend tests cover inline-over-cache precedence, cache fallback and clearing the legacy fallback; frontend tests cover JSON argument forwarding.
- The previous implementation ignored the measured recommendation and always wrote fixed Cloudflare/Google values. The fix corrects application semantics; any DNS latency improvement still requires a real router benchmark.

## Upstream gap triage — 2026-12-07

- Do not bulk-port the remaining 111 upstream commits. Compare against the actual upstream repository `Dushnilin/tachyon/main`, not the fork-local `Joka-kun/tachyon/main` branch. At upstream commit `62093703f810ea3d4430a3c4aed44c138d2c1285` (Cargo version `2.0.1-rc.20`), `product` is 1,147 commits ahead and 111 behind with merge base `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`; fork-local `main` and `product` are unrelated. These are ancestry counts, not feature parity.
- TDLT is a new 1,609-line codec plus roughly 500 lines of updater/catalog integration. Defer it until actual rule-set payload sizes and same-router bandwidth, CPU and flash-write savings justify the added format/parser surface.
- `source_hostname` and per-rule `override_address` / `override_port` / `udp_timeout` require Store schema, UCI migration, UI and exact Core-schema regression coverage. Defer until a concrete routing use case is selected.
- DNS optimistic/serve-stale, RDRC, mDNS, DHCP and split-DNS fields are Core-facing capabilities. Do not emit them until the pinned original Tachyon Core accepts each field and safe fallback behavior is tested.
- Full-only DNS Path Doctor and Route Guard are optional diagnostics; keep them out of the minimal runtime. No alternate proxy core or Tachyon Core source modification is allowed.

## Node 24-compatible GitHub Actions — 2026-12-07

- CI, build and docs workflows pin Node 24-compatible GitHub Actions releases to immutable commit SHAs. Keep the SHA pins and version comments together; do not revert to deprecated Node 20 action releases.

## Async stack budget — 2026-12-07

- Keep large async state machines out of parent futures on constrained 512 KiB thread stacks. The product branch boxes CoreManager stop, wizard preview and telemetry/reconciliation futures, and splits Store bootstrap into non-inlined helpers with heap-backed Store data.
- Box only identified large boundaries. Box::pin adds a small heap allocation; it is a stack-safety trade-off, not a blanket optimization or a throughput claim.
- The UBUS fast path already boxes its large dispatch future at the caller boundary; avoid adding redundant nested boxes without evidence.
- Preserve narrow Store projections and the established UCI/mirror/Store lock order.

## OpenVPN UCI import parity — 2026-12-07

- Legacy UCI import now populates all existing OpenVPN fields: protocol, cipher, auth, MTU, CA, certificate, private key, TLS-auth, TLS-crypt, key direction and raw config.
- The importer maps the six previously omitted CA/certificate/key/TLS/key-direction fields and has a regression fixture covering the complete source material.
- Existing sensitive-key redaction covers private key, certificate, TLS-auth, TLS-crypt and raw config. Keep these values out of logs and support output.
- This is a fork-side UCI import change only; Tachyon Core source and runtime remain unchanged.
## Merged subscription outbound allocation path — 2026-12-07

- `build_all_source_outbounds_from_sources` previously cloned the entire `OutboundSource` into a temporary merged source, then `build_filtered_source_nodes` cloned its `cached_nodes` a second time before rewriting tags and JSON.
- The merged path now keeps source metadata borrowed from the original source and builds one owned `merged_nodes` vector from the source cache plus dependency nodes. The filtering/build path consumes that vector directly.
- Non-merged sources retain the existing behavior: clone their cached node vector once because the builder mutates tags and outbound JSON while constructing the result.
- Regression coverage compares a merged source's output with an equivalent premerged source, preserving tag and outbound semantics.
- This removes one full `OutboundSource` clone and one deep clone of the merged cached-node vector per merged-source build. The improvement is structural; do not claim a throughput/RSS percentage until same-device allocation and peak-memory measurements are recorded.

## DNS upstream mode mapping — 2026-12-07

- The persisted `dns_upstream_mode` setting and DNS benchmark apply path must drive the `dns-remote` group in both Full and Safe Minimal config builders.
- Map `parallel` to Core mode `parallel`, `fastest` to `fastest`, and sequential/empty/unknown values to the compatible `stable` mode.
- Normalize with `trim()` and `eq_ignore_ascii_case()`; avoid allocating a lowercased copy on the config-compilation path.
- Regression coverage checks the same mapping in both builders. `RouterStoreData::default()` is `parallel`; existing full-config fixtures must expect `parallel` rather than `stable` when they do not override the setting. This is a fork-side config-generation fix; Tachyon Core is unchanged.
## Empty subscription timestamp guard — 2026-12-07

- Saving an empty subscription must not advance last_updated_unix before its asynchronous refresh succeeds; keep the last successful-update timestamp.
- Non-empty subscriptions and non-subscription sources still advance the timestamp.
- Preserve the existing last-known-good cache and refresh scheduling behavior; regression coverage exercises the timestamp predicate.
## AWG protocol-version gating — 2026-12-07

- Emit HeaderProtectionKey and ContentPaddingAddition only for AWG 3.0+ (or legacy unspecified version); emit RandomTrailers, DisableCookies and the v3.1 timer fields only for AWG 3.1+ (or legacy unspecified version).
- Apply the same capability rules to outbound JSON, inbound endpoint JSON, server WireGuard .conf and share URI serialization.
- A server with v3.1 fields but no Jc still emits the AWG block; a v2.0 server must omit all v3-only fields.
- Regression coverage includes v2.0, v3.0, v3.1, legacy unspecified version and inbound server serialization.
## Config generator module boundary — 2026-12-07

- Move Tailscale endpoint parameter extraction, endpoint JSON generation and imported-endpoint normalization into src/config_gen/tailscale.rs.
- Preserve the parent-module API through `pub(super)` re-exports; child declarations use `pub(crate)` only where required for that re-export, while fields and implementation details remain narrower.
- This is a behavior-preserving boundary extraction. No Tachyon Core source, schema or runtime engine changes.

## UBUS filesystem bridge module — 2026-12-07

- Move UBUS file listing, stat, read, write, remove, exec, path resolution and command/path allowlist helpers into `src/ubus_bridge/files.rs`.
- Keep UBUS dispatch in the parent module and expose only the narrow handler/helper surface it consumes; test-only path predicates stay test-only.
- `push_dir_entries_into` now returns whether the directory could be opened. `handle_file_list` uses that single enumeration both to detect failure and collect entries, removing the previous open-then-reopen directory scan.
- Preserve the existing allowlists, virtual subscription-cache resolution and response codes. This is a behavior-preserving extraction plus one redundant filesystem scan removal, not a measured runtime percentage.

## REST dispatch request context — 2026-12-07

- Bundle `method`, `path`, `query`, `body` and `host_hdr` in a small `Copy` `ApiRequest<'a>`.
- Pass the request context through `dispatch_api`, `dispatch_other_api_boxed` and `dispatch_other_api`; this reduces each dispatcher from eight arguments to four without heap allocation.
- Remove the misplaced `clippy::too_many_arguments` attribute from the two-argument timestamp helper and remove the now-unneeded suppressions from the dispatch chain.
- Existing route and API replacement tests continue to exercise the dispatcher; exact-head CI remains the acceptance gate.

## Server inbound module boundary — 2026-12-07

- Keep server-side inbound endpoint generation, active-client filtering, TLS requirements and certificate/key path selection in `src/config_gen/server_inbounds.rs`.
- Compile the module only under the existing `server-inbounds` feature. The parent module re-exports only `build_inbound_servers`, `server_requires_tls` and `server_tls_cert_key_paths` through the existing internal API.
- Preserve Full/Light feature parity and the current Core JSON contract. This is a behavior-preserving boundary extraction; Tachyon Core and its schema remain unchanged.

## XHTTP transport module boundary — 2026-12-07

- `src/config_gen/xhttp.rs` owns XHTTP extra-layer parsing/merging, parameter normalization, transport construction and Core-compatible transport sanitization.
- The parent `config_gen.rs` imports only `build_xhttp_transport` and `sanitize_xhttp_transports`; parsing and normalization helpers remain private to the child module.
- Existing parent-module regression tests continue to exercise Xray JSON/VLESS conversion and sanitizer behavior. Preserve the existing transport JSON output; no Core source, schema or runtime engine changes are intended.
- This is a module-boundary change, not a runtime performance claim. Keep the exact-source Full/Light CI gate green before further extraction.

## FPTN parser boundary and borrowed expansion — 2026-12-07

- `src/config_gen/fptn.rs` owns FPTN prefix recognition, payload validation, token normalization/decoding, the Brotli Core-CLI fallback, outbound expansion and server-IP extraction.
- Keep the parent `config_gen.rs` compatibility surface narrow: re-export the existing public FPTN helpers and expose `parse_fptn_token_nodes` at crate scope for the URI parser. Existing CoreManager, UBUS and network-stack call sites should not need to know the module boundary.
- `expand_fptn_token_outbounds` borrows server objects from the decoded payload rather than deep-cloning each JSON object. Capture the server count before consuming the iterator; preserve duplicate-tag suffixing and stable preferred-server ordering.
- Match preferred names/hosts with `eq_ignore_ascii_case` to avoid temporary lowercase allocations during sorting. Regression coverage verifies case-insensitive matching and stable order for non-preferred servers.
- Treat this as a source-level allocation reduction, not a measured runtime speedup. Do not claim throughput, latency, CPU or RSS percentages without same-device OpenWrt measurements. Tachyon Core source and schema remain unchanged.

## Desync module boundary — 2026-12-07

- `src/config_gen/desync.rs` owns Desync argument parsing, split-position normalization, UDP option insertion, GT UDP profiles, outbound JSON construction and global Desync settings application.
- Keep the parent `config_gen.rs` API narrow: retain the public `parse_desync_args_to_outbound` re-export and crate-scoped UDP field helpers; source/section builders remain internal to the parent module.
- Preserve the existing JSON contract for presets, explicit modes, sandbox routing marks, GT1–GT4 UDP defaults and source-versus-section defaults. Keep the existing Core-facing schema unchanged.
- This is a behavior-preserving module extraction; do not infer a runtime performance gain without same-device OpenWrt measurements.

## Sing-box subscription borrowed iterator — 2026-12-07

- A JSON subscription object may contain both `outbounds` and `endpoints`. Do not clone each `Value` into an intermediate `Vec<Value>` before normalization.
- `normalize_singbox_json_outbounds_from_iter` accepts a cloneable iterator so normalization can first build URLTest member-label mappings, then enumerate the same borrowed sequence to produce owned nodes.
- Chain `outbounds` before `endpoints` and enumerate once across the combined iterator. This preserves the existing fallback tags (`type-N`) and URLTest references to endpoints.
- Each retained outbound is still cloned once into `clean_val` because sanitization mutates the owned JSON result; only the redundant intermediate deep clone is removed.
- This is a structural allocation reduction only. Do not claim a runtime percentage; measure same-device allocations, peak RSS, CPU and p50/p95 before making throughput claims.

## Subscription prefix and Base64 input allocations — 2026-12-07

- Use bounded ASCII-insensitive comparisons for wrapper schemes and FPTN dispatch instead of lowercasing the entire subscription. Use `str::get` to reject non-boundary UTF-8 slices safely. Preserve the existing case-sensitive payload and wrapper suffix rules.
- The original Base64 candidate is borrowed; the optional percent-decoded candidate is still owned and tried second. Keep recursion depth and decode order unchanged. The existing `unwrap_subscription_entry` owned-string API is unchanged.
- Regression coverage checks mixed-case wrapper schemes, UTF-8 boundary handling and preservation of payload case. Existing percent/Base64/BOM tests remain. This is a source-level allocation reduction, not a measured runtime improvement.

## Core subscription parser allocation reductions — 2026-12-07

- `normalize_core_subscription_outbounds` builds URLTest membership from borrowed `&str` values in the original Core JSON input. This avoids one owned `String` per member and allows `raw_nodes` to be mutated independently. Preserve exact tag matching and the existing selector exposure rules.
- Subscription stub-host classification trims the same bracket/trailing-dot forms as before and compares the borrowed host with ASCII-insensitive predicates. Keep `.invalid`, `0.0.0.0`, `::` and the expanded unspecified IPv6 address semantics unchanged.
- Unsupported-client tag detection preserves the existing phrase allowlist. It borrows already-lowercase tags and allocates a lowercase copy only when a Unicode uppercase character is present, preserving English and Russian matching.
- `decode_base64_flex_bytes` first tries the standard padded Base64 engine directly when the input contains no ASCII whitespace or URL-safe alphabet characters. On failure it retains the existing normalization path for whitespace, URL-safe alphabets and missing padding. This is a source-level allocation reduction, not a measured runtime speedup.
- Regression coverage includes mixed-case host/tag detection, UTF-8 boundaries, standard padded/unpadded, whitespace-containing and URL-safe Base64 inputs. Exact-source CI remains required.

## Borrowed source-filter graph — 2026-12-07

- `build_filtered_source_nodes_from_nodes` keeps its owned `nodes` vector as the lifetime owner, then builds tag indexes, URLTest membership, auxiliary-member sets, group-label maps, hidden-dedup tags, detour targets and original-to-final tag remaps with borrowed `&str` keys/values.
- No node is mutated after these borrowed indexes are built. Continue materializing owned `String` values only when constructing final output tags, outbound JSON, dedup keys or the final UCI/Core-facing structures.
- Preserve URLTest membership matching, last/best group precedence, specific-country priority, hidden-node dedup order, detour closure and selector visibility. Existing source-filter and URLTest regression tests are the behavior gate.
- This removes temporary per-node/per-member string copies by source inspection. Do not claim a runtime percentage without same-device allocation, RSS, CPU and latency measurements.

## Protocol URI module boundary — 2026-12-07

- Protocol-specific URI decoding lives in `src/config_gen/proxy_uri.rs`; the parent `config_gen.rs` retains the public `parse_proxy_uri` entry point and shared configuration/Core helpers.
- Keep URI component decoding, host/port parsing and Core normalization helpers in the existing shared modules. Avoid introducing a second URI implementation or widening the public API solely for the extraction.
- Preserve Full/Light feature parity and the exact protocol parsing behavior under the exact-source CI gate.
## Subscription parser and source-filter allocation reductions — 2026-12-07

- The parser uses a borrowed Cow<str> wrapper-unwrapping path for ordinary proxy URIs and label-stripped URLs. The existing owned unwrap_subscription_entry API remains unchanged; only the internal parse path avoids allocating when no wrapper decoding is needed.
- Subscription URL classification uses bounded ASCII-insensitive prefix checks instead of lowercasing complete URLs. UTF-8 boundary checks remain explicit through str::get.
- Source-filter tag classifiers compare ASCII prefixes case-insensitively without temporary lowercase strings. Auxiliary URLTest membership is inserted directly into its set instead of passing through a temporary vector.
- Regression tests cover borrowed versus owned wrapper paths, mixed-case HTTP/deep-link prefixes, and mixed-case internal/reserve/generic proxy tags.
- These are source-level allocation reductions. No runtime throughput or percentage improvement is claimed without same-device benchmarks.
## Section cache metadata module boundary — 2026-12-07

- Section cache path validation, cache reads/fallbacks, source filtering and effective source resolution live in `section_cache.ts` behind a small factory. The parent view injects its existing UCI/fs objects and normalization helpers; no second UCI client or duplicate cache implementation is introduced.
- `section.ts` retains the same call-site names and behavior. The cache directory, missing-file fallback, metadata shape, source constraints and member/group resolution are preserved.
- A focused Vitest regression checks that a missing section cache resolves to the stable empty metadata shape.


## DNS TCP/H3 resolver generation — 2026-12-07

- Keep the fork's DNS transport generator aligned with the unchanged Tachyon Core schema. A `tcp://` endpoint must emit Core type `tcp` with the default port 53; it must not fall through to UDP.
- A `h3://` endpoint or an explicit configured `h3` type over an `https://` URL emits Core type `h3`, default port 443, TLS/SNI, the parsed path (default `/dns-query`), POST and `accept: application/dns-message`.
- Preserve scheme-first inference for explicit transport URLs; the configured `h3` choice overrides the generic `https://` inference only when the user explicitly selected H3.
- Custom DNS section rules must remain ahead of the FakeIP fallback rule. Regression coverage checks the generated H3 server and this precedence.
- Do not weaken TLS verification to make an IP-only H3 endpoint pass. Keep known-address SNI mapping and let unsupported/missing SNI fail validation rather than silently downgrading to UDP.
- H3 remains explicit opt-in. The exact deployed Core binary version is not recorded in the project; before production use, validate the generated H3 config with `tachyon-core check` from that exact binary. Do not upgrade or patch Core as part of this task.
- These are compatibility/correctness fixes. No Core changes, router deployment or runtime performance percentage is claimed. Exact-source CI remains the qualification gate.


## Server-filter module boundary and allocation reduction — 2026-12-08

- Telemetry normalization, dynamic quota/expiry stripping, server-tag matching, subscription keyword filtering and source include/exclude filtering now live in `src/config_gen/server_filter.rs`; the parent compiler retains its existing call sites and public matching signatures through re-exports.
- Keep this module focused on tag/filter semantics. Shared URI decoding remains in `uri_common.rs`; do not introduce a second decoder or a second source-filter implementation.
- `collapse_ascii_spaces_trim` now trims a borrowed slice, then appends non-empty space/tab-separated segments into one pre-sized `String`. This removes the temporary `Vec<&str>`, the `join` allocation and the final copied `String`.
- Existing telemetry/filter tests remain in the parent test module. Two additional regression assertions cover repeated spaces/tabs and Unicode whitespace boundaries.
- This is a source-level allocation reduction. No runtime throughput or percentage improvement is claimed without same-router benchmarks.

## Global, safe-minimal and routed H3 DNS — 2026-12-08

- Explicit global `dns_type=h3` now selects Core type `h3` for `h3://`, `https://` and scheme-less configured endpoints; H3 retains TLS/SNI, path, POST, DNS message Accept header and optional ECH.
- Global and routed resolver classification treats H3 as encrypted for detour selection and encrypted fallback grouping. Plain UDP fallback addresses are not mixed into an encrypted H3 fallback group.
- Safe-minimal DNS preserves H3 and creates the bootstrap resolver/rule needed to resolve the H3 hostname.
- Routed DNS preserves H3 ECH and encrypted-only fallback behavior. Regression tests cover global, safe-minimal and routed paths.
- Tachyon Core source remains unchanged. H3 is still opt-in; validate the generated config with `tachyon-core check` from the exact deployed Core binary before production use. No router deployment or runtime performance claim is part of this change.

## URLTest member deduplication — 2026-12-08

- Filtered URLTest groups now use a borrowed `HashSet<&str>` for seen members and reserve the output vector from the input length.
- Preserve first-seen order by appending only when `seen_members.insert(mapped)` succeeds; continue filtering out members that are not surviving leaf tags.
- This replaces repeated linear scans of the output vector with expected O(n) membership checks while keeping output order and tag-renaming behavior stable.
- Regression coverage includes duplicates, missing members and original-order preservation. No measured router throughput percentage is claimed.



## Compiled source-filter plans — 2026-12-08

- Each parsed `OutboundSource` now builds one `CompiledSourceFilter` and reuses it across node filtering, URLTest group checks and WDTT/CSQTT proxy-link parsing.
- `CompiledTagFilter` compiles the existing Thompson-NFA expression once, caches its lowercase fallback and precomputes whether telemetry-aware matching is needed. It preserves the existing regex engine and matching semantics.
- Include/exclude keywords are trimmed and lowercased once per source. The optional node prefix is borrowed as a one-item slice; the hot node loop no longer constructs a temporary `Vec<String>`.
- Keep URLTest deny matching prefix-free, matching the previous call path. Preserve percent-decoding for share-link names and the historical behavior of whitespace-only allow/deny values; regression tests cover these edge cases.
- `passes_source_filters` remains as a compatibility wrapper for isolated callers/tests. Hot loops must reuse `CompiledSourceFilter` rather than call the wrapper per node.
- This is a structural reduction in repeated regex compilation and temporary allocations. No runtime throughput percentage is claimed without same-device benchmarks.


## Reusable NFA scratch buffers — 2026-12-08

- Each compiled source-filter regex now owns a `ReusableRegex` with a `RegexMatchScratch` sized to that NFA's state count. The text-character buffer, current/active/next state vectors, epsilon stack and visited bitmap are reused across node checks.
- `expand_epsilon` resets visited/stack/active state on every closure; regression coverage alternates matches and misses to catch stale-state leakage. The standalone `CompiledRegex::is_match` API still creates an ephemeral scratch, while hot source-filter paths call `is_match_with_scratch`.
- A per-node lowercase buffer is shared between keyword matching and regex substring fallback when the raw tag has no percent escapes. Percent-decoded subscription-name semantics remain separate and unchanged.
- This removes repeated NFA scratch allocation from the hot per-node path. No same-router runtime percentage is claimed.

## Device CIDR target deduplication — 2026-12-08

- ARP and DHCP MAC-to-address mappings now deduplicate with a `HashSet` per MAC; final explicit/MAC-expanded CIDR targets are collected in a set and sorted before returning.
- This replaces repeated linear `Vec::contains` scans with expected constant-time membership plus one deterministic sort. Regression input repeats ARP rows, DHCP leases, MACs and literal CIDRs.
- The output list is now explicitly sorted for deterministic config generation. No runtime percentage is claimed.


## Test-only one-shot matcher wrappers — 2026-12-08

- Production subscription filtering uses a compiled per-source plan and reusable NFA scratch. The legacy \`passes_source_filters\` and \`regex_is_match\` wrappers are \`#[cfg(test)]\` only.
- Follow-up: `FilterCriteria` now compiles include/exclude expressions into `ReusableRegex` and reuses NFA scratch across candidate tags. `CompiledRegex::is_match` is `#[cfg(test)]` only; production matching paths use reusable scratch. This supersedes the earlier note that FilterCriteria required the one-shot method.
- Regression tests alternate matches and misses to catch stale scratch state and preserve include/exclude semantics. No runtime percentage is claimed without same-device benchmarks.

## Network-list and CIDR module extraction — 2026-12-08

- Moved community subnet service normalization, ruleset token classification, low-RAM detection and device-target parsing into `src/config_gen/network_lists.rs`. The parent module keeps its existing re-export/call surface.
- Replaced temporary lowercase strings in ruleset/service classification with borrowed ASCII-insensitive comparisons.
- ARP/DHCP rows are parsed with iterators instead of allocating a temporary `Vec<&str>` per line. MAC-to-address mappings and final IPv4 targets use HashSets; `/32` strings are created after deduplication and output is sorted deterministically.
- The test helper is imported only under `cfg(test)`; the production table-aware path calls the module's `pub(super)` helper explicitly. No new dependencies were added.

## Subscription host and prefix matching — 2026-12-08

- `extract_host_only_ref` returns a borrowed host slice for internal checks; the existing owned `extract_host_only` wrapper remains available.
- Subscription stub/host checks use ASCII-insensitive suffix and equality comparisons without allocating lowercase copies.
- The internal `is_usable_external_sub_host` wrapper is gated with `cfg(any(feature = "server-inbounds", test))`: it remains available to default Full/server-inbounds builds and tests while staying out of Light builds.
- Server-prefix matching uses borrowed normalized prefixes and boundary checks rather than lowercasing each tag or allocating `format!` prefixes.
- Regression tests cover case variants, URL/userinfo forms, IPv6 literals, invalid/local hosts and prefix boundaries. These are source-level allocation reductions, not measured router speedups.

## Full-Store snapshot audit — 2026-12-08

- Re-audited runtime Store snapshot call sites across REST API, UBUS, CoreManager, diagnostics, Smart Detect, updater, Telegram and network-stack modules.
- Full Store snapshots in API, UBUS, CoreManager, Smart Detect and diagnostics are mutation candidates or rollback baselines. Preserve complete fields and existing revision/transaction checks; reducing these copies by weakening the candidate contract would reintroduce lost-update risk.
- The remaining read-only full Store clone found in runtime paths is `ubus_bridge::build_show_config_payload`. It snapshots under the read guard, then performs JSON serialization, redaction and pretty-printing after releasing the lock. Replacing the clone with serialization under the guard would trade allocation/RSS for a longer Store read-lock hold; leave it unchanged until same-device lock wait/hold, peak RSS and allocation measurements demonstrate a net benefit.
- Config-plan endpoints already use `startup_projection()` with planner/Core JSON/nftables parity tests. Do not regress them to full Store clones.
- Exact `product` tree audit at `8173837f`: 659 tracked blobs / 29,024,725 bytes, zero duplicate blob groups, zero suspicious temporary/backup/old/scratch paths and zero tracked build-output directories. No safe file deletion candidate was established.
- No throughput, CPU, RSS or latency percentage is claimed without comparable same-router measurements. Tachyon Core and the live router remain unchanged.

## NFA transition-seed deduplication — 2026-12-08

- In `src/simple_regex.rs`, remove the linear `current.contains(start)` scan before seeding the unanchored NFA start state. The epsilon-closure pass already deduplicates all seed states through its per-call visited set.
- Remove the linear `next_states.contains(out)` scan for every matching transition. Duplicate destinations are retained in the seed vector and discarded once by the next epsilon closure, where deduplication is already required for correctness.
- Add a repeated-alternation regression case covering duplicate transition paths, positive/negative matches, unanchored matching and scratch reuse.
- This changes source-level matching work from repeated linear membership scans to the existing indexed visited check. It is not a measured throughput claim; benchmark on the same OpenWrt device before reporting runtime gains.
- The change is in `1d49825e`; its corrected regression case is included in current source `8173837f`. Runs #2952/#2953 exposed seven Xray rustfmt diff groups, corrected in `0f8e68ad`; #2954 then exposed four needless `&network` borrows, corrected in `8173837f`. #2955 is the exact-source gate. The previous fully green qualification remains #2936 on `05c50c97`.

## Section pool filter visibility and legacy UCI compatibility — 2026-12-08

- Restore the section filter mode control for both connection and FPTN section actions, and stop hiding it in simple UI mode.
- Bind include/exclude prefix, country and regex controls to their primary `section_*` UCI keys while merging values from legacy `include_prefixes`, `exclude_prefixes`, country and `node_filter_allow/deny` keys for display.
- Parse legacy regex values as pipe-delimited lists, de-duplicate merged values in first-seen order, and unset legacy keys after a successful write/remove so stale values cannot reappear.
- Add focused Vitest coverage for visibility, legacy-value merge and save/remove behavior. Frontend CI passed in #2939; current integrated source qualification #2954 is in progress. Preserve generated frontend artifacts from CI rather than hand-editing them.

## Xray JSON normalization module — 2026-12-08

- Extracted Xray duration parsing, probe-interval clamping, JSON boolean/port helpers, packet-size range parsing, TLS/transport conversion, protocol outbound conversion and the Xray config normalizer into `src/config_gen/xray.rs`.
- Kept the shared `json_str_at` and uTLS fingerprint normalization in the parent because other config-generation paths use them. The subscription and Amnezia siblings import `normalize_xray_json_configs` through the new module's narrow `pub(super)` boundary; the existing probe-interval regression test calls the module helper explicitly.
- The extraction moves 985 source lines into a 993-line module (including module header/spacing) and reduces `src/config_gen.rs` from 30,013 to 29,025 lines. No dependencies or runtime behavior were intentionally changed.

## XHTTP input borrowing — 2026-12-08

- In the Xray `xhttp`/`splithttp` transport path, borrow the primary settings map and its nested `extra` value instead of cloning the full settings map and then cloning `extra` again before calling `build_xhttp_transport`.
- The builder still creates the normalized output it owns and merges nested extra layers as before. Existing Xray XHTTP v2 and FutureFast-shaped JSON tests cover the nested-extra behavior.
- This is a source-level reduction in deep input cloning; no router throughput or memory percentage is claimed without same-device measurement.

## CI source identity gate — 2026-12-08

- The ARM64 package job checks out the exact `package_source_sha`, fetches full Git history, and verifies that any post-push rebase is a descendant of the tested commit.
- The allowlist is limited to documentation, generated locale files, generated contracts, and generated Full/Light LuCI view assets. Application source outside those paths is rejected before packaging.
- The Light LuCI output path is included because the frontend job builds both editions. The corrected gate is in `.github/workflows/ci.yml` at `503c8201`; the current exact-source run is #2955.

## Current qualification state — 2026-12-08

- Exact-source workflow #2955 on `8173837f` is fully green, including ARM64 package qualification, but does not qualify later code.
- Workflow #2965 on `9e25bcb2` has passed Frontend, ShellCheck/Packager, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 compatibility and musl cross-compilation. ARMv6/ARMv7 package generation is still running.
- The latest source commit `fc89cbbb` adds precomputed country-filter configuration and allocation-free protocol-suffix matching. Exact-source workflow #2966 is queued for this source; no pass is claimed until it finishes.
- Canceled/superseded workflows and green results on older source commits are not counted as qualification for `fc89cbbb`.

## ARM64 package source identity gate — 2026-12-08

- The frontend job may commit generated assets after the event SHA, while docs-only commits can land between those operations. ARM64 qualification must therefore not assume the package-source commit is exactly one child of `GITHUB_SHA`.
- The gate now verifies that the frontend-produced package SHA is a descendant of the event SHA and that every intervening changed path is limited to documentation or the explicit generated frontend/locale paths for Full and Light editions. Any application-source change outside that allowlist fails qualification.
- The Light edition htdocs path is explicitly included. Workflow #2953 is the first run queued for the combined source-identity, allowlist and Xray Clippy fixes.

## Outbound-group tag deduplication — 2026-12-08

- Collect explicit group source references as borrowed `&str` values in a pre-sized vector, preserving primary/backup/source order and the enabled-source fallback without cloning source IDs.
- Deduplicate outbound tags with a borrowed `HashSet<&str>` while appending the owned result vector in first-seen order. This replaces repeated linear `Vec::contains` scans for tag membership.
- Add `apply_server_filter_spec_owned`: when mode is disabled/all or the filter has no rules, return the existing owned tag vector directly instead of cloning it through the borrowed filtering API. Active filters still use the existing filter implementation.
- Regression coverage verifies duplicate references/tags, first-seen order, enabled-source fallback and missing-source behavior. Expected O(n) tag membership; no runtime percentage is claimed. Exact-source CI #2955 is in progress.
- Keep the Clippy `too_many_arguments` allowance on `resolve_section_outbound` itself, not on its neighboring test module; keep the function documentation adjacent to the function.

## Xray source JSON borrowing — 2026-12-08

- `PlannedXray` now stores a borrowed `&Value` for each source outbound instead of cloning the full outbound JSON subtree during planning.
- The routing balancer array is also borrowed as a slice instead of cloned into a new `Vec<Value>`.
- The normalized output remains owned; only the source-side planning inputs are borrowed. Tag maps and emitted `ParsedProxyNode` values retain their existing ownership and ordering semantics.
- This complements the XHTTP settings/extra borrowing in the same module. It is a source-level reduction in deep clones, not a measured runtime percentage.

## Xray rustfmt qualification — 2026-12-08

- Workflows #2952 and #2953 stopped at `cargo fmt --check` in `src/config_gen/xray.rs`. Rustfmt requested compact boolean guards, TLS/settings expressions, ALPN conditions, the Hysteria version fallback, obfuscation type matching, removal of an extra blank line and a compact WebSocket assertion.
- Applied all seven formatting groups in `0f8e68ad` without semantic changes. Workflow #2954 passed rustfmt and found four needless `&network` borrows in Xray TLS parser calls; those were removed in `8173837f`. Workflow #2955 is the exact-source validation.

## Xray module sibling imports — 2026-12-08

- The Xray normalizer now lives in `src/config_gen/xray.rs`. Both `subscription.rs` and `amnezia.rs` import it through `super::xray::normalize_xray_json_configs`.
- Clippy in #2948 exposed the stale Amnezia import; it was corrected in `aef18b82`. The later needless outbound borrow was removed in `ea353b76`.

## Xray TLS borrowed-network call cleanup — 2026-12-08

- Clippy in workflow #2954 found four calls passing `&network` when `network` was already `&str`.
- Removed the redundant references in all four Xray TLS conversion paths in `8173837f`. This preserves the same borrowed string and behavior; no lint suppression was added.
- Exact-source workflow #2955 is validating the correction.

## Config compiler allocation pass — 2026-12-08

- `OutboundFilterMeta<'a>` borrows protocol, transport and security values from the source outbound JSON. Default transport classification remains `quic` for Hysteria2/TUIC, `tcp` for other proxy outbounds, and empty for selector/direct/block; comparisons remain ASCII case-insensitive. This removes per-outbound owned lowercase strings from each filter evaluation.
- Filter mode and country-detection mode now use `eq_ignore_ascii_case` instead of allocating lowercase copies. Country criteria borrow the original configured lists and compare trimmed values against the detected uppercase country code, avoiding per-call uppercase vectors while preserving whitespace and case semantics.
- Outbound-group source references use a borrowed `HashSet<&str>` for membership and retain the ordered vector for first-seen output. This avoids cloning IDs and replaces repeated linear membership checks.
- The metadata regression test covers mixed-case Hysteria2, explicit WebSocket transport, TLS, direct outbound fallback and ports. Existing group-map tests cover duplicate references, duplicate tags, ordering, enabled-source fallback and missing references.
- JSON boolean parsing and Clash scalar reads also avoid temporary lowercase/owned strings where the caller only reads the value. The owned scalar wrapper remains at call sites that need to construct output; YAML parsing continues to borrow its input and has BOM/CRLF coverage.
- Outbound deduplication was extracted to `src/config_gen/outbound_dedup.rs`. It appends normalized fields to one pre-sized key buffer, uses incremental `fmt::Write` for numbers, and performs ASCII lowercase while writing rather than allocating intermediate normalized strings. Existing tests cover relay, PQ Reality, Hysteria2, WireGuard, Shadowsocks, exact duplicates, casefolding and empty-host behavior.
- FPTN token parsing now checks prefixes with borrowed ASCII-insensitive comparisons instead of lowercasing the full URI, and deduplicates decoded hosts with borrowed `(&str, u16)` keys while the decoded JSON remains alive (`463f82f`).
- `FilterCriteria.countries_configured` is computed once for each include/exclude filter; the per-candidate path uses the flag instead of rescanning country lists just to determine whether base criteria are configured. Country matching only scans a configured list when the candidate has a country code. Empty and matching/non-matching country cases have regression coverage.
- `strip_server_filter_type_suffix` checks a static protocol-suffix list with borrowed `eq_ignore_ascii_case`, removing a temporary lowercase allocation from server-filter name matching.
- These are structural allocation/complexity reductions, not measured throughput/RAM percentages. Workflow #2965 on `9e25bcb2` has passed Frontend, ShellCheck/Packager, rustfmt, Clippy, unit tests, service-probe, Pure-Rust, MIPS32 and musl checks; ARMv6/ARMv7 package generation is still running. Exact-source workflow #2966 is queued for `fc89cbbb`; the earlier green #2955 does not qualify the newer source.

## Community-list classifier and alias normalization — 2026-12-08

- `is_community_list_token` validates the existing ASCII name alphabet in one byte scan after trimming. The alphabet already excludes URLs, paths, extensions, colons, whitespace and non-ASCII characters, so the former URL/path checks and extra character scans were redundant.
- `resolve_tachyon_list_canonical_name` reuses `canonical_community_subnet_service` as the single alias mapping and preserves the low-memory downgrade from `ru_blocked_all` to `ru_blocked`. The output remains owned and ASCII-lowercased; alias inputs no longer require a temporary lowercased string before mapping.
- Two regression tests cover accepted/rejected tokens, known and unknown aliases, mixed case, Unicode and both low-RAM modes. Commit `f77307ef` is included in combined source `5d9612b4` (CI #2970 pending at observation). No dependency or Core schema change; no measured speedup claimed.

## Filter evaluation and qualification review — 2026-12-08

- Existing selection: include mode returns `i`; exclude returns `!x`; combined returns `(!has_inc || i) && !x`. Candidate: `evaluate_include = include_mode || (!exclude_mode && has_inc)`, `evaluate_exclude = !include_mode`; result `(!evaluate_include || i) && (!evaluate_exclude || !x)`. Enumerated all 24 abstract combinations of mode, include-rule presence, include and exclude predicate result; 24/24 equal decisions. This does not exercise Rust predicates, regex scratch state or metadata generation. Do not claim a runtime gain until integration and hardware measurements are available.
- Concurrent source edits repeatedly advanced `product` and superseded queued CI. Do not duplicate their commits; no new runtime change in this checkpoint. The last fully green observed baseline is `9e25bcb2` (#2965).


## Lazy standalone outbound deduplication and Clash scalar borrowing — 2026-12-08

- The URLTest auxiliary-member classifier initializes its standalone outbound dedup-key set through a local `OnceCell<HashSet<String>>` only when a hidden URLTest member is neither a known internal nor reserve tag and a non-empty dedup key is required. The set contains only visible non-URLTest nodes; ordinary visible members and known auxiliaries skip the scan and key allocations.
- The first qualifying hidden member pays the one-time set-build cost; subsequent members reuse it. Regression coverage verifies that a hidden URLTest member duplicating a standalone outbound is omitted while the standalone node remains. URLTest order, group labels and hidden-balancer handling remain unchanged.
- Clash normalization removes the unreachable duplicate `mieru` match arm because the earlier Mieru dispatch already returns through `normalize_clash_mieru_proxy`. Scalar fields used only for matching/parsing are borrowed; owned values remain where output JSON must own them.
- These are structural reductions in unnecessary key generation and scalar copies; no throughput or memory percentage is claimed without comparable benchmarks.

## Inactive server-filter evaluation — 2026-12-08

- `apply_server_filter_spec` derives `evaluate_include` and `evaluate_exclude` from filter mode and `has_include_rules()`. Include mode retains the existing empty-result behavior when no include rules exist; exclude mode evaluates only exclusions; mixed mode evaluates inclusion only when include rules exist and always applies exclusions.
- Compile regexes and build country-list state, country detection, outbound metadata, known prefixes and source/tag maps only when active criteria require them. Empty candidate lists return before filter setup; the per-tag loop short-circuits inactive predicates.
- Regression tests cover include/exclude isolation, mixed mode with and without include rules, original tag order, include-without-rules behavior and active proxy metadata. A 32-case decision-table check found no mismatch with the prior selection expression; it is supplementary reasoning, not a substitute for Rust tests.
- Commit: `dab38183`. Later exact-source CI #2980 passed all four jobs for `68fca7dd`, which includes the formatting correction and this filter implementation. Subsequent commits are tracked in the current qualification section/ROADMAP; do not infer qualification of newer source from #2980.
- No throughput/RSS percentage is claimed until measured on identical hardware.


## Targeted ARP/DHCP lookup and borrowed telemetry normalization — 2026-12-08

- Device-target resolution parses only requested MAC values into fixed-size `[u8; 6]` keys and stores them in a `HashSet`. ARP and DHCP rows use the same stack representation, so matching is case-insensitive without allocating lowercase strings or indexing unrelated devices.
- Matching IPv4 addresses are deduplicated in one set across ARP, DHCP leases and explicit targets; final CIDRs remain sorted. Preserve the existing incomplete-ARP flag behavior, reject the all-zero ARP address, and retain the six-octet colon-separated MAC grammar. Regression tests compare parser acceptance with `store::is_mac_address`.
- Telemetry normalization returns a borrowed `Cow<str>` for already-normalized printable ASCII. Uppercase, decimal-comma, control-character and non-ASCII inputs retain the existing owned normalization path, including Russian Cyrillic lowercasing.
- Dynamic telemetry classification splits borrowed slices directly on the existing delimiters; it no longer constructs an intermediate normalized separator `String` or a `Vec<&str>`. Preserve empty-token behavior and the single-token `2D`/`3D` exception.
- Regression tests cover borrowed fast-path selection, decimal-comma and uppercase conversion, Cyrillic normalization, control characters, delimiter tokenization, protected protocol labels, MAC validation/case normalization and unique target resolution.
- Commits: `7377afab` (borrowed telemetry tokenization), `68fca7dd` (target-only ARP/DHCP processing), `567a2aa3` (borrowed telemetry normalization), `12b13d8f` (stack-octet MAC representation). CI #2980 passed all four jobs for `68fca7dd`; #2981 for `567a2aa3` and #2982 for `12b13d8f` were not yet fully qualified at the time of this note.
- These are structural allocation/work reductions. No router throughput, CPU or RSS percentage is claimed without comparable same-device measurements.

## Server-filter evaluator module extraction — 2026-12-08

- Move the server-filter evaluation implementation from `config_gen.rs` into the existing `config_gen/server_filter.rs`: `OutboundFilterMeta`, `FilterCriteria`, JSON list/flag parsing, port matching, outbound metadata projection, prefix/name matching, candidate evaluation, `apply_server_filter_spec`, the empty-fallback helper and their focused tests.
- Keep `ServerFilterSpec` as the compiler-facing data structure in the parent module. Its parsing and rule-presence methods are implemented beside the evaluator; the parent continues resolving section/balancer inputs and consumes the module's evaluator. This avoids a new module and preserves existing call sites.
- The change is an architecture-only extraction, not a runtime optimization claim. Static inventory across the two affected files remained at 200 `#[test]` attributes with identical test function names.
- Commit: `15b6d779`. CI #2984 failed only formatting; exact corrections are in `da31b249`. CI #2985 passed formatting but Clippy found two unused imports; `0b6b3984` removes them. CI #2986 then failed only rustfmt import wrapping; `68303cbe` applies the exact correction. Exact-source CI #2987 is pending: ShellCheck/Packager passed, Frontend is running, Rust/ARM64 are not yet qualified.


## Upstream compatibility checkpoint — 2026-12-08

- Upstream main is at `c8ea3753` (commit message: `2.0.2-beta.4`); latest published release API entry is `v2.0.2-beta.3`. Fork `product` compares as 1,288 commits ahead / 118 behind with merge base `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`. Do not interpret ancestry counts as feature parity or merge the upstream branch wholesale.
- The beta.4 delta includes KCP/mKCP and QUIC, Shadowsocks SIP003 plugin options, Hysteria2 URI parameters, AI Doctor endpoint/async handling, LuCI behavior, offline device host hints, uplink-route cache/reconciliation and init hardening. Existing fork code already parses Shadowsocks `plugin` and `plugin_opts` in `src/config_gen/proxy_uri.rs`, and already supports QUIC.
- KCP/mKCP is excluded while Tachyon Core remains unchanged: the current upstream Core tree has `tests/golden/invalid/unknown-transport-type.json` containing `transport.type = "mkcp"`. Do not expose a transport in the fork's parser/UI that the pinned Core rejects. Revisit only if the original Core adds validated support without requiring a forked Core.
- `src/uplink_route_cache.rs` is absent from the fork. The upstream addition is a separate stateful feature with watchdog integration; do not add it without a demonstrated WAN-failover requirement and a testable lifecycle/rollback contract.
- The source-module extraction is behavior-preserving and architectural only. CI #2985 reached Clippy after rustfmt passed but stopped on two stale imports; `0b6b3984` removes them. Exact-source CI #2987 is the qualification gate; no runtime percentage or router deployment is claimed.


## Qualification state and next allocation review — 2026-12-08

- CI #2987 on `68303cbe` passed all four jobs: Frontend, ShellCheck/Packager, Rust Check/Test/Pure-Rust Audit, and Product ARM64 package qualification. This qualifies the server-filter module extraction and preceding source changes at that exact commit.
- Commit `cfdce218` removes the per-tag `.to_ascii_uppercase()` after country detection. `detect_country_code` returns uppercase ISO codes on every branch (country aliases, standalone ISO tokens, and flag extraction); the downstream matcher uses `eq_ignore_ascii_case`. The lowercase `nl` regression case verifies case-insensitive matching. No output semantics change is intended; no numeric performance claim is made.
- Exact-source CI #2988 on `cfdce218` has passed Frontend, ShellCheck/Packager, Rust formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust/MIPS checks, musl cross-compilation and the ARMv6/ARMv7 package build. The separate Product ARM64 package qualification is still running; #2988 is an older source than current HEAD.
- Implemented in `021221c8`: `resolve_device_targets_to_cidrs` now parses configured MAC/CIDR targets once into `ParsedDeviceTargets`, uses the parsed MAC set to decide whether to read ARP/DHCP, and resolves without rescanning the original input. Regression tests cover normalization, deduplication, requested-MAC matching, invalid records and sorted unique CIDRs. Exact-source qualification is included in #2994.
- The tree audit at `cfdce218` found 660 tracked blobs, no duplicate blob groups and no obvious temporary/backup/build-cache paths by name scan. No file removal is justified; deletion requires proof across source, generated assets, scripts, packaging, CI, tests and downstream consumers.
- Do not modify Tachyon Core, deploy to the router, add alternative proxy engines, create branches or open PRs. No runtime percentage is claimed without comparable same-device measurements.


## Device-target parsing and FakeIP/Desync resolve ordering — 2026-12-08

- `parse_device_targets` now parses the configured target list once into `ParsedDeviceTargets`: a fixed-octet MAC set and a deduplicated CIDR set. The production resolver reads `/proc/net/arp` and `/tmp/dhcp.leases` only when at least one MAC target exists, then resolves the parsed structure without rescanning/reparsing the input. The test wrapper shares the same parser. Commit: `021221c8`.
- FakeIP/Desync routing now distinguishes IP-only rulesets from domain-capable rulesets. Known IP-only community lists, GeoIP/subnet lists, custom-local source lists and inline IP-only lists are excluded from DNS domain pre-resolution; mixed community lists remain eligible for domain resolution.
- A single `maybe_emit_ip_pre_resolve` helper now handles direct GeoIP exceptions, ordinary condition rules and synthetic section rules. It emits scoped resolve rules when FakeIP and the relevant pre-resolve/direct-catchall conditions require them, before the corresponding IP route. The previous repeated generation blocks are removed.
- `rule_matches_ip_criteria` checks rule-set values directly instead of allocating an intermediate `Vec<&str>`; DNS domain rule-set extraction borrows input tags and only allocates retained domain tags. The per-branch DNS rule-set classification is computed once and excludes `ip_cidr` from resolve rules.
- Regression test `test_fakeip_desync_ip_ruleset_vps_clouds_preresolve_order_issue_750` verifies that `trs-vps_clouds` is not emitted as a DNS resolve matcher and that the scoped resolve rule appears after the earlier proxy rule but before the Desync IP-only route.
- Commits: `d3f50c98` (FakeIP/Desync resolve ordering and deduplicated helper) and `021221c8` (single-pass device target parsing). Exact-source CI #2990 for `d3f50c98` was cancelled by the subsequent source push. CI #2991 for `ba86f7f6` was also cancelled after static review found a duplicate `parse_device_targets` definition alongside the existing `ParsedDeviceTargets` implementation. Commit `19a50c6f` reverts that attempted rewrite; the existing single-pass resolver from `021221c8` remains. Exact-source CI #2992 for `19a50c6f` is pending behind #2988; do not treat the latest source as qualified until all jobs pass.

## Upstream beta.5 compatibility review — 2026-12-08

- Upstream `Dushnilin/tachyon/main` advanced to `10aa7e15` (commit message identifies `2.0.2-beta.5`). The FakeIP/Desync IP-only ruleset fix (#750) is now adapted in the fork without changing Tachyon Core.
- Upstream old-kernel `/proc/meminfo` fallback (#751) remains a candidate: the fork currently treats missing `MemAvailable` as zero available memory in its host telemetry, which can report all RAM as used on Linux kernels that do not expose that field. Port only after reviewing all consumers of the memory fields and adding tests for modern, legacy and unknown data.
- Soft-start/quarantine changes, Smart Detect Telegram event changes and WARP Auto UI/reset work are not bulk-imported. They have separate behavior and lifecycle implications; review independently. The `PortableAtomicU64` diagnostic job counter change is already represented in the fork.
- Tachyon Core remains unchanged. No router deployment, release or package promotion is part of this source pass.

## Single-pass resolver follow-up review — 2026-12-08

- Commit `ba86f7f6` attempted to replace `ParsedDeviceTargets` with tuple-based helpers but left the original `parse_device_targets` definition in place, producing duplicate function definitions. Static review caught this before qualification.
- Commit `19a50c6f` reverts the attempt. The branch retains the existing single-pass parser and resolver from `021221c8`; there is no duplicate definition in the current tree.
- CI #2991, #2992 and #2993 were cancelled by later pushes; exact-source CI #2994 on `3ea088cc` is pending behind #2988. No runtime or packaging qualification is claimed for the latest source yet.


## Upstream beta.5 memory fallback compatibility review — 2026-12-08

- Upstream commit `10aa7e15` adds a Linux `/proc/meminfo` fallback for kernels without `MemAvailable`. The fork currently initializes `avail_kb = 0` and computes `mem_used_bytes = MemTotal - MemAvailable`; on a kernel lacking `MemAvailable`, this reports all physical RAM as used.
- The upstream parser estimates available memory from `MemFree`, reclaimable file pages, `SReclaimable` and `Buffers`; if no usable availability field exists, it adds `mem_avail_unknown` and sets `mem_used_bytes = 0`.
- Do not port that source file change in isolation. Local consumers derive free memory from `mem_total_bytes - mem_used_bytes` in diagnostics (`low_memory` threshold, resource summary and AI Doctor system payload) and in ubus/stability/CLI projections (`ram_free_mb`, pressure percentage and memory report). With the upstream fallback's `mem_used_bytes = 0`, these consumers would interpret unknown availability as all RAM free unless they also honor the unknown flag.
- A complete fork implementation must preserve three distinct states: exact `MemAvailable`, a documented legacy estimate, and unknown. Propagate the state through serialized host info and every derived diagnostic/API/UI consumer; suppress low-memory penalties and show an explicit unknown value rather than inventing 0% or 100% usage. Add tests for modern, legacy, malformed and unknown `/proc/meminfo` samples, plus consumer-level behavior. Keep the original Tachyon Core untouched.
- This is a correctness/compatibility fix, not a performance optimization. Defer it behind exact-source CI for the current config-generation changes.

## FakeIP/Desync classifier performance review — 2026-12-08

- The `d3f50c98` classifier correctly distinguishes IP-only rulesets from domain-capable ones before generating FakeIP resolve rules. The regression test covers the `trs-vps_clouds` ordering case.
- Review point: `is_ip_only_ruleset_tag` calls `local_json_ruleset_is_ip_only` for `custom-local-*` source rulesets. That helper reads and parses the local JSON file. The classifier is reached from both pre-resolve rule matching and DNS domain rule-set extraction, so repeated references to the same custom-local tag can repeat file I/O and JSON parsing during one config compilation.
- Before adding a cache, measure/confirm call frequency and choose a per-compilation cache (not an unbounded process-global cache) so changes to local rulesets are visible on the next generation. Also consider eliminating the intermediate `Vec<&str>` in `extract_dns_domain_rule_sets`; preserve tag order and the current omission of IP-only tags.
- The `ba86f7f6` resolver rewrite briefly introduced a second `parse_device_targets` definition. It was reverted by `19a50c6f`; current tree has exactly one parser and retains `ParsedDeviceTargets`. Do not repeat this rewrite.

## IP-only ruleset classifier module extraction — 2026-12-08

- Move `local_json_ruleset_is_ip_only`, `is_known_ip_only_community_ruleset_tag` and `is_ip_only_ruleset_tag` from `config_gen.rs` into the existing `config_gen/network_lists.rs` module (`9a9f3f2c`). The network-lists module now owns community tag classification, custom-local source inspection and device CIDR resolution.
- `is_ip_only_ruleset_tag` finds the matching ruleset entry once and reuses it for custom-local and inline classification. The local JSON source is still read and parsed on classification; no cache was added because reload visibility must be preserved and call frequency has not yet been measured.
- `extract_dns_domain_rule_sets` now matches String/Array directly instead of materializing an intermediate `Vec<&str>`. It allocates only retained domain tags and preserves order, duplicates, and the empty-result behavior.
- Tests cover known IP-only community tags vs mixed community tags, inline IP-only vs mixed rulesets, custom-local source JSON, and DNS rule-set ordering/duplicates.
- Follow-up `3ea088cc` restores the existing `#[allow(clippy::too_many_arguments)]` attribute on `collect_condition_aaaa_dns_rules`; this was preserved after review before exact-source qualification.
- Exact-source CI #2994 on `3ea088cc` failed only rustfmt. Exact-source CI #2995 on `46f5f2f2` is in progress: ShellCheck/Packager passed, Frontend was still running, and Rust/ARM64 qualification had not completed at the last observation. No performance percentage is claimed without same-device measurements.

## Exact rustfmt correction for classifier extraction — 2026-12-08

- CI #2994 found formatting-only differences in `network_lists.rs` and `config_gen.rs`; Clippy, tests and package jobs were skipped because formatting is the first Rust gate.
- Commit `46f5f2f2` applies every reported rustfmt change, including the pre-existing single-pass resolver line wrapping, and preserves `#[allow(clippy::too_many_arguments)]` on `collect_condition_aaaa_dns_rules`.
- Exact-source CI #2995 targets `46f5f2f2`; ShellCheck/Packager passed, Frontend was in progress at last observation, Rust and ARM64 qualification remain pending.


## Exact-source CI and classifier parity review — 2026-12-08

- CI #2995 targets source commit `46f5f2f2`. Frontend and ShellCheck/Packager passed. Rust formatting, Clippy, Full/Light unit tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 64-bit atomic compatibility and all six musl cross-compilation targets passed. The ARMv6/ARMv7 package build is running; Product ARM64 qualification is waiting on the Rust job. Do not mark the source qualified until the run is complete.
- The tree audit at `46f5f2f2` found 660 tracked blobs (29,095,739 bytes), no duplicate blob groups, no empty files and no obvious temporary/backup/build-cache paths. Largest tracked files are generated frontend assets and established source modules; their references and build roles make them unsafe deletion candidates. No file was deleted.
- Code review compared the fork classifier with upstream beta.5: both recognize `source_ip_cidr` in local JSON source rulesets but only `ip_cidr` in inline rulesets. This is not a confirmed fork regression. Do not change the behavior until the unchanged Core's inline ruleset schema confirms `source_ip_cidr` is valid there; preserve mixed domain/IP classification.
- Custom-local source classification now uses a per-compilation path-keyed cache (`2a9b8453`). The cache stores positive and negative results for the same source path and is discarded when `compile_core_config_with_rt_dir` returns; it is never process-global. Regression coverage in `da47e677` changes the file during one cache lifetime (stable cached result) and then checks a fresh cache (updated result).
- No branches or PRs were created. The only active development branch remains `product`; Tachyon Core and the live router remain unchanged.


## Per-compilation local ruleset cache — 2026-12-08

- `IpOnlyRulesetCache` is a `HashMap<String, bool>` keyed by the local JSON source path, owned by one `compile_core_config_with_rt_dir` invocation.
- The cache is passed through route pre-resolve matching, fail-closed DNS exclusions, condition rules, recursive AAAA generation and custom DNS section generation. This prevents repeated `read_to_string` plus `serde_json::from_str` for the same local source path during one configuration build.
- Both true and false classifications are cached. This deliberately gives one compilation a stable view of a file; the next compilation creates a fresh cache and sees file edits. No global cache, metadata polling or dependency was introduced.
- Regression tests assert that changing the fixture after the first lookup does not change the result in the current cache, while a fresh cache sees the new domain-only content. They also assert one cache entry for the shared path.
- Inline ruleset classification remains unchanged; the cache targets the filesystem/JSON work. The upstream inline `source_ip_cidr` schema discrepancy remains unmodified pending confirmation from the unchanged Tachyon Core contract.
- Exact-source CI #3005 targets `63caf465`. CI #3002 on `ec3c36a2` failed only the formatting gate; Clippy, Full/Light tests, service-probe, Pure-Rust, MIPS32, musl and package steps were skipped. Formatter output was applied without runtime logic changes in `e125556f`, `a4ad3d0d` and `63caf465`.
- Repository cleanup removed only the unreferenced `tmp_msg.txt` draft and a duplicate `build-out/` ignore entry. A fresh tree audit found 660 blobs, no empty files, no duplicate blob groups and no obvious backup/temp/cache paths. No generated assets or source modules were deleted.


## Latest source/CI checkpoint — 2026-12-08

- Current code source HEAD is `3c10f75e`; CI concurrency policy is `3cbcdadf`. No branches or PRs were added.
- Per-compilation ruleset cache and compiled outbound-name matcher remain the current source changes: `2a9b8453`, `159c3f43`, `da47e677`, `7194bb8`, `c288402c`, `ec3c36a2`.
- CI #3002 on `ec3c36a2` failed only formatting; all reported rustfmt diffs were fixed in `e125556f`, `a4ad3d0d`, `63caf465`. CI #3005 then passed formatting but failed Clippy with one `clippy::redundant_closure` at `config_gen.rs:4784`; tests did not run. The closure was replaced by the function directly in `0b0573e3`. A follow-up audit found that the direct GeoIP exception route must force FakeIP resolution even when its parent section is a proxy; this is fixed and covered by a regression assertion in `354599c2`.
- CI #3006 on `0b0573e3` was cancelled when the direct-GeoIP fix superseded it. CI #3007 on `354599c2` failed only rustfmt on one compact iterator expression; the exact formatter correction is in `3c10f75e`. Exact-source CI #3008 on `3c10f75e`: ShellCheck/Packager passed; Frontend is running; Rust and Product ARM64 jobs are pending. Do not claim current-source qualification until #3008 passes all jobs.
- Latest tree audit at `3c10f75e`: 660 tracked blobs, 29,117,232 bytes, 0 duplicate blob groups and 0 empty files. No obvious backup/temp/cache paths were found. Only the unreferenced `tmp_msg.txt` and duplicate `build-out/` ignore entry were cleaned; no referenced source or generated frontend asset was removed.


## FakeIP direct GeoIP pre-resolve preservation — 2026-12-08

- The exclude_direct GeoIP branch emits a direct IP-only ruleset route. Under FakeIP, the resolver rule must precede it even when the parent section is proxy and has resolve_real_ip_for_routing disabled.
- The direct GeoIP call site now explicitly forces the shared pre-resolve helper; the ordinary condition and synthetic-section call sites keep their existing section-level pre-resolve policy.
- Regression coverage extends test_geoip_mode_exclude_emits_inverted_rule_set with FakeIP enabled and checks resolve < direct GeoIP route < proxy section route. Commit: 354599c2. The follow-up rustfmt-only correction is `3c10f75e`.
- Exact-source CI #3007 is pending; this correction is not qualified until all jobs pass.


## Final rustfmt correction for direct GeoIP test — 2026-12-08

- CI #3007 on 354599c2 failed only cargo fmt --all --check: rustfmt compacted the array iterator chain in the IP-only matcher closure.
- Applied that exact one-line formatting change in 3c10f75e; no runtime behavior changed.
- Current exact-source CI #3008 validates 3c10f75e. ShellCheck/Packager passed; Frontend is running; Rust and Product ARM64 jobs are pending. Keep qualification open until every job passes.


## Upstream beta.6 inbound and subscription behavior — 2026-12-08

- Upstream commit `8bb476cc` was reviewed selectively; the fork package version remains `2.0.0` and no upstream release was bulk-merged.
- `build_password_inbound_users` is shared by Mieru, FPTN, TrustTunnel, Snell and MASQUE. It borrows the active-client snapshot, preserves client order, uses a client password when present, falls back to the server password when a client password is blank, and emits no user without a usable password. The caller omits the inbound if no usable users remain.
- Mieru emits `name`; FPTN/TrustTunnel/Snell/MASQUE emit `username`. The builder derives a stable fallback name from server username, label, then id. It does not duplicate active-client filtering or change the original Core schema.
- Studio quick-create now fills missing credentials for server templates only. Existing explicit values are preserved. Password and UUID generation prefer Web Crypto APIs; fallback behavior is used only when those APIs are unavailable. The regular server editor already had protocol defaults.
- `CoreManager::resolve_subscription_user_agent` selects the normalized manual value when auto mode is off and the previously preferred User-Agent when auto mode is on. Empty auto preference returns `None`, leaving the original Core default intact.
- Regression tests cover empty-password rejection, single-user fallback, multiple active users, disabled-client exclusion, preferred-UA reuse and Studio-created Mieru credentials.
- Exact-source CI #3009 targets `22b26418`; it is in progress. Do not call this source qualified until all Rust, frontend, packaging and cross-target checks pass. No runtime performance percentage is claimed.

## CI concurrency contract correction — 2026-12-08

- The intended contract in this file was not reflected in `.github/workflows/ci.yml`: the previous expression cancelled active product runs on every push. This caused #3008 to be cancelled when #3009 started.
- Product pushes now preserve the active run; pull-request runs may still cancel stale runs. A newer pending product run replaces only an older pending run in the same concurrency group.
- Verify the corrected behavior with the current #3009 run and the workflow run created by this correction.


## Beta.6 compatibility pass and validation — 2026-12-08

- Source commit `22b26418` selectively ports upstream `8bb476cc` behavior without a package version bump or bulk merge. The shared password-user builder serves Mieru, FPTN, TrustTunnel, Snell and MASQUE; it reuses the already-filtered active-client snapshot, preserves order, applies per-client/server-password fallback, and omits invalid empty-password users.
- Studio quick-create now fills missing server credentials for the relevant templates only; existing explicit values are preserved. User-Agent selection reuses the previously preferred value in auto mode and normalizes the manual value in explicit mode.
- Rust and frontend regression coverage was added. Frontend test file `dashboardLayoutAndStudio.test.ts` passed with 29 tests; full frontend suite reported 180 files / 1,722 tests passing in run #3012. The Light build produced 3,551,491 bytes.
- Run #3012 used a temporary Prettier write-mode diagnostic to obtain exact formatting output. Frontend tests passed, but the workflow correctly rejected source-file changes outside its generated-asset allowlist. The exact formatter changes are committed in `32f22c90`, and the workflow was restored to strict `prettier --check`.
- Exact-source CI #3013 on `32f22c90`: Frontend and ShellCheck/Packager passed; rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit and MIPS32 atomic checks passed. musl cross-compilation is running; ARMv6/ARMv7 and Product ARM64 packaging remain pending. Do not claim qualification until every job passes.
- No performance percentage is claimed. This change is compatibility/correctness work; the next performance pass must use repeatable benchmarks and identical hardware.

## Product CI concurrency correction — 2026-12-08

- Commit `d731ea03` changes the workflow concurrency expression so only pull-request runs are cancellable. Product pushes no longer cancel an active product qualification; GitHub retains the active run and keeps the newest pending run in the group.
- The previous expression cancelled #3008 when #3009 was pushed. Verification: #3014 (run `48160453712`) entered `pending` while #3013 remained `in_progress`; the active product qualification was not cancelled.
- No force-push, merge, release or router deployment was performed.


## Product-run queue verification — 2026-12-08

- Confirmed by GitHub run state: #3013 remains `in_progress`; #3014 (run `48160453712`) is `pending`. The product-branch concurrency correction behaves as intended.

## Server filter short-circuit and qualification — 2026-12-09

- CI #3013 (32f22c90) and #3014 (1eab7765) completed successfully; these runs do not qualify subsequent source changes.
- Simplify final server-filter evaluation to inclusion AND NOT exclusion, with lazy evaluation: candidates rejected by inclusion skip exclusion regex/name/parameter matching. Include-only, exclude-only and mixed semantics and output order remain unchanged.
- Add a mixed-mode regression covering interleaved accepted and rejected candidates with a reused exclusion regex. Exact-source CI for this change and hardware benchmarks remain pending.
- Tree audit at 131622a8: 660 blobs, 29,141,041 bytes; no empty blobs, identical blob duplicates or obvious backup/cache paths. No deletion justified by this audit.
- No new dependencies, files, branches, Core changes or router deployment. Performance gains are not measured; benchmark target resolution and server filtering with identical fixtures and hardware before claiming percentages.


## Procfs telemetry parsing and allocation budget — 2026-12-09

- `first_fields<const N: usize>` returns borrowed `&str` slices for the required prefix of a procfs/DHCP row. It ignores extra fields and rejects incomplete rows. Keep this path allocation-free until values are materialized into the final `LanDevice`; do not reintroduce a temporary `Vec<&str>`.
- Use the helper for the first three `/proc/loadavg` fields, four DHCP lease fields and six ARP fields. Preserve the existing field positions and parsing behavior.
- `parse_cpu_totals` scans the aggregate `/proc/stat` CPU line once. It skips malformed tokens as the previous `filter_map` path did, sums all successfully parsed counters, requires at least four counters and treats idle plus iowait (counter positions 3 and 4) as idle. Do not shift these positions when malformed tokens are encountered.
- Keep the `OsString` returned by `DirEntry::file_name` alive while borrowing its `&str`; do not allocate an owned PID-name string solely for parsing.
- These are structural allocation reductions. They are not a measured CPU/RSS or data-plane throughput result.

## Server-filter short-circuit and reusable name buffer — 2026-12-09

- Evaluate inclusion before exclusion. A candidate rejected by inclusion cannot be restored by exclusion, so skip exclusion name/parameter/regex matching for that candidate. Preserve the effective `include && !exclude` semantics for include-only, exclude-only and mixed modes, and preserve output order.
- Keep compiled include/exclude criteria and the reusable per-candidate matcher scratch. Do not rebuild regex state inside the candidate loop.
- `strip_dynamic_server_telemetry` may reuse its owned intermediate string: return it directly when whitespace is already normalized, and use `String::truncate` after calculating valid UTF-8 boundaries instead of allocating suffix copies. Preserve Unicode whitespace, telemetry suffix and all-telemetry fallback behavior.
- The regression suite must continue covering mixed-mode filtering, reused exclusion regexes, unchanged-buffer reuse, repeated telemetry, Unicode whitespace and static speed labels.

## Shared low-RAM list-selection policy — 2026-12-09

- Manual and scheduled community-list refresh use `CoreManager::use_low_ram_lists` as the single policy boundary: Linux only, positive physical RAM below 256 MiB. Missing or invalid memory information keeps the normal-list path; never treat unknown memory as low RAM.
- Compute the manual refresh decision before taking the Store read lock. When an explicit nonzero Core memory limit is configured, it wins and the spawn path must not read `/proc/meminfo` solely to derive an automatic limit.
- Keep the legacy `MemAvailable` telemetry fallback separate until all consumers and their unknown-value behavior are audited.


## Legacy Linux memory-availability semantics — 2026-12-09

- On Linux kernels without `MemAvailable`, the current fork's zero-initialized `avail_kb` makes `mem_used_bytes = MemTotal`. That is not evidence that all RAM is used; it is missing information and can falsely trip watchdog/diagnostic pressure thresholds.
- Upstream `10aa7e15` supplies a conservative estimate from `MemFree`, file-LRU/cache, `SReclaimable` and `Buffers`, capped at `MemTotal`. If neither `MemAvailable` nor `MemFree` exists, availability remains unknown.
- The fork consumer boundary includes watchdog, diagnostics, AI Doctor, UBUS summary/stability/report outputs and Telegram fleet/status views. `core_mgr` and `net_stack` consume total RAM only. Any port must propagate an explicit unknown flag and must not interpret unknown as either zero free memory or all memory free.
- Keep this separate from allocation/performance changes. Preserve the existing low-RAM policy and thresholds, guard automated pressure actions and user-facing reports, and do not modify Tachyon Core.

## Lazy server-filter predicate evaluation — 2026-12-09

- Evaluate the cheap prefix predicate first. If it matches, skip name and country matching; otherwise evaluate name/regex matching before country detection.
- Cache country detection per candidate and reuse it across include/exclude evaluation. This avoids country parsing when an earlier OR predicate already decides the base filter, and avoids duplicate parsing when both sides need country.
- For proxy-parameter AND mode, reject a candidate as soon as configured base criteria fail. For OR mode, accept as soon as base criteria match; only inspect protocol/transport/security/port metadata when needed.
- Preserve include/exclude/mixed semantics, the existing proxy_operator_or behavior, and candidate output order. Regression coverage asserts prefix matches do not trigger country detection; existing mixed-mode and proxy-parameter tests remain required.
- Structural work reduction only. No router throughput, CPU, RSS or latency percentage is claimed without same-device benchmarks.

- Follow-up correctness guard: lazy country detection must retain the explicit disabled mode. When country detection is disabled, cache an empty country result and do not call either the country-code or flag parser; country filters therefore remain unmatched exactly as before. Regression coverage verifies this behavior.


## Legacy Linux MemAvailable handling — 2026-12-09

- `HostSysInfo.mem_avail_unknown` is serde-defaulted for older serialized clients. Linux `/proc/meminfo` parsing now returns an optional available-memory value; valid `MemAvailable` wins, otherwise a bounded estimate uses `MemFree`, half of reclaimable file pages (or half of `Cached - Shmem` when file-LRU fields are absent), half of `SReclaimable`, and half of `Buffers`. Values are clamped to `MemTotal`; byte conversion saturates.
- Invalid/missing fields are not conflated with a valid `MemAvailable: 0`. If neither modern nor fallback fields are usable, `mem_avail_unknown=true`, `mem_used_bytes=0`; consumers must check the flag before interpreting used/available RAM. Missing `/proc/meminfo` or `MemTotal` is also treated as unknown.
- Watchdog skips only the host-memory percentage trigger when unknown; Core pressure and configured Core-memory limits remain active. Diagnostics omits the low-memory finding and reports RAM as n/a. AI/diagnostic JSON returns null available bytes plus the flag. UBUS status, stability metrics and diagnostic reports preserve the unknown state; Telegram local status and fleet snapshots display n/a rather than fabricated usage while preserving legacy remote payload compatibility.
- No threshold change, new dependency, Core modification, or router deployment. Exact-source CI is required before qualification.


## Nullable RAM telemetry in UBUS and frontend — 2026-12-09

- Stability memory metrics `free_kb`, `available_kb`, `used_kb`, and `used_pct` are nullable when the host cannot report a trustworthy availability estimate. The TypeScript contract reflects this and accepts optional `ram_available_unknown` for older daemons.
- Stability Report uses a neutral unavailable state (`—`) instead of a fabricated zero-percent bar. The diagnostic system card uses host RAM fields as fallback, omits the percentage/progress bar when availability is unknown, and does not render a zero-sized total as a real measurement.
- The RAM card calculation uses explicit branches for unknown, free, and used values to avoid treating absent telemetry as a valid zero. Regression coverage verifies unknown RAM in Stability Report; exact-source CI is required for the current source.


## Shared low-RAM detection cache — 2026-12-09

- `sys_info::read_total_ram_kb` reads `/proc/meminfo` once and caches only a valid positive `MemTotal` in a process-wide `OnceLock`; failed reads are not cached so transient procfs failures can retry.
- `network_lists::is_low_ram_device` and `CoreManager::read_total_ram_kb/use_low_ram_lists` delegate to this helper. The strict `< 256 MiB` threshold and Core memory-limit policy are unchanged. Unit tests cover the threshold boundary and unknown/zero values.
- Exact-source runs #3042–#3047 were superseded/cancelled while the product branch advanced. CI #3041 for `f505478f` is in_progress at ARMv6/ARMv7 packaging; CI #3048 for the current code source `9fee513c` (documentation-only HEAD `eedbd3a4`) is pending. No hardware benchmark or router deployment has been performed.


## 2026-12-09 — AdGuard worker activation and DNS reject telemetry

- The background worker must remain active when any effective DNS/hosts blocker is configured: remote list URLs, static hosts, DoH blocking, enabled block/reject routing sections, enabled parental profiles/schedules (when the feature is compiled), or persisted AdGuard block ruleset artifacts.
- Keep the existing worker cadence and telemetry pipeline; this is activation correctness, not a new polling subsystem. Do not poll Core when neither an active blocker nor Core telemetry is active.
- DNS flight-recorder entries with DNS network, reject outbound/status, and `dns(reject)` rule attribution are included in the existing bounded/deduplicated DNS block statistics. Regression tests cover worker activation sources and the reject event.

## Exact-source CI #3048 formatting recovery and #3049 qualification — 2026-12-09

- CI #3048 failed only at `cargo fmt --all --check`. The exact formatter diff was limited to a multiline assertion and one extra blank line in `src/adguard_hosts.rs`, plus a multiline assertion in `src/config_gen.rs`.
- Commit [`2566b8bd`](https://github.com/Joka-kun/tachyon/commit/2566b8bdca3cbcc9220e1b4bc3b96caed31a7907) applies only those formatting changes; no runtime behavior changed.
- Exact-source CI [#3049](https://github.com/Joka-kun/tachyon/actions/runs/48344461537) runs against `2566b8bd`. ShellCheck/Packager passed; Frontend is running; Rust and Product ARM64 qualification have not yet completed. Do not mark the source qualified until every required job passes.
- Continue on `product` only. No new files, dependencies, branches or PRs. No Core edits, router deployment or hardware benchmark.


## Port-filter precompilation and AdGuard worker idle-path reduction — 2026-12-09

- Port filter strings are compiled once per `apply_server_filter_spec` call into inclusive numeric `PortFilter` ranges; candidate matching no longer parses strings per outbound. Compilation is skipped unless the relevant mode and proxy-parameter switch are active.
- Invalid-only configured include filters remain active and reject candidates instead of silently turning into an unconfigured filter. Exact ports, range delimiters, zero and reversed-range semantics are covered by tests. Range coalescing/binary search is deferred until profiling shows the linear interval scan matters.
- AdGuard/hosts activity detection is split into an in-memory config check and a compiled-rule check after the store read lock is released. A worker-local, two-path `CompiledBlockRulesCache` caches JSON bucket parse results by file length and modification time; metadata is checked each loop, but JSON is parsed only when a file changes. Missing JSON falls back to the cheap `.trs` magic/metadata check; empty or invalid JSON remains inactive, matching resolver precedence. This avoids re-parsing populated JSON rulesets on every 10-second telemetry loop while preserving empty-bucket semantics.
- Tests cover empty JSON buckets, populated normal and important block buckets, and configured blocker activation. No runtime cadence change, dependency, Core change, router deployment or hardware benchmark.
- CI #3049 for predecessor `2566b8bd` completed successfully, including Frontend, ShellCheck/Packager, Rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32, musl cross-compilation, ARMv6/ARMv7 packages and Product ARM64 qualification. CI #3055 for `68a50b09` failed only at Rustfmt. Commit `5a0ae9e5` applies the exact formatter output; exact-source CI #3056 has passed Frontend, ShellCheck/Packager, Rustfmt and Clippy, with unit tests running. Keep qualification open until all required jobs pass.


## AdGuard worker URL idle-path allocation reduction — 2026-12-09

- The 10-second worker tick now checks for active global/section URLs with a no-allocation predicate instead of constructing a deduplicated `Vec<String>` and `HashSet<String>` on every pass.
- The predicate preserves the canonical collector's semantics: global non-empty URLs count; section URLs count only for enabled sections and only when not disabled for that section. Whitespace-only URLs and disabled-only section lists do not keep the telemetry worker active.
- `collect_active_hosts_list_urls` now stores borrowed `&str` keys in its deduplication set, cloning each unique URL only once into the returned vector.
- The worker's refresh cadence and actual URL collection on refresh are unchanged. No dependency, file, Core, router or runtime change. Regression tests compare the new predicate with the canonical collector.
- Exact-source CI #3056 for `5a0ae9e5` is running after the Rustfmt correction. No same-device allocation/CPU benchmark has been run; the improvement is structural, not a measured percentage.

## Shared low-RAM, boot-ID and AdGuard idle-path reads — 2026-12-09

- `apply_tcp_tuning_with_paths` now uses `crate::sys_info::is_low_ram_device()` instead of a duplicate `/proc/meminfo` parser. The strict 256 MiB threshold and existing TCP buffer sizes remain unchanged; low-RAM policy has one source of truth.
- `current_boot_id()` caches only a valid, non-empty `/proc/sys/kernel/random/boot_id` value in `OnceLock`. Process identity verification compares against the borrowed cached value and avoids the prior `String` allocation and procfs read. If procfs is unavailable or empty, the established fallback remains and later calls retry.
- The 10-second AdGuard worker skips `read_last_update_timestamp_in` when no active remote list URLs exist. The timestamp is still read on the update path; no cadence or refresh semantics change.
- These are structural idle-path reductions; no same-device CPU/allocation benchmark has been run. No dependency, file, Core, router or deployed runtime changes.
- Exact-source CI #3056 for `5a0ae9e5` passed Frontend, ShellCheck/Packager, Rustfmt, Clippy, Full/Light tests, service-probe prerequisites, Pure-Rust audit, MIPS32 and musl cross-compilation; ARMv6/ARMv7 packaging is still running. CI #3058 for `81d36e01` was superseded while pending; exact-source CI #3059 for `357a194e` is pending.


## Net-stack transient allocation reduction — 2026-12-09

- QUIC mode checks now use `eq_ignore_ascii_case` on trimmed borrowed values instead of allocating lowercase copies.
- Selective-TProxy route-kind matching is centralized in one allocation-free helper. The six kinds skipped by collection remain distinct from the three kinds exempted from the match-all guard.
- Condition L4 protocol normalization now compares borrowed `&str` values and allocates only the final owned field for a scoped rule. The integration fixture includes whitespace and mixed-case UDP.
- Firewall UCI reconciliation moves the normalized protocol key into its deduplication set, formats the listen port once, and uses sorted borrowed keys for desired/stale sections. Command ordering is regression-tested.
- These are control-plane/config-generation allocation reductions, not packet-path throughput changes. No same-device CPU/allocation benchmark has been run. No dependency, file, Core, router or deployed runtime changes.
- Exact-source CI #3059 for `357a194e` is pending; #3056 for the prior formatted source has passed all checks through musl cross-compilation and is still packaging ARMv6/ARMv7.

## Config-generation lowercase-allocation reduction — 2026-12-09

- Added one borrowed `matches_ascii_case_insensitive` predicate for trimmed fixed ASCII mode strings. Fail-closed section classification, built-in outbound selection, bypass/direct checks and selective-TProxy DNS/hosts checks no longer allocate lowercase `String`s.
- Recursive traffic-condition generation now classifies `all`/`any`/`not` with borrowed case-insensitive comparisons instead of allocating a normalized `String` at each recursion level. Negation, `any`/`or`, and all/not fail-closed behavior are preserved.
- Country-group label classification performs one Unicode lowercase pass for both ASCII `auto` and Cyrillic `автовыбор` checks.
- Added a regression test for trimming and ASCII case matching. No dependency, file, Core, router or runtime change. Exact-source CI #3060 for `870df9e3` is pending; prior CI #3056 passed all checks through musl cross-compilation and is still running ARMv6/ARMv7 packaging.

## Amnezia/WireGuard builder extraction and peer dedup index — 2026-12-09

- Moved the Amnezia source-outbound builder from the main `config_gen.rs` match arm into the existing `config_gen/amnezia.rs` module; no new module file or dependency was needed.
- Replaced a full scan of all previously emitted outbounds for each WireGuard peer with a `HashMap` keyed by normalized server endpoint and port. Candidate peers are compared only within the matching endpoint bucket, using the exact private-key and peer-public-key equality checks.
- Source order and first-seen peer retention remain unchanged. Case-only hostname differences deduplicate; different peer public keys at the same endpoint remain distinct. Added a regression test for both cases.
- Exact-source CI #3063 for `51080d6d` failed only at Rustfmt; ShellCheck/Packager and Frontend passed, while Rust tests/target checks were skipped. CI #3064 for predecessor `ed402c7f` failed only at Rustfmt in `config_gen/amnezia.rs`; Frontend and ShellCheck/Packager passed. Commit `61658b7f` applies the exact formatter output; CI #3065 is now running on that source (ShellCheck/Packager passed; Frontend in progress; Rust not started). Do not treat current source as qualified until Rust, tests and target jobs pass.


## Upstream divergence audit and controlled synchronization — 2026-12-09

- Compared the existing product branch with the parent repository `Dushnilin/tachyon` `main` at `80087800ed297c0f63627d27f1cf4063e6472686`. The common ancestor is `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`; upstream is 132 commits / 261 changed paths ahead, while product is 1449 commits ahead. This is a large divergent history, not a safe fast-forward.
- Confirmed that the current product tree does not contain several upstream-only modules: native `warp_auto`, `tachyon-stream` / `stream_mgr`, native `yaml_codec`, `dns_doctor`, `route_guard`, `service_health`, `tv_skip`, `tdlt`, `temp_overrides`, and `uplink_route_cache`. Upstream Cargo.toml also includes optional `p256`, `sec1`, and `tachyon-stream` dependencies not present in product.
- The upstream delta includes security/routing fixes and performance work reducing Store/LiveTelemetry snapshots and clones, plus later UI, WARP Auto, Stream, YAML and multi-peer WireGuard features. These must be checked against fork-only changes before integration; a path-level diff alone is not sufficient.
- No upstream merge, cherry-pick, new branch, PR, Core binary change, router change or deployment was performed. Next integration gate: classify all 261 changed paths into safe upstream-only additions, non-overlapping edits, conflicting edits, and out-of-scope runtime/Core artifacts; then integrate on the existing `product` branch with exact-source Full/Light, musl, MIPS, ARMv6/ARMv7 and ARM64 qualification. Keep external Tachyon Core byte-identical.


## Exact-source Clippy cleanup after Amnezia extraction — 2026-12-09

- CI #3065 on `61658b7f` completed frontend and ShellCheck/Packager successfully, passed `cargo fmt --all --check`, then failed `cargo clippy --all-targets -- -D warnings` on two diagnostics: `compact_vpn_uri` was only consumed by config_gen tests after the Amnezia extraction, leaving the normal build's re-export unused; `matches_any_ascii_case_insensitive` explicitly dereferenced an `&&str` candidate.
- Commit `a411c452` removes only the unused `compact_vpn_uri` re-export; the existing test calls `super::amnezia::compact_vpn_uri` directly. `diagnose_amnezia_vpn_uri` remains re-exported. The net-stack matcher passes `candidate` directly to `eq_ignore_ascii_case`, relying on auto-deref.
- No runtime logic or dependency changed. Exact-source CI #3066 for `a411c452` failed only at Rustfmt in `config_gen.rs` (import ordering and a multiline test assertion); Clippy and tests were skipped. Commit `e7e3f6d6` applies the exact formatter output. Exact-source CI #3067 for `e7e3f6d6` is running: ShellCheck/Packager passed, Frontend is in progress, Rust checks have not started.

## Exact-source Rustfmt follow-up after Clippy cleanup — 2026-12-09

- CI #3065 for `61658b7f` passed formatting but failed Clippy on two diagnostics: the `compact_vpn_uri` re-export was unused in the normal build, and the net-stack matcher explicitly dereferenced an `&&str` candidate.
- Commit `a411c452` removes only the unused re-export (tests now address `super::amnezia::compact_vpn_uri` directly) and relies on auto-deref for `eq_ignore_ascii_case`. No runtime behavior changed.
- CI #3066 for `a411c452` then failed only Rustfmt due to import ordering and one multiline assertion; Clippy and tests were skipped. Commit `e7e3f6d6` applies those exact formatter changes.
- CI #3067 for `e7e3f6d6` is the current exact-source run. ShellCheck/Packager passed; Frontend is still running and Rust checks have not started. Do not claim qualification until all jobs complete.

## Selective upstream audit and Cloudflare/Discord routing correction — 2026-12-09

- Compared product against upstream `Dushnilin/tachyon` main at `80087800`: 132 upstream commits / 261 paths ahead from merge base `0d310934`; this is not a fast-forwardable branch. Do not bulk-merge or create a synchronization branch.
- Several upstream performance improvements are already represented in product: MCP route explanation reads state without cloning the full Store; API bootstrap uses a redacted Store projection; AdGuard uses `InlineRulesInputSnapshot`; Telegram observer reads bounded event data without cloning all `LiveTelemetry`; AI Doctor uses `AiDoctorTelemetrySnapshot`; Smart Detect uses a bounded tick snapshot; UBUS leak checks use `LeakCheckSettingsSnapshot`; diagnostics use purpose-built Doctor/AI Doctor/leak snapshots; Store country-code detection is decoupled through `geo`. Do not port these twice.
- The remaining upstream-only modules (`warp_auto`, `tachyon-stream`, YAML codec, DNS Doctor, Route Guard, Service Health, TV Skip, TDLT, temporary overrides and uplink route cache) are feature expansions with new dependencies or runtime surface. Defer them until a concrete product requirement justifies their maintenance cost. Keep external Tachyon Core unchanged.
- Selected upstream fix `ee2ae887`: Discord community subnet routing previously captured broad shared Cloudflare ranges on TCP/443 and UDP/443. Product commit `2edc016a` removes the TCP media rule and UDP/443 from the Discord route, preserves the remaining Discord voice UDP ranges, and adds regression tests. This prevents unrelated Cloudflare-hosted sites from being captured by Discord rules.
- Exact-source CI #3067 for predecessor `e7e3f6d6` passed Frontend and ShellCheck/Packager; Rust unit tests are running and target qualification is pending. CI #3068 for current source `2edc016a` is pending.

## Upstream security/reliability fixes already represented in product — 2026-12-09

- Upstream `c1a06818` JSON-inbound firewall safety is already present in a stronger multi-listener form: `InboundServer::effective_firewall_listeners` parses object/array inbounds; `is_non_wan_listen_addr` excludes private, link-local and loopback addresses; import defaults `open_firewall_port` to false for `json_inbound`; export/re-import preserves the opt-out. `net_stack::build_firewall_sync_commands` uses effective protocol/port/listen values and tests LAN-only, WAN-closed, WAN-open and multiple listeners. Do not duplicate-port the upstream helper.
- Transaction safety is already present: `transaction.rs` serializes commits with a process-wide Tokio `COMMIT_LOCK`, performs an eight-phase transaction with rollback, keeps an LKG observation window, promotes LKG through `spawn_blocking`, and uses heap-boxed candidates. `core_mgr.rs` guards concurrent auto-rollback with an atomic in-flight flag; watchdog rollback has a circuit-breaker key/cooldown. Inspect for exact semantic gaps before porting more.
- Small-stack safeguards are already present across transaction/watchdog/core-manager async paths through boxed futures and a 512 KiB thread stack. MIPS32 atomic compatibility is covered by CI; no new compatibility dependency is needed.
- New profiling candidate: `resolve_device_targets_to_cidrs` can read and parse `/proc/net/arp` and `/tmp/dhcp.leases` at multiple config-generation call sites. Next safe design is one lazy resolver snapshot per config build, not a process-global cache, so live ARP/DHCP changes are observed on the next build.
