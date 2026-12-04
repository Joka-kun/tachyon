# ROADMAP — Tachyon Fork

Last updated: 2026-12-04 21:14 UTC

> This is the current execution plan, not a work diary. Detailed evidence and historical decisions belong in ENGINEERING_NOTES.md; exact current SHAs and CI states belong in PROJECT_STATUS.md. Recheck live refs before rebasing, merging or promoting anything.

## Product and architecture target

- Keep one Tachyon control-plane daemon and a separate upstream Tachyon Core.
- Reuse OpenWrt-native procd, UCI and ubus; retain the Entware init integration.
- REST, UBUS, MCP and Telegram remain adapters over shared domain operations, not separate state owners.
- Preserve config JSON, routing, DNS, WireGuard, firewall, transaction, backup/rollback and restart behavior.
- Prefer mature existing implementations over custom replacements. Do not add microservices, another supervisor, a second store or speculative dependencies.
- Keep Tachyon Core upstream-owned and unchanged.

## P0 — stabilize and qualify the active branch graph

### Qualified parent stack

The following exact heads have 4/4 CI success, including the qualified ARM64 package job:

- #82 safe cleanup — 08bd414; run 47390790507.
- #84 DNS CLI deduplication — 7badeca; run 47394511412.
- #90 narrow CLI snapshots / JSON-copy and lock-scope reduction — b0d79e0; run 47400565214.
- #91 AdGuard and Smart Detect snapshots — a948783; run 47400725982.
- #96 Telegram observer and AI Doctor snapshots — 152bf7f; run 47400831544.

These are individually qualified, not yet one combined integration head. Current ancestry: #82→#84 8/0, #84→#90 61/0, #90→#91 28/0, and #90→#96 40/0 (ahead/behind). Integrate #91 and #96 on top of #90, then run combined Full/Light CI before promotion.

### PR #99 — Pure-Rust telemetry snapshot

- Current PR #99 head: `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`. Exact-head run `47414967746`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl audit, MIPS32 atomic compatibility, musl cross-compilation and frontend artifact download PASS; real ARMv6/ARMv7 package build is running.
- The typed TelemetryStoreSnapshot copies only identity, display and association data needed for telemetry. Tag-display-only paths do not copy AdGuard inline-rule inputs. Production AdGuard ingestion receives a detached InlineRulesInputSnapshot; store-shaped compatibility adapters remain test-only.
- Telegram notification consumers now use the snapshot-based map and resolver APIs. Telegram node selection now builds its tag snapshot under a short read lock instead of cloning the full RouterStoreData.
- Failure history: head 619fed failed Rust compilation because five Telegram call sites still used removed store-shaped helpers; 6c86535 migrated those call sites. Head 6c86535 then failed only rustfmt in src/tg_bot.rs; c3cc11f applied the formatter's output. Head 5ed0ab added the remaining node-selection clone reduction, then its Light Clippy run found the Telegram-only snapshot wrapper dead when `tg-bot` is disabled; `32f1d75` gates the wrapper to the feature that consumes it.
- Current PR diff spans src/adguard_hosts.rs, src/store.rs, src/tg_bot.rs, src/tg_bot/menus.rs and src/ubus_bridge.rs. The PR description's earlier one-file scope is stale and must be corrected before review.
- #99 remains based on stale parent SHA `d38745b49600e9b88c718caaaae4d6425ba86c6a`; current #91 head is `a94878361b84fc7bdbdaf034598db48d64acafb6`. Current comparisons: #91→#99 49/103, #96→#99 54/120, #90→#99 54/80 (ahead/behind). Reconcile #99 onto the combined #91+#96 stack only after its own exact-head package CI passes.

### Other active branches

- #93 UBUS CLI extraction: run 47395048572 passed 4/4 on its recorded head, but #84→#93 remains 52/13 and #93 overlaps #90 in src/ubus_bridge.rs. Reconcile before combining.
- #97, #98 and #100 have 4/4 exact-head runs on older #90 ancestry only. Current comparisons to #90 are 24/52, 20/51 and 3/52. Rebase and rerun combined CI after #90 is stable.
- #103 latency-reason diagnostics: run 47398290924 passed 4/4 on its recorded head. Keep this UI/test-only diagnostic change separate from backend runtime work.
- Parser work remains #48→#87→#95. #89 is a child of current #48 and already supplies the neutral `src/geo.rs` implementation that removes the production `store -> config_gen` dependency. #89 head `642e206` is 17/0 ahead/behind #48 head `c0cdf904`; code-bearing run `47386686685` passed 4/4 on `dfb102d`, and the current head differs only in four PO/POT timestamp files. Reuse this implementation rather than creating a duplicate module; keep exact package provenance as a promotion gate. #92 remains a related branch. Avoid timestamp-only PO/POT churn.

### Execution order

1. Finish exact-head run `47414967746` on #99 head `33e61a5`; verify the real ARMv6/ARMv7 release package and final artifact provenance.
2. PR #105 combined #91+#96 stack on #90 is now fully qualified: run `47411287623` passed 4/4 including native ARM64 package. Preserve Draft/unmerged state until the remaining #99 stack is reconciled.
3. Rebase #99 onto that combined parent. Resolve source conflicts with minimal hunks; do not copy whole files from main or another stale branch.

4. PR #107 store/platform boundary branch head `21e569c4ff789d5a5fef00e28df14fb91b6c169a` and PR #110 Telegram read-snapshot branch head `0235f4d80acebfbbc0da23b1fba63b70fc44c35b` are both stacked on #99 head `33e61a5` (2 ahead / 0 behind). Their Full/Light Rust tests, service-probe, Pure-Rust/musl audit and MIPS32 checks passed; musl cross-compilation is running in both. Keep Draft until package gates pass.

4. Reconcile #93 onto current #84, then combine with #90 only after reviewing the shared ubus_bridge changes.
5. Rebase #97, #98 and #100 onto current #90 and run exact combined-head CI.
6. Correct PR descriptions so their stated scope matches their actual changed-file lists.
7. Only after the graph is stable, run same-device before/after benchmarks for CPU, allocations, RSS, lock wait/hold and request latency.

### Branch-churn control

- Freeze new optimization and promotion branches until the current DAG is reconciled.
- Generated PO/POT timestamp-only commits must not trigger repeated rebases when source behavior is unchanged. Preserve real translation updates and separate frontend/LuCI packaging paths.
- Batch compatible edits and run exact-head CI once. Do not force-push active branches or commit while their CI is running.
- Keep transaction candidate clones that protect checked writes; do not replace them with long-lived writer-blocking locks.

### Remaining Telegram read-clone order

- Current #99 head: 41 full-store clones (20 read-only, 21 checked transaction paths) and 10 full LiveTelemetry clones.
- PR #110 reduces the stacked head to 38 full-store clones and 9 live clones. After its current CI passes, extend the same branch with the six device flows: clone only `lan_devices` under a short guard, release before host discovery, then move the vector into `collect_devices`.
- Next: narrow `render_source_view`, then server/guest views. Preserve all checked mutation snapshots.

## P1 — measured optimization and adoption

- At #99 head `33e61a5`, `src/tg_bot/menus.rs` has 41 full-store clones (20 read-only, 21 checked transaction/mutation paths) and 10 full `LiveTelemetry` clones. PR #110's stacked head `0235f4d` reduces the menu branch to 38 store clones and 9 live clones by projecting FPTN shortcut/prompt data and page-only node latencies. Keep the 21 checked transaction paths. The next high-value live-data candidate remains the six device flows: `collect_devices` consumes only `live.lan_devices`; clone only that vector under a short guard, release the guard before host discovery, then move it into the collector. Add deterministic fallback/registry-overlay tests. No numeric speedup is claimed.
- Keep route-explain snapshots complete: the engine path reads DNS/IPv6/firewall/TUN settings and outbound-source metadata.
- Keep protocol decoder extraction incremental, with explicit imports and golden tests per decoder family.
- Initial upstream-source check is recorded in `ARCHITECTURE.md`: official Rust `rmcp` is a candidate behind the existing MCP adapter only; `uhttpd-mod-ubus` is an OpenWrt-specific UBUS edge, not a replacement for LuCI/REST/MCP; OpenWrt 25.12 `apk mkpkg` is the reference APK packager. Next gate: exact protocol parity, feature-minimal `cargo tree`, cross-target builds and binary/RAM benchmarks. Retain the Tokio HTTP host and current regex implementation until alternatives demonstrate a net benefit.
- Do not claim a speedup from fewer clones alone. Use the same target device, binary/Core, configuration, edition, workload, warm-up and measurement window.

## P2 — cleanup and maintainability

- Delete only files proven unused across source references, generators, tests, packaging and runtime consumers.
- Preserve duplicate PO/POT paths consumed by separate frontend/LuCI packaging flows; preserve referenced screenshots, README images, generated Full/Light assets and platform_keenetic.rs.
- No additional source deletion is justified until the branch graph is reconciled. No broad cleanup or history rewrite.

## Acceptance gates

- Exact combined-head Full/Light Rust tests, rustfmt, Clippy, Pure-Rust dependency audit, MIPS atomic audit and required musl cross-compilation.
- Frontend tests/build and locale sync, ShellCheck, package-builder/service-hook tests, OpenWrt and Entware package checks.
- Exact-head ARMv6/ARMv7 and ARM64 package qualification; independently verify archive metadata, payload SHA-256, file modes and source-commit provenance.
- Regression/golden tests for URI parsing, generated Core JSON, REST/UBUS/MCP contracts, transactions, backup/rollback and restart recovery.
- Same-device before/after measurements for every quantitative performance claim.
- Read-only device version/provenance, RAM and flash checks before any deployment decision.

## Safety boundary

No Tachyon Core changes, router configuration changes, service interruption, merge, release, install, production deployment or package promotion without explicit authorization. Do not stop services to bypass SERVICE_RUNNING_HOLD. A green parent or sibling CI does not qualify a combined branch.

## 2026-12-04 19:25 UTC — #99 follow-up: eliminate redundant menu clone

### Current exact-head CI

- #99 current head: `5ed0ab88fccfab8834033b8f42725e22b6c0b204`.
- Run `47407906612`: ShellCheck/Packager SUCCESS; Frontend/Locale SUCCESS; Rust Check/Test/Pure-Rust Audit is running Clippy. Unit tests, cross-target checks and ARM package gate have not yet been reported.
- Run `47407602484` was cancelled after a newer commit was pushed; it is not a failed qualification.
- Previous run `47407046163` failed only `cargo fmt --all --check` after the compile break had been fixed. Formatting was corrected in commit `c3cc11f2e943ca8cf4e8699e836ca225a7bc8ba6`.
- Do not mark #99 qualified until run `47407906612` completes all required jobs on the exact current head.

### Additional source optimization

Commit `5ed0ab88fccfab8834033b8f42725e22b6c0b204` removes a redundant full `RouterStoreData` clone in Telegram `handle_sec_pick`. The path previously cloned the entire store only to build a tag-display snapshot. It now constructs `telemetry_tag_display_snapshot(&store)` while holding the existing read guard, releases the guard, then builds the map and resolves the label. No `await` occurs under the guard. This is a genuine copy reduction in that display-only path; no numeric runtime gain is claimed.

A source scan confirms the five old store-based telemetry helper references are gone from `src/tg_bot.rs`; the replacement `pub(crate)` snapshot helpers are present. Other full-store clones remain in `src/tg_bot/menus.rs`; inspected render and mutation paths consume broader store fields, so do not bulk-replace them without a field-level ownership audit.

### Branch integration remains blocked

Current comparisons (ahead/behind): #91→#99 = 38/103; #96→#99 = 43/120; #90→#99 = 43/80. #99 remains substantially diverged from current #91/#96. After exact-head CI, reconcile parent-first and review overlap in `src/store.rs`, `src/adguard_hosts.rs`, `src/tg_bot.rs` and `src/tg_bot/menus.rs`; then run combined exact-head CI. Keep #99 Draft.

No merge, release, package promotion, install, router/Tachyon Core/service change or deployment. Same-device A/B benchmarks remain outstanding; no numeric speedup is claimed.

## 2026-12-04 19:28 UTC — Telegram feature gate and menu clone inventory

### Latest #99 head and qualification

- Current exact head: `32f1d759fb2146004c9e9447049aac54cb45f1a4`.
- Run `47408638981`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit and MIPS32 atomic compatibility SUCCESS; musl cross-compilation is running; package steps pending.
- Previous run `47407906612` passed Frontend/Locale and ShellCheck/Packager, passed rustfmt, then failed Clippy because `telemetry_tag_display_snapshot` was compiled in Light even though all callers are behind `feature = "tg-bot"`.
- Commit `32f1d759fb2146004c9e9447049aac54cb45f1a4` adds `#[cfg(feature = "tg-bot")]` to the helper. This matches `src/main.rs`'s module gate, avoids a broad dead-code suppression and leaves the core telemetry snapshot path available to Light. Re-run all checks; do not infer success from the previous run.

### Read-only clone inventory

A source scan of `src/tg_bot/menus.rs` found 54 explicit `state.data.read().await.clone()` sites:

- 31 read-only snapshot bindings (`let d = ...`).
- 21 mutable transaction candidates (`let mut candidate = ...`).
- 2 device-view snapshot bindings (`let d_snap = ...`).

This is a classification inventory, not a deletion target. The 21 mutable candidates must retain checked-transaction and conflict semantics unless a proven field-level transaction replaces them. The 31 read-only sites should be assessed by fields actually consumed, whether the handler crosses an `await`, and whether a narrow immutable projection would be simpler than a full-store clone. The 2 device paths should be reviewed against `collect_devices` before designing a projection. Do not introduce one generic abstraction for all handlers or mass-replace clones.

### Current branch divergence

- #91→#99: 39/103.
- #96→#99: 44/120.
- #90→#99: 44/80.
These are ahead/behind counts. #99 remains diverged; reconcile parent-first with #91/#96 and run combined exact-head CI before promotion.

Next: finish run `47410531338`; then integrate #91/#96/#99 in dependency order. Only after the stack is coherent, use `render_main_menu` as the first low-risk projection candidate: it reads only locale, enabled/total counts for sections/sources/servers, and four live fields (`core_version`, `core_running`, `core_uptime_secs`, `active_connections`). Replace full clones with local scalar/count projections, preserve the existing sequential store→live read order, and keep locks out of host-info/CPU work; benchmark on the same device before claiming a gain. No same-device benchmark has been run and no numeric performance gain is claimed. No merge, release, package promotion, install or deployment.

## 2026-12-04 19:29 UTC — CI progress correction for #99

Current exact head remains `32f1d759fb2146004c9e9447049aac54cb45f1a4`, run `47408638981`: formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust/musl dependency audit and MIPS32 atomics PASS; musl cross-compilation is running; frontend artifact download and ARMv6/ARMv7 package build are pending. The PR remains Draft and unqualified.


## 2026-12-04 19:33 UTC — Telegram snapshot integration and qualification checkpoint

### Current exact-head evidence

- #90 CLI snapshot / JSON-copy and lock-scope reduction: head `b0d79e07132e3f937ca3cffb9f388db954648e53`, run `47400565214`, 4/4 SUCCESS including ARM64 package.
- #91 AdGuard/Smart Detect snapshots: head `a94878361b84fc7bdbdaf034598db48d64acafb6`, run `47400725982`, 4/4 SUCCESS including ARM64 package.
- #96 Telegram Observer/AI Doctor snapshots: head `152bf7fe77f32b03e183742ec966da9914937da5`, run `47400831544`, 4/4 SUCCESS including ARM64 package.
- #99 current head `32f1d759fb2146004c9e9447049aac54cb45f1a4`; run `47408638981`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy Full/Light, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit and MIPS32 atomic compatibility PASS. Musl cross-compilation and frontend artifact download PASS; ARMv6/ARMv7 package build is in progress. Keep Draft until the package job completes and the exact-head run concludes.
- #100 remains 4/4 SUCCESS on its recorded head `ab107d3fbc969070fc43e66385296146f1a6720d` (run `47392969543`); parent reconciliation remains required.
- #103 remains 4/4 SUCCESS on its recorded head `78dd19baf37f24f6ba7e03fc9c9817c25d0dda90` (run `47398290924`).

### PR #99 integration correction

- The earlier head `619fed312c6cdd62a82f7503ccca2692e3d3053c` failed Clippy compilation in run `47402215434`: five Telegram observer call sites referenced removed full-store helper functions.
- Current source uses `telemetry_tag_display_snapshot`, `build_telemetry_tag_display_map_from_snapshot` and `resolve_telemetry_tag_display_name_from_snapshot` in both observer paths. The snapshot is display-only and excludes AdGuard inline-rule inputs.
- Commit `32f1d759fb2146004c9e9447049aac54cb45f1a4` gates the snapshot constructor behind the existing `tg-bot` feature, matching `Cargo.toml` and `main.rs`.
- Current branch comparisons (ahead/behind): #91→#99 = 39/103; #96→#99 = 44/120; #90→#99 = 44/80. The branch remains divergent from its intended parents; green sibling runs do not qualify the combined branch.
- Correct the PR description to match its five-file scope before review. Do not mark Ready or promote until parent-first reconciliation and combined exact-head CI pass.

### Parser branch #87

- Current head `78aad7cced35eed4a287b866cde4dc190d229ad4` is seven commits beyond code-bearing commit `eeb4a4611a07782162aaa94b46ceb56316a15b14`. The delta includes a CI rerun-safety change in `.github/workflows/ci.yml` and generated PO/POT metadata.
- Previous run `47381880033` was cancelled during package qualification; no current-head run was found. Keep #87 unqualified until the workflow change and package gates are verified on the exact head.

### Next execution order

