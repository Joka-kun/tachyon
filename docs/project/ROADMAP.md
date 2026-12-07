# Tachyon Fork — Roadmap

Last updated: 2026-12-07

## Current baseline

- Repository: `Joka-kun/tachyon`; active working branch: `product`.
- Latest product code head: `8d1f19cce8fc13d35327e87bfdeb7b2d8eae54c1` (exact-head CI: run `47809316383`, currently in progress).
- Fork package version remains `2.0.0`. Upstream has published `v2.0.1-rc.13` at `8f16e9a1`; upstream `main` has since advanced to `da964f5c`. The fork has selected rc.13 compatibility backports; do not bump the package version or merge upstream blindly.
- The last recorded ancestry comparison (955 ahead / 100 behind) was against upstream rc.12 and is now stale. `product` remains a heavily diverged fork; recompute ancestry against rc.13 before any synchronization decision.
- Branches: `main`, `product`, and `qualification/product-upstream-config-plan-projection-20261206`. Open PRs: **0**. No new branches or PRs were created.
- ARM64 package qualification has been moved from the qualification ref to `product` in CI. The old qualification ref is inert; its two ancestry-unique commits (config-plan startup projection and formatting) are content-equivalent in `product`. The available GitHub integration has no branch-delete operation, so the ref remains untouched rather than being replaced with another branch.
- `main` remains the default branch and is retained.

## Scope and invariants

- Preserve Full/Light edition parity, feature gates, existing UCI behavior and upstream compatibility.
- Tachyon Core itself remains unchanged. No live router, mini-PC, running service, installed package or deployed configuration was modified.
- No release, installation, promotion or deployment is authorized by this roadmap.
- Do not introduce alternative proxy engines or unnecessary dependencies.
- Keep transaction revision checks and UCI mirror serialization intact.
- Keep one live project-status source in `docs/project/ROADMAP.md`; technical contracts stay in `ENGINEERING_NOTES.md` rather than duplicated status/audit/architecture documents.
- Delete files only after proving they are unused by source, generators, scripts, packaging, CI, docs, tests and downstream consumers.

## Completed in this pass

- [x] Flatten JSON inbound arrays and apply every actual inbound tag to LAN isolation, remote DNS and routing-mode rules. Add regression coverage for isolation ordering before bypass rules (`87b6cb96`).
- [x] Fix HTTP/Mixed TLS handling, CIDR host normalization and null-safe server-section scans.
- [x] Make JSON inbound firewall exposure opt-in by default. Import and UI defaults are closed; effective listeners are expanded per JSON array entry; loopback, private IPv4, link-local and IPv6 ULA listeners are excluded from WAN firewall rules.
- [x] Serialize Telegram Store commits and JSON/UCI publication through the shared commit helper and UCI transaction gate. Protect automatic rollback commit plus mirror publication with the same gate (`d566fc47`).
- [x] Remove duplicate REST mirror publications after snapshot/restore and other operations that already commit and publish internally.
- [x] Move AI Doctor Config Plan analysis to `spawn_blocking` and use compact startup projections instead of full Store clones.
- [x] Move UBUS config-plan, engine-plan and inbound-check work to `spawn_blocking` with compact Store projections.
- [x] Remove duplicate Telegram mirror sync after quick fixes, snapshot restore and snapshot import.
- [x] Correct snapshot-merge test fixtures so the canonical Store and shared JSON mirror use the same three-way-merge baseline.
- [x] Move ARM64 package qualification into the `product` workflow. The qualification ref no longer triggers CI.
- [x] Re-audit the exact `product` tree at `8d1f19c`: 644 tracked files, 28,863,776 bytes; no backup/temp files or tracked build-output directories. No safe file deletion candidate was identified.
- [x] Add a complete Selective TProxy target plan shared by nftables and iptables. Missing, unsupported, truncated or over-budget CIDR inputs now select full TProxy instead of silently omitting targets.
- [x] Reuse one iptables target plan across IPv4, IPv6 and router OUTPUT rules; use effective runtime IPv6 state in config generation.
- [x] Add regression coverage for unavailable community subnet caches, router-originated traffic and nested remote-subnet conditions (active parent and child fixtures).
- [x] Complete a first-pass audit of the rc.12 upstream gap; several high-value refactors are already present in the fork, and optional feature modules were deliberately not imported.
- [x] Port selected rc.13 Core-compatibility fallback safeguards: parse unclosed indexed startup errors, safely strip unsupported route fields without broadening rules, remove unsupported DNS server references, and sanitize remote-only rule-set fields (`8d1f19c`).
- [x] Add Smart Detect source/section indexes and a bounded 512-entry LRU for positive and negative TRS matches. Preserve first-enabled duplicate-source semantics and invalidate cache entries when list/Core fingerprints change (`b5248ad`, `4ff6642`, `d5acdde`).

