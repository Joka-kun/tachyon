# ROADMAP — Tachyon Fork

Last updated: 2026-12-04 (UTC)

> This file is the short, actionable plan. Exact branch/CI state belongs in PROJECT_STATUS.md; source-backed findings and historical decisions belong in ENGINEERING_NOTES.md and ARCHITECTURE.md.

## Product target and invariants

- One Tachyon control-plane daemon; the upstream-owned `tachyon-core` remains a separate data-plane process.
- Keep the existing single-binary deployment model unless measurements prove a simpler alternative.
- Reuse OpenWrt-native procd, UCI, ubus, nftables and policy-routing mechanisms; retain Entware and firmware-specific adapters.
- REST, UBUS, MCP and Telegram are adapters over shared domain operations, not independent owners of business state.
- Preserve config JSON, routing, DNS, WireGuard, firewall, transaction, backup/rollback, upgrade and restart behavior.
- Keep one authoritative persistent store and one checked mutation/transaction path.
- Do not add microservices, a second database, another supervisor, frameworks or dependencies without measurable benefit.
- Never modify or replace Tachyon Core, the live router or its configuration in this project.

## Current execution gate

### Parent performance branch — PR #99

- Branch: `qualification/product-upstream-pure-rust-telemetry-snapshot-20261204`.
- Head: `4c5cb822391f2ab53b2caef223ab16d98bc49372`.
- Base: `qualification/product-upstream-background-snapshot-optimizations-20261204` at `d38745b49600e9b88c718caaaae4d6425ba86c6a`.
- Exact-head run `47427285511`: Frontend/Locale, ShellCheck/Packager, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 atomic check, musl cross-compilation and frontend asset handoff passed. Real ARMv6/ARMv7 release packaging is still running.
- GitHub currently reports the PR as non-mergeable because its base is stale. Keep Draft; do not infer qualification until the package job and artifact checks finish.

### Telegram device projection — PR #138

- Branch: `qualification/product-upstream-telegram-device-projection-r6-20261204`.
- Head: `b87645a3fa73eec425446de133386d70f4d93a3f`; base is the current #99 head above.
- The change consolidates duplicate device-view snapshots, builds route/exclusion/label indexes in one pass, and copies only the LAN-device vector from live telemetry. Store and live locks are acquired separately; host discovery and rendering happen after lock release.
- The Core-config projection now retains only `telegram.bot_proxy_section`, not bot credentials or unrelated Telegram state. Populated parity fixtures cover sources, balancers, outbound groups, servers, profiles, schedules and Telegram values.
- The previous exact-head run `47428938178` failed Clippy on a test-fixture initializer. Commit `b87645a` fixes that diagnostic. New exact-head run `47429563614` is active: ShellCheck/Packager passed, Frontend/Locale is running, and Rust/package gates are pending.
- Keep Draft until the new exact-head run and artifact gates complete. No numeric speedup is claimed.

### Existing qualified integration candidates

- PR #105 head `253032fbdacc70ab12dbe6ed0c033445e6a90250`, run `47411287623`: 4/4 PASS, including ARM64 package provenance.
- PR #125 head `15877bf2b6f4e42f69e6080e60665ee2d5b862d0`, run `47418416011`: 4/4 PASS. It contains an earlier #99 parent (`33e61a5`), not the current #99 head.
- PR #119 head `411f4d83271227398341a1663647505361e25280`, run `47421169815`: 4/4 PASS on that exact head. It carries the geo/synchronization extraction on top of the older #125/#99 stack.
- These green runs qualify only their exact historical heads. They do not qualify the current #99/#138 changes.

### Geo and synchronization boundary — PR #137

- Head: `7914893e994a650a86d9fbc041d4fcf270469a5a`; base is stale #99 head `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef`.
- It extracts country metadata into `src/geo.rs` and portable atomics into `src/sync_primitives.rs`, retaining compatibility re-exports.
- Run `47426566459` failed compilation against the stale parent API/test shape. GitHub reports the PR non-mergeable. Do not patch stale-base errors one by one; reconcile it against the final parent first.
- PR #119 already contains an earlier qualified implementation of these boundaries. Compare the exact source delta before choosing the canonical path; do not maintain two copies.

### Branch graph and work-in-progress control