1. Finish exact-head run `47410531338` on #99 head `3c3077310a57fc2d571273f340f3863244c788b1`; verify unit tests, musl cross-compilation and ARMv6/ARMv7 package qualification.
2. Add targeted behavior tests for the new `/sources` and `/servers` page projections, then rerun exact-head CI. Do not rely on compile-only coverage for the DTO mapping.
3. Integrate #91 and #96 on the qualified #90 base and run combined Full/Light CI.
4. Reconcile #99 against that combined parent with minimal conflict resolution; preserve the tag-display-only snapshot boundary and the page-scoped source/server projections.
5. Re-run #87 on its exact current head, including the updated CI rerun-safety path.
6. Keep new optimization branches frozen until the active DAG is reconciled. No merge, release, install, package promotion or deployment.

## 2026-12-04 19:36 UTC — #99 exact-head package qualification progress

- Exact PR #99 head: `32f1d759fb2146004c9e9447049aac54cb45f1a4`; run `47408638981`.
- PASS: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 atomic compatibility, musl cross-compilation and frontend artifact download.
- In progress: real ARMv6/ARMv7 release binary build and package. No completed package artifact has been qualified yet; no ARM64 package job has been reported for this push run.
- Keep #99 Draft. Exact-head code checks are strong, but the package gate is not complete and the branch remains diverged from current #91/#96.
- Current comparisons (ahead/behind): #91→#99 = 39/103; #96→#99 = 44/120; #90→#99 = 44/80. Reconcile parent-first and run combined-head CI before promotion.
- The PR description was corrected to reflect its five-file diff, the Telegram node-selection clone removal, the Light-only feature gate and current CI evidence.
- No merge, release, package promotion, install, router/Tachyon Core/service change or deployment.

## 2026-12-04 — Telegram list projection optimization and cleanup qualification

### New source change

Commit `3c3077310a57fc2d571273f340f3863244c788b1` replaces two full `RouterStoreData` clones in `src/tg_bot/menus.rs`:

- `render_servers_list`: builds `InboundServerListEntry` for only the visible page, retaining ID, enabled state, label, protocol, port and client count.
- `render_sources_list`: builds `OutboundSourceListEntry` for only the visible page, retaining ID, enabled state, display name/type, node count and traffic quota counters. It no longer clones cached proxy nodes, proxy links, subscription configuration or unrelated store state for this menu.

Both handlers calculate summary counts and build detached, page-sized projections inside a short read-lock scope; formatting and keyboard construction happen after the guard is released. No await occurs while holding the read guard. Existing text, fallback labels, pagination, node-count selection, quota arithmetic and callbacks are preserved.

### Exact-head qualification

- Current #99 head: `3c3077310a57fc2d571273f340f3863244c788b1`.
- Run `47410531338`: ShellCheck/Packager SUCCESS; Frontend/Locale SUCCESS; Rust Check/Test/Pure-Rust Audit running at last inspection. ARMv6/ARMv7 package gate is downstream and not yet qualified.
- Previous run `47408638981` on parent head `32f1d75` passed Frontend, ShellCheck, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit, MIPS32 atomics and musl target checks; it was cancelled during the ARM package step when the new source commit was pushed. It is not a full successful qualification.

### Clone inventory after this commit

A source scan now finds 52 explicit `state.data.read().await.clone()` sites in `src/tg_bot/menus.rs`, down from 54:

| Class | Remaining |
|---|---:|
| Read-only snapshots | 29 |
| Mutable transaction candidates | 21 |
| Device-view snapshots | 2 |
| Total | 52 |

This is a structural inventory, not a speedup measurement. Continue by auditing simple read-only menus such as parental-profile and section lists. Do not remove or weaken the 21 mutable candidate/checked-transaction paths without preserving concurrency semantics. The two device paths require field-use analysis of `collect_devices`. Before adding another projection, add targeted behavior tests for the two changed list renderers: `/sources` and `/servers` can be exercised through the existing `dispatch_text_message` route. Cover empty state, pagination, whitespace-label fallback, source node-count fallback/quota arithmetic, and server protocol/port/client count; the current test file has no direct coverage of these renderers.

### Cleanup status

- PR #82 removes only the orphan `assets/readme/divider_stream.svg` and stale `fe-app-tachyon/.env.example`. Exact-head run `47390790507` passed all four jobs, including qualified ARM64 package. PR remains Draft and stacked on the earlier cleanup/locale branch; do not merge it out of dependency order.
- PR #83 removes only `tmp_msg.txt`. Its content is transferred into PR #103's implementation and regression tests; keep the deletion coordinated with #103.
- PR #103 current head `78dd19b` had exact-head run `47398290924` pass 4/4. It remains Draft and stacked on #82.

### Integration gate

Current ahead/behind comparisons: #91→#99 = 40/103; #96→#99 = 45/120; #90→#99 = 45/80. Reconcile #99 parent-first with #91/#96 and run combined exact-head CI before promotion. No merge, release, package promotion, install, router/Core/service change or deployment. No numeric performance improvement is claimed; benchmark on identical target hardware after integration.

## 2026-12-04 — exact-head CI progress refresh

Current #99 head remains `3c3077310a57fc2d571273f340f3863244c788b1`, run `47410531338`. ShellCheck/Packager and Frontend/Locale passed. In Rust Check/Test/Pure-Rust Audit, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit and MIPS32 atomic compatibility have passed. Musl cross-compilation target check is running; frontend artifact download and ARMv6/ARMv7 package qualification have not yet started/completed. Do not mark the exact head fully qualified until the remaining steps and package gate pass.
\n## 2026-12-04 19:46 UTC — combined stack and remaining live clones\n\n- PR #104 was a temporary qualification bridge from #96 to #91. Its synthetic merge commit `253032fbdacc70ab12dbe6ed0c033445e6a90250` was preserved on branch `qualification/product-upstream-snapshot-stack-20261204`; PR #104 was closed as superseded to avoid duplicate PR churn.\n- PR #105 now tracks the combined #91+#96 stack on top of #90. It is Draft and mergeable. Push run `47411287623` is active; ShellCheck/Packager passed and Frontend/Locale is uploading the generated frontend candidate. Rust and package checks have not yet completed.\n- PR #99 current head `3c3077310a57fc2d571273f340f3863244c788b1`, run `47410531338`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy and unit tests passed; musl cross-compilation is running. ARMv6/ARMv7 and ARM64 package gates are pending.\n- Static scan of `src/tg_bot/menus.rs` at `3c30773`: 52 full-store clone sites (29 read-only, 21 mutable candidates, 2 device transaction snapshots) and 12 full LiveTelemetry clones. Six device handlers use `collect_devices`, which consumes only `LiveTelemetry.lan_devices`; this is the next safe live-snapshot optimization after the active stack passes.\n- No new source file deletion is justified. `tmp_msg.txt` is absent from the Rust integration tree; do not transplant its legacy-main deletion. The orphan divider asset remains tracked on the integration baseline and is already addressed by the safe cleanup PR path.\n- No merge, release, package promotion, install, router/Core/service change or deployment.\n

## 2026-12-04 — ARM package gate progress

Run `47410531338` on exact head `3c3077310a57fc2d571273f340f3863244c788b1`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit, MIPS32 atomic check, musl cross-target check and frontend artifact download have all passed. Real ARMv6/ARMv7 release package build is running. Do not mark the exact head fully qualified until this final package step and the overall Rust job complete successfully.


## 2026-12-04 19:43 UTC — #99 menu projection and cleanup checkpoint

- Current #99 head: `3c3077310a57fc2d571273f340f3863244c788b1`; exact-head push run `47410531338`.
- PASS so far: ShellCheck/Packager and Frontend/Locale. Rust unit tests are running; service-probe, Pure-Rust dependency audit, MIPS32 atomics, musl cross-compilation and ARM package steps remain pending. The prior run `47408638981` was cancelled after the branch advanced; do not carry its results forward.
- Commit `3c30773` adds page-bounded projections for `render_sources_list` and `render_servers_list`, replacing full-store clones with `OutboundSourceListEntry` and `InboundServerListEntry`.
- Exact source inventory: 52 direct full-store clones remain in `src/tg_bot/menus.rs`: 29 read-only snapshots, 21 checked mutation candidates, 2 device-view snapshots. Preserve all 21 mutation candidates until a proven transactional replacement exists.
- Branch divergence now: #91→#99 = 40/103, #96→#99 = 45/120, #90→#99 = 45/80 (ahead/behind). #99 remains diverged and Draft; parent-first reconciliation plus combined exact-head CI is still required.
- Additional low-risk candidates identified for source-level review: `render_main_menu`, `render_system_status`, `render_sections_list`, `render_section_modes`, `render_section_desyncs`, `render_section_conditions`, `render_section_lists`, `render_parental_list`, `render_guest_view`, `render_schedules_list`. In `render_sections_list`, the current count-only calls allocate temporary vectors and use linear duplicate checks; a borrowed-set count can avoid those allocations while preserving case-sensitive trimmed uniqueness.
- Cleanup review: PR #82 deletes only `assets/readme/divider_stream.svg` and `fe-app-tachyon/.env.example`; exact-head run `47390790507` passed 4/4 including ARM64 package. PR #83 is a standalone `tmp_msg.txt` deletion against `main`; the file is absent from the current cleanup/optimization stack. Do not duplicate the deletion in the stacked branch.
- All remaining `assets/readme/*.svg` candidates are referenced by `README.md` and/or `README.en.md`; retain them. Generated LuCI assets and mirrored locale files are build/package inputs, not disposable duplicates.
- Local cleanup remains blocked: the VPN archival helper returned `CURRENT_MANIFEST_HOLD`; the registered local source root is `CANDIDATE_ROOT_REVIEW_REQUIRED`, not a confirmed Tachyon worktree. No local files were deleted, reset or cleaned.
- Next: finish run `47410531338`; then apply a focused, bounded read-only menu projection batch on the same qualification branch, rerun exact-head CI, and only then continue branch reconciliation. No numeric speedup is claimed without matched-device benchmarks.

 
## 2026-12-04 19:50 UTC — Telegram parental-list projection follow-up

- Opened Draft PR #106, branch `perf/telegram-parental-list-projection-20261204`, exact head `a8240012d43b52f8d4465fd48c4faf32c369ebdb`, based on PR #99 exact head `3c3077310a57fc2d571273f340f3863244c788b1`. PR #106 is mergeable against that parent and must remain stacked; no independent merge.
- `render_parental_list` now builds a page-sized `ParentalListEntry` projection containing only ID, enabled state, trimmed label, device-IP count, quota values, SafeSearch and DoH flags. It no longer clones all `RouterStoreData` or the nested device/policy vectors for every profile.
- Existing locale, enabled/total counts, empty-state text, label fallback, quota formatting, status badges, pagination and callback payloads are preserved. Added a focused async regression test for page boundaries and displayed output.
- PR #106 has no automatic CI under current triggers: its head branch uses `perf/*` (not in the push filter) and its base is #99's qualification branch (not in the `pull_request` filter). The workflow exposes `workflow_dispatch`; trigger `gh workflow run CI --repo Joka-kun/tachyon --ref perf/telegram-parental-list-projection-20261204`, or move the branch into the qualification naming/trigger policy. Do not mark qualified until formatting, Clippy, tests and target/package gates pass.
- Parent PR #99 head remains `3c3077310a57fc2d571273f340f3863244c788b1`, run `47410531338`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl audit, MIPS32 atomic check, musl cross-compilation and frontend artifact download PASS; ARMv6/ARMv7 package build is still running.
- Branch comparisons (ahead/behind): #91→#99 = 40/103; #96→#99 = 45/120; #90→#99 = 45/80. Keep the parent-first reconciliation gate; no merge, release, install or deployment.
- Cleanup remains conservative: PR #82 removes two previously verified orphan/stale files and has 4/4 exact-head CI PASS; PR #83's `tmp_msg.txt` deletion remains coordinated with PR #103. No additional file deletion was made in this iteration.


## 2026-12-04 19:54 UTC — Telegram menu clone reduction and lock review

- PR #99 current head `d07f715a17cdc7d3370bbc7f136144d4300256b9`; exact-head push run `47412547664` is active. ShellCheck/Packager passed; Frontend/Locale is running; Rust and package gates have not yet completed.
- The latest menu refactor reduces direct full-store clones from 52 to 44. Remaining exact inventory: 21 read-only snapshots, 21 checked mutation candidates, 2 device-view snapshots.
- The new read-only reductions cover main/system status, section modes/desync/conditions/lists, source-delete confirmation and ping-all locale lookup.
- Review blocker: the missing-section fallback in `render_section_modes`, `render_section_desyncs`, `render_section_conditions` and `render_section_lists` executes `render_sections_list(...).await` inside the block holding `state.data.read()`. Move the lookup into an `Option` snapshot, leave the guard scope, then await the fallback. This avoids holding a read guard over an await and prevents writer-preferring RwLock re-entrancy stalls.
- `render_section_conditions` currently copies row DTOs for all linked conditions before pagination; next refinement should paginate borrowed condition references first and copy only the current page.
- Keep #99 Draft; do not promote based on sibling checks or prior cancelled runs. No new source commit is being published while the current exact-head workflow is active.


## 2026-12-04 19:56 UTC — page DTO consolidation

- #99 current head `14544270e49d58af00ac27882eb585cbca025860`; exact-head push run `47413263277` is active. ShellCheck/Packager passed; Frontend/Locale is running; Rust and package gates are pending.
- The latest commit centralizes page projections with `From<&InboundServer>`, `From<&OutboundSource>` and `From<&ParentalProfile>`, plus local display/quota helpers. `render_parental_list` now copies only the current page. Focused projection tests were added for all three DTOs.
- Remaining direct full-store clones: 43 = 20 read-only snapshots, 21 checked mutation candidates, 2 device-view snapshots.
- Commit `52e8594` moved four missing-section fallbacks outside read-guard scopes. The lock-scope blocker is addressed; `render_section_conditions` still copies all linked condition DTOs before pagination and should be bounded to the current page.
- Previous exact-head run `47412547664` failed only at rustfmt before Clippy/tests; `47413079113` was cancelled after the lock-scope correction. The current head requires its own completed run.
- Next: complete current-head CI, then continue with page-bounded server-client and selected-server projections; preserve all checked mutation candidates and device snapshots.

 
## 2026-12-04 19:58 UTC — repository cleanup audit and concurrent section projection review

- Recursive Git tree audit at PR #99 head `3c3077310a57fc2d571273f340f3863244c788b1`: 632 tracked files; tree response complete (not truncated). No obvious tracked `tmp`, backup, `.bak`, `.orig`, swap or generated build-output files were found by filename scan. No new file was deleted.
- Two apparently duplicated translation pairs are byte-identical by blob SHA, but they are intentional generated mirrors: `fe-app-tachyon/distribute-locales.js` copies `fe-app-tachyon/locales/tachyon.pot` and language `.po` files into `luci-app-tachyon/po`; `.github/workflows/ci.yml` runs `locales:actualize` and explicitly stages all four source/target paths. Do not remove these duplicates without changing the generation/package contract.
- `fe-app-tachyon/src/helpers/copyToClipboard.ts` is not exported from the helpers barrel, but the available code-search index did not establish absence of direct imports. It is not safe to delete based on that evidence; leave it pending a complete import-graph scan.
- PR #99 head has advanced to `a3bc7f1a04c1a285ad9d4ce7c7a0d648fffdbd01`. It includes a broader section-page projection and borrowed unique-value counters. Static review found a stale reference to removed variable `d` plus duplicate tag-snapshot/map construction in `render_sections_list`; this is a likely compile blocker and must be removed after the active frontend job reaches a stable point.
- The parental list projection and projection regression tests were independently added to PR #99 by commit `14544270e49d58af00ac27882eb585cbca025860`; the duplicate follow-up PRs #106/#108/#109 were closed without merge to avoid duplicated code. PR #107 remains a separate store-boundary refactor; do not assume it is integrated.
- Current exact-head CI run `47413538330` on `a3bc7f1`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust job has not yet started. No merge, release, install or deployment.


## 2026-12-04 20:00 UTC — section-list projection and compile review

- #99 current head `83fe722cce05bd297f8c5ab108d457b53dfff235`; exact-head run `47413817238` is active. ShellCheck/Packager PASS; Frontend/Locale running; Rust/package gates pending.
- Direct full-store clones now total 41: 18 read-only, 21 checked mutation candidates, 2 device-view snapshots.
- `render_sections_list` now uses a page-bounded `RoutingSectionListEntry` and a detached tag-display snapshot. New `count_section_lists` / `count_section_domains` use borrowed `HashSet<&str>` entries, avoiding temporary `Vec<String>` allocations and quadratic `contains` checks for count-only display.
- Added parity tests comparing borrowed counts against the existing ordered collectors, including trimmed and case-sensitive duplicate behavior.
- Review blocker on current head: `render_section_nodes` still calls tag-display resolution using `tag_snapshot` and `tag_map`, but their declarations were removed by the latest commit. Restore them or complete the intended replacement before Rust CI can pass.
- The previous four nested fallback awaits have been moved outside the read-guard scopes. `render_section_conditions` still copies all linked condition entries before pagination; bound it to the visible page.
- Keep #99 Draft; no promotion until exact-head CI is green and the unresolved snapshot references are corrected.

## 2026-12-04 — continued Telegram read-path projection audit

### Source changes now present on PR #99

