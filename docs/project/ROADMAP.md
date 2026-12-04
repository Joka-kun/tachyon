# ROADMAP — Tachyon Fork

Last updated: 2026-12-05

> Current execution plan, not an activity log. Live SHAs and CI belong in [PROJECT_STATUS.md](PROJECT_STATUS.md); design decisions and merge evidence belong in [ARCHITECTURE.md](ARCHITECTURE.md) and [ENGINEERING_NOTES.md](ENGINEERING_NOTES.md); file-retention evidence belongs in [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Target architecture

- One Rust control-plane daemon; separately managed upstream `tachyon-core` data plane.
- Native OpenWrt procd/UCI/ubus integration; retain the Entware init boundary.
- REST, UBUS, MCP and Telegram remain thin adapters over shared domain operations.
- One canonical state owner, checked mutation transactions and one lifecycle owner for install, backup and rollback.
- Preserve config JSON, routing, DNS, WireGuard, firewall, UCI/LuCI batch-edit/apply, external UCI-change detection, backup/rollback and restart semantics.
- Do not add microservices, a database, broker, second supervisor, web framework or speculative abstraction. Do not modify upstream Core.
- Prefer mature existing components only when compatibility, security, target footprint and operational cost are demonstrated.

## P0 — qualify the unified parent-first stack

1. **Architecture parent #119.** Current head `e851fc7d34c5d866aa8f9e1a67e93733d047e31d`, based on #125. Exact-head run `47435173331`: Frontend/Locale and ShellCheck/Packager PASS; Rust unit tests are running. Keep Draft until all target/package gates pass.
2. **Unified read-projection candidate #140.** Current head `2cd25afbc4609966cc51cdee31129232015ffd7d`, based on #119 head `e851fc7`. GitHub reports mergeable/clean; diff is exactly three source files. Corrected duplicate helper/test blocks caught by the first combined CI. Run `47436386416`: ShellCheck/Packager and Frontend/Locale PASS; Rust qualification is running. Keep Draft.
3. **How #140 was built and corrected.** Three-way line merge against common ancestor `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`. The initial candidate accidentally included identical server-client and guest-mode declarations/tests twice because the line hunks were grouped differently. CI run `47435819407` caught the duplicate definitions. They were compared byte-for-byte with retained copies and the duplicate 140 lines were removed in fix commit `2cd25af`; no unique implementation or file was deleted. Merge commit `73a8aed` has first parent latest #119 head `e851fc7` and second parent initial candidate `285e97c`, with no force-push.
4. **Superseded observer implementation.** Do not port #99's `src/tg_bot.rs` or `src/tg_bot/tests.rs` changes into #140. #119 already has a narrower `BotEventObserverStoreSnapshot`, detached event/honeypot inputs and no full `LiveTelemetry` clone. #99's `BotNotificationPolicy` duplicates the notification flags and quiet-hours behavior already carried by that projection; its parity test only tests the duplicate implementation. Retain #119's observer path and tests.
5. **Legacy PRs remain open only until #140 qualifies.** #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372` passed its exact-head 4/4 run `47427285511`, including ARM64, but its stale-base PR is dirty. #138 head `1a2ba68751059175ce50a1cd9dbb81349d33be49` passed formatting, Clippy, tests, service-probe, Pure-Rust musl, MIPS32, musl cross-targets and ARMv6/ARMv7; its separate ARM64 package run `47432938522` is still running. Their useful source changes are represented in #140. Close them as superseded only after #140 exact-head CI succeeds; preserve their branches for audit.
6. **Superseded geo/sync PR #137.** Closed without merge after confirming its geo/synchronization and platform boundaries are already in #119, observer/tests are covered by #99/#119, and its menu projection is older. Branch retained for audit.

## P1 — architecture and performance

- At #99 head `4c5cb82`, Telegram menus have 23 full-store clone sites, all in checked mutation/transaction paths (21 regular + 2 device); read-only full-store clones: 0; full-`LiveTelemetry` clones: 0. Preserve transaction snapshots until a delta-transaction design proves equivalent validation, persistence and rollback behavior.
- Keep read paths as purpose-built immutable projections. Clone only the LAN-device vector needed by device views; release the read guard before discovery, reconciliation, sorting, rendering or I/O.
- Keep geo and portable synchronization in neutral modules with compatibility re-exports; preserve MIPS32 fallback.
- Next read paths: AI Doctor and FakeIP only after field-level input audit, non-empty parity fixtures and proof that Core/filesystem awaits occur outside store guards.
- Split large modules only along cohesive ownership boundaries with explicit dependencies and characterization/golden tests. File length alone is not a reason to split.
- Build-versus-adopt: evaluate official Rust `rmcp` behind the existing MCP adapter; require protocol parity, minimal features/dependency tree, cross-target builds and measured binary/RAM impact. Keep Tokio HTTP and current regex until an alternative has a demonstrated net benefit. `uhttpd-mod-ubus` is an OpenWrt UBUS edge, not a replacement for LuCI, REST and MCP. Evaluate `apk mkpkg` against exact package/install parity before replacing the current packager.
- No numeric runtime speedup claims without same-device before/after benchmarks.

## P2 — cleanup

- Latest exact cleanup tree at #99 head: 632 tracked blobs / 29,419,092 bytes. The only duplicate-content groups are active frontend/LuCI PO/POT locale mirrors. No additional orphan is established.
- Retain generated assets, locale catalogs, screenshots, fixtures, contracts, package/build scripts and OpenWrt/Entware integration files.
- Delete only after checking tracked references, generators, tests, package inputs, install/uninstall scripts and runtime consumers on the exact candidate commit.
- No file deletion was performed in this continuation. See [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md).

## Acceptance gates

- Exact-head Full/Light formatting, Clippy and unit tests; service-probe prerequisites; Pure-Rust musl audit; MIPS32 atomic compatibility; all required cross-compilation targets.
- ARMv6/ARMv7 and ARM64 packages with source SHA, tested SHA, ELF architecture, payload identity and checksum provenance.
- Frontend/locale, ShellCheck, package-builder and service-hook checks.
- Regression/golden tests for config JSON, REST/UBUS/MCP contracts, transactions, backup/rollback and restart recovery.
- Same-device before/after measurements using the same binary configuration, Core version, config, edition, workload and warm-up: CPU, RSS, allocations, lock wait/hold and p50/p95 latency.

## Safety boundary

No upstream Core changes, production router writes, service restarts, package installation, release, promotion, deployment, force-push or destructive history rewrite without explicit authorization. Never bypass a service-running or workspace-integrity hold to make a test pass.


## 2026-12-05 — parent advance and next safe UBUS candidate

- PR #138 advanced from `1a2ba68751059175ce50a1cd9dbb81349d33be49` to `586d07f9085d6aeddc127638e5ef47409c5796fd`. The two-commit advance only changes `src/tg_bot/menus.rs` to mark a test-only helper `#[cfg(test)]`; it does not overlap #139's diagnostics/UBUS files.
- PR #139 remains mergeable against the same parent branch, with a two-commit divergence from the new branch tip and no overlapping paths. Do not force-push or rewrite its history while CI is running; after exact-head CI, verify the current merge diff and rerun if GitHub requires an updated merge ref.
- New bounded candidate from source audit: UBUS `handle_config_validate` clones all of `RouterStoreData`, while `transaction::analyze_config_plan_with_compiled` consumes settings, sections, conditions, sources, balancers, outbound groups, servers, profiles and schedules; `compile_core_config` consumes the same configuration inputs. Existing `core_config_projection()` copies those fields and omits UI/device registry/applied migration state. Consider making the helper available in Light builds and using it for validation, with Full/Light validation-report + compiled-JSON parity tests.
- Do not conflate this with a proven optimization yet: the projection helper is currently gated to `tg-bot`/tests, and the transitive validation/helper field contract must be verified before implementation.
