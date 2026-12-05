# ROADMAP — Tachyon Fork

Last updated: 2026-12-05

> Execution plan, not an activity log. Live SHAs and CI belong in [PROJECT_STATUS.md](PROJECT_STATUS.md); design decisions belong in [ARCHITECTURE.md](ARCHITECTURE.md) and [ENGINEERING_NOTES.md](ENGINEERING_NOTES.md); file-retention evidence belongs in [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Target architecture

- One Rust control-plane daemon; separately managed upstream `tachyon-core` data plane.
- Native OpenWrt procd/UCI/ubus integration; retain the Entware init boundary.
- REST, UBUS, MCP and Telegram remain thin adapters over shared domain operations.
- One canonical state owner, checked mutation transactions and one lifecycle owner for install, backup and rollback.
- Preserve config JSON, routing, DNS, WireGuard, firewall, UCI/LuCI batch-edit/apply, external UCI-change detection, backup/rollback and restart semantics.
- Do not add microservices, a database, broker, second supervisor, web framework or speculative abstraction. Do not modify upstream Core.
- Prefer mature existing components only when compatibility, security, target footprint and operational cost are demonstrated.
- The installed HomeLab is not the architecture baseline or source of truth. Derive the target from repository source, upstream history, standards and explicit product requirements.

## P0 — qualify the parent-first architecture

1. **Parent PR #119 is qualified at `e3a85107`.** Exact-head run `47448913835` passed all four jobs, including Rust/Pure-Rust, cross-target and ARM64 package checks. Keep the parent Draft; do not merge without explicit authorization.
2. **Rebase child PRs individually.** After the parent qualifies, refresh each child against that exact SHA. Parent or sibling CI never qualifies a child. Review the actual diff after rebase and preserve one implementation per concern.
3. **Resolve correctness-sensitive children before promotion:**
   - #180 — serialize mirror publication and move cache/file I/O outside the Store read lock; preserve Telegram UCI serialization and prove there is no stale/out-of-order JSON/UCI publication. #168 is the superseded predecessor.
   - #174 — rebase imported section maps on the currently committed Store; preserve conflict and rollback semantics.
   - #170 — keep synchronous Store lock accessors available only where test/config-history feature gates require them.
   - #157/#161 — subscription and panel-auth updates using the existing process-local revision model; retain only unique behavior from older #153/#154 branches.

   #168 and #174 are complementary: the mirror lock must serialize publishers, while imported section maps must be rebased onto the current committed Store inside the publication path. Add an interleaving test proving an older imported map cannot overwrite newer committed fields.
4. **Qualify performance children independently:**
   - #182 — lazy component-CLI Store snapshot (current-parent replay; all four exact-head jobs pass, Draft pending review).
   - #148 — fw4 flow-offload settings projection.
   - #186 — combined snapshot-listing metadata fast path and streaming envelope; preserve native/wrapped/legacy parsing, skip large payloads, and reject duplicate `profile` keys.
   - #178 — narrow config-validation settings projection; keep the config_gen transitive read-set explicit and verify full/projected output parity.
   - #156 — bounded Telegram observer deduplication; verify Live-lock hold time and notification parity.
   - #181 — source-only snapshot for the node-status report (current-parent replay; all four exact-head jobs pass).
   - #183 — iterative in-place JSON redaction to avoid recursive traversal depth and redundant owned-tree copies.
   - #190 — LAN client bypass-IP projection; release the Store guard before DHCP/ARP discovery and replace nested scans with HashSet membership.
5. Close superseded PRs only after their unique behavior has been reconciled. Keep closed branches for audit; do not merge duplicate implementations. #159/#167 are superseded by #182; #169 by #181; #172 by #174; #173 is closed after the parent adopted direct future boxing.
6. Keep canonical project documentation in PR #42. Port required status updates there and remove duplicate ROADMAP/PROJECT_STATUS/ENGINEERING_NOTES edits from code PRs before promotion.

## P1 — architecture and performance

- Keep mutation candidates and rollback/export snapshots complete until a delta-transaction design proves equivalent validation, persistence, conflict detection and recovery behavior.
- For read-only paths, snapshot only the fields the view consumes. Release Store/Live guards before Core requests, filesystem work, parsing, sorting, rendering, notification delivery or other I/O.
- **Already implemented in #119:** the process-local Store revision guard rejects stale candidates before expensive validation and again before publication. External replacement paths carry a revision captured before parsing/loading.
- **Already implemented in #119:** UBUS config validation uses `core_config_projection()` and reuses the planner's compiled Core config instead of cloning the full Store and compiling twice.
- **Already implemented in #119:** Route Explain uses the shared snapshot path in API, AI Doctor and UBUS adapters; MCP uses the corresponding state-based helper. Do not create another projection implementation for these callsites.
- **Already implemented in #119:** AI Doctor v4 heap-pins its large analysis future at the public wrapper and constrained-stack test callsites. Keep the 512 KiB test stack limit; do not hide stack regressions by increasing it.
- **Qualified in #181:** `build_nodes_status_report` now uses only an owned `outbound_sources` snapshot. All four exact-head jobs pass; preserve tag collision handling, visibility, event/log matching, redaction and JSON output. Keep Draft pending review.
- **Qualified in #182:** independent component CLI commands no longer clone the full Store; all four exact-head jobs pass. Keep the four-command Store-dependent allowlist explicit.
- **Pending in #178:** narrower config-validation settings projection; `core_config_projection` is test-only because production route adapters use state-based helpers. Exact-head Rust qualification is running.
- **Pending in #180:** mirror publication is serialized by a per-state mutex and cache/file I/O runs after the Store guard is released. The exact-head rerun must prove Telegram UCI serialization parity after an earlier run exposed an `admin_ids` representation regression.
- **Pending in #183:** iterative in-place redaction must preserve sensitive-key, null/empty string and `[REDACTED]` semantics while avoiding recursive traversal.
- **Pending in #190:** the LAN clients path snapshots only excluded IPs, releases the Store guard before DHCP/ARP discovery, and uses HashSet membership. Exact-head CI is running.
- **Pending in #186:** qualify the combined metadata-only snapshot fast path and streaming envelope against native, wrapped and legacy fixtures, large payloads and duplicate profile-key cases. The bounded-allocation regression asserts under 512 KiB for two 4 MiB ignored payloads; latest head `66c45b3` has ShellCheck PASS, Frontend running and Rust/package checks pending.
- **Pending in #178:** use a narrower settings projection for config validation; keep the compiler's transitive field list explicit and prove projected/full output and diagnostics parity. Default-build `core_config_projection` gating was corrected in head `b817966`; Frontend/ShellCheck pass and Rust checks are running.
- Keep the observer's notification policy separate from its data snapshot. Preserve notification ordering, category parity and quiet-hours behavior while reducing lock duration and duplicate work.
- Avoid full-store JSON serialization for optimistic concurrency when the process-local revision already provides the required conflict check.
- Split large modules only along cohesive ownership boundaries with explicit dependencies and characterization/golden tests. File length alone is not a reason to split.
- Build-versus-adopt: evaluate official Rust `rmcp` behind the existing MCP adapter; require protocol parity, minimal features/dependency tree, cross-target builds and measured binary/RAM impact. Keep Tokio HTTP and current regex until an alternative has a demonstrated net benefit. `uhttpd-mod-ubus` is an OpenWrt UBUS edge, not a replacement for LuCI, REST and MCP. Evaluate `apk mkpkg` against exact package/install parity before replacing the current packager.
- No numeric runtime speedup claims without same-device before/after benchmarks.

## P2 — cleanup

- Latest exact parent tree audit: 637 tracked blobs / 29,547,083 bytes. The only duplicate-content groups are active frontend/LuCI PO/POT locale mirrors; no suspicious temp/backup/cache paths or additional safe orphan was established.
- Retain generated assets, locale catalogs, screenshots, fixtures, contracts, package/build scripts and OpenWrt/Entware integration files.
- Delete only after checking tracked references, generators, tests, package inputs, install/uninstall scripts and runtime consumers on the exact candidate commit.
- No product files were deleted in the current continuation. See [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Acceptance gates

- Exact-head Full/Light formatting, Clippy and unit tests; service-probe prerequisites; Pure-Rust musl audit; MIPS32 atomic compatibility; all required cross-compilation targets.
- ARMv6/ARMv7 and ARM64 packages with source SHA, tested SHA, ELF architecture, payload identity and checksum provenance.
- Frontend/locale, ShellCheck, package-builder and service-hook checks.
- Regression/golden tests for config JSON, REST/UBUS/MCP contracts, transactions, backup/rollback and restart recovery.
- Same-device before/after measurements using the same binary configuration, Core version, config, edition, workload and warm-up: CPU, RSS, allocations, lock wait/hold and p50/p95 latency.

## Safety boundary

No upstream Core changes, production router writes, service restarts, package installation, release, promotion, deployment, force-push or destructive history rewrite without explicit authorization. Never bypass a service-running or workspace-integrity hold to make a test pass.