- `d07f715`: narrows main-menu and system-status reads to displayed scalar fields; narrows section mode/desync/condition/list views and source-delete confirmation; uses current locale lookup after ping instead of cloning the full store.
- `52e8594`: moves missing-section fallback awaits outside the `state.data` read-lock scopes in four renderers.
- `1454427`: replaces the parental-profile list full-store clone with a six-row `ParentalProfileListEntry` projection; adds regression tests for server/source/parental display projections.
- `f4136ce`: replaces the schedule list full-store clone with a six-row `ScheduleListEntry` projection; preserves blank-label/action/time defaults and comma-joined days; adds a regression test.
- `a3bc7f1`: projects the routing-section list and computes list/domain counts with borrowed `HashSet<&str>` values instead of allocating complete `Vec<String>` results for counts; adds parity tests against the existing ordered collectors.
- `84d54b3`, `83fe722`, `791fe8f`: reconcile stale snapshot references and retain the telemetry tag map required by section-node rendering.
- `6e42d8a`: applies rustfmt to the changed menu code.

### Current inventory and qualification

On source head `6e42d8ace13ec452731fe065724dcb588e6eca5d`, `src/tg_bot/menus.rs` contains 41 explicit full `state.data.read().await.clone()` sites: 18 read-only, 21 mutable candidate/transaction paths and 2 device transaction snapshots. There are 10 full `LiveTelemetry` clone sites. These counts are structural inventories, not measured performance gains. Do not remove the 21 checked transaction candidates or 2 device snapshots without a concurrency-preserving redesign.

Exact-head push run `47414241455` is active. ShellCheck/Packager and Frontend/Locale are still running at last inspection; Rust, cross-target and package qualification are not yet confirmed for this head. Earlier exact-head runs were cancelled when the branch advanced. Only a completed run on the final head qualifies it.

### Next safe candidates

1. `render_guest_view`: it currently clones the full store to read locale and a handful of guest-mode scalar settings plus two collection lengths. Replace with a narrow detached scalar snapshot.
2. `render_server_clients`: copy only the server label/ID and the visible page of client display fields, not the complete inbound server configuration and credentials.
3. `render_section_nodes`: separate the routing data needed for outbound resolution from the latency map needed for display; preserve live Core status and current-node selection semantics.
4. Continue reviewing read-only snapshots, then measure allocations/RSS/lock hold time and latency on the same target hardware.

### Cleanup boundary

PR #82 still contains only the two verified orphan/stale files and its exact-head run `47390790507` passed 4/4 including qualified ARM64 package. It remains Draft/stacked. Keep `tmp_msg.txt` removal coordinated with PR #103's transferred implementation/tests. No additional file deletion without reference/build/runtime evidence.


## 2026-12-04 20:02 UTC — exact-head formatting correction

- PR #99 current head: `6e42d8ace13ec452731fe065724dcb588e6eca5d`; exact-head push run `47414241455` is active.
- The latest commit applies the rustfmt changes previously reported by run `47412547664` and fixes the formatting diff in main-menu counts and section-mode marker formatting.
- Current source inventory remains 41 direct full-store clones: 18 read-only, 21 checked mutation candidates, 2 device-view snapshots.
- The transient missing `tag_snapshot`/`tag_map` declarations in `render_section_nodes` were restored before this head. Current exact-head compile/test qualification is still pending.
- ShellCheck/Packager PASS; Frontend/Locale is running; Rust and ARM package gates have not yet completed.
- Current divergence (ahead/behind): #91→#99 = 49/103; #96→#99 = 54/120; #90→#99 = 54/80.

 
## 2026-12-04 20:02 UTC — section projection fixes and next safe read paths

- The transient section-list defects found in the prior static review have been corrected in the parent branch: commit `84d54b314421598d936c71b82207e783fc54136a` removes the stale full-store reference from `render_sections_list`; commit `791fe8f2548281c9e22330c44c72465137d6119c` restores the required telemetry tag snapshot/map in `render_section_nodes`; commit `6e42d8ace13ec452731fe065724dcb588e6eca5d` applies rustfmt.
- Current PR #99 exact head: `6e42d8ace13ec452731fe065724dcb588e6eca5d`, run `47414241455`. ShellCheck/Packager and Frontend/Locale PASS; Rust toolchain setup is in progress. Do not claim Rust or package qualification yet.
- Clone inventory at the preceding source head `791fe8f`: 41 explicit full-store clones remain in `menus.rs` (30 mutation/transaction candidates, 9 read-only candidates, 2 device-view snapshots) and 10 full `LiveTelemetry` clones. Re-scan after the current stack stabilizes; this is a source inventory, not a runtime benchmark.
- Next low-risk read-only candidates after exact-head CI: `handle_fptn_shortcut` (needs locale and optional section/source IDs), `prompt_section_input` (locale and one section label), and `prompt_source_fptn_input` (locale and one source label). Replace full-store clones with scalar/string snapshots; preserve section-before-source priority, label fallback and prompt callbacks.
- A separate candidate is `render_section_nodes`: it clones all of `LiveTelemetry` but uses only `core_running` and visible-page node latencies. A narrow live projection can remove that clone; retain the store snapshot for now because `resolve_section_outbounds` calls `compile_core_config` and reads outbound-source configuration.
- Do not touch the 30 mutation/transaction candidates until stale-write semantics and generation checks are addressed. No new file deletions; generated locale mirrors are required by the CI contract.


## 2026-12-04 20:03 UTC — parent stack and next bounded projections

- PR #99 exact head remains `6e42d8ace13ec452731fe065724dcb588e6eca5d`; push run `47414241455` is active. ShellCheck/Packager PASS; Frontend/Locale is running; Rust, cross-target and package gates have not yet reported for this head.
- PR #105 combined #91+#96 stack head `253032fbdacc70ab12dbe6ed0c033445e6a90250`, run `47411287623`: ShellCheck/Packager, Frontend/Locale and Rust Check/Test/Pure-Rust Audit PASS; native ARM64 package build is running. Keep Draft until package provenance completes.
- PR #99 is 49 commits ahead / 144 behind the combined #105 head, with common base `d38745b`. Do not merge the independent branches directly; reconcile #99 onto the qualified #105 stack after both exact-head package gates pass.
- Current Telegram menu inventory: 41 full-store clones (18 read-only, 21 checked mutation candidates, 2 device-view snapshots) and 10 full LiveTelemetry clones. Preserve all checked candidates and device transaction snapshots.
- Next low-risk targets after current CI: page-bound `render_server_clients`; page-bound linked rows in `render_section_conditions`; narrow `render_guest_view` scalar snapshot; then separate routing state from the latency map in `render_section_nodes`. Review the existing `diagnose_bot_connection` lock lifetime before further observer work.
- Recursive tree audit at the current branch family found 632 tracked blobs and no additional obvious temporary/backup/build-output files. The known cleanup stack remains the only supported deletion path; no new file deletion.
- No numeric runtime gain is claimed without matched-device benchmarks. No merge, release, package promotion, install, router/Core/service change or deployment.


## 2026-12-04 20:05 UTC — current stacked qualification checkpoint

- PR #99 head `6e42d8ace13ec452731fe065724dcb588e6eca5d`, run `47414241455`: ShellCheck/Packager PASS; Frontend/Locale running; Rust/package pending. Current divergence: #91→#99 49/103, #96→#99 54/120, #90→#99 54/80.
- PR #105 combined #91+#96 stack head `253032fbdacc70ab12dbe6ed0c033445e6a90250`, run `47411287623`: ShellCheck, Frontend, Rust and tests passed; qualified ARM64 package job is running. Keep Draft until package provenance completes.
- PR #107 head `8ba3e828738c57c55a919a41366c243086016fa3` is based on current #99 head (2/0). Run `47414301496`: ShellCheck/Packager PASS; Frontend running; Rust/package pending. Commit `a97c80c` fixed the prior formatting-only failure.
- PRs #106/#108/#109 are closed as superseded; parental-profile projection and tests are already in #99. No duplicate projection PR should be reopened.
- No merge, release, package promotion, install, router/Core/service change or deployment. No numeric speedup is claimed without matched-device benchmarks.

## 2026-12-04 — rustfmt correction and renewed exact-head CI

- Source head is now `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`.
- Run `47414241455` on prior head `6e42d8a` failed at `cargo fmt --check` only. The log identified formatting differences in the newly added projection/count helpers; no Rust compile/test failure was reached in that run.
- Commits `41507eb` and `33e61a5` applied the rustfmt changes shown by the CI diff, including the remaining second borrowed-count `if let` and test-module spacing.
- New exact-head run `47414967746`: ShellCheck/Packager PASS; Frontend/Locale running at last inspection; Rust, cross-target and package gates pending. Do not treat the previous cancelled/format-failed runs as qualification.
- Parent-stack comparisons at this head: #91 → #99 = 51/103; #96 → #99 = 56/120; #90 → #99 = 56/80. Reconcile parent-first; no merge or promotion.


## 2026-12-04 20:06 UTC — repository cleanup inventory and next architecture phase

- Current #99 head: `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`; exact-head run `47414967746` is active. ShellCheck/Packager PASS; Frontend/Locale running; Rust/package gates pending.
- Telegram menu clone inventory remains 41: 18 read-only, 21 checked mutation candidates, 2 device-view snapshots.
- Tracked-tree scan: 632 blobs; no remaining `.tmp`, `.bak`, `.orig`, `.old`, `.log`, editor swap, or `tmp_*` artifacts were found. The only `.txt` file is `requirements-docs.txt`, which is explicitly installed by the MkDocs CI workflow and must be retained.
- All remaining `assets/readme/*.svg` files are referenced by README assets; generated LuCI frontend bundles and mirrored locale catalogs remain package/build inputs.
- Architecture-wide follow-up task created: `hl4252bdf-ngoc` — audit full-store clone hot paths beyond Telegram menus. It depends on the current telemetry integration and Telegram clone audit tasks. Initial read-only candidates include API route tracing, Ubus diagnostic/config payloads, AI Doctor/leak probes, Telegram observer and Telegram ops menus. Transactional candidate clones are excluded until their invariants are traced.
- No new file deletion or local cleanup was performed. Local archival remains blocked by `CURRENT_MANIFEST_HOLD` and canonical-root review.


## 2026-12-04 20:06 UTC — combined parent qualification complete

- PR #105 combined #91+#96 stack head `253032fbdacc70ab12dbe6ed0c033445e6a90250`, exact push run `47411287623`: 4/4 jobs PASS, including Rust Full/Light, tests, Pure-Rust/MIPS/musl, ARMv6/ARMv7 and native ARM64 package qualification.
- ARM64 artifact `15883471864` passed source-identity, APK/IPK binary equality, ELF AArch64/static checks, SHA256SUMS and exact package/source binding. PR #105 remains Draft/unmerged; no package was promoted or installed.
- PR #99 current source head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746`: ShellCheck/Packager PASS; Frontend/Locale running; Rust and package gates pending. Previous run `47414241455` on `6e42d8a` failed only rustfmt; commits `41507eb` and `33e61a5` apply formatter output.
- #99 remains 49 commits ahead / 144 behind #105 from common base `d38745b`. Wait for #99 exact-head package gates, then rebase onto #105 and resolve overlapping files with minimal hunks. Run combined exact-head CI after rebase.
- No new file deletion. Preserve the verified cleanup stack; no unreferenced generated or translation file is to be removed.

 
## 2026-12-04 20:06 UTC — rustfmt gate and latest exact-head run

- Run `47414241455` on `6e42d8a` reached Frontend/Locale PASS and ShellCheck/Packager PASS but failed at `cargo fmt --all --check`; Clippy, tests and package gates were skipped.
- Commit `41507eb1037a75fd47a3829df2d2b1c1524ee735` applied the main rustfmt output; commit `33e61a5d2216928c8a23617a5a1142f6dcdb5e55` finished the remaining `count_section_domains` wrapping and removed one extra blank line between test modules.
- Latest exact head is `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust job not yet reported. Wait for the new exact-head formatting/Clippy/test/package results.
- PR #107's earlier run `47414301496` failed at rustfmt on its base `6e42d8a`; it is not evidence of a semantic failure in the geo/sync extraction. Rebase/requalify it on the latest PR #99 head before integration.


## 2026-12-04 20:08 UTC — current execution checkpoint

- **PR #105 combined parent stack:** exact head `253032fbdacc70ab12dbe6ed0c033445e6a90250`, run `47411287623` is 4/4 SUCCESS, including qualified ARM64 package and artifact provenance. It remains Draft/unmerged.
- **PR #99 telemetry/read-path optimization:** exact head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746`: ShellCheck/Packager PASS, Frontend/Locale PASS, Rust Clippy in progress. Unit tests, cross-target and package gates are not yet confirmed on this head. Current menu inventory remains 41 full-store clones (18 read-only, 21 checked mutation candidates, 2 device-view snapshots).
- **PR #107 dependency-boundary extraction:** branch head `8ba3e828738c57c55a919a41366c243086016fa3`, still based on old #99 head `6e42d8a`. Run `47414301496` failed only at rustfmt in parent `tg_bot/menus.rs`; it did not reach Clippy/tests. Parent #99 is now `33e61a5`; rebase #107 to that head and rerun before judging the extraction.
- **Cleanup:** PR #82's exact head `08bd414` passed 4/4 including ARM64; its two deletions are inherited by the #90/#105 qualification stack. No additional safe orphan file has been identified; do not duplicate deletions.
- **Execution order:** finish #99 exact-head CI; rebase/requalify #107; then qualify #99 on top of #105 and run a combined exact-head workflow. Do not merge or promote any PR during qualification.
- No router/Core/service change, package install, release, promotion or deployment. No numeric speedup claim without matched-device benchmarks.

## 2026-12-04 20:08 UTC — cleanup and frontend performance audit

- Exact PR #99 source tree scan at `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`: 632 tracked blobs, complete (not truncated), zero empty files, no tracked `target/`, `node_modules/`, `dist/`, `build/`, `coverage/`, backup, temp, editor-swap or log artifacts. No safe deletion candidate was found.
- The only identical-blob groups are intentional locale mirrors: `fe-app-tachyon/locales/tachyon.pot` ↔ `luci-app-tachyon/po/templates/tachyon.pot`, and `fe-app-tachyon/locales/tachyon.ru.po` ↔ `luci-app-tachyon/po/ru/tachyon.po`. `distribute-locales.js` and the Node locale-sync check maintain them; do not delete either package copy.
- Generated LuCI `main.js` is 2,188,676 bytes. `build-views.js` currently enables whitespace minification but disables syntax and identifier minification. Add a controlled build experiment only after #99 CI: compare output bytes and actual LuCI load/parse behavior; do not enable identifier minification blindly because the generated-view validation checks the `_tr` helper.
- Largest source modules: `config_gen.rs` 1,473,417 bytes, `ubus_bridge.rs` 920,110 bytes, `store.rs` 655,146 bytes and `fe-app-tachyon/src/views/section.ts` 684,974 bytes. Treat these as focused boundary/refactor candidates, not a reason for broad mechanical file splitting.
- PR #105 (combined #91+#96 on #90) was re-verified at head `253032fbdacc70ab12dbe6ed0c033445e6a90250`: exact run `47411287623`, 4/4 PASS including native ARM64 package qualification. It remains Draft/unmerged and its artifact is not promoted or installed.
- PR #99 remains Draft at head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`; exact run `47414967746`: ShellCheck/Packager and Frontend/Locale PASS, Rust qualification running. Comparison with #105: 51 ahead / 144 behind from common base `d38745b49600e9b88c718caaaae4d6425ba86c6a`. Wait for #99 exact-head package gates, then rebase onto #105, resolve only overlapping hunks and run combined exact-head CI.
- No tracked files were deleted. No runtime, router, Core, package promotion or deployment action.


## 2026-12-04 20:09 UTC — current #99 workflow progress

- Exact current head remains `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`; run `47414967746`.
- PASS: ShellCheck/Packager and Frontend/Locale. Rust job is in progress at Clippy; unit tests, service-probe, Pure-Rust/musl, MIPS and package steps have not yet completed.
- The previous rustfmt failure is corrected on this head; the formatting step passed before Clippy started.
- Keep #99 Draft until the entire exact-head workflow completes and the combined parent branch is reconciled.


## 2026-12-04 20:10 UTC — PR #107 rebased and CI restarted

- PR #99 remains at `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746`: ShellCheck/Packager and Frontend/Locale PASS; Clippy PASS; unit tests are running. Cross-target and package gates remain pending.
- PR #107 is now rebased onto that exact parent. New head `21e569c4ff789d5a5fef00e28df14fb91b6c169a`; run `47415696712` is active. Frontend and ShellCheck jobs are running; Rust and package gates have not yet started.
- This rebase incorporates the parent's rustfmt corrections, so the prior PR #107 formatting failure on old parent `6e42d8a` is superseded. Only the new exact-head run can qualify it.
- PR #105 combined #91+#96 remains 4/4 green at `253032f`, including ARM64 package provenance.
- Next: finish #99 and #107 exact-head runs; create a draft integration qualification of #99 on #105, then add #107 and run CI on the final combined tree. No merge or promotion.

 
## 2026-12-04 20:10 UTC — PR #110: narrow remaining Telegram read snapshots

- Opened Draft PR #110: https://github.com/Joka-kun/tachyon/pull/110, branch qualification/product-upstream-telegram-read-snapshots-20261204, head 0235f4d80acebfbbc0da23b1fba63b70fc44c35b, based on PR #99 head 33e61a5d2216928c8a23617a5a1142f6dcdb5e55.
- Three read-only full-store clones were removed: FPTN shortcut now snapshots locale + section/source ID (section priority preserved); section prompt snapshots locale + escaped section label; source FPTN prompt snapshots locale + source label/ID fallback.
- render_section_nodes no longer clones full LiveTelemetry: it reads only core_running, then copies optional latency values for the visible page. Its full store snapshot remains intentionally for resolve_section_outbounds/compile_core_config.
- Static inventory on #110 head: 38 full-store clone sites and 9 full-live clone sites in src/tg_bot/menus.rs, versus 41/10 on #99 parent head. This is a source count, not a measured runtime improvement.
- PR #110 exact-head run 47415741780: ShellCheck queued; Frontend/Locale in progress at last inspection. Rust/Clippy/tests and package gates pending. Keep Draft until all gates pass.
- Parent PR #99 run 47414967746: Frontend/Locale PASS; ShellCheck/Packager PASS; Rust Check/Test/Pure-Rust Audit in progress. Parent exact head remains 33e61a5 at last inspection.

