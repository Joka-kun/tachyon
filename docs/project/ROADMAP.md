# Tachyon Fork — Roadmap

Last updated: 2026-12-10

## Current working checkpoint — 2026-12-10

- Base source for this follow-up: [`f769e8fb`](https://github.com/Joka-kun/tachyon/commit/f769e8fb3a5199943a8e77487c89b8e7f67a16f1) on the existing `product` branch. This follow-up preserves existing user auto-update preferences when preconfiguring the Yandex list; no new branch or PR.
- Exact-source CI #3070 and #3075 completed successfully across all jobs. CI #3083 has passed Rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit, MIPS32 and musl cross-compilation; ARMv6/ARMv7 packaging is still running. This preference-preservation follow-up will be checked by the next exact-source run.
- Upstream sync audit (2026-12-10): `Dushnilin/tachyon` `main` is at [`883f3c91`](https://github.com/Dushnilin/tachyon/commit/883f3c91406364507f96737466a4c11e815a3d81). Comparing `product` with upstream gives merge base `0d310934`, upstream **181 commits / 285 changed paths ahead**, and product **1485 commits ahead** before this follow-up. This remains a genuine divergence; no merge or bulk cherry-pick.
- Low-RAM detection has one source in `sys_info::read_total_ram_kb()`, caches only positive `MemTotal` on Linux, retries failed reads, and preserves the strict 256 MiB threshold. TCP tuning uses the shared `sys_info::is_low_ram_device()` predicate instead of a duplicate `/proc/meminfo` parser; the 256 MiB threshold and buffer choices are unchanged. CPU procfs parsing preserves field positions across malformed counters and uses saturating sums.
- `read_boot_id()` caches a valid non-empty boot ID for the process; process-identity verification compares against the borrowed cached value without allocating a new `String`. Empty/unavailable procfs values retain the existing fallback and retry behavior. The AdGuard worker skips the last-update timestamp file read when there are no active remote list URLs.
- Net-stack config compilation no longer allocates lowercase `String`s for fixed QUIC modes or selective-TProxy route kinds; the shared case-insensitive predicate preserves the distinct match-all exemption list. Condition TCP/UDP protocol parsing borrows the input and allocates only the final owned rule value.
- Config generation also uses borrowed ASCII-case-insensitive comparisons for routing actions, connection types and logical condition types. This removes temporary lowercase strings from section classification and recursive condition processing while preserving trimming and case-insensitive semantics. Country-group labels use one Unicode lowercase pass instead of separate ASCII and Unicode allocations.
- Amnezia/WireGuard source building is separated into the existing `config_gen/amnezia.rs` module. Duplicate peer detection indexes normalized endpoint/port first, then compares key pairs only within that bucket; case-only endpoint duplicates collapse while distinct peers are retained.
- Discord community-subnet routing no longer captures broad Cloudflare TCP/UDP 443 traffic. The TCP media rule and UDP 443 were removed; only Discord voice UDP port ranges remain. Regression tests verify that shared Cloudflare ranges are not emitted as Discord TCP/443 or UDP/443 rules.
- The upstream `json_inbound` firewall safety correction is already present in product: `open_firewall_port` defaults false for JSON inbounds and remains false across export/re-import; effective listeners are extracted from object/array JSON; LAN/private/loopback listeners are excluded from WAN UCI rules; only explicit WAN listeners with opt-in open their effective JSON port. Regression tests cover LAN-only, WAN-closed, WAN-open and multi-listener cases.
- Firewall UCI reconciliation moves normalized listener protocol keys into the dedup set, reuses one decimal port string, and sorts borrowed desired/stale rule keys instead of cloning every key. Deterministic command ordering is covered by a regression test.
- IPv4-mapped inbound isolation blocks only the mapped special/private ranges rather than the whole `::ffff:0:0/96`; existing custom inbound isolation and auth-user scoping remain intact.
- AdGuard/hosts worker activation covers remote lists, static hosts, DoH blocking, enabled block/reject sections, compiled parental policies where enabled, and actual compiled block rules. Pure config checks happen under the store read lock; filesystem checks happen after the lock is released. Empty JSON buckets no longer keep DNS telemetry polling active.
- Compiled block-rule activity now caches JSON entry detection by path, file length and modification time. The cache is bounded to the two block tiers and avoids repeatedly reading/parsing potentially large ruleset JSON on the 10-second worker loop; missing JSON still falls back to validating the native `.trs` file. Tests cover cached empty buckets and transition to populated normal/important buckets.
- Port filters are parsed once into numeric `PortFilter` ranges before outbound candidate traversal. Compilation runs only when the corresponding include/exclude mode and proxy-parameter switch are enabled. Invalid-only configured include filters remain rejecting; exact ports, ranges, zero and reversed-range behavior have regression coverage. No interval merging or more complex index was added without profiling evidence.
- The AdGuard worker no longer builds and deduplicates a URL vector every 10 seconds just to test whether lists exist. It uses an allocation-free presence predicate, respects disabled section URLs, and only constructs owned URL strings on refresh; URL deduplication now borrows `&str` keys.
- CI [#3056](https://github.com/Joka-kun/tachyon/actions/runs/48373177585) completed all Full/Light, Rust, packaging and target checks. CI #3060–#3068 included the subsequent routing and source cleanups; #3068 failed only at Rustfmt. Formatting recovery commit [24f078c5](https://github.com/Joka-kun/tachyon/commit/24f078c5546cac4f643f4f7c635c18f26b209aef) passed Frontend, ShellCheck/Packager, Rustfmt and Clippy in CI [#3069](https://github.com/Joka-kun/tachyon/actions/runs/48644063473), but the unit-test stage reported 1080 passed / 1 failed. The failure is isolated to the new Discord/Cloudflare regression test fixture: it expected `desync-sec-discord_desync` while the fixture used section ID `Discord` and an outbound-source reference. Fixture correction [`853e5e65`](https://github.com/Joka-kun/tachyon/commit/853e5e651a9d38e9f5c86cddf150070af0101322) is complete. CI #3070 completed all four jobs successfully, including ARMv6/ARMv7 release packaging and Product ARM64 package qualification.
- Repository remains on 3 branches (`main`, `product`, historical qualification ref) and 0 open PRs. Current tree audit at `5d4b92dd`: 660 tracked blobs / 29,252,081 bytes; 0 empty blobs, 0 duplicate SHA groups and 0 suspicious temporary/backup/cache paths. No safe deletion candidate was proven; no dependencies were added. No tracked files were deleted because the audit found no defensible removal candidate.
- Upstream reviewed through [`883f3c91`](https://github.com/Dushnilin/tachyon/commit/883f3c91406364507f96737466a4c11e815a3d81). Focused routing/safety fixes only; no bulk feature port.
- Tachyon Core remains original. No router configuration, mini-PC service or deployed runtime was changed. No same-device OpenWrt benchmark is available; do not claim measured CPU/RSS/throughput gains.

## 2026-12-10 — Scoped global exclusions and filter-source audit

- Ported upstream [`883f3c91`](https://github.com/Dushnilin/tachyon/commit/883f3c91406364507f96737466a4c11e815a3d81): global excluded_ips direct routing is now limited to client interception inbounds. Section-specific mixed listeners such as mixed-sec-main keep their own proxy routing. The DoH rule borrows the same inbound list rather than consuming it.
- Added a JSON regression test for TProxy, TUN and SOCKS; it verifies the expected client inbound and confirms the mixed-sec-main section still routes to its selected outbound. The upstream YAML assertion was not ported because this fork has no yaml_codec module.
- Google AI and Google Services are already separate in the default routing conditions. This does not yet prove complete Antigravity coverage; that remains a source-validation task.
- The current AdGuard worker accepts DNS-level AdGuard rules (including ||domain^ and @@||domain^) and can remain the single policy execution layer. The V2Ray domain-list-community Yandex source exposes @ads tags and exact full: entries; its active ads-only subset has 23 entries excluding @telemetry, while yabs.yandex.ru is commented out because it disrupts Yandex.Direct. Source: https://github.com/v2ray/domain-list-community/blob/master/data/yandex.
- NoADS_RU's broad hosts files are much larger (about 205k and 457k lines); they are not appropriate as an unconditional router default. A small opt-in Yandex Ads subset is preferred, with telemetry excluded and no new daemon.

## 2026-12-10 — Opt-in Yandex Ads policy in the existing AdGuard worker

- Added parsing for V2Ray domain-list-community tagged entries: bare domains tagged @ads become suffix rules; full: entries become exact rules. Entries tagged @telemetry are deliberately ignored, and comments remain ignored.
- Added a one-shot, idempotent store migration that preconfigures the upstream Yandex list URL and enables list auto-update only when the URL is newly added. It does not enable the global hosts filter; hosts_enabled remains user-controlled. No new daemon or dependency.
- Migration preference guard: if a user already has custom hosts lists, their existing auto-update setting is preserved; only an otherwise empty default configuration opts into auto-update.
- The @ads tag scan is allocation-free for every input line: it uses iterator flags instead of building a temporary tag Vec, keeping the general list-ingestion path lean.
- Parser tests cover suffix/exact semantics, telemetry exclusion and the commented Yandex.Direct exception. Store tests cover opt-in behavior, idempotency and preserving an existing manual update preference.
- Source: https://github.com/v2ray/domain-list-community/blob/master/data/yandex (MIT). Its active ads-only subset has 23 entries without @telemetry; yabs.yandex.ru remains commented because it disrupts Yandex.Direct.
- Antigravity domain audit: the 56-domain Xray ruleset from https://github.com/vezlin1/antigravity-bypass-russia overlaps 35 entries with google_ai and 7 with google_services; the remaining 14 are largely shared authentication/Google Cloud APIs. Do not bulk-import these into the proxy list. antigravity-cleaner is a desktop IDE patcher/quota utility, not a router runtime component; no code was imported from it.

## Upstream review — 2026-12-09

- Already present in the fork: DNS block-stat ingestion, bounded/deduplicated statistics and flight-recorder aggregation. Inbound isolation and JSON inbound handling remain custom implementations.
- Completed narrow ports: mapped-IPv4 isolation correction; AdGuard worker activation for configured blockers and compiled rules; DNS flight-recorder `reject` telemetry.
- Deferred: priority/Desync automatic failover and threshold recalibration (no same-router measurements); WARP Auto and its transport subsystem; multi-peer AWG/WireGuard UI/API expansion; DLNA/SSDP support. These are feature or runtime changes, not safe architecture/performance-only merges. Do not modify Tachyon Core or bulk-merge upstream.
- The upstream beta.3 `tachyon-stream` FFI fix is not applicable because this fork contains no corresponding stream module.
- Preserve the minimal architecture and port only focused changes with tests.

## Next actions

- [x] Reuse one lazy ARP/DHCP MAC snapshot per config build across config_gen, TProxy/TUN guard, guest and DNS-redirect generation.
- [x] Preserve fail-closed Kill Switch state when automatic service recovery fails; explicit autostart disable remains the cleanup path.
- [x] Scope global excluded_ips direct routing to client interception inbounds with TProxy/TUN/SOCKS regression coverage.
- [x] Add an opt-in Yandex Ads source to the existing AdGuard worker; parse only @ads entries, exclude @telemetry, preserve exact full: semantics and keep global hosts filtering user-controlled.
- [ ] Complete exact-source CI for the combined follow-up; require Full/Light tests, Clippy, MIPS32, musl, ARMv6/ARMv7 and Product ARM64 qualification.
- [ ] Validate Google AI/Google Services lists against the Antigravity domain set; avoid importing shared auth/general APIs into the proxy list without runtime evidence.
- [ ] Run same-device CPU/RAM/throughput and allocation benchmarks when router execution access is available.
- [ ] Continue profiling-driven simplification; do not add range indexes, caches or dependencies without evidence.
## 2026-12-10 — Selective upstream beta.16 kill-switch recovery port

- Reviewed upstream release `v2.0.3-beta.16` at commit `fe4d0e28`; did not merge its broader YAML, bug-report, UI or unrelated feature changes.
- [x] Ported `sync_kill_switch_fw4_include`: the persistent fw4 include now follows the service autostart state; disabling autostart removes the stale include.
- [x] OpenWrt `stop_service()` and `disable()` clean up the persistent include and live `TachyonKillSwitch` table when autostart is disabled.
- [x] WAN hotplug recovery detects an active stale kill-switch with an inactive daemon, respects manual-stop markers, and attempts service recovery when autostart is enabled.
- [x] If automatic recovery fails while autostart remains enabled, preserve the fail-closed table; only explicit autostart disable removes it. Commit: [`5d4b92dd`](https://github.com/Joka-kun/tachyon/commit/5d4b92dddcf04189915d85834fbc52fee14bb37a).
- [x] Added a Rust regression test for persistent include removal when autostart is disabled. Code commit: [`84af4785`](https://github.com/Joka-kun/tachyon/commit/84af4785a6a70478d9ac6728c526bcf03fcc9291).
- [x] Commit `220fa9f8` removed the literal backslashes before all four `IPKG_INSTROOT` expansions in `disable()`; this fixes the ShellCheck SC2157 failure and restores install-root path expansion.
- [ ] Exact-source CI #3079 is pending for the current source. The beta.16 port and MAC/DHCP resolver remain code-only and are not deployed; no router, mini-PC service, live runtime or original Tachyon Core was changed.

## 2026-12-10 — Per-compilation MAC/DHCP target snapshot

- Code commit [`1af22395`](https://github.com/Joka-kun/tachyon/commit/1af2239594322886dfaecba5de6f8e2afadb69d5) introduces an explicit `DeviceTargetResolver` owned by one config compilation.
- On the first MAC target only, it reads `/proc/net/arp` and `/tmp/dhcp.leases` and parses them once into a MAC-to-IPv4 index. Global exclusions, profiles, schedules, console targets, routing sections, fail-closed exclusions and DNS conditions share that index.
- IP-only target lists do not trigger procfs/lease reads. The resolver is discarded after compilation, so changes to ARP/DHCP are visible on the next build. Final CIDRs remain deduplicated and sorted; no global TTL cache or dependency was added.
- CI #3071 was cancelled when the later product push occupied the single pending workflow slot; CI #3072 exercised the combined source but failed ShellCheck on kill-switch install-root quoting. CI #3074 passed ShellCheck but stopped at the three formatter diffs; CI #3075 is still running on the earlier snapshot-only source; CI #3078 was superseded by the fail-closed correction; CI #3079 validates the combined net-stack resolver and recovery-safety changes. This is a structural optimization only; no same-router benchmark or measured percentage gain is claimed. No router configuration, runtime deployment or Tachyon Core change was made.

## 2026-12-10 — Discord/Cloudflare regression test fixture correction

- CI #3069 passed Frontend, ShellCheck/Packager, Rustfmt and Clippy; 1080 unit tests passed and the new `test_discord_community_subnets_do_not_hijack_cloudflare_443` failed because its section ID/outbound setup did not match the generated `desync-sec-<section-id>` tag.
- [x] Commit `853e5e65` corrected the fixture to use section ID `discord_desync`, native `action`/`connection_type` `desync`, and `desync_mode: fake`, matching the existing tested section path. The routing implementation and Cloudflare exclusion assertions remain unchanged.
- [x] CI #3070 completed all four jobs successfully, including Product ARM64 package qualification.
- No new branch, PR, dependency, Core modification, router change or deployment.
## 2026-12-10 — Exact-source formatting recovery

- CI #3068 failed only at `cargo fmt --all --check`; Frontend and ShellCheck/Packager passed. Clippy, unit tests, service-probe, Pure-Rust dependency audit, MIPS32, musl cross-compilation, ARMv6/ARMv7 packaging and Product ARM64 qualification were skipped because formatting failed first.
- Apply the exact formatter output to `src/config_gen.rs` and `src/net_stack.rs`; no routing behavior, generated rules, dependencies or runtime semantics are changed.
- Keep the fix on the existing `product` branch. No new branch, PR, Tachyon Core modification, router change or deployment.
## 2026-12-09 — Exact-source Rust formatting recovery

- [x] CI #3015 and #3019 found only Rustfmt mismatches: the six-element `first_fields` test assertion in `src/sys_info.rs` and a line wrap in `src/core_mgr.rs`. Fixed without behavior changes in [058844d3](https://github.com/Joka-kun/tachyon/commit/058844d3c11f1414dc52cc1abe12c1c830475710) and [072b1745](https://github.com/Joka-kun/tachyon/commit/072b17452ffd0baf916c89a7b12a91e785398305).
- [x] Current code source HEAD: `072b1745` on the existing `product` branch. Repository still has 3 refs (`main`, `product`, historical qualification ref) and 0 open PRs. No new branches or PRs.
- [x] Exact-source CI [#3022](https://github.com/Joka-kun/tachyon/actions/runs/48285345224) for `072b1745` completed successfully: Frontend, ShellCheck/Packager, Rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit, MIPS32 checks, musl cross-compilation, ARM packaging and Product ARM64 qualification all passed.
- [x] #3015, #3019 and #3021 failed only at Rust formatting. Runs #3016–#3018 and docs run #3020 were superseded/cancelled by newer product pushes; their source changes remain in the current tree.
- [x] Tree audit at `072b1745`: 660 tracked blobs, 29,154,462 bytes, no empty blobs, duplicate SHA groups or suspicious temporary/backup/cache paths. No files or dependencies added or removed; no safe deletion candidate was proven.
- [ ] No hardware benchmark or deployment was performed. The MCP Lab interface lists only `capacity-test` and `mcp-lab` workspaces, with no registered VPN/Tachyon workspace or shell execution. No router, mini-PC, Tachyon Core or deployed configuration was changed.

## 2026-12-09 — Legacy MemAvailable compatibility fix and complete consumer propagation

- Added a single `/proc/meminfo` parser with a conservative pre-3.14 fallback: `MemFree` plus bounded reclaimable file pages, half of `SReclaimable`, and half of `Buffers`; modern `MemAvailable` remains authoritative. Malformed/missing values are distinguished from a valid zero.
- Added serde-defaulted `mem_avail_unknown`; when no trustworthy value exists, used RAM is not fabricated as 100% and the flag propagates through diagnostics/AI payloads. Watchdog and low-memory checks skip only the unavailable host-memory signal; independent Core pressure checks remain active.
- Updated UBUS status/stability/diagnostic output and Telegram local status/fleet rendering to preserve unknown RAM as `n/a` or null metrics. Legacy remote payloads without the new flag retain previous parsing behavior; regression tests cover both formats. Stability TypeScript contracts now accept nullable memory metrics and optional `ram_available_unknown`; Stability Report and diagnostic RAM card display unknown as `—`/`n/a`, never as a false zero-percent reading.
- Added parser tests for modern kernels, legacy file-LRU fallback, Cached/Shmem fallback, malformed and explicit-zero values, and truly unknown availability.
- [x] Parser/flag source [bb6d83c6](https://github.com/Joka-kun/tachyon/commit/bb6d83c669fc36e22a16b0d636983711fa26b1a8), UBUS/local Telegram propagation [69d18e70](https://github.com/Joka-kun/tachyon/commit/69d18e7067887d86d85d1720c315eeae3e5eb295), missing-procfs/remote-fleet edge handling [d86434d3](https://github.com/Joka-kun/tachyon/commit/d86434d3ddf8a66d9044183a98d2c439acf80b06), and stability/diagnostic UI propagation [86a7a8d3](https://github.com/Joka-kun/tachyon/commit/86a7a8d38ef1192adeabef2a024376a2c81b28f9), included in current code source `a9aece76`. Exact-source CI #3040 is in progress; earlier Prettier, Clippy and test issues are being closed in the current source. No new dependencies, files, branches or PRs. No Core changes, router deployment or hardware benchmark. The 12% diagnostics and 85% Watchdog thresholds are unchanged.

## 2026-12-09 — Legacy MemAvailable consumer audit

- [x] Upstream commit `10aa7e15` contains the Linux pre-3.14 fallback for kernels without `MemAvailable`. The fork currently defaults missing available memory to zero, which makes `mem_used_bytes` equal `MemTotal` and can create false high-memory pressure.
- [x] Audited consumers: watchdog system-memory threshold; local diagnostics low-memory and RAM/FD status; AI Doctor context; UBUS RAM summary, stability report and diagnostic output; Telegram fleet snapshot and status menus. `core_mgr` and `net_stack` use `MemTotal` only.
- [x] Implemented as a separate compatibility fix: parser fallback, explicit unknown state, and guards in Watchdog, diagnostics, AI context, UBUS outputs, Telegram local status and fleet output. Thresholds and original Tachyon Core remain unchanged.

## 2026-12-09 — Telemetry normalization buffer reuse

- [x] Source [2a460d80](https://github.com/Joka-kun/tachyon/commit/2a460d808fc98305be8886a516275001c2d38dff) returns the existing owned string if whitespace is normalized, truncates removed telemetry suffixes in place, and eliminates redundant final whitespace normalization in `src/config_gen/server_filter.rs`. Added two regression tests covering buffer reuse, repeated telemetry, Unicode whitespace, static speed labels and all-telemetry fallback. Earlier concurrent changes were preserved.
- [ ] CI #3019 failed only on Rust formatting; the correction is in `058844d3`, and the remaining `core_mgr.rs` formatter correction is in `072b1745`. Current exact-source qualification is CI #3022. Previous CI #3013 succeeded but does not qualify subsequent code. No local Rust toolchain or registered VPN workspace was available; no measured CPU/RSS/throughput claim.
- [ ] Next: qualify exact source and benchmark representative server filters/config generation on identical hardware before more speculative optimization. No new files, dependencies, branches or PRs; no additional safe deletion candidate established. No Core changes, release or router deployment.

## 2026-12-09 — CPU telemetry consolidation

- [x] Source commit [1c7a1600](https://github.com/Joka-kun/tachyon/commit/1c7a1600c273726bed0fefb12cfe10e5890056b8) consolidates the aggregate /proc/stat parsers in existing `src/sys_info.rs` into one allocation-free pass and removes an extra owned PID-name string in the dnsmasq scan. Regression assertions cover optional iowait, malformed tokens and minimum counter count. No files or dependencies added or removed.
- [x] Prior exact-source [CI #3013](https://github.com/Joka-kun/tachyon/actions/runs/48159242958) for `32f22c90` completed successfully (verified 2026-12-09); this does not qualify subsequent commits.
- [ ] CI #3016 for `1c7a1600` was cancelled when later product pushes superseded its pending run. The CPU parser change remains in the current `product` tree and is included in exact-source CI #3022. No local Rust toolchain or registered VPN workspace was available; no runtime benchmark or deployment was performed. Performance benefit is structural, not a measured percentage.
- Continue on `product` only. Preserve original Tachyon Core, Full/Light behavior and historical refs. No new PRs or branches; delete files only with reference evidence.

## Current baseline

- 2026-12-09 checkpoint: current code source HEAD is `e8bdccb3` on `product`. It includes borrowed fixed-prefix procfs parsing (`f55d5954`), single-pass CPU counter parsing (`1c7a1600`), lazy server-filter/country-code evaluation (`a40ea0c8`), in-place telemetry-name normalization (`2a460d80`), legacy Linux MemAvailable handling and consumer propagation (`bb6d83c6`, `69d18e70`, `d86434d3`), and cached shared low-RAM detection (`6865ae79`) with Rustfmt correction (`e8bdccb3`). Exact-source CI #3043 is pending; CI #3041 for predecessor `f505478f` passed Frontend, ShellCheck/Packager, Rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit and MIPS32 checks; musl/ARM packaging is still pending. CI #3042 was cancelled when the formatting-only follow-up superseded it. Tree audit at `e8bdccb3`: 660 blobs / 29,187,390 bytes, no empty files, duplicate blobs or suspicious backup/temp/cache paths; no safe deletion candidate. No runtime benchmark, router deployment, Core change or mini-PC operation was performed.
- Repository: `Joka-kun/tachyon`; active working branch: `product`; current code source HEAD: `e8bdccb3`; current branch HEAD: `c930a48b` (documentation); previous fully qualified source: `072b1745` (CI #3022). CI concurrency policy is `d731ea03`. Continue on this branch only. Keep `main` as default and leave the historical qualification ref untouched; no new branches or PRs.
- Latest source changes: `7377afab`/`567a2aa3` remove telemetry tokenization/normalization allocations; `68fca7dd`/`12b13d8f` optimize ARP/DHCP MAC lookup; `15b6d779` extracts server-filter evaluation into the existing module; `68303cbe` completes exact rustfmt/Clippy corrections; `cfdce218` removes the country-code uppercase allocation; `021221c8` parses device targets once into `ParsedDeviceTargets`; `d3f50c98` fixes FakeIP + Desync pre-resolve ordering; `9a9f3f2c` moves IP-only classification into existing `network_lists.rs`; `46f5f2f2` applies CI rustfmt corrections; `2a9b8453` adds a per-compilation cache for custom-local JSON ruleset classification; `159c3f43` initializes that cache in regression tests; `da47e677` verifies fresh-generation invalidation; `7194bb8` fixes mutable-reference reborrows and remaining helper-test call sites; `c288402c` formats the matcher signature; `ec3c36a2` precompiles outbound name filters and lazily normalizes each candidate once per filtering pass. The short-lived `ba86f7f6` resolver rewrite was reverted by `19a50c6f`; the current source retains the single-pass device-target parser. The direct GeoIP FakeIP fix is in `354599c2`; `3c10f75e` applies the final rustfmt line correction.
- Exact-source CI: #2987 on `68303cbe` passed all jobs; #2988 on `cfdce218` passed. #2994 on `3ea088cc` failed only rustfmt, fixed by `46f5f2f2`. #2995 on `46f5f2f2` passed static, unit and cross-compilation checks before remaining ARM packaging was superseded. #3002 on `ec3c36a2` failed only rustfmt; `e125556f`, `a4ad3d0d`, `63caf465` fixed all reported diffs. #3005 on `63caf465` passed formatting but failed Clippy on one redundant closure at `config_gen.rs:4784`; unit tests did not run. Fixed in `0b0573e3`. CI #3006 on `0b0573e3` was cancelled when the direct-GeoIP fix superseded it. CI #3007 on `354599c2` failed only rustfmt on the compact array iterator expression; the exact correction is in `3c10f75e`. CI #3008 on `3c10f75e` was cancelled when #3009 was pushed under the old product-cancelling policy. #3009/#3010/#3011 failed at the strict Prettier gate. #3012 passed all 180 frontend test files / 1,722 tests and built Light (3,551,491 bytes), but its temporary write-mode diagnostic left source changes outside the generated-asset allowlist, so the generated-asset commit guard correctly stopped. The exact formatter output was applied and the strict check restored in `32f22c90`. Current exact-source CI [#3013](https://github.com/Joka-kun/tachyon/actions/runs/48159242958) targets `32f22c90`: Frontend and ShellCheck/Packager passed; Rust unit tests, Pure-Rust dependency audit and MIPS32 atomic checks passed; musl cross-compilation, ARM packaging and Product ARM64 subsequently completed successfully; the full run conclusion is success. New source changes require their own qualification.
- Tree audit at `525259e6`: 660 tracked blobs, 29,135,836 bytes, 0 duplicate blob groups, 0 empty files and no suspicious backup/temp/cache paths. No safe deletion candidate was established; preserve generated assets and source files until all build/runtime references are disproven. The unreferenced `tmp_msg.txt` draft was removed and the duplicate `build-out/` ignore entry was cleaned. No other safe deletion candidate was established; preserve files until references across source, generators, scripts, packaging, tests, CI and downstream consumers are disproven.
- Branches remain `main`, `product`, and `qualification/product-upstream-config-plan-projection-20261206`; open PRs: 0. No extra branches or PRs created.
- Fork package version remains `2.0.0`. Upstream `Dushnilin/tachyon/main` advanced to `8bb476cc` (`2.0.2-beta.6`). Review upstream changes individually; do not bump package version or bulk-import optional subsystems without focused compatibility review.
- Preserve Full/Light parity, existing UCI behavior and transaction/mirror invariants. Tachyon Core remains unchanged; no router deployment, release, install or promotion is included. No alternative proxy engines or unnecessary dependencies.
- Keep this file as the single live project-status/roadmap source; technical contracts and implementation decisions belong in `ENGINEERING_NOTES.md`.


## Upstream delta audit

- Upstream `c8ea3753` adds KCP/mKCP and QUIC transport handling, Shadowsocks SIP003 plugin options, Hysteria2 URI parameters, AI Doctor endpoint/async fixes, LuCI auto-open suppression, offline-device host hints, uplink-route cache/reconciliation and init hardening. The fork already supports QUIC and parses Shadowsocks `plugin`/`plugin_opts`; do not duplicate those paths.
- KCP/mKCP is not a safe port while the original Tachyon Core is frozen: the current Core repository contains `tests/golden/invalid/unknown-transport-type.json` with `transport.type = "mkcp"`. Treat that as unsupported by this Core baseline. Do not port KCP parser/UI support unless the unchanged Core demonstrably accepts it; no Core modification is authorized. The upstream uplink-route cache is a new ~376-line subsystem and should remain a separate candidate, not an automatic import.
- Last full path inventory at source `a9ddcfb2`: 660 tracked blobs, 29,049,140 bytes, 0 duplicate blob groups and 0 suspicious temporary/backup/build-output paths by name scan. No safe deletion candidate was identified. The subsequent `dab38183` change touches only `src/config_gen.rs`; no files or dependencies were added or removed. The generated `section_cache.js` remains a required runtime asset.
- Several upstream performance improvements already have close equivalents in the fork: API bootstrap/config snapshots, MCP route-explain projection, AdGuard inline-rule snapshots, diagnostics/leak-check/AI-Doctor snapshots, DNS leak-check projection, service-health projection, transaction preflight/verify phases, Smart Detect bounded TRS cache/cooldowns, and desync address health/quarantine.
- Do not bulk-import optional subsystems: WARP Auto, `tachyon-stream`, Full-only Route Guard (about 1.4k lines), Full-only DNS Path Doctor (about 1.2k lines), or safe-update commit-confirm (about 700+ backend lines plus UI). The upstream v2.0.1 YAML migration guard is not directly portable because this fork has no unified YAML persistence codec; revisit only if that architecture is adopted. Review each feature's specific value and integration cost first.
- Immediate optimization candidates addressed structurally: updater snapshots/backoff, DNS TCP/H3 generation, server-filter extraction, URLTest/group-tag deduplication, subscription filter/host/prefix matching, reusable NFA scratch/seed deduplication, network-list/CIDR parsing, Xray JSON module extraction, borrowed XHTTP/Xray inputs and allocation-free ASCII-insensitive Xray matching. Next, benchmark allocations, lock wait/hold, throughput, latency, CPU and peak RSS on the same OpenWrt hardware; profile remaining DNS/section-filter hot paths before further refactors. Do not modify Tachyon Core or deploy to a router as part of repository changes.

## Latest upstream review and active follow-up

- Upstream `10aa7e15` (#750) identifies a FakeIP + Desync ordering issue with IP-only rule sets such as `trs-vps_clouds`. Adapted in fork commit `d3f50c98`: classify IP-only versus domain-capable rule sets, precompute filtered domain rule sets, and centralize the three pre-resolve insertion sites. Regression coverage asserts no DNS resolve matcher for the IP-only list and verifies scoped resolve ordering before the Desync route.
- Upstream #751 adds a conservative available-RAM estimate for Linux kernels without `MemAvailable`. This remains the next compatibility candidate after checking all host-memory consumers; do not change low-RAM policy based on unknown memory.
- Soft-start/quarantine, Smart Detect Telegram events and WARP Auto reset/UI changes remain deferred for independent compatibility review. Do not modify Core or bulk-import unrelated subsystems.

## Scope and invariants

- Preserve Full/Light edition parity, feature gates, existing UCI behavior and upstream compatibility.
- Tachyon Core itself remains unchanged. No live router, mini-PC, running service, installed package or deployed configuration was modified.
- No release, installation, promotion or deployment is authorized by this roadmap.
- Do not introduce alternative proxy engines or unnecessary dependencies.
- Keep transaction revision checks and UCI mirror serialization intact.
- Keep one live project-status source in `docs/project/ROADMAP.md`; technical contracts stay in `ENGINEERING_NOTES.md` rather than duplicated status/audit/architecture documents.
- Delete files only after proving they are unused by source, generators, scripts, packaging, CI, docs, tests and downstream consumers.

## Completed in this pass

- [x] Consolidate community-list aliases in the existing borrowed canonicalizer and replace redundant URL/path/whitespace classification with one ASCII byte scan after trimming (`f77307ef`). Two regression tests cover aliases, low-RAM behavior, mixed case, Unicode and invalid tokens. Structural allocation/work reduction only; exact-source CI remains required.
- [x] Build standalone outbound-dedup keys lazily only when a hidden URLTest member needs comparison; visible nodes and known auxiliary tags avoid key construction. Add a regression test for hidden duplicates of standalone nodes (`c4b018ff`).
- [x] Remove the duplicate unreachable Mieru branch from Clash normalization and use borrowed scalar reads where callers only inspect/parse values (`5d9612b4`).
- [x] Flatten URLTest membership collection without changing borrowed membership or output ordering (`001495dd`).

- [x] Remove the updater's read-only full Store clone and add compact Telegram notice snapshots plus per-component failed-check backoff (`7431f63`, `5f137d5`, `a267803`, `b48590c`, `80dd8f6`).
- [x] Restore strict, non-mutating frontend CI after the one-off section-cache formatting pass; generated frontend assets and formatted source were committed once (`aa53682`, `7d959c1`).
- [x] Correct DNS TCP/H3 resolver generation and add a custom-DNS-before-FakeIP regression test; use the original Core schema without modifying Core (`bff8a2a`).
- [x] Extend H3 DNS handling to global, routed and Safe Minimal configurations; preserve ECH, bootstrap resolution and encrypted-only fallback grouping without modifying Tachyon Core (`c6381e3`).
- [x] Extract server-filter matching and telemetry normalization into `src/config_gen/server_filter.rs`; compile allow/deny NFA filters and normalized keywords once per source, preserving whitespace-only filter semantics (`84a629fb`, `6bc4d12a`, `5c885e4`).
- [x] Deduplicate URLTest members with borrowed `HashSet` membership while preserving first-seen order; add duplicate/missing-member regression coverage (`acd60398`).
- [x] Remove per-node source-prefix `Vec<String>`/trimmed-String allocation with a borrowed one-element slice (`cdd4baf0`).
- [x] Reuse NFA match scratch buffers across subscription nodes and share the per-node lowercase buffer between keyword and regex fallback checks; add stale-state and repeated-match tests (`804d0ad4`, `4f78ca62`).
- [x] Replace quadratic ARP/DHCP MAC-to-CIDR and final target deduplication with `HashSet`, retaining deterministic sorted CIDR output and duplicate-row/target regression coverage (`ad54cb78`).
- [x] Gate the one-shot `passes_source_filters`, `regex_is_match` and `CompiledRegex::is_match` compatibility wrappers to `cfg(test)` after production paths moved to compiled per-source filters and reusable NFA scratch; keep test coverage without dead production code (`2178524e`, `583774cd`).
- [x] Reuse NFA scratch across include/exclude filter candidates with `ReusableRegex`; keep the one-shot compatibility matcher test-only and cover repeated matches (`ced2956c`, `69f06c5a`, `1268514f`).
- [x] Extract community-list normalization, ruleset classification, CIDR parsing and ARP/DHCP resolution into `src/config_gen/network_lists.rs`; parse rows without an intermediate column vector and retain typed IPv4 addresses until final CIDR output (`376ce6b7`, `9f371742`).
- [x] Remove temporary lowercase/`format!` allocations from section prefix matching with borrowed ASCII-insensitive comparisons and regression tests (`2ca37a72`).
- [x] Add borrowed subscription-host parsing and allocation-free ASCII-insensitive validation while preserving the owned host helper and IPv6 behavior (`dc5f1144`).
- [x] Correct production access to the extracted network-list helper and apply Rustfmt to the match arm (`ffc4807d`, `c37a564b`, `9d39ddac`).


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
- [x] Re-audit the exact `product` tree at `413dc9f`: 645 tracked blobs, 28,910,919 bytes; 0 duplicate blob groups, no suspicious temporary/backup/old/scratch paths and no tracked build-output directories. The new Tailscale module is a cohesive source extraction; no runtime source, test, migration fixture or provenance file was deleted.
- [x] Add a complete Selective TProxy target plan shared by nftables and iptables. Missing, unsupported, truncated or over-budget CIDR inputs now select full TProxy instead of silently omitting targets.
- [x] Reuse one iptables target plan across IPv4, IPv6 and router OUTPUT rules; use effective runtime IPv6 state in config generation.
- [x] Add regression coverage for unavailable community subnet caches, router-originated traffic and nested remote-subnet conditions (active parent and child fixtures).
- [x] Complete a first-pass audit of the rc.12 upstream gap; several high-value refactors are already present in the fork, and optional feature modules were deliberately not imported.
- [x] Review upstream RC14 stack and OpenVPN import changes selectively: heap-box identified heavy async paths and Store bootstrap (`2c2946c`); preserve all OpenVPN CA/certificate/key/TLS UCI fields in the fork importer (`30f648e`).
- [x] Reduce merged-subscription config-build allocations: keep the original `OutboundSource` borrowed and construct one owned merged-node vector instead of cloning the full source plus cloning cached nodes again. Preserve output equivalence with a regression test (`b7658f3`, test-only wrapper cleanup `e896b55`).
- [x] Remove the intermediate deep-clone vector when normalizing sing-box JSON subscriptions containing both `outbounds` and `endpoints`; preserve combined order, global fallback tag indices and URLTest labels through a cloneable borrowed iterator, with regression coverage (`69d20a4`).
- [x] Backport the RC15 DNS upstream-mode mapping: `parallel` and `fastest` are preserved; sequential, empty and unknown values safely map to Core `stable` in both Full and Safe Minimal configs. Regression coverage exercises both builders (`4d6ed30`). Update existing default-mode expectations to `parallel`, matching `RouterStoreData::default()` (`3b4bcc2`).
- [x] Backport RC15 AWG version gating for outbound nodes, inbound endpoints, server .conf and share URI: v2.0 excludes v3-only fields, v3.0 allows its own fields, and v3.1 enables the additional timers/flags (`744b588`, regression fixture completion `2883078`).
- [x] Extract Tailscale endpoint parameter parsing, JSON generation and import normalization from config_gen.rs into src/config_gen/tailscale.rs, retaining narrow parent-module exports and unchanged behavior (`413dc9f`).
- [ ] Evaluate the separate WARP scanner feature; defer it unless a concrete runtime requirement justifies the added subsystem. Do not bulk-merge.
- [x] Port selected rc.13 Core-compatibility safeguards: parse unclosed indexed errors, safely strip unsupported route fields, remove unsupported DNS server references, retain safe partial DNS fallback for untagged servers, and sanitize remote-only rule-set fields (`8d1f19c`, `226eb4c`).
- [x] Retry Core startup once after stripping recognized unsupported optional fields before falling back to Safe Minimal (`da2793e`).
- [x] Extend the early-exit probe from 200 ms to 800 ms and add a delayed-exit regression test; this improves startup reliability but adds up to 600 ms to successful start/reload checks (`144fc5c`).
- [x] Add Smart Detect source/section indexes and a bounded 512-entry LRU for positive and negative TRS matches. Preserve first-enabled duplicate-source semantics and invalidate entries when list/Core fingerprints change (`b5248ad`, `4ff6642`, `d5acdde`).
- [x] Avoid building the section index on the common Smart Detect fallback path when no explicit target list is configured (`e9b60c8`).
- [x] Use direct linear source lookup for one-off Smart Detect eligibility checks; retain the shared index for multi-section operations and test equivalence across duplicate-ID cases (`71935a5`).
- [x] Skip building the source index when Smart Detect has one explicit target; use the one-off lookup first and build the shared index only for ordered multi-target/fallback resolution (`bcd86eb`).
- [x] Make Smart Detect fail closed when configured TRS exclusions are missing or the Core matcher is unavailable, times out, exits unsuccessfully or returns unknown output. Propagate `Unavailable` through tick and domain-probe paths; cover matched, no-match, empty, missing-list, missing-matcher and unknown-output cases (`b01d75d`, `b26e0fa`, `1e49795`).
- [x] Update the TRS cache regression test for the explicit `Matched` / `NoMatch` / `Unavailable` result contract and fix the missing `CoreManager` import in the delayed-startup test (`671b5b2`, `ddddee1`).
- [x] Keep active push qualification runs alive when newer commits arrive; newer product runs queue instead of cancelling the active run (`d290015`).
- [x] Update CI, build and docs workflows to Node 24-compatible GitHub Actions releases pinned by immutable commit SHA (`31d0f8b`).
- [x] Make Smart Detect reject unsafe TRS exclusion-list path tokens and fail closed instead of resolving paths outside the configured list directory (`3eecffd`, formatted in `6320650`).
- [x] Apply the measured DNS benchmark recommendation end-to-end through backend, CLI, UI and regression tests (`ef5a82b`, `d5320a9`, `41c4b92`, `aa35d39`).
- [x] Preserve the complete OpenVPN UCI source material, including CA, certificate, private key, TLS-auth/TLS-crypt and key direction (`30f648e`).
- [x] Extract the LuCI login/shell, translation cache and static-asset resolver block (1,200 lines) from `src/ubus_bridge.rs` into `src/ubus_bridge/ui.rs`; preserve the existing public re-export surface and keep UBUS dispatch/transaction logic in the parent module (`e139934`).
- [x] Re-audit the exact `product` tree at `69d20a4`: 652 tracked blobs, 28,921,181 bytes, 0 duplicate blob groups, no suspicious temporary/backup/old/scratch paths and no tracked build-output directories; no safe deletion candidates were found.

- [x] Re-audit the source tree at `a905f01`: 652 tracked blobs, 28,927,135 bytes, zero identical blob groups or suspicious temporary/build-output paths. No files proven unused; no file deletion.

- [x] Re-audit the exact source tree at `c793f27`: 652 tracked blobs, 28,929,888 bytes, zero duplicate blob groups and no suspicious temporary, backup, or build-output paths. No file was proven unused, so no deletion was made.

- [x] Re-audit the exact source tree at `9270362`: 652 tracked blobs, 28,933,036 bytes, zero duplicate blob groups and no suspicious temporary, backup, or build-output paths. No files were proven unused, so no deletion was made.
- [x] Extract protocol URI decoders from `config_gen.rs` into `src/config_gen/proxy_uri.rs` and reduce common subscription parsing allocations with `Cow<str>`, borrowed tag indexes and direct auxiliary-set insertion; preserve behavior with regression tests (`51cbcd2`, `1f93b61`, `9270362`).
- [x] Extract LuCI section-cache metadata handling into `section_cache.ts` with injected UCI/FS dependencies; keep `section.ts` call sites and add missing-cache fallback coverage (`fbe203d`).


- [x] Add a borrowed `Cow<str>` wrapper-unwrapping fast path for ordinary subscription entries; preserve the owned crate-level wrapper and use borrowed, ASCII-insensitive prefix checks for URL/deep-link classification (`1f93b61`, `8e3ae4f`).
- [x] Remove temporary lowercase tag strings and the auxiliary URLTest-member vector; insert borrowed tags directly into the membership set and preserve the original source-filter ordering and group semantics (`1f93b61`, `8e3ae4f`).
- [x] Correct borrowed tag-remap lookup to use `&str`, retain the no-copy map keys, and resolve the follow-up rustfmt/Clippy findings (`c005621`, `6899edd`, `8e3ae4f`).
- [x] Re-audit the exact `product` tree at `8e3ae4f`: 652 tracked blobs, 28,938,519 bytes; 0 duplicate blob groups, no suspicious temporary/backup paths and no tracked build-output directories. No safe deletion candidate was established.
- [x] Extract the section-cache metadata subsystem from the large LuCI `section.ts` view into `section_cache.ts`, injecting existing UCI/FS and normalization dependencies rather than creating duplicate clients or logic (`fbe203d`).
- [x] Add a focused frontend regression test for the stable empty metadata fallback when a section cache file is absent (`fbe203d`).
- [x] Re-audit the exact `product` tree at `fbe203d`: 654 tracked blobs, 28943833 bytes, 0 duplicate blob groups, 0 suspicious temporary/backup paths, 0 tracked build-output directories.
## Current CI qualification
- Workflow [47930252266](https://github.com/Joka-kun/tachyon/actions/runs/47930252266) (#2915) on `4f78ca62` failed Clippy because internal `pub(super)` filter items were re-exported beyond their visibility. Fixed by keeping internal imports private and limiting test helpers to `cfg(test)`.
- Workflow [47931459268](https://github.com/Joka-kun/tachyon/actions/runs/47931459268) (#2916) on `28a61900` exposed unused production compatibility wrappers; fixed by gating the legacy filter wrapper and removing the obsolete tag matcher.
- Workflow [47931598704](https://github.com/Joka-kun/tachyon/actions/runs/47931598704) (#2917) on `2178524e` exposed the remaining one-shot `regex_is_match` wrapper; it is now test-only.
- Workflow [47932143825](https://github.com/Joka-kun/tachyon/actions/runs/47932143825) (#2918) on `583774cd` showed that `CompiledRegex::is_match` is still required by production `FilterCriteria`; restored in `29ac751a`.
- Last fully green exact-source workflow [47967382021](https://github.com/Joka-kun/tachyon/actions/runs/47967382021) (#2936) on `05c50c97` passed Frontend, ShellCheck/Packager, rustfmt, Clippy, Full/Light tests, musl/MIPS checks, ARMv6/ARMv7 packages and Product ARM64 package qualification. Newer source requires its own exact-head qualification.

- Latest application-source baseline: `8173837f`; the four Clippy-reported needless borrows in Xray TLS parsing are removed. Exact-source workflow #2955 is in progress.
- Workflow [47918840006](https://github.com/Joka-kun/tachyon/actions/runs/47918840006) (#2901) passed on earlier source `7d959c15`: ShellCheck, Packager, Frontend, rustfmt, Clippy, 1,007 Full tests, 797 Light tests, musl audit, MIPS32 atomic compatibility, cross-target checks, real ARMv6/ARMv7 Full/Light APK/IPK/Entware packages, and ARM64 package qualification. This does not qualify the newer source commits.
- Parent workflow [47926082091](https://github.com/Joka-kun/tachyon/actions/runs/47926082091) (#2905) on `5481af66` completed successfully, including Frontend, ShellCheck/Packager, rustfmt, Clippy, Full/Light Rust tests, service-probe prerequisites, Pure-Rust musl audit, MIPS32 atomics, musl target checks, ARMv6/ARMv7 packages and Product ARM64 package qualification. It predates the newer subscription, H3, compiled-filter, scratch-buffer and CIDR changes.
- The strict frontend workflow checks formatting before and after CI; only generated frontend artifacts may be published. Source formatting is not silently rewritten by CI.
- CI does not replace same-device runtime benchmarking. No throughput, CPU, RSS or latency percentage is claimed without comparable router measurements.
- No release, installation, promotion or deployment has been performed.

## P0 — Correctness and upstream audit

- [x] Port the multi-tag JSON inbound isolation/DNS/routing fix and the related HTTP/Mixed TLS/CIDR UI fixes.
- [x] Make JSON inbound firewall publication fail closed unless WAN exposure is explicitly enabled.
- [ ] Finish the targeted review of the 114-commit upstream gap; do not bulk-merge. This is an ancestry delta, not a count of unported features; several upstream performance commits already have equivalent implementations in `product`. The `geo` extraction, narrow Store snapshots, strict safe-minimal DNS fallback and subscription LKG protection are already in `product`. The upstream stack fix for `preview_reload_plan_for_store` is not applicable because that preview path is absent. Current triage: TDLT adds a 1,609-line codec plus roughly 500 lines of updater/catalog integration and is deferred until bandwidth, CPU and flash-write savings are measured; `source_hostname` and per-rule `override_address`/`override_port`/`udp_timeout` require Store/UI/migration work plus exact Core schema tests; DNS optimistic/serve-stale/RDRC/mDNS/DHCP/split-DNS fields require capability checks against the pinned original Core. Full-only DNS Path Doctor and Route Guard remain excluded from the minimal runtime. Do not modify Tachyon Core.
- [x] Make Selective TProxy fail closed for unsupported or incomplete `rule_set_with_subnets`, remote subnet lists, GeoIP/ASN and domain-IP selectors. nftables, iptables and config generation use the complete-plan gate; incomplete cached `.trs/.lst` data falls back to full TProxy. Cached remote CIDR resolution remains a separate future optimization.
- [x] Finish reviewing remaining UBUS, fleet and startup transaction callers for stale snapshots or duplicate publication. UBUS writes/rollback use the UCI gate; CoreManager subscription/selector updates publish under the gate or schedule mirror sync outside reload locks; Telegram quick fixes and snapshot import/restore use commit-and-publish helpers; fleet `managed_routers` is intentionally Store-only because it is not part of the Telegram UCI projection; one-shot legacy import is followed by startup mirror publication. No stale detached-snapshot path was found.
- [x] Implement subscription last-known-good protection: retain cached nodes and metadata on empty results or severe partial shrink (`previous_count >= 3`, `new_count > 0`, parse/fetch issues present, and `new_count * 2 <= previous_count`); accept clean shrink when no issues occurred; preserve source-scoped `last_updated_unix` / `sub_last_error` merge baselines and transaction guards. Regression coverage includes partial shrink, clean shrink, empty results and memory-only/persistent update paths (`09124c9`, `d639d93`).
- [ ] Keep Tachyon Core and the live router unchanged until a separately approved qualification and deployment step.

## P1 — Performance and architecture

- [x] Defer construction of standalone outbound dedup keys until a hidden URLTest member actually needs the comparison; skip unnecessary key generation for visible and known auxiliary members, retain hidden-duplicate behavior and add a focused regression test (`c4b018ff`, `001495dd`). Exact-source CI pending qualification.

- [x] Replace the periodic updater's full `RouterStoreData` clone with two component eligibility decisions and a compact `UpdateAvailableNoticeConfig`; release the Store guard before cache/outbox I/O. Add a snapshot regression test (`7431f63`, `5f137d5`, `a267803`, `b48590c`).
- [x] Add a five-minute per-component backoff after failed automatic update checks using the existing `PortableAtomicU64`; skip version/cache work while the backoff is active, leave manual checks unthrottled, and test expiry/reset (`80dd8f6`).
- [x] Preserve DNS `tcp` and `h3` resolver transports: TCP keeps type/port 53; H3 supports `h3://` and explicit `h3` over `https://`, emits TLS/SNI, `/dns-query`, POST and the DNS message Accept header; custom DNS rules precede the FakeIP fallback (`bff8a2a`). Tachyon Core remains unchanged.
- [x] Extend H3 to global, safe-minimal and routed DNS generation; retain ECH, encrypted detours, hostname bootstrap and encrypted-only fallback groups, with three focused regression tests (`c6381e3`).

- [x] Restore section-pool filter controls for connection/FPTN sections, merge legacy UCI values without duplicates and remove legacy keys after save; add Vitest coverage (`e4432276`). Frontend CI passed in workflow #2939; exact-source integrated CI #2955 is in progress.
- [x] Extract the remaining protocol-specific URI decoders into `src/config_gen/proxy_uri.rs`, keeping the parent parser API and shared Core helpers stable.
- [x] Borrow source-filter graph indexes and group metadata (`nodes_by_tag`, URLTest members, auxiliary members, best-group labels, detours and original-to-final tag keys) instead of allocating duplicate strings; preserve group priority, selector visibility and output naming.
- [x] Deduplicate filtered URLTest members with a borrowed `HashSet<&str>` and pre-reserved output vector, preserving first-seen order and filtering missing nodes in expected O(n) time; add regression coverage (`acd6039`).
- [x] Deduplicate outbound-group source references with borrowed `&str` slices and outbound tags with a borrowed `HashSet<&str>`, preserving first-seen order and enabled-source fallback. Pass the owned tag vector through unchanged when the group has no active filter, avoiding the previous extra clone; add order/fallback regression coverage (`03b8c5e`). Exact-source CI #2955 passed on `8173837f`; no runtime percentage is claimed.
- [x] Borrow Core subscription URLTest member tags from the input JSON instead of allocating owned strings; preserve case-sensitive tag matching and selector visibility behavior.
- [x] Remove per-node host lowercase/copy allocations from subscription stub detection; normalize unsupported-client tags only when uppercase Unicode characters are present, retaining the exact original phrase allowlist.
- [x] Add a direct standard padded Base64 decode path before the legacy whitespace/URL-safe/unpadded compatibility normalization; preserve the fallback behavior and add regression coverage.

- [x] Replace owned URLTest membership keys and labels with borrowed string slices; retain last-group-wins behavior and hidden-node metadata, with a regression test (`c40491f`). Exact-source CI must qualify this change before release.
- [x] Eliminate temporary owned port-spec strings and vector allocation in JSON outbound normalization; retain the shared Mieru range parser and add regression coverage (`8bc8b90`). Exact-source CI pending.
- [x] Audit the pre-change product tree at `a811ca2`: 652 tracked blobs, 28,922,791 bytes, zero identical-blob groups and no matching temporary/build-output paths. No safe deletion candidate established by this scan.
- [x] Extract FPTN token normalization, decoding, outbound expansion and server-IP discovery into `src/config_gen/fptn.rs`; retain the parent-module API and cover preferred-server ordering (`58c5a44`, `37ad9a5`).
- [x] Extract Desync argument parsing, UDP option normalization, per-source/section outbound generation and settings application into `src/config_gen/desync.rs`; retain the parent-module compatibility surface (`e6bc71d`).
- [x] Borrow Amnezia/Xray outbound arrays and source text where possible, using owned strings only for transformed VPN blocks (`4327f7d`, `6c460e1`).
- [x] Consolidate AmneziaWG/Phobos parsing in `src/config_gen/amnezia.rs`; expose parser helpers only to the parent module (`4cf2436`, `3e4f714`).
- [x] Remove the duplicate old Amnezia module body introduced during parser consolidation; restore the single original implementation and its required parser dependencies (`aa4f985`, finalized on current `product` at `b7db850`).
- [x] Reuse the owned parsed Amnezia Xray `last_config` value instead of deep-cloning the same JSON subtree a second time; fallback config cloning and placeholder substitution remain unchanged (`65df875`). This is an allocation reduction by source inspection; runtime impact remains unmeasured.
- [x] Extract JSON and Clash YAML subscription payload parsing into `src/config_gen/subscription.rs` while preserving the parent-module API (`6fa9cb6`).
- [x] Avoid temporary lowercase FPTN strings and per-host dedup allocations with ASCII-insensitive prefix checks and borrowed `(host, port)` keys (`463f82f`).
- [x] Reuse one lazy DHCP split-DNS snapshot across server isolation and local DNS generation within a config compilation (`82d953d`).
- [x] Reuse one lazy WAN DNS snapshot across bootstrap, main fallback and custom/routed DNS during config compilation. Added deterministic routed-DNS regression coverage for deduplication, IPv6 filtering and encrypted DNS without plaintext WAN fallback. Exact-source CI pending.
- [x] Gate test-only imports behind the matching feature/test conditions after module extraction (`69d72e3`).
- [x] Remove the duplicate section-preview telemetry fallback parser (324 lines) and reuse canonical `main.stripDynamicServerTelemetry` from `src/helpers/serverFilterName.ts`; preserve local filter-list comparison (`f233038`).
- [x] Apply the actual DNS benchmark recommendation instead of fixed Cloudflare/Google defaults; preserve the current UCI/Store transaction and Core reload path.
- [x] Extract Tailscale endpoint generation/import into `src/config_gen/tailscale.rs` without changing the parent-module call contract.
- [x] Extract UBUS filesystem/command handlers into `src/ubus_bridge/files.rs`; reuse one directory scan for listing and success detection.
- [x] Replace eight REST dispatch parameters with a small `ApiRequest` context and remove the misplaced/obsolete `too_many_arguments` suppressions.
- [x] Extract server-inbound endpoint generation and TLS path helpers into `src/config_gen/server_inbounds.rs` behind the existing `server-inbounds` feature; preserve the narrow parent-module API and feature parity.
- [x] Extract XHTTP extra-layer parsing, transport construction and Core-compatible sanitization into `src/config_gen/xhttp.rs`; keep only the builder and sanitizer visible to the parent module. Behavior-preserving; exact-source CI is pending.
- [x] Extract Xray duration/JSON helpers, TLS/transport conversion and Xray outbound normalization into `src/config_gen/xray.rs`; preserve the parent parser API and sibling subscription and Amnezia parsers through a narrow `pub(super)` interface. Borrow primary XHTTP settings and nested `extra`, retain references to source outbound JSON and balancer arrays instead of cloning them. Existing Xray/XHTTP v2 regression tests remain in place; exact-source CI #2955 is in progress.
- [x] Replace temporary ASCII-lowercase allocations in Xray JSON normalization with borrowed `eq_ignore_ascii_case` checks for boolean values, protocol, network, security and obfuscation type; preserve normalized output and missing-tag fallback semantics, with three focused regression tests (`5b168357`, `4073b0da`). Exact-source CI #2955 in progress; runtime impact remains unmeasured.
- [x] Remove the unnecessary `&` around the already borrowed Xray outbound when invoking the conversion helper; satisfy the Clippy `needless_borrow` gate without suppressions (`ea353b76`). Exact-source CI #2954 in progress.
- [x] Remove the full-payload CRLF replacement copy from Clash YAML subscription parsing; `str::lines()` already recognizes CRLF. Replace temporary lowercase allocations with borrowed ASCII-insensitive comparisons for reserved sing-box types, Clash booleans/transports, Snell obfuscation and YAML section headers. Add BOM/CRLF/case-insensitivity regression coverage (`19a9843e`). The source passed formatting, Clippy, tests and platform checks in #2965; ARM packaging remains in progress.
- [x] Avoid cloning the full `OutboundSource` and cloning merged cached nodes twice during merged-subscription outbound generation. The builder now accepts an owned node vector while borrowing source metadata; regression coverage compares the merged result with a premerged equivalent. This is a structural allocation reduction, not a measured runtime percentage.

- [x] Use compact `startup_projection()` snapshots for AI Doctor, UBUS config-plan, engine-plan and inbound checks.
- [x] Offload synchronous Config Plan analysis from the Tokio executor.
- [x] Build and reuse one complete Selective TProxy target plan per backend compilation, avoiding repeated CIDR parsing for iptables IPv4/IPv6 and OUTPUT rules.
- [x] Remove duplicate JSON/UCI mirror writes after Telegram quick fixes and snapshot operations.
- [x] Keep Telegram Store commits and UCI mirror publication on one serialized path.
- [ ] Benchmark throughput, latency, CPU, peak RSS and allocation counts on the same OpenWRT hardware and configuration before claiming runtime speedups.
- [x] Add indexed Smart Detect eligibility lookups, bounded TRS-result caching, a cheaper no-explicit-target fallback and allocation-free one-off eligibility checks with regression coverage. Structural improvements are in place; benchmark the hot path before claiming numeric gains.
- [ ] Profile remaining subscription hot paths and benchmark the compiled filter plan before porting larger upstream cache changes.
- [ ] Measure lock wait/hold times before changing transaction lock scopes or replacing versioned full-Store mutation candidates.
- [x] Extract telemetry normalization, server-tag matching and subscription/source filtering from `src/config_gen.rs` into `src/config_gen/server_filter.rs`; keep public matching signatures stable and add whitespace/Unicode regression coverage (`84a629f`). The whitespace normalizer now builds one pre-sized output string instead of collecting a temporary `Vec`, joining and copying again.
- [x] Compile allow/deny Thompson-NFA filters once per `OutboundSource`, reuse per-regex scratch buffers and a single lowercase tag buffer across keyword/substring matching, normalize include/exclude keywords once, and borrow the optional prefix. Preserve percent-decoded share-link and whitespace-only filter semantics with regression tests (`6bc4d12`, `5c885e4`, `804d0ad4`, `4f78ca62`).
- [x] Resolve ARP/DHCP MAC-to-CIDR targets with per-MAC and final HashSets, then sort once for deterministic output; eliminate repeated `Vec::contains` scans and test duplicate rows/targets (`ad54cb78`).
- [x] Reuse `ReusableRegex` scratch buffers in `FilterCriteria` as well as compiled per-source filters; keep one-shot `CompiledRegex::is_match` test-only and cover alternating matches/misses.
- [x] Remove per-character linear `Vec::contains` scans when adding the unanchored NFA start state and transition destinations; rely on the existing epsilon-closure visited set for seed deduplication, with repeated-alternation regression coverage (`0580cad5`, test correction `1d49825e`). Exact-source CI #2955 passed on `8173837f`; no runtime speedup percentage is claimed.
- [x] Extract community-list, ruleset and device-target helpers into `src/config_gen/network_lists.rs`; use borrowed ASCII-insensitive checks, iterator-based ARP/DHCP parsing and `HashSet<Ipv4Addr>` deduplication with deterministic output.
- [x] Remove temporary lowercase/format allocations from subscription host normalization and server-prefix matching using borrowed slices and `eq_ignore_ascii_case`; keep the internal host wrapper available for `server-inbounds` and tests only.
- [x] Borrow outbound filter metadata from JSON instead of allocating protocol/transport/security strings; compare filter modes and country criteria without temporary lowercase strings or per-filter uppercase country vectors. Deduplicate group source references with borrowed HashSet membership while preserving first-seen order; add regression coverage (`3b43c0e`, `82a5bcd`, `38045956`).
- [x] Extract outbound dedup-key generation into `src/config_gen/outbound_dedup.rs`; build the normalized key incrementally in one pre-sized buffer and retain tests for protocol-specific differences, exact duplicates and ASCII casefolding (`ecabe9c`, formatting `9e25bcb2`).
- [x] Precompute include/exclude country-filter configuration flags once per filter plan, avoiding a country-list scan for every candidate node; preserve empty/whitespace semantics with two regression tests. Replace temporary lowercase allocation in protocol-suffix matching with a static suffix list and borrowed `eq_ignore_ascii_case` (`fc89cbbb`). Exact-source CI #2966 failed formatting; corrected in `cc45edcb`, #2967 in progress.
- [x] Avoid temporary lowercase strings in JSON boolean parsing and Clash subscription parsing; borrow scalar fields where callers only read them, retaining owned strings only at ownership boundaries and adding case/CRLF regression tests (`19a9843e`, `855713b`, `dfb929e`, `3fc1ca6a`). Exact-source CI #2963 in progress.
- [ ] Continue behavior-preserving extraction of remaining cohesive modules from `src/config_gen.rs` and `fe-app-tachyon/src/views/section.ts`; define tests and dependency boundaries before moving code.

## P2 — Hygiene and branch consolidation

- [x] Re-audit the current `product` tree at `9e25bcb2`: 660 tracked files / 29,037,530 bytes, 0 duplicate blob groups, no suspicious temporary/backup/old/scratch paths and no tracked build-output directories. No further safe deletion candidate was established.
- [x] Verify there are no open PRs.
- [x] Consolidate ARM64 qualification onto `product`; the old qualification ref is inert and has no CI dependency.
- [x] Run the exact-tree deletion gate across source, generators, scripts, packaging, CI, docs, tests and downstream consumers. Remove the stale `docs/project/tasks/WORKER_CYCLE_2_20261205.md` snapshot: it was not referenced by current Roadmap/Engineering Notes, build scripts or CI and duplicated the live project-status source. No runtime source or test files were deleted.
- [ ] Remove the inert qualification ref when a branch-delete operation is available; do not create a replacement branch.

## Exit criteria

1. No stale or unversioned partial mutation can overwrite a newer Store revision.
2. Full replacement/import/restore paths use an explicit expected-revision contract.
3. JSON/UCI mirror and section-cache publication cannot be performed from an older detached Store snapshot.
4. Full/Light behavior and firewall/routing invariants remain covered by regression tests.
5. Exact-head CI and ARM package qualification pass on the final integrated source tree.
6. Runtime performance claims are backed by same-device measurements.
7. Tachyon Core and the live router remain unchanged until separately approved.

## Qualification and cleanup checkpoint — 2026-12-08

- Reviewed source/tree snapshot `f29b9a40`: 660 tracked blobs, 29047136 bytes, recursive tree complete, 0 duplicate blob groups and 0 obvious temporary/backup/build-cache path candidates under the audit patterns. No file removal justified by this audit.
- CI #2965 fully passed on `9e25bcb2`. #2966 stopped at rustfmt; `cc45edcb` incorporates its exact correction. Latest observed CI: #2972 (001495dd): pending; #2971 (c4b018ff): cancelled; #2970 (5d9612b4): cancelled; #2969 (f77307ef): cancelled. Qualify the integrated source before adding more runtime edits; canceled runs do not establish correctness.
- [x] Skip inactive include/exclude evaluation in `apply_server_filter_spec`; gate regex compilation, country detection, outbound metadata and source/name indexes on the active filter side. Add Rust regression coverage for include/exclude/mixed modes, absent include rules, tag order and active proxy metadata (`dab38183`). Exact-source CI #2975 is queued; this is a structural optimization, not a measured runtime gain.
- [ ] Next: profile remaining DNS, subscription and section-filter hot paths; measure allocations, lock wait/hold, throughput, latency, CPU and peak RSS on the same OpenWrt hardware before choosing another refactor.

## Next architecture pass — 2026-12-08

- [x] Extract server-filter evaluation into the existing `src/config_gen/server_filter.rs` module (`15b6d779`); exact-source CI #2987 passed all four jobs, including ARM64.
- [x] Remove redundant per-tag `.to_ascii_uppercase()` from country-filter evaluation (`cfdce218`). Country detection already returns canonical uppercase ISO codes; both country detectors and downstream matching preserve case-insensitive behavior. Added lowercase regression coverage. This is a structural allocation reduction, not a measured throughput claim.
- [x] Remove duplicate requested-device target parsing in `resolve_device_targets_to_cidrs` (`021221c8`): parse MAC/CIDR targets once into `ParsedDeviceTargets`, read ARP/DHCP only when a valid MAC target exists, and preserve validation, all-zero MAC rejection, deduplication and sorted CIDR output.
- [x] Superseded by the measured-performance pass below: the single-pass target resolver and ruleset classifier are committed; exact-source qualification is now tracked by CI #2995.

## CI recovery checkpoint — 2026-12-08

- CI [#2974](https://github.com/Joka-kun/tachyon/actions/runs/48063594186) on `a9ddcfb2`: all four jobs passed, including ARM64 package qualification. This supersedes the older qualification status above.
- CI [#2977](https://github.com/Joka-kun/tachyon/actions/runs/48065882173) on `2927bdf6`: frontend and shell/packager passed; Rust stopped at formatting; ARM64 was skipped. No runtime regression or test success can be inferred from that failure.
- Existing commit `40de670425ba28986a03c72676bb85e7c7247de3` fixes all nine formatting hunks; verified against the actual CI log and resulting file, including the final newline. New [CI #2979](https://github.com/Joka-kun/tachyon/actions/runs/48110379351) was pending at observation. Do not duplicate the fix or create another branch; gate the next runtime refactor on this exact-source run. No measured performance gain or router deployment is claimed.

## Telemetry tokenization independent audit — 2026-12-08

- [x] Reviewed existing `7377afab` patch: split the normalized string directly on whitespace or the original delimiter set, preserve single-token `2d`/`3d` exceptions with `peekable`, and retain protected protocol labels. The implementation and regression test were already committed by a concurrent worker; no duplicate source commit was created.
- [x] Independent JavaScript differential model compared the old replace-then-split and new combined-split token sequences across 531,441 deterministic four-atom combinations (including Unicode whitespace, Cyrillic, punctuation and protocol tokens); zero mismatches. This checks only tokenization equivalence, not execution of Rust predicates or actual allocator/CPU costs.
- [x] Recursive tree at `40de6704`: 660 blobs, 29,063,738 bytes, no duplicate blob groups or obvious temporary/build-output paths. No safe deletion candidate established by this structural audit.
- [ ] Wait for exact-source CI #2987 or successor to pass before another runtime optimization; profile CPU, allocations and RSS on identical OpenWrt hardware and retain original Core unchanged.

## Server-filter module extraction checkpoint — 2026-12-08

- [x] Move `OutboundFilterMeta`, `FilterCriteria`, JSON parsing helpers, outbound metadata extraction, prefix/candidate matching, filter evaluation, `EmptyFallback` and associated tests into the existing `src/config_gen/server_filter.rs` module (`15b6d779`). No new file or dependency.
- [x] Static test inventory across `config_gen.rs` and `server_filter.rs`: 200 test attributes before and after the move; no test names lost or added.
- [x] Exact-source CI #2987 on `68303cbe` passed all four jobs, including Product ARM64 package qualification.
- [x] Country-code normalization now avoids an extra per-tag uppercase String conversion (`cfdce218`); regression test covers lowercase matching.
- [ ] Exact-source CI #2988 on `cfdce218` has passed Frontend, ShellCheck/Packager, Rust tests, Pure-Rust/MIPS, musl checks and the ARMv6/ARMv7 package build; the separate Product ARM64 package qualification remains in progress. This is an older source than current HEAD.
- [ ] No safe file deletion candidate exists in the current tree audit. Continue reference-based cleanup only.

## Next measured-performance pass — 2026-12-08

- [x] Remove the redundant country-code uppercase conversion from the per-tag filter path (`cfdce218`); country detection returns uppercase ISO codes and comparison is case-insensitive.
- [x] Remove duplicate MAC/CIDR target parsing in `resolve_device_targets_to_cidrs` by sharing `ParsedDeviceTargets` between the initial parse and optional table lookup (`021221c8`). ARP/DHCP reads remain conditional on at least one valid MAC. The later `ba86f7f6` duplicate-helper rewrite was reverted by `19a50c6f`; retain the single existing parser.
- [x] Move IP-only ruleset classification and local JSON inspection from `config_gen.rs` into the existing `network_lists.rs` module (`9a9f3f2c`); use one ruleset lookup per tag and add coverage for community, inline and custom-local sources.
- [x] Replace the temporary `Vec<&str>` in `extract_dns_domain_rule_sets` with a direct borrowed match and allocate only retained domain tags; preserve order and duplicates (`9a9f3f2c`).
- [ ] Exact-source CI #2998 on `da47e677` must pass all jobs before the classifier/cache/resolver changes are marked qualified. CI #2995 on the prior source passed all static and cross-compilation checks; its ARM package qualification was still running at the last observation.
- [x] Cache custom-local JSON source classification by path for one config generation (`2a9b8453`). The cache is threaded through route, fail-closed and DNS/AAAA compilation, then discarded on return; it is not process-global. Tests verify one read per path and that a fresh generation observes changed file contents (`da47e677`).
- [ ] Verify whether `source_ip_cidr` is valid in inline rulesets before changing classification. Upstream beta.5 also checks only `ip_cidr` for inline rulesets while recognizing both fields in local source JSON; this is not yet a confirmed fork divergence. Keep behavior aligned with the unchanged Core contract.
- [ ] Review upstream beta.5 old-kernel memory fallback as a separate correctness task. Do not port the upstream `mem_avail_unknown` flag in isolation: local diagnostics, stability report, ubus projections and CLI output derive available RAM from `mem_total_bytes - mem_used_bytes`; unknown memory must be propagated end-to-end.
- [ ] Benchmark target resolution and server filtering on identical OpenWrt hardware; record CPU time, peak RSS, allocations, throughput/latency and generated-config equivalence. No percentages without measurements.


## Per-compilation local ruleset cache and repository cleanup — 2026-12-08

- [x] Add `IpOnlyRulesetCache` keyed by local source path. Repeated custom-local JSON classification reuses one parsed result within the current compilation; both positive and negative results are cached.
- [x] Scope the cache to `compile_core_config_with_rt_dir` and thread it through route matching, fail-closed exclusions, AAAA DNS rules and custom DNS generation. No process-global state or dependency was added.
- [x] Add tests proving a same-generation lookup remains stable after the source file changes, while a new cache/generation sees the changed file (`da47e677`).
- [x] Remove unreferenced `tmp_msg.txt` and normalize the root-only ignore rule; retain all generated assets and source files whose build/runtime references remain.
- [ ] Await exact-source CI #3005 on `63caf465`; #2996–#3004 were cancelled or failed at formatting before the latest corrections.

## IP-only ruleset classifier module extraction — 2026-12-08

- [x] Move `local_json_ruleset_is_ip_only`, known IP-only community tag classification and `is_ip_only_ruleset_tag` from `config_gen.rs` into the existing `src/config_gen/network_lists.rs` module (`9a9f3f2c`). No new module or dependency.
- [x] Resolve the matching ruleset entry once per tag rather than scanning `rule_sets` separately for custom-local and inline checks.
- [x] Rewrite `extract_dns_domain_rule_sets` to match String/Array directly, removing the intermediate `Vec<&str>` while preserving input order, duplicates and the `None` result for empty/all-IP-only lists.
- [x] Add regression coverage for known IP-only and mixed community tags, inline IP-only vs mixed rulesets, custom-local JSON source files and DNS tag order/duplicates.
- [x] Preserve `#[allow(clippy::too_many_arguments)]` on `collect_condition_aaaa_dns_rules` in follow-up fix `3ea088cc`.
- [ ] Exact-source CI #2994 on `3ea088cc` failed only rustfmt; `46f5f2f2` applies those corrections. The cache and compiled server-name matcher are included in exact-source CI #3005; do not mark them qualified yet.


## Precompiled outbound-name matching — 2026-12-08

- [x] Compile include/exclude outbound-name filters once per `apply_server_filter_spec` call, precomputing trimmed, prefix-stripped and telemetry-normalized filter forms (`ec3c36a2`).
- [x] Create one lazy `ServerNameCandidate` per outbound tag and reuse its normalized forms across include and exclude evaluation. Exact and known-prefix matches avoid candidate telemetry normalization.
- [x] Preserve the existing matching order and identity rules: telemetry is ignored, but numbered server labels and protocol suffix semantics remain distinct. The old unused `server_tag_matches` wrapper was removed.
- [x] Add regression tests for exact/prefix fast paths, telemetry changes, numbered identities, protocol suffixes and combined include/exclude output.
- [ ] No throughput or allocation percentage is claimed yet; benchmark against the prior matcher on the same tag/filter corpus after exact-source CI #3008 qualifies.


## Exact rustfmt recovery for cache and outbound matcher — 2026-12-08

- CI #3002 on `ec3c36a2` failed only `cargo fmt --all --check`. The diff was limited to formatting in `network_lists.rs`, `server_filter.rs` and `config_gen.rs`; Clippy, unit tests, musl and package steps were skipped.
- Applied only the formatter-reported changes in `e125556f`, `a4ad3d0d` and `63caf465`. No runtime logic changed in these style commits.
- Exact-source CI #3005 targets `63caf465`. ShellCheck/Packager passed; Frontend is running; Rust and Product ARM64 jobs are pending. Keep qualification open until every job passes.


## FakeIP direct GeoIP pre-resolve preservation — 2026-12-08

- The direct GeoIP exception branch (geoip_mode = exclude_direct) emits an IP-only direct route. It must pre-resolve under FakeIP even when the parent section itself is a proxy route and does not request generic pre-resolution.
- The shared maybe_emit_ip_pre_resolve helper is now called with forced pre-resolution for this direct exception only (354599c2); ordinary condition and synthetic-section call sites retain their section-level policy.
- Extended test_geoip_mode_exclude_emits_inverted_rule_set with FakeIP enabled and asserts the DNS resolve rule precedes the direct GeoIP route.
- CI #3007 on 354599c2 failed only rustfmt; the exact correction is in 3c10f75e. Exact-source CI #3008 on 3c10f75e is pending; do not mark this correction qualified until all jobs pass.


## Selective upstream beta.6 compatibility pass — 2026-12-08

- [x] Review upstream commit `8bb476cc` individually; do not bulk-import the beta.6 release or change the fork package version.
- [x] Port the shared password-user builder for Mieru, FPTN, TrustTunnel, Snell and MASQUE. Active clients are retained in order; an empty client password falls back to the server password; disabled/expired/quota-exhausted clients are already filtered by the existing active-client snapshot; empty credentials do not produce an invalid inbound.
- [x] Generate missing username/password/UUID values for Studio-created server presets without overwriting explicit values. The regular server editor already had equivalent defaults; this closes the Studio quick-create path.
- [x] Reuse the stored preferred subscription User-Agent when automatic selection is enabled; explicit mode continues to normalize the manually selected value.
- [x] Add Rust and frontend regression tests. No dependencies or files were added; no alternative engine, Core change, or router deployment.
- [ ] Exact-source CI #3009 on `22b26418` must pass all jobs before qualification. No performance percentage is claimed for this correctness/compatibility patch.

## CI concurrency correction — 2026-12-08

- CI #3008 was cancelled when #3009 started because `.github/workflows/ci.yml` still set `cancel-in-progress: true` for pushes to `product`, contradicting the engineering contract.
- Commit `d731ea03` changes `cancel-in-progress` to pull-request events only. Active `product` qualification runs are preserved; a newer pending product run may wait in the concurrency queue.
- Verified: after the roadmap sync, #3014 (run `48160453712`) entered `pending` while #3013 remained `in_progress`; #3013 was not cancelled. The product-run queue policy works. No branches or PRs are involved.


## Current source and qualification checkpoint — 2026-12-08

- Application source commit: `32f22c90`; generated frontend synchronization commit: `525259e6`; active branch: `product`.
- Selective beta.6 fixes are implemented in `22b26418`: active multi-client password users for Mieru/FPTN/TrustTunnel/Snell/MASQUE, safe omission of empty credentials, Studio server-template credential defaults, and preferred subscription User-Agent reuse.
- Exact Prettier corrections are committed and the strict CI check is restored. The temporary write-mode diagnostic was removed from `.github/workflows/ci.yml`.
- CI #3013 has passed Frontend CI/Locale Sync and ShellCheck/Packager; all 180 frontend test files and 1,722 tests passed in the diagnostic run #3012. In #3013, Rust formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust audit and MIPS32 atomic compatibility have passed; musl cross-target checks are running and ARMv6/ARMv7 plus Product ARM64 packaging remain pending.
- Product branch now has 3 refs total (`main`, `product`, historical qualification ref) and 0 open PRs. No new branches, dependencies or files were added.
- Repository audit: 660 blobs, 29,135,836 bytes, no empty files, duplicate blobs or suspicious backup/temp/cache paths. No files deleted in this pass because no additional safe deletion candidate was proven.
- No performance percentage is claimed from a correctness/compatibility patch. Next measured pass remains target resolution and server filtering on identical OpenWrt hardware, with generated-config equivalence, CPU, peak RSS, allocations and throughput/latency recorded.
- Tachyon Core, router configuration and live deployment remain untouched.


## Product-run queue verification — 2026-12-08

- Confirmed the corrected concurrency behavior: #3013 remains active while #3014 (run `48160453712`) waits in `pending`.
- This verifies that a newer product push no longer cancels the active qualification. Only pull-request runs are configured as cancellable.

## Server filter short-circuit and qualification — 2026-12-09

- CI #3013 (32f22c90) and #3014 (1eab7765) completed successfully; these runs do not qualify subsequent source changes.
- Simplify final server-filter evaluation to inclusion AND NOT exclusion, with lazy evaluation: candidates rejected by inclusion skip exclusion regex/name/parameter matching. Include-only, exclude-only and mixed semantics and output order remain unchanged.
- Add a mixed-mode regression covering interleaved accepted and rejected candidates with a reused exclusion regex. Exact-source CI for this change and hardware benchmarks remain pending.
- Tree audit at 131622a8: 660 blobs, 29,141,041 bytes; no empty blobs, identical blob duplicates or obvious backup/cache paths. No deletion justified by this audit.
- No new dependencies, files, branches, Core changes or router deployment. Performance gains are not measured; benchmark target resolution and server filtering with identical fixtures and hardware before claiming percentages.

## Shared low-RAM list selection — 2026-12-09

- [x] Reuse the existing total-RAM reader for manual and scheduled list refresh via one `CoreManager::use_low_ram_lists` helper. Preserve the Linux-only threshold (positive physical RAM below 256 MiB) and normal-list behavior if memory information is unavailable.
- [x] Move manual refresh's procfs read before the Store read lock, and avoid reading procfs when a nonzero Core memory limit is already configured. This removes one unnecessary file read on that spawn path and removes duplicated parsing code; no data-plane throughput gain is claimed.
- [x] Re-audit the previous exact tree `131622a8`: 660 tracked blobs, 29,141,041 bytes, zero empty files or duplicate blob groups and no suspicious temporary/backup/build paths. No safe deletion candidate identified by this inventory; no files or dependencies added or deleted.
- [x] CI #3018 was superseded/cancelled by later product pushes; the helper remains in the current branch and was included in CI #3022, which passed all jobs. The legacy MemAvailable compatibility fix and consumer guards are now integrated in `bb6d83c6` and `69d18e70`. Measure on the same target hardware before reporting CPU/RSS/latency/throughput improvements.
- [ ] MCP Lab lists only its capacity-test and mcp-lab workspaces; VPN is not registered, and the exposed interface does not provide workspace registration or shell execution. No router or mini-PC runtime changes were performed.

## 2026-12-09 — Lazy server-filter predicate evaluation and exact-source follow-up

- [x] Inspect the latest qualified server-filter path and identify repeated work: country detection occurred before include/exclude evaluation, and prefix/name/country OR predicates were all evaluated eagerly.
- [x] Change evaluation to prefix → name/regex → country, lazily cache the country result per candidate, preserve the explicit disabled-country-detection mode, and short-circuit proxy-parameter AND/OR evaluation when the result is already determined.
- [x] Add regression tests confirming a prefix match does not invoke country detection and disabled country detection still leaves country filters unmatched. Preserve existing mixed-mode, name-filter and proxy-parameter regression coverage.
- [x] CI #3024 failed only at Rust formatting in `server_filter.rs`; the exact rustfmt correction is in `a40ea0c8`. CI #3026 is validating that corrected source; CI #3027 validates the combined current source including memory unknown-state propagation.
- [ ] After exact-source CI passes, benchmark representative server-filter configurations with country, prefix, regex and proxy-parameter combinations on the same OpenWrt hardware. Report allocations, CPU, p50/p95 and peak RSS; do not infer throughput gains from source inspection.
- No new dependencies, files, branches or PRs. Tachyon Core, router configuration and deployed services remain untouched.


## 2026-12-09 — Shared low-RAM detection cache

- [x] Commit [6865ae79](https://github.com/Joka-kun/tachyon/commit/6865ae793341ede8ceb1189beea76f46287ceddd) moves the physical `MemTotal` read into `sys_info`, caches only a successful read in `OnceLock`, and delegates both list-selection and Core memory-policy call sites to the shared helper. Failed procfs reads remain retryable.
- [x] Preserve the existing strict threshold (`MemTotal < 256 MiB`) and Core memory-limit behavior. Regression tests cover 1 KiB, just below the threshold, the exact threshold, zero and unknown values. No new files or dependencies.
- [ ] Exact-source CI #3042 was cancelled when the formatting-only follow-up `e8bdccb3` superseded it; CI #3043 is pending for the corrected current source.


## Exact-source Clippy cleanup after Amnezia extraction — 2026-12-09

- `compact_vpn_uri` is now referenced directly from `config_gen::amnezia` in its unit test instead of being re-exported from the binary's main config compiler module. `diagnose_amnezia_vpn_uri` remains the intended public re-export.
- The selective-TProxy ASCII matcher now relies on Rust auto-deref for `&str` candidates, removing the `clippy::explicit-auto-deref` warning without changing comparison semantics.
- Exact-source CI #3065 for `61658b7f` passed formatting but failed Clippy on those two warnings; unit and target jobs were skipped. Exact-source CI #3066 for `a411c452` is running; ShellCheck/Packager passed, Frontend is in progress, Rust/target checks have not yet completed.
- No runtime logic, dependencies, new files, branches, PRs, Tachyon Core changes or router deployment in this cleanup commit.