## Current CI qualification

- Latest exact-head run: [47809316383](https://github.com/Joka-kun/tachyon/actions/runs/47809316383), source head `8d1f19cce8fc13d35327e87bfdeb7b2d8eae54c1`.
- ShellCheck/Packager Check: passed.
- Frontend/locale sync: in progress; Rust Full/Light checks, musl cross-compilation and ARM64 package qualification have not yet completed.
- The preceding Smart Detect run [47809139952](https://github.com/Joka-kun/tachyon/actions/runs/47809139952) targeted `e99ababd`, not the current head; it does not qualify `8d1f19c`.
- Do not claim full package qualification until the latest exact-head workflow completes successfully.

## P0 — Correctness and upstream audit

- [x] Port the multi-tag JSON inbound isolation/DNS/routing fix and the related HTTP/Mixed TLS/CIDR UI fixes.
- [x] Make JSON inbound firewall publication fail closed unless WAN exposure is explicitly enabled.
- [ ] Finish the targeted review of upstream changes through `v2.0.1-rc.13` and the subsequent `main` commit. The `geo` extraction, narrow Store snapshots and strict safe-minimal DNS fallback already exist in `product`. The upstream stack fix for `preview_reload_plan_for_store` is not directly applicable because that preview path is absent from this fork. Review remaining DNS, TDLT, source-hostname and per-rule address/port changes against actual fork call paths; do not modify Tachyon Core or import optional WARP/stream/diagnostic subsystems blindly.
- [x] Make Selective TProxy fail closed for unsupported or incomplete `rule_set_with_subnets`, remote subnet lists, GeoIP/ASN and domain-IP selectors. nftables, iptables and config generation use the complete-plan gate; incomplete cached `.trs/.lst` data falls back to full TProxy. Cached remote CIDR resolution remains a separate future optimization.
- [x] Finish reviewing remaining UBUS, fleet and startup transaction callers for stale snapshots or duplicate publication. UBUS writes/rollback use the UCI gate; CoreManager subscription/selector updates publish under the gate or schedule mirror sync outside reload locks; Telegram quick fixes and snapshot import/restore use commit-and-publish helpers; fleet `managed_routers` is intentionally Store-only because it is not part of the Telegram UCI projection; one-shot legacy import is followed by startup mirror publication. No stale detached-snapshot path was found.
- [ ] Keep Tachyon Core and the live router unchanged until a separately approved qualification and deployment step.

## P1 — Performance and architecture

- [x] Use compact `startup_projection()` snapshots for AI Doctor, UBUS config-plan, engine-plan and inbound checks.
- [x] Offload synchronous Config Plan analysis from the Tokio executor.
- [x] Build and reuse one complete Selective TProxy target plan per backend compilation, avoiding repeated CIDR parsing for iptables IPv4/IPv6 and OUTPUT rules.
- [x] Remove duplicate JSON/UCI mirror writes after Telegram quick fixes and snapshot operations.
- [x] Keep Telegram Store commits and UCI mirror publication on one serialized path.
- [ ] Benchmark throughput, latency, CPU, peak RSS and allocation counts on the same OpenWRT hardware and configuration before claiming runtime speedups.
- [x] Add indexed Smart Detect eligibility lookups and bounded TRS-result caching with regression coverage. Structural improvements are in place; benchmark the hot path before claiming numeric gains.
- [ ] Profile subscription hot paths before porting larger upstream cache changes.
- [ ] Measure lock wait/hold times before changing transaction lock scopes or replacing versioned full-Store mutation candidates.

## P2 — Hygiene and branch consolidation

- [x] Scan the exact `product` tree for temporary/backup files and tracked build artifacts; none were found.
- [x] Verify there are no open PRs.
- [x] Consolidate ARM64 qualification onto `product`; the old qualification ref is inert and has no CI dependency.
- [x] Run the exact-tree deletion gate across source, generators, scripts, packaging, CI, docs, tests and downstream consumers. No safe orphan was identified; no tracked file was deleted.
- [ ] Remove the inert qualification ref when a branch-delete operation is available; do not create a replacement branch.

## Exit criteria

1. No stale or unversioned partial mutation can overwrite a newer Store revision.
2. Full replacement/import/restore paths use an explicit expected-revision contract.
3. JSON/UCI mirror and section-cache publication cannot be performed from an older detached Store snapshot.
4. Full/Light behavior and firewall/routing invariants remain covered by regression tests.
5. Exact-head CI and ARM package qualification pass on the final integrated source tree.
6. Runtime performance claims are backed by same-device measurements.
7. Tachyon Core and the live router remain unchanged until separately approved.
