# Engineering Notes — Tachyon Fork

> Current architecture, evidence and decisions. Historical request-by-request checkpoints remain in Git history and PR discussions; this file is not an append-only activity log.

## 1. First-principles conclusion

The current 2.0 fork baseline is already close to upstream: 90 commits ahead, 0 behind, with 12 changed paths and no Rust source paths in the delta. Therefore the safest optimization strategy is to keep the fork's own patch surface small and focus first on fork-owned build, packaging, UI and integration work. Changes to large upstream Rust modules must have a concrete behavioral, security, reliability or maintenance benefit; file length alone is not a reason to fork them.

The high-level deployment shape is sound: one Rust control-plane daemon, one separate `tachyon-core` data-plane process, native OpenWrt service/network integration, separate Entware hooks, and a TypeScript/LuCI frontend. Do not replace this with microservices, another supervisor, a database or a new framework without evidence.

## 2. Raw evidence and methods

Examined:
- GitHub recursive tree for integration commit `3820165767c77011d4fcd39957b8ed8322f09f80` (tree `b6b0aa8d411aa7a7b8b6ae523959b86c30c29878`, complete, not truncated).
- Exact compare from upstream `2.0` to integration; source files, `Cargo.toml`, `Cargo.lock`, frontend `package.json`, `build.sh`, CI workflow, package builders, OpenWrt/Entware init scripts and key Rust modules.
- PR branch DAG, exact changed-file lists, patches, head SHAs and workflow-job results.
- Read-only router status, memory/overlay snapshot and Core health. No router writes.
- Official OpenWrt package/service sources and official Rust MCP SDK/release docs.

Methods to continue:
1. Build a 12-path fork overlay map with callers, package consumers and generated-file provenance.
2. Build symbol/call-site and side-effect maps before moving upstream Rust code.
3. Compare exact package payloads and install/upgrade behavior, not just archive hashes.
4. Use exact commit SHAs for CI/artifact provenance.
5. Measure target-device memory, flash, startup and request behavior before/after changes.

## 3. Current system topology

Conceptual responsibility map, not a proposal for more services:

```mermaid
flowchart TD
  UI["LuCI / TypeScript frontend"] --> HTTP["Tachyon HTTP API"]
  HTTP --> UB["UBUS / LuCI bridge"]
  AGENT["MCP clients"] --> MCP["MCP: stdio or HTTP endpoint"]
  HTTP --> DAEMON["tachyon control-plane daemon"]
  UB --> DAEMON
  MCP --> DAEMON
  DAEMON --> STATE["Store / checked transactions / snapshots"]
  DAEMON --> LIFE["CoreManager / updater / watchdog"]
  LIFE --> CORE["tachyon-core — separate process"]
  DAEMON --> NET["Platform network adapters"]
  NET --> NFT["OpenWrt nftables / policy routing"]
  NET --> IPT["Entware iptables / ipset"]
  DAEMON --> LISTS["tachyon-lists — external data"]
```

| Area | Current owner | Architectural rule |
|---|---|---|
| Control plane | `main.rs` and private Rust modules | Keep one daemon/binary |
| Data plane | External `tachyon-core` | Keep separate; Core changes are out of scope |
| State | `store.rs` | One authoritative model/persistence owner |
| State transitions | `transaction.rs` | One checked transaction path and truthful receipts |
| Core lifecycle/API | `core_mgr.rs` | Avoid overlap with updater and watchdog ownership |
| Binary update/backup | `updater.rs`, `snapshots.rs` | One owner for lock, backup, install and rollback |
| OpenWrt interface | `ubus_bridge.rs` | Thin adapter over shared domain operations |
| HTTP | `api.rs` | Tokio HTTP/1.1, bounded concurrency; no web framework |
| MCP | `mcp.rs` | Custom JSON-RPC, HTTP and stdio |
| Config | `config_gen.rs` | Core JSON compiler and URI/subscription parsers |
| Networking | `net_stack.rs`, `net_stack_iptables.rs` | Keep OpenWrt and Entware backends distinct |
| Supervision | `openwrt/tachyon.init`, `entware/S99tachyon` | Use procd on OpenWrt; retain Entware/firmware hooks |

## 4. Source concentration — not fork divergence

On the integration baseline, `src/` has 31 Rust files totalling 6,779,698 bytes. The five largest contain 4,012,615 bytes (59.2%) of that source:

| File | Bytes | Review question |
|---|---:|---|
| `config_gen.rs` | 1,473,417 | Which protocol parsers and normalization domains are independently owned? |
| `ubus_bridge.rs` | 912,405 | Which handlers are transport adapters versus business logic? |
| `store.rs` | 651,825 | Are model, persistence and runtime-state responsibilities separable? |
| `diagnostics.rs` | 488,574 | Are rule checks, quick fixes, route explanation and diagnostics orchestration coupled? |
| `core_mgr.rs` | 486,394 | Is lifecycle mixed with API client, reconciler, subscriptions and probes? |

These modules are shared with upstream on the current integration base. Do not treat source size as proof of coupling, memory cost or a fork-owned defect. The next refactor must start from call graphs, shared state, lock order, side effects and characterization tests.

### WDTT/CSQTT extraction boundary

PR #87's code-bearing SHA is `f7126d4e477d8b9b3a4144d2d621ebf139cbdede`; current branch HEAD `b96cf3b3e44d007c86165b565decec04cefb0553` adds generated locale files only. Run `47377349206` attempt 2 completed 4/4 SUCCESS, including the exact-code ARM64 package gate. The branch still needs reconciliation with the current #48 base; this is component qualification, not combined-base qualification. The parser extraction keeps protocol-specific code in `src/config_gen/wdtt.rs` and shared percent/query/host-port/base64 helpers in `src/config_gen/uri_common.rs`, keeping protocol dispatch and Core compilation in `config_gen.rs`. This is a private-module boundary without adding a dependency or process.

Boundary check: `wdtt.rs` imports `decode_b64_flex`, percent/form decoding, query parsing and host/port splitting directly from `uri_common`; no compiler helper is imported from `config_gen.rs`. The shared helpers retain crate-level re-export visibility for existing callers. The common decoder consolidates two implementations while preserving their different plus-sign semantics. Plain unescaped values avoid the intermediate byte-vector allocation; encoded values retain lossy UTF-8 behavior. CSQTT key scanning also avoids per-suffix lowercase String allocation. Five URI tests cover plain UTF-8, percent/form semantics, malformed escapes, query-key casing/HTML separators and host/port parsing. CSQTT key detection now compares recognized ASCII keys directly against byte slices, avoiding both repeated suffix lowercasing and the full-query lowercase String. This is UTF-8-safe because every recognized key is ASCII; the matched key boundaries remain valid string boundaries. Two additional tests cover the leading version marker and literal `v=` inside a value. These are source-level allocation/complexity improvements, not measured router benchmarks. Explicit domain integration points remain `crate::geo::detect_country_code` and `crate::store::{ParsedProxyNode, parse_csqtt_hashes_tokens}`. Do not add another extraction PR before #87's exact-head CI and stack review complete.

### Country-detection allocation boundary

PR #89's code-bearing SHA `ca21a24c09196ede72d53d7764a8164112cf3372` passed exact-head run `47376023912` 4/4, including the native ARM64 package gate. Current branch HEAD `08b966b03d1ca13d2c2b8bd17ba826ded7b11953` adds generated locale files only. For ASCII labels, country/city matching now uses byte-slice case-insensitive search rather than allocating a lowercase String; standalone ISO tokens are matched as two ASCII bytes rather than allocating an uppercase String per token. Non-ASCII labels retain the Unicode lowercase fallback, preserving Russian-name behavior. Tests cover mixed-case aliases and every supported ISO token. This is a source-level allocation reduction, not a measured runtime benchmark; the PR still needs reconciliation with the current #48 base before promotion.

## 5. Dependency and frontend footprint

- Nine direct Rust dependencies: `anyhow`, `base64`, `num-bigint`, `rand`, `serde`, `serde_json`, `sha2`, `tokio`, `x25519-dalek`.
- 56 package entries in `Cargo.lock`.
- Frontend `package.json` has no runtime dependencies; packages are build, lint and test tools.
- `num-bigint` is used in `config_gen.rs` for elliptic-curve point validation. Removing it would require an independently verified equivalent; do not hand-roll crypto arithmetic to save one crate.
- `simple_regex.rs` is a custom Thompson-NFA matcher with no external crate dependency and explicit ReDoS/Unicode behavior. Keep unless differential tests prove an alternative preserves its contract.
- The generated LuCI `main.js` is about 2.19 MB; measure browser load/startup before attempting code-splitting. Source size alone is not a reason to introduce a bundler/runtime framework.

## 6. Highest-value build-versus-adopt opportunities

### 6.1 OpenWrt package archive assembly

`tools/build_openwrt_pkg.py` is 1,095 lines / 45,640 bytes and manually creates IPK/APK archives with Python `tarfile`, `gzip`, PAX headers and checksums. It also contains important product-specific behavior:
- package file staging and installed-size calculation;
- pre/post install, pre-deinstall and migration hooks;
- sysupgrade keep paths and launcher/ACL files;
- ELF target/architecture checks and ARM EABI attribute validation;
- deterministic timestamp support.

The official OpenWrt `include/package-pack.mk` uses `ipkg-build` for IPK and `apk mkpkg` for APK. This is the strongest build-time adoption candidate because it could remove custom archive-format code without adding router runtime dependencies.

**Prototype boundary:** keep staging, hooks, metadata decisions, ELF/ARM ABI validation and tests; replace only archive assembly. Compare file list, path normalization, modes, symlinks, control metadata, scripts, conffiles/keep paths, checksums, timestamps, reproducibility, upgrade and rollback behavior. The native tools must be pinned/available in CI. Do not replace the Entware tar.gz builder: it is a separate 240-line stdlib packager with a different install contract.

References: [OpenWrt package-pack.mk](https://github.com/openwrt/openwrt/blob/main/include/package-pack.mk).

### 6.2 OpenWrt HTTP/UBUS capabilities

The project currently embeds a Tokio HTTP server and a Rust UBUS/LuCI bridge. `ubus_bridge.rs` serves the TypeScript SPA/static assets, UBUS JSON-RPC, UCI endpoints and CGI helpers. OpenWrt already provides:
- `uhttpd`, a small HTTP server;
- `uhttpd-mod-ubus`, an HTTP/JSON-RPC proxy for ubus;
- `rpcd` and `uci` for RPC/session/ACL and configuration;
- `procd`, already used by `openwrt/tachyon.init` for respawn and reload triggers.

These are not universal replacements: they do not cover the REST/MCP API or Keenetic/Merlin/Padavan/Entware. A native OpenWrt adapter could reduce duplicate LuCI/UBUS compatibility code, but only if it does not create two divergent implementations. Keep `entware/S99tachyon` and firmware hooks for non-OpenWrt targets.

References: [uhttpd package](https://git.openwrt.org/openwrt/openwrt/tree/?path=package%2Fnetwork%2Fservices%2Fuhttpd%2FMakefile), [procd](https://git.openwrt.org/project/procd/tree/README.md), [uhttpd-mod-ubus](https://openwrt.org/packages/pkgdata_owrt19_7/uhttpd-mod-ubus).

### 6.3 MCP protocol

Current `mcp.rs` is 617 lines. It implements `initialize`, `resources/list`, `resources/read`, `tools/list`, `tools/call`, `notifications/initialized`, plus stdio; `api.rs` routes POST to `/mcp` and `/api/agent/v1/mcp`. It advertises protocol `2024-11-05`; this HTTP path is not proof of full Streamable HTTP conformance.

The official Rust `rmcp` SDK is actively maintained (release 3.12.1 on 2026-12-02), supports stable MCP `2026-07-28`, backward compatibility with earlier stable versions, stdio and Streamable HTTP. This is a strong candidate to replace protocol plumbing while preserving Tachyon-specific tool handlers.

**Proof-of-concept gates:** use only required Cargo features; inspect `cargo tree`; build Full/Light and all supported targets; compare binary/package size and peak/idle RAM; run official conformance; verify current tools/resources, redaction, error behavior, notifications, HTTP routing and backward compatibility. Do not adopt based on SDK popularity alone.

References: [official Rust SDK](https://github.com/modelcontextprotocol/rust-sdk), [SDK docs](https://rust.sdk.modelcontextprotocol.io/), [releases](https://github.com/modelcontextprotocol/rust-sdk/releases).

### 6.4 HTTP and regex

- `api.rs` is a direct Tokio HTTP/1.1 server with bounded concurrency. Hyper is the closer low-level alternative; Axum adds routing/extractors/Tower structure. Keep the current server until parser fuzzing, Content-Length/Transfer-Encoding/body-limit/timeout tests and target benchmarks prove a net gain.
- `regex-lite` is a zero-dependency size-oriented Rust matcher with reduced Unicode functionality and generally lower performance than `regex`. The current custom matcher is already dependency-free and documents full Unicode/linear-time behavior. Compare differentially; do not replace automatically.

References: [Hyper](https://docs.rs/hyper/latest/hyper/), [Axum](https://docs.rs/axum/latest/axum/), [regex-lite](https://docs.rs/regex-lite/latest/regex_lite/).

### 6.5 Request-path allocation and lock-duration optimization (#90)

Current implementation under review: [PR #90](https://github.com/Joka-kun/tachyon/pull/90), branch `qualification/product-upstream-mcp-borrowed-params-20261204`, current exact head `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4`. Run `47381539881` is active (Frontend/ShellCheck SUCCESS; Rust/Full/Light in progress). The route snapshot side-effect blocker was fixed after inline review ID `6193085691`: `route_explain_snapshot` now ends with `..RouterStoreData::empty_base()`, and the test fixture uses the same inert base. The fix was confirmed in a follow-up PR comment (ID `7418306056`); exact-head CI is still required.

- `crypto_gen::redact_json_value_in_place` walks and mutates an owned JSON value rather than constructing a second object/array tree. `redact_string` now delegates to the same in-place string redactor. An equivalence test compares the in-place JSON result with the established clone-based redactor. This reduces tree-copy allocations; it does not mean every string allocation is eliminated.
- `api.rs` config-plan and agent-config handlers now release the state read guard before redaction and HTTP response serialization/send. `diagnostics.rs`, `mcp.rs` and `ubus_bridge.rs` use the in-place redactor for owned response values.
- MCP request parsing now borrows `params` and `arguments` from the incoming JSON request instead of cloning those subtrees. JSON-RPC response IDs still require owned values.
- Route explanation must not borrow the global `RouterStoreData` guard through matching: `check_community_ip_match_in_dirs` and `check_rule_set_list_content` read rule-set files synchronously. The current `route_explain_snapshot` copies only route-consumed settings, section fields, condition fields, balancer IDs and (when enabled) parental-profile fields into a compact `RouterStoreData` projection, then drops the read guard before file I/O and matching. It deliberately omits unrelated credentials, UI metadata, runtime telemetry, subscriptions, outbound-source data and device registry. A unit test verifies representative routing inputs survive while unrelated fields remain default.
- This is a structural allocation/lock-duration improvement, not yet a measured router performance claim. Required gates: rustfmt, Full/Light Clippy and tests, exact-head CI, redaction equivalence regressions, MCP route-result regression, and same-device before/after measurements for peak memory, route-explain latency and concurrent configuration writes.
- Follow-up profiling candidates, not yet adopted: per-request caching of repeated rule-set file reads and an ID index for repeated linear condition lookups. Implement only after #90 passes and a benchmark shows those operations are material.

### 6.6 Background-worker snapshots (#91)

[PR #91](https://github.com/Joka-kun/tachyon/pull/91), current head `d38745b49600e9b88c718caaaae4d6425ba86c6a`, is based on the same #82 cleanup stack as #90. Previous head `d8b39d2630b904fd040c40009e5ac28857b07588` completed all four CI jobs successfully, including qualified ARM64. The current head replaces the Smart Detect projection's `..Default::default()` with `..RouterStoreData::empty_base()`; run `47380505668` is active (Frontend/ShellCheck SUCCESS; Rust setup in progress). The constructor correction is not qualified until this exact-head run completes.

- AdGuard host-list update and telemetry ingestion now capture only global `static_hosts` and enabled-section `dns_hosts` into `InlineRulesInputSnapshot`, rather than cloning the full `RouterStoreData`.
- DNS-block-stat display clones only `device_registry` plus live LAN devices, not the complete store.
- Smart Detect status builds its configuration payload from a borrowed store guard, then reads runtime state separately. The periodic worker builds a reduced store projection containing only the settings, section/condition fields and outbound-source IDs/types required by target resolution and exclusion logic; cached proxy nodes and unrelated history are omitted. Its projection now uses `RouterStoreData::empty_base()` rather than `Default::default()` so a background tick cannot import legacy files, seed defaults or rerun migrations.
- Tests compare inline-rule snapshot output with the original parser, and Smart Detect target/exclusion results with the full store. No same-device benchmark yet; do not claim measured runtime gain.

### 6.7 Incremental HTTP header scan (#92)

[PR #92](https://github.com/Joka-kun/tachyon/pull/92) is based on #48 rather than #82. Code-bearing SHA `bfa5038b6ea8a29cf37fe69e84d954e99a8f59f7`; current branch HEAD `dbb48c7f25dc290c02b697f5f6ba6328df010a99` is generated locale-only. Run `47376015091` completed SUCCESS 4/4: ShellCheck/Frontend, Rust formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency and MIPS atomic checks, ARMv6/ARMv7 packages and qualified ARM64 package/ELF artifact all passed. Earlier run `47373755811` was cancelled during ARM package qualification. Current HEAD is a generated locale-only `[skip ci]` child; the code-bearing SHA is fully qualified. PR remains Draft, not merged or deployed.

- `find_header_end_incremental` scans only from the three-byte overlap before the previous buffer end, sufficient to detect `\r\n\r\n` split across TCP reads. A regression test covers every possible split point of a representative request.
- Initial per-connection header buffer drops from 16 KiB to 8 KiB; the existing on-demand growth and 2 MiB request cap remain. With 256 connection slots, the eager initial-buffer budget is theoretically 4 MiB → 2 MiB; this is arithmetic, not measured process RSS.
- No new dependency or protocol behavior change. Because #90 also edits `api.rs` on a different base, the combined branch must be reconciled and tested before merge.

### 6.8 Remaining full-store clone inventory (read-only candidates)

A source scan of the current PR #90 branch found several remaining full `RouterStoreData` clones. Classify them before changing them:

- **Likely projection candidates:** `ubus_bridge.rs::build_pure_rust_core_telemetry` (currently clones the full store to build telemetry tag labels and feed AdGuard telemetry); `diagnostics.rs::run_local_doctor`, `run_leak_check` and `run_fakeip_probe` (read-only probes); selected read-only UBUS display/status handlers.
- **Not safe to replace with the current route-only projection:** `api.rs::run_route_trace` and UBUS `route_explain` call `explain_route_with_engine`. The engine trace builder consumes additional DNS/IPv6/firewall/TUN settings and outbound-source server metadata; it also calls `config_gen::resolve_section_outbound_tags`, which currently invokes the full core-config compiler. The current matcher-only snapshot intentionally omits these fields. A broader snapshot or a narrower outbound-tag resolver plus output-parity tests is required before removing those clones.
- **Potentially expensive by design:** `ubus_bridge.rs::handle_config_validate` clones before `spawn_blocking` validation/compilation; `build_show_config_payload` clones before config rendering. Replacing these with a lock held through CPU-heavy compilation may reduce allocations but increase writer latency. Profile lock wait/hold time and memory before choosing.
- **Snapshot constructors have side effects:** `RouterStoreData::default()` calls `empty_base()`, then `import_legacy_router_files()`, conditionally seeds defaults, and runs migrations. It must not be used as the tail of a projection literal in a request or background worker. Use `RouterStoreData::empty_base()` for a pure empty projection. #91 was corrected in commit `d38745b`; #90 was corrected in commit `96d2a1b` to use `RouterStoreData::empty_base()` and update the test fixture. Both current heads still require exact-head CI before promotion.
- **Preserve transactional candidate clones:** API/diagnostics paths that clone state, mutate a candidate and pass it to `commit_transaction` are intentional copy-on-write transaction boundaries. Do not remove them with a blanket substitution.
- **Integration opportunity:** after #91 is qualified and its branch is reconciled, reuse `InlineRulesInputSnapshot` in telemetry ingestion rather than introducing a second copy of the AdGuard projection. Keep PRs on one base before cherry-picking shared helpers.
- **Next high-value snapshot candidate:** `ubus_bridge.rs::build_pure_rust_core_telemetry` still clones the entire store before nine concurrent Core API requests and retains that clone while awaiting them. Its downstream consumers need tag display metadata, section/balancer failover metadata and AdGuard inline-rule inputs, not `OutboundSource.cached_nodes`. After #91's current exact-head CI passes, extract/reuse one compact telemetry projection and the existing inline-rule snapshot; add parity tests for tag labels, failover groups and AdGuard ingest. Do not start a parallel clone refactor before #91 is stable.

No additional full-store clone was removed in this inventory pass. The goal is to select projections by consumer contract, not to maximize a raw clone count.

### Branch DAG review: CLI extraction and duplicate geo boundary (#93/#94)

- **#93 CLI extraction:** head `9283f9a19860dbc0642f0d511814c88f07eb48b2`, based on #84; run `47378354695` active. Frontend/ShellCheck, rustfmt, Clippy, unit tests, service-probe, Pure-Rust and MIPS checks SUCCESS; musl cross-compilation and ARM package gate remain. Approximately 3.6k lines are moved from `ubus_bridge.rs` into four private modules (`cli_components`, `cli_dns_fuzzer`, `cli_early`, `cli_routes`). This can improve file navigation, but the new modules currently use `use super::*`; that preserves broad implicit coupling. Treat it as a behavior-preserving organizational split, not a runtime optimization or a true dependency boundary. Review explicit imports, Full/Light build coverage and command-result parity before promotion. It overlaps `ubus_bridge.rs` edits in #90 and must be reconciled on one combined head.
- **#94 geo extraction:** head `57e0c0a52968476b40d9986d0d59144378c87a49`, based on #82; run `47378623008` active. Frontend/ShellCheck, rustfmt, Clippy, unit tests, service-probe, Pure-Rust and MIPS checks SUCCESS; musl cross-compilation and ARM package gate remain. Its `src/geo.rs` blob SHA is exactly the same as #39's `e1bc52e2c5f1673adc409b293d024a326f6c7cad`. The intended geo extraction already exists in #39, and #89 is based on #48 → #39 while carrying the allocation-optimized `geo.rs`. #94 is a duplicate promotion line; do not merge it separately or let its older implementation overwrite #89's optimized scanner.
- Repository coordination load is now 47 open PRs and 148 branches. Freeze new branch creation until the active stacks are reconciled. A green run on a duplicate branch does not add a unique capability.

### Tracked-tree hygiene scan — no mass deletion justified

Read-only scan of the Rust 2.0 integration baseline `3820165767c77011d4fcd39957b8ed8322f09f80` found 634 tracked blobs totaling 29,675,522 bytes. No tracked `.env`, `.DS_Store`, temporary/backup/log/core-dump files, `node_modules`, `target`, `__pycache__` or common IDE cache directories were found.

Only two exact duplicate-blob groups exist:
- `fe-app-tachyon/locales/tachyon.pot` and `luci-app-tachyon/po/templates/tachyon.pot`.
- `fe-app-tachyon/locales/tachyon.ru.po` and `luci-app-tachyon/po/ru/tachyon.po`.

These are intentional frontend/LuCI translation mirrors used by locale synchronization and packaging; do not delete one side without changing and testing the build contract. Large `main.js`, `i18n_ru.js`, screenshots and compiled frontend assets are package/documentation inputs, not orphans. The large Rust hotspots are upstream-shared source, not fork-only duplication.

Current defensible cleanup candidates remain the compiled legacy `.lmo` artifact in #80 and the private SFTP `.env.example` plus unreferenced README divider SVG in #82. No broader deletion is justified by this scan.

### 6.9 Not justified now

- SQLite/embedded DB: current JSON store and UCI compatibility do not establish a database requirement.
- A second service supervisor: OpenWrt already uses procd; Entware has its own init hooks.
- jsonrpsee as a ubus replacement: ubus has its own call envelope, session tokens, object/method dispatch and ACL contract.
- Microservices or a general web framework: would add deployment and dependency overhead without a proven operational need.

### 6.9 Country detection allocation reduction (#89)

- `detect_country_code` is called from 39 locations in `src/config_gen.rs` and one location in `src/store.rs` on the #48 source base. The previous path allocated a lowercase copy for every non-flag label and an uppercase String for each ISO token.
- The new ASCII path uses case-insensitive byte matching without a temporary lowercase String; standalone ISO codes are matched from two ASCII bytes without a temporary uppercase String. Non-ASCII labels retain Unicode `to_lowercase()` for Russian aliases.
- Regression tests cover flag extraction, mixed-case English aliases, UK → GB, and all 45 supported ISO tokens in upper/lower case.
- PR #89 code-bearing SHA `ca21a24c09196ede72d53d7764a8164112cf3372`; current HEAD `08b966b03d1ca13d2c2b8bd17ba826ded7b11953` is generated locale-only. Run `47376023912` completed 4/4 SUCCESS including ARM64 package; the branch still needs reconciliation with current #48 before promotion.
- No CPU, latency, throughput or RSS benchmark exists yet. This is a source-level temporary-allocation reduction only.

### 6.10 Existing upstream HTTP parsing work

- Historical upstream PRs #657/#658 were closed without merge, but their borrowed `parse_header`, `parse_request_line` and `extract_token` behavior is already present in current upstream `main`/`2.0` and fork integration. Do not port these changes again.

## 7. Build and CI architecture

- `build.sh` builds Full/Light editions; default targets are aarch64 and x86_64; `all` includes eight target triples.
- It packages OpenWrt IPK/APK and Entware tar.gz outputs, then writes SHA256SUMS.
- CI runs Full/Light tests, fmt, Clippy, pure-Rust checks for x86_64/aarch64, MIPS32 atomic static checks, cross-checks six musl targets, ARMv6/ARMv7 package builds and a native ARM64 package job.
- CI auto-commits generated locale/frontend files on qualification branches with `[skip ci]`; therefore current branch HEAD can differ from the code-bearing SHA tested by a workflow. Record both. The workflow also uses `cancel-in-progress: true`; avoid pushing another change to a branch while its qualification run is active.
- `build.sh` defaults to `TACHYON_BUILD_STD=1` and uses `RUSTC_BOOTSTRAP` plus `-Z build-std`; CI explicitly disables that path for ARMv6/ARMv7 package builds. Keep this distinction visible in reproducibility work.
- CI does not currently prove every target listed by `build.sh all`; MIPS has a static atomic check but no equivalent cross-build in the inspected workflow.

## 8. Branch and integration hygiene

- 46 open PRs and 146 branches were observed at the latest repository listing. Do not add a new branch for every small step.
- #78 → #80 → #82 → #84 is now an explicit stack. #84's merge commit `4bd6a88800eab6c7be5c60465a629decd08e1d06` has #82 as a parent; its PR remains Draft and CI run `47373433526` is in progress.
- #39 → #48 → #87 is the geo/sync and parser stack; #89 is a sibling child of #48.
- #88 is stacked on the updater ownership/backup sequence ending at #75.
- The separate architecture-clean branch overlaps #39 and remains on hold.
- #83 targets legacy `main`; do not transplant it into the Rust 2.0 line.
- Do not infer a combined PASS from parent/sibling PR runs. Qualify the exact combined head.

## 9. Runtime constraints

Read-only snapshot:
- ARM64/aarch64; reported Tachyon `2.0.0-rc.5`; Core running.
- 494,912 KiB RAM total; 254,528 KiB available.
- Core RSS 38,043,648 bytes.
- Overlay 84% used; 30,132 KiB available.
- Installed package/source SHA is not yet matched to a GitHub artifact.
- Router audit returned `SERVICE_RUNNING_HOLD`; the general health probe failed.

Implication: preserve low runtime dependency count, avoid additional daemons/databases, track installed package size and flash headroom, and do not claim an improvement without a same-device baseline.

## 10. Target architecture rules and acceptance

1. Keep one control-plane daemon and the separate Core process.
2. Give mutable state one checked transaction owner.
3. Give binary install/backup/rollback one lifecycle owner and truthful partial-failure receipts.
4. Keep REST, UBUS, MCP and Telegram as adapters over shared domain operations.
5. Keep OpenWrt and Entware platform backends explicit.
6. Extract parsers behind private interfaces; preserve generated Core JSON and URI behavior with golden tests.
7. Add no dependency without a documented compatibility/security/size/maintenance benefit.
8. Keep historical activity in Git; keep current docs concise.

Independent proof:
- Full/Light tests, fmt, Clippy, pure-Rust and cross-target checks.
- Frontend, locale, ShellCheck, package-builder and service-hook tests.
- Exact-head ARM64 package job and independent archive payload SHA/mode/manifest checks.
- MCP conformance if the SDK changes.
- Golden parser/config tests, concurrency tests and failure-injection tests for updater/rollback.
- Read-only device version/provenance, RAM and flash checks before deployment.
- Same-device before/after benchmarks for any performance claim.

### Baseline mutation-path findings

Read-only scan of `qualification/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80` found these gaps. Counts are lexical call-site counts, not runtime invocation counts:

- `api.rs`: 31 direct `let _ = core.apply_or_reload().await` sites. Several follow a successful persistence path. Classify each as intentional best-effort or required error propagation; a mutating endpoint must not return success if runtime application failed.
- `ubus_bridge.rs`: 13 `let _ = sync_uci_to_rust_store_inner(...)` sites.
- `persist_json_sections()` returns no result and discards JSON/UCI file-write errors. The scan found 25 textual occurrences including the definition (24 call sites).
- Baseline `transaction::commit_transaction` accepts a whole candidate without an expected revision. `store_generation` exists but is not used as a stale-candidate compare-and-swap in that baseline path. PR #57 adds the regression test; #60 adds `ExpectedStore` checks (generation plus serialized snapshot) before compile and publication; #66 applies checked commits to 27 partial REST mutation paths; #73 captures source state before async parsing. Full replacement/import/restore routes still require explicit revision or overwrite semantics.
- PR #79 adds compatibility persistence receipts, but caller propagation/reconciliation and stale post-commit mirror publication remain separate work. These are Draft/stacked changes, not baseline behavior.
- UCI state is not merely dead duplication: `JSON_SECTIONS_STORE`, `config_sections.json`, `/etc/config/tachyon`, mtime tracking and pending reload state preserve LuCI batch edit/apply and external UCI compatibility. Treat it as a versioned staging adapter around the canonical `RouterStoreData`/`tachyon.json` state; prove set/add/delete/changes/apply/confirm/revert and external edit reconciliation before simplifying it.
- `commit_transaction` persists validated state and generated Core configuration; runtime Core/network apply and verification occur later through caller paths. The actual operation boundary is therefore distributed. Define one internal coordinator and typed receipt distinguishing persisted, applied, verified, rolled back and recovery-required states. Do not mechanically replace every ignored result or add another store/lock/daemon.

The #88 rollback receipt distinguishes commit failure from apply failure. If the transaction reports that persistence rollback itself failed, it returns `changed=null`, `rollback_confirmed=false` and `stage=commit_rollback` rather than claiming `changed=false`; ordinary commit failures report unchanged only when restoration is confirmed. A regression test covers the uncertain state. This improves truthfulness but does not make the full persistence/apply/verify sequence atomic.

Required regression tests: concurrent partial edits from one revision must merge safely or return a conflict; injected persistence/apply/verify failures must never return false success; Last Known Good must advance only after verified apply; process restart at each transaction phase must recover deterministically.

## 11. Decision log

- Keep Tachyon Core unchanged and external.
- Keep the single-daemon model.
- Keep OpenWrt procd and Entware init hooks.
- Prototype native OpenWrt package archive tools before rewriting the custom packer.
- Evaluate official rmcp before extending the custom MCP protocol layer.
- Keep HTTP and regex implementations until measured alternatives pass compatibility and resource gates.
- No bulk deletion or production deployment without explicit authorization.

## 12. Performance and lock-boundary review — 2026-12-04

### #90 — owned JSON and route explanation

- MCP request handling now borrows read-only `params` and `arguments` rather than cloning JSON subtrees.
- Owned response values use in-place redaction. The helper preserves the existing redaction rules; callers in MCP, diagnostics, REST and UBUS own the value being modified.
- Diagnostics support-bundle and report assembly avoid redacting a nested config and then redacting the containing report a second time.
- Read-only API handlers move network `send_json(...).await` outside the store read guard.
- Route explanation uses a route-only `RouterStoreData` snapshot, not the full store. Snapshot inputs are copied under a short read guard after asynchronous ARP/DHCP reads; rule-set matching executes after the guard is dropped.
- Audit of the route matcher found the snapshot includes the settings, section, condition, balancer-ID and parental-profile fields currently read by `explain_route_with_mac_table` and its matching helpers. Existing test verifies included/omitted fields; require an end-to-end output-equivalence test against the full-store path for representative condition, default-section, global-exclusion and parental cases before approval.
- Current exact head `c6e62401d11bcd21141a6134f72454a55ad21b7b`; CI run `47379120063` started. Previous test compile error was a move-after-use in the parental parity assertion; fixed by borrowing expected. Route-output parity covers exclusions, LAN/domain bypass, condition matching, parental blocking, default and full-tunnel fallback. No runtime benchmark yet.

### #91 — background store snapshots

- AdGuard/hosts update captures only active URLs and inline-rule inputs before network fetch; DNS telemetry uses detached rule inputs; DNS block stats copies only device registry and LAN-device fields.
- Smart Detect worker uses a narrow configuration snapshot and four-field live telemetry snapshot rather than full RouterStoreData/LiveTelemetry copies.
- Smart Detect status now builds the public JSON payload from borrowed store state and releases the store guard before reading runtime state; it no longer clones the full store.
- Regression tests cover worker snapshot matching and public status fields. Exact head `d8b39d2630b904fd040c40009e5ac28857b07588`; CI run `47375390184` all four jobs SUCCESS; ARM64 artifact 15862637083 independently verified. No deployment.
- Source was ported from upstream PRs #675/#678 only after confirming the fork files matched the upstream PR bases by blob SHA and upstream main had no intervening edits to those files.

### Performance evidence and limits

- Fork #82 artifact 15857969216: exact-source Full ARM64 APK/IPK payload identity verified; both contain identical 5,140,216-byte binary with SHA256 `f54e2bd1ed766e18a2cbdeda284ff5631d6c74d5b557f558d9f9da80b22fb666`.
- Upstream baseline and fork #82 share identical 31-file Rust source trees and Cargo manifests/lockfile. Fork packaging scripts differ, so package size comparisons across workflows are not A/B evidence.
- No numeric speedup, RAM reduction or latency improvement is claimed. Next benchmark must use the same device, Core binary, config, edition, workload, warm-up and measurement window; record p50/p95 latency, peak RSS and CPU. Router health/source identity currently remain on HOLD.


## Cleanup audit — 2026-12-04

- Audited the recursive tree at PR #90 source snapshot `839afdc461c5f73ea65751d906f2475c6a788ba8`: 632 tracked blobs / 29,345,251 bytes. No tracked temporary, backup, log, `.DS_Store`, `.env` or compiled `.lmo` artifacts were found.
- All 36 English/Russian documentation screenshots and the README illustration SVGs are referenced. The duplicate PO/POT pairs are identical Git blob objects at two required frontend/LuCI paths; removing a mirror path would not reduce Git object storage and could break packaging.
- A suspected orphan, `src/platform_keenetic.rs`, is consumed by `src/sys_info.rs`; no unreferenced top-level Rust module was established.
- Cleanup PR #82 removes the proven orphan divider SVG and stale SFTP `.env.example`. `tmp_msg.txt` is absent from the Rust 2.0 integration tree and exists only on the separate legacy `main` line.
- Conclusion: no additional file deletion is justified by current evidence. Continue removing only files proven unused across source references, generators, tests, packaging and runtime consumers.

### Base-branch drift requiring reconciliation

The #48 base branch advanced from `474badac6ce8da9f2d997a36170398a32a27931a` to `2f6194e9fb687caed05e97c09a578e4256c9219a`. The intervening change hardens CI: it adds Prettier checks, fails on unexpected generated/untracked frontend changes, exports the exact frontend-qualified source SHA, and binds the APK/IPK payload binaries to the source build. #87 and #89 remain based on the previous #48 head; current comparisons are diverged (26 ahead / 2 behind for #87; 11 ahead / 2 behind for #89), and GitHub reports both PRs unmergeable. Their current CI results are useful component evidence but not final combined-base qualification. Reconcile onto the current #48 head and rerun before promotion. No force-push or PR merge was performed.


## 13. Review checkpoint — 2026-12-04 16:47 UTC

### PR #90 — exact-head Clippy failure and narrow correction

- The Rust job for run `47379120063` failed after `cargo fmt --all --check` passed. Full/Light Clippy reported `src/diagnostics.rs:4716`: `explain_route_from_state` was dead code in the unit-test binary (`-D dead-code` via `-D warnings`). Frontend/Locale and ShellCheck/Packager jobs passed; ARM64 package job was skipped after Rust failure.
- The previous failed code head was `c6e62401d11bcd21141a6134f72454a55ad21b7b`.
- On the existing PR branch `qualification/product-upstream-mcp-borrowed-params-20261204`, commit `32f02512a21747563db645be098367ffec24384e` adds `#[cfg_attr(test, allow(dead_code))]` to the MCP route helper. The production `#[cfg(feature = "mcp")]` condition and runtime implementation are unchanged.
- No Actions run was visible for the new commit at this checkpoint. This is a source correction, not a CI pass; fresh exact-head qualification is still required.

### PR #91 — background snapshot review

- Exact head `d8b39d2630b904fd040c40009e5ac28857b07588`; run `47375390184` completed all four jobs successfully, including the qualified ARM64 package job.
- `adguard_hosts.rs` now captures only global static-host lines and enabled-section DNS-host inputs for parsing/telemetry; DNS block stats copy the device registry and LAN-device fields rather than the full store.
- `smart_detect.rs` builds the status configuration from borrowed store state and narrows the worker snapshot. Regression tests compare snapshot behavior with the original full-store behavior and preserve the public status fields.
- The PR remains Draft and unmerged. No same-device benchmark was run.

### PR #96 — Telegram observer projection and AI Doctor clone reduction

- At the early head `a64f2fcb034f0a68f93c8d4c642b97455a2a4609`, the Telegram observer still cloned the full store. The follow-up introduced `BotEventObserverStoreSnapshot::from_store`, replacing that clone with a purpose-built `RouterStoreData::empty_base()` projection.
- The projection retains only the inputs consumed by notifications: WAN failover setting; Telegram language, notification flags and quiet-hours settings; section IDs/labels/active tags/source and balancer refs; balancer IDs/names/modes; outbound-source display metadata; and enabled TLS server identity/certificate fields.
- Custom outbound JSON is reduced to its `tag` only. Bot tokens, admin IDs, webhook secrets, managed-router data, source cache payloads and unrelated store collections are not copied. Subscription timestamps/errors and cached-node counts, parental-blocked status and Smart Detect domain count are derived into small side maps/scalars.
- `bot_event_observer_snapshot_copies_only_notification_inputs` checks omission of secrets/cache payloads, tag-map and display-name parity, per-flow balancer behavior, language and notification/quiet-hours parity.
- The observer still copies the bounded event and honeypot rings it must compare for sequence/deduplication. It releases the store read guard before Core requests and notification I/O. This supersedes the earlier full-store-clone follow-up; no numeric performance claim is made without device measurements.

### Branch hygiene and cleanup

- Current work already has many open Draft PRs. #90, #91 and #96 are siblings on the cleanup base; #92 and #90 both touch `api.rs`; #93 touches `ubus_bridge.rs`, also changed by #90. Reconcile the branch DAG and run exact combined-head CI before promotion.
- #94 duplicates the geo boundary already carried by #39; do not merge it separately. #80/#82/#84 cleanup stack still needs base reconciliation even though earlier exact-head CI passed.
- The cleanup audit found no further deletions justified. Keep locale mirrors, generated assets and referenced documentation images.
- No runtime benchmark, merge, package promotion, install, router mutation or Core modification occurred.

## 13. Module-boundary and latest qualification audit — 2026-12-04

### UBUS CLI extraction — PR #93

Source inspected at branch head `9283f9a19860dbc0642f0d511814c88f07eb48b2`:

- `src/ubus_bridge.rs` is 753,516 bytes / 19,942 lines on this branch.
- Approximately 3,600 lines were moved into four private children: `cli_early.rs` (720 lines), `cli_components.rs` (608), `cli_dns_fuzzer.rs` (1,031) and `cli_routes.rs` (1,269).
- Parent retains module declarations and dispatch entry points. Each child exports one `pub(super)` handler.
- All four children currently use `use super::*`. This is a file split, not yet a narrow dependency boundary: imports are implicit and parent namespace coupling remains. A non-blocking architecture comment was posted to PR #93 (comment ID `7418022288`) recommending explicit minimal imports/common private helpers.
- CI at the observed head: Frontend and ShellCheck PASS; Rust/Full/Light still running. Require command-output parity and exact-head CI. This refactor is structural; no runtime speedup is claimed.

### URI dispatcher extraction — PR #95

Source inspected at branch head `d2debc8c86b5c4fc8fb516b4cab2e22397989a03`:

- `src/config_gen/proxy_uri.rs` is 41,644 bytes / 1,036 lines and contains the URI dispatcher.
- `src/config_gen.rs` remains 1,375,200 bytes / 36,139 lines. The parent registers `proxy_uri` and preserves the public `parse_proxy_uri` path through `pub use`.
- The latest code head replaces `use super::*` with an explicit import list from the parent module after review comment `7418022956`; protocol-specific decoders intentionally remain in the parent. This is a safe staged extraction, but not yet a fully independent parser boundary.
- The explicit-import change is present in code SHA `50452c48c26e2d2c3639e6d8e97269e3693c66be`; run `47380474142` has Frontend/ShellCheck PASS and Rust in progress. Move one protocol family at a time later with golden tests; do not expand this PR into a wholesale config compiler rewrite.
- PR #95 is stacked on #87 and has no current-head checks; qualify the parent stack first.

### WDTT/CSQTT parser and branch drift

- The inspected `src/config_gen/wdtt.rs` is 34,898 bytes / 1,049 lines, has explicit imports from `uri_common`, `geo` and `store`, and includes regression tests for concatenated CSQTT keys, UTF-8 byte offsets, version prefixes and literal `v=` in values.
- PR #87 head `b96cf3b3e44d007c86165b565decec04cefb0553` still targets old #48 base `474badac6ce8da9f2d997a36170398a32a27931a`, while current #48 head is `2f6194e9fb687caed05e97c09a578e4256c9219a`. GitHub reports #87 not mergeable and no check runs on its current head. #92 has the same stale #48 base. Reconcile before qualification; #95 depends on #87.

### Snapshot performance work

- PR #91 head `d8b39d2630b904fd040c40009e5ac28857b07588` narrows AdGuard/DNS and Smart Detect store/telemetry snapshots. Exact-head Frontend, ShellCheck, Rust/Full/Light and qualified ARM64 package checks all succeeded (4/4).
- PR #96 head `a64f2fcb034f0a68f93c8d4c642b97455a2` narrows Telegram observer and AI Doctor telemetry copies to the fields actually consumed. Frontend/ShellCheck pass; Rust job is in progress.
- PR #90 head moved to `8edf5508b9fdbc49364f9af132399bbf3d6b252b`; the previous Rust/ARM64 attempt was cancelled after the branch advanced. Current ShellCheck passes, Frontend is in progress; exact-head Rust/package gates remain outstanding.
- These changes reduce source-level copies/lock scope. No numeric CPU, latency, throughput or RSS improvement is claimed without a same-device benchmark.

### Remaining snapshot and clone inventory

- The two read-only AI Doctor `LiveTelemetry` clones in `execute_readonly_tool` (`get_core_health` error fallback and `get_config_diff`) were replaced in #96 with borrowed read guards and borrowed JSON fields. Response keys/values are preserved; the read guard is held only while the JSON value is serialized.
- The Telegram `observe_and_notify_events` full `RouterStoreData` clone has also been removed by `BotEventObserverStoreSnapshot`. The observer keeps only the notification/display fields and small derived maps; secrets and large cached payloads are omitted.
- Bounded `LiveTelemetry.events` and `honeypot_hits` vectors remain copied because the observer compares them outside the lock for sequence/deduplication. Do not remove these without proving event replay and race semantics. Preserve candidate clones used by checked transactions.

### Cleanup result

No additional orphan file was proven by this pass. Keep the existing cleanup scope #80/#82; preserve locale mirrors, referenced assets, generated edition bundles, fixtures, scripts and platform adapters.


## 14. Exact-head refresh — 2026-12-04 16:54 UTC

### Branch/CI refresh

- #80 head `0779925a6abcdf5900e64699ad1b2927b3097468`, run `47375805717`: 4/4 SUCCESS including ARM64 package.
- #82 current head `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d`, run `47379867917`: ShellCheck SUCCESS, Frontend still running; Rust/ARM64 gates not yet qualified. Earlier #82 run on `6fc20c3019956927bb369460edb88ce31cc999f1` is not exact-head evidence.
- #84 head `4bd6a88800eab6c7be5c60465a629decd08e1d06`, run `47373433526`: 4/4 SUCCESS; artifact `15860744410` was independently checked.
- #87 current HEAD `b96cf3b3e44d007c86165b565decec04cefb0553`; code-bearing SHA `f7126d4e477d8b9b3a4144d2d621ebf139cbdede`; current HEAD adds only four generated PO/POT timestamp changes. Run `47377349206` completed 4/4 SUCCESS, including the ARM64 package gate. The PR still targets old #48 base.
- #88 current HEAD `a5d8cda3aa373a8b1377f3f687f0c84d67998b74`; rollback receipt code SHA `69e89ac4336481b871faaf60421c2dfff46c4a93`; workflow/source-pin code SHA `be0806f76c434576d679410b9c79049443d9c3a1`; current HEAD is generated-assets-only. Run `47379344906` completed 4/4 SUCCESS including ARM64 package qualification.
- #89 code SHA `ca21a24c09196ede72d53d7764a8164112cf3372`; current HEAD `08b966b03d1ca13d2c2b8bd17ba826ded7b11953` is locale-only. Run `47376023912` completed 4/4 SUCCESS including ARM64 package; old #48 base still requires reconciliation.
- #90 current HEAD `2e8e91fb11b7ed91929ca5c924dd4f3a7c834b6a`; run `47380386891`: Frontend/ShellCheck pass, Clippy in progress. Earlier Light Clippy failure was a dead-code warning on the MCP route helper; the current branch has a narrow feature/test fix. Do not mark qualified until this run completes.
- #91 current HEAD `d38745b49600e9b88c718caaaae4d6425ba86c6a`; run `47380505668`: ShellCheck pass, Frontend in progress. Previous head `d8b39d2630b904fd040c40009e5ac28857b07588` passed 4/4 including ARM64, but does not qualify the newer head.
- #92 code SHA `bfa5038b6ea8a29cf37fe69e84d954e99a8f59f7`; current HEAD `dbb48c7f25dc290c02b697f5f6ba6328df010a99` is locale-only. Run `47376015091` completed 4/4 SUCCESS including ARM64 package; old #48 base still requires reconciliation.
- #93 exact head `9283f9a19860dbc0642f0d511814c88f07eb48b2`; run `47378354695`: Frontend/ShellCheck and Rust tests/static checks pass; ARMv6/ARMv7 package qualification is active. Four child modules still use `use super::*`; this remains an explicit-import review item.
- #95 current HEAD `5b84c2fded32477e29064376ed56e193a50ce4c9`; code SHA `50452c48c26e2d2c3639e6d8e97269e3693c66be`; current HEAD is locale-only. The code commit replaces the wildcard import with an explicit import list. Run `47380474142`: Frontend/ShellCheck pass, Rust unit tests in progress. An earlier rustfmt failure on the import-list line break was corrected before this run.
- Historical checkpoint: at head `a64f2fcb034f0a68f93c8d4c642b97455a2a4609`, the Telegram full-store clone remained. Superseded by `BotEventObserverStoreSnapshot` and current #96 head `66d4f149aca4712ca91a38f176f7949bd0a80e11`.
- #94 remains a duplicate geo extraction; keep only the #39/#89 implementation.

### Performance and cleanup boundary

- #89 and #92 have full component CI/package evidence on their code-bearing SHAs, but both remain on the old #48 base. This is not permission to merge or promote.
- #91's earlier head passed 4/4, but current head d38745 requires its own CI result.
- No new dependency was introduced by these optimizations. No same-device benchmark has established numeric CPU, latency, throughput or RSS gains.
- Recursive cleanup audit found no further safe deletion. Preserve PO/POT mirrors, generated edition assets, screenshots, fixtures, package hooks and platform adapters.
- No merge, release, install, deployment, router mutation, service interruption or Tachyon Core modification occurred.


### Manual rollback receipts and ARM64 package provenance (#88)

- Rollback receipt code commit: `69e89ac4336481b871faaf60421c2dfff46c4a93`. Workflow source-pin/rerun-safety commit: `be0806f76c434576d679410b9c79049443d9c3a1`. Current branch HEAD `a5d8cda3aa373a8b1377f3f687f0c84d67998b74` is a generated-assets-only child.
- Run `47379344906` attempt 2 completed 4/4 SUCCESS. Artifact `15864386839` records `source_commit=a5d8cda3aa373a8b1377f3f687f0c84d67998b74` and `tested_source_commit=be0806f76c434576d679410b9c79049443d9c3a1`; commit comparison confirms the package source is one generated-assets-only child of the tested commit.
- The previous ARM64 job checked out a mutable branch name. Frontend locale generation can advance that branch after the workflow event, so a valid package checksum did not prove that the packaged source was the exact source tested by the workflow.
- The workflow now exports `package_source_sha` after frontend generation, checks out that immutable SHA in the ARM64 job, and verifies it is either `GITHUB_SHA` or exactly one generated-assets child. Build metadata records both `source_commit` and `tested_source_commit`.
- The frontend job is rerun-safe: if a prior attempt already pushed one generated-assets child, it verifies the parent and changed-path allowlist, resets to that immutable child and reuses it instead of attempting a non-fast-forward second push.
- The ARM64 job builds only Full (Full/Light are covered by general checks) and extracts the binary from APK and IPK, requiring byte-for-byte equality with each other and the build output. Artifact naming is tied to the exact packaged SHA.
- Root cause for the earlier binary-hash mismatch: `build.sh` defaults to `full light` and reuses the same `target/<triple>/release/tachyon` path. The Full APK/IPK are created first, then the Light build overwrites that path; the old CI metadata hashed the final Light binary while publishing the Full package. In artifact `15862458915`, the extracted APK and IPK binaries were identical (`939df146…`), but `build-info.txt` recorded `d6c5be7…`. Setting `TACHYON_EDITIONS=full` prevents both the extra Light compile and this incorrect cross-edition hash attribution. The new artifact `15864386839` proves the fix: build-info, APK and IPK all contain binary SHA-256 `a3411a0364f435224930fef18c8e00e86e8f47b18312f80f29ae43c715aa4a00`.
- Prettier check-only guards run before and after the write-mode frontend CI script. A first run caught two stale indentation changes in `render.ts`; they were normalized. Unexpected source/untracked changes now fail the frontend job.
- No package was installed and no router configuration or running service was changed.


### PR #90 — route snapshot test failure and correction

- Run `47380386891` completed with Frontend and ShellCheck SUCCESS but Rust test failure: 778 passed, 1 failed. `diagnostics::tests::route_explain_snapshot_copies_only_routing_inputs` observed a seeded default section (`sec_media_desync`) in the fixture because the test constructed the outer `RouterStoreData` with `Default::default()`.
- Commit `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4` changes the projection tail to `..RouterStoreData::empty_base()` and also makes the test fixture start from `RouterStoreData::empty_base()`. This fixes the side-effect path and isolates the test input from default seeding.
- New exact-head run `47381539881` is active. ShellCheck passed; Frontend was still running and the Rust job had not yet been reported at the last check. Do not claim qualification until exact-head Full/Light and package gates finish.

## 2026-12-04 — continuation audit: explicit boundaries and branch requalification

### #95 — explicit URI dispatcher dependencies

- `parse_proxy_uri` was moved from `src/config_gen.rs` to `src/config_gen/proxy_uri.rs` (approximately 1,028 lines). `config_gen.rs` retains `pub use self::proxy_uri::parse_proxy_uri`, preserving the existing entry point and parser API. This is structural isolation, not a runtime optimization.
- Review identified `use super::*` as an overly broad dependency boundary. Replaced it with an explicit import list in commit `21f98b8125fd4a5b4172355118fd9d75c944b593`. Run `47380112087` failed `cargo fmt --check` only because rustfmt wanted a different line wrap; corrected in commit `50452c48c26e2d2c3639e6d8e97269e3693c66be`. Current branch head `5b84c2fded32477e29064376ed56e193a50ce4c9` is a generated PO/POT-only child. No CI run on the corrected code-bearing SHA was observed.
- #87 has since been rebased; #95 still targets the previous #87 head. Current comparison is diverged 9 ahead / 4 behind. Rebase only after #87's post-rebase exact-head qualification; then rerun the full suite.
- Keep protocol-specific decoders in the parent for now. Split decoder families in separate small changes with explicit imports and golden/regression tests; do not widen #95 into a bulk parser rewrite.

### #96 — upstream telemetry snapshot provenance and clone reduction

- The fork base `6fc20c3019956927bb369460edb88ce31cc999f1` and upstream PR base `02d55d51a63f82f8c5e85c4fe54d2b9f7f4e6fc2` have identical blob SHAs for `src/tg_bot.rs` (`f4890371a0d6b47b4f88d25771d666c325e8f0ac`), `src/tg_bot/tests.rs` (`c1cd22fd6962da2e065481ce6803c18bf2ca1e90`) and `src/ai_doctor.rs` (`9b2b578380c211e36580cedfe6aa2fb8c9b9cfda`). This confirms the fork port starts from the same source blobs as upstream PRs #676/#677.
- #96 narrows Telegram observer inputs to Core/WAN/DNS/event/honeypot fields and AI Doctor v4 to fields used in its report. It preserves event sequence/deduplication and AI Doctor context fields. Upstream PR #676 and #677 report full CI success.
- A follow-up source review found two more full `LiveTelemetry` clones in `execute_readonly_tool`: the `get_core_health` error fallback and `get_config_diff`. Both are now removed in commit `86c532508fc7eefaace3cc9289c55b8fada20e86`: the former borrows only Core/WAN/DNS/outbound-health fields; the latter borrows config-drift and desired/applied digests. JSON keys and values are unchanged; the read guard is held only while the JSON value is serialized.
- Current #96 head is `66d4f149aca4712ca91a38f176f7949bd0a80e11`; run `47384246940` has ShellCheck/Packager and Frontend/Locale PASS, with Rust checks in progress. The Telegram observer uses a narrow snapshot and AI Doctor fallbacks borrow only the fields needed. The branch is still based on old #82 and must be reconciled before promotion. No numeric speedup is claimed.

### #90 and #91 — side-effect-free worker projections

- #90's previous run `47379120063` failed Clippy because `explain_route_from_state` was compiled into a test target where its only caller was inactive. The helper is now gated by the MCP feature in commit `2e8e91fb11b7ed91929ca5c924dd4f3a7c834b6a`. The route fixture was corrected to find the VPN section by ID, and the route projection now uses `RouterStoreData::empty_base()` rather than `Default::default()`; the latter imports legacy files and runs migrations. Current head `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4`; run `47381539881` has ShellCheck, Frontend/Locale and Rust/Full/Light PASS; ARM64 package build is still running.
- #91's Smart Detect snapshot likewise uses `RouterStoreData::empty_base()` so a worker projection cannot trigger legacy-file import/migration side effects. Current head `d38745b49600e9b88c718caaaae4d6425ba86c6a`; run `47380505668` passed 4/4, including ARM64 package qualification. Reconcile onto current #82 before promotion.

### Branch-DAG reconciliation — latest comparison

- #48 current head `2f6194e9fb687caed05e97c09a578e4256c9219a` vs #87/#89: #87 is ahead 28 / behind 0; #89 ahead 13 / behind 0. Both are rebased and mergeable. Their prior runs `47377349206` and `47376023912` passed four jobs before rebase; no post-rebase exact-head CI was observed. #92 is now rebased onto #48 (ahead 5 / behind 0); run `47383228361` is in progress.
- #82 current head `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` vs #90/#91/#96: diverged 28/2, 5/2 and 4/2 ahead/behind. #91 has exact-head 4/4 evidence; #90 still has its ARM64 package job active; #96 has a new exact-head run in progress. Reconcile each stack onto current #82 and rerun combined CI.
- #84 current head `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80` vs #93: diverged 15/3. Run `47378354695` passed four jobs before the latest import changes; current corrected head `1277aff18d3b9aca2a117c6deb252e105a76fe69` has a new pending run `47383478547`. Rebase onto current #84 before promotion.
- #87 current head `73374c9044e212bce658ac250e4bd66333189e12` vs #95: diverged 9/4. #95 is unmergeable until rebased onto the current parent.
- Cleanup chain #80 → #82 → #84 is aligned: #82 uses #80 head `0779925a6abcdf5900e64699ad1b2927b3097468`; #84 uses #82 head `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d`. Current runs `47379867917` and `47380146614` are still active.
- #94 duplicates geo extraction already present on #39 → #48 → #89; do not promote it separately.

## 13. Pure-Rust Core telemetry projection — PR #99

- `build_pure_rust_core_telemetry` previously cloned the entire `RouterStoreData` before parallel Core requests. The aggregation helpers only consume section IDs/labels/enabled flags and outbound/balancer refs, balancer records, outbound source IDs/names/types/custom tags, server inbound IDs/labels, and AdGuard static/section DNS-host inputs.
- `telemetry_store_snapshot` now copies only those inputs. Outbound `custom_json` is parsed once and reduced to a minimal JSON object containing only `tag`; source passwords/subscription URLs and other config payload are not copied.
- The snapshot uses `RouterStoreData::empty_base()`, because `Default::default()` imports legacy files and runs migrations. This keeps projection construction side-effect-free under the read lock.
- Existing aggregation helpers consume the partial store without output-shape changes. Tests compare full-store and snapshot tag maps, AdGuard inline-rule JSON, server inbound labels and omission of secrets/unrelated collections.
- Base: qualified PR #91 head `d38745b49600e9b88c718caaaae4d6425ba86c6a`. PR #99 head `4a634c1f77b3ef432ccf01c70d39284f793fcc14`; exact-head CI `47383145877` pending. No runtime benchmark yet.


## 15. Doctor and UBUS snapshot review — PRs #97–#99

### #97 — Doctor / Leak Check / FakeIP projections

- Current head `fc88ef55a743664c544f4abd3ec56b5670f2d2f9`; now based on current #90 head `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4` (ahead 9 / behind 0). Run `47383924189` was cancelled after branch update; no active exact-head run is visible.
- `build_doctor_store_snapshot` must preserve the exact inputs used by `selective_tproxy_active`: settings `selective_tproxy`, `smart_detect`, `routing_strategy`, `proxy_mode`, `fakeip_enabled`; section `enabled`, `match_all`, `action`, `connection_type`. A review caught omissions in the first projection; these fields and a full-store-vs-snapshot parity test are now included.
- Doctor report also reads referenced condition matchers to detect FakeIP-disabled domain sections. It checks only whether `domains`, `user_domains`, `community_lists` and `remote_domain_lists` are empty, so the snapshot preserves `condition_refs`, copies only referenced enabled/disabled condition identity and uses empty-string sentinels for non-empty matcher lists. Do not remove these conditions or refs: that would silently omit the doctor finding.
- The route-snapshot fixture also needed to locate the VPN section by ID rather than assume it is element zero; `RouterStoreData::default()` seeds default sections. The fixture now uses `empty_base()` and ID-based lookup.
- #97 remains unqualified until exact-head Frontend, Full/Light Rust and package gates complete.

### #98 — UBUS leak-check projection

- Current head `f7b012d87c9373b32af63e355801e4cb40a6aca7`; it remains diverged from current #90 by 5 ahead / 3 behind. Run `47384419421`: ShellCheck PASS, Frontend/Locale in progress, Rust pending. Earlier run `47381941389` failed the inherited route-snapshot fixture test; rebase and rerun combined CI.
- The flow obtains Core proxy metadata before the store read, then copies only leak-check settings and the resolved exit tag under the read guard; Core requests and final response construction happen after releasing the guard. Runtime `core_running` is read separately instead of cloning all live telemetry.
- Keep output-parity tests for exit-tag selection, DNS/IPv6 settings and the final payload; no numeric latency or RSS gain is claimed.

### #99 — Pure-Rust Core telemetry projection

- Current head `80949cf3d2f0e37b78b7fe4df9606bea97dc8901`, stacked on #91 head `d38745b49600e9b88c718caaaae4d6425ba86c6a`; earlier run `47383145877` failed only rustfmt. Corrected run `47383761421` has ShellCheck/Frontend PASS and Rust tests/cross-target checks in progress.
- `telemetry_store_snapshot` copies section IDs/labels/enabled flags and outbound/balancer refs, outbound source IDs/names/types and only the `tag` member from custom JSON, balancers, server inbound IDs/labels and AdGuard static/section DNS-host inputs. It omits passwords, subscription URLs, unrelated settings, cached nodes and unrelated collections.
- It uses `RouterStoreData::empty_base()` to avoid legacy-file imports/migrations. Tests compare tag-display maps and AdGuard inline-rule output and assert secret/unrelated fields are absent. The snapshot reduces clone payload by design; benchmark before claiming runtime benefit.



## 2026-12-04 — latest CLI and HTTP branch synchronization

### #92 — HTTP header scanner rebase

- #92 has been rebased onto current #48 head `2f6194e9fb687caed05e97c09a578e4256c9219a`. Current branch head `bd17f90c2da59ce77a6f7258b007b5c89d77db63` is ahead 5 / behind 0. Run `47383228361`: Frontend/ShellCheck SUCCESS; Rust unit tests are running. Earlier run `47376015091` is pre-rebase evidence only.

### #93 — explicit imports and rustfmt correction

- The four extracted modules (`cli_early.rs`, `cli_dns_fuzzer.rs`, `cli_components.rs`, `cli_routes.rs`) now all use explicit parent imports; no `use super::*` remains in those four files. The latest changes aligned `cli_components.rs` and `cli_routes.rs` to rustfmt in commits `eb71fa25a1c4d40d2af18048b195776ff9447841` and `1277aff18d3b9aca2a117c6deb252e105a76fe69`.
- Run `47382870069` failed only `cargo fmt --all --check` on the previous import wrapping. Current head `1277aff18d3b9aca2a117c6deb252e105a76fe69` has a new pending run `47383478547`. #93 remains based on old #84 head `4bd6a88800eab6c7be5c60465a629decd08e1d06`; current #84 vs #93 is diverged 15/3. Rebase after the corrected exact-head CI is known.

### Current parent/child state

- #87/#89 are rebased onto current #48 and mergeable; their previous green runs predate rebase, so exact-head CI is still required. #95 remains based on the old #87 head and is diverged 9/4 from current #87.
- #90/#91/#96 remain based on old #82 head and are diverged 28/2, 5/2 and 4/2 from current #82. Their current exact-head runs are in progress; rebase after component qualification.

## Performance optimization checkpoint — 2026-12-04 17:20 UTC

### #90 — MCP, route projection, in-place redaction and read-lock boundaries

- Borrowed MCP JSON-RPC params and arguments; no deep clone of those subtrees.
- route_explain uses a route-only projection rather than cloning the entire store. The projection is created from RouterStoreData::empty_base(), avoiding Default side effects that import legacy files and run migrations. ARP/DHCP reads happen before the state lock; route rule-file matching runs after the guard is dropped.
- Owned JSON/string redaction is in-place across MCP, diagnostics, REST and UBUS. Read-only API responses are prepared under short guards and sent after guards are dropped.
- Route-result parity tests cover global exclusion, LAN bypass, domain bypass, default section and full-tunnel fallback; test fixtures now locate sections/conditions by stable IDs rather than assuming order.
- Previous exact head 96d2a1b passed Frontend, ShellCheck, Rust/Clippy/tests/Pure-Rust/cross-target and qualified ARM64 package. Latest head 38c54c1 adds a stable-ID condition assertion; run 47384778748 is active.

### #91 — background snapshots

- AdGuard/hosts and DNS telemetry copy only active URLs, inline-rule inputs and the minimal device registry fields.
- Smart Detect's 30-second worker uses a narrow store projection and four-field live telemetry snapshot; status JSON is built without cloning the full store.
- The projection starts from RouterStoreData::empty_base(), not Default::default(), so it cannot import legacy files or run migrations.
- Exact current head d38745b passed all four gates, including qualified ARM64 package, in run 47380505668.

### #96 — Telegram observer and AI Doctor

- Telegram observer now builds a detached store projection containing only notification settings, display metadata, subscription state/counts, parental blocked flags and Smart Detect domain count; it also snapshots only consumed live fields.
- AI Doctor v4 uses a narrow telemetry projection; read-only tool error/status payloads borrow only required live fields rather than cloning all LiveTelemetry.
- Current head 66d4f149; run 47384246940 has Frontend/ShellCheck PASS and Rust unit tests in progress.

### #97 — Local Doctor, DNS/IPv6 Leak Check, FakeIP Probe, AI Doctor

- Combined upstream PR #670/#674/#672/#673 source hunks onto the #90 branch without replacing its existing diagnostics work.
- Local Doctor projection keeps referenced conditions required by FakeIP matcher evaluation and selective-TProxy detection; unused conditions/fields remain omitted.
- Leak Check copies only DNS/FakeIP/WebRTC/IPv6 settings, Core/nft state and feature-gated Telegram inputs.
- FakeIP Probe carries the exact settings/section fields needed for probe and selective-TProxy parity.
- AI Doctor copies only provider/model, active sections, Core/firewall/connection/traffic report inputs.
- Current head 1653da44; run 47384471544 has Frontend/ShellCheck PASS and Clippy running. A rustfmt-only failure was corrected in the latest branch update.

### #98 and #100 — additional snapshots

- #98 narrows UBUS leak-check inputs, moves the base report object instead of deep-cloning it, reads only the first DNS address, and calls the existing resolver once after async probes. The uncommon store-leaf fallback in the existing resolver remains unchanged. Current head 238a1ab; exact-head CI run 47384915573 active.
- #100 builds the redacted /api/bootstrap store response and live JSON under separate short read guards, releasing both before tokio::join!. Existing redaction and response keys are preserved. Current head 1b366061; run 47383839721 has Frontend/ShellCheck PASS and Rust cross-target checks in progress.
- #99 is a separate Pure-Rust Core telemetry snapshot stacked on #91 and touches ubus_bridge.rs; merge it with #98 only after function-level conflict review and a combined exact-head CI run.

### Architecture and cleanup reconciliation

- PR #94 was closed as a duplicate: the geo module/store→geo dependency break already exists in canonical PR #39, with parser allocation work in #89. Keep #39 → #48 → #89 as the canonical line. PR #39's CI was green, but its ARM64 artifact metadata hash did not match the extracted package binary; provenance hold remains.
- Cleanup PRs #80/#82/#83 remain proposed, not merged. The local Home Lab source tree is still under HOLD_INVALID_INDEX_RECEIPT with 27 untracked entries and two edited journal files. Cleanup inspection returned CURRENT_MANIFEST_HOLD; backup inspection returned VPN_BACKUP_RELOCATION_HOLD SOURCE_PATH. No local deletion, git clean or archive relocation was performed.
- No numeric latency/RSS/CPU improvement is claimed until a same-device, same-binary/config/workload A/B benchmark is captured.


## 2026-12-04 — latest Telegram/Pure-Rust snapshot recheck

- #96 current head `267dea0e07b4884b17c959ce4237ac9eb1ae363f`; run `47385291786` queued. Prior run `47384246940` failed only `tg_bot::tests::bot_event_observer_snapshot_copies_only_notification_inputs` (777 passed / 1 failed): `snapshot.data.settings.admin_pass_hash` was not empty because the snapshot builder used `GlobalSettings::default()` as a struct-update base. The current head uses `RouterStoreData::empty_base()` and then assigns only `wan_failover_enabled`; exact-head CI must confirm this correction.
- #99 current head `93c7b3ae49cbe102179155ce02978fb3333435e2`; run `47385107209` active. Commit `93c7b3a` narrows balancer projection to `id`, `enabled`, `name`, `balancer_type`, `mode`, and moves the lengths of `balancer_pool`, `outbound_group_levels`, and `priority_levels` into a compact member-count map. `collect_failover_and_balancer_groups` consumes that map, and a new test compares full-store versus snapshot failover output. This removes the remaining nested balancer-vector clone without changing the reported count.
- Resolved in PR #99 head `54359f4`: custom-source JSON is deserialized once into `TelemetryCustomSourceTag { tag: Option<String> }`; only the trimmed non-empty tag is retained.
- #96 and #99 both derive/sanitize snapshot data while the store read guard is held. Review the cost of custom JSON parsing and derived-map construction against the cost of a full store clone; move only CPU-heavy derivation outside the guard if the required minimal inputs can be copied safely.

## 16. CLI dispatcher snapshot gating — PR #90

- The UBUS CLI dispatcher now calls the DNS/Fuzzer branch before allocating a full store or live snapshot. Those handlers take only `state` and `core`.
- Component commands are dispatched with a store snapshot but without cloning `LiveTelemetry`. The match-arm audit found no overlap with early commands; the existing component-before-route precedence remains for shared `start`/`stop` aliases.
- Early commands receive `CliEarlyLiveSnapshot` containing only `core_running` and `core_version`. Only route/state commands still clone full `LiveTelemetry`, because their consumers read events, jobs, node latency maps, core status and revision state.
- Current #90 head `59ae7d8f7050933f58ea5a3595207a67c164a7cb`; exact-head run `47386300865` in progress. Previous head `96d2a1b` passed 4/4 including ARM64 package; that result does not qualify the new dispatch changes.
- This is a structural reduction in unnecessary snapshots. No speedup is claimed until command-specific A/B latency and allocation measurements are captured.


## 2026-12-04 17:26 UTC — current CI, module-boundary and snapshot review

### PR #93 — explicit imports are now compile-complete; rustfmt is the remaining gate

- CI run `47383478547` failed Clippy/compile with 52 unresolved-name/import errors across `cli_components.rs`, `cli_dns_fuzzer.rs`, `cli_early.rs` and `cli_routes.rs`. The issue was not a reason to restore `use super::*`: each extracted module now imports its actual parent helpers and crate modules explicitly.
- The corrected code then compiled in run `47385576041`; ShellCheck and Frontend passed, while Rust failed only `cargo fmt --all --check` on import wrapping in `cli_dns_fuzzer.rs`, `cli_early.rs` and `cli_routes.rs`.
- Those three import blocks are now aligned with rustfmt. Current head `bab036282b44f91c2fc7b544f100be1d42812557` has pending exact-head run `47386212327`. Keep Draft until that run passes and the branch is reconciled with current #84 head `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80` (current comparison 23 ahead / 3 behind).

### PR #100 — bootstrap snapshot tradeoff

- Current PR #100 head `1b36606102c7de6355437aea7aa386210bdbc8da` changes only `src/api.rs`. It removes the full `RouterStoreData` and `LiveTelemetry` deep clones from `GET /api/bootstrap` by serializing the redacted store and live JSON under separate read guards, then dropping the guards before `tokio::join!`.
- This lowers duplicate Rust-object memory and preserves response keys/redaction, but the complete store/live serialization now happens while read guards are held. The old path cloned under the lock and serialized outside it. This is a memory-vs-lock-duration tradeoff, not a proven latency improvement. Review comment #7418905333 asks for matched same-device measurements of lock hold time/writer wait and peak RSS, or explicit documentation of the tradeoff.
- Exact-head run `47383839721` is still in the ARMv6/ARMv7 package stage. PR #100 is stacked on an older #90 head; rebase after #90 stabilizes and rerun combined CI.

### Latest branch graph

- #48 current head `c0cdf9043e2e9a23fead40bf3171898608cdf684`; #87/#89/#92 still point to old #48 head `2f6194e`. Their current comparisons are 30/2, 15/2 and 8/2 ahead/behind, with no exact-head runs observed. #95 is ahead 14 / behind 0 of current #87 head, but inherits the #87-to-#48 drift.
- #90 current head `59ae7d8f7050933f58ea5a3595207a67c164a7cb`; run `47386300865` active. #91 current head `d38745b49600e9b88c718caaaae4d6425ba86c6a`; run `47380505668` passed 4/4. Both are based on old #82 head; comparisons to current #82 are 32/2 and 5/2.
- #96 current head `2f1272095d7ef6dfb378943afc27d6708e86631a`; run `47386567342` pending, and PR currently reports unmergeable. It is diverged 16/2 from current #82.
- #97/#98 remain based on old #90 ancestry and compare 10/4 and 7/3 to current #90. #99 is cleanly stacked on current #91 (4 ahead / 0 behind); exact-head package CI is still running.
- Cleanup chain #80 → #82 → #84 remains aligned; #82 earlier exact-head 4/4 and #84 exact-head 4/4 are retained as evidence. #94 remains closed as a duplicate.

### Safety and cleanup

- No additional safe file deletion candidate was established. Preserve all translation sources, generated assets, referenced screenshots, package inputs and platform modules.
- No performance number is claimed without matched same-device before/after measurement. No branch was merged, no release/package promoted, and no router/service mutation was performed.


## 2026-12-04 17:28 UTC — continued architecture and performance review

### #90 — inert settings base and deferred CLI snapshots

- `GlobalSettings::empty_base()` is now a deterministic settings skeleton: no bootstrap password hashing, auth/API secret generation, or runtime LAN-interface discovery. `GlobalSettings::default()` still generates the real bootstrap credentials and calls `detect_default_lan_iface()`; `RouterStoreData::default()` and `factory_defaults()` use that real default path. Tests cover both behaviors.
- `RouterStoreData::empty_base()` uses the inert settings constructor. This removes hidden side effects from read-only projections and avoids repeated cryptographic setup when producing snapshots.
- `execute_pure_rust_tachyon_cli` now dispatches DNS-fuzzer commands before allocating full state snapshots; component handlers allocate only store data; early handlers receive a two-field `CliEarlyLiveSnapshot` (`core_running`, `core_version`) instead of full `LiveTelemetry`; route handlers still receive the full live snapshot because their consumers require it.
- Method-set review: DNS-fuzzer handlers do not overlap component methods; component dispatch remains ahead of route handlers for shared start/stop aliases.
- Current code head `c6be4fad770476d2c34b30fd1859e00fd25610eb`; run `47386964445` pending. Earlier head `96d2a1b` passed all four CI jobs and its ARM64 artifact was independently inspected, but the newer commits are not yet qualified.
- The previous exact-head format failure was a single trailing blank line in the new store tests; current head includes the formatting correction and an additional no-interface-probe assertion.

### #91 — exact ARM64 artifact verification

- Exact source/tested SHA: `d38745b49600e9b88c718caaaae4d6425ba86c6a`; run `47380505668` all four jobs SUCCESS.
- Artifact `15866995645` outer ZIP SHA256 `41924a63fa6d3f697dc637cd94cdfc5302ca84dd13804fa6ca8bfe980d3e0384`; build-info status `QUALIFIED_FOR_OWNER_DEPLOYMENT`, edition Full, source/tested SHA exact.
- APK SHA256 `0d46b42ae350b4a9a8a1f68b57b833f8e6e919287b6eeeb8918d31fe7aa22035`; IPK SHA256 `ba8986a5b57905ec3032d01b70d13b91fec028af06529bfadcc48647aa13bd53`.
- Independently extracted `usr/bin/tachyon` from both packages: 5,162,472 bytes, SHA256 `cc104995a8ac41cf082b3e8bc35c43a9b7db5893f69d2eafd91a3b07400a9a51`; payloads byte-identical and match build-info.
- Compared with #82 baseline binary (5,140,216 bytes, SHA256 `f54e2bd1ed766e18a2cbdeda284ff5631d6c74d5b557f558d9f9da80b22fb666`), this binary is 22,256 bytes larger (~0.43%). This is a package-size observation only; it is not evidence of runtime regression or gain.

### #93 — explicit CLI module dependencies

- The four extracted modules now use explicit parent imports; no `use super::*` remains. Initial Clippy exposed missing imported functions/modules after the wildcard removal; these were added. A subsequent format check exposed import wrapping; corrected in commit `bab036282b44f91c2fc7b544f100be1d42812557`.
- Current run `47386212327` is pending. The extraction is a source-organization improvement, not a measured runtime optimization. Preserve command precedence and output parity.

### #96–#100 — snapshot safety and remaining work

- #96 Telegram observer projection clears unused credential material after starting from the inert base; the latest head also inherits the no-interface-discovery empty settings base. The prior test failure was caused by generated default credentials appearing in a snapshot; current run `47387082190` must verify the fix.
- #97 retains only FakeIP matcher conditions referenced by relevant sections and keeps selective-TProxy inputs. Latest head `1653da44`; run `47384471544` active.
- #98 leak-check uses a typed five-field settings snapshot and moves the report object rather than cloning its map. It has been rebased onto an older #90 head; do not combine until it is reconciled with current #90.
- #99 removes nested balancer-vector clones and adds failover-output parity tests. Remaining candidate is the custom-JSON parse/serialize/parse round trip; first measure read-lock duration and allocation cost.
- #100 adds a separate API bootstrap snapshot. It is based on old #90 and must be reconciled after #90 stabilizes.

### Cleanup decision

- No new file was proven orphaned by this pass. Keep the cleanup set limited to the already verified obsolete compiled `.lmo`, orphan README divider SVG and stale SFTP `.env.example`; preserve all locale mirrors, generated edition bundles, fixtures, platform adapters and referenced assets.
- All new performance work is structural. No numeric speedup, memory reduction or latency gain is claimed without a matched same-device benchmark.


## 2026-12-04 17:28 UTC — #97 snapshot defaults corrected

- #97 current head `2771f88a14df3169753f41c259b1f38e49892256` includes commit `141c9ef70762006ac6ce5113e2a43da96aec82c1` (ahead one commit).
- Replaced the remaining `GlobalSettings { ..Default::default() }` bases in `build_doctor_store_snapshot`, `build_leak_check_store_snapshot` and `build_fakeip_probe_store_snapshot` with `GlobalSettings::empty_base()`. The former generated password hashes, session secrets, API tokens and default LAN interface data that were unused by these projections.
- Extended all three snapshot tests to assert generated credentials/tokens and default network interfaces are absent. Existing copied fields and selective-TProxy/IPv6/diagnostic parity assertions remain.
- Exact-head run `47387697758`: ShellCheck/Packager SUCCESS; Frontend/Locale in progress; Rust and package qualification not yet observed. PR remains Draft and still needs reconciliation with current #90.

### PR #100 — bootstrap credential redaction follow-up

- The previous exact head `1b36606102c7de6355437aea7aa386210bdbc8da` passed all four CI gates, including the qualified ARM64 package artifact. Review found that `redact_store_for_bootstrap` masked `clash_api_secret`, `agent_api_token`, `ai_doctor_api_key` and `server_subscription_token`, but omitted `yacd_secret_key` and `github_token` from the serialized `GlobalSettings` object.
- Commit `ed32099e94f5ccc510f579c9741e24cace7b95c4` adds both fields to the redaction list and to `test_bootstrap_redacts_internal_auth_and_bot_secrets`. New exact-head run `47387932191` is active; no qualification claim until all gates finish.
- The read-lock tradeoff remains: the bootstrap endpoint builds the full redacted store `Value` and live telemetry `Value` under separate read guards. Benchmark read-lock hold time, writer wait and peak RSS before claiming a latency win.


## Additional review findings — 2026-12-04

- #90's inert settings base now avoids the platform LAN-interface probe as well as password hashing and API-secret generation. Real `GlobalSettings::default()` still performs the probe and generates bootstrap material; projection construction does neither.
- #93's explicit import cleanup must preserve feature gates. Helpers compiled only under `fuzzer`, `server-inbounds` and `tg-bot` must be imported under matching `#[cfg]` attributes. Keep non-optional helpers such as `requires_full_json` in a separate import to prevent one unresolved optional symbol from invalidating the entire import list.
- #96, #97 and #98 recent exact-head failures were formatting-only; their current branch heads include formatting corrections and have fresh runs. Do not treat cancelled or prior failed runs as evidence.
- #97 and #98 both inherit route snapshot code from #90 and must be reconciled to the final #90 head before a combined integration build. #99 separately modifies UBUS telemetry code on the #91 line; resolve function-level overlap before integrating #98/#99.


### Integration gate — converge the inert settings constructor

- The snapshot branches currently diverge in `src/store.rs`: #90/#91 expose `GlobalSettings::empty_base()`, while #96 uses a private `GlobalSettings::projection_base()` plus `build_default(generate_runtime_secrets, detect_platform_paths)`. #99 still has an older Smart Detect projection tail using `..Default::default()` until it is rebased. These edits will conflict if the branches are integrated independently.
- Preferred contract: `RouterStoreData::empty_base()` is the single public entry point for snapshot projections; it delegates to one private inert settings constructor. The projection must not generate credentials, hash the bootstrap password, probe the LAN, populate platform paths, or set a default admin identity. `GlobalSettings::default()` and `RouterStoreData::default()` must preserve real runtime defaults, generated credentials, platform paths and default LAN interface.
- Align #91 Smart Detect and #99 telemetry snapshots to build from `RouterStoreData::empty_base()` and assign only required settings fields. In #96, make the projection base's `admin_user` empty rather than `admin`; the observer currently clears it separately. Add parity tests proving runtime Default still creates the expected admin identity/credentials/interface while the projection base remains inert.
- Do not stack/rebase these store.rs changes until the constructor contract is unified; otherwise snapshots may compile against different constructor names or silently retain default-generated credentials.

## 2026-12-04 17:36 UTC — latest CI and snapshot checkpoint

### Exact-head refresh

- #90 current head `cd7a817a45c5f2cfa37863be69f195b7219b8474`; run `47388689280` active. Previous run `47387684122` failed only rustfmt (missing final newline in `diagnostics.rs`, extra blank line in `store.rs`); those were corrected, but run `47388446721` was cancelled after another branch update. The latest exact head still needs full CI.
- #93 current head `b9732b3fd8d0d67956bda3bf17da706144538fb9`; run `47388530340` active. The earlier Clippy failure was limited to unconditionally imported feature-gated helpers; imports are now gated with `fuzzer`, `server-inbounds` and `tg-bot`. `requires_full_json` is explicit in both modules.
- #96 current head `6e9970fd03fe81610dc5ddeaf6261b7efae6f343`; run `47388718369` pending. Previous run `47388072954` failed only rustfmt on an extra blank line before `impl Default for GlobalSettings`; fixed in commit `94ff86a29607841047f9e948baf2807e1c6857de`.
- #97 current head `9a009847cee28ca0df7964350963b47cfbacc28e`; run `47388393386`: ShellCheck and Frontend PASS, Rust qualification in progress. Includes `141c9ef` using `GlobalSettings::empty_base()` for all three diagnostic snapshots and tests that assert credentials/tokens/default interfaces are absent.
- #100 exact-head run `47383839721` completed 4/4 SUCCESS including ARMv6/ARMv7 package qualification. It remains based on an older #90 head; rebase and combined CI still required.

### Remaining architecture follow-up

- #96 and #99 both extract custom-source tags by parsing JSON into `Value`, serializing a tag-only JSON string, then parsing that string again in the display-map builder. This is a small, measurable follow-up after both branches are integrated; do not add another parallel branch while their `ubus_bridge.rs` changes are active.
- #100 is a memory/peak-allocation reduction, not a proven latency improvement: complete bootstrap serialization now occurs under read guards. Review comment #7418905333 requests measurement of lock-hold time/writer wait and peak RSS or explicit documentation of the tradeoff.
- No additional safe file deletion has been proven. Preserve translations, generated assets, screenshots, package inputs and referenced modules.


### #90 — final projection-base simplification

- The previous separate empty-settings construction was consolidated into `GlobalSettings::build_default(generate_runtime_secrets, detect_platform_paths)`.
- `projection_base()` passes `false, false`: no bootstrap password hashing, auth/API secret generation, path discovery or default LAN-interface probe.
- `Default::default()` passes `true, true`: normal real-store credentials and platform defaults are preserved.
- `RouterStoreData::empty_base()` uses the projection base; `RouterStoreData::default()` and `factory_defaults()` use real defaults. This removes duplicate default-building logic and makes side effects explicit.
- Current head `21d3441c234a32f4d1d501a4d541d692c6959dee`; run `47388789767` in progress. Do not treat previous exact-head artifacts as qualification for this head.


## 2026-12-04 17:38 UTC — telemetry and bootstrap security refresh

### #100 — bootstrap credential redaction audit

- Audited `GlobalSettings` fields matching secret/token/password/key/auth/credential patterns against `redact_store_for_bootstrap`. The settings redactor removes `admin_pass_hash`, `admin_pass_salt`, `session_secret`, and masks `clash_api_secret`, `agent_api_token`, `ai_doctor_api_key`, `server_subscription_token`, `yacd_secret_key` and `github_token`. Telegram `bot_token`, `webhook_secret` and managed-router `api_token` are also masked.
- The current #100 diff adds the two previously omitted settings keys (`yacd_secret_key`, `github_token`) and regression fixtures/assertions for both. This is a security/correctness fix in addition to the `/api/bootstrap` allocation reduction. Current head `ed32099e94f5ccc510f579c9741e24cace7b95c4`; run `47387932191` active. The predecessor `1b366061` passed 4/4; current exact-head qualification is still pending.

### Current exact-head queue

- #90 `cd7a817a45c5f2cfa37863be69f195b7219b8474` / run `47388689280` active.
- #93 `b9732b3fd8d0d67956bda3bf17da706144538fb9` / run `47388530340` active after feature-gated imports.
- #96 `6e9970fd03fe81610dc5ddeaf6261b7efae6f343` / run `47388718369` pending after rustfmt correction.
- #97 `9a009847cee28ca0df7964350963b47cfbacc28e` / run `47388393386` active after replacing three `Default` settings bases with `GlobalSettings::empty_base()`.
- #98 `bf3b141ff5e61347b56f7d5ace64a26248e699cb` / run `47389010190` pending; current PR is unmergeable against its stale #90 ancestry.
- #99 `f2bba959113f5d1b579358c455771da53ea88514` / run `47388919514` active; stacked on #91.

- #100's store/live serialization under read guards remains a memory-vs-lock-duration tradeoff; do not claim latency improvement without measuring lock hold time, writer wait and peak RSS.
- Preserve the current cleanup boundary: no further safe deletions are established.


- #90 moved from `21d3441c` to `9f30bdc4` with a rustfmt-only normalization of the empty-settings changes. Current exact-head run `47389074838` is active; the prior run was cancelled after the push. Qualification remains pending.

## 20. Consolidated branch graph and projection-base review — 2026-12-04 17:36 UTC

### Common inert settings constructor

- Current #82 HEAD: `a9abe5e510200944340c00d003abc335465c8149`; current run `47388504695` is in progress. The branch contains private `GlobalSettings::projection_base()`, `RouterStoreData::base_with_settings()` and `RouterStoreData::empty_base()`.
- `projection_base()` calls the default builder with secret generation and platform discovery disabled. It avoids password/salt/session-token generation, platform path lookup and LAN-interface probing. `base_with_settings()` prevents constructing a default settings object and then replacing it.
- Tests cover empty credential fields, empty platform paths/interfaces and preservation of normal `Default` behavior.
- PR #101 is a duplicate implementation. Its branch HEAD `1b45a487602b1d4c4aed7a4039f886cc3220f7b8` is 4 ahead / 4 behind current #82 and its latest run `47388602358` was cancelled. It adds a public `GlobalSettings::empty_base()`; the #82 private projection constructor is narrower and avoids the extra path lookup. Keep #101 superseded; do not merge it.
- #82's earlier run `47386934369` failed only rustfmt. The current branch has the formatting correction; current run `47388504695` is the qualifying attempt.

### Current exact-head CI and DAG

- #80 run `47375805717`: 4/4 SUCCESS including ARM64.
- #82 HEAD `a9abe5e`, 7/0 against #80; run `47388504695` in progress.
- #84 HEAD `e7dfbaa`, 7/4 against current #82; old run `47380146614` passed 4/4 but does not qualify the combined branch.
- #93 HEAD `b9732b3`, 30/3 against current #84; run `47388530340` in progress. Four extracted modules have explicit imports. Previous Clippy missing-import and rustfmt failures were addressed.
- #48 HEAD `c0cdf904` has no exact-head run. #87/#89/#92 are aligned 32/0, 17/0 and 10/0 to #48, but no exact-head runs were found. #95 is 15/4 against current #87.
- #90 HEAD `cd7a817`, 42/2 against #82; run `47388689280` in progress. The previous exact run had rustfmt-only diffs in `diagnostics.rs` and `store.rs`; formatting was corrected before the current head.
- #91 HEAD `bbea55e`, 13/1 against #82; run `47388685414` cancelled. Previous head `d38745b` passed 4/4, not current-head evidence.
- #96 HEAD `94ff86a`, 28/6 against #82; run `47388640329` cancelled. Current code clears default-generated credentials and copies only observer inputs; after rebase onto #82, remove redundant clears only if tests still pass.
- #97 HEAD `9a00984`, 16/18 against #90; run `47388393386` failed only rustfmt. Do not repair inherited formatting in this stale child; rebase onto current #90 first.
- #98 HEAD `a790daa`, 13/17 against #90; run `47388491973` in progress.
- #99 HEAD `d5a5c22`, 9/13 against #91; run `47388509144` cancelled.
- #100 HEAD `ed32099`, 2/18 against #90; run `47387932191` in progress.
- #101 remains a duplicate of the #82 projection constructor and is 4/4 diverged.

### Review notes

- #100's `redact_store_for_bootstrap` serializes the full store to a JSON Value while holding the store read guard, then reads live telemetry under a separate guard. This avoids a full Rust clone but can extend lock duration and allows a mixed-time store/live response. Preserve the current API only if that consistency model is acceptable; measure lock hold and allocations.
- #99 reduces nested balancer clones to a compact member-count map, but the custom-JSON Value/serialize/parse path remains. Keep output-parity tests and measure before changing it.
- #93's explicit imports are complete across all four modules; the remaining work is exact-head CI and parent rebase, not another module rewrite.
- No further safe orphan files were found. No merge, release, deployment or router/Core change was performed.


## 2026-12-04 17:40 UTC — latest branch heads and CI

- Latest current PR heads and CI: #90 `9f30bdc` / `47389074838` active; #93 `09a5514` / `47389188695` queued after feature-gated imports; #96 `cf32847` / `47389105634` active after rustfmt fix; #97 `c3edc56` / `47388997095` active after inert-settings fix; #98 `bf3b141` / `47389010190` active; #99 `73d96ff` has no exact-head run after a formatting-only trailing-newline commit (code predecessor run `47388919514` was cancelled); #100 `ed32099` / `47387932191` active in ARMv6/ARMv7 packaging.
- #99's latest commit `73d96ff` removes a single trailing blank line from `src/ubus_bridge.rs`; it does not change runtime logic. Still require a fresh exact-head CI rather than carrying forward the cancelled run on `f2bba959`.
- #100 redaction coverage now includes `yacd_secret_key` and `github_token`, alongside existing admin/session, Clash, agent, AI Doctor, subscription and Telegram credentials. The new head is not yet fully qualified.
- The #90/#96/#97 formatting and feature-gating fixes are present on newer branch heads; only the current HEAD's CI can qualify them.
- Preserve no-delete policy beyond already proven orphan artifacts; no new cleanup candidate was validated.

## 17. Latest verified architecture pass — 2026-12-04

> This section supersedes older “current head” statements in earlier chronological notes. Earlier entries are retained as history; use `PROJECT_STATUS.md` for the live matrix.

### Canonical inert projection constructor — #82 / #101

- Current #82 head: `95a6b5fbc6e196219c42ac154ae4da4c84c9b9ae`. The branch now owns the narrower implementation: private `GlobalSettings::projection_base()`, `RouterStoreData::base_with_settings()` and public `RouterStoreData::empty_base()`.
- Projection base does not generate bootstrap credentials, password hashes, session/API tokens, resolve platform paths or probe the LAN interface. `base_with_settings()` avoids constructing a default settings object and then replacing it.
- Real `Default` and `factory_defaults()` still use `GlobalSettings::default()` and retain runtime credentials, platform paths and default interface detection.
- PR #101 duplicates the behavior with a separate public `GlobalSettings::empty_base()` API. It was converted to Draft and marked superseded in comment `7419312889`; do not merge. Prefer the narrower #82 API.
- #90/#91/#96 currently carry older branch-local constructor implementations. Rebase them onto #82 and remove duplicate public/helper APIs instead of maintaining parallel versions.

### #93 — explicit UBUS CLI imports

- Four extracted child modules now use explicit imports rather than `use super::*`.
- Optional helpers are gated by the same features as their definitions (`fuzzer`, `server-inbounds`, `tg-bot`); shared non-optional imports remain separate.
- Earlier Clippy failure came from importing optional helpers unconditionally. Current head is `a7a9b47b6de8a3b859ba83ed3f2f4c5dc83921e9`; ShellCheck passed and Frontend is in progress. Rust/Full/Light and package qualification are not yet confirmed.
- This is a cohesion/navigation improvement, not a claimed runtime speedup. Preserve command-output parity.

### #96 — Telegram observer / AI Doctor

- Earlier exact-head unit test failed because the observer projection used `GlobalSettings::default()`, which generated an admin password hash, salt, session secret and API tokens even though the snapshot must omit credentials.
- The branch now starts from `RouterStoreData::empty_base()` and copies only notification inputs; the shared store constructor has been synchronized with the #90/#101 implementation and will be superseded by #82 after rebase.
- Current head: `c5d85c860e8dfc572ebbd1097f43bbe4619f6a74`; ShellCheck passed, Frontend is in progress, Rust pending. Do not weaken the credential-omission assertions.

### #97 — Local Doctor / Leak Check / FakeIP projections

- `build_doctor_store_snapshot` derives the referenced condition set from relevant sections and copies only condition ID/enabled state plus non-empty sentinels for matcher collections. Unreferenced conditions and full rule lists are omitted.
- A duplicate local `conditions` projection was removed; the current branch keeps one projection before section construction.
- Current head: `07b74ef513754ee4824a725fce030d920f60a825`; ShellCheck passed, Frontend is in progress, Rust pending. Rebase onto the final #90/#82 line before combined qualification.

### #98 — UBUS leak-check snapshot

- Uses a typed settings projection, borrows the first DNS address rather than cloning the full address list, moves the report object instead of cloning its map, and resolves the selected group once after async probes.
- The route snapshot fixture also uses the side-effect-free store base. Current head: `8a6f5d5a2adbd03213848248f37d89068a358bea`; ShellCheck passed, Frontend is in progress, Rust queued. Rebase onto current #90 before combined tests.

### #99 — Pure-Rust telemetry snapshot

- The snapshot uses `RouterStoreData::empty_base()` and omits unrelated state.
- Full balancer clones were removed. The projection retains `id`, `enabled`, `name`, `balancer_type` and `mode`, while a compact map carries the maximum member count across `balancer_pool`, `outbound_group_levels` and `priority_levels`.
- Failover-group output and member counts have parity tests. The earlier review comment about full balancer-vector clones is addressed (follow-up comment `7419252573`).
- Resolved in PR #99 head `54359f4` with a tag-only Serde projection; no raw-string scanner or new dependency was introduced.
- Current head: `7eabb0d1c4f6ca9a645872c25d1380ffa28a1cf2`; ShellCheck passed, Frontend is in progress, Rust pending. Rebase onto current #91 before integration.

### #100 — API bootstrap snapshot / redaction

- Adds redaction coverage for `yacd_secret_key` and `github_token` in addition to existing auth/API credentials.
- It serializes the redacted store/live JSON under separate read guards rather than cloning the full Rust structs, then drops the guards before `tokio::join!`. This trades clone allocations for read-lock duration and allows store/live values to be sampled at different times.
- Current head: `ed32099e94f5ccc510f579c9741e24cace7b95c4`; Frontend/ShellCheck passed, Rust in progress. Rebase onto final #90 and verify redaction/output parity, lock hold time and consistency contract.

### #90/#91/#82 exact-head qualification

- Previous #90 head `96d2a1b` passed 4/4 including ARM64; previous #91 head `d38745b` also passed 4/4 including ARM64. These are historical results and do not qualify the newer current heads.
- Current #82 has Frontend/ShellCheck in progress; current #90/#91 have ShellCheck PASS and Frontend in progress; Rust/package gates are not yet confirmed for their current heads.
- No branch is promoted on the basis of a parent/sibling's green run. Reconcile branch bases, then rerun the combined exact head.

### Cleanup and measurement

- The current cleanup scope remains #80/#82. No new orphan file was proven. Preserve translation catalogs, generated assets, tests, fixtures and package/platform hooks.
- Do not claim speedup from source inspection alone. Benchmark same-device p50/p95, CPU, peak RSS, lock hold/writer wait and allocation counts before/after with identical workload and Core/config/edition.


## 2026-12-04 17:45 UTC — consolidated projection base and branch DAG

### #82 owns the common inert projection constructor

- PR #82 current head `11d53638ee9bb85cf8369fcb3d617b81768d210f` contains `GlobalSettings::projection_base()`, `RouterStoreData::base_with_settings()` and `RouterStoreData::empty_base()`. The projection base calls `build_default(false, false)`, so it avoids password hashing, session/API secret generation, platform-path lookup and LAN-interface probing. `Default` and `factory_defaults()` still use the full runtime-default path.
- PR #101 was confirmed redundant: its only changed file `src/store.rs` has exactly the same blob as current #82 (`2a719cecb4a40022e36a250d44649e678e0aa147`). Added a superseded comment and closed #101 without merging.
- PR #97 current head `2e0bf6766272fc1c3867da5644851eb06070b87c` has four calls to `GlobalSettings::projection_base()` in `diagnostics.rs`; there are no `GlobalSettings` snapshot settings initialized with `..Default::default()` in that file. Exact-head run `47390104463` queued.

### Branch graph after concurrent updates

- Current comparisons: #82→#90 49/5; #82→#91 19/4; #82→#96 33/9; #90→#97 20/25; #90→#98 17/24; #90→#100 2/25; #91→#99 14/19; #84→#93 38/3 (ahead/behind).
- Current heads/runs: #82 `11d5363` / `47389660243`; #90 `8ef92bf` / `47390061834`; #91 `9cdef0e` / `47390076285`; #93 `6dfc66f` / `47389937763`; #96 `2b1b5e4` / `47390090561`; #97 `2e0bf67` / `47390104463`; #98 `b0f70d6` / `47390121578`; #99 `cc4194e` / `47390134536`; #100 `ed32099` / `47387932191`.
- These branches are significantly diverged. Do not start new PRs or cherry-pick blindly. Reconcile one parent stack at a time, then rerun the combined exact HEAD.
- No additional safe deletion candidate was identified. Preserve generated assets, translations, documentation images, packaging inputs and referenced modules.

## 2026-12-04 — consolidated architecture and CI audit

### Store projection boundary

- #82's Clippy run identified production-only projection constructors as dead code in the cleanup parent. The cleanup branch now keeps `RouterStoreData::empty_base` test-only; runtime projection constructors belong in the first consuming PR (#90), not in an unrelated file-cleanup parent.
- Preserve the distinction between `Default` and `empty_base`: `Default` still generates the administrator identity, password hash/salt, runtime secrets and platform paths. `empty_base` is an inert projection/test base and must not run platform probes or create credentials.
- #90 defers store/telemetry snapshots until a selected CLI branch needs them. Status-only commands use narrow projections; route-explain still needs a broader configuration snapshot and must retain DNS/IPv6/firewall/TUN/outbound metadata.

### Telegram and AI Doctor projection safety

- #96 starts its observer projection from an inert store base and copies only notification/report fields. It excludes admin hashes/salts, session secrets, API tokens, Telegram bot tokens, admin IDs and webhook secrets.
- The Telegram snapshot test now seeds sentinel values in the source store and asserts the resulting projection has empty secret fields. This is stronger than comparing default values.
- The #96 branch also preserves normal default administrator identity while keeping projection construction credential-free. Current exact-head CI is tracked in PROJECT_STATUS.

### UBUS CLI module boundaries

- #93 moves CLI handlers into `cli_early.rs`, `cli_dns_fuzzer.rs`, `cli_components.rs` and `cli_routes.rs`. All four now use explicit parent imports; no `use super::*` remains in those extracted modules.
- The first explicit-import pass exposed missing helpers and an unused `requires_full_json` import. The missing imports were added to the modules that actually use them; the unused import was removed from `cli_dns_fuzzer.rs`. Current run `47389296884` is the qualification gate for this corrected head.
- #90 and #93 both modify `src/ubus_bridge.rs`; integrate them in one combined branch and verify command dispatch precedence and output parity.

### Telemetry and child snapshot work

- #91 narrows AdGuard/Smart Detect inputs and uses an inert base for read-only worker projections.
- #97 narrows Doctor/Leak/FakeIP snapshots and removes a duplicate condition projection.
- #98 narrows UBUS leak-check inputs.
- #99 replaces a full nested balancer clone with a small projection and member-count map. The remaining custom JSON parse/sanitize/parse path is a separate optimization candidate; do not change it without output-parity tests.
- #100 removes YACD/GitHub credentials from the API bootstrap snapshot without changing the external API contract.

### Branch-DAG and CI discipline

- #48 current head `c0cdf904` is followed by #87/#89/#92 heads whose latest commits change only PO/POT timestamps and carry `[skip ci]`. These are generated metadata changes, not source changes; do not create repeated rebases for timestamp-only commits.
- Current compare results: #48→#87 32/0, #48→#89 17/0, #48→#92 10/0; #87→#95 15/4; #82→#84 7/6; #82→#90 47/4; #82→#91 17/3; #82→#96 32/8; #84→#93 37/3; #90→#97 19/23; #90→#98 16/22; #90→#100 2/23; #91→#99 13/17.
- #82 current run `47389569899` is queued after removing unused production projection constructors from the cleanup parent. #90/#91/#93/#96/#97/#98/#99/#100 current exact-head runs are recorded in PROJECT_STATUS.
- Keep PRs Draft and do not infer combined qualification from a green sibling. Rebase in dependency order and run CI on the exact combined HEAD.


## 21. Projection-base hardening and exact-head refresh — 2026-12-04 17:45 UTC

### Root cause and corrected constructor boundary

Earlier snapshot work used `RouterStoreData::empty_base()`, but that helper delegated to `GlobalSettings::default()`. The default path generated a bootstrap password hash/salt, session secret, Clash API secret, agent token and subscription token; it also resolved platform paths and detected the default LAN interface. These operations are unnecessary in read-only snapshots and can run on recurring observer/worker paths.

The shared implementation now uses:

- `GlobalSettings::projection_base() -> build_default(false, false)`: deterministic default-shaped settings with no runtime credentials and no platform path/interface discovery.
- `GlobalSettings::default() -> build_default(true, true)`: retains the real bootstrap credentials, generated API/session secrets, platform paths and default source interface.
- `RouterStoreData::empty_base() -> base_with_settings(GlobalSettings::projection_base())`.
- `RouterStoreData::default()` and `factory_defaults()` use `base_with_settings(GlobalSettings::default())`; they do not accidentally inherit the projection-only empty settings.
- `base_with_settings` avoids constructing one full settings object and then immediately replacing it.

The common `src/store.rs` blob is `3b248ac0a56a926c72c060febc6c73f507b774cf` across #90/#91/#96/#97/#98/#99. Tests cover both sides of the boundary: projection settings have empty credentials and platform paths; `Default` retains admin identity, generated credentials, paths and source interfaces.

### Call-site migration

- #90: route-explain settings projection uses `GlobalSettings::projection_base()`; regression test asserts all generated credential fields and source interfaces are absent.
- #91: 30-second Smart Detect worker uses `projection_base()` rather than `Default::default()`; test checks omitted secrets and interface defaults while preserving routing/exclusion output.
- #96: Telegram observer uses `RouterStoreData::empty_base()`; redundant per-field credential clearing was removed. Its snapshot test checks credentials, bot token, admin IDs and webhook secret remain absent.
- #97: Doctor, Leak Check and FakeIP projections use the same settings base; selective-TProxy inputs and referenced-condition semantics remain covered.
- #98: UBUS Leak Check route projection uses the same base and preserves route output.
- #99: Pure-Rust telemetry projection uses `RouterStoreData::empty_base()`; test asserts credentials, subscription URLs, passwords and unrelated store state are omitted.

This is a defensible reduction in avoidable CPU/randomness/path-probe work. It is not yet a measured latency improvement. Benchmark the snapshot builders on the same target device and workload before making quantitative claims.

### UBUS CLI module boundary

- #93 keeps explicit imports across `cli_components`, `cli_dns_fuzzer`, `cli_early` and `cli_routes`; no wildcard import was added.
- Fuzzer helpers and the UCI mutex are imported only under `feature = "fuzzer"`; inbound and Telegram helpers are gated under `server-inbounds` and `tg-bot`.
- Parent-only helpers used by child modules have `pub(super)` visibility, keeping their API narrower than `pub(crate)`.
- The preceding Clippy failure was one unused `requires_full_json` import in `cli_routes.rs`; it was removed. The current head's CI is running.

### Current exact-head queue

- #90 `8ef92bf` / run `47390061834`: ShellCheck PASS, Frontend/Locale running, Rust pending.
- #91 `983cc10` / run `47390174369`: ShellCheck PASS, Frontend/Locale running, Rust pending; preceding rustfmt-only failure corrected.
- #93 `6dfc66f` / run `47389937763`: ShellCheck PASS, Frontend/Locale running, Rust pending; preceding unused-import failure corrected.
- #96 `2b1b5e4` / run `47390090561`: ShellCheck PASS, Frontend/Locale running, Rust pending; preceding EOF-formatting failure corrected.
- #97 `2e0bf67` / run `47390104463`: ShellCheck PASS, Frontend/Locale running, Rust pending.
- #98 `b0f70d6` / run `47390121578`: ShellCheck PASS, Frontend/Locale running, Rust pending.
- #99 `cc4194e` / run `47390134536`: ShellCheck PASS, Frontend/Locale running, Rust pending.
- #100 `ed32099` / run `47387932191`: Frontend, ShellCheck and Rust PASS; ARM64 package build still in progress.

### Branch graph and safety

- Inventory: 54 open PRs / 155 branches. No new branches created.
- Current comparisons (ahead/behind): #90 vs #82 50/6; #91 vs #82 21/5; #96 vs #82 33/10; #97 vs #90 20/26; #98 vs #90 17/25; #99 vs #91 14/21; #93 vs #84 38/3. #87/#89/#92 are 32/17/10 ahead and 0 behind #48; #95 diverges 15/4 from #87.
- GitHub `mergeable=true` is not proof of a clean conceptual stack. Do not merge or promote before parent-first reconciliation and combined-head CI.
- No merge, release, package promotion, installation, router write, service interruption, Tachyon Core change or additional file deletion was performed.


## 22. Single-mode projection constructor and Light-build lint — 2026-12-04 17:50 UTC

### Reduce invalid constructor states

- Simplified `GlobalSettings::build_default(generate_runtime_secrets, detect_platform_paths)` to `build_with_runtime_defaults(runtime_defaults)`.
- The two flags were always passed as identical pairs (`false, false` for projections; `true, true` for real defaults). A single boolean expresses the only two supported modes and prevents accidental mixed configurations.
- `projection_base()` remains `build_with_runtime_defaults(false)`; `Default` uses `build_with_runtime_defaults(true)`.
- The common `src/store.rs` blob is `f05288a4aaaf60c31eeefa027b85e5a2231732b0` across #90/#91/#96/#97/#98/#99.

### Light-edition dead-code finding

- #98's Clippy run `47390121578` failed because Light edition compiles out the only snapshot call sites, leaving `GlobalSettings::projection_base` and `RouterStoreData::empty_base` unused under `-D warnings`.
- Added method-local `#[allow(dead_code)]` with an explicit comment that snapshot call sites are edition-gated. No crate-wide or module-wide lint suppression was introduced.
- Current #98 head `4003163` includes the correction; exact-head run `47391307191` is in progress.
- The same shared store file is used by the other snapshot branches, so they receive the same Light-build correction.

### UBUS CLI formatting follow-up

- #93's run `47389937763` failed only because `src/ubus_bridge/cli_routes.rs` lacked its final newline. The current head `41958fe` adds it; run `47391013765` has ShellCheck/Frontend SUCCESS and Rust setup in progress.
- Explicit feature-gated imports remain: `fuzzer` for fuzzer helpers/UCI lock, `server-inbounds` for inbound inspection, `tg-bot` for Telegram sync. `requires_full_json` was removed from the routes module after Clippy showed it was unused.

### Current exact-head queue

- #90 `f78c306` / `47391252379`: ShellCheck PASS; Frontend in progress; Rust pending.
- #91 `30ae2e4` / `47391267396`: ShellCheck PASS; Frontend in progress; Rust pending.
- #93 `41958fe` / `47391013765`: ShellCheck/Frontend PASS; Rust toolchain setup in progress.
- #96 `15152a5` / `47391280384`: ShellCheck PASS; Frontend in progress; Rust pending.
- #97 `1c68273` / `47391295398`: ShellCheck PASS; Frontend in progress; Rust pending.
- #98 `4003163` / `47391307191`: ShellCheck PASS; Frontend in progress; Rust pending.
- #99 `ba3ff05` / `47391323003`: ShellCheck PASS; Frontend in progress; Rust pending.
- #100 `ed32099` / `47387932191`: all 4 jobs SUCCESS, including ARM64 package build. This is CI qualification only, not installation/deployment.

### Branch graph

- Inventory: 53 open PRs / 155 branches.
- Ahead/behind comparisons: #90 vs #82 53/7; #91 vs #82 24/6; #96 vs #82 37/11; #97 vs #90 22/29; #98 vs #90 19/28; #99 vs #91 17/24; #93 vs #84 39/3. #87/#89/#92 are 32/17/10 ahead and 0 behind #48; #95 diverges 15/4 from #87.
- No merge, release, package promotion, install, router write, service interruption, Tachyon Core change or additional file deletion.


## 23. Rust CI corrections and current package gates — 2026-12-04 17:56 UTC

### PR #93 — feature-gated MCP helper

- Run `47391013765` failed with 15 `E0425` errors for `requires_full_json` in `cli_dns_fuzzer.rs` and `cli_routes.rs`. The helper had been removed from the common import list to satisfy Clippy in reduced-feature builds, but its call sites are present in MCP builds.
- Corrected the feature boundary: parent helper is now `#[cfg(feature = "mcp")] pub(super) fn requires_full_json`; both child modules import it only under `#[cfg(feature = "mcp")]`.
- Fuzzer helpers/UCI mutex remain under `feature = "fuzzer"`; inbound and Telegram helpers remain under `server-inbounds` and `tg-bot`.
- Current head `8dde49e`, run `47392295844`: ShellCheck PASS; Frontend in progress; Rust pending. Do not treat the previous failed run as current-head evidence.

### PR #90/#91 formatting corrections

- #90 run `47391252379` reported two rustfmt changes in `src/ubus_bridge.rs`: wrap the borrowed Core-health payload call and keep the `version_ok` boolean expression on one line. Current head `c56f7df` contains those formatter changes; run `47392150661` is active.
- #91 run `47391267396` reported an extra blank line at EOF in `smart_detect.rs`. The current branch was refreshed; head `b5d3a24`, run `47392185003` has ShellCheck/Frontend PASS and Rust setup/cache in progress.

### PR #97/#98 package progress

- #97 current head `6ad3d3b`, run `47391559915`: Frontend/ShellCheck, formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl and MIPS checks all PASS. ARMv6/ARMv7 release package build is in progress.
- #98 current head `4003163`, run `47391307191`: Frontend/ShellCheck, formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl and MIPS checks all PASS. ARMv6/ARMv7 release package build is in progress.
- The shared projection base avoids runtime secret generation and platform probing in these recurring read-only paths. No speedup percentage is claimed without device measurements.

### PR #100 — bootstrap lock-duration trade-off

- PR #100 exact head `ed32099`, run `47387932191` completed 4/4 SUCCESS including ARM64 package build.
- It removes full `RouterStoreData` and `LiveTelemetry` clones from `GET /api/bootstrap`; the response still requires the full store/live payload.
- Important trade-off: `redact_store_for_bootstrap(&store)` serializes the full store to JSON while holding the store read guard, and `json!(&*live)` serializes live telemetry while holding its read guard. This reduces intermediate copies but may lengthen lock hold time compared with cloning then serializing after guard release.
- Keep #100 unpromoted until same-device benchmarks compare p50/p95 bootstrap latency, store/live read-lock duration, CPU and peak RSS under concurrent writes. Credential redaction now also covers `yacd_secret_key` and `github_token`.

### Exact-head queue and DAG

- #90 `c56f7df` / `47392150661`: ShellCheck PASS; Frontend running; Rust pending.
- #91 `b5d3a24` / `47392185003`: ShellCheck/Frontend PASS; Rust setup/cache in progress.
- #93 `8dde49e` / `47392295844`: ShellCheck PASS; Frontend running; Rust pending.
- #96 `9ff35db` / `47392200837`: ShellCheck/Frontend PASS; Rust setup/cache in progress.
- #97 `6ad3d3b` / `47391559915`: Rust checks through musl/MIPS PASS; ARMv6/ARMv7 packaging in progress.
- #98 `4003163` / `47391307191`: Rust checks through musl/MIPS PASS; ARMv6/ARMv7 packaging in progress.
- #99 `bd62975` / `47392367125`: ShellCheck PASS; Frontend running; Rust pending.
- #100 `ed32099` / `47387932191`: 4/4 SUCCESS including ARM64 package.

- Inventory: 53 open PRs / 155 branches. DAG ahead/behind: #90 vs #82 55/7; #91 25/6; #96 38/11; #97 vs #90 23/31; #98 19/30; #99 vs #91 19/25; #93 vs #84 42/3; #100 vs #90 2/31. #87/#89/#92 are 32/17/10 ahead and 0 behind #48; #95 diverges 15/4 from #87.
- No merge, release, package promotion, install, router write, service interruption, Tachyon Core change or additional deletion.

## 23. Latest exact-head checkpoint — 2026-12-04 17:56 UTC

### Snapshot optimization branches

- #90 current branch head c56f7df1368fb7647c444464a76b48f86438ab16; run 47392150661: ShellCheck/packager succeeded, frontend/locale is running, Rust has not started/reported.
- #91 current branch head b5d3a246337da62b98fde8585e870dc731754810; run 47392185003: ShellCheck/packager succeeded, frontend/locale is running, Rust has not started/reported. The previously qualified artifact belongs to an earlier source SHA and is not transferable.
- #96 current branch head 9ff35dba93e486e789d1c0038784a4765a1f210e; run 47392200837: ShellCheck/packager succeeded, frontend/locale is running, Rust has not started/reported.
- #97 current branch head 6ad3d3b9f5ee27e637b0f28a156147c7841f59de; run 47391559915: ShellCheck/frontend succeeded; Rust unit tests are running. Older run failed only at route_explain_snapshot_copies_only_routing_inputs because the assertion expected outbound_sources empty. Await latest exact-head tests before declaring resolution.
- #98 latest recorded source 4003163b87b5a43e9482090631c680d4c1fee855; run 47391307191: older Clippy finding was needless_borrow at src/ubus_bridge.rs:18726 on a prior head and a separate Light-build dead_code finding for projection helpers. The current branch contains follow-up fixes; confirm the latest run rather than reusing earlier results.

### Parser and module extraction branches

- #87 WDTT/CSQTT parser module split: run 47386666727 all jobs SUCCESS on code-bearing SHA db919d2965d67d54c934400cb3d28c1efa05b254; current branch advanced to 78aad7cced35eed4a287b866cde4dc190d229ad4, which still needs exact-head CI.
- #89 geo allocation reduction: run 47386686685 all jobs SUCCESS on dfb102d676b84223d794fddc1218b05ea220b2cf; current branch advanced to 642e206b746e32834ab3239e346b2038c5b45d7a, requiring requalification.
- #92 incremental HTTP header parsing: run 47386836135 all jobs SUCCESS on 1f0dacb12dfd2034d260a112fd4b2288efb9d84c; current branch advanced to 27c67d53dfac9fe21003acc64e3298cebb12a1b9, requiring requalification.
- #93 CLI module split: current head 8dde49e9e6cb2d3f1cc6fbcedc3ab9af96a7b943; exact-head run 47392295844 is running.
- #94 geo helper extraction: run 47378623008 succeeded on recorded head 57e0c0a52968476b40d9986d0d59144378c87a49.
- #95 proxy URI dispatcher extraction: run 47386479775 succeeded on code-bearing SHA 2f9186000c51417aaa5e28dd2e7eddc88052509b; current branch advanced to 4ced63b0b4260cf7ad05aad452e4a9076df88c9f, requiring requalification.

### Quality and safety rules

- CI status always attaches to an exact source SHA. A successful parent, prior branch head or earlier package cannot qualify a newer commit.
- Avoid churn from timestamp-only generated locale commits; distinguish code-bearing SHA from generated-asset-only commits.
- Keep cleanup evidence-based. Current audit found no additional safe orphan beyond the already removed legacy .lmo, divider SVG and stale SFTP example. Do not delete referenced assets, locale mirrors, package inputs, screenshots or platform modules.
- Do not merge stacked PRs until parent-first DAG reconciliation and combined-head CI. Do not deploy or change router/Core/services. No numeric performance claim without same-device A/B.

## 24. Follow-up exact-head CI refresh — 2026-12-04 18:03 UTC

- #90: c56f7df failed rustfmt because src/ubus_bridge.rs ended inside conntrack_parser_skips_fakeip_marks_and_core_client_sockets. Commit e65ec78 restores the truncated CLI test tail. The current head is 72e1010d44420bcfb491330e36703924fd37d7d8; run 47393350714 has ShellCheck PASS and frontend/locale in progress. Rust is pending.
- #91: current head cafabf175b8149fa95de490e403d4f4988c127a7; run 47392537075 has ShellCheck/frontend PASS and Rust unit tests running. The older qualified ARM64 artifact is not evidence for this newer head.
- #93: prior head 8dde49e failed rustfmt because requires_full_json import was below the main super import in cli_dns_fuzzer.rs. Current file has the cfg-gated import before the grouped import. Current head 73ca15adbdc2d101c3d33f016873d97acb547bad; run 47393371690 has ShellCheck PASS and frontend/locale in progress.
- #96: head 9ff35dba93e486e789d1c0038784a4765a1f210e, run 47392200837; ShellCheck/frontend PASS, ARMv6/ARMv7 package step running.
- #97: head 6ad3d3b9f5ee27e637b0f28a156147c7841f59de, run 47391559915; ShellCheck/frontend PASS, ARMv6/ARMv7 package step running. The earlier failed assertion is not a result for the latest head.
- #98: head 4003163b87b5a43e9482090631c680d4c1fee855, run 47391307191; ShellCheck/frontend PASS, ARMv6/ARMv7 package step running. Earlier Clippy needless_borrow and Light-build dead_code issues are not blocking this latest recorded run.
- #99: head 74a88945669fd5434b55782158455ef6934d781a, run 47393320060; ShellCheck PASS, frontend/locale in progress.
- #87/#89/#92/#95 each have one generated-only follow-up commit after the successful code-bearing SHA. GitHub compare confirms only four PO/POT timestamp metadata files changed; no Rust/runtime source changed. Do not repeat timestamp-only locale commits.
- No new deletions, merges, releases, package promotions, installs or router/Core/service changes. Structural improvements are not measured runtime gains; same-device benchmarks are still required.

## 25. Large-module inventory and next boundary decisions

A recursive Git tree scan of qualification baseline branch identified src/config_gen.rs (1,473,417 B), src/ubus_bridge.rs (912,405 B), src/store.rs (651,825 B), src/diagnostics.rs (488,574 B), and src/core_mgr.rs (486,394 B) as the largest Rust source blobs. These are source blob sizes, not runtime memory or performance measurements.

- config_gen: active private-module extractions cover WDTT/CSQTT parsing, geo helpers and proxy URI dispatch. Keep helpers private and preserve JSON/URI golden tests.
- ubus_bridge: active CLI handler extraction is the current boundary; keep feature-gated imports narrow and verify the full test tail after edits.
- store: projection-only defaults now avoid generated credentials, password hashing and platform discovery. Do not split by line count; first map schema/default/persistence ownership and keep serialization compatibility tests.
- diagnostics: snapshot work for route explain, doctor, leak check and FakeIP is in progress. Wait for behavior parity and exact-head CI before extracting route/probe/report modules.
- core_mgr: next candidate for a lifecycle/telemetry ownership audit, not an immediate broad refactor.

Generated LuCI JS, translations, generated RPC contracts and UI assets are runtime/build inputs, not cleanup targets. Large-file connector reads have a response-size boundary: never round-trip a large source file through a full-content update when the retrieved content is incomplete. Use narrow patch commits and verify file length/blob changes and rustfmt after edits. A prior #90 source truncation was caught by rustfmt and the omitted test tail was restored; the current branch diff is back to a small 52-addition/24-deletion ubus change.
## 2026-12-04 18:02 UTC — source-file completeness and projection follow-up

### Large-file update safety

PR #90 exposed an important repository-editing failure mode. `src/ubus_bridge.rs` exceeded the 20,000-line range used by a previous fetch. Replacing the complete GitHub file with that partial response truncated the source at the end of a test call; CI correctly stopped at `cargo fmt` with an unclosed delimiter.

Recovery:
- Kept the branch-specific prefix and all intended PR #90 changes.
- Retrieved the remaining source from the exact PR base branch, starting at the matching base-file continuation.
- Restored 3,565 lines, including the rest of the test module and final closing braces.
- The subsequent formatting commit is `72e1010d44420bcfb491330e36703924fd37d7d8`; its only changes are the formatter's indentation and final-newline corrections.
- The exact-head run `47393350714` is in progress. The current #90 `src/ubus_bridge.rs` diff is 52 additions / 24 deletions, confirming that the accidental multi-thousand-line removal is gone.

Permanent guard: for files larger than one retrieval range, fetch every chunk and reconstruct the exact file before editing. Check the last lines, final newline, expected closing delimiters and PR diff statistics. Never infer that a requested end line means the returned content was complete.

### UBUS CLI extraction integrity

PR #93 moves CLI handler bodies from `src/ubus_bridge.rs` into `cli_components.rs`, `cli_dns_fuzzer.rs`, `cli_early.rs` and `cli_routes.rs`. The current compare shows 3,663 parent deletions and 3,676 child-module additions, consistent with extraction rather than dropped implementation. The parent file's end-of-file tests and closing braces are present. Current head is `73ca15adbdc2d101c3d33f016873d97acb547bad`; exact-head run `47393371690` is in progress.

The feature-gated imports remain explicit and narrow:
- `mcp`: `requires_full_json`
- `fuzzer`: desync strategy helpers and the UCI mutex
- `server-inbounds`: inbound inspection helper
- `tg-bot`: Telegram section synchronization

Do not widen these to wildcard imports; the previous Rust errors were caused by feature-gating/import-boundary mismatches.

### Narrower telemetry JSON decoding

PR #99 adds `TelemetryCustomSourceTag` with only `tag: Option<String>` and deserializes custom-source JSON into that shape. It trims the tag, rejects empty values and re-serializes only the compact tag object. This avoids building a general `Value` tree for fields the telemetry projection discards. A regression fixture includes whitespace around the tag and a nested unused payload; preserve the normalized display tag and ensure unrelated configuration does not enter the snapshot.

Current #99 head is `74a88945669fd5434b55782158455ef6934d781a`; exact-head run `47393320060` is in progress. No quantitative performance claim is made without same-device measurement.

### Safety and qualification

- #90, #91, #93, #96, #97, #98 and #99 remain unmerged; their exact-head CI is still running.
- Parent-first branch reconciliation and combined-head CI remain mandatory.
- No new deletion candidate is established. No merge, release, package promotion, install, router write, service interruption, deployment or Tachyon Core change was performed.

## 26. Current run refresh — 2026-12-04 18:06 UTC

- #90 exact head 255dd444fd2c55d2616b7b3515fa439f14f487d2, run 47394118859: ShellCheck PASS; frontend/locale in progress; Rust pending. The prior 20,005-line response/file-tail issue was repaired by restoring the missing conntrack test tail. Compare against base now reports src/ubus_bridge.rs +52/-24, confirming the 3,589-line deletion is gone.
- #91 exact head cafabf175b8149fa95de490e403d4f4988c127a7, run 47392537075: ShellCheck/frontend PASS; Rust has progressed to ARMv6/ARMv7 package build.
- #93 prior exact head 73ca15a failed Clippy because requires_full_json was imported in two modules even when its fallback call sites were cfg-elided. Updated cli_dns_fuzzer.rs import to all(mcp, not(fuzzer)) and cli_routes.rs import to all(mcp, not(adguard-hosts)); no lint suppression. New head c62121dfb775ff2f4b3eb58930c24e321affbfbd, run 47394344802 pending/in progress.
- #96 exact head 9ff35dba93e486e789d1c0038784a4765a1f210e, run 47392200837: ShellCheck/frontend PASS; ARMv6/ARMv7 package step running.
- #97 exact head 156517fdfdb93fea1d32f5c13c0bab04aaf09ea0, run 47393619910: ShellCheck/frontend PASS; unit tests running.
- #98 exact head 8e71835dc22eb2db7c793b5a215704ef00f2db05, run 47393635533: ShellCheck/frontend PASS; unit tests running.
- #99 exact head 74a88945669fd5434b55782158455ef6934d781a, run 47393320060: ShellCheck/frontend PASS; musl cross-target checks running.
- The previous #97 assertion and #98 Clippy failures belong to earlier heads; the current runs must finish before those branches are called green.
- No new deletion, merge, release, package promotion, installation, router/Core/service change or deployment.


## 24. Remaining clone audit and API snapshot boundaries — 2026-12-04 18:06 UTC

### API clone classification (source inspected on the #90 qualification stack)

- `commit_and_sync` reads `state.data.read().await.clone()` after a successful transaction and passes the clone to `sync_from_store_to_json_and_cache(&RouterStoreData)`. The callee accepts a borrow and does not mutate the store. A direct borrowed guard could remove one deep clone per successful mutation, but it would hold the read lock during `sync_store_to_json_sections` and `sync_section_cache`. Treat this as a benchmark candidate, not an unconditional win: measure writer wait and read-lock duration before changing it.
- `run_route_trace` clones the full store for a read-only route trace. A route-specific projection already exists, but it is not currently a drop-in replacement: `reconcile_route_trace_with_engine_check` reads `store.outbound_sources` to resolve the selected server/protocol and reads `store.settings.proxy_mode` to choose TUN/TProxy behavior. The current `route_explain_snapshot` omits both. Before reusing it, add only those required fields and test output parity for direct, block, proxy, desync, TUN and normal TProxy paths, with Full/Light feature coverage.
- The many `candidate = state.data.read().await.clone()` sites in `api.rs` are mutation candidates used by the checked transaction/commit path. Do not remove them based on a syntactic clone count; first prove atomicity, conflict detection and rollback semantics.

### Broader remaining hotspots

- The #90 source audit still finds full-store snapshots in `ubus_bridge.rs`, `diagnostics.rs`, `core_mgr.rs`, `watchdog.rs`, `smart_detect.rs` and `adguard_hosts.rs`. Classify each by lifetime and consumer before optimizing: mutation candidate, read-only projection, cross-await snapshot, or data passed to blocking work. The snapshot PRs #91/#96/#97/#98/#99 address separate consumers; avoid overlapping changes until their exact-head CI completes.
- `sync_from_store_to_json_and_cache` serializes the whole store into the compatibility JSON cache and rebuilds the section cache. It is not a cheap pointer-only operation; moving it under a read guard can reduce allocation while increasing writer latency. Preserve this trade-off in the benchmark plan.

### Current snapshot work

- #97/#98 now call `base_with_settings(GlobalSettings::default())` directly for normal runtime constructors. This avoids constructing `GlobalSettings::projection_base()` and then replacing it. The inert projection path remains available for read-only telemetry snapshots and does not generate credentials or probe platform paths.
- #99 now uses a purpose-built `TelemetryStoreSnapshot` instead of a mostly-empty `RouterStoreData`. It stores only section identity/labels/references, source labels/type/custom tag, balancer display metadata/member count, optional inbound labels, and the existing AdGuard inline-input snapshot. Member count lives on each balancer, so there is no parallel vector. Custom JSON is deserialized once into a tag-only `Option<String>` and no longer round-trips through a compact JSON string. Switch-history enrichment releases the state read guard before building the tag map and processing events.
- #100 removes full `RouterStoreData`/`LiveTelemetry` clones from bootstrap, but the full store serialization and live serialization still happen under their respective read guards. The later telemetry endpoint change similarly snapshots JSON before sending the response. These changes reduce intermediate copies and network-send lock time; they do not prove lower serialization lock time.

### Exact-head CI snapshot — 2026-12-04 18:06 UTC

- #90 `255dd444` / run `47394118859`: ShellCheck PASS; Frontend/Locale in progress; Rust pending.
- #91 `cafabf1` / run `47392537075`: ShellCheck/Frontend PASS; ARMv6/ARMv7 package qualification in progress.
- #93 `f80364b` / run `47394203652`: ShellCheck PASS; Frontend/Locale in progress; Rust pending.
- #96 `9ff35db` / run `47392200837`: ShellCheck/Frontend PASS; ARMv6/ARMv7 package qualification in progress.
- #97 `156517f` / run `47393619910`: ShellCheck/Frontend PASS; unit tests in progress.
- #98 `8e71835` / run `47393635533`: ShellCheck/Frontend PASS; unit tests in progress.
- #99 `74a8894` / run `47393320060`: ShellCheck/Frontend PASS; musl cross-compilation in progress.
- #100 `ab107d3` / run `47392969543`: ShellCheck/Frontend PASS; ARMv6/ARMv7 package qualification in progress. Previous 4/4 success was on `ed32099`, not this head.

### DAG and cleanup discipline

- Current ahead/behind: #82→#90 58/7; #82→#91 26/6; #82→#96 38/11; #90→#97 24/34; #90→#98 20/33; #91→#99 20/26; #90→#100 3/34; #84→#93 45/3.
- Parent-first reconciliation and combined-head CI are mandatory. Do not merge a child just because its own branch CI is green.
- No additional orphan was proven safe to delete in this pass. Keep platform modules, locale sources/mirrors, screenshots, package inputs and generated assets until reference/build evidence proves they are unused.
- No merge, release, package promotion, install, router/Core/service change or deployment. No performance percentage is claimed; benchmark p50/p95, CPU, peak RSS and lock wait on the same target hardware/configuration.

## 27. 18:10 UTC run refresh

- #90 current head 2232c180298492a1f652a7be4ea8a0c12a485354 / run 47394676099: ShellCheck PASS; frontend/locale running; Rust pending. The prior 255dd head failed rustfmt on one line in src/ubus_bridge.rs; the current source now has the single-line rustfmt form and a fresh run is underway.
- #91 cafabf175b8149fa95de490e403d4f4988c127a7 / 47392537075: ShellCheck/frontend PASS; ARMv6/ARMv7 package build running.
- #93 current head 0850ccb47b55a546ef0a6a31dc5fdf675aaba589 / 47394710460: new run has started after the feature-exact requires_full_json import corrections; ShellCheck and frontend jobs are running.
- #96 9ff35dba93e486e789d1c0038784a4765a1f210e / 47392200837: ShellCheck/frontend PASS; ARMv6/ARMv7 package build running.
- #97 156517fdfdb93fea1d32f5c13c0bab04aaf09ea0 / 47393619910: ShellCheck/frontend PASS; musl cross-target checks running.
- #98 8e71835dc22eb2db7c793b5a215704ef00f2db05 / 47393635533: ShellCheck/frontend PASS; musl cross-target checks running.
- #99 159f44534efe891b7d30147858d7a16eaf77f060 / 47394631891: ShellCheck PASS; frontend/locale running.
- Do not infer completion from an earlier head or parent branch. Reconcile stacked DAGs only after these exact-head runs finish; no merge or deployment.


## 25. CLI fallback import predicates and current exact-head CI — 2026-12-04 18:11 UTC

- `requires_full_json` is defined in the UBUS parent module as a fallback response helper; it is not MCP-only.
- `cli_dns_fuzzer.rs` calls it only in the `not(feature = "fuzzer")` arms, so the child import uses the same predicate.
- `cli_routes.rs` calls it in the Hosts fallback when `adguard-hosts` is absent and in Telegram fallback when `tg-bot` is absent; the import predicate is `any(not(feature = "adguard-hosts"), not(feature = "tg-bot"))`.
- This explicit import gating is required for the reduced-feature build matrix: unconditional imports can be unresolved when the parent helper is feature-gated, while overly broad imports trigger unused-import Clippy failures. Keep call-site and import predicates in sync.
- #93 current head `39250a24` / run `47395048572`: ShellCheck PASS; Frontend/Locale in progress; Rust pending. The routes module final newline was restored in `17465da9`.
- #90 current head `2232c180` / run `47394676099`: ShellCheck/Frontend PASS; Rust Clippy in progress. The previous head failed only formatting of the `version_ok` assignment; current head contains the formatter output.


## 27. Source-integrity recovery and current branch refresh — 2026-12-04 18:09 UTC

### PR #90: restore the complete UBUS bridge

- The exact #90 head before recovery contained a truncated `src/ubus_bridge.rs`: the Git blob was 762,842 bytes and ended inside `conntrack_parser_skips_fakeip_marks_and_core_client_sockets`.
- Reconstructed the file from the exact PR base blob `8fae52c7af83f43adfc7d92be3a7e309128ffd1f`, then reapplied the intended #90 changes: lazy CLI snapshot ordering, `CliEarlyLiveSnapshot`, the reduced Core-health payload inputs, and in-place JSON redaction.
- Recovery commit: `255dd444fd2c55d2616b7b3515fa439f14f487d2`; resulting blob `9bc9509359a95caf7c667ac1732ff46035536945`, 913,027 bytes / 23,570 lines. Exact compare to base: 51 additions / 23 deletions, with the original test tail retained.
- New exact-head run `47394118859`: ShellCheck and Frontend/Locale passed; Rust Check/Test/Pure-Rust Audit was still running at the last observation.
- Permanent guard: do not round-trip a large source file through an incomplete fetch. Verify blob size, line count, final test/module delimiters, and compare-commit deletion statistics before any full-file write.

### PR #99: balancer snapshot clarification

- Rechecked the current telemetry projection and parity test. It maps each balancer into a narrow `BalancerConfig` containing only `id`, `enabled`, `name`, `balancer_type` and `mode`; member-vector lengths are stored separately in `balancer_member_counts`.
- The nested balancer member vectors are therefore not copied. The earlier review suggestion to add another `TelemetryBalancerSnapshot` type was superseded and corrected in review comment `7419746415`.
- Existing parity coverage compares tag display maps, failover telemetry and AdGuard inline-rule inputs. Do not add a second snapshot abstraction without a measured benefit.

### Current exact-head qualification

- #90 `255dd444fd2c55d2616b7b3515fa439f14f487d2` / run `47394118859`: ShellCheck/Frontend PASS; Rust running.
- #91 `cafabf175b8149fa95de490e403d4f4988c127a7` / run `47392537075`: ShellCheck/Frontend PASS; Rust running.
- #93 `c62121dfb775ff2f4b3eb58930c24e321affbfbd` / run `47394344802`: ShellCheck PASS; Frontend running; Rust pending.
- #96 `9ff35dba93e486e789d1c0038784a4765a1f210e` / run `47392200837`: ShellCheck/Frontend PASS; Rust running.
- #97 `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` / run `47393619910`, #98 `8e71835dc22eb2db7c793b5a215704ef00f2db05` / run `47393635533`, #99 `74a88945669fd5434b55782158455ef6934d781a` / run `47393320060`, and #100 `ab107d3fbc969070fc43e66385296146f1a6720d` / run `47392969543`: ShellCheck/Frontend PASS; Rust qualification running.
- Current DAG comparisons: #82→#90 58/7, #82→#91 26/6, #82→#96 38/11, #84→#93 47/3, #90→#97 24/34, #90→#98 20/33, #91→#99 20/26, #90→#100 3/34 (ahead/behind).
- No new source file was deleted. No PR was merged or promoted; no package, install, router, service or Tachyon Core operation was performed.

## 28. Snapshot integrity repair and next route-trace boundary — 2026-12-04 18:12 UTC

### UBUS source integrity

- The PR #90 branch briefly contained a truncated src/ubus_bridge.rs: the file ended in the middle of conntrack_parser_skips_fakeip_marks_and_core_client_sockets. The failing Rust job reported an unclosed delimiter around line 20,004.
- The original complete source was recovered from the pre-truncation commit, including the remaining conntrack and CLI tests. The restored file is 23,570 lines and 911,031 bytes; its current blob is e404d3ac962c87f697ada6c64486f8daa33b63ff.
- The follow-up Rust run exposed one remaining rustfmt-only difference in the version_ok expression. The current #90 head 2232c180298492a1f652a7be4ea8a0c12a485354 applies the formatter's single-line form; run 47394676099 is the exact-head qualification run.
- Never replace a large source file using a truncated full-file fetch. Use verified full content or bounded line chunks, check the resulting byte/line count and EOF, and run parsing/formatting CI before further edits.

### Shared inert projection constructor

- PR #101 is closed and superseded; do not keep a parallel copy. The inert settings projection base already exists in the active #90/#91/#96/#99 stack.
- The common constructor avoids generating bootstrap password hash/salt and API/session/subscription secrets, and avoids platform interface probing in read-only snapshots. Real RouterStoreData::default() and factory_defaults() still explicitly use normal GlobalSettings::default() behavior.
- PR #82 is now 4/4 green, including the ARM64 package build. #91 and #96 have passed formatting, Clippy, unit tests, service-probe prerequisites, musl and MIPS; their ARMv6/ARMv7 package steps are still running. #99 has advanced to 993c27aa63658eb9156e0435c61aa217f0c3f7b2 and its run 47394760432 is queued.

### Route-trace clone boundary

- The REST API run_route_trace and AI Doctor execute_readonly_tool(explain_route) still clone the complete RouterStoreData before calling explain_route_with_engine.
- diagnostics::route_explain_snapshot is currently the narrower MCP route-only projection. It is not a drop-in replacement for the engine-backed path: reconcile_route_trace_with_engine_check also reads settings.proxy_mode and outbound-source metadata. The latter is reached through find_section_by_engine_outbound, resolve_section_outbound_tags and resolve_section_explain_outbound.
- Before reusing the projection, identify the exact outbound-source fields required by section/tag resolution and engine reconciliation. Do not copy cached_nodes, subscription credentials or unrelated source payloads by default; prove parity for direct, block, proxy, desync, TUN and normal TProxy paths and both Full/Light builds.
- The API route path also performs asynchronous Core route-check I/O, so do not hold the global store read guard across that await. The safe shape is a bounded typed snapshot followed by I/O after the guard is dropped.

### Current exact-head evidence

- #82 08bd4145664e8329786c709434af3ec4a9731b42 / run 47390790507: 4/4 SUCCESS including ARM64 package.
- #90 2232c180298492a1f652a7be4ea8a0c12a485354 / run 47394676099: ShellCheck PASS; frontend running; Rust pending.
- #91 cafabf175b8149fa95de490e403d4f4988c127a7 / run 47392537075: Rust formatting, Clippy, unit tests, service-probe prerequisites, musl and MIPS PASS; ARMv6/ARMv7 package running.
- #96 9ff35dba93e486e789d1c0038784a4765a1f210e / run 47392200837: same Rust checks PASS; ARMv6/ARMv7 package running.
- #99 993c27aa63658eb9156e0435c61aa217f0c3f7b2 / run 47394760432: queued; no current-head result yet.

### Next optimization candidates and constraints

- A small Serde projection for custom-source tag extraction may avoid materializing a full serde_json::Value in Telegram and telemetry snapshot paths. Preserve existing behavior for missing/non-string tags; do not use a raw string scanner and do not add a dependency.
- Preserve candidate clones used by checked transactions. Avoid replacing a short clone with a read lock held during filesystem, JSON-cache or network work without measuring writer wait.
- Current branch DAG remains diverged: #82→#90 58/7, #82→#91 26/6, #82→#96 38/11, #91→#99 20/26. Reconcile parent-first only after exact-head CI; run combined CI before promotion.
- No additional safe orphan was identified. No merge, release, package promotion, install, router/Core/service change or deployment. No performance percentage is claimed without same-device A/B measurements.
## 2026-12-04 — REST telemetry read-lock lifetime

/api/telemetry previously held the state.live.read().await guard while send_json(...).await wrote the response. The handler now materializes an owned serde_json::Value within a lexical scope and drops the read guard before network output. This prevents a slow client write from extending the live-state lock lifetime. The snapshot still allocates/serializes once; no zero-copy or measured latency claim is made.

The synchronous sys_info::collect_host_info() call remains unchanged and is a separate possible executor-responsiveness investigation. Do not conflate it with the lock-lifetime improvement.

/api/route-trace still uses a full store snapshot intentionally: the current route-only projection is insufficient for engine reconciliation and trace output, which reads outbound-source metadata and DNS/FakeIP, firewall and TUN settings. Replace only after a complete projection and parity tests cover both matcher and Core reconciliation paths.


## 26. Parent synchronization and exact-head progress — 2026-12-04 18:13 UTC

- #90 head `5f053de4` merges current #82 head `08bd4145`; merge commit is tree-neutral. Its exact-head run `47395217062` has ShellCheck PASS and Frontend/Locale running; Rust has not started.
- #91 head `05f3590f` also merges current #82 head `08bd4145`; merge commit is tree-neutral. Run `47395344882` has ShellCheck PASS and Frontend/Locale running; Rust has not started.
- #96 current head `9ff35dba` has ShellCheck, Frontend and Rust checks PASS; ARM64 package qualification is still in progress.
- #97 `156517fd` and #98 `8e71835d` have ShellCheck/Frontend PASS; their Rust jobs have advanced to ARMv6/ARMv7 package builds.
- #100 `ab107d3f` has ShellCheck, Frontend and Rust checks PASS; ARM64 package qualification remains. The previous 4/4 success was on an older head and must not be used to qualify this one.
- #99 current head `54359f4e` only reformats the telemetry snapshot test call. Run `47395310835` has ShellCheck PASS and Frontend/Locale running; Rust pending.
- #93 current head `39250a24` / run `47395048572`: ShellCheck/Frontend PASS; Rust Clippy running. `requires_full_json` is a parent fallback helper, with imports gated by missing optional feature call sites, not by MCP.

### Updated DAG

- #82→#90 60/0; #82→#91 27/0; #82→#96 39/0; #90→#97 24/43; #90→#98 20/42; #91→#99 24/33; #90→#100 3/43; #84→#93 52/13 (ahead/behind).
- The #90/#91 parent merges remove their earlier behind-count relative to #82. Children remain behind their current parents; do not promote them until parent-first rebase and combined-head CI.

No new source deletion or runtime behavior change was introduced in this checkpoint. No merge, release, package promotion, install, router/Core/service change or deployment.


## 2026-12-04 — PR #99 typed telemetry snapshot

- Implementation commit `159f44534efe891b7d30147858d7a16eaf77f060`; test-contract follow-up `993c27aa63658eb9156e0435c61aa217f0c3f7b2`; rustfmt correction `54359f4e66438e71a36711d69d2e925678feaf9c`.
- Replaced the telemetry projection's `RouterStoreData::empty_base()` construction with a purpose-built `TelemetryStoreSnapshot`. The type carries only fields consumed by tag mapping, failover grouping and feature-gated AdGuard/server-inbound paths.
- `TelemetryBalancerSnapshot` owns `member_count`, removing the parallel `Vec<usize>` and its positional coupling. The source projection stores only the normalized custom tag rather than a serialized JSON fragment.
- Custom-source JSON is deserialized directly into `TelemetryCustomSourceTag { tag: Option<String> }`; missing, non-string and empty tags remain absent. No general `serde_json::Value` tree or second parse is required.
- AdGuard reuses `InlineRulesInputSnapshot` through a crate-visible ingestion entry point. Switch-history event enrichment uses the compact snapshot after dropping the state read guard.
- Regression coverage checks tag display labels, dynamic balancer fallback, failover member counts, server-inbound display names and AdGuard inline-rule parity.
- Exact-head run `47395310835`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust pending after a rustfmt-only correction.
- No runtime benchmark is available. Next: finish exact-head CI, then compare telemetry p50/p95, CPU, peak RSS and state writer wait against the previous projection on identical hardware/configuration. Do not claim quantitative gains yet.

## 2026-12-04 18:17 UTC — telemetry snapshot formatting follow-up

PR #99 exact-head run 47395310835 failed only at cargo fmt --all --check. The reported diffs were formatting of long telemetry snapshot test calls in src/ubus_bridge.rs; the production logic was not implicated. Those call sites were reformatted in commit 842bcc4bef589844ae17d9ae5b4ad89fdd28a4e8, and exact-head run 47396036028 is pending. Do not mark the branch qualified until that run completes.

## 29. Parent alignment after snapshot CI refresh — 2026-12-04 18:18 UTC

### Current branch topology

- #90, #91 and #96 now use current #82 head 08bd4145664e8329786c709434af3ec4a9731b42 as their base. Git comparisons show #90 60/0, #91 27/0 and #96 39/0 relative to #82; no behind commits remain.
- #99 still targets old #91 base d38745b49600e9b88c718caaaae4d6425ba86c6a. Against current #91 head 05f3590fb8f88445e0eea8f3a4bb176268eaf92e it is diverged 26/33. Wait for #91 exact-head CI before rebuilding the child on top of current #91.
- #97/#98/#100 still target earlier #90 ancestry (24/43, 20/42, 3/43 ahead/behind); do not reconcile these children before #90 qualifies.
- PR #101 remains closed and superseded by the shared inert projection base. Do not revive it.

### Exact-head CI snapshot

- #82 08bd4145664e8329786c709434af3ec4a9731b42 / 47390790507: 4/4 SUCCESS including ARM64 package.
- #90 5f053de447b6190d7de0873aa7346baa51234f2a / 47395217062: Frontend and ShellCheck PASS; Rust checks in progress.
- #91 05f3590fb8f88445e0eea8f3a4bb176268eaf92e / 47395344882: Frontend and ShellCheck PASS; Rust checks in progress.
- #96 0ab91d78578ffc4b1df38445f972a9e508140c76 / 47395592676: Frontend and ShellCheck PASS; Rust checks in progress.
- #99 842bcc4bef589844ae17d9ae5b4ad89fdd28a4e8 / 47396036028: ShellCheck PASS; frontend in progress; Rust pending.

### Route-trace follow-up remains gated

- REST run_route_trace and AI Doctor explain_route still take full RouterStoreData snapshots. This is intentionally unchanged: the existing matcher-only projection is insufficient for Core reconciliation and reporting. Do not remove the full clone until a typed projection captures all required outbound-source and settings inputs and parity tests cover direct, block, proxy, desync, TUN and normal TProxy paths.
- Do not hold the state read guard across Core network I/O or filesystem rule-set reads. Build the minimum owned snapshot under the guard, then perform I/O after releasing it.
- Current low-risk allocation candidate: deserialize only the custom-source tag into a small Serde struct instead of materializing a generic serde_json::Value. Defer until #96/#99 stabilize and add tests for absent, null, non-string and valid string tags.

### Cleanup and measurement

- No additional orphan has been proven safe to delete. Keep package inputs, translations, generated assets, screenshots and referenced platform modules.
- No performance percentage is claimed. Use matched-device p50/p95 latency, CPU, peak RSS and lock-wait/hold measurements before and after each material optimization.
- No merge, release, package promotion, install, router/Core/service change or deployment.

## 28. Parent synchronization and API-lock review — 2026-12-04 18:17 UTC

### Parent synchronization

- PR #90 current head `5f053de447b6190d7de0873aa7346baa51234f2a` is a merge commit that includes current #82 head `08bd4145664e8329786c709434af3ec4a9731b42`; compare is 60 ahead / 0 behind. Exact-head run `47395217062`: ShellCheck/Frontend PASS; Rust job queued at last check.
- PR #91 current head `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` likewise merges current #82; compare is 27 ahead / 0 behind. Run `47395344882`: ShellCheck/Frontend PASS; Rust in progress.
- #96 now includes current #82 (39/0 ahead/behind). #93 remains 52/13 diverged from current #84. Do not reconcile either during its active exact-head CI.
- Child comparisons after parent sync: #90→#97 24/43; #90→#98 20/42; #91→#99 24/33; #90→#100 3/43. Rebase children only after parent CI qualifies.

### PR #99 formatting and parity

- The rustfmt failure in run `47395310835` belongs to older head `54359f4`; the current head is `842bcc4bef589844ae17d9ae5b4ad89fdd28a4e8`, with fresh run `47396036028`.
- Current snapshot tests still compare tag-display maps, failover output and AdGuard inline-rule inputs. The earlier comment about cloning nested balancer vectors was corrected: only identity/display fields are projected, with member counts carried separately.
- No quantitative speedup is claimed without same-device measurements.

### PR #100 API bootstrap lock trade-off

- Reviewed current `/api/bootstrap`: `redact_store_for_bootstrap(&store)` serializes the full store while the data read guard is held, and `json!(&*live)` serializes full live telemetry while the live read guard is held.
- This removes the full object clones but can extend reader-lock hold time and writer wait. Posted non-blocking review comment `7420189977` requiring measurement of data/live guard duration and p95 write-lock wait before claiming lower contention.
- If the lock penalty is material, evaluate an owned bootstrap DTO/projection that copies only required fields and serializes after releasing the guard. Do not simply restore full clones without measuring.

### Current exact-head CI

- #90 `5f053de447b6190d7de0873aa7346baa51234f2a` / `47395217062`: ShellCheck/Frontend PASS; Rust queued.
- #91 `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` / `47395344882`: ShellCheck/Frontend PASS; Rust running.
- #93 `39250a24a3bead909c7d07fa14b829a194213504` / `47395048572`: ShellCheck/Frontend PASS; Rust running.
- #96 `9ff35dba93e486e789d1c0038784a4765a1f210e` / `47392200837`, #97 `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0` / `47393619910`, #98 `8e71835dc22eb2db7c793b5a215704ef00f2db05` / `47393635533`, and #100 `ab107d3fbc969070fc43e66385296146f1a6720d` / `47392969543`: ShellCheck/Frontend PASS; Rust running.
- #99 `842bcc4bef589844ae17d9ae5b4ad89fdd28a4e8` / `47396036028`: ShellCheck PASS; Frontend running; Rust pending.
- No new source file was deleted, and no PR was merged or promoted.


## 27. Tag-only telemetry projection and package qualification — 2026-12-04 18:17 UTC

- #99 current head `842bcc4b` adds `TelemetryStoreSnapshot::from_store_for_tag_display` and `telemetry_tag_display_snapshot`. These paths use a default/empty AdGuard inline-rule snapshot, avoiding copies of inline rule inputs when callers only need the tag display map.
- Full telemetry continues to use `TelemetryStoreSnapshot::from_store` and populates `InlineRulesInputSnapshot::from_store(store)`; this preserves the inline-rule data required by telemetry aggregation. Do not route full telemetry through the tag-only constructor.
- Regression coverage compares tag display names, inbound labels, balancer labels, and batch resolution. Previous head `54359f4` failed only rustfmt in test call formatting; `842bcc4` applies rustfmt output. Run `47396036028` has ShellCheck PASS, Frontend/Locale in progress, Rust pending.
- #100 current head `ab107d3f` completed all four jobs in run `47392969543`, including qualified ARM64 packaging. Artifact `15873880853` exists (8,373,626 bytes, not expired). This proves package CI for that exact SHA only; no owner install/deployment.
- #96 head `0ab91d78` merges current #82 and adds `*.lmo` to .gitignore. It does not delete PO/POT sources. Run `47395592676` has ShellCheck/Frontend PASS and Rust musl cross-compilation in progress.
- #90 `5f053de4` / `47395217062` and #91 `05f3590f` / `47395344882` have ShellCheck/Frontend PASS; Rust musl cross-compilation is in progress.
- #93 `39250a24` / `47395048572` has ShellCheck/Frontend PASS and is at ARMv6/ARMv7 package qualification. #97/#98 are also at ARMv6/ARMv7 package qualification.

### DAG status

- #82→#90 60/0; #82→#91 27/0; #82→#96 39/0; #90→#97 24/43; #90→#98 20/42; #91→#99 24/33; #90→#100 3/43; #84→#93 52/13.
- #100's green CI does not remove its 43-commit behind-count against current #90. Rebase parent-first and rerun combined-head CI before merge.
- No new source deletion or runtime behavior change in this checkpoint. No merge, release, package promotion, install, router/Core/service change or deployment.

## 31. Latest telemetry formatting correction and package gates — 2026-12-04 18:20 UTC

### PR #99 formatting repair

- Exact-head run 47396036028 for head 842bcc4 failed only at cargo fmt --all --check in src/ubus_bridge.rs: the inline_rules assignment needed a wrapped right-hand side, while telemetry_tag_display_snapshot's signature needed to collapse to one line.
- Applied exactly those two rustfmt changes in commit 68e5e55cedbcf64ab06436b79174a245dcca2408. Before writing, verified the fetched source was complete (23,771 lines); after writing it is 23,770 lines with the final module braces and newline intact.
- New exact-head run 47396673342: ShellCheck PASS; frontend/locale running; Rust pending. Do not treat the failed 842bcc4 run as evidence against the corrected head.

### Current parent-aligned snapshot CI

- #82 08bd4145664e8329786c709434af3ec4a9731b42 / 47390790507: 4/4 SUCCESS including ARM64 package.
- #90 5f053de447b6190d7de0873aa7346baa51234f2a / 47395217062: Frontend/ShellCheck PASS; Rust formatting, Clippy, tests, service prerequisites, musl and MIPS PASS; ARMv6/ARMv7 package running.
- #91 05f3590fb8f88445e0eea8f3a4bb176268eaf92e / 47395344882: Frontend/ShellCheck PASS; same Rust checks PASS; ARMv6/ARMv7 package running.
- #96 0ab91d78578ffc4b1df38445f972a9e508140c76 / 47395592676: Frontend/ShellCheck PASS; same Rust checks PASS; ARMv6/ARMv7 package running.
- #99 68e5e55cedbcf64ab06436b79174a245dcca2408 / 47396673342: ShellCheck/Frontend PASS; rustfmt PASS after the two-line correction; Clippy running.

### Branch topology

- #90/#91/#96 are now directly based on #82 head 08bd414. Ahead/behind comparisons: #90 60/0, #91 27/0, #96 39/0.
- #99 remains based on old #91 head d38745b; current #91 to #99 comparison is 27/33 diverged. Reconcile only after #91 exact-head package qualification succeeds.
- #97/#98/#100 still target earlier #90 ancestry and must wait for #90 qualification.

### Guardrails

- Keep API route-trace and AI Doctor full-store snapshots unchanged until a complete engine-path projection and parity tests cover outbound-source metadata, DNS/FakeIP, firewall and TUN behavior.
- Do not remove checked mutation candidate clones or replace them with read guards spanning filesystem/network work without lock-wait measurements.
- No additional safe file deletion has been proven. No merge, release, package promotion, install, router/Core/service change or deployment. No performance percentage is claimed.

## 29. Tag-display-only telemetry snapshot — 2026-12-04 18:19 UTC

- PR #99 further separates `telemetry_tag_display_snapshot()` from the full `telemetry_store_snapshot()`. History/tag-display endpoints now copy only the fields needed for name resolution and leave AdGuard inline-rule inputs empty; full telemetry ingestion alone attaches `InlineRulesInputSnapshot`.
- This removes an unnecessary clone of global static-host lines and enabled-section DNS-host text from tag-display-only paths, while preserving the full input snapshot for DNS telemetry ingestion. The existing parity test still covers the full ingestion path.
- Current #99 head `842bcc4bef589844ae17d9ae5b4ad89fdd28a4e8`; run `47396036028` has ShellCheck PASS and Frontend/Locale in progress. The previous run `47395310835` failed only rustfmt in the test block; the current branch contains the formatted calls.
- #96 now includes current #82 (39/0); run `47395592676` is at Rust unit tests. #100 exact current head `ab107d3fbc969070fc43e66385296146f1a6720d` passed run `47392969543` 4/4 including ARMv6/ARMv7 package.
- No quantitative performance claim yet; same-device latency, CPU, peak RSS and lock-wait measurements remain required. No deletion, merge, release, install, router/service write or Core change.

## 30. Typed telemetry snapshot and feature-fallback correction — 2026-12-04 18:21 UTC

### #99 — typed, purpose-specific snapshots

- Replaced generic `serde_json::Value` parsing of `OutboundSource.custom_json` with `TelemetryCustomSourceTag { tag: Option<String> }`. Unknown nested fields are ignored by Serde; only the tag string is allocated and trimmed. The snapshot keeps `custom_tag: Option<String>` directly instead of serializing a reduced JSON string.
- `TelemetryStoreSnapshot` now has purpose-specific owned records for routing sections, outbound sources, balancers and (when enabled) inbound servers. It no longer needs to construct a partial `RouterStoreData` or copy unrelated fields.
- `TelemetryStoreSnapshot::from_store_for_tag_display()` skips `InlineRulesInputSnapshot::from_store()`. The history/tag-label helpers need display identities only, not global static hosts or section DNS-host inputs.
- `TelemetryStoreSnapshot::from_store()` still adds the AdGuard inline-rule snapshot for `build_pure_rust_core_telemetry`; the full telemetry consumer therefore retains required behavior.
- Existing parity tests cover custom tag whitespace, section/source/balancer/inbound display names, balancer member counts, secret omission and full-snapshot AdGuard input parity. A separate explicit assertion for tag-only snapshot parity is still a useful follow-up.
- No benchmark or numeric speedup claim yet. The code removes unnecessary JSON-tree construction and AdGuard-input cloning on tag-only call sites; measure on the same device before quantifying.

### #93 — feature boundary for disabled-edition responses

- `requires_full_json()` returns the generic requires-full-edition response; it does not depend on MCP. Removed the `#[cfg(feature = "mcp")]` gate so Light builds can compile the fallback branches.
- `cli_dns_fuzzer` imports the helper only when `feature = "fuzzer"` is absent. `cli_routes` imports it when AdGuard Hosts or Telegram is absent. This matches the actual fallback call sites and avoids Clippy unused-import failures in Full builds.
- Exact-head run `47395048572` passed Frontend/ShellCheck and progressed through Rust checks to ARMv6/ARMv7 packaging; package step remains in progress.

### Parent synchronization

- #84 merge commit `7badeca9f72532febdb6f10fec7b0721d190be5b` includes current #82 `08bd414` (8/0).
- #90 merge commit `5f053de447b6190d7de0873aa7346baa51234f2a` includes current #82 (60/0).
- #91 merge commit `05f3590fb8f88445e0eea8f3a4bb176268eaf92e` includes current #82 (27/0).
- #96 merge commit `0ab91d78578ffc4b1df38445f972a9e508140c76` includes current #82 (39/0). These are feature-branch parent-sync merge commits, not PR merges.
- #82 and #100 are 4/4 SUCCESS. #84 has Frontend/ShellCheck/Rust PASS and ARM64 package queued. #90/#91/#93/#96 are in ARMv6/ARMv7 package qualification. #97 is in ARM64 packaging; #98 is in ARMv6/ARMv7 packaging. #99 exact-head run `47396673342` is at Frontend/Locale; Rust has not started.
- Remaining DAG: #93 vs #84 52/13; #97/#98/#100 vs #90 24/43, 20/42, 3/43; #99 vs #91 27/33. Parent-first reconciliation remains mandatory.

### Safety and measurement

- No PR was merged. No release, package promotion, installation, router write, service interruption, Core change or deployment occurred.
- No further deletion is justified. Preserve translations, generated assets, package inputs, screenshots and referenced modules.
- No quantitative performance claim without same-device p50/p95 latency, CPU, peak RSS and lock-hold measurements under identical configuration/workload.

## 2026-12-04 — PR #99 obsolete AdGuard adapter cleanup

- Clippy on run 47396673342 identified dead-code warnings for ingest_core_telemetry_payloads_in(&RouterStoreData) and ingest_core_telemetry_payloads_tracked_in after the caller migrated to a detached InlineRulesInputSnapshot.
- Commit 50ce05d5b73394408a80fe3027acb0199d556cd4 removes both unused adapters, renames the active snapshot-taking entrypoint to ingest_core_telemetry_payloads_in, and updates the UBUS caller. The tracked_with_inputs implementation remains the single processing path.
- This removes unreachable code and a redundant store-to-snapshot adapter layer; it does not change parsing, deduplication or event ingestion semantics. Exact-head run 47397367708 is in progress: ShellCheck/Packager PASS, Frontend/Locale running, Rust pending.
- No benchmark or runtime gain is claimed until exact-head qualification and matched-device A/B measurements.
## 2026-12-04 18:26 UTC — AdGuard dead-code cleanup and qualification

### PR #99 ingestion API simplification

Run `47396673342` on head `68e5e55` failed Clippy with `-D warnings`: the previous store-shaped `ingest_core_telemetry_payloads_in` and `ingest_core_telemetry_payloads_tracked_in` adapters were no longer called by production after the Pure-Rust telemetry path switched to detached inline-rule inputs.

Commit `50ce05d5b73394408a80fe3027acb0199d556cd4` removes those obsolete store-shaped adapters and retains one production entry point accepting `&InlineRulesInputSnapshot`. Tests use the same detached-input API, so there is no need to suppress dead-code warnings or keep parallel full-store wrappers. The new exact-head run is `47397367708`: ShellCheck and Frontend pass; Rust Clippy is running. Wait for unit tests, cross-target and package jobs before marking green.

### Current exact-head qualification

- #84 `7badeca9` / `47394511412`: 4/4 SUCCESS including ARM64 package.
- #97 `156517fd` / `47393619910`: 4/4 SUCCESS including ARM64 package; still 24/43 ahead/behind current #90.
- #98 `8e71835d` / `47393635533`: 4/4 SUCCESS including ARM64 package; still 20/42 ahead/behind current #90.
- #90 `5f053de4` / `47395217062`, #91 `05f3590f` / `47395344882`, #93 `39250a24` / `47395048572`, and #96 `0ab91d78` / `47395592676`: Frontend/ShellCheck PASS; ARMv6/ARMv7 package qualification running.
- #99 `50ce05d5` / `47397367708`: Frontend/ShellCheck PASS; Rust Clippy running.
- #100 `ab107d3f` / `47392969543`: 4/4 SUCCESS. Artifact `15873880853` source/tested SHA matches the exact head; all package checksums verify; APK/IPK executable payloads are byte-identical and match the declared binary hash. No install or deployment.

### Branch graph

#90/#91/#96 are aligned with current #82. #93 remains 13 commits behind current #84. #97/#98/#100 remain based on older #90 ancestry, and #99 remains based on older #91 ancestry. Parent-first reconciliation and combined-head CI remain mandatory; no PR has been merged.


### Section latency diagnostics: preserve retry behavior and trust only Core reason

The temporary root note `tmp_msg.txt` describes a specific UX contract: a generic `message` such as `An error occurred in the delay test` does not identify a cause and must not be shown as one. Only the explicit Core `reason` field is suitable. A wrapper/network message such as `context deadline exceeded` without `reason` remains the neutral warning/error; do not infer a cause from it.

#### Correct branch-specific behavior

- The current #82 implementation of `runSectionsCheck.ts` contains `probeOutboundWithLiveRetry`: initial probe, retry with a timeout of at least 10 seconds, optional fallback code, and fallback to the last verified positive outbound latency. Preserve this behavior.
- The selected concrete-outbound path already propagates `reason` returned by `probeOutboundWithLiveRetry`.
- Two paths dropped the reason: (1) group-latency failure, because `readLatencyReason` was called only inside the success/no-delay branch while `success` is false when `data.message` exists; (2) VPN runtime-available warning, which returned `Connectivity probe failed` without appending the helper's `reason`.
- PR #103 fixes only those two paths and adapts `readLatencyReason` to accept either a response envelope or an already-extracted data object. It reads `reason` only; it deliberately does not treat `message` as a reason.
- Group-latency tests must omit the selected outbound's concrete `code` when intending to exercise the group API. If `code` is present, the function correctly chooses the direct proxy path instead. The first #103 test run caught this fixture error; the corrected exact-head run is `47398290924`.
- PR #83 is now only the deletion of `tmp_msg.txt`. PR #103 carries the behavior and regression tests. Keep these scopes separate.

#### Rejected porting shortcut

Do not replace the #82 branch's entire `runSectionsCheck.ts` with the main-based PR83 version. Those files are not equivalent: the main-based draft omitted the #82 retry/fallback implementation. The full-file copy would have removed retry behavior and changed failure handling. The main-based draft was closed; the corrected fix is a minimal patch on the current #82 implementation.

Current qualification: PR #103 head `6fa4699bbe57ac9b2cf1c56d587b509445638451`, run `47398290924` active; ShellCheck SUCCESS, Frontend/Locale running. Do not mark the change qualified until exact-head Frontend, Rust and package checks finish.

## 2026-12-04 18:32 UTC — PR #99 production/test API boundary

- PR #99's cleanup removed the production store-shaped AdGuard ingestion adapters, but the first cleanup head also removed helpers still used by the existing unit tests. Run `47397367708` failed with test compile errors (mismatched argument types and missing `ingest_core_telemetry_payloads_tracked_in`).
- The follow-up commits restore the store-shaped wrappers only under `#[cfg(test)]`, and name the production snapshot-taking function `ingest_core_telemetry_payloads_with_inputs_in`. The UBUS production caller passes `&InlineRulesInputSnapshot`; no production API reconstructs that snapshot from a full `RouterStoreData`.
- Current head `71294131774f33e499f62b8ef7f7cce769222047`; run `47398191864` has ShellCheck/Frontend SUCCESS and Rust Clippy in progress. The test-only adapters are retained for existing fixtures, not runtime callers.
- #99 is 30/33 ahead/behind current #91. Do not rebase until #91 qualifies; then rebase and rerun combined-head CI. No performance benchmark or runtime gain is claimed.

## 2026-12-04 18:32 UTC — PR #99 test-only compatibility boundary

- Run `47397367708` on head `50ce05d5b73394408a80fe3027acb0199d556cd4` failed the test build after removing two store-shaped adapters that existing tests still called. The failure was test-only; the production caller had already moved to detached inline-rule inputs.
- Current PR #99 head `71294131774f33e499f62b8ef7f7cce769222047` keeps the production entry point as `ingest_core_telemetry_payloads_with_inputs_in(&InlineRulesInputSnapshot, ...)`. The store-shaped `ingest_core_telemetry_payloads_in(&RouterStoreData, ...)` and tracked adapter are restored only under `#[cfg(test)]`; the UBUS production call passes the detached snapshot directly.
- Run `47398191864`: ShellCheck/Frontend SUCCESS, Rust Clippy in progress. Current #91→#99 comparison is 30/33 ahead/behind. Do not rebase until #91 qualifies.
- No production full-store adapter was reintroduced, no benchmark or runtime gain is claimed, and no merge/deployment occurred.


## 30. PR #99 dead-code and feature-gate cleanup — 2026-12-04 18:35 UTC

### Clippy findings and corrections

- Run `47398191864` on head `71294131774f33e499f62b8ef7f7cce769222047` failed Clippy for four concrete issues: `unused_mut` in `TelemetryStoreSnapshot::from_store`, dead wrappers `build_telemetry_tag_display_map` and `resolve_telemetry_tag_display_name`, and a dead `telemetry_tag_display_snapshot` adapter.
- Commit `58ce4e9294ab30a05371d40407cb656aa441aec0` removed the three unused wrappers and replaced conditional mutation with a cfg-safe struct-update construction: the AdGuard-enabled build injects `inline_rules`, while the build without that feature returns the display snapshot unchanged.
- The switch-history-only caller was then changed in commit `f2b44fc193e2a4d602561eb32d81fe6cf20f06de` to call `TelemetryStoreSnapshot::from_store_for_tag_display` directly. This preserves the feature-gated path without keeping an otherwise dead helper in default builds.
- No `allow(dead_code)` or broad lint suppression was introduced.

### AdGuard detached-input boundary

- Production ingestion uses `ingest_core_telemetry_payloads_with_inputs_in(&InlineRulesInputSnapshot, ...)`; the UBUS caller passes the detached inline-rule projection.
- Store-shaped convenience wrappers `ingest_core_telemetry_payloads_in(&RouterStoreData, ...)` and `ingest_core_telemetry_payloads_tracked_in(&RouterStoreData, ...)` remain only under `#[cfg(test)]`, preserving existing ingestion tests without reintroducing a production full-store dependency.
- The intermediate Clippy failure on run `47397367708` was test-build breakage after those adapters were removed; the subsequent head restored them as test-only wrappers. Run `47398191864` then exposed the dead display wrappers/conditional mut addressed above.

### Current exact-head CI and branch state

- #90 `5f053de4` / `47395217062`, #91 `05f3590f` / `47395344882`, #93 `39250a24` / `47395048572`, and #96 `0ab91d78` / `47395592676`: 4/4 SUCCESS including ARM64 package.
- #97 `156517fd` / `47393619910`, #98 `8e71835d` / `47393635533`, and #100 `ab107d3f` / `47392969543`: 4/4 SUCCESS on exact heads, but they remain based on older parent heads and require combined-head CI.
- #99 `f2b44fc193e2a4d602561eb32d81fe6cf20f06de` / `47399220566`: ShellCheck PASS; Frontend running; Rust pending.
- #96 is aligned with current #82 (39/0). #93 is 13 commits behind current #84. #99 is 32/33 diverged from current #91.
- #103 is a separate diagnostics-only draft; no backend runtime changes are included in its current five-file diff.
- No source file was deleted, no PR merged, and no package/install/router/Core/service deployment was performed.

## 2026-12-04 — PR #99 Telegram notification snapshot boundary

### Failure evidence

- Exact-head run `47402215434` on commit `619fed312c6cdd62a82f7503ccca2692e3d3053c` completed Frontend/Locale and ShellCheck/Packager successfully, but Rust Check/Test/Pure-Rust Audit failed.
- Rust compiler reported E0425 in `src/tg_bot.rs` at lines 1948, 1961, 2039, 2116 and 2121: the notification code still referenced `build_telemetry_tag_display_map` and `resolve_telemetry_tag_display_name`, which PR #99 had removed while replacing full-store telemetry inputs with `TelemetryStoreSnapshot`.
- This was a real compile break, not a benchmark or lint-only issue. Do not restore a production adapter that clones the full `RouterStoreData`.

### Corrective change

Commit `6c86535e02a0d2ba39f9f0b1834b5dcea23d9351` changes only `src/tg_bot.rs`:

- `collect_section_store_switch_notifications` creates one `telemetry_tag_display_snapshot(d)`, builds the display map from that snapshot, and resolves the selected node label through `resolve_telemetry_tag_display_name_from_snapshot`.
- `collect_clash_node_switch_notifications_at` uses the same one-snapshot-per-operation pattern for group and node labels.
- All five references to the removed store-based helpers are eliminated.
- Notification selection, suppression, HTML text, fallback labels and event-state mutation remain unchanged in the patch. No new dependency, Core interface or configuration change is introduced.
- The snapshot is a typed narrow projection; this path no longer needs a full-store clone just to resolve telemetry display labels.

### Qualification and integration constraints

- New exact-head run `47407046163` on `6c86535`: ShellCheck/Packager SUCCESS; Frontend/Locale in progress at last inspection; Rust and ARM64 qualification pending. Do not mark PR #99 green until all four jobs pass.
- Current #90/#91/#96 heads each have 4/4 exact-head CI success: #90 `b0d79e0` / `47400565214`; #91 `a948783` / `47400725982`; #96 `152bf7f` / `47400831544`.
- Current branch comparisons show #91→#99 = 36/103 and #96→#99 = 41/120 (ahead/behind). The #99 branch must be reconciled with current #91 and #96 before any combined promotion. The overlapping `src/store.rs`, `src/adguard_hosts.rs` and `src/tg_bot.rs` changes require source-level conflict review and combined exact-head CI.
- #103 has 4/4 exact-head CI on `78dd19b` / `47398290924`; #93 has 4/4 on `39250a2` / `47395048572`, but its parent synchronization remains.
- No same-device benchmark has been run; no numeric speedup is claimed. No merge, release, package promotion, install, router/Tachyon Core/service change or deployment occurred.

## 2026-12-04 19:20 UTC — PR #99 Telegram telemetry API migration

### Observed failure

- Exact-head run `47402215434` on PR #99 head `619fed312c6cdd62a82f7503ccca2692e3d3053c` passed ShellCheck/Packager and Frontend/Locale, then failed the Rust Clippy compile step before unit tests.
- The compiler reported five `E0425` unresolved-function errors in `src/tg_bot.rs`: two calls to `build_telemetry_tag_display_map` and three calls to `resolve_telemetry_tag_display_name`. PR #99 had converted the telemetry label API to typed snapshots and removed those old store-shaped wrappers, but the Telegram notification consumers still referenced them.

### Corrective change present on current PR head

- Commit `6c86535e02a0d2ba39f9f0b1834b5dcea23d9351` changes only `src/tg_bot.rs` and migrates both notification paths: `collect_section_store_switch_notifications` and `collect_clash_node_switch_notifications_at`.
- Each path now creates one `TelemetryStoreSnapshot` via `telemetry_tag_display_snapshot`, builds its map with `build_telemetry_tag_display_map_from_snapshot`, and resolves labels with `resolve_telemetry_tag_display_name_from_snapshot`.
- This is preferable to restoring compatibility wrappers that accept `&RouterStoreData`: consumers share the narrow projection boundary, no full-store clone is reintroduced, and the snapshot is created once per notification pass rather than once per tag.
- Existing notification regression coverage remains in `src/tg_bot/tests.rs`; exact-head CI is still required to prove the changed call sites compile and the notification tests pass.

### Qualification and integration boundary

- New exact-head run `47407046163` on `6c86535` is in progress. ShellCheck/Packager passed; Frontend/Locale was still running when inspected; Rust and package results were not yet available. Do not record this as qualified until all required jobs complete.
- The failed run is a source-compatibility regression, not evidence of a runtime defect. The fix is not yet independently verified by CI.
- Current #91 head is `a94878361b84fc7bdbdaf034598db48d64acafb6`; #99 is 36 commits ahead / 103 behind it. #99 also overlaps #96 in `src/tg_bot.rs`. Reconcile #91/#96 before #99, resolve the shared file explicitly, and run combined-head Full/Light CI.
- No benchmark was run. No speedup is claimed; measure same-device p50/p95 latency, CPU, peak RSS and lock wait/hold time under identical workloads before quantifying benefit.
- No PR merge, release, package promotion, install, router/Core/service change or deployment occurred.


## 2026-12-04 19:23 UTC — PR #99 rustfmt follow-up

### Exact-head formatting failures

- Run `47399220566` on `f2b44fc193e2a4d602561eb32d81fe6cf20f06de` stopped at `cargo fmt --all --check` in `src/ubus_bridge.rs`. Rustfmt requested removal of redundant blank lines around `clean_technical_source_stem`, `truncate_telemetry_rule` and `build_pure_rust_core_telemetry`; Clippy, unit tests and package qualification were skipped. The later branch snapshot no longer contains those three whitespace discrepancies.
- Run `47407046163` on `6c86535e02a0d2ba39f9f0b1834b5dcea23d9351` again stopped at `cargo fmt --all --check`, this time in `src/tg_bot.rs`. Rustfmt required line-breaking the `group_label` and `node_label` assignments around `resolve_telemetry_tag_display_name_from_snapshot`. No compiler, unit-test or package result was produced by that run.

### Minimal correction

- Commit `c3cc11f2e943ca8cf4e8699e836ca225a7bc8ba6` changes only `src/tg_bot.rs` and applies the exact rustfmt layout from run `47407046163`.
- The correction changes no expressions, arguments, control flow, notification text, event state, API or configuration. It is formatting-only; it does not itself prove the snapshot migration compiles or passes tests.

### Current qualification and branch graph

- Exact-head run `47407602484` on `c3cc11f2e943ca8cf4e8699e836ca225a7bc8ba6` is active. At last inspection, ShellCheck/Packager passed and Frontend/Locale was in progress; Rust and qualified package results were not yet available.
- Current comparisons (ahead/behind): #90→#91 = 28/0; #90→#96 = 40/0; #91→#99 = 37/103; #96→#99 = 42/120; #90→#99 = 42/80. Reconcile #91 and #96 on the qualified #90 base before integrating #99; inspect overlapping changes in `src/store.rs`, `src/adguard_hosts.rs`, `src/tg_bot.rs` and `src/ubus_bridge.rs` rather than copying whole files.
- Keep PR #99 Draft until exact-head CI and combined-head CI pass. No merge, release, package promotion, install, router/Tachyon Core/service change or deployment occurred. No runtime speedup is claimed without matched-device benchmarks.


## 2026-12-04 19:15 UTC — source-backed architecture reassessment

### Raw source inspected

The review used the Rust 2.0 integration branch source, not local legacy `main` or documentation-only assumptions. Exact source blob identities and the current module map are recorded in `ARCHITECTURE.md`.

Observed build/runtime facts:

- `Cargo.toml` declares one Rust 2024 binary package, default `full` and an empty `light` feature, with nine direct dependencies: anyhow, base64, num-bigint, rand, serde, serde_json, sha2, tokio and x25519-dalek.
- The inspected branch has no `src/lib.rs`; `src/main.rs` is the binary composition root.
- `main.rs` creates a current-thread Tokio runtime with four blocking threads and a 512 KiB thread stack.
- `api.rs` implements its HTTP host over Tokio TCP rather than a web framework. The module documents a concurrency bound of 256; the request limit is 2 MiB.
- The control-plane daemon owns `AppState`; `tachyon-core` is a separate process managed through `CoreManager`.
- REST, UBUS/LuCI, MCP, Telegram and CLI are distinct entry points in the same binary. Optional features are selected through Cargo features.

### Source concentration and dependency-direction findings

The inspected source sizes are: `config_gen.rs` 38,910 lines / 1,471,893 bytes; `ubus_bridge.rs` 23,542 / 910,322; `store.rs` 16,531; `core_mgr.rs` 12,133 / 483,322; `api.rs` 6,203 / 249,438; `main.rs` 875 / 34,073.

These are reviewability/ownership signals, not performance measurements.

A concrete module cycle is present:

- `store.rs` imports `config_gen`.
- `config_gen.rs` imports the store domain types it compiles.
- The production `store -> config_gen` call observed in this source is `config_gen::detect_country_code` (store line 11168). The two `compile_core_config` calls in store are test code (lines 14066 and 15708).
- The narrowest route to remove the production edge is to put pure country detection behind the existing geo/domain extraction work, then remove the store's dependency on the compiler. Do not introduce a new crate or broad abstraction for this.

The current state boundary also needs explicit ownership mapping:

- `AppState` holds `RouterStoreData`, `LiveTelemetry`, sessions, dirty state, disk fingerprint and store generation.
- `ubus_bridge.rs` also owns a UCI lock, cached JSON sections, mtime and pending-Core-reload state. These may be compatibility/derived state rather than a second persistent store; prove that from every writer and reader before consolidation.
- `reload_from_disk` takes the store write lock before file read/parse/normalization; `save` persists while holding a store read guard. Narrowing these lock scopes may help contention, but only with generation/fingerprint revalidation and tests for external edits, concurrent checked transactions and lost-update races.
- Existing PRs #90/#91/#96 reduce read-path copies. Keep candidate clones in checked mutation transactions until atomicity and rollback invariants are independently preserved.

### Ready-made solution review

No wholesale replacement is justified by the current source evidence. The nine-crate dependency footprint and single-process deployment are already small. Keep the Tokio HTTP host and current regex implementation until a candidate proves compatible and smaller in total resource/maintenance cost. Evaluate official Rust `rmcp` only against MCP HTTP/stdio parity, feature gates, target support and binary/RAM costs; evaluate native ubus integration only as an adapter, not as a presumed replacement for the embedded LuCI/UCI behavior. Prefer native `apk mkpkg` and `ipkg-build` for packaging if exact reproducibility and payload provenance remain intact.

### Exact-head CI finding — PR #99

Run `47399220566` checked commit `f2b44fc193e2a4d602561eb32d81fe6cf20f06de` and failed only at `cargo fmt --all --check`: three redundant blank lines in `src/ubus_bridge.rs`. Clippy, unit tests, cross-target and package steps were skipped. This is a formatting failure on that exact SHA, not a compiler/test failure.

The branch `qualification/product-upstream-pure-rust-telemetry-snapshot-20261204` has since advanced four commits. Its current PR changed-file list includes `src/adguard_hosts.rs`, `src/store.rs`, `src/tg_bot.rs`, `src/tg_bot/menus.rs` and `src/ubus_bridge.rs`, which does not match the one-file scope described in the PR body. Its exact current HEAD and current-head CI were not established in this review. Comparison with PR #96's recorded head is 41 ahead / 50 behind. Reconcile the current diff and PR description before any further integration.

### Qualification evidence refreshed

- #82, #84, #90, #91 and #96: recorded exact-head runs 47390790507, 47394511412, 47395217062, 47395344882 and 47395592676 are each 4/4 SUCCESS.
- #93: 47395048572 is 4/4 SUCCESS but the branch remains 13 commits behind current #84.
- #97, #98 and #100: each has 4/4 SUCCESS on an older #90 ancestry and still needs parent-first reconciliation plus combined-head CI.
- #103: 47398290924 is 4/4 SUCCESS on its recorded exact head.
- A successful parent/sibling run is not evidence for a later or combined head. No merge, release, install, package promotion or deployment was performed.

## 2026-12-04 19:25 UTC — PR #99 node-selection snapshot

- Commit `5ed0ab88fccfab8834033b8f42725e22b6c0b204` changes `src/tg_bot/menus.rs` in `handle_sec_pick`. The previous code cloned the complete `RouterStoreData` under `state.data.read().await.clone()` solely to resolve a display label.
- The new code acquires the store read guard, builds `telemetry_tag_display_snapshot(&store)`, and drops the guard at the end of the block. Display-map construction and tag resolution then operate on the detached typed snapshot, outside the store lock.
- This removes unrelated store payload copying and shortens the critical section compared with a full-store clone. The snapshot still intentionally copies the fields required for display-name resolution; it is not zero-copy.
- No new dependency or public API was added. No runtime behavior or label contract is intentionally changed. Existing notification and menu tests plus exact-head CI must verify this.
- Run `47407906612` on current head `5ed0ab8` is in progress: ShellCheck/Packager SUCCESS, Frontend/Locale running, Rust pending. Earlier run `47407046163` failed only formatting; `c3cc11f` applied rustfmt. Run `47407602484` was cancelled after the branch advanced.
- Current #91→#99 is 38/103 and #96→#99 is 43/120 ahead/behind. `src/tg_bot.rs` overlaps #96; reconcile the parents and run combined-head Full/Light CI before promotion.
- No benchmark was run; no quantitative performance gain is claimed.

## 2026-12-04 — PR #99 follow-up: Telegram snapshot consumers

### Formatting and exact-head CI

- Run `47407046163` on head `6c86535e02a0d2ba39f9f0b1834b5dcea23d9351` passed Frontend and ShellCheck but failed `cargo fmt --all --check` on two wrapped resolver calls in `src/tg_bot.rs`.
- Commit `c3cc11f2e943ca8cf4e8699e836ca225a7bc8ba6` applies the exact rustfmt layout. The subsequent run `47407602484` was cancelled after a newer source commit; do not treat cancellation as a code failure.
- Current source head is `5ed0ab88fccfab8834033b8f42725e22b6c0b204`, with run `47407906612`: Frontend/Locale and ShellCheck/Packager PASS; Rust Clippy is running; unit tests, cross-target checks and ARM package qualification are pending.

### Avoiding a redundant full-store clone

- Commit `5ed0ab88fccfab8834033b8f42725e22b6c0b204` updates Telegram `handle_sec_pick` in `src/tg_bot/menus.rs`.
- The old code cloned `state.data.read().await` into a complete `RouterStoreData` only to pass it immediately to `telemetry_tag_display_snapshot`. The new code creates the narrow snapshot directly from the guarded store reference, then drops the read guard before map building and tag resolution.
- The critical section contains no `await`; the snapshot is detached before any further work. This removes one complete store clone from this display-only path without changing selection behavior or output.
- A source scan still finds other full-store clones in `src/tg_bot/menus.rs`. Several belong to render/mutation paths that consume broader store fields. Do not remove them based on the tag-snapshot call alone; inspect each caller's field use and await/lock boundaries first.

### Current branch topology

- #91→#99 = 38/103, #96→#99 = 43/120, #90→#99 = 43/80 (ahead/behind).
- #99 still requires parent-first reconciliation with #91 and #96, conflict review in `src/store.rs`, `src/adguard_hosts.rs`, `src/tg_bot.rs`, `src/tg_bot/menus.rs`, and combined exact-head CI.
- #90/#91/#96 current exact heads have 4/4 PASS; #103 has 4/4 PASS; #93 has 4/4 PASS on an older-parent head.
- No same-device benchmark has been run. Structural copy reduction is not a quantified speedup. No merge, release, package promotion, install, router/Tachyon Core/service change or deployment occurred.

## 2026-12-04 19:27 UTC — Telegram node-selection snapshot and current CI

- Commit `5ed0ab88fccfab8834033b8f42725e22b6c0b204` changes `src/tg_bot/menus.rs` in `handle_sec_pick`. It removes `state.data.read().await.clone()` and creates `telemetry_tag_display_snapshot(&store)` while the read guard is held, then performs display-map construction and tag resolution after the guard is dropped.
- The change avoids copying unrelated `RouterStoreData` collections, credentials and caches. It still copies the small typed projection required for tag resolution; it is not zero-copy. No new dependency or public interface was added.
- Exact-head run `47407906612` on `5ed0ab8`: ShellCheck/Packager SUCCESS and Frontend/Locale SUCCESS. Rust Check/Test/Pure-Rust Audit is currently running `cargo clippy`; unit tests, cross-target checks and package qualification have not yet reported.
- Current branch comparisons (ahead/behind): #91→#99 38/103, #96→#99 43/120, #90→#99 43/80. Keep #99 Draft; reconcile #91 and #96 on top of #90 before #99 and run combined-head Full/Light CI.
- No benchmark was run; no quantitative speedup is claimed.

## 2026-12-04 — Light-build dead-code gate and Telegram clone inventory

### Clippy failure and precise fix

- Run `47407906612` passed rustfmt, then Clippy failed with `-D dead-code` for `telemetry_tag_display_snapshot` at `src/ubus_bridge.rs:9044`.
- Inspection confirmed `src/main.rs` declares `#[cfg(feature = "tg-bot")] mod tg_bot;`. The helper's only consumers are in that gated module (`src/tg_bot.rs` and `src/tg_bot/menus.rs`); the Light feature set intentionally excludes it.
- Commit `32f1d759fb2146004c9e9447049aac54cb45f1a4` adds `#[cfg(feature = "tg-bot")]` directly to `telemetry_tag_display_snapshot`. This is the narrow configuration boundary, not a lint suppression. The shared `TelemetryStoreSnapshot` type and the pure-Rust telemetry helpers remain available to Light.
- Current run `47408638981` is the exact-head push qualification: ShellCheck/Packager and Frontend/Locale PASS; Rust Check/Test/Pure-Rust Audit is in progress; ARM64 package job has not yet been reported. No PR-event run for this SHA was returned at last inspection. Do not mark the branch qualified until all required gates pass.

### Telegram menu store-clone inventory

A full source scan of `src/tg_bot/menus.rs` found 54 explicit `state.data.read().await.clone()` sites:

| Class | Count | Initial treatment |
|---|---:|---|
| Read-only `d` snapshots | 31 | Candidate for field-use/await-boundary audit; do not assume each full clone is removable |
| Mutable `candidate` transaction copies | 21 | Preserve optimistic/checked transaction and conflict semantics |
| Device `d_snap` snapshots | 2 | Inspect `collect_devices` inputs before proposing a narrow DTO |

The new #99 change at `handle_sec_pick` is a proven safe case: the complete store clone existed only to feed `telemetry_tag_display_snapshot`; the current code builds the detached tag snapshot under a short read guard and releases the guard before label resolution. Other handlers use broader fields or mutate a candidate, so the same replacement cannot be applied mechanically.

### Branch and performance limits

- Current #91→#99 = 39/103, #96→#99 = 44/120, #90→#99 = 44/80 (ahead/behind). Parent-first reconciliation and combined-head CI remain required.
- No same-device A/B benchmark has been run. Structural reduction in cloned data is not a measured runtime speedup. No merge, release, package promotion, install, router/Core/service change or deployment occurred.



## 2026-12-04 19:30 UTC — PR #99 Light-build lint fix and adapter-boundary review

### Exact failure and correction

- PR #99 head `5ed0ab88fccfab8834033b8f42725e22b6c0b204`, run `47407906612`, passed formatting and failed Clippy in the Light feature build with `dead_code` for `telemetry_tag_display_snapshot` at `src/ubus_bridge.rs:9044`.
- A source scan showed this wrapper is consumed only by Telegram menu code in `src/tg_bot/menus.rs`; the underlying snapshot-map and resolver helpers have other UBUS call sites and must remain available.
- Commit `32f1d759fb2146004c9e9447049aac54cb45f1a4` adds `#[cfg(feature = "tg-bot")]` to the wrapper only. This matches the actual consumer feature and avoids a broad `allow(dead_code)`.
- The branch now points exactly to `32f1d75`. Push run `47408638981` reported ShellCheck/Packager SUCCESS and Frontend/Locale in progress; it is not the full PR qualification workflow. Full Rust Full/Light, tests, cross-target and ARM64 package evidence is still pending.

### Boundary observation

The current Telegram menu implementation calls snapshot and label-resolution helpers through `crate::ubus_bridge`. This removes the full-store clone, but creates a dependency from one adapter (Telegram) to another adapter (UBUS bridge). The pure projection and display-label resolution are shared application/domain operations, not intrinsically UBUS behavior. After the current parent graph is reconciled, evaluate moving only these pure helpers to the existing store/domain boundary (or a small shared telemetry module if that is demonstrably simpler). Do not add a new module or expand the current PR while exact-head qualification and parent reconciliation remain unresolved.

### Performance claim boundary

The change removes a full `RouterStoreData` clone in Telegram node selection and uses a narrow display snapshot. It still copies the fields required for display labels. No zero-copy or numeric runtime improvement is claimed; measure allocations, lock hold time, CPU and p50/p95 latency on the same target device before quantifying.

## 2026-12-04 19:29 UTC — CI progress correction for #99

Current exact head remains `32f1d759fb2146004c9e9447049aac54cb45f1a4`, run `47408638981`: ShellCheck/Packager PASS; Frontend/Locale PASS; Rust Check/Test/Pure-Rust Audit is running. Within the Rust job, `cargo fmt --all --check` has passed and Clippy is running; unit tests, cross-target checks and ARM64 package gate remain pending. The PR is still Draft and not qualified.

## 2026-12-04 19:33 UTC — PR #99 test progress

- Exact-head push run `47408638981` on `32f1d759fb2146004c9e9447049aac54cb45f1a4`: ShellCheck/Packager SUCCESS; Frontend/Locale SUCCESS; `cargo fmt --all --check` SUCCESS; Clippy SUCCESS; unit tests are running.
- Service-probe prerequisites, Pure-Rust musl dependency checks, MIPS32 atomic audit, musl cross-compilation and ARMv6/ARMv7 package build are still pending. The push run does not include the qualified ARM64 package job; no `pull_request` event run is visible for this head.
- Keep PR #99 Draft and do not claim qualification until the full required PR-event and package matrix completes.


## 2026-12-04 19:34 UTC — PR #99 target qualification progress

On exact branch head `32f1d759fb2146004c9e9447049aac54cb45f1a4`, push run `47408638981` now reports:

- ShellCheck/Packager: PASS
- Frontend/Locale: PASS
- `cargo fmt --all --check`: PASS
- Clippy Full/Light: PASS
- Unit tests: PASS
- Service-probe integration prerequisites: PASS
- Pure-Rust dependency audit on musl targets: PASS
- MIPS32 64-bit atomic compatibility: PASS
- musl cross-compilation: PASS
- Frontend artifact download: PASS
- ARMv6/ARMv7 package build: in progress

This is meaningful exact-head evidence after the Light-only dead-code correction, but it is not yet a completed package qualification. No ARM64 package job has been reported for this push run, and the branch still requires parent-first reconciliation plus combined-head CI. Keep #99 Draft.


## 2026-12-04 19:33 UTC — Telegram Observer adopts the tag-display-only snapshot boundary

### Source evidence

- The current #99 source head is `32f1d759fb2146004c9e9447049aac54cb45f1a4`.
- `src/ubus_bridge.rs` exposes `telemetry_tag_display_snapshot`, `build_telemetry_tag_display_map_from_snapshot` and `resolve_telemetry_tag_display_name_from_snapshot` for the Telegram feature.
- `TelemetryStoreSnapshot::from_store_for_tag_display` copies section IDs/labels and source/balancer association metadata, selected display fields, optional server labels, and an empty AdGuard inline-rule snapshot. It does not carry the full `RouterStoreData` or the inline-rule payload used by the ingestion path.
- `src/tg_bot.rs` uses that detached snapshot in both section-switch and Clash-switch observer paths. The map and resolver operate on the snapshot rather than the removed store-shaped helpers.
- The constructor is gated by `#[cfg(feature = "tg-bot")]`; `Cargo.toml` declares that feature and `src/main.rs` gates the Telegram module with the same feature.

### Integration failure and correction

- Exact-head run `47402215434` on `619fed312c6cdd62a82f7503ccca2692e3d3053c` failed compilation because five Telegram call sites still referenced removed `build_telemetry_tag_display_map(RouterStoreData)` and `resolve_telemetry_tag_display_name(...)` functions.
- The branch subsequently migrated those call sites to the typed snapshot API, applied rustfmt, and removed the remaining full-store clone in Telegram node selection.
- Commit `32f1d759fb2146004c9e9447049aac54cb45f1a4` adds the feature gate to avoid an unused snapshot constructor in builds without `tg-bot`.
- Exact-head run `47408638981`: ShellCheck/Packager and Frontend/Locale PASS; Rust unit tests are in progress. Cross-target and package qualification are not yet established.

### Architectural assessment

- This is a boundary correction, not a new abstraction: Telegram remains an adapter, and the shared telemetry/tag-resolution implementation stays in `ubus_bridge.rs`.
- The snapshot is detached and intentionally small, but it still copies the fields required for display-name resolution. Do not describe it as zero-copy.
- No new dependencies, Core changes, routing/DNS policy changes, configuration schema changes, router writes or deployment.
- No quantitative speedup is claimed. Same-device before/after allocation, RSS, CPU and latency measurements remain required before making a performance claim.

## 2026-12-04 19:34 UTC — PR #99 cross-target progress

- Exact-head push run `47408638981` on `32f1d759fb2146004c9e9447049aac54cb45f1a4`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit on musl targets and MIPS32 64-bit atomic compatibility all passed.
- The Rust job is currently running musl cross-compilation. Frontend asset download and ARMv6/ARMv7 release package build are pending. The push run has no qualified ARM64 package job and no `pull_request` event run was returned for this SHA.
- Keep #99 Draft and unqualified until the full required PR-event and artifact/package matrix completes.

## 2026-12-04 19:37 UTC — #99 exact-head package and integration map

- Exact PR #99 head `32f1d759fb2146004c9e9447049aac54cb45f1a4`, run `47408638981`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 atomic compatibility, musl cross-compilation and frontend artifact download all PASS. The real ARMv6/ARMv7 release package build is still running; no completed package artifact has been qualified and no ARM64 package job has been reported for this push run.
- The previous 19:34 note saying musl cross-compilation was running is superseded; it has since passed. Do not mark the PR fully qualified until package completion and the required parent/combined-head checks.
- Current changed-file overlap is explicit: #91 changes `src/adguard_hosts.rs` and `src/smart_detect.rs`; #96 changes `src/ai_doctor.rs`, `src/tg_bot.rs` and `src/tg_bot/tests.rs`; #99 changes `src/adguard_hosts.rs`, `src/store.rs`, `src/tg_bot.rs`, `src/tg_bot/menus.rs` and `src/ubus_bridge.rs`. Therefore #91/#99 overlap on AdGuard inputs and #96/#99 overlap on Telegram observer code. Resolve these exact overlaps after the qualified #90 base, parent-first, rather than copying whole files.
- Current ancestry comparisons remain #91→#99 = 39/103, #96→#99 = 44/120 and #90→#99 = 44/80 (ahead/behind). The branch is not ready to merge despite the green source-level checks.
- The Telegram menu scan found 54 explicit full-store clone sites: 31 read-only snapshots, 21 mutable transaction candidates and 2 device-view snapshots. Preserve the 21 checked transaction candidates; classify read-only handlers by field use and await boundaries before proposing more projections. A separate scan found 12 `state.live.read().await.clone()` sites; these are not included in the 54 store clones and require a distinct `LiveTelemetry` field-use and await-boundary audit.
- Telegram currently reaches the pure display snapshot through `ubus_bridge.rs`. Keep this as an internal shared helper for the current fix; after branch reconciliation, review the dependency boundary against the existing module graph before deciding whether moving the pure helper to a domain boundary is genuinely simpler. Do not add a new module pre-emptively.
- No same-device benchmark has been run; structural copy reduction is not a quantified speedup. No merge, release, package promotion, install, router/Tachyon Core/service change or deployment.


## 2026-12-04 19:37 UTC — qualification-branch CI trigger semantics

- Inspected `.github/workflows/ci.yml` at #99 head `32f1d759fb2146004c9e9447049aac54cb45f1a4`.
- The workflow's `push` trigger includes `qualification/product-upstream-*` branches. Its `pull_request` trigger is restricted to base branches `main`, `master`, `product` and `2.0`.
- PR #99 targets another qualification branch (#91), so absence of a `pull_request` event run is expected; it is not a missing CI trigger. Exact-head push run `47408638981` is the intended qualification workflow for this branch.
- The `product_arm64` job is explicitly gated on a push to a `qualification/product-upstream-*` ref and `needs: [rust, frontend, shellcheck]`. It is scheduled only after those prerequisites complete. At this checkpoint, formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 atomics, musl cross-compilation and frontend artifact download have passed; the Rust job is building/packaging ARMv6/ARMv7 binaries. The ARM64 job is pending behind that dependency chain, not absent.
- Do not require an artificial PR-event run for this branch. Require the exact-head push workflow to complete its dependent ARM64 package job and inspect its artifact/source provenance before calling the branch qualified.


## 2026-12-04 19:37 UTC — source-backed store/config dependency cycle and existing geo implementation

- Rechecked the Rust integration baseline `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`. Its `src/` tree has no `geo.rs`.
- In baseline `src/store.rs`, the only production `config_gen::` reference is `config_gen::detect_country_code(&tag)` at line 11168. The other references, `compile_core_config` at lines 14066 and 15708, are test code. `store.rs` imports `config_gen` at module scope, while `config_gen.rs` imports store domain types. This confirms one avoidable production dependency edge rather than a need to split the entire compiler.
- PR #89 already implements the minimal neutral boundary: `src/geo.rs` owns `detect_country_code` and `extract_flag_emoji_country_code`; `config_gen.rs` re-exports them to preserve existing call sites; `store.rs` calls `crate::geo::detect_country_code` and drops its production `config_gen` import. The module also replaces ASCII lowercase/uppercase temporary allocations with case-insensitive byte matching and a two-byte ISO lookup. Tests cover emoji precedence, Russian/English names, city aliases, standalone ISO tokens and mixed-case ASCII.
- Live branch refs: PR #48 head `c0cdf9043e2e9a23fead40bf3171898608cdf684`; PR #89 head `642e206b746e32834ab3239e346b2038c5b45d7a`. GitHub compare reports #89 is 17 commits ahead / 0 behind #48, and the diff from #48 head contains `src/geo.rs` plus four PO/POT timestamp files.
- Code-bearing run `47386686685` on SHA `dfb102d676b84223d794fddc1218b05ea220b2cf` passed all four jobs, including the ARM64 package job. The current #89 head differs from that tested SHA by one commit touching only the four PO/POT timestamp files. Treat the source-code tests as evidence for unchanged code, but do not claim a package artifact built from current head `642e206` until its source/artifact provenance is verified.
- Decision: reuse PR #89's `geo.rs` implementation to break the store/compiler cycle after the parser parent stack is qualified. Do not create a second country/geo module or cherry-pick duplicate code. No runtime source was changed in this audit.


### First low-risk follow-up candidate: `render_main_menu`

Source inspection of `src/tg_bot/menus.rs` at #99 head `32f1d759fb2146004c9e9447049aac54cb45f1a4` shows `render_main_menu` clones all of `RouterStoreData` and all of `LiveTelemetry`, but consumes only:

- Store: locale selection plus enabled/total counts for sections, outbound sources and servers.
- Live telemetry: `core_version`, `core_running`, `core_uptime_secs` and `active_connections`.

The handler performs no `await` after these reads. After parent-first branch reconciliation, this is the best first low-risk menu experiment: compute a small tuple of counts/locale under a short store read guard, then copy only the four live fields under a separate read guard; clone only the version string. Preserve the current sequential store-then-live read order and release both guards before `collect_host_info()` / CPU sampling. No new DTO, generic snapshot framework or dependency is required. Validate with exact-head CI and same-device before/after allocation, lock-duration and latency measurements; do not claim a numeric gain from source inspection alone.

## 2026-12-04 — narrow Telegram menu projections

### Change

Commit `3c3077310a57fc2d571273f340f3863244c788b1` changes only `src/tg_bot/menus.rs`:

1. Adds `InboundServerListEntry`, a narrow display DTO containing ID, enabled, trimmed label, protocol, listen port and client count.
2. Adds `OutboundSourceListEntry`, a narrow display DTO containing ID, enabled, trimmed name, source type, displayed node count and upload+download/total quota bytes.
3. Rewrites `render_servers_list` and `render_sources_list` to acquire the store read guard, calculate pagination/counts and copy only visible-page fields, then release the guard before rendering strings and Telegram keyboards.

### Semantics preserved

- Empty/whitespace labels still fall back to IDs.
- Source node count still prefers non-empty `cached_nodes`, otherwise `proxy_links`.
- Quota uses `saturating_add(upload, download)` and displays only when total bytes > 0.
- Enabled/total counts, page boundaries, callback payloads, button order and user-facing labels remain unchanged.
- No await occurs inside the read-guard scope. Mutation candidates and checked transaction semantics are untouched.
- The change structurally removes two full `RouterStoreData` clones and avoids copying nested source node/link/config data for list display. It does not establish a numeric runtime speedup.

### Verification

- Exact commit: `3c3077310a57fc2d571273f340f3863244c788b1`.
- Run `47410531338`: ShellCheck/Packager and Frontend/Locale passed; Rust Check/Test/Pure-Rust Audit was running at last inspection; ARM package qualification pending.
- The prior parent-head run `47408638981` passed all Rust formatting, Clippy, unit-test, service-probe, Pure-Rust dependency, MIPS32 and musl-target steps but was cancelled during ARM package build after the new commit. Do not count it as a complete pass for the new head.
- Source inventory in `src/tg_bot/menus.rs`: 52 remaining explicit full-store clones (29 read-only, 21 mutable candidate/transaction, 2 device snapshot), down from 54.

### Cleanup verification

- PR #82 deletes two files only: orphan `assets/readme/divider_stream.svg` and stale SFTP `fe-app-tachyon/.env.example`. Exact-head run `47390790507` is 4/4 PASS, including ARM64 package.
- PR #83 deletes only `tmp_msg.txt`; its requirement is represented in PR #103 code/tests. Keep the deletion coordinated.
- PR #103 head `78dd19b`, run `47398290924`: 4/4 PASS on exact head.

### Next safe candidates

Audit `render_parental_list` next: it displays only profile ID/enabled/label/device count/safe-search/DoH/quota fields, while `ParentalProfile` also owns device-IP and policy vectors. Consider a page-sized projection only after the current exact-head CI completes. Then inspect `render_sections_list`, where counts depend on referenced conditions and telemetry tag names; preserve deduplication semantics and avoid holding the lock across awaits. Do not bulk-replace the remaining 21 mutable candidates or the two device snapshots.



## 2026-12-04 19:44 UTC — Telegram list projection audit at #99 head 3c30773

- Verified #99 head `3c3077310a57fc2d571273f340f3863244c788b1`. Its commit changes only `src/tg_bot/menus.rs` and adds page-scoped `OutboundSourceListEntry` and `InboundServerListEntry` projections.
- `render_sources_list` now copies only ID, enabled state, trimmed name, source type, node count (`cached_nodes.len()` or `proxy_links.len()`), and quota counters for the visible page. It no longer clones the full `RouterStoreData`, which also contains subscription URLs, outbound JSON, cached proxy nodes, endpoint settings, credentials and other protocol configuration not used by this list.
- `render_servers_list` now copies only ID, enabled state, trimmed label, protocol, listen port and client count for the visible page. It no longer clones the full store or every server's client/configuration fields.
- Both projections are built under the existing read guard; the guard is released before formatting the Telegram response. Pagination, enabled/total counts, labels, node/client counts and quota display remain sourced from one consistent read snapshot.
- Direct call-site scan at this head: `src/tg_bot/menus.rs` has 52 `state.data.read().await.clone()` sites: 29 general read-only, 2 device-view snapshots, 21 mutable transaction candidates; it also has 12 `state.live.read().await.clone()` sites. The 21 transaction candidates remain intentional until checked-transaction semantics are redesigned. This is a static call-site inventory, not a runtime allocation measurement.
- Next read-only candidate: `render_parental_list` (line 4738 at this head). It only displays profile ID, enabled flag, label, device-IP count, daily quota/usage and SafeSearch/DoH flags, while the full profile/store contains additional policy and device vectors. Confirm the `parental` feature gate and exact output parity before considering a page-only projection. Do not touch it while #99 CI is active.
- Run `47410531338` on `3c30773`: ShellCheck/Packager and Frontend/Locale passed; rustfmt passed; Clippy was running at last inspection. Run `47408638981` on prior head `32f1d75` was cancelled after a newer push; do not count it as a complete pass. No ARM64 package result is available from the current push run.
- No numeric speedup is claimed; measure same-device allocations, RSS and lock wait/hold before claiming runtime benefit. No new dependency, Core change, router change, merge, package promotion or deployment.

## 2026-12-04 — exact-head CI progress refresh

Current #99 head remains `3c3077310a57fc2d571273f340f3863244c788b1`, run `47410531338`. ShellCheck/Packager and Frontend/Locale passed. In Rust Check/Test/Pure-Rust Audit, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit and MIPS32 atomic compatibility have passed. Musl cross-compilation target check is running; frontend artifact download and ARMv6/ARMv7 package qualification have not yet started/completed. Do not mark the exact head fully qualified until the remaining steps and package gate pass.


### Regression-test gap for page projections

- A source scan of `src/tg_bot/tests.rs` at commit `3c3077310a57fc2d571273f340f3863244c788b1` found no direct tests or references for `render_sources_list` / `render_servers_list`. The suite does cover adjacent FPTN import/server-count behavior, but that does not exercise the two new page DTO projections.
- The existing `dispatch_text_message` test route calls `menus::try_handle_menu`; `/sources` and `/servers` are already explicit menu routes. Add regression tests through this route rather than making the render functions public.
- Cover empty state and page boundaries, whitespace label fallback to IDs, source node-count selection (`cached_nodes` else `proxy_links`), saturating upload+download quota arithmetic, and server protocol/listen-port/client-count display. Use the existing test environment and no new dependency.
- Keep the 21 mutable checked-transaction clones untouched. Add these tests only after the current exact-head run `47410531338` finishes, then rerun the exact head before parent reconciliation.
\n\n## 2026-12-04 19:46 UTC — six device-flow LiveTelemetry clones\n\n### Source-backed findings\n\n- Source: `src/tg_bot/menus.rs` at commit `3c3077310a57fc2d571273f340f3863244c788b1`.\n- Exact scan finds 12 `state.live.read().await.clone()` sites in the module.\n- Six sites are in `render_devices_list`, `render_device_view`, `handle_dev_section`, `handle_dev_block`, `handle_dev_wol` and `handle_wol_command`. Each passes the full `LiveTelemetry` clone to `collect_devices`.\n- `collect_devices(d, live)` reads only `live.lan_devices`; if empty it calls `discover_lan_devices()`. It then overlays `d.device_registry` and `d.sections` metadata and sorts by IP. It does not read throughput history, logs, events, jobs, health journals, node latency maps, or core counters.\n- The safe narrow boundary is therefore to change the helper input from `&LiveTelemetry` to an owned `Vec<LanDevice>`. Each caller clones only `live.lan_devices` under the live read guard, drops the guard, then moves that vector into `collect_devices`. The helper moves the vector into its output path; if it is empty, it calls `discover_lan_devices()` only after the lock is released. Preserve registry overlay, duplicate-IP suppression, routed-section mapping and IP sort.\n- Do not call `collect_devices` while holding the live guard: its empty-list fallback performs host discovery and must remain outside the lock. The short critical section should only clone the LAN-device vector. In the two device mutation handlers, keep the full `RouterStoreData` candidate clone and checked commit/reload path; only narrow the independent live snapshot.\n\n### Remaining LiveTelemetry call-site groups\n\n- `render_main_menu`: `core_version`, `core_running`, `core_uptime_secs`, `active_connections` only.\n- `render_system_status`: core PID/RSS/running/version/uptime and traffic/session counters only; a scalar DTO is sufficient.\n- `render_section_view_no_core` and `render_section_view`: `render_section_view_inner` reads only `node_latencies_ms` for the active tag; the networked wrapper additionally needs `core_running` to decide whether to query Clash.\n- `render_section_nodes`: `core_running` only.\n- `render_source_view`: node latency lookups only.\n- Device group: `lan_devices` only, as described above.\n\n### Test and implementation gate\n\n- `src/tg_bot/tests.rs` contains 54 tests at this head but no dedicated `render_sources_list` or `render_servers_list` output-parity test. The new page DTOs preserve the inspected field/formatting semantics, but add focused projection tests before promotion.\n- For the device helper refactor, test both live-device and empty-live fallback paths, registry metadata override, routed-section assignment, duplicate-IP suppression and stable IP sorting. Keep tests independent of host `/proc`/router discovery by injecting or extracting the fallback boundary where practical.\n- Do not hold a Tokio read guard across network calls, filesystem probing or any `.await`. No new generic snapshot framework or dependency is justified.\n- No benchmark was run. Structural copy reduction is not a quantitative runtime gain.\n\n## 2026-12-04 19:46 UTC — #91 + #96 combined qualification stack\n\n- PR #104 was created as a bridge with head #96 and base #91; its synthetic merge commit was `253032fbdacc70ab12dbe6ed0c033445e6a90250`. It was closed as superseded after preserving that merge tree on branch `qualification/product-upstream-snapshot-stack-20261204`.\n- PR #105 tracks that combined branch against PR #90's base `b0d79e07132e3f937ca3cffb9f388db954648e53`. PR #105 is Draft, mergeable=true, synthetic PR merge SHA `a44839c1afaa51a0371f8edbf9d1fba16b136bf6`.\n- Combined push run `47411287623` on branch head `253032f`: ShellCheck/Packager SUCCESS; Frontend/Locale is uploading the generated frontend candidate; Rust and package gates are pending.\n- PR #99 current head `3c3077310a57fc2d571273f340f3863244c788b1`, run `47410531338`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy and unit tests PASS; musl cross-compilation in progress; package gates pending. Earlier run `47408638981` was cancelled after `3c30773` was pushed and must not be treated as a failed source test.\n- #99 remains 39/103 ahead/behind current #91, 44/120 against #96, and 44/80 against #90. Reconcile only after exact-head package CI and combined #105 stack CI finish.\n- No PR merged, release, package promotion, install, router/Core/service change or deployment.\n

## 2026-12-04 19:46 UTC — regression-test gap for page-only Telegram list projections

- Inspected the #99 head `3c3077310a57fc2d571273f340f3863244c788b1`. The two changed functions are `render_sources_list` and `render_servers_list` in `src/tg_bot/menus.rs`.
- A full scan of `src/tg_bot/tests.rs` found no references to either renderer, the `src_list`/`srv_list` callbacks, or the new `OutboundSourceListEntry`/`InboundServerListEntry` projection types. `src/tg_bot/menus.rs` has no local `#[cfg(test)]` module.
- The current Full/Light CI test pass therefore does not prove display-output parity for these two paths. This is a coverage gap, not evidence of a behavior regression.
- Before promotion, add callback-level tests through `handle_incoming_callback` using the existing `TempTestEnv` fixture. Cover name/label trimming and fallback-to-ID, enabled/total counts, source node count (cached nodes vs proxy links), saturating quota arithmetic and quota omission, server client counts, page boundaries and unchanged callback payloads. Keep the tests focused; do not expose private DTO types solely for testing.
- Do not add these tests while the current #99 exact-head CI is running. After it completes, add the tests in one small commit and rerun the exact-head qualification; then reconcile the branch against current parents.

## 2026-12-04 — ARM package gate progress

Run `47410531338` on exact head `3c3077310a57fc2d571273f340f3863244c788b1`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit, MIPS32 atomic check, musl cross-target check and frontend artifact download have all passed. Real ARMv6/ARMv7 release package build is running. Do not mark the exact head fully qualified until this final package step and the overall Rust job complete successfully.


## 2026-12-04 19:43 UTC — read-only Telegram menu optimization candidates

### Exact source and inventory

- Audited `src/tg_bot/menus.rs` at #99 head `3c3077310a57fc2d571273f340f3863244c788b1` (blob `1a37aa381b4a718aed1b8d1ba0c137c3a2dc81ef`).
- Remaining direct full-store clone sites: 52 total — 29 read-only snapshots, 21 mutable checked-transaction candidates, and 2 device-view snapshots.
- The previous coarse 16/21/17 split was a function-family heuristic; the current 29/21/2 classification is based on the actual clone expression shape (`let d = ...clone()`, `let mut candidate = ...clone()`, and `d_snap = Box::new(...clone())`). It is still an inventory, not proof every read-only clone is wasteful.

### Confirmed change in commit 3c30773

- `render_sources_list` now copies only the current page into `OutboundSourceListEntry`, plus locale/count scalars.
- `render_servers_list` now copies only the current page into `InboundServerListEntry`, plus locale/count scalars.
- Both functions release the store read guard before formatting Telegram output. The copied fields are the ones consumed by list rows and callback data.
- The change reduces full-store clone count by two (54 → 52). It does not establish a numeric runtime speedup.

### Further candidates and safe implementation constraints

- `render_main_menu`: needs locale, enabled/total counts for sections/sources/servers, and four live fields. Project scalars under short read guards; keep host-info and CPU probes outside locks.
- `render_system_status`: needs locale, three settings flags, and a bounded set of scalar LiveTelemetry fields. Do not clone the full telemetry rings/maps/devices.
- `render_guest_view`: needs a few booleans/scalars, mode string and two vector lengths; project those fields and release the guard before formatting.
- `render_schedules_list` and `render_parental_list`: copy only current-page row fields into small DTOs, not the full store.
- `render_section_modes` and `render_section_desyncs`: copy the selected section ID/name/mode or preset, and release the guard before the missing-section fallback `.await`.
- `render_section_conditions`: resolve linked conditions and copy only current-page row fields while holding a short read guard; preserve missing-reference filtering and reference order.
- `render_section_lists`: copy locale, section ID/name and the existing ordered/deduplicated active-list result; keep the catalog behavior unchanged.
- `render_sections_list`: build the tag-display-only snapshot and display map from a borrowed store reference; project page rows while the guard is held. Replace count-only `collect_section_domains(...).len()` / `collect_section_lists(...).len()` with borrowed-set counting so the count path avoids temporary `Vec<String>` allocations and retains trimmed, case-sensitive uniqueness.
- Never hold a store read guard across Telegram/Core/network awaits. Preserve the 21 checked mutation candidates and their transaction/conflict semantics. Keep the two device-view paths separate until `collect_devices` dependencies are mapped.
- Do not introduce a generic menu snapshot mirroring most of `RouterStoreData`; each projection should be local to the consumer and copy only fields used.

### Cleanup evidence and safety

- PR #82 deletes the orphan `assets/readme/divider_stream.svg` and stale `fe-app-tachyon/.env.example`; its exact-head run `47390790507` passed all four jobs including ARM64.
- The remaining `assets/readme/*.svg` files are referenced from the English and/or Russian README; generated frontend/LuCI files and mirrored locale catalogs are build/package inputs and must not be deleted as apparent duplicates.
- PR #83 deletes `tmp_msg.txt` from `main`; that file is absent from the current cleanup/optimization stack, so do not re-add or duplicate its deletion there.
- Local VPN archival inspection is blocked by `CURRENT_MANIFEST_HOLD`; the registered source root is still `CANDIDATE_ROOT_REVIEW_REQUIRED`. No local files were deleted, reset or cleaned.

### Current qualification

- Current #99 head `3c3077310a57fc2d571273f340f3863244c788b1`, run `47410531338`: ShellCheck/Packager and Frontend/Locale pass; Rust unit tests are running; cross-target and package gates are pending.
- Previous run `47408638981` was cancelled after the head advanced and cannot qualify the current commit.
- #99 remains diverged from #91/#96/#90 (40/103, 45/120, 45/80 ahead/behind). No merge, release, package promotion, install, router/Core/service change or deployment.


## 2026-12-04 — duplicate temporary integration branch

- A parallel temporary branch `qualification/product-upstream-integration-telegram-ai-doctor-stack-20261204` was created at `8658105f896159f52a796eeed359d7c2d3ecc04a` while assembling #91 + #96.
- Its merge commit `94c94edb85cf7c2d2183609f930c6aee283769e7` has the same source tree `a07899cf0d8d269846c2e8d1253721a15157c775` as the canonical combined stack now tracked by Draft PR #105; both have #91 and #96 as parents. The temporary branch differs only by a provenance manifest and a CI-trigger commit.
- Canonical integration work is tracked by `qualification/product-upstream-snapshot-stack-20261204` / PR #105. The duplicate branch has no PR and is not the branch to rebase or promote.
- It was left untouched rather than deleting a remote branch without explicit owner approval. If cleanup is approved, delete only the duplicate branch after confirming no workflow or collaborator depends on it.

 
## 2026-12-04 19:50 UTC — PR #106 page-projection implementation

### Source-level change
- Added `ParentalListEntry` for the eight values used by the parental-profile list. The projection clones only the ID and trimmed label for the six visible rows; device IPs are reduced to a count and the remaining fields are copied as scalars.
- `render_parental_list` now calculates locale, pagination, enabled/total counts and the detached page projection under one short read guard. String formatting and Telegram keyboard construction occur after guard release.
- The previous implementation cloned the entire `RouterStoreData`, including all profile policy/device vectors and unrelated configuration. The new implementation has no full-store clone on this read-only path.
- Parity requirements explicitly preserved: empty-state text; enabled/total counts; trimmed label/ID fallback; device count; quota display only when quota > 0; SafeSearch/DoH badges; page boundaries; callback payload `par_tog <id>`; navigation buttons.
- Added an async regression test with eight profiles. It checks summary counts, empty-label fallback, device/quota display, callback ID and two-page visibility. This test is source-added but not yet CI-verified.

### Branch and verification
- PR #106 head `a8240012d43b52f8d4465fd48c4faf32c369ebdb`, branch `perf/telegram-parental-list-projection-20261204`, based exactly on PR #99 head `3c3077310a57fc2d571273f340f3863244c788b1`. Keep stacked and Draft.
- At last inspection no workflow run was returned for #106. #99 run `47410531338` has passed all Rust source/test gates and is still building the ARMv6/ARMv7 package. Its prior-head run was cancelled after the new commit and must not be used as a pass for the new head.
- The change adds no dependency, store schema, API or Core behavior. It is an allocation/copy-scope reduction inferred from source, not a measured runtime speedup.

### Cleanup discipline
- PR #82's two-file cleanup remains the only separately verified orphan/stale-file cleanup with exact-head 4/4 CI PASS. PR #83's `tmp_msg.txt` removal stays coordinated with #103. Do not delete further assets or examples based solely on filename; require reference, packaging and runtime checks.


## 2026-12-04 19:54 UTC — second Telegram menu projection review

### Current head and evidence

- Source: `src/tg_bot/menus.rs` at #99 head `d07f715a17cdc7d3370bbc7f136144d4300256b9`, blob `5259abf7fa7b5accf1972d5e311b9eff80dfd954`.
- Exact-head CI run `47412547664`: ShellCheck/Packager passed; Frontend/Locale was running at inspection; Rust and package jobs were pending.
- The latest commit removes the full-store data clone from `render_main_menu`, `render_system_status`, `render_section_modes`, `render_section_desyncs`, `render_section_conditions`, `render_section_lists`, `render_source_delete_confirm` and `handle_ping_all`. It also removes the two full `LiveTelemetry` clones from main/system status.
- The remaining direct `state.data.read().await.clone()` inventory is 44 sites: 21 read-only snapshots, 21 mutable checked-transaction candidates and 2 device-view snapshots.

### Lock-scope review blocker

Four new projection blocks use this control flow:

`let data = state.data.read().await;`
`let Some(section) = data.sections.iter().find(...) else { return render_sections_list(...).await; };`

The fallback await is evaluated before the local read guard is dropped. A nested read can stall behind a queued writer while the outer read guard prevents that writer from proceeding. The safe pattern is:

- acquire the guard;
- return an `Option<owned snapshot>` from the block;
- let the guard drop;
- perform the async fallback outside the block.

Apply this to `render_section_modes`, `render_section_desyncs`, `render_section_conditions` and `render_section_lists`. Do not suppress the issue because Tokio's read guard is Send or because normal tests do not queue a writer.

### Further refinement

`render_section_conditions` currently maps every linked condition into owned tuples, then paginates. Preserve the current order and missing-reference filtering, but first collect borrowed references, paginate, and only then create owned DTOs for the visible page. This bounds allocation to `PER_PAGE` rows.

No code correction has been published by this documentation update. The branch is being updated concurrently; avoid racing another source commit or cancelling its CI. Preserve all checked mutation candidates and the two device snapshots.


## 2026-12-04 19:55 UTC — PR #106 CI trigger and test isolation review

### Automatic CI routing
- PR #106 head is `a8240012d43b52f8d4465fd48c4faf32c369ebdb`, branch `perf/telegram-parental-list-projection-20261204`; base is #99 head `3c3077310a57fc2d571273f340f3863244c788b1`.
- `.github/workflows/ci.yml` push branches include `main`, `master`, `2.0`, `product` and `qualification/product-upstream-*`; `perf/*` is not included.
- The `pull_request` trigger targets only `main`, `master`, `2.0` and `product`; PR #106's qualification-branch base is excluded. Therefore the empty check list is expected from the current workflow configuration, not a test failure.
- `workflow_dispatch` is enabled. Exact manual trigger: `gh workflow run CI --repo Joka-kun/tachyon --ref perf/telegram-parental-list-projection-20261204`. Alternatively, adopt the qualification branch naming/trigger policy consistently. Do not claim #106 qualified until the full workflow and target/package gates pass.

### Test isolation and projection review
- The source change in `render_parental_list` is a narrow page DTO: ID, enabled flag, trimmed label, device-IP count, quota values, SafeSearch and DoH flags. It avoids cloning the full `RouterStoreData` and nested device/policy vectors. The inspected field mapping preserves the previous rendering contract.
- The new local async test creates an `AppState` directly but does not acquire `crate::ubus_bridge::test_uci_snapshot_lock()`. The existing `TempTestEnv::new` acquires this shared lock before creating its state. Add the same owned guard to prevent concurrent test interference with UCI snapshot/cache tests.
- The test covers eight profiles, enabled/total counts, empty-label fallback, device/quota display, callback ID and two-page visibility. Add a whitespace-only label case to prove trimming, an empty-profile state, and an out-of-range page case; keep the test feature-gated with `parental`.
- No code change was made to PR #106 in this review. The branch remains Draft and stacked on #99; no merge or deployment.


## 2026-12-04 19:56 UTC — typed page projections and current clone inventory

- Current source head: #99 `14544270e49d58af00ac27882eb585cbca025860`.
- `InboundServerListEntry`, `OutboundSourceListEntry` and `ParentalProfileListEntry` now own their `From<&...>` projections and local display/quota formatting. This keeps projection logic beside its DTO and avoids duplicating field selection inside render functions.
- `render_parental_list` now snapshots only the current page, along with locale and enabled/total counts.
- Added projection tests for inbound server label fallback and fields, outbound source node/quota semantics including saturating traffic addition, and parental profile display/quota fields.
- Remaining direct full-store clones in `src/tg_bot/menus.rs`: 43 total — 20 read-only, 21 checked mutation candidates, 2 device snapshots.
- Commit `52e8594` corrected the four missing-section fallback paths by taking an `Option` snapshot under the read guard and awaiting the fallback only after the guard scope. This resolves the prior lock re-entrancy review blocker.
- Remaining refinement: `render_section_conditions` still maps all linked conditions into owned tuples before pagination. Collect borrowed references, paginate, and only then copy the current page into DTOs.
- Exact-head CI run `47413263277`: ShellCheck/Packager PASS; Frontend/Locale running at inspection; Rust and package gates pending. Earlier run `47412547664` failed at rustfmt; run `47413079113` was cancelled. No earlier result qualifies this head.

 
## 2026-12-04 19:58 UTC — cleanup audit evidence and section-page review

### Cleanup evidence
- Recursive Git tree at #99 head `3c3077310a57fc2d571273f340f3863244c788b1` contained 632 tracked blobs and was not truncated. Filename scan found no clear temporary, backup, swap or generated build-directory leftovers.
- `fe-app-tachyon/locales/tachyon.ru.po` and `luci-app-tachyon/po/ru/tachyon.po` share blob SHA `62fa290506067e40e88245b445f35ca1e82bcdc3`; the two POT files share blob SHA `f2ed1dad3e88579b48431d894901d4a64c0b3dfa`. This is intentional: `distribute-locales.js` generates the LuCI copies from FE locale sources, and CI runs locale actualization then stages both sides. Deleting a copy would violate the current source-generation/package contract.
- `copyToClipboard.ts` is absent from `src/helpers/index.ts`, but repository-wide direct-import absence is not established by the current search index. It remains a review candidate, not an authorized deletion.

### Concurrent branch collision and resolution
- A separately advancing parent commit `14544270e49d58af00ac27882eb585cbca025860` already implemented the parental-list page projection, tests and reusable `From<&T>` display/quota helpers for server/source rows. Our duplicate PRs #106/#108/#109 were closed without merge to avoid duplicating that work.
- The parent branch then advanced to `a3bc7f1a04c1a285ad9d4ce7c7a0d648fffdbd01` with a routing-section page projection and borrowed unique-value counters.

### Defect found in `render_sections_list`
- The new function already captures `tag_snapshot` inside the store read-lock scope and builds `tag_map` after the guard is released.
- Two stale lines from the old full-store implementation remain below the heading:
  `let tag_snapshot = crate::ubus_bridge::telemetry_tag_display_snapshot(&d);`
  `let tag_map = crate::ubus_bridge::build_telemetry_tag_display_map_from_snapshot(&tag_snapshot);`
- `d` no longer exists in that scope, and these lines duplicate the already-built values. Remove exactly these two stale lines; retain the captured `tag_snapshot` and `tag_map`.
- At last inspection run `47413538330` had ShellCheck/Packager PASS and Frontend/Locale still in progress. Avoid pushing into the parent while the active workflow is running unless needed to stop a confirmed blocker; re-fetch the latest head before patching.


## 2026-12-04 20:00 UTC — routing section list snapshot and exact-head review

- Current #99 source head: `83fe722cce05bd297f8c5ab108d457b53dfff235`.
- `render_sections_list` now projects only the visible page into `RoutingSectionListEntry`, copies the narrow tag-display snapshot under the store read guard, and builds the display map after releasing the guard.
- Count-only section list/domain display now uses borrowed `HashSet<&str>` helpers rather than allocating the full ordered `Vec<String>` results. Existing collectors remain for detail screens that need ordered values.
- Added tests asserting count parity against the existing collectors, including trimming, case-sensitive equality, direct values and condition-derived values.
- Remaining direct full-store clone inventory: 41 total (18 read-only, 21 checked mutation candidates, 2 device-view snapshots).
- Blocking review: latest commit removed the `tag_snapshot` / `tag_map` declarations from `render_section_nodes`, but active/node display calls still reference them. Restore the declarations or complete the replacement before compiling. PR #99 comment records this.
- Exact-head run `47413817238`: ShellCheck/Packager passed; Frontend/Locale was running; Rust and package checks pending.
- Earlier nested read-guard fallbacks were moved outside the lock scope in commit `52e8594`. `render_section_conditions` still allocates DTOs for all linked conditions before pagination; next improvement should copy only the current page.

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


## 2026-12-04 20:02 UTC — latest Telegram qualification head

- PR #99 head `6e42d8ace13ec452731fe065724dcb588e6eca5d`, run `47414241455`.
- Commit `6e42d8a` applies rustfmt corrections for the main-menu section count and section-mode marker expression. The exact current head must pass its own CI; the prior rustfmt failure and cancelled runs do not qualify it.
- `render_section_nodes` has its tag-display snapshot/map declarations restored after a transient intermediate commit removed them while leaving their call sites.
- Clone inventory remains 41 direct full-store clone sites: 18 read-only, 21 checked mutation candidates, 2 device-view snapshots.
- At inspection, ShellCheck/Packager passed, Frontend/Locale was running, and Rust/package checks were pending.

 
## 2026-12-04 20:02 UTC — correction of section-list transient defects

- Commit `84d54b314421598d936c71b82207e783fc54136a` removed the stale `&d` / duplicate tag-map lines from `render_sections_list`; current function now uses only the captured `tag_snapshot` and its derived map after the store guard is released.
- Commit `83fe722cce05bd297f8c5ab108d457b53dfff235` removed an old full-store tag-snapshot pair from `render_section_nodes`, but that function still resolves tags through `tag_map` and `tag_snapshot`. Commit `791fe8f2548281c9e22330c44c72465137d6119c` correctly restored those declarations from the existing detached `d` snapshot. Keep both functions distinct; do not remove the node-view declarations again.
- Commit `6e42d8ace13ec452731fe065724dcb588e6eca5d` is formatting-only.
- Current exact-head run `47414241455`: ShellCheck/Packager and Frontend/Locale PASS; Rust toolchain setup in progress. No Rust/test/package result yet.

### Next safe candidates
- `handle_fptn_shortcut`: replace full `RouterStoreData` clone with one short read snapshot of locale and optional FPTN section/source IDs; preserve section-first precedence.
- `prompt_section_input`: snapshot locale plus escaped section display label (or ID fallback).
- `prompt_source_fptn_input`: snapshot locale plus trimmed source name/ID fallback.
- `render_section_nodes`: replace full `LiveTelemetry` clone with a scalar `core_running` read and a page-sized vector of optional node latencies after pagination. The full store clone is still needed by `resolve_section_outbounds`/ `compile_core_config`; do not change that boundary without profiling and a focused config projection.
- Keep mutation candidate clones unchanged until concurrency-safe transaction handling is designed.


## 2026-12-04 20:03 UTC — parent stack and read-lock follow-up

### Exact-head qualification
- PR #99 head `6e42d8ace13ec452731fe065724dcb588e6eca5d`, push run `47414241455`: ShellCheck/Packager PASS; Frontend/Locale in progress at inspection; Rust, cross-target and package jobs pending. This run must complete on this exact SHA.
- PR #105 combined #91+#96 stack head `253032fbdacc70ab12dbe6ed0c033445e6a90250`, run `47411287623`: ShellCheck/Packager, Frontend/Locale and Rust Check/Test/Pure-Rust Audit all PASS; native ARM64 package job is building the package. Do not mark the stack fully qualified until artifact/provenance checks finish.
- #99 is 49 commits ahead / 144 behind #105 from common base `d38745b`. It must be reconciled onto the combined parent after package qualification; green sibling results do not qualify the combined head.

### Current menu inventory
- `src/tg_bot/menus.rs`: 41 explicit full `RouterStoreData` clone sites = 18 read-only, 21 checked mutation candidates and 2 device-view snapshots.
- `src/tg_bot/menus.rs`: 10 full `LiveTelemetry` clone sites.
- Preserve the 21 checked mutation candidates and two device transaction snapshots. They are not read-only copies.
- Next safe projections: page-bounded `render_server_clients`, page-bounded `render_section_conditions`, scalar-only `render_guest_view`, then a careful routing/latency split for `render_section_nodes`.

### Additional lock-lifetime review
- `diagnose_bot_connection` in `src/tg_bot.rs` currently holds `state.data.read()` while awaiting `core.has_spawned_child()`. Move the live/core probe before acquiring the data guard, then capture Telegram settings under a short read lock.
- `send_test_notification` and the Telegram polling loop currently acquire the live read lock while a data read guard is already held. Review and make lock acquisition order consistent (prefer separate short snapshots) to avoid nested lock-order coupling.
- Do not commit this follow-up while exact-head CI is active. Re-fetch the branch head before editing.

### Cleanup
- Complete recursive Git tree scan at the current branch family: 632 tracked blobs, no obvious temporary/backup/swap/build-output candidates. Existing cleanup stack contains the only two verified file removals; no new file deletion is justified.
- No merge, release, package promotion, install, router/Tachyon Core/service change or deployment. No numeric speedup claim without matched-device benchmarks.

## 2026-12-04 — rustfmt correction and renewed exact-head CI

- Source head is now `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`.
- Run `47414241455` on prior head `6e42d8a` failed at `cargo fmt --check` only. The log identified formatting differences in the newly added projection/count helpers; no Rust compile/test failure was reached in that run.
- Commits `41507eb` and `33e61a5` applied the rustfmt changes shown by the CI diff, including the remaining second borrowed-count `if let` and test-module spacing.
- New exact-head run `47414967746`: ShellCheck/Packager PASS; Frontend/Locale running at last inspection; Rust, cross-target and package gates pending. Do not treat the previous cancelled/format-failed runs as qualification.
- Parent-stack comparisons at this head: #91 → #99 = 51/103; #96 → #99 = 56/120; #90 → #99 = 56/80. Reconcile parent-first; no merge or promotion.


## 2026-12-04 20:06 UTC — repository cleanup inventory and broader clone audit

- Recursive tree at #99 head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`: 632 tracked blobs.
- A filename scan for temporary/backup/log/swap patterns found no `.tmp`, `.bak`, `.orig`, `.old`, `.log`, editor swap or `tmp_*` artifacts. The only `.txt` file is `requirements-docs.txt`; `.github/workflows/docs.yml` installs it with pip and runs strict MkDocs, so it is required.
- Remaining README SVGs are referenced from `README.md` and/or `README.en.md`. Generated frontend/LuCI bundles and mirrored PO/POT files are consumed by package/build workflows and are not safe deletion targets.
- Existing cleanups: #82 removes the orphan stream divider and stale SFTP example; #83 is the standalone root note deletion. Do not duplicate those deletions in the stacked optimization branch.
- Created Beads task `hl4252bdf-ngoc` to audit full-store clone hot paths outside Telegram menus. Initial candidates: `api.rs::run_route_trace`, selected read-only `dispatch_api` paths, `ubus_bridge.rs::try_fast_diag_and_ruleset`, `execute_pure_rust_tachyon_cli`, `handle_config_validate`, `build_show_config_payload`, `run_full_ubus_leak_check`; diagnostics report/AI Doctor/leak/FakeIP probes; `tg_bot.rs::observe_and_notify_events`; and read-only menus in `tg_bot/ops.rs`.
- Treat these as audit candidates, not proven waste. Preserve checked mutation candidates, rollback baselines and Core lifecycle snapshots. Do not create a generic snapshot framework or add dependencies.
- No additional source or repository files were deleted. Local cleanup remains blocked by `CURRENT_MANIFEST_HOLD` and unresolved canonical-root identity.


## 2026-12-04 20:06 UTC — exact package qualification and telemetry head

### PR #105 — parent stack
- Combined #91+#96 stack head `253032fbdacc70ab12dbe6ed0c033445e6a90250`, run `47411287623`: all four jobs passed.
- Rust Check/Test/Pure-Rust Audit passed Full/Light Clippy/tests, service-probe prerequisites, Pure-Rust dependency tree, MIPS32 atomic compatibility, musl cross-compilation and real ARMv6/ARMv7 package build.
- Native ARM64 package job passed exact-source checkout and identity checks, native aarch64 runner check, package build, APK/IPK equality with the source release binary, ELF AArch64/static validation (no INTERP), and SHA256SUMS.
- Qualified artifact ID `15883471864`, name `product-openwrt-aarch64-2.0.0-ci-253032fbdacc70ab12dbe6ed0c033445e6a90250`. The build-info binds source commit and tested source commit; artifact upload succeeded. Keep PR #105 Draft/unmerged; no package promotion or install.
- PR #99 remains divergent: 49 commits ahead / 144 behind #105 from common base `d38745b`. Rebase only after PR #99 exact-head CI/package passes, then rerun the combined matrix.

### PR #99 — current head
- Current exact head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, push run `47414967746`: ShellCheck/Packager PASS; Frontend/Locale running at inspection; Rust, cross-target and package gates pending.
- Previous run `47414241455` on `6e42d8a` failed only `cargo fmt --check`. Commit `41507eb` applied the formatter output for the page DTO and section-list helpers; commit `33e61a5` applied the remaining count-helper/test-module formatting.
- Earlier run results on stale/cancelled heads do not qualify `33e61a5`.
- Current clone inventory remains 41 full-store clones (18 read-only, 21 checked mutation candidates, 2 device-view snapshots) and 10 full LiveTelemetry clones.
- No new cleanup candidate; the 632-blob tree scan found no clear temporary/backup/build-output files. No new deletion.

 
## 2026-12-04 20:06 UTC — rustfmt retry receipt

- The rustfmt failure on run `47414241455` was confined to formatting in `src/tg_bot/menus.rs`: source quota expression, parental quota formatter, borrowed section-count loops, section-list tuple layout/tag-map line, schedule enabled-count chain and spacing between test modules.
- Commit `41507eb1037a75fd47a3829df2d2b1c1524ee735` applied most of the reported diff. Commit `33e61a5d2216928c8a23617a5a1142f6dcdb5e55` completed the remaining domain-count `if let` wrapping and removed the extra blank line.
- New exact-head run `47414967746` is the first run for the fully formatted head. ShellCheck/Packager PASS; Frontend/Locale still in progress at last inspection. Do not infer formatting pass until the Rust job reports it.
- PR #107's failure run used the previous base and stopped at the same rustfmt gate; no compiler/test evidence exists for that run.


## 2026-12-04 20:06 UTC — dependency-boundary port and current qualification graph

### PR #107 source change

- Branch: `qualification/product-upstream-store-boundaries-20261204`
- Current branch head: `8ba3e828738c57c55a919a41366c243086016fa3`
- Parent when built: PR #99 head `6e42d8ace13ec452731fe065724dcb588e6eca5d`
- Exact source diff: seven files — `.github/workflows/ci.yml`, `src/config_gen.rs`, `src/geo.rs`, `src/main.rs`, `src/platform.rs`, `src/store.rs`, `src/sync_primitives.rs`.

The branch reuses the already-reviewed pure `geo.rs` implementation from #89 and portable atomic implementation from #39, but ports them onto the current #99 optimization line. It does not duplicate country parsing or atomic logic:

- `store` calls `geo::detect_country_code` directly; `config_gen` re-exports its prior helper paths for existing callers/tests.
- `platform` uses `sync_primitives::PortableAtomicU64`; `store` re-exports `store::PortableAtomicU64` to preserve existing call sites.
- The MIPS32 guard is updated to permit the native 64-bit atomic only in the neutral primitive module.
- The ASCII country-name path avoids a lowercase allocation; regional-indicator parsing avoids a temporary `Vec<char>`; ISO token recognition avoids a per-token uppercase `String`. Unicode lowercasing remains for non-ASCII labels.

This removes the production `store -> config_gen` and `platform -> store` edges. No Cargo dependency or runtime service was added, and no end-to-end speedup is claimed without device benchmarks.

### CI evidence and correction

- PR #107 run `47412780567` failed at rustfmt on parent `tg_bot/menus.rs`; the reported diffs were in main-menu section counts and the section-mode marker, not in the seven changed boundary files.
- After rebasing onto PR #99 head `6e42d8a`, run `47414301496` again failed at rustfmt, this time on parent DTO formatting, borrowed section-count formatting and an extra blank line before tests. Clippy, tests and target gates were skipped.
- PR #99 has since advanced to `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`; commits `41507eb` and `33e61a5` apply the reported rustfmt output. PR #107 must be rebased to this latest parent and run again; the earlier failures do not qualify or disqualify the corrected source.
- PR #99 exact-head push run `47414967746` is currently running Frontend/Locale after ShellCheck/Packager passed. Rust and package gates have not yet started on this head.

### Combined parent stack

- PR #105 combines #91 and #96 on top of #90 at exact head `253032fbdacc70ab12dbe6ed0c033445e6a90250`.
- Exact push run `47411287623` completed 4/4 SUCCESS, including qualified ARM64 package provenance. PR #105 remains Draft/unmerged.
- PR #99 is still based on the #91 branch and remains divergent from the #105 combined stack. Next integration step is a draft merge-qualification of #99 onto #105; do not merge or promote until the combined tree receives its own exact-head CI.


## 2026-12-04 20:09 UTC — exact-head Clippy progress

- PR #99 head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746`.
- ShellCheck/Packager and Frontend/Locale completed successfully.
- Rust formatting passed; Clippy is running. Unit tests, service-probe, Pure-Rust/musl, MIPS and package steps remain pending.
- No performance claim or package qualification is made before the full run completes.

## 2026-12-04 20:10 UTC — cleanup and architecture audit

- Exact source tree scan at #99 head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`: 632 blobs, not truncated, zero empty files, no tracked `target/`, `node_modules/`, `dist/`, `build/`, `coverage/`, cache, backup, temp, editor swap or log artifacts. No safe deletion candidate was found.
- The only duplicate blob groups are the expected locale mirrors: `fe-app-tachyon/locales/tachyon.pot` and `luci-app-tachyon/po/templates/tachyon.pot`; `fe-app-tachyon/locales/tachyon.ru.po` and `luci-app-tachyon/po/ru/tachyon.po`. The distribution script and Node locale test enforce them; retain both copies.
- The Keenetic Entware Docker script is an intentional manual integration-test entry point. Generated LuCI JS/i18n bundles are package inputs and are not cleanup candidates.
- LuCI `main.js` is 2,188,676 bytes. `build-views.js` sets `minifyWhitespace: true`, `minifySyntax: false`, `minifyIdentifiers: false`. Evaluate syntax minification as a separate experiment using bundle size and LuCI runtime/load tests. Do not enable identifier minification without revising the `_tr` check and testing loader behavior.
- Largest source modules: `src/config_gen.rs` 1,473,417 bytes; `src/ubus_bridge.rs` 920,110; `src/store.rs` 655,146; `fe-app-tachyon/src/views/section.ts` 684,974. Avoid broad mechanical splitting. After #99 is integrated, move the pure telemetry-tag display projection helpers out of the UBUS adapter into an appropriate store/domain boundary to remove the Telegram-to-UBUS dependency.
- Current Telegram menu inventory at #99 head: 41 full `RouterStoreData` clones and 10 full `LiveTelemetry` clones. The remaining 21 mutation candidate clones stay until transaction/persistence invariants are traced; do not replace them with partial writes. The next safe targets are read-only source/server/device views and lightweight prompts.
- PR #105 combines #91+#96 on #90 at head `253032fbdacc70ab12dbe6ed0c033445e6a90250`; exact run `47411287623` passed 4/4 including native ARM64 package qualification. Draft/unmerged.
- PR #99 head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746`: ShellCheck/Packager and Frontend/Locale passed; Rust job is in progress at Clippy. Exact-head tests, cross-target and package gates must finish before rebase. PR #99 is 51 ahead / 144 behind #105 from common base `d38745b49600e9b88c718caaaae4d6425ba86c6a`.
- No benchmark was run; reduced clone count is structural evidence, not a measured runtime speedup. No file deletion, merge, release, package promotion, install, router/Core/service change or deployment.


## 2026-12-04 20:10 UTC — PR #107 rebased onto corrected telemetry parent

- PR #99 exact parent: `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`.
- PR #107 new head: `21e569c4ff789d5a5fef00e28df14fb91b6c169a`; its parent is now the exact #99 head above.
- New push run `47415696712` is active. Frontend/Locale and ShellCheck/Packager are running; Rust Full/Light, Clippy, tests, cross-target and package gates are pending.
- This rebase incorporates the rustfmt corrections committed to #99 after run `47414301496` failed at formatting on the older parent. No source changes were added to the seven-file boundary diff during the rebase.
- PR #107 remains Draft and mergeable. It is not yet qualified; wait for its own exact-head checks and then test it again on the final #105 + #99 combined stack.

 
## 2026-12-04 20:10 UTC — PR #110 narrow read projections

### Implementation
- handle_fptn_shortcut: under one short store read guard, copy locale and the first matching FPTN section ID; only if no section exists, copy the first matching source ID. This preserves the previous section-first selection order and avoids copying the rest of RouterStoreData.
- prompt_section_input: copy locale and escaped display label/ID fallback only.
- prompt_source_fptn_input: copy locale and trimmed source name/ID fallback only; pass the owned string by reference to HTML escaping.
- render_section_nodes: copy core_running as a scalar before the Clash API await; after node pagination, read only the visible page's optional latency values into a vector and zip them with the displayed tags. No lock is held across an await.
- Retain the full store snapshot in render_section_nodes for now: resolve_section_outbounds calls compile_core_config and consults outbound-source configuration. Narrowing that path requires a dedicated config projection and profiling, not an unsafe partial clone.

### Verification
- PR #110 head 0235f4d80acebfbbc0da23b1fba63b70fc44c35b; run 47415741780 was Frontend/Locale in progress and ShellCheck queued at last inspection. No Rust/test/package result yet.
- Source scan on this branch: 38 full-store clones and 9 full-live clones in menus.rs, down from parent head's 41/10. This count excludes non-clone copies and is not a benchmark.

## 2026-12-04 — exact-head Rust qualification progress

On current source head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746` now reports ShellCheck/Packager PASS, Frontend/Locale PASS, rustfmt PASS and Clippy PASS. Unit tests are still running; service-probe, Pure-Rust musl audit, MIPS32, musl cross-target and ARMv6/ARMv7 package steps are pending. The exact head is not yet fully qualified. Do not start another source push until this run finishes unless a correctness blocker is found; a new push cancels this qualification run.

## 2026-12-04 — unit and portability gates passed

Run `47414967746` on exact head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55` has now passed rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit and MIPS32 atomic compatibility. Musl cross-target verification is running. Frontend/Locale and ShellCheck/Packager are already PASS. Frontend artifact download and ARMv6/ARMv7 package build remain pending. Do not mark the head fully qualified until those final steps succeed.


## 2026-12-04 20:12 UTC — exact-head Rust check results

- PR #99 head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746`.
- ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit and MIPS32 atomic compatibility passed.
- musl cross-compilation is running. ARMv6/ARMv7 and ARM64 package qualification remain pending.
- This is not a full package qualification and does not justify merge/promotion yet.

 
## 2026-12-04 20:12 UTC — exact-head checks

- PR #99 run `47414967746`: rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit and MIPS32 atomic compatibility PASS. Cross-compilation and package gates are still running.
- PR #110 run `47415741780`: rustfmt PASS; Clippy in progress. This is the first Rust gate for the narrow read-snapshot patch; no test result yet.


## 2026-12-04 20:11 UTC — next safe Telegram read-path projections

Source inspection of PR #99 head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55` identified two high-confidence candidates:

1. `render_guest_view` clones all of `RouterStoreData` but displays only locale, guest-mode enabled/mode/isolation/admin flags, two device counts, bandwidth limit and daily time limit. A detached scalar/string DTO can preserve the rendered text and buttons without copying unrelated sections, servers, keys or subscription data.
2. `render_server_clients` clones all of `RouterStoreData`, including every `InboundClient` secret field (`uuid`, `password`, `wg_private_key`, etc.), but renders only the current page's ID/name/enabled/upload/download values plus the server label and total client count. A page-scoped DTO can avoid copying credentials and off-page client records. Preserve the current empty-name fallback (`name`, then `id`, then literal `client`), page numbering, quota formatting and toggle callback index semantics.

These are planned source changes, not yet committed. Keep them out of active CI run `47414967746`; implement only after that exact head completes, then rerun the full qualification workflow. This avoids cancelling the current unit/cross-target/package evidence.

## 2026-12-04 20:14 UTC — PR #105 artifact provenance and Telegram read snapshots

### Combined #91 + #96 stack

- PR #105 branch head `253032fbdacc70ab12dbe6ed0c033445e6a90250`; exact push run `47411287623` completed 4/4 SUCCESS, including `Qualified product ARM64 package`.
- Downloaded artifact ID `15883471864`: `product-openwrt-aarch64-2.0.0-ci-253032fbdacc70ab12dbe6ed0c033445e6a90250.zip`, 8,427,516 bytes.
- `build-info.txt` reports `QUALIFIED_FOR_OWNER_DEPLOYMENT`, version `2.0.0-ci`, edition `full`, architecture `aarch64-musl`, and both source/tested commit equal to `253032fbdacc70ab12dbe6ed0c033445e6a90250`.
- All entries in `SHA256SUMS` verified. APK and IPK both contain a 5,201,800-byte `/usr/bin/tachyon` binary. Their binary SHA-256 is identical and matches build-info: `ccddfde6667d04356c3a9662a947905f085ec8674dc2542212a8ed7db4148bf7`.
- ELF metadata reports ELF64, little-endian, Machine AArch64. Package metadata reports AArch64. This is artifact/source provenance evidence only; no install, promotion, release or deployment.

### Current PR #99 exact head

- Head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`; run `47414967746`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit on musl targets and MIPS32 atomic compatibility PASS. Musl cross-compilation is running; frontend artifact and ARMv6/ARMv7 package steps are pending.
- Static scan of `src/tg_bot/menus.rs` at this head: 41 full-store clones (20 read-only, 21 checked transaction/mutation paths) and 10 full LiveTelemetry clones. DTOs now cover source/server/parental/schedule lists, routing sections, main menu and system status.

### PR #110 — additional Telegram read snapshots

- Head `0235f4d80acebfbbc0da23b1fba63b70fc44c35b`, base #99 head `33e61a5`; compare 2 ahead / 0 behind. Run `47415741780`: ShellCheck/Packager and Frontend/Locale PASS; Rust Check/Test/Pure-Rust Audit is running Clippy.
- `handle_fptn_shortcut` now captures locale plus section/source IDs under a short read lock, preserving section-first precedence. `prompt_section_input` and `prompt_source_fptn_input` capture only locale and escaped labels.
- `render_section_nodes` no longer clones full LiveTelemetry. It captures `core_running` as a scalar and, after the Core request, snapshots only the visible page's node-latency values in page order. The full store snapshot is retained because `resolve_section_outbounds` compiles configuration and reads outbound-source data.
- Static scan at the PR #110 stacked head: 38 full-store clone sites and 9 full LiveTelemetry clones. This is a structural count, not a runtime benchmark.
- `src/tg_bot/tests.rs` has no direct FPTN shortcut or node-latency page-alignment tests. Add tests for section-first precedence, source fallback, missing-target locale text, visible-page latency alignment and missing-latency omission before promotion.

### PR #107 — neutral geo and synchronization boundaries

- Head `21e569c4ff789d5a5fef00e28df14fb91b6c169a`, base #99 head `33e61a5` (2/0). Run `47415696712`: ShellCheck/Packager and Frontend/Locale PASS; Rust setup/cache is in progress.
- `src/geo.rs` at PR #107 is exactly the same Git blob as PR #89: `2839bd11be225ce3c354ee17babe9c3da2abeba2`. This is a stack-specific port, not a duplicate implementation.
- `PortableAtomicU64` and the MIPS32 mutex fallback move to `src/sync_primitives.rs`; `store.rs` keeps a compatibility re-export and `platform.rs` imports the neutral module, removing `platform -> store` coupling.

### Integration order

- PR #105 is fully qualified but remains Draft/unmerged.
- PR #99 is 51 ahead / 144 behind #105 from common base `d38745b`. Rebase/port #99 onto #105 only after its current exact-head package gates pass.
- Rebase sibling PRs #107 and #110 onto the final #105+#99 head, then run combined Full/Light, cross-target and package CI. Do not treat their individual push runs as qualification of a later combined head.
- PRs #104, #106 and #108 were closed as superseded; no source changes were lost. No additional file deletion is justified.

 
## 2026-12-04 20:14 UTC — PR #99/#110 verification progress

- #99 run `47414967746`: rustfmt, Clippy, unit tests, service-probe, Pure-Rust dependency, MIPS32, musl cross-compilation and frontend artifact steps all PASS. The only remaining reported gate is ARMv6/ARMv7 package construction.
- #110 run `47415741780`: rustfmt and Clippy PASS; unit tests in progress. No target/package result yet.
- GitHub reports both PRs mergeable against their current bases; they remain Draft and must not be merged before parent-first reconciliation and exact-head package qualification.

 
## 2026-12-04 20:16 UTC — PR #110 qualification progress

- The narrow read-snapshot change passed rustfmt, Clippy and unit tests on exact head `0235f4d80acebfbbc0da23b1fba63b70fc44c35b`, as well as service-probe prerequisites, Pure-Rust musl dependency audit and MIPS32 atomic compatibility. Cross-compilation is in progress.
- Parent #99 has passed the same gates plus musl cross-compilation and frontend artifact download; ARMv6/ARMv7 release packaging remains in progress.

## 2026-12-04 20:16 UTC — package qualification progress

- PR #99 exact-head run `47414967746`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit, MIPS32 atomic compatibility, musl cross-compilation and frontend artifact download PASS. Real ARMv6/ARMv7 release package build is running.
- PR #107 exact-head run `47415696712`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe, Pure-Rust/musl and MIPS32 PASS; musl cross-compilation running.
- PR #110 exact-head run `47415741780`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe, Pure-Rust/musl and MIPS32 PASS; musl cross-compilation running.
- PR #105 combined #91+#96 run `47411287623` completed 4/4. Artifact ID `15883471864`; source/tested SHA `253032fbdacc70ab12dbe6ed0c033445e6a90250`; APK/IPK embedded binaries identical and match SHA-256 `ccddfde6667d04356c3a9662a947905f085ec8674dc2542212a8ed7db4148bf7`; all archive SHA256SUMS passed.
- No PR merged, package promoted, router install, service restart or deployment.

## 2026-12-04 20:16 UTC — verified PR #99 → #105 rebase map

A direct Git-tree blob comparison against common base `d38745b49600e9b88c718caaaae4d6425ba86c6a` refines the earlier changed-file overlap shorthand:

- `src/store.rs`: #99 and #105 already have the identical blob `26a612f03e3fb13d74c7854a53083a9706af947a`; no content conflict.
- `src/ubus_bridge.rs`: #105 blob `f7c4ba550e5a57cf0b84e0f27fb4b7deb32b933e`, #99 blob `967d70d4d9f8a027e4e696baac1a1fbe086796ba`; true semantic merge needed (intervening #90 UBUS changes + telemetry snapshot).
- `src/tg_bot.rs`: #105 blob `b30c2865906d582483b899e8fb032b89abb1c8e3`, #99 blob `533935775976cbbf59f03b8e7231e741b224f299`; true semantic merge needed (#96 observer/AI changes + #99 snapshot callers).
- `src/adguard_hosts.rs`: #105 is still at the common-base blob `fc10efbda3297cbcc3d8aeb9fb872c742cbe376e`; #99's detached-input blob `7cad0036565589961ab4e7e4bbcb591cb61348c5` is a clean patch on that base.
- `src/tg_bot/menus.rs`: #105 retains common-base blob `12681c7f6d5201a5945723b83b5a9beb2f3d94ce`; #99's projected menu blob `a77e19a57f0efeb6709c657fb56ebf201abc4d0a` is #99-only.
- `src/smart_detect.rs`: keep #105's newer blob; #99 carries the old common-base blob but does not modify this file.

The file-list intersection is not the same as a content conflict. Rebase only after #99 exact-head package gates pass; preserve #105's parent-stack files, apply the clean AdGuard patch, retain #99's menu/store work, and manually reconcile only UBUS and Telegram. Run combined exact-head CI before any promotion.

## 2026-12-04 20:18 UTC — remaining Telegram read-clone inventory

### Exact scan at #99 head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`

- `src/tg_bot/menus.rs`: 41 explicit `state.data.read().await.clone()` sites; 20 read-only and 21 mutable checked transaction candidates.
- Read-only sites: `handle_fptn_shortcut`, `render_section_view_no_core`, `render_section_view`, `render_section_nodes`, `prompt_section_input`, `prompt_source_fptn_input`, `render_source_view`, `handle_src_exit`, `render_server_view`, `handle_srv_uri`, `handle_srv_wg`, `handle_srv_sub`, `render_server_clients`, `render_devices_list`, `render_device_view`, `handle_dev_section`, `handle_dev_block`, `handle_dev_wol`, `handle_wol_command`, `render_guest_view`.
- Mutable candidates: `handle_sys_toggle`, `handle_sec_toggle`, `handle_sec_move`, `handle_sec_mode`, `handle_sec_desync`, `handle_sec_cond_toggle`, `handle_sec_list_toggle`, `handle_add_domain_prompt`, `handle_remove_domain_prompt`, `handle_add_ip_prompt`, `handle_update_fptn_prompt`, `handle_update_source_fptn_prompt`, `handle_src_toggle`, `handle_src_delete`, `handle_import_subscription_or_uri`, `handle_srv_toggle`, `handle_srv_create`, `handle_srv_client_toggle`, `handle_parental_toggle`, `handle_guest_toggle`, `handle_schedule_toggle`.
- LiveTelemetry full-clone sites: `render_section_view_no_core`, `render_section_view`, `render_section_nodes`, `render_source_view`, `render_devices_list`, `render_device_view`, `handle_dev_section`, `handle_dev_block`, `handle_dev_wol`, `handle_wol_command` (10 total).

### Current PR #110 delta

- PR #110 removes full-store copies from `handle_fptn_shortcut`, `prompt_section_input` and `prompt_source_fptn_input` (41→38) and removes the full LiveTelemetry clone from `render_section_nodes` (10→9). It does not yet change the six device flows.

### Next optimization order after #99/#105/#107/#110 CI passes

1. Extend PR #110 with the six device flows: change `collect_devices` to accept an owned `Vec<LanDevice>`, clone only `state.live.read().await.lan_devices` under the lock, drop the guard, then move the vector into the helper. Keep `discover_lan_devices()` fallback outside the lock. Preserve registry metadata overlay, duplicate-IP suppression, routed-section mapping and IP sort. Add deterministic fallback/overlay tests.
2. Narrow `render_source_view` to only the outbound-source metadata and node-latency values it displays; avoid copying all LiveTelemetry histories.
3. Build entity-specific projections for `render_server_view`, `render_server_clients`, `handle_srv_uri`, `handle_srv_wg`, `handle_srv_sub`, `handle_src_exit` and `render_guest_view`.
4. Review section views separately; retain only the store data needed by `resolve_section_outbounds` / `compile_core_config` until a measured projection can preserve behavior.
5. Keep all 21 mutation candidates on checked transactional snapshots until optimistic conflict/rollback semantics are proven with tests.

Do not add another sibling branch for these changes. Extend the existing PR #110 read-snapshot line after its current exact-head CI finishes, then rerun the complete qualification matrix.


## 2026-12-04 20:19 UTC — PR #107 portability and geo provenance audit

### Geo implementation provenance
- PR #107 `src/geo.rs` blob `2839bd11be225ce3c354ee17babe9c3da2abeba2` is byte-identical to `src/geo.rs` on PR #89 in this fork (`Joka-kun/tachyon`, head `642e206b746e32834ab3239e346b2038c5b45d7a`).
- Clarification: this is reuse of the project's own PR #89, not an external upstream implementation. The actual parent repository `Dushnilin/tachyon` default branch has no `src/geo.rs`; its PR #89 is an unrelated Reality/X25519MLKEM768 feature.
- Internal PR #89 remains Draft, based on `qualification/product-upstream-masque-module-20261204` (base `2f6194e9fb687caed05e97c09a578e4256c9219a`), 19/0 ahead/behind, with no check runs at inspection. PR #107 is based on #99. #89 and #107 share merge base `3820165767c77011d4fcd39957b8ed8322f09f80` and compare 96 ahead / 39 behind; they are not parent/child branches.
- PR #89 additionally contains a generated-frontend rerun guard in `.github/workflows/ci.yml` that PR #107 does not carry. Before closing #89 as superseded, evaluate and port that independent workflow fix if still needed. Do not merge both branches blindly; retain one canonical `geo.rs` owner.

### Portable synchronization boundary
- An intermediate PR #107 head referenced `portable_atomic::AtomicU64` without a direct Cargo dependency. Current head `21e569c4ff789d5a5fef00e28df14fb91b6c169a` supersedes that version with a standard-library `std::sync::Mutex<u64>` fallback in `src/sync_primitives.rs`; no new crate or Cargo.lock change is required.
- The fallback is used for store generation, last telemetry access timestamp and last disk mtime. These are low-frequency metadata operations, not per-packet counters, so the simple blocking fallback is reasonable. It is not lock-free; the fallback ignores the atomic `Ordering` argument, while the mutex provides stronger synchronization. Do not claim it is as fast as native atomics.
- Exact-head run `47415696712` passed formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit and the MIPS32 atomic source guard; musl cross-compilation is in progress. Target/package gates must still complete.
- The current fallback unit test exercises load/store/fetch_add sequentially and wrapping behavior. Add a multi-threaded increment test before promotion to prove no lost updates under contention; measure on representative MIPS32 hardware if this path becomes hot.

 
## 2026-12-04 20:20 UTC — server/guest projection implementation

### Projection boundaries
- `InboundServerViewSnapshot::from(&InboundServer)` captures only ID, enabled state, display label (trimmed with ID fallback), protocol, listen port, security (empty → `none`), public host, routing mode (empty → `rules`) and client count. It does not clone client vectors or protocol-specific secrets/settings.
- `InboundServerClientsPage::from_server` computes pagination while holding the store read guard and copies only the visible client slice into `InboundClientListEntry`. Each entry contains only normalized display name (name → ID → `client` fallback), enabled state and upload/download counters. Absolute row index remains `start + offset`, so callback payloads remain `srv_client_tog <server-id> <absolute-index>`.
- `GuestModeViewSnapshot::from(&GuestModeConfig)` copies only the fields rendered by the screen and uses `.len()` for guest/trusted device vectors; it does not clone either list or other guest policy collections.
- The three render functions release the read guard before string formatting and Telegram keyboard construction.
- Added regression tests for server view defaults, client name fallback/counters/page boundaries and guest-mode fields/counts. These are source-added but await exact-head CI.

### Branch and integration
- PR #113 head `287fb17123f77d80864b06725246cf11844997cc`, one-file diff in `src/tg_bot/menus.rs`, stacked on PR #110 head `0235f4d80acebfbbc0da23b1fba63b70fc44c35b`.
- Parent PR #99 advanced to `4a95c68a08b459d28dc03dc364eb5588f0173148` with a separate `src/tg_bot.rs` borrowed-store refactor. #110 and #113 still use base `33e61a5`; this parent drift must be reconciled before merging.
- PR #113 run `47417002551` was pending. PR #110 latest run `47416994005` had Frontend and Rust jobs cancelled with ShellCheck still running. PR #99 run `47417186039` had ShellCheck PASS and Frontend/Locale in progress.
- No new dependencies, store schema, APIs, transaction changes or file deletions. No numeric speedup claim without controlled benchmark data.


## 2026-12-04 20:18 UTC — PR #114: server and guest detail snapshots

PR #114 is stacked on PR #110, changing only `src/tg_bot/menus.rs`.

- `InboundServerViewEntry` contains only ID, enabled state, display label, protocol, port, security, public host, routing mode and client count. It does not carry inbound server passwords, Reality private keys or client records.
- `InboundServerClientListEntry` is built only for `clients[start..end]` and carries enabled state, normalized display label, upload bytes and download bytes. It does not carry client UUID, password, subscription ID, WireGuard public/private keys, client IP or expiry/quota metadata that the screen does not render.
- Toggle callbacks preserve the absolute client index `start + offset`, so the existing `srv_client_tog <server-id> <index>` handler contract remains unchanged.
- `GuestModeViewEntry` carries guest mode flags, mode string, device counts, bandwidth cap and daily time limit. It does not clone guest/trusted device MAC/IP vectors.
- Tests cover empty server label/security/routing defaults, client display-name → ID → literal fallback, traffic counters, and guest device counts/settings.
- Exact-head CI run `47417097960` is in progress: ShellCheck/Packager passed, Frontend/Locale running, Rust job not yet reported. No test/build pass is claimed until the exact head completes.

### Updated structural inventory

At PR #114 head `4a599ab593368a28cd9da892689399210631834f`, `menus.rs` contains 35 full `RouterStoreData` clones: 6 read-only/view paths and 29 transaction/mutation paths. It contains 9 full `LiveTelemetry` clones. Relative to PR #99's 41/10 baseline, the stacked #110+#114 changes remove 6 full-store clones and 1 full-live clone. This is not a benchmark and does not establish a p50/p95 latency or CPU/RSS improvement.

### Next bounded optimization

Six device-related paths still clone all `LiveTelemetry`, while `collect_devices` reads only `lan_devices`: `render_devices_list`, `render_device_view`, `handle_dev_section`, `handle_dev_block`, `handle_dev_wol` and `handle_wol_command`. Change the helper to accept a device slice and snapshot only `state.live.lan_devices`; keep discovery fallback outside the live read lock. Mutation handlers may retain their full `RouterStoreData` transaction candidates. Do not combine this with the more complex `render_device_view` store projection until its section/routing dependencies are separately tested.

### CI state correction

- PR #110 run `47415741780` remains at the ARMv6/ARMv7 package step; a later run `47416994005` has its Rust job cancelled and is not qualification evidence.
- PR #99 run `47414967746` was cancelled during package qualification. Earlier notes describing it as still running are superseded; no package pass is claimed.
- PR #105 run `47411287623` remains the verified 4/4 combined stack with native ARM64 artifact checks.

## 2026-12-04 20:23 UTC — observer lock scope, CI failure analysis, and cleanup review

- `observe_and_notify_events` previously cloned the entire `RouterStoreData` and `LiveTelemetry` every poll. The new implementation borrows both stores under read guards and performs synchronous diff/notification work against references. It copies only bounded observer-owned keys/maps and certificate path strings needed beyond the lock scope. Both guards are dropped before `core.clash_request(...).await` and `check_cert_expiring_soon(...).await`. This removes two full-state deep clones without changing the observer's event classification helpers.
- CI run `47417186039` showed only a rustfmt diff in two Smart Detect `format!` calls; the workflow stopped before Clippy/tests. Those lines were formatted in `843db564`. Exact-head run `47417682321` is still running; do not infer compile/test success from the previous run.
- The helper tests in `src/tg_bot/tests.rs` continue to cover section and Clash switch notification deduplication, event restart/crash cooldowns, and honeypot/event observer behavior. Exact-head test confirmation remains pending.
- #80/#82 are cleanup-only stacked PRs with 4/4 CI PASS. #82's deleted `.env.example` was an obsolete SFTP deployment template; the repo has no corresponding deployment consumer. #83's `tmp_msg.txt` describes a diagnostics behavior already represented by #103's code/tests, but the cleanup is held until #103 is validated.
- #99's complete tree scan found 632 tracked blobs, no empty files, no build outputs or transient artifacts. Duplicate PO/POT locale catalogs are required mirrors, not dead files. Do not delete generated LuCI assets or locale copies.
- No runtime benchmark has been run. No measured latency/RSS improvement is claimed; only the removal of two full deep-clone operations is established.


## 2026-12-04 20:23 UTC — Telegram observer outbox I/O under read locks

- Reviewed PR #99 head `843db5642cf08cb5ac382603189f90434ea46dba`. `observe_and_notify_events` now holds `state.data.read()` and `state.live.read()` while running observer diff logic. Although no `await` occurs inside the main scope, it calls `notify_if_enabled` repeatedly before releasing the guards.
- `notify_if_enabled` is not a pure policy check: it calls `queue_or_send_notification`, which calls `queue_plain_outbox_notice_in`; that performs synchronous `create_dir_all`, `read_dir`, `read_to_string`, `write` and outbox-limit enforcement. This can block store writers while both read guards are held. The same issue exists in the post-Clash and certificate notification branches, which reacquire `state.data.read()` and call `notify_if_enabled` before dropping it.
- Required correction before promotion: split the pure policy decision from the side effect. Add a helper that returns `Option<String>` after `should_emit_notification_at`; collect allowed messages under the read guard; release the guard; then call `queue_or_send_notification`. Apply this to event, Clash and certificate notices, preserving message order and deduplication.
- The lock-order scan found data→live nested acquisitions in the observer and existing status paths; no reverse live→data simultaneous acquisition was found in the inspected files. Keep the order consistent and avoid adding awaits or filesystem work inside either guard.
- Current exact-head run `47417682321` on `843db564`: ShellCheck and Frontend PASS; rustfmt PASS; Clippy is running. Do not interrupt this run for the notification refactor unless the owner explicitly prioritizes the lock-scope fix over preserving the current CI result.


## 2026-12-04 20:24 UTC — PR #117: owned LAN device snapshots

PR #117 is stacked on PR #114 and changes only the Telegram menu source.

- `collect_devices` accepts `Vec<LanDevice>` by value. For a non-empty snapshot it moves the vector into its working set instead of cloning it again; for an empty snapshot it retains the existing host-discovery fallback.
- Six call sites now take `state.live.read().await.lan_devices.clone()` and release the lock before registry overlay, route resolution, sorting, host discovery, formatting or Core actions.
- The six paths are `render_devices_list`, `render_device_view`, `handle_dev_section`, `handle_dev_block`, `handle_dev_wol` and `handle_wol_command`.
- The helper still merges registry-only devices, overlays custom names/MAC/static-lease flags, derives routed section IDs and sorts by IP. Regression coverage asserts these behaviors.
- This replaces six whole-`LiveTelemetry` clones with one vector clone per flow and removes the second LAN-device vector clone that the old helper performed after receiving the full live snapshot.

At PR #117 head `21cff7a801dc557d0522425a5b85d03094098f6a`, source inventory is 35 full-store clones (6 read-only/view, 29 mutation/transaction) and 3 full-live clones. The remaining full-live reads are in `render_section_view_no_core`, `render_section_view` and `render_source_view`. The two section wrappers need only node latency lookup (plus `core_running` in the Core-backed wrapper); source view needs only latencies for the visible node page. A follow-up should snapshot those exact values, not the entire telemetry struct.

### Exact-head CI

- PR #114 run `47417716239`: ShellCheck/Packager and Frontend/Locale PASS; rustfmt and Clippy PASS; unit tests are in progress. The previous run `47417097960` failed rustfmt only; its diff was fixed in commit `57d21da5f11592583ebcda968d0bb4c0bcb07b08`.
- PR #117 run `47418085020`: ShellCheck/Packager PASS; Frontend/Locale is running; Rust job pending.
- PR #110 run `47415741780` is still building real ARMv6/ARMv7 release packages. No completed package result is claimed.
- PR #99 run `47414967746` was cancelled during package qualification. Earlier package-in-progress notes are superseded; no package pass is claimed.


## 2026-12-04 23:24 UTC — bounded menu projection follow-up

- Audited #99 source head `843db5642cf08cb5ac382603189f90434ea46dba`.
- `render_guest_view` clones the full store but consumes only locale, guest mode booleans, mode label, two vector lengths and speed/time limits. A narrow scalar/string/length projection can replace it.
- `render_section_conditions` currently resolves all referenced conditions and creates owned tuples for every linked row before pagination. A borrowed-reference list can be paginated under the read guard, then only the visible page copied into DTOs before the guard drops. Preserve reference order, missing-reference filtering and duplicates.
- `render_server_view` needs only locale plus selected server display fields. `render_server_clients` needs selected server label/count and page-only client fields. Both should return an owned optional snapshot from a short guard scope and do missing-server fallback after the guard drops.
- Current direct full-store clone inventory remains 41: 18 read-only, 21 checked mutation candidates, 2 device-view snapshots.
- Exact-head run `47417682321`: ShellCheck/Packager, Frontend/Locale and rustfmt passed; Clippy is running; tests and target/package gates pending.
- No source commit was made during the active workflow. PR #99 remains Draft.


## 2026-12-04 20:24 UTC — review gates for Telegram observer borrowing

- Review comment `7423206552` was posted on PR #99 against observer commit `4a95c68` (format-only follow-up `843db564` does not change the reviewed logic).
- Certificate path collection checks `obs.warned_cert_paths` before any candidate is inserted. When multiple enabled TLS servers share a path, the same path can be queued more than once; later `insert` suppresses duplicate notifications but `check_cert_expiring_soon()` still repeats filesystem/OpenSSL work. Deduplicate candidates in first-seen order before leaving the store snapshot.
- The observer now holds both `state.data` and `state.live` read guards during synchronous O(n) event/parental/subscription aggregation and notification formatting. Network/filesystem awaits are correctly outside the guards, but compare read-lock wait/hold against the prior clone-based implementation on a representative large store. If hold time regresses, replace borrowed full-store processing with a narrow owned observer snapshot.
- After the asynchronous Clash API request, `collect_clash_node_switch_notifications_at()` uses a fresh store guard while `store_switched_sections` came from the earlier snapshot. Verify that mixing generations is intentional; otherwise carry the small section metadata required for notification rendering across the await.
- Current exact-head run `47417682321` is on `843db564`; ShellCheck/Packager, Frontend/Locale and rustfmt have passed; Clippy is running, with tests and package gates pending. No promotion until this exact head completes.

## 2026-12-04 20:27 UTC — guest and server-client view projections

- Current #99 head `2fc11eedcfbb4da488370a25e4b27afbdcab9a77`.
- `GuestModeViewSnapshot` captures only locale, enabled/mode, LAN/admin booleans, guest/trusted device counts and speed/time limits. `render_guest_view` no longer clones all of `RouterStoreData`.
- `ServerClientsViewSnapshot` copies server ID/label/count, pagination metadata and only the visible client DTOs. `ServerClientListEntry` retains absolute indexes so callback payloads still target the original client index.
- Added tests for requested-page-only projection, stable indexes, display-name fallback, enable state and traffic counters; guest projection fields also have a focused test.
- Remaining direct full-store clones in menus: 39 (16 read-only, 21 checked mutation candidates, 2 device-view snapshots).
- Exact-head run `47418526213`: ShellCheck/Packager passed; Frontend/Locale was running; Rust and target/package gates pending. Run `47417682321` was cancelled when this commit landed.
- Next bounded optimization: `render_section_conditions` currently materializes all linked rows before pagination; retain ordered/missing-reference semantics but copy only current-page DTOs. Then inspect selected-server projection in `render_server_view`.


## 2026-12-04 20:28 UTC — latest formatting-only commit

- #99 head `651d99343cb7e4f0ab8aaa89c4ef870a20d01087`.
- Formatting-only changes correct the escaped multiline guest-view string and normalize test module spacing.
- Exact-head run `47418764722`: ShellCheck/Packager passed; Frontend/Locale was running; Rust and package checks pending.
- Run `47418526213` was cancelled after this commit, so its status cannot qualify the current head.
- Clone inventory remains 39 = 16 read-only, 21 checked mutation candidates, 2 device snapshots.


## 2026-12-04 20:29 UTC — observer borrow review details

- Review comment `7423206552` on PR #99 identifies three gates for `observe_and_notify_events`: (1) multiple TLS servers sharing a certificate path can enqueue duplicate probes because `warned_cert_paths` is checked before any insertion; deduplicate in first-seen order; (2) both store read guards are held during synchronous O(n) observer aggregation, so compare read-lock wait/hold against the prior deep-clone path; (3) after the async Clash request, notification calculation uses a fresh store while the section-switch set came from an earlier snapshot—preserve a single generation or document intentional re-resolution.
- This is not a request to reverse the lock order: the established order is `data → live`. Move slow CoreManager/network/filesystem work outside guards while preserving that order.
 
## 2026-12-04 20:28 UTC — CI correction and duplicate implementation review

- PR #113 was closed without merge because it duplicated #116. #116 is currently the preferred server/guest projection implementation: it retains raw server fields and provides explicit display-name/security/routing/mode fallback methods, while the page projection stores absolute client indexes and only page fields. Its guest snapshot is currently unconditionally typed against GuestModeConfig; check feature matrix if standalone `tg-bot` without `parental` is a supported build.
- PR #116 run `47418321635` failed only at rustfmt: combine the trailing store imports on one line, remove the extra blank line before `detail_view_projection_tests`, and expand the inline client-name fallback conditional. Commit `9716560352ed9af1c7847ce469727a7525f85ebc` applies these corrections. Run `47418875637` is the new exact-head check.
- PR #117 run `47418085020` failed only at rustfmt in `device_collection_snapshot_tests` (extra blank line and long `assert_eq!` expression). Commit `94303009e65683bd4bf0a8df7fe51c367f1ba881` applies the formatting corrections; run `47418773116` is active.
- Alternative branch `f0de12acabd7953f78b49b211a0395d6abb4f92a` (parent `0235f4d`) adds a broader `DeviceMenuSnapshot`: it projects device registry metadata and section routing/exclusion fields, uses a `HashSet` for known IP membership, and avoids full-store/live clones on render/WoL paths. This is more comprehensive than PR #117's current live-device-vector-only change, but it copies the whole compact registry and section projections; review memory/copy trade-offs before selecting it.
- Parent #99 has advanced again to `5aac0948f1155deae4194478d72b1605d38ac386`; run `47418986875` is queued. All child branches remain based on `33e61a5`; reconcile the base after #99 passes its current exact-head gates.

 
## 2026-12-04 20:31 UTC — deduplicated parent changes

- `2fc11ee` already projects server-client rows for the current page and guest Wi-Fi view scalars/counts; do not duplicate these changes in a new branch.
- `5aac094` implements `BotNotificationPolicy`, accumulates pending notifications under read guards and writes to the outbox only after guards are dropped. It also reuses one policy snapshot for the post-Clash and certificate notifications, preserving per-poll consistency. `05e2a62` adds parity tests comparing the snapshot policy with `should_emit_notification_at`.
- Our PR #121 was closed without merge as a duplicate; parent implementation is the source of truth.
- PR #110 remains useful but stale-base: exact-head run `47415741780` passed all 4 jobs on head `0235f4d`, including ARM package. Its base was `33e61a5`; current parent #99 is `05e2a62`. Rebase and rerun combined-head CI before integration.

 
## 2026-12-04 20:32 UTC — clipboard helper deletion evidence

- `fe-app-tachyon/src/helpers/copyToClipboard.ts` contained a single exported function using a temporary textarea and `document.execCommand('copy')`, with `showToast` feedback. It was not re-exported by `src/helpers/index.ts`.
- Repository-wide GitHub code search for `copyToClipboard`, `copyToClipboard.ts` and `copy-to-clipboard` returned no results. The helper is therefore treated as an orphan, not a feature requiring replacement.
- Draft PR #122 deletes the 16-line helper only. It must pass frontend lint, tests and build on the final parent head before promotion.
- Parent PR #99 has advanced to `05e2a62ca586731a0f6aaffe2d03c32cb8190e5e`; #122 was branched from `5aac094`, so its base is behind. Rebase before merge; do not treat the initial push as final qualification.


## 2026-12-04 20:32 UTC — observer notification outbox review

- Current PR #99 head `05e2a62ca586731a0f6aaffe2d03c32cb8190e5e`.
- Observer event processing now borrows `RouterStoreData` and `LiveTelemetry` under short read guards, builds a pending notification vector, releases both guards, then performs outbox writes/wakeups. Clash API and certificate filesystem probes remain outside those guard scopes.
- `BotNotificationPolicy` is an owned projection of the Telegram notification flags and quiet-hours settings; its `should_emit_at` currently duplicates the existing `should_emit_notification_at` rules.
- A table-style parity test was added to the existing quiet-hours test. It currently checks representative server_switch/failover/auto_update/restart/wan/crash/dns_leak cases, including critical WAN and daytime behavior. Review requested coverage for subscription/parental/cert/honeypot/smart_detect, disabled bot/flag, empty text, quiet-hours-disabled and unknown kinds.
- Semantic review point: Clash/certificate notifications now reuse the locale and notification-policy snapshot captured before their awaits. The previous implementation re-read the current store after those awaits. Prefer recapturing policy + locale under a short read guard after each await, then dropping the guard before enqueueing, unless poll-start snapshot semantics are intentional and explicitly tested.
- Current exact-head run `47419277697`: ShellCheck/Packager passed; Frontend/Locale was running; Rust and target/package gates pending.
- Telegram menu full-store clone inventory remains 39 (16 read-only, 21 checked mutation candidates, 2 device snapshots).

 
## 2026-12-04 20:34 UTC — cleanup branch CI trigger correction

- CI workflow `.github/workflows/ci.yml` runs on pushes to `qualification/product-upstream-*`; `pull_request` events only target `main`, `master`, `2.0` and `product`. The original PR #122 branch prefix `cleanup/*` therefore did not trigger the qualification workflow.
- Recreated the same one-file deletion on `qualification/product-upstream-remove-orphan-copy-helper-20261204` and opened PR #124. No additional code changes.
- Exact-head run `47419623916`: ShellCheck PASS, Frontend/Locale in progress. Parent #99 advanced to `14ed4b2` during the retry, so rebase PR #124 before merge and rerun full CI on the final base.


## 2026-12-04 20:32 UTC — PR #110 artifact verification

PR #110 head `0235f4d80acebfbbc0da23b1fba63b70fc44c35b` completed run `47415741780` with 4/4 jobs passing. The exact head is the combined #99+#110 stack, so it supersedes the cancelled #99 package run.

Artifact `15886160011` was downloaded and inspected:

- `build-info.txt`: `status=QUALIFIED_FOR_OWNER_DEPLOYMENT`, `edition=full`, `architecture=aarch64-musl`, and `source_commit=tested_source_commit=0235f4d80acebfbbc0da23b1fba63b70fc44c35b`.
- All six entries in `SHA256SUMS` verify.
- APK and IPK each contain `usr/bin/tachyon` of 5,167,784 bytes, SHA-256 `4fa1653a2519be36fa861c0456bf0af99913483f23001bec512b9ee94e6ebd8d`; the extracted binaries are byte-identical.
- ELF report: ELF64, little-endian, AArch64.
- Artifact inspection did not install, execute or deploy the package.

## 2026-12-04 20:32 UTC — PR #120: remove remaining full LiveTelemetry clones from read views

PR #120 head `437ea2d3c61aeaeb31b30088954af0cbb75c1945` is rebased onto PR #117 head `94303009e65683bd4bf0a8df7fe51c367f1ba881`.

- `render_section_view_no_core` snapshots only `node_latencies_ms`.
- `render_section_view` snapshots `core_running` plus `node_latencies_ms`; Core request timing and the existing request path are unchanged.
- `render_source_view` snapshots only the latency values corresponding to the visible node page.
- A shared helper preserves tag order and missing-latency behavior; a unit test covers ordered `Some/None` results.
- The menu module no longer imports `LiveTelemetry`; source inventory at #120 head has zero full `state.live.read().await.clone()` sites in `menus.rs`.

CI:
- #114 run `47417716239`: all checks through musl cross-compilation passed; real ARMv6/ARMv7 package build is running.
- #117 run `47418773116`: ShellCheck and Frontend passed; Rust job is in musl cross-compilation checks.
- #120 run `47419354539`: ShellCheck passed; Frontend running; Rust pending.

 
## 2026-12-04 20:35 UTC — isolated node latency projection

- Parent #99 commit `14ed4b` already contains the FPTN shortcut/prompt narrow snapshots and `ServerDetailViewSnapshot`; do not reapply those.
- PR #127 extracts only the remaining unique part: `snapshot_node_latencies(live, tags)` returns a vector aligned with the visible tag slice, preserving missing entries as `None`. `render_section_nodes` reads `core_running` before the Clash request, then acquires a short live read guard after pagination to copy visible-page latency values.
- The full store snapshot remains necessary for `resolve_section_outbounds`/ `compile_core_config`; this PR does not change it.
- Regression test verifies order and missing latency values. Exact-head run `47419891204`: ShellCheck PASS, Frontend in progress, Rust pending.

 
## 2026-12-04 20:36 UTC — false-positive orphan detection

- The attempted deletion of `fe-app-tachyon/src/helpers/copyToClipboard.ts` was invalid. Frontend CI failed with `ERR_MODULE_NOT_FOUND` and exposed two direct imports:
  - `fe-app-tachyon/src/partials/modal/renderModal.ts`
  - `fe-app-tachyon/src/tachyon/tabs/dashboard/initController.ts`
- The helper is intentionally absent from `src/helpers/index.ts` but imported directly by these consumers. GitHub code search returned no matches despite the imports; therefore code-search absence is not sufficient proof of orphan status.
- PR #124 was closed without merge. The default/base branch file remains untouched.
- Future deletion gate: verify direct/static/dynamic imports, glob-based loading, package/build scripts, generated manifests and tests. Prefer the actual compiler/bundler import graph over filename or barrel heuristics.


## 2026-12-04 20:36 UTC — validation follow-up

The first PR #120 Rust run `47419354539` caught a compile-time type mismatch: `LiveTelemetry.node_latencies_ms` is `HashMap<String, u32>`, not `HashMap<String, u64>`. Both the section-view map parameter and shared page-snapshot helper now use `u32` in commit `206bf2a4d5e198a3f6574ed48fe00fdf078ec126`. No cast or conversion was introduced. Fresh run `47420094105` is in progress after ShellCheck/Packager passed.

At the same time:
- PR #114 run `47417716239`: Rust tests, Clippy, formatting and cross-compilation completed successfully; ARM64 package qualification is running.
- PR #117 run `47418773116`: Rust tests, Clippy, formatting and cross-compilation completed successfully; real ARMv6/ARMv7 package qualification is running.

 
## 2026-12-04 20:37 UTC — verification checkpoint

- Current parent #99 head `8bed8c3` has ShellCheck/Packager PASS; Frontend/Locale is still running. No Rust/test/package result yet for this head.
- PR #127 exact head `313ebf3` has ShellCheck/Packager PASS; Frontend/Locale is still running. The node-latency snapshot has not yet reached Rust formatting/Clippy/tests.
- Parent commits `15d1d6b` and `8bed8c3` do not overlap the PR #127 change.


## 2026-12-04 20:36 UTC — prompt and server-detail read projections

- At #99 head `b7b65a9327821e90a019732b2d9955bf7b192576`, `handle_fptn_shortcut` now copies only locale and optional section/source IDs; `prompt_section_input` copies locale and an escaped section label; `prompt_source_fptn_input` copies locale and the selected source display label.
- `render_server_view` now uses `ServerDetailViewSnapshot` containing ID, enabled state, label, protocol, port, security, host, routing mode and client count. It no longer clones all `RouterStoreData`.
- Tests cover server display-name trimming, defaults for security/routing mode, protocol/port/host and client count.
- Current menu clone inventory: 35 total (12 read-only, 21 checked mutation candidates, 2 device snapshots).
- A transient intermediate commit deleted `normalize_domain_token` while two handlers still referenced it, and added an extra closing brace. Both were restored/fixed in the next source commit; exact current head includes the helper and has balanced module scope.
- Current exact-head run `47420168252`: ShellCheck/Packager and Frontend/Locale were running; Rust/package checks pending.
- Next low-risk targets: project only locale + source node tags in `handle_src_exit`; project selected server plus public-host settings for `handle_srv_uri` and `handle_srv_wg`. Preserve Core await boundaries and existing fallback behavior.

 
## 2026-12-04 20:38 UTC — node-latency branch rebase

- PR #127's old base included a stale extra closing brace after `prompt_source_fptn_input`; Rustfmt could not parse `menus.rs`, so no code/test qualification occurred on that branch.
- Parent commit `15d1d6b` restored `normalize_domain_token` and corrected the prompt boundary. PR #128 reapplies only the node-latency projection on top of parent `b7b65a9`.
- PR #128 run `47420440058`: ShellCheck PASS; Frontend in progress; Rust not yet started. Do not count PR #127's failed parse run as a failure of the node-latency implementation.


### Static clone inventory on PR #128 head

- `src/tg_bot/menus.rs` contains 35 explicit full-store clones and 9 explicit full-live clones on PR #128 head `5037707`, compared with 35/10 on its parent `b7b65a9`. This isolates one remaining LiveTelemetry clone removal; it is a source inventory only, not a runtime benchmark.


## 2026-12-04 20:40 UTC — formatting repair after exact-head check

- Run `47420168252` on `b7b65a9` stopped at `cargo fmt --all --check`; the log identified formatting only in `prompt_section_input`, `render_server_view`, the menu test module spacing and two notification-policy tuple cases.
- Applied rustfmt-equivalent edits to `src/tg_bot/menus.rs` and `src/tg_bot/tests.rs`, with no semantic change.
- Current head `6da93a2aeb4543a23f3727fcc9085478bbae7448`, run `47420741985`: ShellCheck/Packager passed, Frontend/Locale running, Rust pending.

 
## 2026-12-04 20:40 UTC — device snapshot review finding

- Static reference scan after `c22b548` found three surviving references to `render_parental_list` (dispatch, parental toggle fallback, guest fallback) but no function definition or moved module.
- Restored the known-good page projection before `handle_parental_toggle` in commit `7128941`. It uses `ParentalProfileListEntry::from` and keeps the reduced copy behavior.
- Await parent run `47421209947` for compile/format confirmation; the earlier run was cancelled/pending before Rust checks.


## 2026-12-04 20:43 UTC — device collection snapshot review

- `DeviceCollectionSnapshot::from_store_and_live` copies the live LAN-device vector, only display fields from `device_registry`, and a map of IP to first matching fully-routed section. It does not clone the full store or telemetry object.
- `collect_devices_from_snapshot` performs device discovery after the store locks are released when the live vector is empty, merges registry-only devices, applies metadata, assigns routes, and sorts by IP as before.
- `DeviceViewContextSnapshot` adds locale, excluded-IP membership and section display names needed by the detail screen.
- `render_devices_list`, `render_device_view`, `handle_dev_wol` and `handle_wol_command` now use these projections. WoL copies MAC/interface into owned values before awaiting Core.
- Regression test `device_collection_snapshot_preserves_registry_and_first_section_route` checks registry-only merge, metadata, and the original first-section-wins routing behavior.
- The first device commit accidentally removed `render_parental_list` while references remained; review caught it and the next commit restored the page-projected function. Current head includes the definition.
- Current menu clone inventory: 31 total (8 read-only, 21 checked mutation candidates, 2 device-view snapshots).
- Exact-head run `47421209947`: ShellCheck/Packager passed; Frontend/Locale running; Rust and package checks pending.


## 2026-12-04 20:45 UTC — PR #114 artifact verification

PR #114 run `47417716239` completed 4/4. Artifact `15888075586` was inspected:

- Build metadata source and tested commit both equal `57d21da5f11592583ebcda968d0bb4c0bcb07b08`.
- All six entries in `SHA256SUMS` verify.
- APK/IPK embedded `usr/bin/tachyon` binaries are byte-identical, 5,168,440 bytes, SHA-256 `4c10dce279eeb704ff4338fbee7c9b14ed63da4efb3676ba8f647fc513960f40`.
- ELF is 64-bit AArch64.
- Artifact status is `QUALIFIED_FOR_OWNER_DEPLOYMENT`; no install, execution or deployment performed.

## 2026-12-04 20:45 UTC — PR #130: source/server read projections

PR #130 is stacked on PR #120 and changes only `src/tg_bot/menus.rs`.

- Server URI/WireGuard export handlers copy one selected `InboundServer` plus the configured host override, not the entire store.
- The router subscription builder consumes a minimal `RouterStoreData` projection: enabled servers and `settings.server_subscription_host`, the only store fields it reads. A parity test compares full-store and projected outputs for plain, base64 and Clash formats.
- Source detail copies the selected `OutboundSource`, Core binary path and a narrow source-tag input snapshot. Cached tags, proxy-link parsing and FPTN expansion preserve the global tag ordering used by Exit-IP callback indices.
- Numeric `handle_src_exit` callbacks snapshot source-tag inputs only when an index must be resolved. Direct tag callbacks avoid building the global index.
- Non-FPTN sources do not copy FPTN tokens into tag snapshots.
- PR #130 adds parity tests for subscription payloads and cached/proxy tag ordering.

At PR #130 head `eda6e34e451439693b91ee454192bcf717c77a53`, `menus.rs` has 30 full store clones and zero full LiveTelemetry clones. Two read-only full-store clones remain in section-view wrappers because `resolve_section_outbounds` invokes `compile_core_config(d)`; narrowing that dependency is a separate architecture task. The other 28 full store clones are retained transaction/mutation candidates.

CI: PR #130 run `47421371251` has ShellCheck/Packager PASS, Frontend/Locale running, Rust pending. Parent #120 run `47420628181` and #117 run `47418773116` have passed source/test/cross-compile gates and are in ARMv6/ARMv7 package builds.

 
## 2026-12-04 20:45 UTC — review of integrated device snapshot

- Parent commit `c22b548` introduces `DeviceCollectionSnapshot` with a compact device registry and `routed_sections: HashMap<IP, first_section_id>`; `DeviceViewContextSnapshot` adds an excluded-IP `HashSet` and section display metadata. This avoids cloning all `RouterStoreData` and `LiveTelemetry` for the device menu and replaces per-device route scans with map lookups.
- The snapshot preserves first-match routing semantics by using `entry(ip).or_insert_with(|| section.id.clone())`. It also captures the live LAN device vector and performs discovery after leaving the state read scope.
- Review caught a temporary regression in that commit: it removed `render_parental_list` while three call sites remained. Commit `7128941` restored the renderer; current source has one definition and three call sites.
- Remaining inefficiency: `collect_devices_from_snapshot` still checks whether each registry IP exists by scanning the growing device vector (`iter().any`), so merging N registry entries with M live devices is O(N×M). Build a `HashSet<String>` from live IPs once, then use `insert(ip.clone())` to preserve the same no-duplicate behavior in O(N+M).
- The render paths currently acquire `data.read()` and then `live.read()` in one scope while building the compact snapshot. No reverse-order writer was found in the inspected store/main/Telegram lock paths, but a sequential data snapshot then live-device snapshot would further reduce simultaneous lock hold time and match the earlier snapshot contract.
- Parent #99 latest head `4f0b472a24de9c22a730afdcff9baea0a917a068`; run `47421644379` pending. Do not apply more commits until this parent run settles.


## 2026-12-04 20:46 UTC — source detail and Exit IP snapshot

- `SourceTagInputSnapshot` contains source ID, cached tags, proxy links and only FPTN token/SNI/bypass/preferred-server fields needed to expand global node tags.
- `source_tag_inputs_from_store` creates these detached inputs under a short read guard. `collect_all_source_node_tags_from_inputs` builds the global first-seen ordered tag vector with a `HashSet` instead of repeated `Vec::contains`.
- `render_source_view` snapshots only the selected source, core binary path, node latency map and tag inputs; it no longer clones all `RouterStoreData` or `LiveTelemetry`.
- `handle_src_exit` uses the same tag inputs and copies locale, then releases the store guard before Core probes.
- Added `source_tag_snapshot_preserves_first_seen_order_and_deduplicates`.
- A transient intermediate commit deleted `ParsedImportPayload` and `parse_import_payload` while call sites remained; current head restores both, and their references are present.
- Clone inventory: 29 total (6 read-only, 21 checked mutation candidates, 2 device snapshots).
- Exact-head run `47421696612`: ShellCheck/Packager passed; Frontend/Locale running; Rust and package checks pending.

 
## 2026-12-04 20:46 UTC — source-tag and node-latency audit

- `SourceTagInputSnapshot` copies only the inputs needed to compute all outbound source tags. `collect_all_source_node_tags_from_inputs` now uses a HashSet to preserve first-seen order while avoiding repeated linear `Vec::contains` scans.
- `render_source_view` now clones only the selected source plus tag inputs and the latency map, rather than all of `RouterStoreData` and `LiveTelemetry`. Remaining opportunity: it still clones the full `node_latencies_ms` map; after deriving visible source nodes/page, snapshot only those tags' latency values.
- The import parser was restored in `4f0b472` after `1c7ffef` removed it while call sites remained; preserve this helper until an explicit replacement and tests are added.
- PR #131 keeps the existing full store snapshot in `render_section_nodes` because `resolve_section_outbounds` needs compiled outbound configuration, but removes the full LiveTelemetry clone. Run `47421851103`: ShellCheck PASS; Frontend running; Rust pending.


## 2026-12-04 20:48 UTC — per-source tag deduplication

- `render_source_view` now seeds `seen_src_nodes` from cached tags and uses HashSet insertion for proxy-link and FPTN-expanded tags. The vector remains the output order, so UI display and `src_exit` callback indexes retain first-seen semantics.
- The global tag index uses the same HashSet + Vec pattern in `collect_all_source_node_tags_from_inputs`.
- This removes repeated linear duplicate scans for both source-local and global node tag lists. No new dependencies.
- Current exact head `fe626d85a39d0a391948ebccfa36161b7c3b8b4d`, run `47422176923`: Frontend/Locale running, ShellCheck/Packager queued, Rust pending.

 
## 2026-12-04 20:50 UTC — section-node latency projection

- PR #133 introduces `snapshot_node_latencies(&LiveTelemetry, &[String]) -> Vec<Option<u32>>`. `render_section_nodes` now reads only `core_running` before the optional Core request and copies latency values only for `nodes[start..end]` after pagination. The render loop zips page tags with the detached latency vector, preserving tag order and missing-value behavior.
- Regression tests cover requested order, missing tags and empty pages. The branch is based on #99 head `5a285179`; parent advanced to `fe626d85` with formatting changes in other `menus.rs` regions. Exact-head CI is running; rebase/reconcile before merge.
- PR #117's full Rust and ARM package gates completed successfully. Parent #99 now contains a more complete device snapshot than #117 (registry metadata, first-match route map, excluded-IP set, section display entries), so the child PR is no longer needed once parent CI passes.
- PR #107 has been rebased to parent `fe626d85`; exact-head CI is in Frontend/Locale after ShellCheck PASS. Its geo and synchronization extraction remains a separate architecture change and must pass Rust, portability and package gates before promotion.

 
## 2026-12-04 20:51 UTC — canonical Telegram optimization line

- Parent #99 is the source of truth for server/guest and LAN device snapshots. #114/#116/#117 were closed without merge to prevent duplicate implementations; #117's full CI passed but its device snapshot was superseded by the richer parent implementation.
- #133 now carries the only remaining part of #110 not yet present in the parent: a scalar `core_running` read plus a page-sized latency vector for `render_section_nodes`.
- Do not resurrect old branches wholesale. Future device optimization should be a narrow follow-up on #99: HashSet-backed IP membership, live-device-only snapshots for mutation handlers, and sequential lock acquisition to reduce read-lock overlap.


## 2026-12-04 20:52 UTC — PR #117 artifact verification

PR #117 run `47418773116` completed 4/4. Artifact `15887757196` was inspected:

- Build metadata source/tested commit equals `94303009e65683bd4bf0a8df7fe51c367f1ba881`.
- All six SHA256SUMS entries verify.
- APK/IPK embedded binaries are byte-identical, 5,168,712 bytes, SHA-256 `9d1c7b0ee71423577cddd8fd41d3a478634c747d82dafc103fb49e05eb4e8ae2`.
- ELF is AArch64. No installation or deployment.

## 2026-12-04 20:52 UTC — PR #134: device store projections

PR #134 is stacked on PR #130 and changes only `src/tg_bot/menus.rs`.

- `DeviceCollectionSnapshot` copies locale, `device_registry` and an IP-to-section map. The map uses `entry.or_insert` to preserve the original first-matching-section behavior.
- `DeviceDetailSnapshot` adds the union of excluded IPs and the displayed section ID/label list. It does not copy full `RoutingSection` objects.
- `collect_devices` consumes the detached live device vector, overlays registry metadata, applies route IDs and sorts by IP.
- Four full-store clones are removed from `render_devices_list`, `render_device_view`, `handle_dev_wol` and `handle_wol_command`.
- Tests cover device ordering, registry metadata, route assignment, section label and excluded-IP projection.
- Empty live telemetry still falls back to `discover_lan_devices()`, after the store read lock is released.

At PR #134 head `c8b71b6d45503e3fba557f18890f71dc1f5fa141`, there are 26 full-store clone sites and zero full-live clone sites: 23 mutation/transaction candidates and 3 complex read-only section views. The three views are section detail, section-node list and section detail without Core; all use `resolve_section_outbounds`/ `compile_core_config` and remain intentionally unchanged until a safe config projection is proven.

CI: PR #134 run `47422519204` has ShellCheck PASS, Frontend running, Rust pending. Parent #130 run `47422263081` has ShellCheck/Frontend PASS and is in Clippy. PR #120 run `47420628181` is at ARMv6/ARMv7 package build after source/test/cross-compile gates passed.


## 2026-12-04 20:52 UTC — section telemetry projection

- `SectionLiveSnapshot` owns only `core_running` and `node_latencies_ms`, the fields consumed by `render_section_view_no_core`, `render_section_view` and `render_section_nodes`.
- Each screen now reads those fields under a short guard instead of cloning all `LiveTelemetry`. The map is bounded by the existing node-latency cap.
- Regression test `section_live_snapshot_keeps_only_rendered_telemetry` sets unrelated throughput/log fields and verifies the projected snapshot contains only the required fields.
- A fresh scan of `src/tg_bot/menus.rs` finds no remaining `state.live.read().await.clone()` or `live.read().await.clone()` expressions.
- Full `RouterStoreData` clone inventory remains 27 (4 read-only, 21 checked mutation candidates, 2 device-view snapshots).
- Current exact-head run `47422700547`: Frontend/Locale and ShellCheck/Packager running; Rust pending.

 
## 2026-12-04 20:54 UTC — section latency optimization source of truth

- Parent #99's current `src/tg_bot/menus.rs` contains the final implementation: `core_running` is read as a scalar before the optional Core request; after pagination, only the visible page's `Option<u32>` latency values are copied. The reusable `SectionLiveSnapshot` remains for other screens, but `render_section_nodes` no longer clones its full latency map.
- PR #133 and its rebased replacement #136 were both closed without merge after the parent integrated the same implementation. Keep parent #99 as the single source of truth.
- PR #107 now bases on `c89dbdb`; its file set is disjoint from the parent commit that added the latency projection. Exact-head Rust and package checks still need completion.


## 2026-12-04 20:54 UTC — page-only node latency snapshot

- `snapshot_node_latencies(live, tags)` returns one `Option<u32>` per visible tag in input order.
- `render_section_nodes` reads `core_running` as a scalar before the optional Core request, builds the node list, paginates, then snapshots latency values only for `nodes[start..end]`.
- This removes the prior map clone from the section-node screen and avoids copying latency entries for off-page nodes.
- Regression test `page_node_latency_snapshot_preserves_visible_order_and_missing_values` covers present/missing/present values and their order.
- Full LiveTelemetry clones remain zero in `menus.rs`; full RouterStoreData clones remain 27 (4 read-only, 21 checked mutation candidates, 2 device snapshots).
- Exact-head run `47422959913`: ShellCheck/Packager passed; Frontend/Locale running; Rust and target/package gates pending.


## 2026-12-04 20:57 UTC — router subscription snapshot

- `build_router_subscription_payload_from_snapshot(servers, subscription_host, host_override, format)` contains the original export logic; `build_router_subscription_payload(store, ...)` delegates to it, preserving the existing public API.
- `handle_srv_sub` snapshots enabled `InboundServer` values and only the two subscription settings plus locale. WAN IP detection and payload generation occur after the read guard drops.
- Parity test compares the wrapper and detached helper for plain, base64, Clash, JSON and WireGuard formats with enabled/disabled server entries.
- Remaining direct `RouterStoreData` clones in `menus.rs`: 26 (3 read-only section views, 21 checked mutation candidates, 2 device-view snapshots). No full `LiveTelemetry` clones remain.
- Current exact-head run `47423523291`: Frontend/Locale running, ShellCheck/Packager passed, Rust pending.


## 2026-12-04 20:56 UTC — Telegram read-model follow-up

Canonical parent: PR #99, exact head `4a9458ae960d1735992cd2c3fc52afe0c831986b`.

### Device telemetry

- `DeviceCollectionSnapshot::from_store_and_devices` accepts `&[LanDevice]`; the existing `from_store_and_live` constructor delegates to it.
- `handle_dev_section` and `handle_dev_block` now clone only `live.lan_devices`, not the complete `LiveTelemetry`. Their full `RouterStoreData` candidate remains because these are persistence/reload transactions.
- The projection parity test compares the legacy live-telemetry constructor with the detached slice constructor.

### Server exports

- `handle_srv_uri` and `handle_srv_wg` now snapshot one selected `InboundServer`, locale and configured subscription host. Host resolution no longer requires a full `RouterStoreData` clone.
- `build_router_subscription_payload` remains the store-based API wrapper used by REST.
- New `build_router_subscription_payload_from_snapshot` accepts enabled servers, configured subscription host, host override and format. Telegram copies only enabled server records and the two relevant settings. This preserves a single payload implementation across REST and Telegram.
- A parity test compares the wrapper and detached helper across plain, base64, Clash, JSON and WireGuard formats.

### Section and source telemetry

- `SectionLiveSnapshot` carries only `core_running` and node-latency data needed by section detail. The section-node screen separately reads `core_running` before the Core request, paginates outbound tags, then copies only visible-page latency values.
- Source detail copies latency values only for its visible page and builds a one-time tag-to-global-index map for exit-IP callbacks.
- Source detail now copies a purpose-built `SourceDetailViewSnapshot` rather than a complete `OutboundSource`; FPTN-only credential fields are copied only for FPTN tag inputs.
- The section-node and source-detail page projections preserve output ordering and missing-latency behavior with focused tests.

### Current clone inventory and safety decision

- Exact parent head `4a9458ae960d1735992cd2c3fc52afe0c831986b`: 26 full-store clone expressions in `menus.rs`; no full-`LiveTelemetry` clone expressions.
- 23 full-store clones remain as checked mutation/transaction candidates (including device route/block transactions). Do not replace these with field-level writes until validation, persistence, rollback and concurrent update semantics have a separate tested design.
- Three read-only section views still need broader configuration inputs because `resolve_section_outbounds` calls `compile_core_config`. A minimal projection must be proven equivalent before changing that path; simply holding the store read lock while compiling would trade allocation reduction for longer lock hold time.
- CI run `47423523291` was in progress at the recorded checkpoint: ShellCheck/Packager passed; Frontend/Locale was running; Rust and ARM package gates had not completed. No runtime benchmark is claimed.
- Cleanup scan found no additional safe orphan. Mirrored locale catalogs and generated frontend/LuCI assets are build inputs, not duplicate debris.


## 2026-12-04 20:58 UTC — subscription test formatting checkpoint

- Current head `222353b77f2d6c59fe236aec786f78d1273b9975` changes only rustfmt layout of the source-tag dedup assertion.
- No runtime behavior or clone count changed. Remaining full-store read-only menu paths are the three section renderers.
- Exact-head run `47423746260`: Frontend/Locale and ShellCheck/Packager running; Rust pending.

## 2026-12-04 20:59 UTC — subscription projection and boundary extraction review

- `build_router_subscription_payload_from_snapshot` accepts only the enabled server slice, subscription host and requested format. The existing `build_router_subscription_payload(&RouterStoreData, ...)` delegates to it, preserving callers. Test coverage compares the old and detached-input paths for plain, base64, Clash, JSON and WireGuard output.
- Parent PR #99 head `222353b77f2d6c59fe236aec786f78d1273b9975`, run `47423746260`: Frontend/Locale PASS, ShellCheck/Packager PASS, Rust Full/Light + audit running. No package qualification result yet.
- PR #107 extracts country-name/flag/ISO parsing from the oversized config generator into `geo.rs`; ASCII matching avoids allocating lowercase copies, while non-ASCII labels retain Unicode lowercase matching. Tests cover Russian/English aliases, city aliases, flag precedence and standalone ISO tokens.
- PR #107 moves the target-dependent AtomicU64 wrapper into `sync_primitives.rs`; native 64-bit atomics remain on supported targets and a mutex fallback remains for targets without atomic64. Store re-export preserves existing call sites. Its exact run `47423749678`: Frontend and ShellCheck PASS, Rust running. PR currently has a dirty merge state because the parent advanced and both branches changed `store.rs`; do not merge until rebased and requalified.
- Cleanup PRs #122/#124 were closed: `copyToClipboard.ts` has two live imports. Do not remove until migrated. PRs #80/#82 remain separate, CI-qualified cleanup candidates; #83 remains gated on diagnostics PR #103.
- No runtime benchmark or release action has been performed.


## 2026-12-04 21:01 UTC — HashSet-backed ordered collectors

- Replaced repeated `Vec::contains` / `iter().any` duplicate scans with HashSet membership in `collect_section_lists`, `collect_section_domains`, `candidate_section_group_tags` and `resolve_section_outbounds`.
- The Vec remains the canonical output order; HashSet is used only for membership, so first-seen ordering, case sensitivity and trimmed-value behavior remain intact.
- Added regression assertions for balancer candidates (configured refs first, discovered proxy groups sorted), and list/domain outputs preserving case distinctions.
- The extra per-unique-item clone required by the two-container Vec+HashSet pattern is a trade-off; no numeric performance claim is made without a benchmark. The largest expected benefit is avoiding quadratic duplicate scans on large domain/outbound lists.
- Exact-head run `47424264602`: ShellCheck/Packager passed; Frontend/Locale running; Rust pending. Prior run `47423746260` failed at rustfmt; current head includes formatting corrections.

 
## 2026-12-04 21:02 UTC — geo/synchronization architecture branch

- PR #137 is the current rebased candidate for PR #107's architecture extraction. It moves country-code detection into `geo.rs` and `PortableAtomicU64` into `sync_primitives.rs`, preserving public compatibility paths via `config_gen::detect_country_code` and `store::PortableAtomicU64`.
- The MIPS32 audit now permits native 64-bit atomic use only inside `sync_primitives.rs`; on targets without 64-bit atomics the wrapper uses the mutex fallback.
- PR #137 head `de404fa2411debc096a74c449373e1a486719721` is based on current parent #99 `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef`. Exact-head CI is pending; do not promote until formatting, Clippy, tests, service-probe prerequisites, musl audit, MIPS32 check, cross-build and ARM packaging pass.
- Parent #99 now also includes the page-only section-node latency snapshot and device collection/context snapshots. The `render_source_view` full-source/full-latency clone was removed in commit `ea26f13`; the remaining high-value read path is the three complex section views, which still depend on `compile_core_config` and need profiling before a safe snapshot redesign.


## 2026-12-04 21:01 UTC — ordered hash membership follow-up

Parent PR #99 exact head: `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef`.

- `collect_section_lists` and `collect_section_domains` now maintain a HashSet for membership and a Vec for stable display order. Equality remains trimmed and case-sensitive, matching the prior `Vec::contains` behavior.
- `candidate_section_group_tags` and `resolve_section_outbounds` use the same ordered-set pattern. Proxy group keys remain sorted before insertion; compiled/source/balancer tags retain their prior precedence and first-seen ordering.
- Regression tests pin balancer-first then sorted-proxy group order, case-sensitive list/domain uniqueness, and collector/count parity.
- Device registry reconciliation now seeds a HashSet from existing live device IPs and appends registry-only devices when insertion succeeds. It does not deduplicate existing live records, preserving previous behavior.
- Static clone inventory remains 26 full-store snapshots / zero full-live snapshots: 23 mutation candidates and 3 complex section views.
- Exact-head runs `47424264602` and `47424354331` are running on the same SHA. ShellCheck/Packager passed; Frontend/Locale is still in progress; Rust formatting, Clippy, tests, cross-target and package gates are not yet confirmed.
- The previous exact-head run `47423746260` failed at `cargo fmt --check`; the current head includes the formatting correction. No performance benchmark has been run, so improvements are algorithmic/structural expectations rather than measured speedup claims.
## 2026-12-04 — device projection ownership and lock scopes

- Device registry and route data are projected from `RouterStoreData`; live LAN devices are copied once from `LiveTelemetry.lan_devices` and passed by ownership into collection. Avoid storing an owned copy inside a snapshot and then cloning it again with `to_vec()`.
- Build the route-by-IP index in section order and use first insertion to preserve first-section precedence. Use a HashSet to merge registry-only devices without repeated linear scans.
- For device detail views, keep the store and live read locks in separate scopes. Do not await/acquire the live lock while a store read guard is still held; do not hold both guards during UI projection.
- The full `RouterStoreData` candidate remains necessary for device mutation handlers that commit/reload. Narrowing those candidates would require a separate transaction-safe design.
- PR #134 carries the device projection on the #130 stack; formatting, Clippy, tests, service-probe, Pure-Rust/musl, MIPS32 and cross-target checks passed, ARMv6/ARMv7 package qualification is pending.

## 2026-12-04 21:04 UTC — projection and ordered-membership pass

- `render_source_view` now uses `SourceDetailViewSnapshot` rather than cloning the selected `OutboundSource`. The detail projection retains only ID, enabled/name/type, sanitized subscription hosts, traffic counters, last error, WARP address and endpoint. Cached tags/proxy links/FPTN data come from the dedicated `SourceTagInputSnapshot`; non-FPTN sources no longer copy FPTN token/SNI fields.
- The source node list is reconstructed from that tag snapshot with the prior semantics: cached tags retain duplicates and order; proxy-link and FPTN-generated tags are appended only once. The global Exit IP index is built once in a HashMap instead of calling `position` for every visible node.
- Source and section node screens now sample latency only for the visible page. `snapshot_node_latencies` preserves requested order and missing values.
- `collect_devices_from_snapshot` now uses a HashSet of live IPs to append registry-only devices, avoiding repeated vector scans while retaining live-device overlays. Regression coverage verifies registry metadata overlay and route assignment.
- `collect_section_lists`, `collect_section_domains`, `candidate_section_group_tags` and `resolve_section_outbounds` now use HashSet membership while retaining output order. Discovered proxy groups are still sorted; configured balancer refs still come first; string matching remains case-sensitive.
- These are algorithmic/copy-volume improvements, not measured end-to-end speedup. No benchmark or target-device profile has been run.
- CI: exact current head `c9f1304585d00e7517f4d0b5b88821758ee3c01b`, run `47424795752` in progress. The preceding run failed only formatting in the new outbound predicate; corrected in `c9f1304`. Do not claim Rust tests passed until the current run completes.


## 2026-12-04 21:04 UTC — rustfmt correction after ordered collector changes

- The only rustfmt diff on head `30b46bf3` was the long `is_urltest` assignment in `resolve_section_outbounds`.
- It is split into the formatter's two-line form on current head `c9f1304585d00e7517f4d0b5b88821758ee3c01b`.
- Exact-head run `47424795752`: ShellCheck/Packager passed; Frontend/Locale running; Rust pending.

## 2026-12-04 21:04 UTC — source-view projection and duplicate branch cleanup

- `render_source_view` now uses `SourceDetailViewSnapshot` and `SourceTagInputSnapshot`, rather than cloning the selected full `OutboundSource` and full `LiveTelemetry`; latency values are copied only for the visible page. The earlier note identifying this as an outstanding target is superseded.
- PR #131 and PR #135 were closed without merge after their page-latency and LAN IP HashSet changes were integrated into parent #99. Their tests are present in the parent tree.
- Parent #99 current head `c9f1304585d00e7517f4d0b5b88821758ee3c01b`; exact-head run `47424795752`: ShellCheck/Packager passed, Frontend/Locale is running, Rust and package gates pending.
- Next read-only architecture target remains the three section render paths. `resolve_section_outbounds` needs the complete configuration for `compile_core_config`; investigate cache/immutable snapshot options and explicit invalidation before replacing full-store clones or extending read-lock duration.
- No measured runtime speedup or new file deletion is claimed.

## 2026-12-04 — geo and synchronization primitive extraction

- PR #137 extracts geographic metadata parsing into `src/geo.rs` and portable 64-bit atomic handling into `src/sync_primitives.rs`. Compatibility re-exports remain at `config_gen::detect_country_code` and `store::PortableAtomicU64`; no dependency or store-schema changes. Focused country-code and fallback-atomic tests are included.
- PR #137 exact-head run `47424449899` is pending. Its base branch is now behind the current parent #99 head, so reconcile/rebase before treating it as mergeable.
- Parent #99 head is `c9f1304585d00e7517f4d0b5b88821758ee3c01b`; exact-head run `47424795752`: ShellCheck/Packager PASS, Frontend/Locale running, Rust pending.
- PR #130 exact-head run `47422263081`: formatting, Clippy, tests, service-probe, Pure-Rust/musl, MIPS32 and cross-target checks PASS; ARMv6/ARMv7 release packaging remains in progress.
- PR #134 exact-head run `47423039811`: ShellCheck/Packager, Frontend/Locale, formatting, Clippy, tests, service-probe, Pure-Rust/musl, MIPS32 and cross-target checks PASS; ARMv6/ARMv7 release packaging remains in progress.
- PR #119 completed all checks including ARM64 package qualification. PR #120 and #123 also completed all checks including ARM64 package qualification; #123 is a parallel device projection implementation pending consolidation with #134.


## 2026-12-04 21:05 UTC — Core config input projection

Parent PR #99 exact head: `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`.

- Added `RouterStoreData::core_config_projection()` in `src/store.rs`. It copies settings, sections, conditions, outbound sources, balancers, outbound groups, inbound servers, parental profiles, schedules and Telegram settings—the fields used by the Core config compiler.
- It intentionally omits `guest_mode`, `device_registry` and `applied_migrations`. Static source inspection of the production config compiler found no reads of those fields; the only matches are in the new parity test.
- `render_section_view_no_core`, `render_section_view` and `render_section_nodes` now use the detached projection. This removes their last full-store clones without running `compile_core_config` while holding the canonical store read lock.
- `core_config_projection_parity_tests::core_config_projection_matches_full_store_without_ui_only_state` compares the generated Core JSON for full and projected stores after populating section/condition state and UI-only fields.
- Static scan at this head: 23 full-store clone expressions remain, all in checked mutation/transaction handlers; zero full-store clone expressions in read-only views; zero full-`LiveTelemetry` clones.
- Exact-head CI run `47425049361` is in progress: ShellCheck/Packager passed; Frontend/Locale is running; Rust and ARM package gates have not completed. No benchmark or deployment claim is made.


## 2026-12-04 21:05 UTC — Core-config projection boundary

### Dependency audit
- `compile_core_config_with_rt_dir` consumes `settings`, `sections`, `conditions`, `outbound_sources`, `balancers`, `outbound_groups`, `servers`, `profiles`, `schedules` and `telegram` (including values consumed by its in-module helpers).
- Repository-wide scan of `src/config_gen.rs` found no reads of `guest_mode`, `device_registry` or `applied_migrations`.
- `TelemetryStoreSnapshot::from_store_for_tag_display`, used by the section renderers, reads sections, outbound sources, balancers and (when enabled) server IDs/labels. Those are all retained by the projection.
- The three section render paths additionally read `settings.core_bin_path`, section condition references, source data and routing fields; those are included.

### Implementation
- `RouterStoreData::core_config_projection()` starts from `empty_base()` (no runtime credential generation or platform probing), then clones only the config-generator input fields above.
- UI/runtime-only guest mode, device registry and migration markers remain at inert defaults. No schema, serialization, config-generation policy or store mutation behavior changes.
- `render_section_view_no_core`, `render_section_view` and `render_section_nodes` now receive this projection instead of a full-store clone. Network requests still occur after the store read guard is released.
- Regression test compares the exact `serde_json::Value` output of `compile_core_config` for the full store and the projection, with guest-mode, device-registry and migration-marker state populated on the full store.
- Static source scan: `menus.rs` full-store clones 26 → 23; the three read-only section renderers are removed from that inventory. The remaining 23 are state-changing or checked-candidate paths and are deliberately retained.

### Qualification
- Parent PR #99 exact head `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`; run `47425049361`.
- ShellCheck/Packager PASS; Frontend/Locale in progress at last inspection; Rust and target/package gates pending.
- No measured performance percentage is claimed. Benchmark allocation count, clone bytes, lock duration and menu latency on representative router hardware before claiming a numerical gain.



## 2026-12-04 21:07 UTC — Core config projection field audit

- Scanned the full `compile_core_config_with_rt_dir` implementation. Its direct `RouterStoreData` field dependencies are: `settings`, `sections`, `conditions`, `outbound_sources`, `balancers`, `outbound_groups`, `servers`, `profiles`, `schedules`, `telegram`.
- `core_config_projection()` copies exactly these collections/settings into an inert `RouterStoreData` base. It intentionally excludes `guest_mode`, `device_registry` and `applied_migrations`, which the compiler does not read.
- `render_section_view_no_core`, `render_section_view` and `render_section_nodes` now use the projection, removing the last three read-only full-store clones from menus.
- A parity test compares `compile_core_config(full_store)` and `compile_core_config(projection)`, and asserts the UI-only fields are omitted. Review requested non-empty test fixtures for each copied collection (especially sources, balancers, outbound groups, servers, profiles, schedules and Telegram config), because the current fixture leaves several empty.
- Menu clone inventory: 23 total (0 read-only, 21 checked mutation candidates, 2 device-view snapshots). Full LiveTelemetry clones: zero.
- Current exact-head run `47425049361`: ShellCheck/Packager passed; Frontend/Locale running; Rust and package checks pending.

## 2026-12-04 21:06 UTC — read-only section projections

- `render_section_view_no_core`, `render_section_view` and `render_section_nodes` now build `RouterStoreData::core_config_projection()` rather than clone the entire store.
- Projection copies the top-level inputs read by `compile_core_config_with_rt_dir`: settings, sections, conditions, outbound sources, balancers, outbound groups, servers, profiles, schedules and Telegram settings. It omits guest-mode state, the LAN device registry and applied-migration markers.
- The parity test in `config_gen.rs` populates UI-only state and verifies the projected and full-store compiled JSON are identical.
- The explicit clone inventory is now 23 full-store clone expressions: 21 mutation/transaction candidates plus 2 device transaction candidates. Three read-only views use compact config projections; no full `LiveTelemetry` clone remains.
- Do not narrow the projection further based only on top-level intuition: `compile_core_config_with_rt_dir` directly reads all ten retained top-level fields. Further reduction requires field-level dependency mapping and parity fixtures across feature sets.
- Current parent #99 head `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`, run `47425049361`: ShellCheck/Packager passed; Frontend/Locale running; Rust and ARM package gates pending. GitHub reports the PR is not mergeable against its current base.
- Next: measure projection cost and read-lock duration, then evaluate generation-keyed caching only if invalidation can be centralized and tested across every mutation path. No numeric speedup claim is made.



## 2026-12-04 21:08 UTC — CI formatting correction

- Exact-head Rust run `47425049361` reached `cargo fmt --all --check` and reported three purely stylistic differences: an extra blank line before the new test module, a wrapped `compile_core_config` assignment that rustfmt collapses, and a wrapped `clone_from` call that rustfmt expands.
- Corrected in commits `f141b52e0d7a5e755ddeb15181cde9ce27f82a1d` and `85c2ff7e8d31b77e5e4c90fa651405c0fb6b70f0`.
- No logic or API change in the correction. Exact-head run `47425662762`: ShellCheck/Packager PASS; Frontend/Locale running; Rust/package gates pending.


## 2026-12-04 21:09 UTC — Core projection rustfmt repair

- The rustfmt log for run `47425049361` identified three layout differences: one extra blank line before the parity test, a single-line `projected_config` assignment, and the wrapped `outbound_sources.clone_from` call.
- These were corrected in `src/config_gen.rs` and `src/store.rs` on current head `85c2ff7e8d31b77e5e4c90fa651405c0fb6b70f0`.
- Exact-head run `47425662762`: ShellCheck/Packager passed; Frontend/Locale running; Rust pending.


## 2026-12-04 21:11 UTC — Telegram projection test corrections

- Parent #99 follow-up commit `52309579f8c78833e1e26296cd632dc64ec63079` fixes test-only compatibility issues: locale belongs to `TgBotConfig.language`, and `LanDevice` does not implement `PartialEq`, so snapshot parity compares serialized values.
- No production behavior changed in this commit. The Core config projection still copies all generator/tag-display inputs and excludes guest mode, device registry and migration markers.
- Exact-head run `47425980201`: ShellCheck/Packager PASS; Frontend/Locale running; Rust and package gates pending.


## 2026-12-04 21:12 UTC — Core projection test compatibility correction

- Guest-view projection test now sets the Telegram locale through `data.telegram.language`, matching the current store schema.
- Device snapshot parity test compares serialized LAN-device values because `LanDevice` does not implement `PartialEq`.
- Current exact head `52309579f8c78833e1e26296cd632dc64ec63079`, run `47425900652`: ShellCheck/Packager passed; Frontend/Locale running; Rust pending.
- Current menu clone inventory remains 23 (0 read-only, 21 checked mutation candidates, 2 device snapshots); full LiveTelemetry clones zero.
- PR #119's current head `411f4d83271227398341a1663647505361e25280` is 39 ahead / 153 behind current #99 head; it includes an earlier #99 parent and #107. Do not treat it as qualification of current #99.

## 2026-12-04 21:10 UTC — latest parent qualification checkpoint

- Parent PR #99 head `52309579f8c78833e1e26296cd632dc64ec63079`; exact-head CI run `47425900652` is active. ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and ARM package gates have not completed.
- The latest parent changes correct two Telegram projection test assertions: guest-mode language is read from the Telegram configuration, and LAN-device projection parity compares serialized device values so it does not depend on feature-specific `PartialEq` derives.
- The Core config projection is now used by all three read-only section screens. Current menu inventory remains 23 explicit full-store clones (21 mutation candidates, 2 device transaction candidates), 3 config projections, and zero full LiveTelemetry clones.
- GitHub reports PR #99 as `mergeable=false` (`dirty`) because its target branch has advanced; do not merge. Reconcile the base after the active parent branch stabilizes.
- Test-quality follow-up: populate non-empty fixtures for every retained projection collection (sources, balancers, outbound groups, servers, profiles, schedules, Telegram) so the parity test proves each copied collection is retained, not merely that empty defaults compile identically.
- No release, package installation, router configuration change, service restart or deployment.



## 2026-12-04 21:14 UTC — separate rustfmt corrections on parent and child

- Parent PR #99 run `47425900652` failed at `cargo fmt --all --check` on the active-node RTT formatting in `render_section_view_inner`; no compile/test result was produced.
- Commit `a86f69655346962db89dc138522ffbd9a99038c0` applies the formatter's one-line expression. Exact-head run `47426558104`: ShellCheck/Packager PASS; Frontend/Locale running; Rust pending.
- Separate architecture child PR #137 run `47425980201` failed at formatting an extra blank line in `menus.rs`; commit `7914893e994a650a86d9fbc041d4fcf270469a5a` removes it. Exact-head run `47426566459`: ShellCheck/Packager PASS; Frontend/Locale running; Rust pending.
- These are distinct branch-local formatting fixes. PR #137 remains based on older parent `30b46bf` and must be reconciled after #99 passes.

### PR #120 superseded by current #99 — 2026-12-04 21:14 UTC

- PR #120 was closed unmerged after verifying that current #99 already contains the page-scoped `snapshot_node_latencies` helper, section/source view call sites and regression coverage. The older branch was based on the superseded #117 device stack; no unique change was discarded.
- Current #99 head `a86f69655346962db89dc138522ffbd9a99038c0`; run `47426558104`: ShellCheck/Packager PASS, Frontend/Locale running, Rust/package gates pending.
- PR #137 head `7914893e994a650a86d9fbc041d4fcf270469a5a`; run `47426566459`: ShellCheck/Packager PASS, Frontend/Locale running, Rust/package gates pending. It is still based on old #99 head `30b46bf` and not mergeable against current #99.
- Device projection r6 head `7b747afc5c1aefab39799a002f61fb7817da79e3` is a one-commit read-model consolidation candidate based on `5230957`; run `47426368614` was cancelled. No qualification is claimed.
- No file deletion, merge, release, package promotion, install or deployment.


## 2026-12-04 — section screens use core config projection

- `render_section_view_no_core`, `render_section_view` and `render_section_nodes` now consume `RouterStoreData::core_config_projection()` rather than cloning the full store.
- The projection retains settings, sections, conditions, outbound sources, balancers, outbound groups, servers, profiles, schedules and Telegram config needed by `compile_core_config`; it omits guest mode, LAN device registry and applied-migration markers.
- Parity test compares `compile_core_config(&full_store)` with `compile_core_config(&projection)`. The production config generator reads only `telegram.bot_proxy_section`; the current projection still copies all of `TgBotConfig`, so a safe follow-up is to copy only this one field under `cfg(feature = "tg-bot")` and assert bot token/webhook secret are not copied.
- Current menu direct clone inventory: 23 = 21 ordinary checked mutation candidates + 2 device routing transaction snapshots; no read-only full-store clones. No full LiveTelemetry clones remain in menus.
- Exact-head run `47426558104`: ShellCheck, Frontend and rustfmt passed; Clippy is running.
- Next high-value read-only snapshot candidates outside the current PR: `run_ai_doctor_with_core` (provider/model/proxy mode + enabled section labels/types + live status/traffic scalars), then `run_fakeip_probe` (FakeIP ranges, DNS probe address, Core config path, IPv6 state and selective-tproxy flag). Keep async Core/filesystem awaits outside store guards.


## 2026-12-04 21:18 UTC — feature-specific helper visibility

- Clippy on parent #99 exact head `a86f696` reported `core_config_projection` as dead code in the Light/non-Telegram production feature set. The method is called by Telegram menu renderers and by the parity test, but those callers are absent in that build.
- Added `#[cfg(any(feature = "tg-bot", test))]` to the method. This keeps it available in Telegram builds and all test builds without suppressing dead-code diagnostics in Light production builds.
- Follow-up exact-head run `47427285511` on `4c5cb822391f2ab53b2caef223ab16d98bc49372` is in progress.
- PR #137 compile failures are from its stale base, not from the current parent projection: it still expects helper APIs and test shapes added/fixed on later #99 commits. Rebase only after #99 passes.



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


## 2026-12-04 21:23 UTC — qualification evidence

- Parent #99 exact-head run `47427285511` on `4c5cb822391f2ab53b2caef223ab16d98bc49372` passed rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit and MIPS32 64-bit atomic compatibility.
- Frontend/Locale and ShellCheck/Packager also passed.
- Musl cross-compilation is the current gate; real ARMv6/ARMv7 package build remains pending.


## 2026-12-04 21:25 UTC — cross-compilation evidence

- Exact-head run `47427285511` passed all musl cross-compilation targets and completed frontend asset download.
- ARMv6/ARMv7 real release binary build/package is the remaining active step in this run.
- Keep the qualification state provisional until package payload, ELF architecture/static checks and checksums are reported; verify separate ARM64 package provenance before integration.


## 2026-12-04 — Telegram device projection and qualification DAG review

### PR #138 — narrow device read model

Source diff on `qualification/product-upstream-telegram-device-projection-r6-20261204`:

- Replaces the overlapping `DeviceCollectionSnapshot` and `DeviceViewContextSnapshot` structures with one store-derived projection.
- Builds first-match IP-to-route mapping, excluded-IP membership, section labels and the first six section buttons in one pass over sections.
- Restricts registry projection to the four fields consumed by these menu paths; unrelated bandwidth-limit state is not copied.
- Copies `LiveTelemetry.lan_devices` separately from the store snapshot. The live guard is released before registry reconciliation, sorting, host discovery and rendering.
- Preserves empty-live-list discovery fallback, registry-only devices, custom-name overlay, live-MAC precedence, static-lease behavior, first-match route precedence and sorted IP order.
- Device route/block handlers retain full checked store candidates because they mutate and commit a candidate through `commit_and_reload`. These are transaction snapshots, not read-only display clones.
- Core config projection copies only `telegram.bot_proxy_section` under the Telegram feature gate. Test fixtures now populate the retained config collections and verify full-store/projected-store compiler parity; sensitive Telegram fields are deliberately not copied.

### Exact-head CI feedback

- PR #138 head `047332055c74433fa94e019fb825f1e372db2805`, run `47428938178`: ShellCheck/Packager and Frontend/Locale passed; Clippy failed on `field_reassign_with_default` in the parity test fixture at `src/config_gen.rs:39190`. No package gate ran.
- Fixed with a struct initializer in commit `b87645a3fa73eec425446de133386d70f4d93a3f`. New exact-head run `47429563614`: ShellCheck/Packager passed; Frontend/Locale was running at the last observation; Rust/package gates were pending.
- Do not mark PR #138 qualified until this new exact-head run completes and the required ARM package provenance is verified.

### Parent and branch graph

- PR #99 current head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run `47427285511`: formatting, Clippy, tests, service-probe, Pure-Rust, MIPS32 and musl cross-target checks passed; ARMv6/ARMv7 release packaging remained active.
- PR #99 remains based on stale parent `d38745b49600e9b88c718caaaae4d6425ba86c6a` and is reported non-mergeable.
- Qualified PR #125 head `15877bf2b6f4e42f69e6080e60665ee2d5b862d0` (run `47418416011`) contains earlier #99 head `33e61a5`; it does not contain current #99 head `4c5cb82`.
- Comparison #125 → current #99 is diverged: 41 commits ahead / 149 behind. Parent reconciliation requires commit range-diff, overlap review and selective porting; do not blindly merge or copy whole files.
- PR #137 head `7914893e994a650a86d9fbc041d4fcf270469a5a` is based on older #99 head `30b46bf`. Run `47426566459` failed compilation on stale APIs and test fixture shapes. PR #119 already contains an earlier geo/sync extraction and passed exact-head run `47421169815`; compare the implementations and select one canonical path after the parent is stable.
- The repository has 59 open PRs and at least 100 listed branches. Freeze new optimization branches until the active DAG is consolidated.

### Performance and cleanup conclusions

- The current change is a structural reduction in duplicated projections and unrelated telemetry copying. No runtime speedup percentage is supported without same-device measurements.
- Required A/B metrics: CPU, allocations, RSS, lock wait/hold and p50/p95 latency with identical target, binary, Core, config, workload and warm-up.
- PR #138 changes existing Rust and documentation files only; it adds no new runtime dependency, schema, process or tracked artifact. No new file deletion is justified.
- Keep all checked transaction candidates, active localization mirrors, generated UI assets, fixtures and package inputs until a separate proof-based audit establishes otherwise.


## 2026-12-04 21:32 UTC — device snapshot review and next read-only clone candidates

### PR #138 source review

The current candidate consolidates `DeviceCollectionSnapshot` and the former detail-view context. Its read path now:

1. Copies the device registry fields actually rendered by the Telegram device screens.
2. Builds first-match route mapping, exclusions, section labels and the first six visible section buttons while traversing routing sections once.
3. Releases the store read guard before acquiring the live-state guard and cloning only `lan_devices`.
4. Moves the owned LAN-device vector into collection, overlays registry metadata, preserves live MAC precedence, then sorts by IP.

The two device mutation handlers still clone a full candidate because they modify routing-section state and pass it through `commit_and_reload`; those snapshots retain checked transaction semantics and are not read-only clone targets.

The unified snapshot is also constructed by collection-only list/WOL paths, which do not consume exclusions, section labels or section buttons. This introduces some extra map/set work compared with the former narrower collection snapshot. It is a review/benchmark question, not yet a demonstrated regression: keep the simpler shared model unless matched-device measurements or profiling show material cost. Do not split it merely to optimize source appearance.

### Exact CI correction

- #138 head `047332055c74433fa94e019fb825f1e372db2805`, run `47428938178`, failed Clippy with `field_reassign_with_default` in the test-only Core projection parity fixture.
- Head `b87645a3fa73eec425446de133386d70f4d93a3f` initializes `TgBotConfig` with a struct update expression. On run `47429563614`, formatting and Clippy passed; unit tests were still running at this checkpoint.
- Do not claim #138 qualified until its current exact-head run reaches a terminal state and all target/package gates pass.

### Bounded future projection audit — not yet implemented

A source read of the current #99 parent identifies two remaining high-value read-only clone candidates in `src/diagnostics.rs`:

- `run_ai_doctor_with_core` clones all `RouterStoreData` and all `LiveTelemetry` at lines 4121–4122. The output path consumes only provider/model/proxy-mode strings, enabled section label/type pairs, and the live scalar fields for Core running/PID/uptime/RSS, firewall-table activity, active connections and traffic totals. A narrow detached summary DTO can avoid copying unrelated credentials, collections and telemetry. Preserve the existing data-then-live read order and release both guards before host-info collection, knowledge search, report formatting or any await.
- `run_fakeip_probe` clones all `RouterStoreData` at line 9757. The output path consumes FakeIP enablement/ranges, Core config path, local DNS endpoint inputs and effective IPv6 state. Its `selective_tproxy_active` dependency also checks the selective-TProxy/proxy/FakeIP/Smart-Detect/routing-strategy settings and whether any enabled section has `match_all` with a non-direct/non-bypass/non-hosts action and connection type. Prefer a small explicit probe snapshot or precomputed boolean; do not clone the full store or blindly clone all `GlobalSettings`.
- `format_fakeip_probe_payload` is also called from the UBUS bridge. Any narrowed input contract must cover both the REST and UBUS call paths and preserve identical JSON fields/semantics.
- Additional UBUS dispatch constraint: `execute_pure_rust_tachyon_cli` calls `execute_cli_lightweight_methods` and then unconditionally clones the full store and full `LiveTelemetry` before dispatch. `check_fakeip` is not in the lightweight-method set; it reaches `execute_cli_part_early` and uses the store for FakeIP ranges/IPv6/selective-TProxy output but does not consume `live`. Narrowing the formatter alone will not remove those UBUS copies. Route `check_fakeip` through a dedicated early probe snapshot before the generic clones, and preserve the shared REST/UBUS payload parity.

These are audit findings and next-step candidates only; no implementation or performance gain is claimed. They should be scheduled after the current PR DAG is reconciled, not placed on a new branch while branch creation is frozen.

### Documentation ownership

PR #42 remains the canonical documentation migration. PR #138 currently contains branch-local copies of ROADMAP, PROJECT_STATUS and ENGINEERING_NOTES. Keep one maintained source and consolidate those copies after the code branch is rebased onto the accepted documentation base.

## 2026-12-04 21:38 UTC — qualification evidence for parent #99

Run `47427285511` completed all four jobs successfully on exact source `4c5cb822391f2ab53b2caef223ab16d98bc49372`. This includes Full/Light Clippy and tests, service-probe prerequisites, Pure-Rust musl dependency audit, MIPS32 compatibility, musl cross-compilation, ARMv6/ARMv7 packaging and the separate ARM64 package job. The ARM64 artifact is `15893182138` (`product-openwrt-aarch64-2.0.0-ci-4c5cb822391f2ab53b2caef223ab16d98bc49372`, 8,392,527 bytes); its job completed source identity, architecture and package/ELF binding checks.

The qualification does not resolve Git ancestry: PR #99 still targets the old base SHA `d38745b49600e9b88c718caaaae4d6425ba86c6a` and is reported dirty/non-mergeable. Treat the next operation as a parent-first integration/rebase task, not as permission to merge. PR #138 is a child of #99; its exact-head run `47429563614` has passed the Rust source/test and cross-target checks but its ARMv6/ARMv7 package job remains in progress.

### Leak-check projection boundary — 2026-12-04 21:43 UTC

A follow-up read of `run_leak_check` shows why this candidate needs a more careful contract than a simple field copy:

- `run_leak_check` currently clones all `RouterStoreData` and all `LiveTelemetry`; the live snapshot is used only for `core_running` and `nft_table_active`.
- The config-derived output uses selected DNS/FakeIP/WebRTC/IPv6 settings, the effective DNS strategy and local DNS probe address. `build_ipv6_leak_summary` itself reads only `settings.ipv6_leak_guard` and `settings.ipv6_mode`.
- The proxy IPv6 result scans enabled outbound sources and returns only the first parseable IPv6 host. The projection can preserve this exact source precedence while computing/copying only that candidate, rather than cloning every source and cached node.
- The Telegram notification path is the main coupling point: `notify_if_enabled` accepts the whole store, but the same module already has a purpose-built `BotNotificationPolicy` that copies only notification toggles and quiet-hours fields and a policy-based emitter. A narrow `pub(crate)` adapter can expose that existing policy seam without duplicating notification logic or copying bot credentials.
- Preserve the current order of notification checks, locale selection, critical-notification quiet-hour exceptions, and the behavior of DNS listener reachability. Build the snapshot under the data/live read guards, then release both before the IPv6 probe, TCP connect, Core request, notification outbox write or JSON construction.

This is a bounded future refactor, not a generic diagnostics framework. Keep separate purpose-specific snapshots for AI Doctor, FakeIP probe and leak-check unless the exact shared field set proves stable and smaller. Add output-parity tests plus notification-policy tests; do not make a numerical performance claim without target measurements.

## 2026-12-04 21:45 UTC — branch-DAG reconciliation evidence

PR #99 was retargeted to PR #119's architecture-stack branch. The current compare is not a fast-forward: base #119 head `411f4d83271227398341a1663647505361e25280`, head #99 `4c5cb822391f2ab53b2caef223ab16d98bc49372`, merge base `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, status `diverged`, 41 commits ahead / 153 behind.

Only five paths appear in the compare file summary (`config_gen.rs`, `store.rs`, `tg_bot.rs`, `tg_bot/menus.rs`, `tg_bot/tests.rs`), but those are central state/config/Telegram paths with overlapping edits. The #119 side contributes geo/synchronization boundaries and an earlier #99 snapshot; the #99 side contributes later telemetry and projection work. A whole-file overwrite would risk losing either side's behavior.

Safe integration requires a real Git rebase or carefully reviewed port from the common ancestor, preserving both sets of invariants and resolving conflicts by function/contract rather than copying entire files. The resulting combined head must rerun all Full/Light tests, portability checks and target package qualification. PR #138 remains a child of #99 and must follow the reconciled parent; do not rebase it independently.

## 2026-12-04 21:47 UTC — Telegram menu transaction conflict audit

The current menu mutation path has an important distinction between transaction validation/rollback and optimistic concurrency protection:

- `handle_dev_section` and `handle_dev_block` clone `state.data` into a candidate before calling `commit_and_reload`.
- `commit_and_reload` reaches `commit_and_sync_tg_tx_boxed`, which calls `transaction::commit_transaction_boxed`.
- `commit_transaction_boxed_in_history_dir` acquires the global `commit_lock`, validates/compiles the already-created candidate off-thread, then swaps it under the store write lock. It does not accept an expected generation or compare a captured store revision/snapshot before publication.
- `store_generation` is bumped by persisted store writes/reloads, but the transaction publication path does not read it for a stale-candidate check. The commit mutex serializes publication; it is acquired after the caller has cloned and edited the candidate.

Therefore a candidate created from revision N can be published after another candidate has already committed revision N+1, replacing that newer state with a stale whole-store candidate. This is existing behavior in the shared transaction path, not a regression introduced by PR #138. The transaction still validates the candidate and has persistence rollback; those guarantees are not equivalent to stale-candidate conflict detection.

Before removing full candidate clones or introducing delta writes, design a versioned candidate contract (for example, generation plus owned candidate), compare the expected revision under the store write lock immediately before swap, and audit every in-process writer/external reload/restore/import path to ensure revision changes are observable. Add a regression test where two candidates start from the same revision: the first commit succeeds, the second returns a conflict and cannot erase the first change. Define explicit overwrite semantics for import/restore separately. No transaction code was changed in this audit.

## 2026-12-04 21:47 UTC — function-level overlap map for #99/#119

The exact compare file summaries show that #119 and #99 overlap in three central Rust modules:

- `src/tg_bot/menus.rs`: #119 changes imports, the `ScheduleListEntry` region, server-client rendering, parental toggles and guest view. #99 changes the same top-level helper region and multiple section/server/device snapshot paths. This is the primary conflict-resolution hotspot; reconcile by function and preserve both sides' distinct projection responsibilities.
- `src/store.rs`: #119 removes/relocates legacy constants/helpers and adjusts subscription-cache handling; #99 adds the Core-config projection method. Recheck impl placement, feature gates, and all fields consumed by `compile_core_config`.
- `src/config_gen.rs`: #119 removes an old URL-decoding helper; #99 adds detached subscription payload construction and projection parity coverage. Verify no callers still depend on the removed helper and preserve the new snapshot-based exporter.
- #99-only changes in this compare are `src/tg_bot.rs` and `src/tg_bot/tests.rs`, including `BotNotificationPolicy` and observer changes. #119-only architecture additions include `src/geo.rs` and `src/sync_primitives.rs`, plus platform/main/CI wiring.

The file list is a conflict map, not a substitute for a three-way merge. A successful textual rebase is insufficient: run Full/Light tests, feature-gate checks, service-probe, musl/MIPS32 and target package qualification on the final combined SHA.

### Copy-count and lock-scope clarification — PR #138

A direct source comparison of #99 and #138 refines the performance claim:

- Neither branch contains a full `LiveTelemetry::clone()` in `src/tg_bot/menus.rs`; the parent already narrowed live-state use to `lan_devices`.
- On #99, `DeviceCollectionSnapshot::from_store_and_live` copies `live.lan_devices` via `to_vec()` while the caller still holds the live read guard (and, in the list/detail paths, also holds the store read guard).
- On #138, the store-only projection is built and its guard is released first; callers then copy only `live.lan_devices` and pass the owned vector into `collect_devices`. The number of vector copies is not shown to decrease; the meaningful structural change is that the data/live locks are no longer held together and device merging/sorting runs after the live guard is released.
- #138 still has 23 full-store clone sites in `menus.rs`, the same count as #99; these are the checked mutation/transaction candidates, not read-only collection paths.
- The shared snapshot also constructs detail-only indexes on list/WOL paths. This may offset some allocation savings. No CPU, allocation, RSS, lock-wait or latency improvement is established without matched target measurements.

Therefore describe PR #138 as a lock-scope/read-model consolidation, not as a reduction in full LiveTelemetry clones or LAN-vector copy count. Retain the implementation only if its behavioral tests pass and target measurements do not show a regression.

## 2026-12-04 21:50 UTC — range-diff and reusable snapshot branch inventory

### #99 / #125 / #119 range-diff

GitHub compare from common ancestor `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`:
- #99 contributes 41 unique commits; #125 contributes 149. #119 is a four-commit geo/sync extension of #125 and is the current #99 base; compare #119 → #99 is 41 ahead / 153 behind.
- #99 paths: `src/config_gen.rs`, `src/store.rs`, `src/tg_bot.rs`, `src/tg_bot/menus.rs`, `src/tg_bot/tests.rs`.
- #125 paths: `.github/workflows/ci.yml`, `.gitignore`, `src/ai_doctor.rs`, `src/api.rs`, `src/crypto_gen.rs`, `src/diagnostics.rs`, `src/mcp.rs`, `src/smart_detect.rs`, `src/tg_bot.rs`, `src/tg_bot/tests.rs`, `src/ubus_bridge.rs`.
- Shared paths: `src/tg_bot.rs` and `src/tg_bot/tests.rs`. #99-only paths: `src/config_gen.rs`, `src/store.rs`, `src/tg_bot/menus.rs`. The two shared Telegram files require function-level conflict resolution; never overwrite whole files.

The #99 delta groups into borrowed Telegram event polling/notification-policy extraction; section/source/server/device/guest projections; ordered HashSet membership that preserves first-seen output; detached server-subscription export inputs; and Core-config projection parity. Preserve event de-duplication, notification/quiet-hours order, locale behavior, user-visible ordering, discovery fallback, registry overlays, live-MAC precedence, first-match routing, pagination/truncation and transaction semantics.

### Existing read-model branches

The older branches already contain the next snapshot implementations:
- #97 (`156517fdfdb93fea1d32f5c13c0bab04aaf09ea0`, exact-head run `47393619910` 4/4 PASS): Doctor/AI Doctor/FakeIP projections in `src/diagnostics.rs` and inert projection defaults in `src/store.rs`.
- #98 (`8e71835dc22eb2db7c793b5a215704ef00f2db05`, exact-head run `47393635533` 4/4 PASS): UBUS Leak Check settings snapshot in `src/ubus_bridge.rs`, plus related diagnostics/store projection changes.
- #100 (`ab107d3fbc969070fc43e66385296146f1a6720d`, exact-head run `47392969543` 4/4 PASS): API bootstrap snapshot, isolated to `src/api.rs`.

Pairwise comparisons show #97 and #98 diverged from common base `96d2a1b`; both modify `src/store.rs` and diagnostics, while #98 additionally modifies UBUS. #100 is a three-commit API-only sibling from `96d2a1b`. These successful runs are old-parent evidence only. Rebase after #119/#99 reconciliation; combine #97 and #98 by selecting one canonical `GlobalSettings::projection_base` / `RouterStoreData::empty_base` implementation and preserving both diagnostic/UBUS parity suites. Port #100 separately.

No new source branch, merge, force-push, file deletion, package promotion or deployment was performed during this mapping.

## 22. Parent-stack range map and redundant geo/sync branch closure — 2026-12-04 21:45 UTC

### Range evidence from common ancestor `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`

- Current #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372` contributes 41 commits across five files: `src/config_gen.rs` (+134/-2), `src/store.rs` (+23), `src/tg_bot.rs` (+361/-243), `src/tg_bot/menus.rs` (+1204/-329) and `src/tg_bot/tests.rs` (+48).
- Qualified #125 head `15877bf2b6f4e42f69e6080e60665ee2d5b862d0` contributes 149 commits across eleven files: CI, `.gitignore`, AI Doctor, API, crypto generation, diagnostics, MCP, Smart Detect, Telegram observer/tests and UBUS bridge.
- The direct changed-file overlap between those two ranges is `src/tg_bot.rs` and `src/tg_bot/tests.rs`. This is a first conflict map, not proof that semantic integration is trivial: inspect commit order, lock behavior, feature gates, side effects and tests.

### Existing architecture child #119

PR #119 is four commits on top of #125: `8dfdf358` extracts geo and portable synchronization primitives; `b432edf9` projects server-client and guest menu snapshots; `bc9554b9` applies rustfmt; `411f4d83` fixes the Telegram locale in the guest projection test. It changes CI, `config_gen.rs`, `geo.rs`, `main.rs`, `platform.rs`, `store.rs`, `sync_primitives.rs` and `tg_bot/menus.rs`. Exact-head run `47421169815` passed 4/4 including ARM64. It remains Draft because it is based on the earlier #125/#99 parent. When integrating current #99, review the additional overlap in `config_gen.rs`, `store.rs` and `tg_bot/menus.rs`.

### Duplicate PR #137 decision

PR #137 was closed without merge after comparing raw Git blob SHAs against #119:

- `src/geo.rs`: `2839bd11be225ce3c354ee17babe9c3da2abeba2`.
- `src/sync_primitives.rs`: `7c1c1d7660e45295dc2340f7ca57da675c286837`.
- `src/config_gen.rs`: `29d9daa5f52ac5059d503bce2e1d9c37eb755bfe`.
- `src/main.rs`: `a30ca3f61ff522ce722d5409f653f858d0d4d823`.
- `src/platform.rs`: `cf57f6f2514f76c179a7b32cbe1b6f0e4708af25`.
- `src/store.rs`: `4245ca46418eacec2d62bb8e330d5dd0af98c25e`.

The CI workflow difference was one comment; the #137 Telegram menu diff was formatting-only. Its stale-parent run failed against mismatched snapshot API/test shapes. No unique functional change was discarded; keep the branch for history and use #119 as the canonical candidate.

### Current exact-head state and integration order

- #99 exact head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run `47427285511`: 4/4 PASS, including ARMv6/ARMv7 and separate ARM64 package. ARM64 artifact `15893182138`; package source/tested SHA, ELF architecture, payload identity and checksum evidence passed. This does not resolve the dirty base.
- #138 exact head `b87645a3fa73eec425446de133386d70f4d93a3f`, run `47429563614`: still active at the last live check, with ARMv6/ARMv7 package qualification in progress. Do not modify the branch while that run is active.
- #42 remains the canonical docs branch. #138 still carries duplicate ROADMAP/STATUS/ENGINEERING_NOTES files; remove them only after the current CI run is terminal and preserve the canonical content on #42.

Integrate parent-first: port the 41 #99 commits onto the qualified #125 parent; reconcile #119's four commits with the overlapping Rust files; then port #138's device/config projection after its package qualification. Run combined exact-head CI after integration. Do not force-push or merge production branches as part of this audit.

## 2026-12-04 21:54 UTC — PR #138 documentation-scope cleanup

PR #138's previous exact head `b87645a3fa73eec425446de133386d70f4d93a3f` completed run `47429563614` with 4/4 PASS, including the separate ARM64 package. Only after that run reached terminal success, the three duplicate project docs (`ROADMAP.md`, `PROJECT_STATUS.md`, `ENGINEERING_NOTES.md`) were deleted from the feature branch. Canonical copies remain on PR #42.

Current PR #138 head is `1a2ba68751059175ce50a1cd9dbb81349d33be49`, 14 commits ahead / 0 behind its #99 base. Its current diff is code-only and limited to `src/config_gen.rs` (+177), `src/store.rs` (+6/-1) and `src/tg_bot/menus.rs` (+195/-178). Exact-head run `47432938522` is in progress; the earlier 4/4 result does not qualify this new head. No further branch edits should be made until this run is terminal.

## 2026-12-04 21:55 UTC — device snapshot and Core projection review

Read-only review of PR #138 code-only head `1a2ba68751059175ce50a1cd9dbb81349d33be49`:

- `DeviceCollectionSnapshot` copies only the LAN view inputs: device-registry metadata, first-match routed-section map, excluded-IP membership, section labels and the first six visible section buttons. It then merges the detached `LiveTelemetry::lan_devices` vector, lets a non-empty live MAC win over registry MAC, applies registry name/static-lease metadata, and sorts by IP.
- List/detail/WoL paths release the store read guard before copying live LAN devices and before any Core/WoL call. Empty live lists fall back to `discover_lan_devices()` after the guards are released.
- `handle_dev_section` and `handle_dev_block` still clone the full store intentionally because they construct a checked mutation candidate for `commit_and_reload`. Do not replace these with read-only projections.
- The common snapshot also builds detail-only fields for list/WoL callers. This is a possible small allocation cost, but the maps/sets are bounded by current registry/section data. Do not split it into more DTOs unless same-device measurements show the extra work is material.
- `core_config_projection()` now copies only `telegram.bot_proxy_section`, not bot credentials or managed-router tokens. Its parity test populates bot token, admin IDs, webhook secret and managed-router API token, asserts the projection contains only the proxy-section field, and compares full-store versus projected Core config output.
- Existing device tests cover live-MAC precedence, registry metadata, first-section route selection, excluded-IP handling, visible-section order/limit and deterministic IP ordering.

No benchmark has been run. The demonstrated change is narrower copying with parity coverage, not a measured runtime speedup.

## 2026-12-04 21:55 UTC — verified artifacts and branch source comparison

### PR #138 exact artifact

- Code-bearing head `b87645a3fa73eec425446de133386d70f4d93a3f`, run `47429563614`, completed 4/4. Artifact `15894500279` was downloaded and inspected independently.
- Artifact ZIP SHA-256 `852c7c11a75f055ac469094fd6121087f6bd02f2ca0763a96b1e426b6dacd9cf`; `source_commit` and `tested_source_commit` both equal `b87645a3`.
- Embedded binary SHA-256 `6f334c3cebccf1c737fd9ed47bb5be733ad0f96606f92af49efd8342ff516e21`; APK SHA-256 `0e409490f2993115d85ed732275b1a634988fee84b15f126b190db1494428689`; IPK SHA-256 `cf03bf79c30935c27f0a0ff743fe29e56e6d58d243dce82a75d5889b0518b4ca`.
- APK and IPK contain the same 5,174,728-byte executable. ELF is AArch64 and has no `INTERP` program header; all archive `SHA256SUMS` entries match.
- Current branch head `1a2ba68751059175ce50a1cd9dbb81349d33be49` removes duplicate docs only. Blob SHAs of `src/config_gen.rs`, `src/store.rs` and `src/tg_bot/menus.rs` are unchanged from `b87645a3`; run `47432938522` is the required exact-head rerun.

### #99 / #119 / #137 source reconciliation

- #99 and #119 share merge base `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`; #99 has 41 unique commits, #119 has 153. Net #99 delta against #119 touches `config_gen.rs`, `store.rs`, `tg_bot.rs`, `tg_bot/menus.rs` and `tg_bot/tests.rs`. Three files are high-risk overlaps; do not replace them wholesale.
- The six source extraction files `src/geo.rs`, `src/sync_primitives.rs`, `src/main.rs`, `src/platform.rs`, `src/store.rs` and `src/config_gen.rs` are byte-identical between #119 and closed #137. Their remaining branch differences are `.github/workflows/ci.yml` and `.gitignore`; #119 passed 4/4 on exact head, so retain #119 as the canonical geo/sync source.
- #119's tree contains zero tracked `.lmo` files. Its wildcard `*.lmo` ignore rule therefore hides no current tracked asset; PO/POT sources remain tracked.
- Static scan of `src/tg_bot/menus.rs`: #125 has 41 full-store clone expressions and 10 full-live clone expressions; #119 has 39 and 10; #99 has 23 full-store clones and zero full-live clones. #99's remaining 23 full-store clones are checked mutation/transaction paths.
- #99's observer now borrows data and live read guards across synchronous notification derivation, then releases them before Core requests, certificate I/O and outbox writes. #119 uses a detached observer projection. This is an allocation-vs-lock-hold trade-off: measure both wait/hold time and allocations before choosing the combined observer. A narrow DTO built under the lock and processed after release is a possible design, not an assumed improvement.
- #119's diagnostic branch still contains full-store/live clones in `run_ai_doctor_with_core`, `run_fakeip_probe` and `run_leak_check`; the v4 telemetry DTO does not eliminate those separate paths. Existing #97/#98 read-model implementations should be reviewed and reused rather than reimplemented, after their projection-base overlap is reconciled.


## 2026-12-05 — PR #138 exact-head artifact verification and docs deduplication

- Original device-projection source head: b87645a3fa73eec425446de133386d70f4d93a3f; run 47429563614 completed 4/4 PASS. Rust Full/Light, Clippy, unit tests, service-probe prerequisites, Pure-Rust/musl audit, MIPS32, cross-target checks, ARMv6/ARMv7 package build, ShellCheck/Packager and Frontend/Locale all passed.
- ARM64 artifact ID 15894500279, name product-openwrt-aarch64-2.0.0-ci-b87645a3fa73eec425446de133386d70f4d93a3f, archive SHA-256 852c7c11a75f055ac469094fd6121087f6bd02f2ca0763a96b1e426b6dacd9cf.
- Downloaded and inspected the artifact ZIP. build-info.txt binds source_commit and tested_source_commit to b87645a; target is aarch64-musl; binary SHA-256 is 6f334c3cebccf1c737fd9ed47bb5be733ad0f96606f92af49efd8342ff516e21. ELF header is 64-bit AArch64; program headers contain no dynamic interpreter; all six artifact entries passed independent sha256sum -c SHA256SUMS.
- Rust job logs confirm Full/Light OpenWrt APK/IPK and Entware tarballs were built for ARMv6 and ARMv7. These were build outputs in the CI job; the persisted qualification artifact is the ARM64 bundle.
- The duplicate docs/project/ROADMAP.md, PROJECT_STATUS.md and ENGINEERING_NOTES.md were removed from the #138 branch after the original source-head CI completed. Canonical documentation remains in PR #42.
- Current #138 branch head is 1a2ba68751059175ce50a1cd9dbb81349d33be49; its diff is code-only and limited to src/config_gen.rs, src/store.rs and src/tg_bot/menus.rs. Exact-head run 47432938522 is in progress; do not infer qualification from the prior head's green run.
- Current branch graph: 58 open PRs, at least 100 listed branches. #99 targets #119 but is diverged 41 ahead / 153 behind from 33e61a5; #138 is 14 ahead / 0 behind #99. #137 is closed unmerged and #119 is the canonical geo/sync candidate.

### Performance interpretation — avoid overclaiming

- #138 shortens the critical section overlap: it builds the store projection and releases that guard before reading the live LAN-device vector; discovery, registry merge, sorting and rendering run after the read guards are released.
- This is not a reduction in the number of LAN-vector copies, and it does not prove a runtime speedup. The shared snapshot also constructs detail-only indexes on list/WOL paths.
- Store and live snapshots are captured separately, so a concurrent write can produce an eventually consistent cross-store view. If strict coherence is required, add an explicit revision check or bounded retry rather than holding both locks across slow work.
- Keep all 23 checked full-store mutation candidates until a versioned transaction contract rejects stale candidates and regression tests prove that concurrent edits cannot overwrite newer state.


## 23. #99/#119 menu projection convergence review — 2026-12-04 21:57 UTC

### Byte-level/function-level overlap review

The current #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372` and #119 head `411f4d83271227398341a1663647505361e25280` were compared at the source-function level:

- The `ServerClientListEntry` / `ServerClientsViewSnapshot` definitions are byte-identical.
- `render_server_clients`, `render_guest_view` and `handle_parental_toggle` are byte-identical.
- #99 adds `ServerDetailViewSnapshot`; its `render_server_view` reads only the server fields needed by the screen. The #119 version still clones the complete `RouterStoreData`. Preserve the #99 implementation.
- #99's `menus.rs` contains the newer device/source/section projections. Do not layer #119's server/guest projection commit on top as a second implementation.
- In `store.rs`, retain #119's portable-atomic extraction/re-export and add #99's `core_config_projection()`. In `config_gen.rs`, retain the #119 geo boundary while adding #99's detached subscription payload helper and projection parity tests.
- Preserve #99's `BotNotificationPolicy`, borrowed observer snapshot and focused notification-policy tests in `tg_bot.rs` / `tg_bot/tests.rs`.

This is a source-selection map, not a merged result. The combined head still requires Full/Light, Clippy, tests, cross-target and package qualification.

### PR #138 snapshot cost review

Current #138 head at the last observation: `1a2ba68751059175ce50a1cd9dbb81349d33be49`, 14 commits ahead / 0 behind #99; exact-head run `47432938522` is active.

The unified `DeviceCollectionSnapshot::from_store()` builds registry and route maps plus `excluded_ips`, `section_labels` and `visible_sections`. However, `render_devices_list`, `handle_dev_wol` and `handle_wol_command` consume only locale and device collection; the three detail-only collections are used by `render_device_view`. This is a concrete avoidable allocation cost on list/WoL paths. Keep the shared collection projection small and construct a detail context only for `render_device_view`, unless a matched-device benchmark shows the unified snapshot is cheaper.

Preferred resolution: acquire both read guards in the established `data` → `live` order, clone minimal raw registry/section inputs plus `live.lan_devices`, and release both guards. Build route/exclusion/label indexes, merge/sort devices and render only afterward. Keep detail-only indexes out of list/WoL snapshots. Never hold guards across discovery, formatting or Core calls.


## Build-system correctness — SOURCE_DATE_EPOCH reproducibility audit

- `tools/build_openwrt_pkg.py` and `tools/build_entware_pkg.py` fall back to `int(time.time())` when `SOURCE_DATE_EPOCH` is absent. `build.sh` invokes both packagers without setting it, and the release workflow has no corresponding setting. Same-source release builds can therefore produce different archive bytes and SHA-256 values.
- `tools/test_openwrt_pkg.py` sets a fixed epoch for one package-build test but does not compare two builds. `tools/test_entware_pkg.py` already performs a two-build byte-identity check under a fixed epoch.
- Minimal fix: derive/export `SOURCE_DATE_EPOCH` from the exact checked-out Git commit timestamp in the release build path; use a fixed documented fallback for source archives and direct packager invocation. Never silently fall back to wall-clock time.
- Add a repeat-build byte-identity test for both IPK and APK, preserving the existing Entware determinism test. Verify `Installed-Size` semantics against upstream `ipkg-build` before changing the current payload-size calculation.
- Build-vs-adopt: OpenWrt upstream uses `scripts/ipkg-build` and host `apk mkpkg`. The current Python packager also stages product-specific payloads/hooks and validates ELF ABI; replacing it wholesale would add SDK/host-tool requirements while removing only the archive-writing portion. First add pinned official-tool compatibility validation, then measure host-tool cost on the ARM64 runner.
- No packaging code was changed in this audit. This is a verified follow-up, not a claimed fix.


## 2026-12-04 — reusable diagnostic/API projection source audit

All three existing PRs passed their own old-parent exact-head CI (4/4), but none qualifies a #119-based combined head:
- #97 head `156517fdfdb93fea1d32f5c13c0bab04aaf09ea0`, run `47393619910`.
- #98 head `8e71835dc22eb2db7c793b5a215704ef00f2db05`, run `47393635533`.
- #100 head `ab107d3fbc969070fc43e66385296146f1a6720d`, run `47392969543`.

### #97 diagnostics is the stronger reusable implementation

- Its `src/diagnostics.rs` adds `DoctorLiveSnapshot`, `AiDoctorSnapshot`, `LeakCheckSnapshot` and `SpeedtestStatusSnapshot`.
- `run_local_doctor_with_core` builds the detached store projection with `build_doctor_store_snapshot`, copies only the required live telemetry through `DoctorLiveSnapshot`, then performs platform/file/Core work after releasing the read guards.
- `run_leak_check` uses `build_leak_check_snapshot`; `run_fakeip_probe` uses `build_fakeip_probe_store_snapshot`. Both build owned settings/input snapshots before network, Core and filesystem work.
- Static scan of the complete #97 diagnostics file: 7 full-store clone expressions and zero full-live clone expressions. The remaining store clones are in other paths and must be reviewed individually.

### #98 contributes one UBUS-only snapshot

- #98's `src/diagnostics.rs` is older than #97's: it lacks the Doctor/AI Doctor/Leak Check snapshot types and has 11 full-store plus 3 full-live clone expressions. Do not copy it over #97.
- #98's `src/ubus_bridge.rs` adds `LeakCheckSettingsSnapshot`, a five-field DTO (`fakeip_inet4_range`, `fakeip_enabled`, `lang`, `dns_type`, first `dns_server`). It is captured under the store read guard, then used after release while DNS/Core/network probes run. The UBUS bridge scan falls from 17 full-store / 3 full-live clone expressions in #97 to 16 / 2 in #98.
- #119's current UBUS bridge lacks this exact DTO and has 16 full-store / 3 full-live clone expressions. Port the UBUS snapshot/finalizer by symbol, with payload parity tests, rather than taking the full #98 bridge file.

### Reuse #119's existing store base; do not duplicate it

- #97 and #98 `src/store.rs` are byte-identical (`26a612f03e3fb13d74c7854a53083a9706af947a`).
- #119's `src/store.rs` has a different overall blob, but `GlobalSettings::projection_base()` and `RouterStoreData::empty_base()` are byte-identical to #97/#98. No second projection-base implementation is needed.

### #100 API bootstrap is a lock-scope trade-off

- #100 changes only `src/api.rs`. Its bootstrap handler replaces a full `state.data.read().await.clone()` with a borrowed read guard passed to `redact_store_for_bootstrap`.
- This removes the Rust Store deep clone, but JSON construction/redaction now runs while the read guard is held. There is no await or external I/O inside that scope; measure writer wait/hold time before treating it as an unconditional performance win. A small bootstrap DTO is an alternative only if the measured lock duration justifies it.

### Port order after the parent stack is stable

Use #119 as the base; reuse #97 diagnostics projections, add only #98's UBUS snapshot, then evaluate #100's API borrow path. Preserve the #119 store helpers. Do not cherry-pick whole diagnostics/UBUS/API files, and rerun all exact-head Full/Light, integration and target-package checks after reconciliation.


## 2026-12-05 — function-level reconciliation map for #99 onto #119

The merge base is 33e61a5d2216928c8a23617a5a1142f6dcdb5e55. #119 is a 153-commit descendant of that base; #99 is a separate 41-commit descendant. The current #119 → #99 comparison is therefore 41 ahead / 153 behind, not a fast-forward.

### Cleanly portable paths

- src/config_gen.rs: both #99 hunks apply to #119 by exact context. #119's geo extraction and compatibility re-export are in a different region; retain them and add #99's detached server-subscription payload builder.
- src/store.rs: #99's Core-config projection hunk applies cleanly after #119's portable atomic extraction. Preserve the neutral sync_primitives module and the store compatibility re-export.
- src/tg_bot/tests.rs: #99's notification-policy parity test and #119's event-slice test updates are independent; retain both suites.

### Telegram menu overlap

- #119 already contains ServerClientListEntry / ServerClientsViewSnapshot and GuestModeViewSnapshot, including their read-only renderers. The corresponding #99 definitions/renderers are functionally the same projection. Keep one canonical implementation from #119; do not duplicate the types or render functions.
- #99's imports must be unioned with #119's InboundClient and server-subscription imports. Preserve HashMap/HashSet and build_router_subscription_payload_from_snapshot usage.
- The remaining #99 menu hunks cover source/section/server/device projections, ordered deduplication, and Core-config rendering. These should be ported while retaining #119's server-client and guest-view implementation.
- The device snapshot tests were inserted at a location that #119 has since extended with server-client tests. Preserve both test groups by placing device_collection_snapshot_tests alongside the other projection tests; do not replace the entire test module.

### Telegram event-observer overlap

- #119 introduces BotEventObserverStoreSnapshot and changes collect_observed_event_notifications to accept an event slice. Keep that narrow projection and slice API; reverting to a full LiveTelemetry or RouterStoreData clone would undo qualified work.
- #99 introduces BotNotificationPolicy and a larger observer/outbox refactor. Inspection shows the policy duplicates should_emit_notification_at / notify_if_enabled semantics already used by #119; #119 snapshots only consumed Telegram flags and releases guards before notification/outbox work. Keep #119's observer implementation and skip #99's tg_bot.rs rewrite plus its BotNotificationPolicy-only parity test unless a concrete behavior difference is found.
- Keep network/Core and filesystem/certificate probes after releasing store/live guards. Preserve notification ordering, quiet-hours behavior, event deduplication, restart rate limits, subscription counts and parental/Smart Detect notices.
- This function is the main semantic conflict. A textual patch is not sufficient; add parity tests that compare the combined observer's notification decisions and event cursor behavior against the established helpers.

### Integration procedure

1. Build a single merge candidate with #119 as first parent and #99 as second parent, using the five-file conflict map above.
2. Keep the candidate isolated; do not force-update either source branch while the merge tree is unverified.
3. Run rustfmt, Full/Light Clippy and tests, feature-gate checks, service-probe, Pure-Rust/musl, MIPS32 and ARMv6/ARMv7/ARM64 package qualification on the exact combined SHA.
4. Only after the combined candidate is green should #138 be rebased/ported onto it and qualified again.


## 2026-12-05 — full transaction publication audit and projection cost correction

### Transaction publication race — confirmed from source

- At #138 head `1a2ba68751059175ce50a1cd9dbb81349d33be49`, `src/transaction.rs` acquires `commit_lock` at line 799, then validates/compiles the already-owned candidate in `spawn_blocking` (803–819). It later acquires `state.data.write()` at line 824 and swaps the candidate into the live store at line 829.
- Callers construct candidates before entering this function. Examples include API mutation helpers, UBUS imports and mutations, Telegram menu/fleet/ops handlers, Smart Detect, diagnostics, Core manager actions and snapshot import/reset/restore paths.
- `AppState::store_generation()` reads the atomic generation; `save_locked()` bumps it only when the persisted bytes change, and disk reload also bumps it. The transaction path does not capture an expected generation when the candidate is cloned and does not compare a revision before the swap.
- Therefore the mutex guarantees serialized publication, not freshness. Two candidates cloned from the same generation can be committed serially; the second may replace the first candidate's newer state. Validation and rollback do not prevent this lost-update race.
- This is existing shared transaction behavior, not a regression from #138. No transaction code was changed. Do not remove the checked candidate clones or introduce delta writes until a versioned-candidate contract is implemented across all call sites.
- Required fix: capture `store_generation` while holding the same data read guard used to clone; compare it under the data write guard immediately before publication; on mismatch return a conflict without touching persistent state, Core config or LKG. Add a deterministic two-candidate regression test. Explicit import, known-good restore, rollback and reset must declare whether they are conditional or intentional overwrite operations.
- The audit is broad but not yet a complete writer inventory: all 31 production Rust source paths were enumerated; transaction call sites were found across API, UBUS, Telegram, Smart Detect, diagnostics, Core manager, snapshots and CLI. Test/transport modules and external UCI/SSH reload paths still need explicit treatment in the implementation design.

### Core-config projection scope correction

- `RouterStoreData::core_config_projection()` omits UI/runtime collections and copies only Telegram `bot_proxy_section`; it still clones the entire `GlobalSettings`.
- `GlobalSettings` has 229 fields. A direct scan of `compile_core_config_with_wan6` found 58 settings fields referenced in the compiler body, with additional helper-mediated dependencies (effective DNS, IPv6/TUN and desync settings).
- The current projection is not a minimal settings DTO and no speedup from reducing `GlobalSettings` cloning is claimed. A narrower type must be based on a transitive dependency audit and populated Full/Light parity tests, not only direct textual references.

### #138 exact-head cleanup CI

- Current code-only head: `1a2ba68751059175ce50a1cd9dbb81349d33be49`; exact-head run `47432938522`.
- Frontend/Locale and ShellCheck/Packager jobs passed. The Rust qualification job was still building ARMv6/ARMv7 release binaries at the last successful poll; the prior code-bearing head `b87645a3fa73eec425446de133386d70f4d93a3f` passed 4/4 including ARM64 package provenance, but that result is not relabeled as exact-head evidence for the cleanup commit.
- The feature diff is code-only: `src/config_gen.rs`, `src/store.rs`, `src/tg_bot/menus.rs`. Three temporary branch-local docs copies were removed; canonical docs remain in PR #42.


## 2026-12-05 — PR #139 diagnostics and UBUS snapshot port

### Source and branch provenance

- Parent: PR #138 head `1a2ba68751059175ce50a1cd9dbb81349d33be49`.
- Child: PR #139 head `d9d807cba2bf5f3f48e4fc6378fa7905c81fe3a9`, exact base #138 head, compare 2 ahead / 0 behind.
- Only changed paths: `src/diagnostics.rs` (+894 / -63) and `src/ubus_bridge.rs` (+151 / -49).
- Source implementations were ported from #97 (diagnostics) and #98 (UBUS leak check), whose own exact-head runs `47393619910` and `47393635533` passed on their older parents. These runs do not qualify the combined branch.
- Patch application was checked against the exact #138 source. Nineteen of 24 #97 diagnostics hunks applied; five skipped hunks were exclusively three Route Explain changes and two associated Route Explain tests because the current parent has since replaced that code path. All seven #98 UBUS hunks applied exactly.
- The #97 `src/store.rs` changes were not copied: the current parent already contains byte-compatible `GlobalSettings::projection_base()` and `RouterStoreData::empty_base()`, plus its newer Core-config projection.

### New diagnostic read models

1. **Local Doctor:** `build_doctor_store_snapshot` constructs an inert, field-limited store projection; `DoctorLiveSnapshot` copies scalar state and collection counts rather than cloning full telemetry vectors. The existing report assembly helpers are preserved through a snapshot-aware entrypoint.
2. **AI Doctor:** `build_ai_doctor_snapshot` copies provider/model/proxy mode, enabled section display strings and the required live counters/PID/uptime. It releases the store guard before acquiring the live guard.
3. **Leak Check:** `build_leak_check_store_snapshot` copies only the DNS/FakeIP/IPv6/WebRTC settings, the first usable enabled outbound IPv6 candidate and the Telegram notification policy fields. `build_leak_check_snapshot` copies only `core_running` and `nft_table_active` from live telemetry.
4. **FakeIP probe:** `build_fakeip_probe_store_snapshot` copies the Core config path, FakeIP/IPv6/DNS/Selective-TProxy settings and only the section flags/action fields needed by the probe.

The Local Doctor/Leak Check compatibility projections still use `RouterStoreData` to avoid rewriting a large transitive helper graph. Collections whose only consumer is `is_empty()` are represented by a one-item sentinel. This is a bounded copy reduction, not yet the final ideal typed-DTO architecture; each sentinel use must remain covered by tests and field-use audits.

### UBUS Leak Check

- `LeakCheckSettingsSnapshot` replaces the full `RouterStoreData` copy with the exact settings consumed by the payload finalizer.
- `first_dns_address` borrows the first string directly from the DNS result instead of cloning the entire address array and its values.
- The route group is resolved using the optional proxies map while the store guard is held briefly; the guard is released before Core exit-IP probing.
- Live state is reduced to the single `core_running` boolean.
- Tests cover settings extraction/default DNS, first-address edge cases, route leaf fallback, and preservation of the base payload including nested IPv6 leak data.

### Qualification and limitations

- Exact child run `47435244396`: ShellCheck/Packager passed; Frontend/Locale was still running; Rust job had not yet appeared at last poll. Parent #138 exact-head run `47432938522`: Frontend and ShellCheck passed; ARMv6/ARMv7 packaging was still running.
- No claim of runtime percentage improvement. Measure allocation bytes/count, RSS, lock wait/hold and diagnostic p50/p95 on the same target before/after.
- Store and live snapshots are separate reads and not one atomic cross-store revision. Preserve short guards and explicitly accept eventual consistency or add a revision check.
- No dependency or schema change; no file deletion; no merge or deployment.


### Revision semantics caveat — 2026-12-05

A deeper check found that the existing `store_generation` cannot simply be adopted as the transaction's optimistic revision:

- `AppState::save_locked()` advances it only when `write_store_json_if_changed` reports changed disk bytes. A successful in-memory candidate publication that serializes to the already-current disk bytes does not necessarily advance it.
- `reload_from_disk` advances the counter, but that does not prove that every direct in-memory writer advances it at mutation time.
- Therefore the required transaction fix is not merely to read the existing atomic before/after clone. It needs a dedicated monotonic in-memory revision (or a fully redefined generation) that advances on every `RouterStoreData` publication while the write lock is held. Candidate clone and revision capture must be one read-locked operation; compare-and-publish must be one write-locked operation.
- Audit direct write-guard mutations and any dirty/save split. If a writer can release the data write guard before revision advancement, the compare-and-swap remains racy. The revision must be advanced in the same critical section as the mutation.
- No code change was made; this narrows the design requirement and avoids relying on an incomplete version counter.


## 2026-12-04 — upstream build-vs-adopt review

### MCP: official `rmcp` is credible, but not a drop-in

- Tachyon's `src/mcp.rs` is a 643-line custom JSON-RPC server for `/mcp` HTTP and `tachyon mcp` stdio. It advertises `protocolVersion: 2024-11-05` and implements a deliberately small surface (initialize, tools/list, tools/call, resources/list/read and notifications/initialized). The project currently has no `rmcp` dependency.
- Official `modelcontextprotocol/rust-sdk` release `rmcp-v3.12.1` was published 2026-12-02. Its README says it implements stable MCP `2026-07-28` and remains compatible with `2025-11-25` and earlier. Its 3.x transport documentation explicitly says the legacy two-endpoint HTTP+SSE transport from `2024-11-05` is intentionally not provided; Streamable HTTP is the supported replacement.
- The SDK manifest declares Rust 1.88 MSRV. Its `server` feature brings `schemars`, `pastey` and `uuid`; Streamable HTTP adds `http`, `http-body`, `http-body-util`, `bytes`, `sse-stream`, `tokio-stream`, `rand` and Tower integration. The crate also has non-optional `futures`, `indexmap`, `tracing`, `tokio-util`, `thiserror`, `jiff`, Unicode helpers and `sha2 0.11`. Tachyon already uses `sha2 0.10`, `base64 0.22` and `rand 0.8`, so version duplication is likely. Exact transitive cost still requires a feature-minimal `cargo tree` prototype.
- The SDK would replace protocol/transport plumbing, not the domain tool implementations; expected line-count reduction is therefore much smaller than the 643-line file suggests. Adoption would also require testing ChatGPT connector compatibility, protocol negotiation, stateless Streamable HTTP, stdio, auth/error parity and legacy clients.
- Decision: retain the existing adapter for now. If a prototype is justified, use `default-features = false` and only the server/transport features actually required; compare exact Full/Light dependency trees, MIPS32 and ARMv6/ARMv7 musl builds, binary size, peak RSS and compile time before replacing anything.

### UBUS and package builders

- OpenWrt's `uhttpd-mod-ubus` is explicitly an HTTP/JSON-RPC proxy for ubus and depends on `uhttpd`, `libubus` and `libblobmsg-json`. It can be considered for an OpenWrt-only HTTP edge, but it does not replace Tachyon's Rust domain UBUS adapter and does not preserve the Entware deployment path.
- Upstream OpenWrt `scripts/ipkg-build` honors `SOURCE_DATE_EPOCH`, but uses `date` when the variable is absent. Alpine `apk` generation commands also recognize `SOURCE_DATE_EPOCH`. Keep the current staging/packaging flow until a native-tool prototype proves smaller and compatible; make the source epoch explicit in the release build instead of assuming the native tools are reproducible by default.

Upstream references reviewed:
- `https://github.com/modelcontextprotocol/rust-sdk/releases/tag/rmcp-v3.12.1`
- `https://github.com/modelcontextprotocol/rust-sdk`
- `https://github.com/openwrt/openwrt/blob/main/package/network/services/uhttpd/Makefile`
- `https://github.com/openwrt/openwrt/blob/main/scripts/ipkg-build`
- `https://github.com/alpinelinux/apk-tools/blob/master/doc/apk.8.scd`

## 2026-12-05 — diagnostic projection consolidation on #119

### Exact source integration

- Parent before port: #119 head 411f4d83271227398341a1663647505361e25280; new head: e851fc7d34c5d866aa8f9e1a67e93733d047e31d.
- Reused #97 src/diagnostics.rs implementation by exact-context patching: 19 hunks applied. Five hunks were skipped because #119 already had the improved route-explain projection_base()/empty_base() behavior and equivalent inert-default tests. No older #97 src/store.rs was copied.
- Reused #98 src/ubus_bridge.rs implementation by exact-context patching: all seven hunks applied. The #98 diagnostics/store changes were not copied; only LeakCheckSettingsSnapshot, first_dns_address, finalizer/run-path changes and tests were adopted.
- The existing #119 geo/sync modules, compatibility re-exports, store projection helpers, Telegram projections and route-explain behavior remain intact.

### Static source-count result

- src/diagnostics.rs: full state.data.read().await.clone() sites 11 → 7; full state.live.read().await.clone() sites 3 → 0.
- src/ubus_bridge.rs: full store clone sites 16 → 15; full live clone sites 3 → 2.
- The UBUS leak-check path now snapshots five required settings plus core_running; it no longer clones the full store or telemetry for that operation.
- These are structural clone-site counts. No allocation, latency, CPU, RSS or lock-wait improvement has been measured, so no runtime speedup is claimed.

### Qualification

- New head e851fc7d34c5d866aa8f9e1a67e93733d047e31d, push run 47435173331: Frontend/Locale and ShellCheck/Packager passed; Rust/Clippy was still running at the last poll. Unit tests, service-probe, Pure-Rust/musl, MIPS32, cross-target and package gates were not yet terminal.
- Previous #119 head 411f4d8 passed 4/4 in run 47421169815; that does not qualify the new source changes.

### Next bounded UBUS candidate

- execute_pure_rust_tachyon_cli clones full RouterStoreData before dispatching check_fakeip, then also clones full LiveTelemetry for later routes. The check_fakeip arm uses only FakeIP settings/section flags and does not use the full live snapshot; it can be routed through the now-tested FakeIP store projection plus a two-scalar live snapshot before the generic clones.
- Verify that check_fakeip is not claimed by the lightweight/components/DNS-fuzzer dispatchers, preserve CLI exit/output semantics, and add a command-level parity test. Do not call the REST FakeIP probe directly: it also performs proxy exit-IP curls and is not the same UBUS command contract.

### Deferred API path

- #100 replaces the full store clone with JSON redaction while holding a store read guard. It may reduce copied state but lengthen writer-blocking time; keep it deferred until same-device read/write lock wait and hold measurements exist.


### Candidate centralization for revision tracking — design option, not implementation

A potentially simpler implementation is a small versioned wrapper around the canonical Tokio store lock:

- Keep the existing `store_generation` for watchdog invalidation and disk reload/write semantics.
- Add a distinct in-memory `store_revision` owned by the wrapper.
- Its write method returns a custom guard over `tokio::sync::RwLockWriteGuard`. The guard marks itself dirty on first `DerefMut` and increments `store_revision` in `Drop` before the inner write guard is released. This makes revision advancement part of the same exclusive critical section as every direct mutation.
- A candidate snapshot helper acquires the read guard, reads the revision and clones the store under that same guard. The transaction acquires the write guard, compares the expected revision before any mutable dereference, and only then swaps/persists.
- This could avoid fragile manual revision bumps at every direct writer site. It is not yet approved: first audit all access modes (`try_read`/`try_write`, owned/blocking guards, `get_mut`, explicit guard type signatures and any lock bypasses), preserve API compatibility, and add tests proving no mutation can escape revision tracking.
- A write guard that is acquired but never mutably dereferenced should not advance the revision. A mutably dereferenced guard may advance it even if the eventual operation is a no-op; that conservative conflict is preferable to a lost update, but its impact should be measured.


## 2026-12-05 — post-port clone inventory and next UBUS candidate

### Static clone inventory

- On #138 head `1a2ba68751059175ce50a1cd9dbb81349d33be49`, `src/diagnostics.rs` had 14 full Store/Live read-clone expressions. On #139 head `d9d807cba2bf5f3f48e4fc6378fa7905c81fe3a9`, seven remain. The seven removed are the full Local Doctor Store+Live copies, AI Doctor Store+Live copies, Leak Check Store+Live copies, and FakeIP probe Store copy.
- Remaining diagnostics full clones are in checked quick-fix/rollback operations (including the candidate/previous snapshot) and should not be removed without examining recovery and transaction semantics.
- UBUS `run_full_ubus_leak_check` no longer clones full Store or LiveTelemetry. The exact finalizer inputs are copied into `LeakCheckSettingsSnapshot`, `core_running` is read as one scalar, and only the first DNS address is borrowed. Other UBUS full clones remain in unrelated CLI/config/rollback/cache paths and need function-level audits; broad regex counts also include field-only clones and tests.

### Next candidate: `handle_config_validate`

- Current implementation clones the full `RouterStoreData` at `src/ubus_bridge.rs` and sends it to `validate_and_compile_store_sync` on a blocking worker.
- `validate_and_compile_store_sync` invokes `transaction::analyze_config_plan` and `config_gen::compile_core_config`.
- `analyze_config_plan_with_compiled` reads configuration fields only: settings; sections; conditions; outbound sources; balancers; outbound groups; servers; profiles; schedules. It does not read `guest_mode`, `device_registry` or `applied_migrations`.
- Existing `RouterStoreData::core_config_projection()` copies the configuration collections required by both the plan and compiler, including full settings, and omits UI/device/migration state. It is currently gated with `#[cfg(any(feature = "tg-bot", test))]`, so using it in the always-compiled UBUS validation path requires making the helper available in Light builds (the Telegram-only field copy is already feature-gated inside the method).
- Before changing the caller, add a populated Full/Light parity test comparing validation errors, warnings, summary counts and compiled Core JSON for full store vs projection. Include dangling references, enabled/disabled sources, balancers/groups, inbound servers, profiles/schedules, CIDR/TUN settings and local ruleset inputs.
- Keep the blocking-worker boundary: do not run the expensive plan/compiler while holding the Tokio store read guard. Snapshot under a short guard, then move the projection into `spawn_blocking`.
- This is a source-backed next candidate, not an implemented or measured optimization.

### Parent branch movement

- #138 advanced to `586d07f9085d6aeddc127638e5ef47409c5796fd` with a test-only `#[cfg(test)]` annotation in `src/tg_bot/menus.rs`. It does not overlap #139's two modified files.
- #139 remains at `d9d807cba2bf5f3f48e4fc6378fa7905c81fe3a9`; the parent moved two commits after its original base. The current comparison is 2 ahead / 2 behind with no changed-path overlap and GitHub reports mergeable. Do not rewrite the head while its CI is active.


## 2026-12-05 — PR #139 closure and #119 observer source review

### Why PR #139 was closed

PR #139 (`d9d807cba2bf5f3f48e4fc6378fa7905c81fe3a9`) was closed unmerged after comparing its implementation with PR #140 head `490597d73ab32f8c2d777a546aa1df4e08263e7b`:

- `build_doctor_store_snapshot`, `DoctorLiveSnapshot`, `assemble_doctor_report_with_platform_snapshot`, `build_ai_doctor_snapshot`, `AiDoctorSnapshot`, `build_leak_check_store_snapshot`, `build_leak_check_snapshot`, `LeakCheckSnapshot`, `build_fakeip_probe_store_snapshot`, `run_fakeip_probe` and `run_leak_check` were byte-identical.
- UBUS `LeakCheckSettingsSnapshot`, `first_dns_address`, `finalize_ubus_leak_check_payload` and `run_full_ubus_leak_check` were byte-identical.
- All snapshot-specific test names from #139 were present in #140; #140 also retained two Route Explain projection tests.
- Thus #139 added no unique behavior to the current parent-first stack. Its branch remains available for audit; no source change was discarded.

### Current #119 observer review

The latest #119 head is `7e68a8abbb34e144eee6403a5c0f33b453fc2f4f`. It now contains `BotNotificationPolicy` and queues notification events before performing network/filesystem checks. This source is not yet qualified.

Static inspection of `src/tg_bot.rs` found:
1. `pending_notifications` is used from the event, WAN, DNS, subscription, parental, smart-detect and certificate paths, but no declaration exists in the current file.
2. The initialization branch contains `return;        return;`, leaving an unreachable duplicate return.
3. `BotEventObserverStoreSnapshot::from_store` and `BotNotificationPolicy::from_config` both copy notification flags and quiet-hours values. The observer's projected `data.telegram` appears to be used only for language after policy extraction; retain only the language field in that projection if the full call-site audit confirms it.

A top-level PR comment `7425909154` records the compile/Clippy blockers and the redundant projection copies. No commit was made to #119 while its exact-head CI was active.

### Live qualification snapshot

- #119 head `7e68a8a`, run `47437289690`: ShellCheck/Packager PASS; Frontend/Locale running; Rust not yet reported.
- #140 head `54cf7a4`, run `47437403115`: ShellCheck/Packager PASS; Frontend/Locale running; Rust not yet reported. Previous #140 head `490597d`, run `47436957561`, failed Clippy; latest commit removed a duplicate `#[test]` attribute.
- #119 base branch advanced one commit after #140's recorded base `e851fc7`. Compare current #119 `7e68a8a` to #140 `54cf7a4`: 5 ahead / 1 behind, merge base `e851fc7`, changed paths remain the three #140 source files. GitHub reports #140 non-mergeable until parent-first reconciliation.
- #138 head `368c620`, run `47437228740`: ShellCheck PASS; Frontend running.


## 2026-12-05 — observer compile fix and notification projection refinement

- #119 head `538053ae482d9133ba63396617c9e8229eb35fb7` (`fix: restore Telegram observer snapshot integration and formatting`) declares `pending_notifications` after the initial observer setup return and removes the duplicated `return` from prior head `7e68a8a`.
- The latest exact-head run `47438190314`: ShellCheck/Packager and Frontend/Locale PASS; Rust job is in setup. The compile fix is source-verified but not yet CI-qualified.
- The observer projection at `BotEventObserverStoreSnapshot::from_store` currently copies `enabled`, multiple `notify_*` booleans, `language`, and quiet-hours fields into `data.telegram`. The same policy fields are also copied into `BotNotificationPolicy::from_config`.
- Field-use audit: `is_ru(&d)` consumes `data.telegram.language`; `collect_clash_node_switch_notifications_at` additionally reads `d.telegram.notify_server_switch`. Other copied notification booleans and quiet-hours fields are redundant once the observer uses `BotNotificationPolicy`.
- Safe simplification: pass `notification_policy.notify_server_switch` explicitly into `collect_clash_node_switch_notifications_at` (the test wrapper can continue to pass `d.telegram.notify_server_switch`), then keep only language in the observer store projection. This removes duplicate bool/string copies while preserving the switch-notification gate. Review comment `7425970937` records the proposal; no code change has been made yet.
- #140 remains at `54cf7a4`; exact-head run `47437403115` has ShellCheck/Frontend PASS and ARMv6/ARMv7 packaging in progress. Current #119 parent is `538053a`; #140 is 5 ahead / 3 behind with merge base `e851fc7`, so do not merge until parent-first reconciliation.
- #138 head `368c620`; run `47437228740` has Frontend/ShellCheck PASS and ARMv6/ARMv7 packaging in progress.


## 2026-12-05 — latest device projection lock-scope refinement

PR #138 head `55b1918339911d51154879290ffa10213402faa5` changes the device collection read path:

- `collect_device_snapshot` captures `DeviceCollectionSnapshot` and optional `DeviceDetailSnapshot` under the store read guard, then releases it.
- `collect_device_entries` separately acquires the live guard and projects `live.lan_devices` into display entries. It does not clone all `LiveTelemetry` or the whole LAN-device vector before projection.
- Live guard is released before fallback discovery, registry-only merging and sorting.
- `registry_only` now reserves `self.registry.len().saturating_sub(devices.len())` capacity to avoid avoidable vector growth.
- The previous simultaneous data->live read-lock scope is gone. Store and live views can represent adjacent moments; this eventual-consistency trade-off is acceptable for the device UI but must not be reused for mutation/transaction decisions.
- Exact-head run `47438524513`: ShellCheck/Packager and Frontend/Locale PASS; Rust job queued at last poll.


## 2026-12-05 — parent-first integration and device-detail projection

- Current parent PR #119 head: `3746405c03dca31fa2ecee9f19cc3f69df32467e`; exact-head run `47438613573` has ShellCheck/Packager and Frontend/Locale PASS, Rust tests in progress.
- PR #99's source changes are incorporated into #119. Its separate PR is stale-base/dirty and should be closed only after #119 exact-head qualification.
- Latest PR #138 head: `55b1918339911d51154879290ffa10213402faa5`. Its latest device snapshot releases the store guard before taking the live snapshot and preallocates registry-only entries.
- PR #143 ports only `src/tg_bot/menus.rs` from that latest source onto current #119 head. It introduces list-only `DeviceViewEntry` and detail-only `DeviceDetailSnapshot`; exact-head run `47439127978` is pending.
- Earlier attempts #140 and #142 were closed without merge because the parent incorporated their shared projection code and the latest #138 source superseded their menu implementation. PR #141, #137 and #139 are also closed without merge. Branches are retained for audit.
- No files were deleted. No upstream Core code, production router or installed package was modified.

## 2026-12-05 — device projection and observer integration review

### Compact device model

Ported the latest PR #138 `menus.rs` into the architecture candidate after a direct head-to-head diff confirmed that the file delta was confined to device snapshot code, device call sites and related tests. The new implementation:

- Retains only registry MAC and custom-name fields.
- Projects live `LanDevice` records into a small `DeviceViewEntry` containing fields rendered by Telegram; telemetry-only fields such as note/static-lease are not cloned.
- Uses `DeviceDetailSnapshot` for exclusion indexes, section labels and the first six section buttons only on detail views.
- Builds the IP membership index as `HashSet<&str>` over already-owned IP strings, avoiding a second allocation/copy of every live IP.
- Reserves registry-only capacity and performs registry merge/sort after lock release.
- The final #138 source commit `55b1918` deliberately releases the store guard before acquiring the live read guard for list/detail capture. This accepts a small eventual-consistency window between store and live telemetry rather than holding two locks or extending store-lock hold time. Discovery, registry merge and sorting remain after guard release. Mutation handlers take the checked store candidate first and then read live telemetry separately.

This is a defensible reduction in copied fields and unnecessary detail-index construction. It is not yet a measured CPU/RSS/latency improvement; benchmark on the target hardware before making that claim.

### Observer and Core config

The integrated observer now pairs `BotEventObserverStoreSnapshot` with `BotNotificationPolicy::from_config(&store.telegram)` under one store read guard, then reads only the live scalar fields plus events/honeypot records. The guards are released before notification outbox writes, Core `/proxies` requests and certificate file checks. Subscription node counts are projected directly rather than retaining full cached node vectors.

The Core config parity test covers the actual compiler input collections and feature-gated server/parental/Telegram values. The projection copies only `telegram.bot_proxy_section`, not bot credentials, admin IDs, webhook secrets or other Telegram state.

### Qualification

PR #119 exact head `aaf3ec65d787d66436225e3da5c7050bbca8b57a` has pending run `47439419938`. Earlier #119 run `47438190314` failed formatting on its predecessor SHA and is not evidence for the current head. PR #138's latest branch run was cancelled during concurrent updates; the latest code is being qualified on #119 instead.


## 2026-12-05 — cleanup PR and reproducible package audit

### Reproducible build

- PR #53 head `84494a6992a7fa336cac7ea48ae6356553a1ba90` is already represented in the current #140 tree. `.github/workflows/build.yml` verifies `git rev-parse HEAD == TACHYON_BUILD_COMMIT`, derives `SOURCE_DATE_EPOCH` from the commit timestamp and exports it for all architecture/edition package builds.
- `tools/test_openwrt_pkg.py` now verifies that changing the input binary mtime does not change IPK/APK bytes when the epoch is fixed, that changing the epoch changes package metadata/bytes, and that restoring the epoch restores the original output.
- Both `tools/build_openwrt_pkg.py` and `tools/build_entware_pkg.py` still use `time.time()` if the environment variable is absent. Release CI is covered; local/manual invocation via `build.sh` is not guaranteed reproducible unless the caller sets it. Follow-up: add a deterministic default in `build.sh` from the current Git commit timestamp, with explicit override and a deterministic fallback for source archives without `.git`. Do not change the packagers' format contracts.

### Existing cleanup candidates

- PR #80 removes `luci-app-tachyon/po/ru/tachyon.ru.lmo` and adds `*.lmo` to `.gitignore`. The current package builder's `build_i18n_root` calls SDK `po2lmo` on `luci-app-tachyon/po/ru/tachyon.po` to create the packaged `.lmo`; the tracked compiled file is not the package input. Exact old-parent run `47375805717` passed. Rebase before merge.
- PR #82 removes `assets/readme/divider_stream.svg` and `fe-app-tachyon/.env.example`. The root `README.md` does not reference the SVG. The example contains `SFTP_HOST=192.168.160.129` and `SFTP_USER=root`; frontend `package.json` has no deploy script consuming it. Removing it also avoids preserving environment-specific deployment details. Exact old-parent run `47390790507` passed. Recheck all docs/scripts after rebasing.
- PR #83 removes root `tmp_msg.txt`, but this path is already absent from the current integration branch. It is not a candidate for another deletion.
- These cleanup PRs are based on an older build-consolidation branch and are not yet integrated into #119/#140. Do not merge them during the active parent-first qualification freeze; port after the main stack stabilizes.

## 2026-12-05 — delivery policy removed from observer domain snapshot

Commit `40221e149460671851e55feec0b5259332435cf4` removes notification enablement and quiet-hours fields from `BotEventObserverStoreSnapshot`. The projection retains only the language needed by domain message formatting; delivery settings live in `BotNotificationPolicy`, captured once from the source Telegram config under the store read guard. The Clash collector's production path now receives the policy boolean explicitly; a `#[cfg(test)]` wrapper preserves direct test coverage. The updated test asserts the snapshot leaves Telegram enabled/notify/quiet-hour values at defaults and compares policy decisions with the full config.

This avoids duplicating delivery policy inside the domain projection and makes the data boundary clearer. It also keeps credentials, admin IDs, webhook secrets and quiet-hours values out of the detached domain snapshot.

Exact-head run `47439516589` on `40221e149460671851e55feec0b5259332435cf4`: Frontend/Locale, ShellCheck/Packager, rustfmt and Clippy PASS; unit tests in progress; later portability and package checks pending.


## 2026-12-05 — latest parent and device-detail qualification

- Current #119 head: `8f8d1676f35208df5e81c161bcb5661d16710d99`; run `47440879853`: ShellCheck/Packager and Frontend/Locale PASS; Rust qualification running.
- Current #143 head: `d5b19de52fef702fb8af75871d423a52c85d6aa6`, based on #119 `8f8d1676`; run `47440947139`: ShellCheck/Packager and Frontend/Locale PASS; Rust qualification running.
- #143 ports the latest #138 menu source `55b1918339911d51154879290ffa10213402faa5`. It includes the lazy `DeviceDetailSnapshot`, small `DeviceViewEntry`, early store-lock release, separate live-vector read and registry-addition preallocation.
- Source PR #138 run `47438524513`: ShellCheck/Packager and Frontend/Locale PASS; ARMv6/ARMv7 package build running.
- #99 source changes are already incorporated into #119. Keep source PRs open until current parent/child exact-head CI completes, then close as superseded without merge.
- PRs #137/#139/#140/#141/#142 are closed without merge; their branches remain for audit. No files or branches were deleted.

## 2026-12-05 — UBUS config validation now reuses the projected compile result

The new `validate_and_compile_store_sync` path calls `transaction::analyze_config_plan_with_compiled(d)` and reuses the returned compiled config. The previous path called `analyze_config_plan(d)` and then separately called `compile_core_config(d)`, duplicating Core config compilation.

`handle_config_validate` now reads the store once to build `core_config_projection()` and capture the three response counts, then releases the read guard before moving the detached projection into `spawn_blocking`. The projection is now shared by UBUS and Telegram/Core config generation, so its helper no longer needs the Telegram feature gate or a dead-code allowance.

Tests compare the projected and full-store validation tuple and explicitly preserve invalid time-window errors. The Core compiler parity fixture also compares planner validity, errors, warnings and summary. This is a structural reduction in full-store copying and duplicate compilation; measure on target hardware before publishing numerical latency/CPU claims.


## 2026-12-05 — UBUS validation projection and Route Explain audit

- Current #119 head: `8f8d1676f35208df5e81c161bcb5661d16710d99`; run `47440879853`: ShellCheck/Packager PASS; Frontend/Locale running; Rust not yet started.
- Current #143 head: `d5b19de52fef702fb8af75871d423a52c85d6aa6`, based on #119 `8f8d167`; run `47440947139`: ShellCheck/Packager PASS; Frontend/Locale running; Rust not yet started.
- `handle_config_validate` now builds `core_config_projection()` and response counts under the store read lock, then releases the guard before `spawn_blocking`. `analyze_config_plan_with_compiled` returns both plan and compiled Core config so the handler no longer compiles twice. Full-store/projection parity tests cover errors, warnings, summary and invalid time-window input.
- Static scan of #119 `8f8d167` still finds three read-only full-store clones in Route Explain: `src/ai_doctor.rs`, `src/api.rs` and `src/ubus_bridge.rs`. The existing `route_explain_snapshot` and route-result parity tests can be reused through one shared async helper. No code change made yet.
- Recursive tracked tree: #119 `8f8d167` has 634 blobs / 29,508,148 bytes; #143 `d5b19de` has 634 blobs / 29,507,798 bytes. Only the two active PO/POT locale mirror groups remain duplicated; no safe orphan deletion was found.


## 2026-12-05 — transaction publication freshness audit

### Confirmed behavior at #119 head `8f8d1676f35208df5e81c161bcb5661d16710d99`

- Callers create and mutate whole-store candidates before entering `commit_transaction_boxed_in_history_dir`. The global `commit_lock` serializes the later validation/publication phase but does not validate the candidate's source revision.
- The transaction then acquires `state.data.write()`, swaps the candidate, persists it and may write the compiled Core config. There is no captured expected revision checked immediately before the swap.
- `AppState::store_generation` is not a complete in-memory revision. `save_locked()` advances it only when serialized disk bytes change; disk reload and rollback have separate increments. A successful in-memory publication that produces no disk-byte change is not guaranteed to advance it.
- Therefore two candidates cloned from one revision can be committed serially; the later candidate may overwrite the earlier successful change. This is a pre-existing correctness risk, not introduced by the read-projection work.
- Do not replace checked full-store candidates with deltas until this is fixed. Required behavior: a dedicated monotonic in-memory revision that advances on every mutable store write while the write lock is held; candidate revision capture must be atomic with the read-locked clone; comparison must happen under the write lock immediately before swap. A stale candidate returns conflict without modifying disk, Core config or LKG.
- Add a deterministic two-candidate regression: clone A and B at revision N; commit A; B must conflict and preserve A's field. Explicit import, known-good restore, rollback and reset must declare whether they are conditional mutations or intentional overwrites.

### Centralized implementation candidate — not yet adopted

A `VersionedStoreLock` wrapper around Tokio's `RwLock` may centralize revision tracking. A custom write guard can mark itself dirty on first `DerefMut` and increment the separate in-memory revision in `Drop` before the inner write guard is released. This covers direct writers without manual bumps at every call site. Before adoption, audit `try_read`/`try_write`, blocking/owned guards, `get_mut`, explicit guard type signatures and all lock bypasses. Keep persistence-oriented `store_generation` separate for disk/cache invalidation.

### Core config projection scope

`core_config_projection()` now also serves UBUS `handle_config_validate` in Light and Full. It removes the full `RouterStoreData` clone from that read path, and `analyze_config_plan_with_compiled()` avoids compiling the same projected snapshot twice. It still clones `GlobalSettings` wholesale: 229 fields exist, 58 are directly referenced in the compiler body, with additional helper-mediated inputs. No minimal settings DTO or numeric speedup is claimed.


## 2026-12-05 22:48 UTC — UBUS validation projection and device snapshot lock scope

- PR #119 head 8f8d1676f35208df5e81c161bcb5661d16710d99; exact-head run 47440879853: ShellCheck/Packager and Frontend/Locale passed; Rust formatting/check/test/portability qualification is running.
- handle_config_validate now captures core_config_projection() and the three response counts while holding the store read guard, then releases the guard before spawn_blocking. It no longer clones the full RouterStoreData.
- validate_and_compile_store_sync reuses the compiled Core JSON returned by analyze_config_plan_with_compiled; the previous path compiled the same config a second time.
- The projection helper is no longer Telegram-feature-only. The Telegram bot-proxy section is copied only when the feature is enabled; UI/device/migration state remains excluded.
- Full-store/projection parity tests compare validation validity, errors, warnings and summary, including malformed time-window handling. The existing Core JSON parity fixture remains populated across sources, balancers, groups, servers, profiles, schedules and Telegram routing values.
- The observer test compares delivery settings against TgBotConfig::default(), with source notification state deliberately inverted; actual policy remains captured separately in BotNotificationPolicy.
- PR #143 head d5b19de52fef702fb8af75871d423a52c85d6aa6, based on #119 head 8f8d1676; exact-head run 47440947139 has ShellCheck/Packager and Frontend/Locale PASS, Rust setup/checks in progress.
- #143 contains only src/tg_bot/menus.rs. It retains compact DeviceViewEntry rows, builds detail indexes only on detail screens, releases the store guard before reading live LAN devices, then performs fallback discovery, registry reconciliation and sorting after locks are released. Registry-only rows are preallocated.
- #138 remains the source branch for the device projection; close it only after #119/#143 exact-head CI passes. #140/#139 remain closed as superseded.
- No same-device benchmarks have been run; structural copy/lock reductions are not numerical runtime speedup claims. No files or dependencies were added/deleted in this checkpoint.


## 2026-12-05 — versioned store transaction publication (PR #119)

### Implementation

- Replaced `AppState.data: tokio::sync::RwLock<RouterStoreData>` with `StoreDataLock`, a thin wrapper over the same Tokio RwLock plus a `PortableAtomicU64` in-memory revision. Read/write/blocking guard APIs preserve the existing access pattern.
- `StoreDataWriteGuard` marks mutable access through `DerefMut`. On drop, while the inner write lock is still held, it advances the revision and writes the new revision into the live `RouterStoreData.base_revision`. Read-only write-lock scopes do not advance it.
- `RouterStoreData.base_revision` is `#[serde(skip)]`: process-local concurrency metadata only; no persisted JSON schema or API change. Ordinary clone-based candidates inherit the source revision without changing all mutation call sites.
- The transaction captures the candidate revision, rejects stale candidates before spawning validation/compile work, then compares again while holding the store write lock immediately before LKG promotion and publication. A mismatch returns a conflict before store/Core persistence.
- The existing `store_generation` remains persistence-oriented and is not reused as a compare token. This avoids conflating disk-byte generation with every in-memory mutation.
- Explicit external candidates are stamped at operation start: config import, raw API restore, profile/snapshot restore, factory reset, known-good restore, diagnostics rollback and config-history/automatic rollback. Profile-based import preserves the revision from its current-store snapshot.
- Snapshot/profile certificate restoration is deferred until the config transaction succeeds, avoiding certificate side effects on a stale-candidate conflict.

### Regression coverage

- Two candidates are cloned from the same revision. The first commit succeeds; the second is rejected as stale and cannot overwrite it.
- A candidate cloned before a direct in-place store write is also rejected, proving that non-transactional write guards advance the same revision.
- The test checks persisted store bytes, Core config bytes and persistence generation remain unchanged after the stale transaction is rejected.
- Exact-head parent branch: `6ad097f6c9e641e1ee2121321abdfcfbf190f8aa`; run `47442161567` currently has ShellCheck/Packager PASS, Frontend/Locale running and Rust qualification pending. Do not treat this as qualified until all target/package jobs pass.

### Scope and trade-offs

- No new dependency, file, process, public API or persisted schema field.
- The wrapper adds one atomic revision update per mutable store-write guard and an 8-byte process-local metadata field. This is a correctness guard, not a demonstrated throughput improvement.
- Stale conflicts are surfaced rather than silently retried because replaying arbitrary whole-store mutations would be unsafe. Callers may reload the latest state and reapply the user's intent.
- PR #143 still targets the previous #119 head `8f8d167`; refresh it after parent qualification and rerun combined CI.

## 2026-12-05 — projected validation and UCI rollback notes

- The UBUS validation path previously cloned the full store, ran `analyze_config_plan` (which already compiled Core JSON), then called `compile_core_config` again. It now uses `core_config_projection` and `analyze_config_plan_with_compiled`, preserving the additional time-window validation while reusing the compiled result.
- The projection parity tests compare full/projected Core JSON plus config-plan validity, errors, warnings and summary. A focused UBUS test verifies that invalid time-window errors survive projection.
- Route explanation no longer clones the entire store. It receives the Core-config projection; the route-trace test uses a fixed `MacIpTable` to avoid host-dependent parity assertions.
- The revision guard now rejects missing/zero candidate revisions in production. The explicit replacement API is for snapshots, raw/profile restores, LKG and history sources; its expected revision must be captured before the external load/parse work.
- UCI rollback snapshots are intentionally rebased once after the expected UCI sync commit. This is distinct from silently rebasing on revert: any later store write still causes a conflict. On conflict, JSON-section/cache restoration is skipped.
- Exact-head CI is pending on #119 head `a7da3a0cc5a7a2127a3125ba74504147f8c18be4` (run `47443145491`). Do not transfer earlier CI results to this head.
- These are code-structure and correctness improvements; no CPU, RSS or latency benchmark has yet established a measured speedup.

## 2026-12-05 — current exact-head and observer review

### CI and source identity

- Current #119 head: `34c6637df18f6f551463244bbf237803213f755c`.
- Previous head `a669ff591370403cacd5c174e3d75a3c45dd2037` failed the Rust job at `cargo fmt --all --check`; no compiler/test failure was reported before that formatting gate.
- The formatting repair commit changes only whitespace/line wrapping in four files. Exact-head run `47445467565`: Frontend/Locale and ShellCheck/Packager passed; Rust/Clippy/tests were running at the last observation; ARM64 package gate had not yet completed.
- CI runs were repeatedly cancelled by subsequent pushes. Avoid pushing to the integration branch until the current exact-head run reaches a terminal state.

### Telegram observer projection

- `BotEventObserverStoreInput::from_store` now captures Store-derived inputs and `BotNotificationPolicy` while holding locks in the consistent order data -> live. The returned input contains compact sections, balancers, source display fields, server display fields, subscription metadata, parental counters and Smart Detect condition counts.
- `finish(now)` constructs maps/counters and reduces custom-source JSON to tag-only form after both locks are released. The raw `custom_json` string is temporarily cloned for custom sources; it is not exposed by the finished display projection. This is a bounded but potentially large field and should be measured before further expanding the projection.
- Live health scalars plus the bounded event and honeypot rings are copied in the paired lock scope. Ring caps are 200 and 100 respectively.
- #156's `BoundedKeySet` replaces O(n) duplicate-key scans with HashSet lookup and shares key storage through `Arc<str>`. Its alternate direct-borrow implementation avoids ring clones but does event classification/formatting under the Live read guard. Prefer a filtered snapshot of only unseen entries; preserve post-lock notification work and test sequence-zero deduplication, event ordering, restart detection and honeypot eviction.

### Remaining clone audit

Static direct-call counts at #119 head `34c6637`:
- `api.rs`: 27 full-store clones, primarily versioned mutation/replacement candidates; review individually, do not replace them with unguarded partial writes.
- `ubus_bridge.rs`: 11 full-store and 2 full-live clones. Some are intentional (UCI rollback baseline, full show-config export, test fixtures); candidate read paths include component CLI dispatch, clash-group section resolution and service-action cache sync.
- `diagnostics.rs`: 7 full-store clones. Mutation candidate and rollback snapshots are intentional; network-stack and dnsmasq read-only paths are candidates for typed projections.
- `core_mgr.rs`: 13 full-store clones; distinguish transaction candidates from read-only diagnostic/subscription snapshots before changing.
- `transaction.rs`: 2 direct clones, including test/candidate construction.
- These are syntax counts from source, not dynamic allocation counts or measured performance.

### Sibling candidates

- #148: typed eight-field `FlowOffloadGuardSnapshot` for fw4 quick-fix I/O; good narrow projection candidate, but rebase onto the qualified parent before adoption.
- #182: skip the component-CLI Store clone for commands that do not consume it; the method allowlist must remain covered by a test as handlers evolve. #159 and #167 are stale-base predecessors and are closed.
- #186: combine metadata-only snapshot listing with a streaming `MapAccess` envelope and `IgnoredAny` for large payload fields; retain the full parser for legacy profiles. Verify native/wrapped/legacy fixtures and large-file memory behavior. Reject duplicate `profile` keys (object/object, null/object, object/null) before wrapper precedence; keep one wrapped profile ahead of unrelated outer metadata.
- #178: use a narrow settings projection for config validation; make the config_gen transitive read-set explicit and guard it with projection parity tests.
- #157/#161: scoped panel-auth compare and subscription revision handling. Prefer #161's no-op early return before mutable guard dereference; avoid incrementing Store revision for a no-op edit.

## 2026-12-05 — Clippy gate findings and resolution

- Exact-head run `47445467565` reached Frontend PASS and ShellCheck/Packager PASS, then failed the Rust job on warnings-as-errors/Clippy, not on `cargo fmt`.
- Findings: `src/api.rs` unnecessary `mut` on restored candidate; `src/store.rs` unused `blocking_read`/`blocking_write` methods; `src/transaction.rs` a one-item loop and three `field_reassign_with_default` cases; `src/tg_bot/menus.rs` an unnecessary two-item `Vec`.
- Commits `741985f347b44b8ed5176d1eb8bf489b9c1d343d` and `9a6c2cdb2c98d74cfbd48e561ad90d4c75b9c2d9` remove those blockers. The synchronous wrappers had no call sites and were removed; all three test candidates now set `base_revision` in their struct initializers.
- Duplicate PRs #162 and #164 were closed after confirming their diffs contained only the same fixes. The active source of truth is #119.
- Current exact-head run `47446435514` is pending/in progress; no qualification is claimed until Full/Light, Clippy, tests, cross-target and ARM64 package provenance all pass.

## 2026-12-05 — StoreDataLock test-only accessors

- Run `47446435514` failed after an attempted removal of `blocking_read`/`blocking_write`: the methods are used by synchronous test fixtures in `src/snapshots.rs` and `src/store.rs`. They are not unused; they are test-only.
- Corrected in #119 commit `377f8a4788bb55539ed3a11f8f6db636f67d828c`: both methods are retained under `#[cfg(test)]`, so production builds do not compile them and the test fixtures retain their API. This supersedes the earlier note that they were removed.
- The other Clippy fixes remain: remove unnecessary `mut`, replace a one-item loop with direct assignments, initialize `base_revision` in struct literals, and use an array instead of a two-item Vec.
- Exact-head run `47447294930` is the current qualification attempt. Freeze #119 until it completes.

## 2026-12-05 — AI Doctor future stack reduction

- The Full unit-test run on #119 head `377f8a4` reached the AI Doctor v4 tool-loop test and aborted with stack overflow under `RUST_MIN_STACK=524288`. Formatting and both Clippy configurations had passed; test compilation also passed.
- Fix commit `693d4140f87ca9ac110dde23dd5e491ffca542f4` heap-boxes the large `run_ai_doctor_v4_with_endpoint` future at the public `run_ai_doctor_v4` wrapper and direct test call sites (tool-loop, no-key fallback and HTTP-error fallback). This keeps the constrained stack unchanged and moves the large future to the heap.
- Exact-head run `47448913835` on `e3a8510` completed all four jobs successfully: Frontend/Locale, ShellCheck/Packager, Rust Check/Test/Pure-Rust Audit, and Qualified product ARM64 package. The AI Doctor test passed with the 512 KiB stack limit unchanged. Parent `e3a8510` is fully CI-qualified.


## 2026-12-05 — mirror publication lock review

- PR #168 serializes mirror publishers and captures an owned Store snapshot before filesystem cache work. Its supplied-section path still needs to merge managed fields against that captured snapshot and avoid persisting an unmerged map twice.
- PR #174 fixes stale imported UCI section maps but currently keeps the Store read guard through `sync_section_cache`, which performs per-section file writes and stale-file deletion. This can block Store writers.
- Target composition: acquire mirror mutex; under a short Store read guard merge supplied UCI fields and build a narrow owned section-cache publication plan; release Store guard; publish JSON/UCI and cache files once while holding the mirror mutex. Avoid cloning full `RouterStoreData` and avoid holding the Store lock during I/O.

## 2026-12-05 — follow-up projection and streaming candidates

- PR #181 is the current-parent replay of the node-status source projection. The older #169 branch failed compilation because three UBUS call sites still passed `&RouterStoreData`; #181 updates all three.
- PR #182 is the current-parent replay of the CLI lazy Store snapshot. The older #167/#159 branches are closed; keep the classification regression test and four-command Store-dependent allowlist.
- PR #186 is the current-parent combined snapshot metadata candidate. It replaces the untagged snapshot-header envelope with a streaming `MapAccess` visitor, rejects duplicate `profile` keys before wrapper precedence, and adds a bounded-allocation test for two 4 MiB ignored payloads (<512 KiB allocation threshold). The first Rust run found two rustfmt line-wrap differences; those were corrected, then the allocation test was added. Latest head `66c45b3` has ShellCheck PASS and Frontend running; Rust/package checks are pending.
- PR #178 narrows the config-validation settings projection. The default-build compile error was fixed by restoring unconditional `core_config_projection` in head `b817966`; Frontend/ShellCheck pass and Rust Check/Test/Pure-Rust Audit is running. Keep the transitive compiler read-set documented and prevent its copy inventory/test inventory from drifting together.
- PR #173 was closed after the parent adopted direct future boxing at the production wrapper and three test call sites; the parent exact-head run remains the verification gate.


## 2026-12-05 — parent qualification completed

- Exact parent run `47448913835` on `e3a85107fab63ae4a9b634c5e530ef191bdbb419` completed all four jobs successfully, including Full/Light Rust tests, Clippy, Pure-Rust/musl dependency audit, MIPS32 atomic compatibility, musl cross-compilation, ARMv6/ARMv7 package builds and the qualified ARM64 package.
- Keep the parent Draft until the user authorizes merge; CI qualification is not merge authorization.
- Current-parent child PRs #181 and #182 have all four exact-head jobs PASS, including formatting, Clippy, unit tests, service-probe, Pure-Rust/musl, MIPS32, cross-target package checks and Qualified product ARM64 package. Both remain Draft pending review/authorization.
- PR #177 was merged into the stacked #160 branch; #160 was then closed without merge after its source change was replayed as current-parent PR #186. #186 is the sole active snapshot implementation.
- #178's narrow config-validation settings projection has Frontend/ShellCheck PASS and Rust/Clippy in progress.


## 2026-12-05 — LAN client read-path projection

- Parent source at `e3a85107` showed the `lan_clients` command acquiring `state.data.read()` before calling `sys_info::discover_lan_devices()`. That discovery synchronously reads DHCP leases and ARP data and may merge cached Keenetic hotspot records.
- The previous classification scanned every condition and every `exclude_client_ips` entry for every discovered device. PR #190 copies only the excluded IP strings into a `HashSet`, releases the Store read guard before discovery, and uses set membership while preserving the original string matching, device order, fields, mode values and JSON shape.
- A focused regression test covers multiple conditions, duplicate excluded IPs, direct/proxied clients and online/offline values. No runtime benchmark or numeric speedup is claimed before same-device measurement.

## 2026-12-05 — mirror publication compatibility correction

- PR #180 moves Store-to-JSON/UCI and section-cache publication behind a per-state mirror mutex, capturing an owned Store snapshot before filesystem/cache work.
- The first exact-head test run exposed loss of the Telegram UCI compatibility serializer: generic Store serialization emits `admin_ids` as an array, while the feature-enabled UCI contract requires comma-separated text and string-valued boolean fields.
- The current mirror merge path reapplies the Telegram compatibility serializer for `tg-bot` builds; the Telegram round-trip test is feature-gated. Exact-head CI must pass before this refactor is accepted.

## 2026-12-05 — child performance qualification

- PR #181 passes all four exact-head jobs, including Rust/Pure-Rust, cross-target and ARM64 package qualification. It snapshots only `outbound_sources` for the node-status report.
- PR #182 passes all four exact-head jobs, including Rust/Pure-Rust, cross-target and ARM64 package qualification. It skips full Store clones for independent component CLI commands while retaining the Store-dependent allowlist.
- PR #178 keeps `core_config_projection` test-only because production adapters now use state-based route helpers; the production config-validation path uses the narrower validation projection. Its current exact-head run is still in progress.
- PR #183 is testing iterative in-place JSON redaction with deep-nesting and semantic-parity coverage. Its exact-head Rust job is in progress.
- PR #190 is testing the LAN client read-path projection; its exact-head CI is in progress.
