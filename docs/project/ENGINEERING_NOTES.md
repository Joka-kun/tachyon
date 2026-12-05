# Tachyon Fork — Engineering Notes

Last updated: 2026-12-05

## Store revision and transaction contract

`RouterStoreData.base_revision` is process-local metadata (`serde(skip)`) and therefore becomes zero after JSON/LKG deserialization. It must never be treated as an implicit permission to replace the current store.

- `StoreDataLock` advances its revision when a mutable write guard is dropped.
- Ordinary `commit_transaction*` rejects revision zero and rejects a candidate whose revision differs from the current store.
- The candidate is checked before expensive validation/compilation and again under the final Store write lock before publication.
- `commit_transaction_replacement*` is the explicit path for externally loaded replacement data. The caller must capture the expected revision before loading or parsing the replacement and pass that exact revision through.
- Do not stamp a replacement with the current revision immediately before commit: that would conceal writes that happened during preparation.

## JSON/UCI mirror publication

### Current serialized publisher in PR #180

The canonical candidate is Draft PR #180. Its per-AppState mirror gate is intended to serialize publication while allowing ordinary Store writers to proceed during cache/file work:

1. Acquire the mirror gate before selecting the Store snapshot.
2. Clone the latest `RouterStoreData` under a short `state.data.read()` guard.
3. Drop the Store read guard immediately after the ownership copy.
4. Rebase the JSON/UCI representation's managed fields from that snapshot while preserving extension/frontend-only fields from the supplied/current section map.
5. Build `PreparedSources`, per-section metadata and subscription caches; apply Telegram compatibility mapping; perform filesystem writes while retaining only the mirror gate.
6. Release the mirror gate after the map and derived caches are published.

`sync_section_cache` performs real work: it prepares source indexes, renders per-section metadata, writes cache files, removes stale files and materializes subscription data. It must not run while holding the Store read lock.

### Remaining replacement-seed ordering edge

The mirror mutex orders publisher execution, but does not automatically prove that a caller-supplied replacement map is the newest map in transaction order. An older restore/import/reset operation can prepare a section map, wait for the mirror gate, then publish after a newer frontend-only map has already been published. Managed fields are regenerated from the latest Store snapshot, but extension/frontend-only fields are preserved from the older seed and could overwrite newer values.

Before describing this as fully race-proof, attach a mirror-generation/revision token to replacement seeds (or serialize the seed-producing transaction with its publication) and add a two-publisher regression: publish newer extension fields first, then attempt the older seed; the final map must retain the newer values. The `revision_before` check in Telegram quick-fix code covers that operation's own asynchronous update, not every REST/restore/import/reset seed path.

### Snapshot and next optimization

The current mirror publisher carries a full `RouterStoreData` clone across cache generation. This bounds Store read-lock duration but adds one full clone per publication. It is a deliberate interim trade-off, not a proven CPU/RSS win.

First-pass `SectionCacheSnapshot` candidate fields:

- `settings`
- `sections`
- `outbound_sources`
- `outbound_groups`
- `balancers`

These are current source-level candidates only. Verify every transitive helper and feature-gated path, then add parity tests before changing the cache builder. The generic JSON/UCI map builder consumes a wider configuration surface, including Telegram, guest mode, conditions and migration metadata; do not assume the cache-only projection is sufficient for the whole map.

## Config-validation settings projection

Draft PR #178 introduces a 77-field projection from the 229-field `GlobalSettings` structure for config validation. A source-level traversal from `compile_core_config_with_rt_dir` and `analyze_config_plan_with_compiled` found 69 unique settings-field reads; all those fields are included in the projection. The projection also preserves sections, conditions, outbound sources, balancers, outbound groups, servers, profiles, schedules and the Telegram bot-proxy section reference.

The full `core_config_projection` is used by the `tg-bot` feature and tests; it is gated by `cfg(any(feature = "tg-bot", test))` so Light production builds do not carry an unused method. Full/Light parity and field-level projection tests remain mandatory. No dependency was added.

## Read models and copy reduction

- PR #181 captures outbound sources only for node-status generation rather than cloning the full Store.
- PR #182 dispatches independent CLI component commands before taking a full Store snapshot; only Store-dependent commands should require it.
- PR #183 makes owned JSON redaction iterative and uses in-place redaction for AI Doctor tool results and arguments, avoiding recursive traversal and extra deep copies on those paths.
- The borrowed redaction API remains recursive because it returns a separate value. Keep it for callers that need a copy; prefer the in-place helper when the caller owns the value and no longer needs the unredacted version.
- Telegram support-bundle code still has an owned raw bundle passed through the borrowed redaction API; review it after the mirror PR to avoid concurrent edits to `tg_bot/ops.rs`.
- Do not infer a runtime speedup from source-level clone counts. Record same-device CPU, RSS, allocations and lock wait/hold measurements.

## Constrained async stack

AI Doctor v4 assembles a comparatively large async analysis future. Heap-pin that future at entry points and constrained-stack test call sites so it does not inflate caller stack frames on targets and CI runs using a 512 KiB thread stack. The parent exact-head run `47448913835` passed the AI Doctor tool-loop regression at `RUST_MIN_STACK=524288`; do not mask future stack regressions by increasing the stack or skipping the test.

## Cleanup policy

Before deleting any file, verify references in Rust/frontend source, build scripts, packaging manifests, CI, docs, tests and downstream compatibility paths. Retain tests, migration fixtures, provenance and compatibility re-exports unless a separate removal proof exists.

The latest tracked-tree scan covered 637 paths and found no obvious generated, backup, temporary or binary artifacts. The checked candidates `tachyon.ru.lmo`, `assets/readme/divider_stream.svg`, `fe-app-tachyon/.env.example` and `tmp_msg.txt` are absent. Retain `Cargo.lock` and frontend `package-lock.json` as canonical lockfiles.

## Upstream and qualification constraints

- The active qualification branch is based on upstream main `0d3109340aad4ccbbce6602b6c9bac3f1a555e13` and compares 408 commits ahead / 0 behind.
- The fork default `main` has no common ancestor with upstream main; do not use it as the integration base.
- Parent PR #119 exact-head CI run `47448913835` passed on `e3a85107fab63ae4a9b634c5e530ef191bdbb419`.
- Child PRs #178, #180, #181, #182 and #183 require their own exact-head CI; parent success does not qualify their later commits.
- Tachyon Core, the live router, service state and deployed packages remain out of scope.