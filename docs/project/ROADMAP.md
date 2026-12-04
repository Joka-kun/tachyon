# ROADMAP — Tachyon Fork

Last updated: 2026-12-04 17:45 UTC

> This is the active execution plan. Exact branch heads and CI evidence live in `PROJECT_STATUS.md`; architectural decisions and investigation history live in `ENGINEERING_NOTES.md`. Do not keep parallel roadmaps.

## Goal

Keep the fork close to upstream while reducing unnecessary code, dependencies, allocations, lock duration and maintenance cost. Prefer the smallest proven implementation over new frameworks or abstractions.

## Non-negotiable constraints

- Rust 2.0 integration base is `integration/product-upstream-20261204`; do not use historical `main` (ucode line) or the diverged `product` branch as the Rust integration base.
- Keep one Rust control-plane daemon and the separate Tachyon Core data-plane process.
- Preserve OpenWrt procd and Entware hooks as separate platform integrations; preserve nftables and iptables adapters.
- No new dependencies, daemons, databases, wholesale framework replacement or mass rewrites without a measured benefit and compatibility proof.
- No router writes, service restarts, Core changes, merge, release or deployment without separate authorization.
- Do not delete assets, translations, fixtures, tests, package hooks, manifests or platform files based only on low apparent usage.

## P0 — stabilize the branch graph before promotion

### 1. Canonicalize the empty projection base

- **#82 is the canonical owner** of the inert projection constructor: private `GlobalSettings::projection_base()`, `RouterStoreData::base_with_settings()` and `RouterStoreData::empty_base()`.
- This path avoids bootstrap credential generation, password hashing, platform-path lookup, LAN-interface probing and duplicate settings initialization. Real `Default` and `factory_defaults()` retain their full runtime behavior.
- PR #101 duplicates this functionality with a separate public constructor. It is Draft and superseded; do not merge it.
- Reconcile #90, #91 and #96 onto current #82, then remove their duplicate public/branch-local settings constructors. Keep only the canonical projection API.

### 2. Reconcile snapshot branches

- After #90/#91/#96 share the current #82 base, qualify each exact head.
- Rebase #97, #98 and #100 onto the final #90 line; rebase #99 onto the final #91 line.
- Resolve overlap in `diagnostics.rs`, `api.rs` and `ubus_bridge.rs` before combined CI. A green parent or sibling run does not qualify a combined head.
- Keep snapshots typed and minimal. Preserve JSON/CLI output parity, and never hold a store read guard across network requests or filesystem matching.

### 3. Finish the CLI extraction stack

- Synchronize #84 with #82, then rebase #93 onto the current #84.
- Keep the four extracted UBUS CLI modules on explicit imports. Optional imports must retain their matching `#[cfg]` feature gates.
- Verify Full/Light builds and exact command-result parity. Treat the split as a maintainability improvement, not a measured runtime speedup.

### 4. Finish the URI/parser stack

- Qualify #48, then run exact-head CI for #87, #89 and #92.
- Rebase #95 onto the current #87. Keep the public `parse_proxy_uri` entry point/re-export stable.
- Move protocol decoder families only in small, independently tested steps with golden tests.

## P1 — measured performance work

1. **Request and background snapshots:** benchmark clone/allocation reduction, p50/p95 latency, CPU, peak RSS and writer wait on the same device, workload, Core binary, config, edition and warm-up window.
2. **Telemetry:** #99 now projects balancers to metadata plus member counts. Measure the remaining custom-JSON parse/serialize/parse round trip before replacing it with a typed deserializer.
3. **API bootstrap:** #100 removes full Rust clones but serializes the redacted store while holding a read guard and samples live telemetry separately. Measure lock hold time, writer wait and peak RSS; explicitly decide whether mixed-time store/live sampling is acceptable.
4. **Further clone reduction:** map every consumer and side effect before narrowing a store or telemetry object. Keep clones required by checked transactions and rollback semantics.
5. **Architecture simplification:** prefer explicit module dependencies and existing project helpers; avoid extracting tiny abstractions that do not reduce coupling or runtime cost.

## P2 — conservative cleanup