- The repository currently has 59 open PRs and at least 100 listed branches. This is a material maintenance cost.
- Current comparison: #125 head → current #99 head is diverged (41 commits ahead / 149 behind); #99 → #138 is 11/0; #99 → #137 is diverged (10/14).
- Freeze new optimization branches and avoid additional sibling PRs until the parent DAG is reconciled. Do not push commits while exact-head CI is running.
- Keep the upstream mirror `2.0` clean. The Rust integration baseline is `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`, recorded at 90 commits ahead / 0 behind upstream `2.0`. `main` is the historical ucode line, not the Rust 2.0 base.

## Ordered next work

1. Finish #99 run `47427285511`; verify ARMv6/ARMv7 ELF, package payload, checksums and source identity.
2. Finish #138 run `47429563614`; fix only failures reported on its exact head, then rerun all required gates.
3. Reconcile current #99 with qualified #125/#105 using commit range-diff and file/symbol-level conflict review. The 41/149 divergence is not a routine fast-forward; do not blind-merge or copy whole files.
4. Port only the unique, reviewed #99 changes onto the selected integration parent. Re-run Full/Light CI, tests, cross-target builds and package provenance on the combined exact head.
5. Compare #137 with the already-qualified #119 implementation. Select one canonical geo/sync implementation, port it onto the final parent and rerun exact-head CI.
6. Integrate #138 only after its parent is stable; preserve first-match route precedence, live-MAC precedence, registry overlays, sorting, exclusions and the six-section button limit.
7. After the branch graph is stable, benchmark the same router/target, binary, Core, config and workload: CPU, allocations, RSS, lock wait/hold, and p50/p95 request latency.
8. Resume bounded architecture work only after the parent stack is stable: parser ownership in `config_gen`, UBUS adapter boundaries, and state/update ownership.

## Build-versus-adopt queue

- **MCP:** evaluate the official Rust `rmcp` SDK behind the existing MCP adapter. Preserve Tachyon tool handlers and HTTP/stdio contracts; compare conformance, Full/Light builds, target support, dependency tree, binary size and RAM.
- **OpenWrt UBUS:** evaluate `uhttpd-mod-ubus` only for the narrow OpenWrt transport edge. It does not replace the embedded LuCI SPA, REST/MCP, UCI batch/apply semantics or non-OpenWrt support.
- **Packaging:** prototype OpenWrt-native `ipkg-build` / `apk mkpkg` for archive assembly only. Keep product-specific staging, hooks, ELF/ABI checks and provenance validation. Do not replace the separate Entware packager.
- **HTTP and regex:** retain the current Tokio HTTP host and custom matcher until protocol tests, target benchmarks and total operational cost prove a net benefit from replacement.
- No candidate is adopted based on popularity or source size alone.

## Cleanup policy

- Keep the already-qualified cleanup stack in the Rust qualification ancestry: obsolete compiled Russian `.lmo`, unreferenced README divider SVG and stale SFTP `.env.example`.
- `tmp_msg.txt` belongs only to the legacy `main` cleanup PR; do not transplant it into Rust 2.0.
- Preserve PO/POT locale mirrors: frontend and LuCI packaging consume separate paths. Preserve generated assets, tests, fixtures, docs screenshots, platform adapters and package/install inputs.
- No new tracked file is proven unused in the current #99/#138 pass. Do not delete, move or archive files based on size, age, basename or duplicate content.

## Acceptance gates

- Exact combined-head Full/Light formatting, Clippy, unit/integration tests and feature-gate checks.
- Pure-Rust dependency audit, MIPS32 atomic compatibility and required musl cross-compilation.
- Frontend/locale, ShellCheck, package-builder and service-hook tests.
- ARMv6/ARMv7 and ARM64 package qualification with exact source SHA, payload SHA-256, ELF architecture/static checks, file modes and reproducible metadata.
- Regression tests for URI parsing, generated Core JSON, REST/UBUS/MCP contracts, transactions, backup/rollback and restart recovery.
- Same-target before/after benchmarks for every quantitative performance claim.

## Safety boundary

No merge, release, package promotion, install, deployment, router configuration change, service interruption or Tachyon Core modification without separate explicit authorization. Never bypass a service or manifest hold. A green parent or sibling run does not qualify a rebased or combined head.
