# ROADMAP — Tachyon Fork

Last updated: 2026-12-04 19:25 UTC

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

- Current branch head: 5ed0ab88fccfab8834033b8f42725e22b6c0b204. Exact-head run 47407906612 is in progress; do not mark #99 qualified until Rust, tests, cross-target checks and the required package jobs complete.
- The typed TelemetryStoreSnapshot copies only identity, display and association data needed for telemetry. Tag-display-only paths do not copy AdGuard inline-rule inputs. Production AdGuard ingestion receives a detached InlineRulesInputSnapshot; store-shaped compatibility adapters remain test-only.
- Telegram notification consumers now use the snapshot-based map and resolver APIs. Telegram node selection now builds its tag snapshot under a short read lock instead of cloning the full RouterStoreData.
- Failure history: head 619fed failed Rust compilation because five Telegram call sites still used removed store-shaped helpers; 6c86535 migrated those call sites. Head 6c86535 then failed only rustfmt in src/tg_bot.rs; c3cc11f applied the formatter's output. Head 5ed0ab adds the remaining node-selection clone reduction.
- Current PR diff spans src/adguard_hosts.rs, src/store.rs, src/tg_bot.rs, src/tg_bot/menus.rs and src/ubus_bridge.rs. The PR description's earlier one-file scope is stale and must be corrected before review.
- #99 remains substantially behind its intended parents: #91→#99 36/103, #96→#99 41/120 and #90→#99 41/80 (ahead/behind). Standalone CI cannot qualify the combined branch. Reconcile #91 and #96 first, then rebase #99 and resolve the shared src/store.rs, src/adguard_hosts.rs and src/tg_bot.rs changes explicitly.

### Other active branches

- #93 UBUS CLI extraction: run 47395048572 passed 4/4 on its recorded head, but #84→#93 remains 52/13 and #93 overlaps #90 in src/ubus_bridge.rs. Reconcile before combining.
- #97, #98 and #100 have 4/4 exact-head runs on older #90 ancestry only. Current comparisons to #90 are 24/52, 20/51 and 3/52. Rebase and rerun combined CI after #90 is stable.
- #103 latency-reason diagnostics: run 47398290924 passed 4/4 on its recorded head. Keep this UI/test-only diagnostic change separate from backend runtime work.
- Parser work remains #48→#87→#95, with #89 and #92 as related branches. Avoid timestamp-only PO/POT churn; reconcile parser branches only when their actual source changes require it.

### Execution order

1. Finish exact-head run 47407906612 on #99 head 5ed0ab88. Inspect any failure before editing.
2. Integrate #91 and #96 on the qualified #90 base; resolve their overlapping files and run combined-head Full/Light CI.
3. Rebase #99 onto that combined parent. Resolve source conflicts with minimal hunks; do not copy whole files from main or another stale branch.
4. Reconcile #93 onto current #84, then combine with #90 only after reviewing the shared ubus_bridge changes.
5. Rebase #97, #98 and #100 onto current #90 and run exact combined-head CI.
6. Correct PR descriptions so their stated scope matches their actual changed-file lists.
7. Only after the graph is stable, run same-device before/after benchmarks for CPU, allocations, RSS, lock wait/hold and request latency.

### Branch-churn control

- Freeze new optimization and promotion branches until the current DAG is reconciled.
- Generated PO/POT timestamp-only commits must not trigger repeated rebases when source behavior is unchanged. Preserve real translation updates and separate frontend/LuCI packaging paths.
- Batch compatible edits and run exact-head CI once. Do not force-push active branches or commit while their CI is running.
- Keep transaction candidate clones that protect checked writes; do not replace them with long-lived writer-blocking locks.

## P1 — measured optimization and adoption

- Inventory remaining full-store and telemetry clones by call path. Classify each as avoidable read projection, checked transaction candidate, or behaviorally necessary copy before changing it.
- Keep route-explain snapshots complete: the engine path reads DNS/IPv6/firewall/TUN settings and outbound-source metadata.
- Keep protocol decoder extraction incremental, with explicit imports and golden tests per decoder family.
- Evaluate mature alternatives before custom code: official Rust rmcp for MCP only after adapter, feature, cross-target and RAM checks; uhttpd-mod-ubus only as an OpenWrt-specific adapter; native ipkg-build and apk mkpkg for package assembly. Retain the current Tokio HTTP host and regex implementation until alternatives pass compatibility and resource benchmarks.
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
