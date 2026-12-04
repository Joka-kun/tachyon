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

1. **Architecture parent #119.** Current head `538053ae482d9133ba63396617c9e8229eb35fb7`, based on #125. Run `47438190314`: ShellCheck/Packager and Frontend/Locale PASS; Rust job is in setup. The prior observer blockers (undeclared `pending_notifications`, duplicate `return`) were fixed in this head. A redundant notification-policy copy remains under review; comment `7425970937` proposes passing the single `notify_server_switch` field into the helper. Keep Draft.
2. **Unified read-projection candidate #140.** Current head `54cf7a4a5a18a848af7710c146361193569b48af`; recorded base is #119 `e851fc7`, while #119 is now `538053a`. Compare: 5 ahead / 3 behind; GitHub reports non-mergeable until parent-first reconciliation. Diff remains exactly three source files. Run `47437403115`: ShellCheck/Packager and Frontend/Locale PASS; Rust is building ARMv6/ARMv7 packages. Keep Draft.
3. **How #140 was built and corrected.** Three-way line merge against common ancestor `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`. The initial candidate included duplicate server-client and guest-mode declarations/tests; CI `47435819407` caught them and 140 duplicate lines were removed in `2cd25af`. Rustfmt then removed two extra blank lines in `490597d`; the subsequent Clippy run `47436957561` still failed. Commit `54cf7a4` removed a duplicate `#[test]` attribute; exact-head run `47437403115` is pending. Merge commit `73a8aed` has first parent #119 head `e851fc7` and second parent initial candidate `285e97c`; no force-push.
4. **Observer integration audit.** Current #119 head `538053a` fixes the undeclared `pending_notifications` queue and duplicate `return` found on `7e68a8a`. Exact-head Rust CI is now running. One bounded copy reduction remains: the observer projection duplicates notification flags/quiet-hours with `BotNotificationPolicy`; comment `7425970937` recommends passing `notify_server_switch` explicitly and retaining only language in the projection. Validate notification parity before changing it.
5. **Legacy PRs remain open only until #140 qualifies.** #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372` passed exact-head run `47427285511` 4/4, including ARM64, but its stale-base PR is dirty. #138 head `368c620db08f5265a211559b9f72da1bdfad1f3e`; run `47437228740`: Frontend and ShellCheck PASS; Rust is building ARMv6/ARMv7 packages. Their useful source changes are represented in #140. Close #99/#138 only after #140 and its parent qualify; retain branches for audit.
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


## 2026-12-05 — observer fix and exact-head CI refresh

- #119 head `538053ae482d9133ba63396617c9e8229eb35fb7` fixes the two source blockers found on `7e68a8a`: the notification queue is declared before collection and the duplicate `return` is removed. Run `47438190314`: ShellCheck and Frontend PASS; Rust job is in setup.
- The observer projection still copies notification flags and quiet-hours values that are also copied into `BotNotificationPolicy`. However, `collect_clash_node_switch_notifications_at` reads `d.telegram.notify_server_switch`; retain that behavior by passing the policy boolean explicitly before dropping the duplicate projected field. Review comment `7425970937` records this field-level refinement.
- #140 remains at `54cf7a4a5a18a848af7710c146361193569b48af`; run `47437403115`: ShellCheck and Frontend PASS; Rust is building ARMv6/ARMv7 packages. Current #119 is `538053a`; compare is 5 ahead / 3 behind with merge base `e851fc7`, so #140 remains non-mergeable pending parent-first reconciliation.
- #138 remains at `368c620db08f5265a211559b9f72da1bdfad1f3e`; run `47437228740`: Frontend and ShellCheck PASS; Rust is building ARMv6/ARMv7 packages.


## 2026-12-05 — latest branch heads and device lock-scope refinement

- #119 current head `3746405c03dca31fa2ecee9f19cc3f69df32467e`; run `47438613573`: ShellCheck/Packager PASS; Frontend/Locale running; Rust job queued. This includes the earlier observer queue/return fix plus rustfmt. Notification-policy duplicate-field reduction remains a follow-up.
- #138 current head `55b1918339911d51154879290ffa10213402faa5`; run `47438524513`: ShellCheck/Packager and Frontend/Locale PASS; Rust job queued. Device collection now snapshots store data, releases the store guard, then reads/projects only `live.lan_devices` under the live guard; discovery, registry merging and sorting occur after release. Store and live snapshots are intentionally non-atomic.
- #140 current head `54cf7a4a5a18a848af7710c146361193569b48af`; run `47437403115`: ShellCheck/Packager and Frontend/Locale PASS; Rust is building ARMv6/ARMv7 packages. Compared with current #119 `3746405`, it is 5 ahead / 4 behind with merge base `e851fc7`; GitHub reports non-mergeable. Do not merge until parent-first reconciliation.
- Keep the device UI's eventual-consistency trade-off separate from checked mutation transactions; do not reuse these independently captured snapshots for writes.
