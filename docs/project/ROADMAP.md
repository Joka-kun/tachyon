# Tachyon Fork — Roadmap

Last updated: 2026-12-07

## Current baseline

- Repository: `Joka-kun/tachyon`; active working branch: `product`.
- Latest product code head under qualification: `a6f8fb8cee5cd016b69dd8382ca47261e2b406c1` (current exact-head CI: run `47790966747`).
- Fork package version: `2.0.0`. Upstream `Dushnilin/tachyon` is at `v2.0.1-rc.12`.
- Git ancestry comparison against upstream `main` (`a00ca8c6201994e3b5e800d73a665f3723f06390`): `product` is 955 commits ahead and 100 behind; merge base `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`. This is a diverged fork, not a fully synchronized rc.12 release; do not merge or bump the package version blindly.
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
- [x] Re-audit the repository tree: 647 tracked files, 28,860,426 bytes; no backup/temp files or tracked build-output directories. No safe file deletion candidate was identified.
- [x] Add a complete Selective TProxy target plan shared by nftables and iptables. Missing, unsupported, truncated or over-budget CIDR inputs now select full TProxy instead of silently omitting targets.
- [x] Reuse one iptables target plan across IPv4, IPv6 and router OUTPUT rules; use effective runtime IPv6 state in config generation.
- [x] Add regression coverage for unavailable community subnet caches, router-originated traffic and nested remote-subnet conditions (active parent and child fixtures).
- [x] Complete a first-pass audit of the 100-commit upstream gap; several high-value refactors are already present in the fork, and optional feature modules were deliberately not imported.

## Current CI qualification

- Latest exact-head run: [47790966747](https://github.com/Joka-kun/tachyon/actions/runs/47790966747), source head `a6f8fb8c`.
- ShellCheck/Packager Check: passed.
- Frontend/locale sync: in progress at the time of this update.
- Rust Full/Light Clippy and tests, musl cross-compilation, and ARM64 package qualification: pending in this run.
- Previous run [47789813910](https://github.com/Joka-kun/tachyon/actions/runs/47789813910) passed formatting and Clippy but exposed one nested-condition test-fixture issue. The fixture was corrected in `a6f8fb8c` by enabling both parent and child conditions; production behavior for disabled conditions remains unchanged.
- Do not claim full package qualification until the latest exact-head workflow completes successfully.

## P0 — Correctness and upstream audit

- [x] Port the multi-tag JSON inbound isolation/DNS/routing fix and the related HTTP/Mixed TLS/CIDR UI fixes.
- [x] Make JSON inbound firewall publication fail closed unless WAN exposure is explicitly enabled.
- [ ] Finish the targeted review of the 100 upstream commits missing by ancestry through `v2.0.1-rc.12`; first pass covered commit summaries and high-impact diffs. The `geo` extraction and narrow Store snapshots already exist in `product`. Keep TDLT delta updates, newer DNS options (`optimistic`, `serve_stale`, `store_rdrc`, mDNS/DHCP fallback), source-hostname and per-rule address/port overrides as a separate Core-compatibility backlog; do not modify Tachyon Core or import optional WARP/stream/diagnostic subsystems blindly.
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
- [ ] Profile Smart Detect and subscription hot paths before porting larger upstream cache changes.
- [ ] Measure lock wait/hold times before changing transaction lock scopes or replacing versioned full-Store mutation candidates.

## P2 — Hygiene and branch consolidation

- [x] Scan the exact product tree for temporary/backup files and tracked build artifacts; none were found.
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