## 2026-12-04 — exact-head Rust qualification progress

On current source head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746` now reports ShellCheck/Packager PASS, Frontend/Locale PASS, rustfmt PASS and Clippy PASS. Unit tests are still running; service-probe, Pure-Rust musl audit, MIPS32, musl cross-target and ARMv6/ARMv7 package steps are pending. The exact head is not yet fully qualified. Do not start another source push until this run finishes unless a correctness blocker is found; a new push cancels this qualification run.

## 2026-12-04 — unit and portability gates passed

Run `47414967746` on exact head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55` has now passed rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit and MIPS32 atomic compatibility. Musl cross-target verification is running. Frontend/Locale and ShellCheck/Packager are already PASS. Frontend artifact download and ARMv6/ARMv7 package build remain pending. Do not mark the head fully qualified until those final steps succeed.


## 2026-12-04 20:12 UTC — Rust qualification progress

- Exact head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746`.
- PASS: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit and MIPS32 atomic compatibility.
- In progress: musl cross-compilation targets. ARMv6/ARMv7 and ARM64 package gates remain pending.
- No new source commit while this exact-head workflow proceeds; keep PR #99 Draft until all gates and parent reconciliation complete.

 
## 2026-12-04 20:12 UTC — qualification progress

- Parent PR #99 run `47414967746` on head `33e61a5`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit and MIPS32 atomic compatibility all PASS. Musl cross-compilation is in progress; frontend artifact/package steps remain.
- PR #110 run `47415741780` on head `0235f4d`: ShellCheck/Packager, Frontend/Locale and rustfmt PASS; Clippy is in progress; unit tests and target/package gates pending.


## Telegram read-only projection queue

- PR #114 implements the three next read-path projections on top of #110: `render_server_clients` copies only the visible page's display/usage fields; `render_server_view` copies only the fields displayed for one server; `render_guest_view` copies scalar settings and device counts, not guest/trusted address lists.
- The server-client DTO deliberately excludes UUIDs, passwords and WireGuard private keys. Toggle callbacks retain the original absolute client index and pagination semantics.
- Remaining multi-collection views are `render_device_view` and `render_source_view`; keep them separate until their exact field dependencies and consistency requirements are mapped.
- Six device-related paths still clone full `LiveTelemetry` even though `collect_devices` reads only `lan_devices`: list, detail, section assignment, block, WoL action and WoL command. Next safe candidate: pass a cloned `Vec<LanDevice>`/slice into `collect_devices`, keeping host discovery outside the read lock.
- Do not convert checked mutation candidates into detached partial writes. Their full candidate snapshots are intentional transaction boundaries.

## 2026-12-04 20:14 UTC — current qualification stack and Telegram read projections

- PR #105 combines #91+#96 on top of #90. Exact-head push run `47411287623` passed 4/4 jobs, including Rust Full/Light, Pure-Rust/MIPS/musl, ARMv6/ARMv7 and native ARM64 package qualification. Artifact `15883471864` was downloaded and inspected: build-info source/tested SHA is `253032fbdacc70ab12dbe6ed0c033445e6a90250`, architecture `aarch64-musl`, edition `full`; SHA256SUMS passed and APK/IPK binaries are identical with SHA-256 `ccddfde6667d04356c3a9662a947905f085ec8674dc2542212a8ed7db4148bf7`. No deployment or promotion.
- PR #99 current head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl audit and MIPS32 atomic compatibility PASS; musl cross-compilation is running; frontend artifact and ARMv6/ARMv7 package pending.
- Static scan at #99 head `33e61a5`: 41 full-store clone sites (20 read-only, 21 checked transaction/mutation paths) and 10 full LiveTelemetry clones. PR #110 head `0235f4d` is 2 ahead / 0 behind #99 and reduces this stacked view to 38 store clones and 9 live clones. It removes full-store copies from FPTN shortcut/section/source prompt paths and replaces the full live clone in `render_section_nodes` with `core_running` plus visible-page latency values.
- PR #110 run `47415741780`: ShellCheck/Packager and Frontend/Locale PASS; Rust Clippy is running; unit tests and package gates pending. Add focused tests for FPTN section-first/source fallback behavior and page-latency alignment before promotion.
- PR #107 head `21e569c4ff789d5a5fef00e28df14fb91b6c169a` is 2/0 ahead of #99. Run `47415696712`: ShellCheck/Packager and Frontend/Locale PASS; Rust cache/setup in progress. Its `src/geo.rs` is the exact same Git blob as PR #89; `sync_primitives.rs` moves PortableAtomicU64 to a neutral module and preserves the store compatibility re-export.
- PR #99 remains 51 ahead / 144 behind PR #105 from common base `d38745b`; do not merge sibling PRs independently. Rebase/port #99 net changes onto #105 only after exact-head package CI passes, then stack #107/#110 and run fresh combined-head CI.
- PRs #104, #106 and #108 were closed as superseded; no source changes were lost. PR #105, #99, #107 and #110 remain Draft/open.
- Six device handlers still clone full LiveTelemetry for `collect_devices`, although it reads only `lan_devices`; this is the next narrow live snapshot candidate. Keep host discovery outside the read lock.
- Cleanup stack #80→#82→#84 is already inherited by #90 and PR #105. No new file deletion is justified; no source file was deleted in this continuation.
- No merge, release, package promotion, install, router/Core/service change or deployment.

 
## 2026-12-04 20:14 UTC — current test and package gates

- PR #99 run `47414967746`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 compatibility, musl cross-compilation and frontend artifact download PASS. ARMv6/ARMv7 release package build is in progress.
- PR #110 run `47415741780`: ShellCheck/Packager, Frontend/Locale, rustfmt and Clippy PASS; unit tests are in progress. Service-probe, Pure-Rust, MIPS32, musl and package gates remain pending.
- Both PRs are mergeable against their declared bases but remain Draft; mergeability is not qualification.

 
## 2026-12-04 20:16 UTC — Rust gates passed on PR #110

- PR #110 run `47415741780`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit and MIPS32 atomic compatibility all PASS. musl cross-compilation is in progress; frontend artifact and ARMv6/ARMv7 package steps pending.
- Parent PR #99 run `47414967746`: all the same source/test/compatibility gates PASS; musl cross-compilation and frontend artifact download PASS; ARMv6/ARMv7 release package build in progress.

## 2026-12-04 20:16 UTC — exact-head qualification progress

- PR #99 head `33e61a5`, run `47414967746`: formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl audit and MIPS32 atomic compatibility PASS; musl cross-compilation and frontend artifact download PASS; ARMv6/ARMv7 package build running.
- PR #107 head `21e569c`, run `47415696712`: ShellCheck/Packager, Frontend/Locale, formatting, Clippy, unit tests, service-probe, Pure-Rust/musl and MIPS32 PASS; musl cross-compilation running.
- PR #110 head `0235f4d`, run `47415741780`: ShellCheck/Packager, Frontend/Locale, formatting, Clippy, unit tests, service-probe, Pure-Rust/musl and MIPS32 PASS; musl cross-compilation running.
- PR #105 combined #91+#96 stack is fully qualified 4/4, including ARM64 package. Artifact ID `15883471864`; exact source/tested SHA `253032f`, aarch64-musl; APK/IPK embedded binary SHA matched and all package checksums verified.
- Current #99 inventory is 41 full-store clones and 10 full LiveTelemetry clones. PR #110's stacked head reduces these to 38 and 9 respectively. Six device flows remain the next live snapshot candidate.
- #99 remains 51 ahead / 144 behind PR #105 from common base `d38745b`; do not merge. Reconcile #99 onto #105 after the exact ARMv6/ARMv7 package run passes, then stack #107/#110 and run combined-head CI.
- No file deletion, merge, release, package promotion, install or deployment.

## 2026-12-04 20:16 UTC — verified PR #99 → #105 rebase map

A direct Git-tree blob comparison against common base `d38745b49600e9b88c718caaaae4d6425ba86c6a` refines the earlier changed-file overlap shorthand:

- `src/store.rs`: #99 and #105 already have the identical blob `26a612f03e3fb13d74c7854a53083a9706af947a`; no content conflict.
- `src/ubus_bridge.rs`: #105 blob `f7c4ba550e5a57cf0b84e0f27fb4b7deb32b933e`, #99 blob `967d70d4d9f8a027e4e696baac1a1fbe086796ba`; true semantic merge needed (intervening #90 UBUS changes + telemetry snapshot).
- `src/tg_bot.rs`: #105 blob `b30c2865906d582483b899e8fb032b89abb1c8e3`, #99 blob `533935775976cbbf59f03b8e7231e741b224f299`; true semantic merge needed (#96 observer/AI changes + #99 snapshot callers).
- `src/adguard_hosts.rs`: #105 is still at the common-base blob `fc10efbda3297cbcc3d8aeb9fb872c742cbe376e`; #99's detached-input blob `7cad0036565589961ab4e7e4bbcb591cb61348c5` is a clean patch on that base.
- `src/tg_bot/menus.rs`: #105 retains common-base blob `12681c7f6d5201a5945723b83b5a9beb2f3d94ce`; #99's projected menu blob `a77e19a57f0efeb6709c657fb56ebf201abc4d0a` is #99-only.
- `src/smart_detect.rs`: keep #105's newer blob; #99 carries the old common-base blob but does not modify this file.

The file-list intersection is not the same as a content conflict. Rebase only after #99 exact-head package gates pass; preserve #105's parent-stack files, apply the clean AdGuard patch, retain #99's menu/store work, and manually reconcile only UBUS and Telegram. Run combined exact-head CI before any promotion.


## 2026-12-04 20:17 UTC — ARM package gate started

- PR #99 run 47414967746 and PR #110 run 47415741780 have both passed ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 atomic compatibility, musl cross-compilation and frontend artifact download.
- Both exact-head runs are now executing the real ARMv6/ARMv7 release package build. No package artifact or complete release qualification is claimed until each job reports success.


## 2026-12-04 20:19 UTC — geo ownership and portable synchronization decision

- PR #107's `src/geo.rs` is byte-identical to internal fork PR #89's file (blob `2839bd11be225ce3c354ee17babe9c3da2abeba2`). This is internal project reuse, not an external upstream adoption: `Dushnilin/tachyon` main has no `src/geo.rs`, and its PR #89 is unrelated.
- Internal PR #89 remains Draft on a separate `masque-module` parent, has no CI checks, and diverges from #107 (common base `3820165767c77011d4fcd39957b8ed8322f09f80`; #107 is 96 ahead / 39 behind #89). It also carries a generated-frontend rerun guard in `.github/workflows/ci.yml` that #107 does not yet include.
- Keep one canonical owner for `geo.rs`. Preferred route: retain #107 as the architecture owner (shared geo module + store/platform boundary), evaluate and port only the independent CI rerun guard from #89, then mark #89 superseded after exact-head combined CI. Do not merge the two divergent PRs blindly.
- Current #107 `sync_primitives.rs` uses native atomics where available and a standard-library `Mutex<u64>` fallback on MIPS32; no new dependency is required. The MIPS32 source guard passed; actual musl cross-target and package gates are still running. Add a contention test for the fallback before promotion.
- Do not claim a performance improvement from the mutex fallback or geo extraction without matched-device benchmarks. Preserve the existing compatibility re-export and country-detection behavior.

 
## 2026-12-04 20:20 UTC — PR #113: server and guest view projections

- Opened Draft PR #113: https://github.com/Joka-kun/tachyon/pull/113, branch `qualification/product-upstream-telegram-server-projections-20261204`, head `287fb17123f77d80864b06725246cf11844997cc`, based on PR #110 exact head `0235f4d80acebfbbc0da23b1fba63b70fc44c35b`.
- `render_server_view`: replaces a full `RouterStoreData` clone with a compact projection of displayed server fields, defaults and client count.
- `render_server_clients`: projects only the visible page of client records (display name, enabled state, TX/RX counters), preserving original absolute callback indexes and pagination.
- `render_guest_view`: projects scalar guest settings and device counts; no guest/trusted device vector is cloned.
- Added three focused tests covering server label/security/routing fallbacks, client name fallbacks and page indexes/counters, and guest-mode settings/device counts.
- One source file changed: `src/tg_bot/menus.rs`; no schema, dependency, API or mutating handler changes.
- PR #113 push run `47417002551` was pending at last inspection. Exact-head CI is not yet qualified.
- PR #110 remains Draft at head `0235f4d`, based on parent head `33e61a5`; latest run `47416994005` has ShellCheck running while Frontend and Rust jobs are cancelled. A prior run `47415741780` had Frontend and ShellCheck PASS and Rust in progress before a later retry/cancellation. Re-run/rebase only after parent #99 stabilizes.
- Parent PR #99 advanced to head `4a95c68a08b459d28dc03dc364eb5588f0173148`, adding borrowed store/live telemetry handling in `src/tg_bot.rs`; run `47417186039` has ShellCheck PASS and Frontend/Locale in progress. PRs #110/#113 still reference older base head `33e61a5`; reconcile the stack before any merge.
- PR #107 head `21e569c4`, run `47415696712`: Frontend and ShellCheck PASS; Rust qualification in progress. It also remains based on older parent `33e61a5`.
- No new files deleted. Existing cleanup findings unchanged: generated locale mirrors are required; do not remove uncertain files without a complete import/package/runtime proof.


## 2026-12-04 20:18 UTC — PR #114: Telegram detail projections

- PR #114 head `4a599ab593368a28cd9da892689399210631834f` is stacked directly on PR #110 head `0235f4d80acebfbbc0da23b1fba63b70fc44c35b`; it changes only `src/tg_bot/menus.rs`.
- `render_server_view` now snapshots the displayed server fields and client count; `render_server_clients` snapshots only the current page and omits client credentials/private keys; `render_guest_view` snapshots scalar settings and guest/trusted device counts.
- Added projection tests for server display defaults, client name/id fallbacks and traffic counters, and guest device counts/settings.
- Static inventory at #114 head: 35 full `RouterStoreData` clone sites (6 read-only/view, 29 mutation/transaction) and 9 full `LiveTelemetry` clone sites. Compared with #99 head inventory 41/10, the stacked #110+#114 path has removed 6 full-store copies and 1 full-live copy. This is structural evidence, not a measured runtime speedup.
- PR #114 run `47417097960`: ShellCheck/Packager PASS; Frontend/Locale is still running; Rust job has not yet reported a result. Exact-head qualification is pending.
- PR #110 run `47415741780`: source/test/compatibility gates passed through musl cross-compilation and frontend artifact; real ARMv6/ARMv7 package build is running. A later run `47416994005` has its Rust job cancelled and must not be used as qualification.
- PR #99 run `47414967746` was cancelled during package qualification. Do not retain earlier statements that it completed ARMv6/ARMv7 packaging; restart a fresh exact-head run when its branch is ready for promotion.
- Cleanup audit remains unchanged: the verified cleanup stack is inherited from #90/#105; no additional safe orphan deletion was found and this continuation removed no files.
- No PR merged, release/package promoted, installed or deployed.

## 2026-12-04 20:23 UTC — Telegram observer copy reduction and cleanup qualification

- PR #99 exact head: `843db5642cf08cb5ac382603189f90434ea46dba`. Commit `4a95c68a` replaces full `RouterStoreData::clone()` and `LiveTelemetry::clone()` in `observe_and_notify_events` with read-guard borrowing; both guards are released before Clash API and certificate filesystem probes. Commit `843db564` applies rustfmt to the observer's Smart Detect message formatting.
- CI run `47417186039` for `4a95c68a` failed only at `cargo fmt --all --check`; Clippy/tests and package gates were skipped. The exact-head rerun for `843db564` is `47417682321`: ShellCheck/Packager PASS; Frontend/Locale is still running; Rust job has not started yet. Do not mark the new observer change qualified until exact-head Rust and package jobs pass.
- PR #111 is the same #99 head stacked on #105 for eventual integration. PR #110 is a child of #99 but its recorded base is still `33e61a5d`; relative to current #99 head it is 2 ahead / 1 behind and must be rebased after parent qualification. PRs #113/#114/#115 are sibling alternatives on #110; #114 has a rustfmt failure, #115 has Frontend/ShellCheck PASS with Rust queued, and #113 is pending. Do not merge sibling variants together; select one exact-head-qualified branch.
- Cleanup PR #80 (legacy LMO) and #82 (orphan README divider and obsolete SFTP `.env.example`) each have 4/4 CI PASS. PR #83 removes only `tmp_msg.txt`; hold it until the related diagnostics PR #103 and its tests are verified. No cleanup branch is merged or deployed.
- The #99 source-tree audit remains 632 tracked blobs with no tracked build/cache/temp/backup/log artifacts. Locale catalog duplicates are intentional frontend-to-LuCI mirrors. No file was deleted from #99.


## 2026-12-04 20:24 UTC — PR #117: LAN device telemetry snapshot

- PR #117 head `21cff7a801dc557d0522425a5b85d03094098f6a` is stacked on PR #114 head `57d21da5f11592583ebcda968d0bb4c0bcb07b08`.
- `collect_devices` now takes ownership of a detached `Vec<LanDevice>`; six device list/detail/route/block/WoL flows clone only `live.lan_devices`, then move that vector into the collector. This avoids cloning the rest of `LiveTelemetry` and avoids a second LAN-vector clone.
- The collector's registry overlay, routing lookup, sorting and empty-snapshot discovery fallback are unchanged. Discovery remains outside the live read lock.
- Added a test for sorted device ordering, registry metadata overlay and routed-section assignment.
- Static scan at #117 head: 35 full `RouterStoreData` clone sites (6 read-only/view, 29 mutation/transaction) and 3 full `LiveTelemetry` clone sites. Six prior full-live copies are now narrow device-vector copies.
- PR #117 run `47418085020`: ShellCheck/Packager PASS; Frontend/Locale is running; Rust job has not yet reported.
- PR #114 run `47417716239`: ShellCheck/Packager and Frontend/Locale PASS; unit tests are running after rustfmt and Clippy passed. The earlier exact-head run `47417097960` failed only rustfmt; formatting was corrected in commit `57d21da` and a fresh run was started.
- Remaining full-live clone sites are the two section-view wrappers and source detail view. Next: narrow them to node-latency values and visible-page latency entries respectively, without changing the existing store snapshot boundaries.
- No new cleanup deletion was justified. The changes above are in-memory read projections; no files were removed.


## 2026-12-04 23:24 UTC — latest #99 head and next bounded menu pass

- PR #99 head: `843db5642cf08cb5ac382603189f90434ea46dba`; exact-head push run `47417682321`.
- PASS: ShellCheck/Packager, Frontend/Locale and rustfmt. Clippy is running; unit tests and target/package gates are pending. Keep PR Draft.
- Current base: `d38745b49600e9b88c718caaaae4d6425ba86c6a`; #99 is 53 commits ahead / 0 behind. Relative to PR #105 head `253032fbdacc70ab12dbe6ed0c033445e6a90250`, #99 is 53 ahead / 144 behind.
- Static menu clone inventory remains 41 sites: 18 read-only, 21 checked mutation candidates, 2 device-view snapshots.
- Next bounded candidates after this exact-head CI finishes: (1) `render_guest_view` scalar/length projection; (2) `render_section_conditions` should build DTOs only for the visible page, not every linked condition; (3) `render_server_view` and `render_server_clients` should snapshot only the selected server and current client page. Keep all fallback awaits outside the read guard.
- Do not push another source commit to the same qualification branch while run `47417682321` is active. Preserve the 21 mutation and 2 device paths.


## 2026-12-04 20:24 UTC — observer review before promotion

- Before promoting the observer borrow change in PR #99, address review comment `7423206552`: deduplicate shared TLS certificate paths before filesystem checks; compare read-lock hold/wait against the prior clone-based path; and confirm that Clash notification computation intentionally re-resolves against the latest store after the API await.
- Do not reverse the established `data → live` lock order to fix isolated nested awaits. Keep the order consistent and move slow `CoreManager`/network/filesystem work outside both read guards.

## 2026-12-04 20:22 UTC — notification dispatch lock-lifetime follow-up

- New branch `qualification/product-upstream-telegram-notify-outside-locks-20261204`, head `e8228092acfdc9dafbe849ef6e36e956f880a38e`, based on parent PR #99 head `4a95c68a08b459d28dc03dc364eb5588f0173148`.
- Refactor separates notification policy into a small owned `NotificationSettings` snapshot (only notification flags and quiet-hours strings). Event polling collects notification payloads while borrowing data/live; outbox queue writes happen only after both read guards are released. Clash and certificate notification paths likewise dispatch after their fresh data read guard drops.
- This addresses the synchronous filesystem I/O in `queue_plain_outbox_notice_in` reached via `notify_if_enabled`; merely avoiding `await` was not sufficient to guarantee short lock duration.
- Parent PR #99 has advanced again to `2fc11eedcfbb4da488370a25e4b27afbdcab9a77` (`perf: project Telegram guest and server-client views`). Its previous exact-head runs were cancelled by newer pushes; rebase this follow-up and rerun CI only after the parent head stabilizes.
- Own push run `47418415280`: ShellCheck/Packager PASS; Frontend/Locale in progress at last inspection; Rust checks pending. No PR opened yet because the parent branch is moving and the branch must be rebased first.


## 2026-12-04 20:27 UTC — guest and server-client projections

- #99 current head: `2fc11eedcfbb4da488370a25e4b27afbdcab9a77`; exact-head push run `47418526213`.
- New source commit removes two more full-store clones: `render_guest_view` now copies only locale/guest-mode scalars, mode text and device counts; `render_server_clients` copies selected server metadata and only the visible client page.
- Added tests for guest snapshot fields and server-client page boundaries, stable absolute indexes, fallback names and counters.
- Direct full-store clone inventory: 39 total = 16 read-only, 21 checked mutation candidates, 2 device-view snapshots.
- Current run: ShellCheck/Packager PASS; Frontend/Locale is running. Rust and target/package checks are not yet reported for this head. Earlier run `47417682321` was cancelled after the new commit and does not qualify this head.
- #99 is 54 commits ahead / 0 behind its base; 54 ahead / 144 behind PR #105 head `253032fbdacc70ab12dbe6ed0c033445e6a90250`.
- Next: after exact-head CI completes, bound `render_section_conditions` DTO creation to the current page; then project `render_server_view`. Keep mutation/device snapshots untouched.


## 2026-12-04 20:28 UTC — formatting-only follow-up and CI restart

- #99 head advanced to `651d99343cb7e4f0ab8aaa89c4ef870a20d01087` with formatting-only changes to guest-view string continuation and test spacing.
- Exact-head push run `47418764722`: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and target/package gates not yet started/reported.
- Previous run `47418526213` was cancelled after the formatting commit. Its partial results do not qualify the new head.
- Clone inventory unchanged at 39 = 16 read-only, 21 checked mutation candidates, 2 device-view snapshots.
- Branch graph: 55 ahead / 0 behind PR #99 base; 55 ahead / 144 behind PR #105 head.
- Do not push another source change until this run reaches a terminal state. Next safe batch remains section-condition page DTO projection, then selected-server view.


## 2026-12-04 20:29 UTC — observer review gates before promotion

- PR #99 review `7423206552` remains open against the observer-borrow change: deduplicate shared TLS certificate paths before filesystem checks; compare read-lock hold/wait against the prior clone-based implementation; and confirm whether Clash switch notifications intentionally re-resolve against the latest store after the API await.
- Preserve the established `data → live` lock order. Avoid awaiting `CoreManager`, network or filesystem operations while holding the store read guard; do not reverse the lock order without a complete call-graph review.
 
## 2026-12-04 20:28 UTC — duplicate branch reconciliation and CI follow-up

- Closed PR #113 without merge; it duplicated the server/guest projection work and was less feature-aware than PR #116. PR #116 is the preferred server/guest candidate because it keeps display fallback logic in projection methods and includes tests that verify only page-visible client fields are retained. PR #114 remains open as an earlier equivalent stack; PR #117 is its device-list follow-up. Do not merge duplicate implementations together.
- PR #116 received rustfmt-only commit `9716560352ed9af1c7847ce469727a7525f85ebc` after exact-head run `47418321635` failed only at formatting (store import wrapping, extra blank line before tests, and a long client-name fallback expression). New run `47418875637`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust pending.
- PR #117 received rustfmt-only commit `94303009e65683bd4bf0a8df7fe51c367f1ba881` after run `47418085020` failed only at formatting (extra blank line and a long assertion). New run `47418773116`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust pending.
- Parent PR #99 advanced to `5aac0948f1155deae4194478d72b1605d38ac386`; its new exact-head run `47418986875` is queued. Previous run `47417682321` had ShellCheck/Packager and Frontend/Locale PASS but Rust was cancelled after another branch update. Do not infer qualification.
- PR #110 remains at `0235f4d`, based on old parent `33e61a5`; latest runs were cancelled. PRs #114/#116/#117 also depend on this older base chain. Rebase/integrate only after #99's current exact-head CI completes.
- A separate device-snapshot branch `qualification/product-upstream-telegram-device-projections-20261204` exists at `f0de12acabd7953f78b49b211a0395d6abb4f92a`, parented directly on #110. It contains a broader compact registry/section snapshot and a HashSet-backed device merge; it is not currently an open PR. Review and reconcile it with PR #117 before choosing one device implementation.

 
## 2026-12-04 20:31 UTC — parent branch absorbed two follow-up optimizations

- PR #99 now contains commit `2fc11eedcfbb4da488370a25e4b27afbdcab9a77`: page-sized server-client projection and scalar/count-only guest Wi-Fi view snapshot. This supersedes the next candidates recorded earlier for those two functions.
- PR #99 also contains commit `5aac0948f1155deae4194478d72b1605d38ac386`: a small notification policy snapshot and deferred outbox writes, so notification filesystem I/O occurs after store read guards are released. Our duplicate PR #121 was closed without merge. Commit `05e2a62ca586731a0f6aaffe2d03c32cb8190e5e` adds parity tests for the snapshot policy.
- PR #99 current head `05e2a62ca586731a0f6aaffe2d03c32cb8190e5e`, run `47419277697`: Frontend/Locale in progress; ShellCheck queued; Rust and package gates pending.
- PR #110 remains unique for FPTN shortcut/prompt projections and page-scoped LiveTelemetry reads. Its own exact-head run `47415741780` passed all four jobs including ARM package, but its base SHA is still `33e61a5`; the parent has advanced to `05e2a62`. Keep Draft and rebase/requalify on the latest parent before integration.
- PR #121 notification-lock follow-up closed as duplicate of #99 commit `5aac094`; no code from that duplicate branch was merged.

 
## 2026-12-04 20:32 UTC — confirmed orphan helper cleanup

- Opened Draft PR #122: https://github.com/Joka-kun/tachyon/pull/122, branch `cleanup/remove-orphan-copy-helper-20261204`, head `599905eeb83306d03f0be7cc2e6fa68a8b0555fd`. Deletes only `fe-app-tachyon/src/helpers/copyToClipboard.ts` (16 tracked lines).
- Evidence: the helper is not exported by `src/helpers/index.ts`; it is a leaf function using legacy `document.execCommand('copy')`; repository code search for `copyToClipboard`, `copyToClipboard.ts` and `copy-to-clipboard` returned no references. No runtime replacement was needed. Exact-head frontend lint/test/build CI is still required.
- PR #122 base branch advanced to parent head `05e2a62ca586731a0f6aaffe2d03c32cb8190e5e` after the cleanup branch was created at `5aac094`; reconcile/rebase the cleanup branch to current parent before merge.
- PR #99 current head `05e2a62`, run `47419277697`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust pending.
- PR #116 head `9716560`, run `47419293046`: ShellCheck PASS; Frontend/Locale in progress; Rust pending. Earlier retry `47419215345` was cancelled.
- PR #117 head `9430300`, run `47418773116`: ShellCheck and Frontend/Locale PASS; Rust Check/Test/Pure-Rust Audit in progress.


## 2026-12-04 20:32 UTC — Telegram observer notification outbox refactor

- #99 current head `05e2a62ca586731a0f6aaffe2d03c32cb8190e5e`; exact-head run `47419277697`.
- Latest observer change removes full `RouterStoreData`/`LiveTelemetry` clones and collects notification payloads while borrowing the stores; outbox writes and wakeups occur after the read guards are released.
- `BotNotificationPolicy` snapshots the notification flags and quiet-hours interval. A parity test was added against the existing `should_emit_notification_at`, covering representative critical/noncritical cases.
- Review remains open: broaden parity cases to every supported notification kind, disabled bot/flag, empty text, quiet-hours-disabled and unknown kind. Also decide whether post-Clash/post-certificate awaits should recapture current locale/policy rather than reuse the poll-start snapshot; old code re-read current settings after those awaits.
- Current menu clone inventory remains 39: 16 read-only, 21 checked mutation candidates, 2 device-view snapshots.
- Exact-head run `47419277697`: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and package gates pending. Earlier run `47418986875` was cancelled after the new test commit.
- PR #99 remains Draft; 58 ahead / 0 behind its base, 58 ahead / 144 behind PR #105 head.

 
## 2026-12-04 20:34 UTC — qualification-triggered cleanup retry

- PR #122 was closed without merge because its `cleanup/*` branch did not match the repository's push-CI branch filter. Recreated the deletion on qualification branch and opened Draft PR #124: https://github.com/Joka-kun/tachyon/pull/124.
- PR #124 head `d8a970393b0d290e8ecb86873bc78c95542f2e88`; run `47419623916`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust pending.
- Parent PR #99 has advanced again to `14ed4b2725e173ae36b38d2938ed31a09b969ed9`; run `47419637201`: Frontend/Locale in progress; ShellCheck queued. PR #124 base ref has already advanced to this parent SHA, while its head was created from earlier parent `05e2a62`; rebase/reconcile before merge.
- PR #117 run `47418773116`: ShellCheck and Frontend/Locale PASS; Rust Check/Test/Pure-Rust Audit still in progress.
- PR #116 runs were cancelled before Rust qualification; keep it Draft until a fresh exact-head run completes.


## 2026-12-04 20:32 UTC — PR #110 qualified; PR #114/#117/#120 stacked

- PR #110 head `0235f4d80acebfbbc0da23b1fba63b70fc44c35b`, run `47415741780`: **4/4 CI PASS**. This exact head includes the earlier PR #99 changes and is the qualified replacement for the cancelled #99 run.
- Downloaded and inspected artifact `product-openwrt-aarch64-2.0.0-ci-0235f4d80acebfbbc0da23b1fba63b70fc44c35b`. `build-info.txt` reports `QUALIFIED_FOR_OWNER_DEPLOYMENT`, full edition, `aarch64-musl`, and the same source/tested commit. All six `SHA256SUMS` entries verify. APK and IPK contain byte-identical `usr/bin/tachyon` (5,167,784 bytes; SHA-256 `4fa1653a2519be36fa861c0456bf0af99913483f23001bec512b9ee94e6ebd8d`). ELF report identifies AArch64. Artifact was inspected only; not installed or deployed.
- PR #114 head `57d21da5f11592583ebcda968d0bb4c0bcb07b08`, run `47417716239`: ShellCheck/Packager and Frontend/Locale PASS; Rust job has passed formatting, Clippy, tests and cross-compilation, and is currently building real ARMv6/ARMv7 release packages.
- PR #117 head `94303009e65683bd4bf0a8df7fe51c367f1ba881`, run `47418773116`: ShellCheck/Packager and Frontend/Locale PASS; Rust job is checking musl cross-compilation targets. A rustfmt-only failure on the earlier head was corrected in the new formatting commit.
- PR #120 head `437ea2d3c61aeaeb31b30088954af0cbb75c1945`, based on current #117 head, run `47419354539`: ShellCheck/Packager PASS; Frontend/Locale running; Rust job pending. It narrows the final three full LiveTelemetry read snapshots to latency-map/page values.
- At #117 head: 35 full RouterStoreData clones (6 read-only/view, 29 mutation/transaction) and 3 full LiveTelemetry clones. At #120 head: full LiveTelemetry clones are removed from the three remaining read-only menu views; the wrappers now snapshot the latency map or visible-page latency values.
- The next correctness gate is the exact combined #120 head after parent PR #114 and #117 complete. No PR merged, no package installed, no deployment.

 
## 2026-12-04 20:35 UTC — PR #127 isolates the remaining live snapshot

- PR #99 parent commit `14ed4b2725e173ae36b38d2938ed31a09b969ed9` already absorbed the FPTN shortcut and prompt projections plus the server-detail snapshot and regression test. The duplicate PRs #110 and #126 were closed without merge.
- PR #127: `https://github.com/Joka-kun/tachyon/pull/127`, head `313ebf328736a50c6e18c5006dbe53399840352e`, based on parent head `15d1d6bb309a78de1c81688d955beff3672a0755`. It isolates the only remaining unique change from #110: no full `LiveTelemetry` clone in `render_section_nodes`; it reads `core_running` and only visible-page latency values, with an ordering/missing-value regression test.
- PR #127 run `47419891204`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust/test/package gates pending.
- Parent PR #99 run for the preceding head was cancelled by the newer commit; exact-head CI for `15d1d6b` must complete before integration.

 
## 2026-12-04 20:36 UTC — reject clipboard helper deletion after CI evidence

- PR #124 was closed without merge after exact-head Frontend CI run `47419623916` failed with `ERR_MODULE_NOT_FOUND`. It identified two direct imports of `fe-app-tachyon/src/helpers/copyToClipboard.ts`: `src/partials/modal/renderModal.ts` and `src/tachyon/tabs/dashboard/initController.ts`.
- The earlier GitHub code-search result was incomplete and the helper is not exported from the helpers barrel, but direct imports exist. The file is not orphaned. Keep it; no deletion reached the base branch.
- Update cleanup method: require import-graph/dependency scan and build evidence, not search-index absence or barrel-export absence. Do not treat frontend files absent from the barrel as unused.
- PR #117 still has ShellCheck/Frontend PASS and Rust qualification in progress at last inspection.


## 2026-12-04 20:36 UTC — CI correction and package progress

- PR #114 run `47417716239`: Rust Check/Test/Pure-Rust Audit completed successfully; qualified ARM64 package job is now running. This is after the server/guest projection changes and their tests.
- PR #117 run `47418773116`: ShellCheck, Frontend, formatting, Clippy, tests and cross-compilation passed; real ARMv6/ARMv7 package build is running.
- PR #120 run `47419354539` failed at Clippy due to the actual telemetry latency map being `HashMap<String, u32>`, while the new snapshot helper had been typed as `u64`. Corrected both helper signatures to `u32` in commit `206bf2a4d5e198a3f6574ed48fe00fdf078ec126`. New exact-head run `47420094105` is in progress; ShellCheck/Packager passed, Frontend/Locale is running, Rust pending.
- No behavioral workaround or numeric conversion was added: the snapshot helper now uses the source field's actual type.
- #110 artifact remains verified and is not installed. No PR merged or deployed.


## 2026-12-04 20:37 UTC — current branch qualification

- Parent PR #99 head `8bed8c38f7e8c70591bebeaff2e230c12b6152cc`, run `47419997698`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust and ARM package jobs pending.
- PR #127 head `313ebf328736a50c6e18c5006dbe53399840352e`, run `47419891204`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust/test/package gates pending.
- Parent commit `15d1d6b` restored the domain parser and prompt boundaries after the prior prompt snapshot refactor; commit `8bed8c3` is formatting-only. Neither overlaps PR #127's node-latency projection.
- All active PRs remain Draft. No merge, release, package promotion, install, router/Core/service change or deployment.


## 2026-12-04 20:36 UTC — selected-server and prompt projections

- Current #99 head: `b7b65a9327821e90a019732b2d9955bf7b192576`; exact-head push run `47420168252`.
- Four more full-store read-only clones were removed in the preceding source batch: `handle_fptn_shortcut`, `prompt_section_input`, `prompt_source_fptn_input` and `render_server_view`. The latter uses a typed `ServerDetailViewSnapshot` with only displayed server fields and client count.
- Clone inventory is now 35: 12 read-only, 21 checked mutation candidates, 2 device-view snapshots.
- The transient removal of `normalize_domain_token` was caught in source review; the exact helper was restored before this head. The extra closing brace was also removed. Do not count the intermediate broken head as qualified.
- The latest commit on this head is formatting-only in `src/tg_bot.rs`; the previous exact-head run was cancelled after the new commit. Current run `47420168252` has ShellCheck/Packager and Frontend/Locale in progress; Rust/package gates are pending.
- #99 is 63 ahead / 0 behind its base, and 63 ahead / 144 behind PR #105 head.
- Next menu candidates after exact-head CI: `handle_src_exit` can project locale + flattened source tags; `handle_srv_uri` / `handle_srv_wg` can project only selected server and host override settings. Device views remain a separate higher-coupling path.

 
## 2026-12-04 20:38 UTC — PR #128 rebased node-latency snapshot

- PR #127's first branch was based before parent commit `15d1d6b`, which restored the domain parser and removed an extra brace in the prompt module. Its exact-head run failed parsing at that stale brace; no Clippy/tests/package steps ran.
- Rebased the unique node-latency projection onto latest parent `b7b65a9327821e90a019732b2d9955bf7b192576` as PR #128: `https://github.com/Joka-kun/tachyon/pull/128`, head `5037707ef9f39cbb838f09736ead5be919b5f92a`.
- PR #128 run `47420440058`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust/test/package gates pending.
- PR #99 run `47420168252` on parent head `b7b65a9`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust/package gates pending.
- PR #127 closed without merge; PR #128 is the only active node-latency snapshot branch.


## 2026-12-04 20:40 UTC — rustfmt correction and new exact-head run

- Current #99 head: `6da93a2aeb4543a23f3727fcc9085478bbae7448`; exact-head run `47420741985`.
- Run `47420168252` on prior head `b7b65a9` passed ShellCheck/Packager and Frontend/Locale but failed `cargo fmt --all --check` in two menu expressions, a test tuple layout and blank-line spacing.
- Applied the exact rustfmt corrections in `src/tg_bot/menus.rs` and `src/tg_bot/tests.rs`. No logic changed in this formatting repair.
- Current run `47420741985`: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and target/package gates pending.
- Clone inventory remains 35 = 12 read-only + 21 checked mutation candidates + 2 device-view snapshots.
- PR #99 remains Draft; 65 ahead / 0 behind its base, 65 ahead / 144 behind PR #105.

 
## 2026-12-04 20:40 UTC — restore parental list handler after device snapshot refactor

- Parent commit `c22b5480f643696297a39e43daacde78ea757e48` added a device-registry/telemetry snapshot and narrowed device views, but accidentally removed `render_parental_list` while three call sites still referenced it.
- Restored the prior page-projection implementation in commit `7128941ade0a892d574367f27bc8343401c265c0`; it continues using `ParentalProfileListEntry` and does not restore the full-store clone.
- Parent exact-head run `47421209947` is pending for head `7128941`; previous run `47420953206` had not reached Rust when the fix was pushed. Do not claim compilation until the new run reports it.
- PR #128 remains based on `b7b65a9`; parent has advanced to `7128941`. Rebase/requalify PR #128 after parent branch stabilizes.


## 2026-12-04 20:43 UTC — device collection projection

- #99 current head: `7128941ade0a892d574367f27bc8343401c265c0`; exact-head push run `47421209947`.
- Four read-only device/WoL paths now build `DeviceCollectionSnapshot` under short data/live read guards and process it after release: `render_devices_list`, `render_device_view`, `handle_dev_wol`, `handle_wol_command`.
- The snapshot copies only live LAN devices, registry fields needed for display, first matching routed section per IP, and (for detail view) section names/excluded IPs. Device sorting, registry merge, first-section route selection, pagination, and WoL MAC/interface behavior are preserved.
- Added a regression test for registry merge, custom-name/note/static-lease fields and first-section routing. The legacy `render_parental_list` renderer was accidentally removed in the first device commit but restored in the next commit before the current head; current call sites and definition are present.
- Direct full-store clones in menus: 31 = 8 read-only, 21 checked mutation candidates, 2 device-view snapshots.
- Current run `47421209947`: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and target/package gates pending. Run `47420953206` was cancelled after the source branch advanced.
- PR #99 is 67 ahead / 0 behind its base, and 67 ahead / 144 behind PR #105.


## 2026-12-04 20:45 UTC — PR #114 artifact verified; PR #130 source/server projections

- PR #114 head `57d21da5f11592583ebcda968d0bb4c0bcb07b08`, run `47417716239`: **4/4 CI PASS**. Artifact `15888075586` was downloaded and inspected. Build metadata source/tested commit matches the PR head, all six SHA256SUMS entries verify, APK/IPK binaries are byte-identical (5,168,440 bytes; SHA-256 `4c10dce279eeb704ff4338fbee7c9b14ed63da4efb3676ba8f647fc513960f40`), ELF reports AArch64. Artifact not installed or deployed.
- PR #117 head `94303009e65683bd4bf0a8df7fe51c367f1ba881`, run `47418773116`: source/test/cross-compile gates passed; ARMv6/ARMv7 package build is running.
- PR #120 head `90b27c1a5b68ea6103d5395bb07a73340f3e889d`, run `47420628181`: ShellCheck, Frontend, formatting, Clippy, tests and cross-compilation passed; ARMv6/ARMv7 package build is running. The earlier Clippy type errors were corrected to the actual telemetry type `u32`.
- PR #130 head `eda6e34e451439693b91ee454192bcf717c77a53`, based on current #120 head, run `47421371251`: ShellCheck/Packager PASS; Frontend/Locale is running; Rust job pending.
- PR #130 removes five more full-store clones: selected server projections for URI/WireGuard export, an enabled-server-only subscription projection, selected source + minimal source-tag inputs for source detail, and numeric-index-only tag snapshot for Exit-IP action. At this head there are 30 full-store clone sites and zero full LiveTelemetry clone sites in `menus.rs`.
- The remaining two read-only full-store clones are the section-view wrappers. Their outbounds are built through `compile_core_config(d)`, which currently depends on the wider store; do not narrow until a safe configuration projection and parity tests are designed. The other 28 full-store clone sites are mutation/transaction candidates and remain intentional.
- No new files were deleted. No merge, installation or deployment.

 
## 2026-12-04 20:45 UTC — parent integration absorbed parallel Telegram projections

- Parent PR #99 has incorporated the server/guest projection work from the earlier #114/#116 line and a richer device snapshot in commit `c22b5480f643696297a39e43daacde78ea757e48`: `DeviceCollectionSnapshot` copies only registry fields, live LAN devices and an IP→first-section routing map; `DeviceViewContextSnapshot` adds excluded-IP set and section display entries. It also converts route lookup to a hash map.
- Commit `7128941ade0a892d574367f27bc8343401c265c0` restored `render_parental_list` after the preceding device snapshot commit temporarily removed it while leaving three call sites. Current tree again contains the renderer.
- Current parent #99 head `4f0b472a24de9c22a730afdcff9baea0a917a068`, run `47421644379` pending. Previous runs were cancelled by continuing pushes. Do not mark the parent qualified yet.
- PR #114/#116 server/guest work and PR #117's simpler LAN live-vector snapshot are now superseded by parent #99's integrated richer implementation; keep child PRs open only until exact-head parent CI confirms the integration, then close without merge.
- PR #110's FPTN shortcut and prompt projections are already present in parent #99. Its remaining unique optimization is `render_section_nodes`: replace full `LiveTelemetry` clone with `core_running` scalar plus page-sized node latency projection. Port this single remaining change onto the stabilized parent; do not merge the stale stack wholesale.
- Review note for the new device snapshot: `DeviceCollectionSnapshot::collect_devices_from_snapshot` still checks registry IPs with `devices.iter().any`, giving O(live_devices × registry_entries) membership work. A follow-up can use a `HashSet` while preserving the existing live-first/registry-second order. Also avoid holding data and live read guards simultaneously if a sequential snapshot can preserve current semantics.


## 2026-12-04 20:46 UTC — source-tag snapshot and global tag index

- Current #99 head: `5a285179647412b3ed627ef8325f400f1ba18bd3`; exact-head push run `47421696612`.
- `render_source_view` now copies the selected `OutboundSource`, core binary path, bounded node-latency map and a detached `SourceTagInputSnapshot` list containing only tag/index inputs.
- `handle_src_exit` reuses the same narrow tag-input projection rather than cloning the entire store.
- `collect_all_source_node_tags_from_inputs` now uses `HashSet` for expected O(n) duplicate checks while retaining first-seen output order. Added a test for order and duplicate suppression.
- Direct full-store clone inventory: 29 = 6 read-only, 21 checked mutation candidates, 2 device-view snapshots.
- An intermediate commit accidentally removed `ParsedImportPayload` / `parse_import_payload` while a handler still used them; review caught it, and current head restores both definitions.
- Exact-head run `47421696612`: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and target/package gates pending.
- #99 is 70 ahead / 0 behind its base, and 70 ahead / 144 behind PR #105.
- Next menu targets: `handle_srv_uri` and `handle_srv_wg` (selected-server snapshot), then `handle_srv_sub` (enabled-server slice builder). Keep six remaining read-only clone paths and all mutation candidates individually audited.

 
## 2026-12-04 20:46 UTC — source snapshots and parser recovery

- Parent commit `1c7ffefd03c7ae0f74d24ce106722085e102598d` adds `SourceTagInputSnapshot`, switches tag de-duplication to a `HashSet` (preserving first-seen order), narrows `render_source_view` and `handle_src_exit` away from full-store/full-live clones.
- That commit initially removed `ParsedImportPayload` / `parse_import_payload` while the importer still referenced them. Parent commit `4f0b472a24de9c22a730afdcff9baea0a917a068` restored the parser and source-view output; commit `5a285179647412b3ed627ef8325f400f1ba18bd3` adds source-tag ordering/deduplication coverage.
- Current parent PR #99 head `5a285179647412b3ed627ef8325f400f1ba18bd3`, run `47421696612`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust and ARM package gates pending.
- PR #131 is the rebased node-latency projection: `https://github.com/Joka-kun/tachyon/pull/131`, head `716cabe755b834506b1b31148641e613f6dd88e5`, based on parent `5a285179`. It removes one full `LiveTelemetry` clone in section-node rendering and adds a page-order/missing-value test. Run `47421851103`: ShellCheck PASS; Frontend/Locale in progress; Rust/package pending.
- PR #128 closed without merge; PR #131 is the current node-latency branch.


## 2026-12-04 20:48 UTC — per-source node tag deduplication

- Current #99 head: `fe626d85a39d0a391948ebccfa36161b7c3b8b4d`; exact-head push run `47422176923`.
- `render_source_view` now builds a per-source `HashSet<String>` seeded from cached node tags, then uses it for proxy-link and FPTN-expanded tag deduplication. The output `Vec` still preserves the original first-seen order and callback indexes.
- Added/adjusted the source-tag regression assertion to use owned strings. No full-store clone count change: 29 = 6 read-only, 21 checked mutation candidates, 2 device snapshots.
- Current run: Frontend/Locale IN PROGRESS; ShellCheck/Packager QUEUED; Rust and target/package gates pending. Run `47422068116` was superseded by this source-index commit.
- PR #99 is 72 ahead / 0 behind its base, and 72 ahead / 144 behind PR #105.

 
## 2026-12-04 20:50 UTC — current qualification stack and section-node follow-up

- PR #99 head `fe626d85a39d0a391948ebccfa36161b7c3b8b4d`, run `47422176923`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust pending.
- Parent source now contains the server/guest snapshots, the compact device registry/route snapshot, and restored parental list renderer. It still clones full `LiveTelemetry` in `render_section_nodes`.
- Opened Draft PR #133: https://github.com/Joka-kun/tachyon/pull/133, head `20bad20288c2fd00237ec5516a6781374a7116b8`, base parent `fe626d85`. It copies only `core_running` plus visible-page latency values and adds two focused tests. Run `47422095260`: ShellCheck PASS; Frontend/Locale in progress; Rust pending.
- PR #107 architecture boundary extraction is now based on parent `fe626d85`, head `946464641e5996ec70da504c364370549106a35e`; run `47422261029`: ShellCheck PASS; Frontend/Locale in progress; Rust pending.
- PR #117 exact-head run `47418773116` completed all gates, including real ARM package build. Its device/server/guest work is now superseded by the richer parent implementation; close #114/#116/#117 without merge once parent #99 exact-head CI is green.
- PR #110 is closed; its only unique optimization is now carried by #133. PR #113/#122/#124 remain closed without merge; #124's deletion was rejected after direct imports were found.

 
## 2026-12-04 20:51 UTC — duplicate Telegram PRs closed

- Closed PR #114 and #116 without merge: their server/guest projection changes are already present in parent #99.
- Closed PR #117 without merge: parent #99 now contains a richer `DeviceCollectionSnapshot` / `DeviceViewContextSnapshot` with registry metadata, first-match route map, excluded-IP set and section display entries. PR #117 itself had full CI PASS, including ARM package build, but was superseded.
- Canonical active stack is now parent #99, geo/sync boundary PR #107, and section-node latency PR #133. #110 was already closed; its unique latency projection is carried by #133.
- Next device follow-up candidate: replace O(live×registry) duplicate-IP scans with one `HashSet`, capture live LAN devices separately rather than cloning `LiveTelemetry`, and avoid holding data/live read guards simultaneously. Wait for parent #99 CI before starting.


## 2026-12-04 20:52 UTC — PR #117 package verified; PR #134 device projections

- PR #117 head `94303009e65683bd4bf0a8df7fe51c367f1ba881`, run `47418773116`: **4/4 CI PASS**. Artifact `15887757196` verified: source/tested commit matches, all six SHA256SUMS entries pass, APK/IPK embedded binaries are identical (5,168,712 bytes; SHA-256 `9d1c7b0ee71423577cddd8fd41d3a478634c747d82dafc103fb49e05eb4e8ae2`), ELF AArch64. Not installed or deployed.
- PR #120 head `90b27c1a5b68ea6103d5395bb07a73340f3e889d`, run `47420628181`: ShellCheck/Frontend, formatting, Clippy, tests and cross-compilation passed; ARMv6/ARMv7 package build is running.
- PR #130 head `17817e33837d400ae7b3d8ffdc3bab3020654583`, run `47422263081`: ShellCheck/Frontend PASS; Rust job is in Clippy after a rustfmt-only failure was corrected in `style: format source node tag snapshot`.
- PR #134 head `c8b71b6d45503e3fba557f18890f71dc1f5fa141`, based on current #130 head, run `47422519204`: ShellCheck PASS; Frontend/Locale running; Rust pending.
- PR #134 replaces four full-store clones in device list/detail/WoL flows with registry + IP-to-section routing snapshots; device detail adds only section labels/IDs and excluded-IP set. It preserves first-section route precedence, registry overlays, sorting and discovery fallback.
- Static scan at #134 head: 26 full-store clone sites and zero full LiveTelemetry clone sites in `menus.rs`. Breakdown: 23 candidate clones in mutation/transaction handlers and 3 complex read-only section views (`render_section_view_no_core`, `render_section_view`, `render_section_nodes`). Correction to the previous inventory: `render_section_nodes` is the third complex view, not a removable mutation snapshot.
- No files removed; no additional safe orphan found. No merge, installation or deployment.


## 2026-12-04 20:52 UTC — eliminate full LiveTelemetry clones from menus

- Current #99 head: `4088b1852f08e342102a6dc9ff5d8dab9b0e751a`; exact-head push run `47422700547`.
- `SectionLiveSnapshot` now carries only `core_running` and `node_latencies_ms` for `render_section_view_no_core`, `render_section_view` and `render_section_nodes`.
- Together with the device-LAN snapshot changes, a fresh scan of `src/tg_bot/menus.rs` finds zero full `LiveTelemetry` clones.
- Full `RouterStoreData` clone inventory: 27 = 4 read-only, 21 checked mutation candidates, 2 device-view snapshots.
- Added a test confirming the section telemetry snapshot retains the fields used by the renderer while excluding unrelated telemetry.
- Exact-head run `47422700547`: Frontend/Locale and ShellCheck/Packager are running; Rust and target/package gates are pending.
- #99 is 74 ahead / 0 behind its base, and 74 ahead / 144 behind PR #105.
- Next remaining full-store read-only candidates: `render_section_view_no_core`, `render_section_view`, `render_section_nodes`, and `handle_srv_sub`. The latter's subscription builder reads only enabled servers and server-subscription settings; design a slice-based helper with parity tests. Preserve the 21 checked mutations and two device candidate snapshots.

 
## 2026-12-04 20:54 UTC — section latency projection integrated upstream

- Parent PR #99 head advanced to `c89dbdb2024b8743471d960f2efe85fabf0225b9` and now contains `snapshot_node_latencies`, scalar `core_running`, and the page-only latency vector in `render_section_nodes`. The implementation is the same intended optimization from #133/#136.
- Closed PR #136 without merge because the exact change had already landed in the parent branch. PR #133 was also closed earlier; no duplicate latency PR remains open.
- PR #107 has been rebased onto parent `c89dbdb` (head `bae88cfbe8fd08275a4d1216a3f7c514f20788bb`). Its changed files do not overlap the parent's latest one-file `menus.rs` commit. Latest observed run `47422791063` passed Frontend and ShellCheck, but Rust/package jobs were cancelled during branch update; require a fresh exact-head run.
- Parent PR #99 run `47422959913`: ShellCheck PASS; Frontend/Locale in progress; Rust pending.


## 2026-12-04 20:54 UTC — page-only node latency snapshot

- Current #99 head: `c89dbdb2024b8743471d960f2efe85fabf0225b9`; exact-head push run `47422959913`.
- `render_section_nodes` no longer creates even the small `SectionLiveSnapshot` map clone. It first paginates nodes, then copies only `Option<u32>` latency values for the visible tags.
- Added `page_node_latency_snapshot_preserves_visible_order_and_missing_values` to check order and absent values.
- No full `LiveTelemetry` clones remain in menus. Full `RouterStoreData` clone inventory remains 27 = 4 read-only, 21 checked mutation candidates, 2 device-view snapshots.
- Exact-head run `47422959913`: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust/package gates pending.
- #99 is 75 ahead / 0 behind its base, and 75 ahead / 144 behind PR #105.


## 2026-12-04 20:56 UTC — narrowed Telegram read models and subscription export

- Canonical parent PR #99 head: `4a9458ae960d1735992cd2c3fc52afe0c831986b`; exact-head CI run `47423523291` is in progress. ShellCheck/Packager PASS; Frontend/Locale is running; Rust and ARM package gates have not completed.
- Device mutation handlers now copy only `LiveTelemetry.lan_devices` instead of cloning all live telemetry. The device snapshot constructor accepts a device slice, while preserving registry overlays, route assignment, sorting and discovery fallback.
- Server URI and WireGuard export handlers now snapshot one selected `InboundServer`, locale and configured subscription host instead of cloning the full router store.
- Server subscription export now snapshots enabled servers, configured host and format. `config_gen::build_router_subscription_payload_from_snapshot` is shared by the Telegram adapter and the existing store-based public wrapper; a parity test covers plain, base64, Clash, JSON and WireGuard formats.
- Section views now use a typed live telemetry projection. Section-node rendering reads `core_running` separately and copies only visible-page latency values in tag order; source detail likewise copies latency values only for the visible page.
- Source detail now uses a purpose-built view DTO and computes source-local node tags from detached inputs. The global tag index is built once, with a HashMap lookup for callback indices rather than repeated linear searches.
- Static scan of the current parent source: 26 full-store clone sites, 0 full-`LiveTelemetry` clone sites. Of the 26, 23 are transaction/mutation candidates and 3 belong to complex section views that still call `compile_core_config`.
- Cleanup review found no new safe orphan. Mirrored PO/POT files and language-specific docs/screenshots have distinct build or localization consumers; do not delete them based on matching basenames or file sizes.
- Next: prove a minimal, behavior-equivalent config projection for the three section views; retain mutation candidate snapshots until a separate transaction/concurrency design exists; qualify exact-head tests and target packages before promotion. No merge, installation or deployment.


## 2026-12-04 20:57 UTC — router subscription export projection

- Current #99 head: `4a9458ae960d1735992cd2c3fc52afe0c831986b`; exact-head push run `47423523291`.
- `build_router_subscription_payload_from_snapshot` now accepts server slice + configured subscription host; the original `build_router_subscription_payload(&RouterStoreData, ...)` remains as a compatibility wrapper.
- `handle_srv_sub` snapshots only enabled servers, locale, subscription host and export format, then builds the payload after releasing the store read guard. It no longer clones all `RouterStoreData`.
- Added parity coverage for plain/base64/Clash/JSON/WireGuard exports with enabled and disabled servers.
- Direct full-store clone inventory: 26 = 3 read-only section screens, 21 checked mutation candidates, 2 device-view snapshots. Full `LiveTelemetry` clone count in menus remains zero.
- Exact-head run `47423523291`: Frontend/Locale IN PROGRESS; ShellCheck/Packager PASS; Rust and target/package gates pending.
- #99 is 78 ahead / 0 behind its base, and 78 ahead / 144 behind PR #105.
- Only remaining read-only full-store clone sites in menus: `render_section_view_no_core`, `render_section_view`, `render_section_nodes`. These feed `compile_core_config` and telemetry tag resolution; audit dependencies before designing a smaller config projection. Keep the 21 checked mutation and 2 device snapshots.


## 2026-12-04 20:58 UTC — subscription projection test formatting

- Current #99 head: `222353b77f2d6c59fe236aec786f78d1273b9975`; exact-head push run `47423746260`.
- Latest source change is formatting-only in the source-tag regression assertion; no behavior or clone inventory changed.
- Current inventory remains 26 full-store clones = 3 read-only section screens, 21 checked mutation candidates, 2 device-view snapshots. Full LiveTelemetry clones remain zero in menus.
- Exact-head run `47423746260`: Frontend/Locale and ShellCheck/Packager are running; Rust and target/package gates are pending. Previous run `47423523291` was cancelled after the formatting commit.
- PR #99 is 80 ahead / 0 behind its base, and 80 ahead / 144 behind PR #105.

## 2026-12-04 20:59 UTC — exact-head qualification checkpoint

- Parent PR #99 head `222353b77f2d6c59fe236aec786f78d1273b9975`, run `47423746260`: Frontend/Locale PASS; ShellCheck/Packager PASS; Rust Full/Light and Pure-Rust audit running; qualified package gates pending.
- Parent implementation now has 26 full `RouterStoreData` clone sites and zero full `LiveTelemetry` clone sites in `menus.rs` + `tg_bot.rs`. Remaining 26 are 3 complex read-only section screens, 21 checked mutation/transaction candidates, and 2 device-view snapshots.
- New server subscription projection keeps the existing store-based public API as a wrapper and adds a detached-input helper accepting enabled servers and the configured subscription host. A parity test compares plain/base64/Clash/JSON/WireGuard outputs.
- PR #107 geo/synchronization boundary extraction head `1fce18fb2a5d33544ee6aac33c22f474b7c5995d`, run `47423749678`: Frontend/Locale PASS; ShellCheck/Packager PASS; Rust qualification running. It extracts pure country metadata into `src/geo.rs` and portable 64-bit atomic support into `src/sync_primitives.rs`; compatibility re-exports retain existing store API. It is currently dirty against the moving parent because both branches changed `store.rs`; rebase/merge after parent and child exact-head CI finish.
- Invalid clipboard-helper deletion PRs #122 and #124 were closed after frontend CI proved live imports from modal and dashboard. Keep the helper until both consumers are migrated.
- No merge, package promotion, install, router change, service restart or deployment.


## 2026-12-04 21:01 UTC — ordered HashSet deduplication and rustfmt repair

- Current #99 head: `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef`; exact-head push run `47424264602`.
- `collect_section_lists`, `collect_section_domains`, `candidate_section_group_tags` and `resolve_section_outbounds` now use HashSet-backed duplicate detection while retaining the existing Vec insertion order.
- Added tests for balancer candidate ordering, case-sensitive trimmed list/domain uniqueness and output parity.
- The previous exact-head run `47423746260` failed at rustfmt; the new commit includes the rustfmt corrections for config_gen.rs and menus.rs. Run `47424264602` must qualify the exact head.
- Full-store clone inventory remains 26 = 3 read-only section screens, 21 checked mutation candidates, 2 device-view snapshots. Full LiveTelemetry clones remain zero in menus.
- Current run: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and target/package gates pending.
- #99 is 81 ahead / 0 behind its base, and 81 ahead / 144 behind PR #105.


## 2026-12-04 21:01 UTC — ordered hash membership and exact-head CI retry

- Parent PR #99 head: `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef`.
- Section list/domain collection, candidate group tags and resolved outbound tags now use HashSet membership while retaining Vec insertion order. Tests pin first-seen ordering, case-sensitive equality, sorted proxy-group candidates and output parity.
- Device registry reconciliation also uses an IP HashSet rather than rescanning the live device vector for each registry entry; existing live duplicates remain untouched, and registry-only devices are appended once.
- Parent source inventory remains 26 full-store clone sites and zero full-`LiveTelemetry` clone sites: 23 checked mutation/transaction candidates and 3 complex section views.
- Exact-head runs `47424264602` and `47424354331` are running on the same SHA. ShellCheck/Packager passed; Frontend/Locale is in progress; Rust and ARM package qualification have not completed.
- The previous run `47423746260` failed at rustfmt only. The formatting findings were corrected in the subsequent style commit; the new exact-head runs must confirm this.
- Cleanup state unchanged: no new safe orphan; no deletion this pass. Next, finish exact-head CI and then evaluate whether the three section-view config dependencies can be projected without moving `compile_core_config` under a long-lived read lock.

 
## 2026-12-04 21:02 UTC — geo/synchronization extraction rebased

- PR #107 was closed without merge after a rustfmt-only failure caused by newer parent menu changes. Its seven-file architecture change was reapplied on current parent #99 head `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef` as Draft PR #137: https://github.com/Joka-kun/tachyon/pull/137.
- PR #137 head `de404fa2411debc096a74c449373e1a486719721`, run `47424449899` pending. It extracts geo helpers and portable 64-bit atomic compatibility into dedicated modules, retains the `config_gen` and `store` compatibility re-exports, and updates the MIPS32 audit. Eight files changed including one rustfmt-only test adjustment.
- Parent #99 head `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef`; runs `47424354331` and `47424264602` are in progress. Do not mark the parent qualified yet.
- Current canonical open work: parent #99 and PR #137. All duplicate Telegram projection PRs (#110, #114, #116, #117, #133, #136) are closed; their accepted code is integrated into #99.
- The page-only latency/compact `render_source_view` projection and HashSet-backed device registry merge were completed in the 21:04 update below. Avoid more branches until #99/#137 CI settles.

## 2026-12-04 — consolidated device projection and qualification checkpoint

### Current qualified and pending branches

- Parent PR #99 source head: `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef`. Its source inventory is 26 full `RouterStoreData` clone sites (3 read-only views, 21 checked mutation/transaction candidates, 2 device transaction candidates) and zero full `LiveTelemetry` clone sites. These are structural counts, not measured speedups.
- Exact-head parent runs `47424264602` and `47424354331` are active. ShellCheck/Packager passed; Frontend/Locale and Rust qualification are still running. Previous run `47423746260` failed at rustfmt; formatting corrections are on the current head and require fresh confirmation.
- PR #119 (`411f4d83271227398341a1663647505361e25280`) passed Frontend/Locale, ShellCheck, Rust formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust/musl audit, MIPS32 and ARM64 package qualification.
- PR #120 (`90b27c1a5b68ea6103d5395bb07a73340f3e889d`) passed all checks including ARM64 package qualification.
- PR #123 (`a460a4cd4f3949da2750983f44b30ec27ee06c5b`) passed all checks including ARM64 package qualification; it is a device projection alternative pending consolidation with the more complete PR #134 stack.
- PR #130 (`17817e33837d400ae7b3d8ffdc3bab3020654583`) passed formatting, Clippy, unit tests, service-probe, Pure-Rust/musl, MIPS32 and cross-target checks; ARMv6/ARMv7 release packaging is running.
- PR #134 (`cc8cb355e1524da90c243189198089494ba28b78`) adds the device registry/routing projection on top of #130. It passed formatting, Clippy, unit tests, service-probe, Pure-Rust/musl, MIPS32 and cross-target checks; ARMv6/ARMv7 release packaging is running.

### Device projection design

Keep data and live telemetry locks in separate scopes. Snapshot only registry display fields, first-match route indexes and exclusions; pass the owned LAN device vector into the collector. Use a HashSet for live/registry IP deduplication. Keep the full configuration candidate only in the two mutation handlers that must call `commit_and_reload`. Preserve the existing first-section route precedence, live metadata precedence, sorting and callback indices. Do not claim runtime speedup without measurements.

### Cleanup decision

The proposed deletion of `fe-app-tachyon/src/helpers/copyToClipboard.ts` was rejected. It has live imports from `fe-app-tachyon/src/partials/modal/renderModal.ts` and `fe-app-tachyon/src/tachyon/tabs/dashboard/initController.ts`; the duplicate deletion attempt caused missing-module failures. PR #129 was closed without merge. Keep the helper until both consumers are migrated to a verified replacement. No file deletion was merged in this pass.

### Next work

1. Finish exact-head CI and ARM package gates on #99, #130 and #134.
2. Reconcile the stacked branches and close redundant device implementations only after the selected stack is green.
3. Evaluate the three remaining section-view configuration snapshots without moving `compile_core_config` under a long-lived read lock.
4. Add allocation/lock-duration/latency measurements on target hardware before reporting numerical performance gains.
5. Continue cleanup only with import, build and runtime evidence; do not delete files based on names or size.

## 2026-12-04 21:04 UTC — latest Telegram projection pass

- Parent PR #99 current head: `c9f1304585d00e7517f4d0b5b88821758ee3c01b`. This includes the compact source-detail projection, visible-page node latency snapshots, O(1)-average exit-tag indexing, FPTN-only credential snapshots, LAN registry IP-set merge, and ordered HashSet deduplication for section lists/domains, balancer candidates and resolved outbound tags.
- The source-detail refactor replaces the full selected `OutboundSource` clone with display-only fields plus the existing tag-input projection. It no longer clones the complete node-latency map; only the current page is sampled. Cached-node duplicate/order behavior is covered by tests.
- The device registry merge now builds one IP set from live devices, then appends registry-only devices in expected linear time rather than repeatedly scanning the growing vector.
- Section projection collectors now preserve first-seen ordering while using HashSet membership. The configured balancer order remains first; discovered Clash groups remain sorted. Tests assert order and case-sensitive distinctions.
- The previous exact-head run `47424264602` passed ShellCheck/Packager and Frontend/Locale but stopped at one rustfmt line in `resolve_section_outbounds`. That line was formatted in `c9f1304`; exact-head run `47424795752` is in progress. Rust tests and package qualification are not yet confirmed.
- Current static inventory: 26 full `RouterStoreData` clone sites remain in `src/tg_bot/menus.rs`; no full `LiveTelemetry` clone sites remain. The remaining three read-only full-store clones are complex section views that still call `compile_core_config`; the rest are transactional mutation candidates. Do not trade shorter clones for long-lived read locks without measurement.
- Cleanup qualification: #80 and #82 each previously passed all four CI gates but remain unmerged. #83's `tmp_msg.txt` deletion remains held while diagnostics PR #103 is open. Clipboard-helper deletion PRs #122/#124 were closed after confirming live imports. Duplicate node-latency and LAN-merge PRs #131/#135 were closed after their changes were ported into #99.
- No merge, release, install, service restart, router change or deployment. Next: finish exact-head CI, then profile the remaining section-view compile/config path before considering a broader immutable/Arc-backed store snapshot redesign.


## 2026-12-04 21:04 UTC — final rustfmt correction for HashSet collectors

- Current #99 head: `c9f1304585d00e7517f4d0b5b88821758ee3c01b`; exact-head push run `47424795752`.
- Run `47424264602` passed Frontend/Locale and ShellCheck/Packager but failed rustfmt on one long `is_urltest` expression in `resolve_section_outbounds`.
- The exact formatting correction is now committed. Current run `47424795752`: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust/package gates pending.
- Clone inventory unchanged: 26 full-store clones (3 read-only, 21 checked mutation, 2 device snapshots); zero full LiveTelemetry clones in menus.
- #99 is 83 ahead / 0 behind its base, and 83 ahead / 144 behind PR #105.

## 2026-12-04 21:04 UTC — Telegram projection branches consolidated

- PR #131 (visible section-node latency snapshot) and PR #135 (LAN registry IP HashSet) are closed without merge; their code and regression tests are present in parent PR #99. Keep only the parent implementation to avoid duplicate stacked diffs.
- Parent #99 head `c9f1304585d00e7517f4d0b5b88821758ee3c01b`; exact-head CI run `47424795752` is active. ShellCheck/Packager PASS; Frontend/Locale running; Rust and ARM package qualification pending.
- The previous exact-head run `47424264602` failed only at rustfmt on the section outbound subscription-type predicate; commit `c9f1304` applies that line-wrap correction. Await the current run before marking the parent qualified.
- The three remaining read-only full-store clones are the section detail wrappers and section-node renderer. The source detail path already uses a compact projection and visible-page latency snapshot.
- No merge, package install, router change, service restart or deployment.

## 2026-12-04 — geo and synchronization primitive extraction

- PR #137 extracts geographic metadata parsing into `src/geo.rs` and portable 64-bit atomic handling into `src/sync_primitives.rs`. Compatibility re-exports remain at `config_gen::detect_country_code` and `store::PortableAtomicU64`; no dependency or store-schema changes. Focused country-code and fallback-atomic tests are included.
- PR #137 exact-head run `47424449899` is pending. Its base branch is now behind the current parent #99 head, so reconcile/rebase before treating it as mergeable.
- Parent #99 head is `c9f1304585d00e7517f4d0b5b88821758ee3c01b`; exact-head run `47424795752`: ShellCheck/Packager PASS, Frontend/Locale running, Rust pending.
- PR #130 exact-head run `47422263081`: formatting, Clippy, tests, service-probe, Pure-Rust/musl, MIPS32 and cross-target checks PASS; ARMv6/ARMv7 release packaging remains in progress.
- PR #134 exact-head run `47423039811`: ShellCheck/Packager, Frontend/Locale, formatting, Clippy, tests, service-probe, Pure-Rust/musl, MIPS32 and cross-target checks PASS; ARMv6/ARMv7 release packaging remains in progress.
- PR #119 completed all checks including ARM64 package qualification. PR #120 and #123 also completed all checks including ARM64 package qualification; #123 is a parallel device projection implementation pending consolidation with #134.


## 2026-12-04 21:05 UTC — core-config read projection

- Parent PR #99 head: `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`.
- Added `RouterStoreData::core_config_projection()`, which copies the complete set of fields consumed by `compile_core_config` but omits UI/runtime-only `guest_mode`, `device_registry` and `applied_migrations`.
- All three complex section screens now compile outbound state from this detached projection rather than cloning the full store. This avoids copying the potentially large LAN registry while preserving the config compiler's input shape.
- Added a parity test that compiles both the full store and the projection with non-default section/condition state and populated UI-only fields, then asserts identical Core JSON.
- Static inventory is now 23 full-store clone sites in `menus.rs`; all 23 are checked mutation/transaction candidates. There are zero full-store clones in read-only screens and zero full-`LiveTelemetry` clone sites.
- Exact-head CI run `47425049361` is in progress. ShellCheck/Packager PASS; Frontend/Locale is running; Rust formatting, Clippy, tests, cross-target and package gates are not yet confirmed.
- Next: qualify the parity test in Full and Light builds, then retain the transaction snapshots unless a separate safe transaction API is designed. No merge, installation or deployment.


## 2026-12-04 21:05 UTC — section screens use a Core-config-only projection

- Parent PR #99 exact head: `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`; exact-head CI run `47425049361`.
- Added `RouterStoreData::core_config_projection()`. It starts from inert `empty_base()` and copies the inputs used by `config_gen::compile_core_config`: settings, sections, conditions, outbound sources, balancers, outbound groups, servers, parental profiles/schedules and Telegram config.
- It intentionally omits guest-mode state, LAN device registry and applied-migration markers. Source audit found no config-generator reads of those fields; the tag-display snapshot reads only sections, sources, balancers and servers, all retained by the projection.
- `render_section_view_no_core`, `render_section_view` and `render_section_nodes` now use this projection instead of cloning the full `RouterStoreData`.
- Added parity test comparing compiled Core config from the full store and the projection while populating UI-only fields. This is a behavior-parity test, not a numeric speedup claim.
- Static scan of `src/tg_bot/menus.rs`: full-store clone sites reduced from 26 to 23. The three read-only section screens no longer clone the full store; all 23 remaining sites are state-changing/checked mutation candidates and remain untouched.
- Full `LiveTelemetry` clone sites in menus remain zero.
- Exact-head run `47425049361`: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS at last inspection; Rust and target/package gates not yet confirmed.
- Tree audit at the exact head: 632 tracked blobs / 29,419,341 bytes; only the two known PO/POT locale-mirror duplicate groups. No new safe orphan or generated artifact was found.
- No file deletion, merge, package promotion, install, service restart, router change or deployment. Next: qualify exact-head CI, then inspect mutation candidate boundaries without weakening stale-state/transaction checks.


## 2026-12-04 21:07 UTC — Core config projection removes final read-only menu clones

- Current #99 head: `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`; exact-head push run `47425049361`.
- Three section screens now call `RouterStoreData::core_config_projection()` rather than cloning the full store.
- The projection retains exactly the fields read by `compile_core_config_with_rt_dir`: settings, sections, conditions, outbound sources, balancers, outbound groups, servers, profiles, schedules and Telegram config.
- It omits UI/runtime-only guest mode, device registry and applied migration markers. A parity test compares generated Core config from the full store and the projection.
- Review requested non-empty fixture values for every copied collection; the current parity test only populates sections/conditions plus UI-only markers, so the test should be expanded before accepting this abstraction.
- Direct full-store clone inventory in menus: 23 = 0 read-only, 21 checked mutation candidates, 2 device-view snapshots. Full `LiveTelemetry` clone inventory: zero.
- Exact-head run `47425049361`: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and target/package gates pending.
- #99 is 86 ahead / 0 behind its base, and 86 ahead / 144 behind PR #105.

## 2026-12-04 21:06 UTC — core configuration projection

- Parent PR #99 head `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`; exact-head CI run `47425049361` is active. ShellCheck/Packager passed; Frontend/Locale is running; Rust and ARM package gates are pending.
- All three read-only section screens now call `core_config_projection()` rather than cloning the complete `RouterStoreData`. The projection retains settings, sections, conditions, sources, balancers, outbound groups, servers, profiles, schedules and Telegram configuration; it omits guest-mode state, LAN device registry and applied-migration markers.
- Added a parity test that compiles the full store and the projection with populated UI-only state and asserts identical core configuration output.
- Updated structural inventory: 23 explicit full-store clone expressions remain (21 mutation candidates and 2 device transaction candidates), 3 read-only core-config projections replace the former read-only clones, and zero full `LiveTelemetry` clones remain.
- GitHub currently reports parent PR #99 as not mergeable against its base. Keep it Draft; do not merge until the base conflict is resolved and exact-head CI is green.
- Next: profile projection allocations and determine whether a generation-keyed projection/config cache is justified. Centralize invalidation across every successful configuration mutation before adding any cache.
- No release, installation, router configuration change, service restart or deployment.



## 2026-12-04 21:08 UTC — rustfmt-only CI correction

- Parent PR #99 head advanced to `85c2ff7e8d31b77e5e4c90fa651405c0fb6b70f0`.
- Previous exact-head run `47425049361` passed ShellCheck/Packager and Frontend/Locale, then failed at `cargo fmt --all --check` only. Diagnostics were: one extra blank line before the parity test module, one formatter line-wrap in the projected-config assertion, and one line-wrap in `core_config_projection`.
- Formatting-only corrections were committed in `f141b52` and `85c2ff7`; no behavior changed.
- New exact-head run `47425662762`: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and ARM package gates pending.
- Static full-store clone inventory remains 23 in `menus.rs`; all are mutation/transaction candidate paths. Full `LiveTelemetry` clone sites remain zero.
- Await exact-head formatting, Clippy, tests, cross-target and package results before promotion. No merge or deployment.


## 2026-12-04 21:09 UTC — Core projection parity test formatting

- Current #99 head: `85c2ff7e8d31b77e5e4c90fa651405c0fb6b70f0`; exact-head push run `47425662762`.
- Run `47425049361` passed Frontend/Locale and ShellCheck/Packager but failed rustfmt in the new Core projection parity test and the `outbound_sources.clone_from` line.
- Applied the exact formatting corrections in `src/config_gen.rs` and `src/store.rs`.
- Current run `47425662762`: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust/package gates pending.
- Clone inventory remains 23 = 0 read-only, 21 checked mutation candidates, 2 device-view snapshots; full LiveTelemetry clones remain zero.
- #99 is 89 ahead / 0 behind its base, and 89 ahead / 144 behind PR #105.


## 2026-12-04 21:12 UTC — Core projection parity test compatibility correction

- Current #99 head: `52309579f8c78833e1e26296cd632dc64ec63079`; exact-head run `47425900652`.
- Latest source correction changes the guest-view test locale to `data.telegram.language` (the current source of Telegram locale) and compares projected LAN-device values through serialized JSON because the device type does not implement `PartialEq`.
- Core projection remains active: three section screens use `core_config_projection()`; 23 full-store clones remain = 21 checked mutation candidates + 2 device-view snapshots; zero read-only full-store clones and zero full LiveTelemetry clones remain in menus.
- Exact-head run `47425900652`: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and target/package gates pending.
- Integration state: PR #111 is closed. PR #119 is open and based on an earlier #99 parent plus #107; compared with current #99 it is 39 ahead / 153 behind. Reconcile only after the current #99 and #119 source branches are separately qualified.
- PR #99 is 90 ahead / 0 behind its base, and 90 ahead / 144 behind PR #105.


## 2026-12-04 21:11 UTC — parent projection test compatibility correction

- Parent PR #99 advanced to `52309579f8c78833e1e26296cd632dc64ec63079`.
- Follow-up commit `5230957` corrects two pre-existing Telegram projection assertions: locale is set on `telegram.language` (not `settings.language`), and `LanDevice` snapshot parity is compared through serialized values rather than requiring `PartialEq`.
- The Core config projection, its three renderer call sites and its full-vs-projected config parity test remain present.
- Exact-head run `47425980201`: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and ARM package gates pending.
- Static scan remains 23 full-store clone sites in `menus.rs`, all in state-changing/checked mutation paths; zero full LiveTelemetry clones.
- PR #137 is the current Geo/synchronization extraction child but is based on older parent head `30b46bf`; rebase only after #99 exact-head qualification.
- No new deletion candidates, merges or deployments.

## 2026-12-04 21:10 UTC — latest parent qualification checkpoint

- Parent PR #99 head `52309579f8c78833e1e26296cd632dc64ec63079`; exact-head CI run `47425900652` is active. ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and ARM package gates have not completed.
- The latest parent changes correct two Telegram projection test assertions: guest-mode language is read from the Telegram configuration, and LAN-device projection parity compares serialized device values so it does not depend on feature-specific `PartialEq` derives.
- The Core config projection is now used by all three read-only section screens. Current menu inventory remains 23 explicit full-store clones (21 mutation candidates, 2 device transaction candidates), 3 config projections, and zero full LiveTelemetry clones.
- GitHub reports PR #99 as `mergeable=false` (`dirty`) because its target branch has advanced; do not merge. Reconcile the base after the active parent branch stabilizes.
- Test-quality follow-up: populate non-empty fixtures for every retained projection collection (sources, balancers, outbound groups, servers, profiles, schedules, Telegram) so the parity test proves each copied collection is retained, not merely that empty defaults compile identically.
- No release, package installation, router configuration change, service restart or deployment.



## 2026-12-04 21:14 UTC — current parent and architecture-child CI

- Parent PR #99 head: `a86f69655346962db89dc138522ffbd9a99038c0`. It applies the exact rustfmt correction for the active-node RTT expression reported by parent run `47425900652`. That run had ShellCheck/Packager and Frontend/Locale PASS, then stopped at `cargo fmt --all --check`; compilation/tests were not reached.
- New parent exact-head run `47426558104`: ShellCheck/Packager PASS; Frontend/Locale running; Rust and ARM package gates pending.
- Architecture child PR #137 head: `7914893e994a650a86d9fbc041d4fcf270469a5a`; it fixes a separate rustfmt-only extra blank line from its prior run. New exact-head run `47426566459`: ShellCheck/Packager PASS; Frontend/Locale running; Rust pending.
- PR #137 remains based on old parent `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef`; rebase only after parent #99 exact-head qualification.
- Parent #99 Core-config projection remains in place: three read-only section full-store clones removed; 23 mutation/transaction candidate clones retained; full LiveTelemetry clones remain zero.
- No merge, deletion, package promotion or deployment.

## 2026-12-04 21:14 UTC — current branch qualification

- #99 current head `a86f69655346962db89dc138522ffbd9a99038c0`; run `47426558104`: ShellCheck/Packager PASS, Frontend/Locale running, Rust and package gates pending. Static menu inventory remains 23 checked full-store mutation snapshots, zero read-only full-store clones and zero full LiveTelemetry clones.
- #120 was closed unmerged as superseded by #99. Its page-scoped node-latency helper and tests are already in the canonical parent; no unique changes were discarded.
- #137 geo/synchronization candidate head `7914893e994a650a86d9fbc041d4fcf270469a5a`; run `47426566459`: ShellCheck/Packager PASS, Frontend/Locale running, Rust/package gates pending. It is still based on old #99 head `30b46bf` and is not mergeable against current #99.
- Device projection r6 run `47426368614` was cancelled; do not treat it as qualification. Keep its one-commit refactor as a review candidate only, and do not create another device branch.
- #105 and #125 remain qualified on their exact recorded heads; #125 includes the earlier #99 parent `33e61a5`, not the current #99 head.
- #110, #123, #130, #134 and #135 are closed unmerged as superseded. No new source-file deletion, merge, package promotion or deployment.


## 2026-12-04 — section projection and current qualification checkpoint

- PR #99 head `a86f69655346962db89dc138522ffbd9a99038c0` on `qualification/product-upstream-pure-rust-telemetry-snapshot-20261204`; base remains `qualification/product-upstream-background-snapshot-optimizations-20261204`.
- Three remaining read-only section screens now use `RouterStoreData::core_config_projection()`; the menu inventory is 23 direct store clones, all transaction snapshots (21 ordinary mutation candidates + 2 device-section/block transactions), with 0 read-only full-store clones. No full `LiveTelemetry` clones remain in Telegram menus.
- `core_config_projection` is parity-tested against `compile_core_config`; it omits guest mode, device registry and migration markers while retaining config-generation inputs. Review follow-up: copy only `telegram.bot_proxy_section`, not the whole `TgBotConfig` (which includes bot credentials, admin IDs and webhook secret); `compile_core_config` reads only the proxy-section field.
- The LAN registry merge now uses a `HashSet` for membership rather than repeated linear scans, with first-seen device behavior preserved.
- Exact-head run `47426558104`: ShellCheck/Packager PASS, Frontend/Locale PASS, rustfmt PASS; Clippy is running, unit tests and target/package gates are pending. Keep PR Draft until one exact head passes all checks.
- Repo cleanup audit: 632 tracked blobs, no temporary/backup/cache/build-output artifacts. Identical PO/POT catalogs are consumed by Frontend and LuCI, so retain them.
- Next bounded source follow-up after #99 qualifies: narrow `run_ai_doctor_with_core` to a small summary snapshot (settings provider/model/proxy mode, enabled section labels/types and required live scalars); separately project `run_fakeip_probe` settings. Keep rollback/transaction candidate clones until delta-transaction semantics are designed.


## 2026-12-04 21:18 UTC — feature-gate Core projection for Light builds

- Parent #99 Clippy run `47426558104` reached Clippy after rustfmt passed, then failed on `dead_code`: `core_config_projection` is used by Telegram menus and tests, but not by the Light production feature set. Unit tests and later gates were skipped.
- Added `#[cfg(any(feature = "tg-bot", test))]` to the projection method. Telegram builds retain the method; test builds retain parity coverage; non-Telegram production builds no longer compile an unused helper.
- Parent #99 exact head: `4c5cb822391f2ab53b2caef223ab16d98bc49372`; exact-head run `47427285511` is in progress.
- PR #137 remains stale-base at `30b46bf`. Its prior compile errors include missing parent-added subscription helper and older test/guard code. Rebase it onto the qualified parent rather than applying parent fixes a second time.
- The Core config projection semantics and 23 remaining mutation candidate clones are unchanged. No file deletion or deployment.


## 2026-12-04 21:20 UTC — Light feature-gate fix

- PR #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372`; exact-head run `47427285511`.
- Previous run `47426558104` passed ShellCheck, Frontend and rustfmt, then Clippy failed in the Light binary because `core_config_projection` was compiled but unused outside `tg-bot`. Current commit gates the method with `cfg(any(feature = "tg-bot", test))`: production Full uses it, production Light omits it, and test builds retain parity coverage.
- Current run: ShellCheck PASS; Frontend/Locale IN PROGRESS; Rust and target/package gates pending.
- Menu inventory remains 23 transaction snapshots (21 ordinary mutations + 2 device-section/block transactions), with 0 read-only full-store clones and 0 full LiveTelemetry clones.
- Review follow-up remains: narrow the Telegram part of the projection to `bot_proxy_section` only; production `compile_core_config` does not need bot token, admin IDs, webhook secret or notification settings.


## 2026-12-04 21:22 UTC — Clippy checkpoint

- Exact-head run `47427285511` on PR #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372`: ShellCheck/Packager PASS, Frontend/Locale PASS, rustfmt PASS, Clippy Full/Light PASS.
- Unit tests are in progress. Service-probe, Pure-Rust musl dependency, MIPS32 atomic, musl cross-target and ARMv6/ARMv7 package steps remain pending.
- Keep the branch frozen until the exact-head run reaches a terminal state; prior concurrent commits repeatedly cancelled CI before Rust checks.


## 2026-12-04 21:23 UTC — parent qualification passed core Rust gates

- Parent #99 exact head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run `47427285511`.
- Passed: rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit and MIPS32 64-bit atomic compatibility.
- Current stage: musl cross-compilation targets IN PROGRESS; frontend and ShellCheck/Packager already PASS. ARMv6/ARMv7 package build is pending.
- No merge, release or deployment until cross-compilation and real ARM package gates finish.


## 2026-12-04 21:25 UTC — musl cross-target qualification passed

- Parent #99 exact-head run `47427285511` on `4c5cb822391f2ab53b2caef223ab16d98bc49372` passed musl cross-compilation targets in addition to the already-passed frontend, ShellCheck, rustfmt, Clippy, tests, service-probe, Pure-Rust dependency and MIPS32 gates.
- Frontend assets were downloaded successfully.
- Current stage: real ARMv6/ARMv7 release binary build and package IN PROGRESS.
- Do not mark the parent fully qualified until ARMv6/ARMv7 packaging completes and any separate qualified ARM64 artifact/source-provenance gate is checked.
