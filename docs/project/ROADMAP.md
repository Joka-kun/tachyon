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

1. **Architecture parent #119.** Current head `7e68a8abbb34e144eee6403a5c0f33b453fc2f4f`, based on #125. Exact-head run `47437289690`: ShellCheck/Packager PASS; Frontend/Locale is running; Rust job has not yet reported. A source audit found an undeclared `pending_notifications` queue and duplicate `return` in `observe_and_notify_events`; review comment #7425909154 records the fix required. Keep Draft.
2. **Unified read-projection candidate #140.** Current head `54cf7a4a5a18a848af7710c146361193569b48af`; its recorded parent is #119 head `e851fc7`, while #119 has since advanced to `7e68a8a`. Compare against current #119: 5 ahead / 1 behind; GitHub reports non-mergeable until parent-first reconciliation. Diff remains exactly three source files. Current run `47437403115`: ShellCheck/Packager PASS; Frontend/Locale running; Rust pending. Keep Draft.
3. **How #140 was built and corrected.** Three-way line merge against common ancestor `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`. The initial candidate included duplicate server-client and guest-mode declarations/tests; CI `47435819407` caught them and 140 duplicate lines were removed in `2cd25af`. Rustfmt then removed two extra blank lines in `490597d`; the subsequent Clippy run `47436957561` still failed. Commit `54cf7a4` removed a duplicate `#[test]` attribute; exact-head run `47437403115` is pending. Merge commit `73a8aed` has first parent #119 head `e851fc7` and second parent initial candidate `285e97c`; no force-push.
4. **Observer integration audit.** Current #119 head `7e68a8a` now contains `BotNotificationPolicy` and detached notification dispatch. It is not yet qualified: `pending_notifications` has no declaration in `src/tg_bot.rs`, and the initialization branch contains a duplicate `return`. A review comment (#7425909154) records both blockers and the redundant notification-policy copies in `BotEventObserverStoreSnapshot`. Fix and test this path before promoting the parent.
5. **Legacy PRs remain open only until #140 qualifies.** #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372` passed exact-head run `47427285511` 4/4, including ARM64, but its stale-base PR is dirty. #138 current head `368c620db08f5265a211559b9f72da1bdfad1f3e`; run `47437228740` has ShellCheck PASS and Frontend running. Their useful source changes are represented in #140. Close #99/#138 only after #140 and its parent qualify; retain branches for audit.
6. **Superseded geo/sync PR #137.** Closed without merge after confirming its geo/synchronization and platform boundaries are already in #119, observer/tests are covered by #99/#119, and its menu projection is older. Branch retained for audit.

## P1 — architecture and performance

- At #99 head `4c5cb82`, Telegram menus have 23 full-store clone sites, all in checked mutation/transaction paths (21 regular + 2 device); read-only full-store clones: 0; full-`LiveTelemetry` clones: 0. Preserve transaction snapshots until a delta-transaction design proves equivalent validation, persistence and rollback behavior.
- Keep read paths as purpose-built immutable projections. Clone only the LAN-device vector needed by device views; release the read guard before discovery, reconciliation, sorting, rendering or I/O.
- Keep geo and portable synchronization in neutral modules with compatibility re-exports; preserve MIPS32 fallback.
- Doctor, AI Doctor, FakeIP and UBUS Leak Check projections are already present in the #119 parent and are byte-identical to the superseded #139 implementation. Next bounded candidate is UBUS `handle_config_validate`: reuse `core_config_projection()` after widening its feature gate and adding Full/Light validation-report + compiled-JSON parity tests.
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


## 2026-12-05 — PR #139 superseded and parent qualification refresh

- PR #139 was closed unmerged after function-level byte comparisons against #140 head `490597d`: Local Doctor, AI Doctor, Leak Check, FakeIP and UBUS Leak Check implementations are identical; every snapshot-specific test name is present in #140. #140 also retains two Route Explain projection tests. No unique source behavior was lost.
- #140 advanced to `54cf7a4a5a18a848af7710c146361193569b48af`. Its current exact-head run `47437403115`: ShellCheck/Packager PASS; Frontend running; Rust pending. The prior head `490597d` run `47436957561` failed Clippy; latest commit removes one duplicate test attribute.
- #119 advanced to `7e68a8abbb34e144eee6403a5c0f33b453fc2f4f`; run `47437289690`: ShellCheck/Packager PASS; Frontend running; Rust pending. Static review found `pending_notifications` undeclared and a duplicate `return` in the observer; comment `7425909154` records this, and the active branch was not modified.
- #140 is 5 commits ahead / 1 behind current #119, mergeable=false. Wait for #119 to stabilize, then reconcile the parent before qualifying or merging #140.
- #138 current head `368c620db08f5265a211559b9f72da1bdfad1f3e`; run `47437228740`: ShellCheck PASS, Frontend running.