- Confirmed cleanup scope: #80 removes a stale generated LMO; #82 removes an unused divider SVG and an obsolete SFTP `.env.example`.
- No additional orphan file is currently proven. Preserve PO/POT mirrors, screenshots, generated Full/Light assets, test fixtures, lockfiles, scripts and platform adapters.
- Every future deletion requires a tracked-tree reference audit, generator/build/package-input audit, test audit and runtime-consumer audit.

## Acceptance gates

- `cargo fmt --all --check`, Clippy, Full and Light Rust tests, Pure-Rust audit and cross-target checks.
- Frontend tests/build, locale synchronization, ShellCheck and packager checks.
- Exact-head ARMv6/ARMv7 and ARM64 package qualification; verify artifact payload, SHA-256, modes and metadata.
- Regression tests for REST/UBUS/MCP, URI parsing, generated Core JSON, route explanations, checked transactions, backup/rollback and recovery.
- No numeric performance claim without reproducible before/after measurements.

## Next execution order

1. Complete current #82 CI.
2. Reconcile #90/#91/#96 onto #82 and qualify exact heads.
3. Reconcile #84/#93; then #48/#87/#89/#92/#95.
4. Rebase and qualify #97/#98/#100 on #90 and #99 on #91.
5. Run combined-stack CI, then benchmark before further micro-optimization.



## 2026-12-04 17:45 UTC — consolidated projection base and branch DAG

### Shared inert projection base

- #82 current head `11d53638ee9bb85cf8369fcb3d617b81768d210f`; exact-head run `47389660243` is in progress. It now owns the common private `GlobalSettings::projection_base()`, `RouterStoreData::base_with_settings()` and `RouterStoreData::empty_base()` path. `projection_base()` disables runtime credential generation and platform path/LAN discovery; `base_with_settings()` avoids constructing a default settings object and then replacing it.
- #101 is closed as superseded. Its only changed file `src/store.rs` was byte-for-byte identical to the current #82 branch blob `2a719cecb4a40022e36a250d44649e678e0aa147`; #82 already contains the implementation and related tests.
- #97 current head `2e0bf6766272fc1c3867da5644851eb06070b87c`; exact-head run `47390104463` queued. Verified four `GlobalSettings::projection_base()` uses in `diagnostics.rs` and no `GlobalSettings` snapshot fallback to `Default::default()`. It remains based on old #90 and compares 20 ahead / 25 behind current #90.

### Current dependency drift

- #82 → #90: current #90 head `8ef92bf36d326710a1a5f83431d185dd890c2e13`, run `47390061834` active; diverged 49/5.
- #82 → #91: current #91 head `9cdef0ebcc40faebc7a6cd94226d84fb595cb1e1`, run `47390076285` active; diverged 19/4.
- #82 → #96: current #96 head `2b1b5e4a503c247c5d8cf01ba9ee11a65ca87ff4`, run `47390090561` active; diverged 33/9.
- #90 → #97/#98/#100: current heads `2e0bf676`, `b0f70d68` and `ed32099e`; comparisons are diverged 20/25, 17/24 and 2/25.
- #91 → #99: current #99 head `cc4194e0908666c41478ab0c72617fadfce6f7d9`, run `47390134536` pending; diverged 14/19.
- #84 → #93: current #93 head `6dfc66fd3ede9e2386a1259b1516956622dcfc48`, run `47389937763` active; diverged 38/3.
- These are not cosmetic gaps: the branches are substantially diverged. Freeze new PRs and reconcile in dependency order; never infer compatibility from independent green CI.

### Exact-head runs

- #82 `47389660243` active; #90 `47390061834` active; #91 `47390076285` active; #93 `47389937763` active; #96 `47390090561` active; #97 `47390104463` queued; #98 `47390121578` active; #99 `47390134536` pending; #100 `47387932191` active.
- #100 remains a memory-vs-lock-duration tradeoff; its predecessor passed 4/4, while the credential-redaction-enhanced head still needs exact-head completion.
- No merges, package promotions, installs, router mutations or service interruptions. No additional safe file deletion has been proven.