# Tachyon Fork — project status

Last updated: 2026-12-04 21:14 UTC

> Point-in-time GitHub and project snapshot. Verify the live PR head and its exact checks before every rebase, merge, package promotion or deployment. Historical implementation details are in ENGINEERING_NOTES.md.

## Repository and source of truth

- Fork: Joka-kun/tachyon. Upstream: Dushnilin/tachyon.
- Rust integration baseline: integration/product-upstream-20261204 at 3820165767c77011d4fcd39957b8ed8322f09f80 (90 commits ahead / 0 behind upstream at the recorded baseline).
- Upstream 2.0 mirror: 0d3109340aad4ccbbce6602b6c9bac3f1a555e13.
- Default main is the historical ucode line; do not use it as the Rust 2.0 integration base. product is a separate diverged line.
- Canonical engineering docs are maintained in PR #42 on docs/project-source-of-truth-20261204. PR #42 is open and unmerged.

## Architecture invariants

- One Tachyon control-plane daemon plus separate upstream Tachyon Core.
- OpenWrt uses procd, UCI and ubus; Entware retains its init integration.
- REST, UBUS, MCP and Telegram are adapters over shared domain operations.
- One checked transaction owner for mutable state; one lifecycle owner for install/backup/rollback; explicit OpenWrt and Entware platform boundaries.
- UCI files and mtime/pending-reload state are compatibility boundaries for LuCI batch edit/apply and external UCI edits.
- Preserve config JSON, routing, DNS, WireGuard, firewall, transaction, backup/rollback and restart semantics.
- No Tachyon Core changes. No behavior changes without dedicated compatibility tests.

## Current exact-head CI

| PR | Focus | Exact head | CI run | Current evidence |
|---|---|---|---|---|
| #82 | Safe file cleanup | 08bd4145664e8329786c709434af3ec4a9731b42 | 47390790507 | 4/4 SUCCESS, including ARM64 package |
| #84 | DNS CLI self-test dedup | 7badeca9f72532febdb6f10fec7b0721d190be5b | 47394511412 | 4/4 SUCCESS, including ARM64 package |
| #89 | Geo helper extraction / allocation reduction | 642e206b746e32834ab3239e346b2038c5b45d7a | 47386686685 (code-bearing SHA dfb102d) | 4/4 SUCCESS on code-bearing SHA; current head differs only in four PO/POT timestamp files; 17/0 ahead/behind current #48. Reuse after parent qualification; current-head artifact provenance still required. |
| #90 | Narrow CLI snapshots / JSON-copy and lock reduction | b0d79e07132e3f937ca3cffb9f388db954648e53 | 47400565214 | 4/4 SUCCESS, including ARM64 package |
| #91 | AdGuard and Smart Detect snapshots | a94878361b84fc7bdbdaf034598db48d64acafb6 | 47400725982 | 4/4 SUCCESS, including ARM64 package |
| #96 | Telegram observer and AI Doctor snapshots | 152bf7fe77f32b03e183742ec966da9914937da5 | 47400831544 | 4/4 SUCCESS, including ARM64 package |
| #87 | WDTT/CSQTT URI parser | 78aad7cced35eed4a287b866cde4dc190d229ad4 | — | Current head has CI workflow + locale changes; previous package run 47381880033 was cancelled. Exact-head qualification pending. |
| #93 | UBUS CLI extraction | 39250a24a3bead909c7d07fa14b829a194213504 | 47395048572 | 4/4 on exact head; 52 ahead / 13 behind current #84 |
| #97 | Doctor/Leak/FakeIP snapshots | 156517fdfdb93fea1d32f5c13c0bab04aaf09ea0 | 47393619910 | 4/4 on an older-parent head; rebase required |
| #98 | UBUS leak-check snapshot | 8e71835dc22eb2db7c793b5a215704ef00f2db05 | 47393635533 | 4/4 on an older-parent head; rebase required |
| #99 | Pure-Rust telemetry + Telegram projections / observer snapshots | `a86f69655346962db89dc138522ffbd9a99038c0` | `47426558104` | ShellCheck/Packager PASS; Frontend/Locale running; Rust/Clippy/tests/cross-target/package gates pending. Stale base; not mergeable. |
| #105 | Combined #91 + #96 qualification stack | `253032fbdacc70ab12dbe6ed0c033445e6a90250` | `47411287623` | 4/4 PASS including ARM64 package. Artifact `15883471864` verified: source/tested SHA exact, APK/IPK binary SHA identical and checksums pass. Draft/unmerged. |
| #107 | Store/platform boundary extraction | `21e569c4ff789d5a5fef00e28df14fb91b6c169a` | `47415696712` | ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, tests, service-probe, Pure-Rust/musl and MIPS32 PASS; musl cross-compilation running. Draft. |
| #100 | API bootstrap snapshot | ab107d3fbc969070fc43e66385296146f1a6720d | 47392969543 | 4/4 on an older-parent head; rebase required |
| #103 | Latency failure reasons | 78dd19baf37f24f6ba7e03fc9c9817c25d0dda90 | 47398290924 | 4/4 on recorded exact head |
| #110 | Telegram read-only snapshots | `0235f4d80acebfbbc0da23b1fba63b70fc44c35b` | `47415741780` | ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, tests, service-probe, Pure-Rust/musl and MIPS32 PASS; musl cross-compilation running. Draft. |

A passing parent or sibling run does not qualify a rebased or combined head. All implementation PRs remain open; keep Draft status until ancestry, review and combined CI are complete.

## PR #99 — current implementation and blockers

Current #99 head is `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`. Run `47414967746`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl audit, MIPS32 atomic compatibility, musl cross-compilation and frontend artifact download passed; ARMv6/ARMv7 package build is running.


- src/ubus_bridge.rs defines the typed TelemetryStoreSnapshot and snapshot-based tag display map/resolver.
- Tag-display-only paths avoid copying AdGuard inline-rule inputs. Full telemetry attaches the detached InlineRulesInputSnapshot only where ingestion needs it.
- src/adguard_hosts.rs accepts the detached inline-rule inputs in the production ingestion path; store-shaped compatibility adapters are test-only.
- src/tg_bot.rs notification consumers use the snapshot-based API.
- src/tg_bot/menus.rs node selection builds the tag snapshot under a short read lock rather than cloning the full RouterStoreData.
- DTO tests now cover source/server/parental/schedule display fields, fallback labels, quota saturation, page boundaries and section count parity. Full callback-level output parity remains a review gate.
- src/store.rs provides an inert projection base without runtime credential generation or platform probing; normal Default behavior remains runtime-oriented.
- The current PR changes five source files. Its older PR description still claims a one-file scope and must be corrected before review.

Failure and correction trail:
- Head 619fed312c6cdd62a82f7503ccca2692e3d3053c failed Rust compilation in run 47402215434 because five Telegram notification call sites referenced removed store-shaped helpers.
- Head 6c86535e02a0d2ba39f9f0b1834b5dcea23d9351 migrated those call sites to the typed snapshot API, but run 47407046163 failed rustfmt in src/tg_bot.rs.
- Head c3cc11f2e943ca8cf4e8699e836ca225a7bc8ba6 applied rustfmt's formatting.
- Head 5ed0ab88fccfab8834033b8f42725e22b6c0b204 removes the remaining full-store clone from Telegram node selection. Run 47407906612 must qualify this exact head.
- Run 47407906612 failed Light Clippy because `telemetry_tag_display_snapshot` was unused when `tg-bot` was disabled. Commit `32f1d759` gates that wrapper with `#[cfg(feature = "tg-bot")]`; push run `47408638981` has Full/Light Clippy and unit tests passing, but its cross-target/package steps and a full PR-event run remain outstanding.

No performance benchmark has been run; no numeric speedup is claimed.

## Branch graph and integration blockers

Current comparisons are ahead / behind:

- #82 → #84: 8/0.
- #84 → #90: 61/0.
- #48 → #89: 17/0.
- #90 → #91: 28/0.
- #90 → #96: 40/0.
- #91 → #99: 39/103.
- #96 → #99: 44/120.
- #90 → #99: 44/80.
- #84 → #93: 52/13.
- #90 → #97: 24/52; #90 → #98: 20/51; #90 → #100: 3/52.

#91 and #96 are individually green sibling branches. Their combined tree is now preserved on `qualification/product-upstream-snapshot-stack-20261204` (head `253032fbdacc70ab12dbe6ed0c033445e6a90250`) and tracked by Draft PR #105 against #90. Push run `47411287623`: ShellCheck/Packager PASS; Frontend/Locale is in progress; Rust/package gates pending.

## Router snapshot — last recorded read-only observation

> Historical snapshot; not refreshed in this documentation update. Preserve SERVICE_RUNNING_HOLD until a separately authorized read-only audit.

- ARM64/aarch64; reported Tachyon 2.0.0-rc.5; Core running.
- RAM total 494,912 KiB; available 254,528 KiB. Core RSS 38,043,648 bytes.
- Overlay 84% used; 30,132 KiB available.
- Installed source/package SHA is not matched to a GitHub artifact. Router audit returned SERVICE_RUNNING_HOLD; general health probe failed. Do not stop/restart services or deploy to bypass this hold.

## State ownership and transaction integrity

- Baseline lexical scan found 31 ignored core.apply_or_reload() results in api.rs, 13 ignored UCI-sync results in ubus_bridge.rs, and persist_json_sections() discarding JSON/UCI write errors. These are source call-site counts, not runtime counts.
- PR #57 adds stale-candidate regression coverage; #60 adds ExpectedStore generation/snapshot checks; #66 applies checked commits to 27 partial REST mutation paths; #73 captures source state before async parsing; #79 adds compatibility persistence receipts. These are staged PR changes, not all merged baseline behavior.
- Remaining work: define overwrite/revision semantics for full replacement/import/restore, propagate persistence/apply receipts, reconcile UCI staging with canonical RouterStoreData/tachyon.json, and test restart recovery.
- Preserve intentional candidate clones used by checked transactions.

## Cleanup evidence

- Current integration baseline `3820165767c77011d4fcd39957b8ed8322f09f80`: 634 blobs / 29,675,522 bytes. The compiled `.lmo`, orphan divider SVG and stale SFTP `.env.example` are still present on this baseline; `tmp_msg.txt` is absent.
- PR #80 and #82 are open Draft cleanup branches with previously recorded green exact-head CI; their deletions are not yet integrated into this baseline. PR #83 is open Draft against legacy `main`; do not transplant its `tmp_msg.txt` deletion into Rust 2.0.
- The 36 EN/RU documentation screenshots and README illustrations are referenced. PO/POT mirrors share blobs but are consumed by separate frontend/LuCI packaging paths. `platform_keenetic.rs` is referenced by `sys_info.rs`.
- No additional safe orphan deletion is established. Do not delete files from the integration baseline until the cleanup stack is reconciled on the correct product base and exact-head package CI passes.

## Local workspace hold

> Last recorded local workspace state; not inspected or modified during this update.

- Home Lab VPN working copy: branch main, HEAD 0f4e53e3d55ff95dcfc3c67b5c7f485ef00c244a; tracked edits in openwrt/ROADMAP.md and openwrt/STATUS.md, 27 untracked entries, index HOLD_INVALID_INDEX_RECEIPT.
- Preserve all of it. No git clean, bulk deletion, index repair or source write until ownership and manifest are reconciled.

## Constraints

- No Tachyon Core changes; no router configuration changes, service interruption, merge, release, package promotion, install or deployment without explicit authorization.
- No broad cleanup; no deleting generated assets, package inputs, translations, documentation images or referenced modules without source/build/runtime proof.
- No performance claim without reproducible same-device before/after measurement.
- Do not bypass SERVICE_RUNNING_HOLD by stopping or restarting services.

## 2026-12-04 19:25 UTC — current #99 exact-head checkpoint

PR #99 current head is `5ed0ab88fccfab8834033b8f42725e22b6c0b204`. Run `47407906612`: ShellCheck/Packager PASS and Frontend/Locale PASS; Rust Check/Test/Pure-Rust Audit is running Clippy. Unit tests, cross-target checks and qualified ARM64 package gate are pending. Run `47407602484` was cancelled after a newer branch push; it is not a failed run. Previous run `47407046163` failed only rustfmt; commit `c3cc11f2e943ca8cf4e8699e836ca225a7bc8ba6` applies rustfmt output.

Commit `5ed0ab88fccfab8834033b8f42725e22b6c0b204` also removes the full-store clone from Telegram `handle_sec_pick` where the store was used only to build the telemetry display snapshot. The read guard is held only while building the detached snapshot and is released before label-map construction.

Current branch comparisons (ahead/behind): #91→#99 = 38/103; #96→#99 = 43/120; #90→#99 = 43/80. Parent-first reconciliation and combined-head CI remain mandatory. #90/#91/#96 remain 4/4 SUCCESS on their exact heads (runs `47400565214`, `47400725982`, `47400831544` respectively). #103 remains 4/4 SUCCESS on run `47398290924`; #93 remains 4/4 on `47395048572`, with parent synchronization outstanding.

No PR merged, no package promoted, no release/install, and no router/Tachyon Core/service changes or deployment.

## 2026-12-04 19:28 UTC — current #99 feature-gate checkpoint

PR #99 current head: `32f1d759fb2146004c9e9447049aac54cb45f1a4`. Push run `47408638981`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust/musl dependency audit and MIPS32 atomic compatibility passed; musl cross-compilation is in progress; frontend artifact download and ARMv6/ARMv7 package build are pending. No PR-event run is expected: ci.yml limits pull_request to main/master/product/2.0; this PR targets a qualification branch and is validated by push.

Run `47407906612` passed formatting but failed Clippy because `telemetry_tag_display_snapshot` was unused in Light, where `tg_bot` is excluded. Commit `32f1d759fb2146004c9e9447049aac54cb45f1a4` correctly gates that helper with `#[cfg(feature = "tg-bot")]`, matching the module declaration in `src/main.rs`; no dead-code suppression was added. The new exact-head run must pass all required jobs.

At #99 head `33e61a5`, static inventory finds 41 full-store clone sites (20 read-only, 21 checked transaction/mutation paths) and 10 full LiveTelemetry clones. PR #110's stacked head `0235f4d` reduces this to 38 store clones and 9 live clones. Preserve the 21 checked transaction paths.

Current comparisons (ahead/behind): #91→#99 = 39/103; #96→#99 = 44/120; #90→#99 = 44/80. Parent-first reconciliation and combined-head CI remain mandatory. No PR merged, package promoted, release/install or router/Tachyon Core/service deployment.



## 2026-12-04 19:30 UTC — PR #99 Light-build Clippy correction

- Confirmed PR #99 branch head is exactly `32f1d759fb2146004c9e9447049aac54cb45f1a4` (comparison branch-to-commit: identical).
- Previous full PR run `47407906612` on `5ed0ab88fccfab8834033b8f42725e22b6c0b204` passed rustfmt, then failed `cargo clippy --all-targets --no-default-features --features light -- -D warnings`: `telemetry_tag_display_snapshot` was dead code when the `tg-bot` feature was disabled. The helper is consumed only by Telegram menu code.
- Committed a minimal fix in `src/ubus_bridge.rs`: `#[cfg(feature = "tg-bot")]` on the Telegram-only wrapper. No broad lint allowance, dependency, public API or runtime behavior change.
- Push workflow run `47408638981`: ShellCheck/Packager and Frontend/Locale SUCCESS; Rust Check/Test/Pure-Rust Audit is now in progress; no ARM64 package job has been reported yet. No PR-event run is expected for this qualification-branch base; push is the configured qualification trigger.
- PR #99 remains Draft. Its changed-file list still spans `src/adguard_hosts.rs`, `src/store.rs`, `src/tg_bot.rs`, `src/tg_bot/menus.rs` and `src/ubus_bridge.rs`; correct the PR description and reconcile the branch against current parents before review or promotion.
- No merge, release, install, package promotion, router/Core/service change or deployment occurred.

## 2026-12-04 19:29 UTC — CI progress correction for #99

Current exact head remains `32f1d759fb2146004c9e9447049aac54cb45f1a4`, run `47408638981`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit and MIPS32 atomic compatibility PASS. Musl cross-compilation is in progress; frontend artifact download and ARMv6/ARMv7 package build are pending. No qualified ARM64 package job is visible. The PR remains Draft and unqualified.


## 2026-12-04 19:33 UTC — exact-head refresh

- #90/#91/#96 current heads each have 4/4 SUCCESS, including ARM64 package qualification: runs `47400565214`, `47400725982`, `47400831544`.
- #99 current head is `32f1d759fb2146004c9e9447049aac54cb45f1a4`; run `47408638981` has ShellCheck/Packager and Frontend/Locale PASS, with Rust unit tests in progress. The previous compile failure on `619fed3` is corrected by migrating the Telegram observer to the typed display snapshot API. Keep Draft until exact-head Rust, cross-target and package jobs complete.
- #99 remains diverged: #91→#99 39/103, #96→#99 44/120, #90→#99 44/80. Parent-first reconciliation and combined-head CI are still mandatory.
- #87 current head `78aad7cced35eed4a287b866cde4dc190d229ad4` includes a 24-line CI rerun-safety change and generated locale metadata beyond the code-bearing parser commit. Previous run `47381880033` was cancelled during package qualification; current-head CI is not established.
- #100 and #103 remain green on their recorded heads, but their branch-parent alignment is not sufficient for promotion.
- No PR merge, release, package promotion, install, router/Tachyon Core/service change or deployment occurred.


## 2026-12-04 19:34 UTC — PR #99 current qualification progress

- Exact head `32f1d759fb2146004c9e9447049aac54cb45f1a4`, push run `47408638981`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy Full/Light, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit and MIPS32 atomic compatibility all PASS. Musl cross-compilation and frontend artifact download PASS; ARMv6/ARMv7 package build is in progress.
- No completed qualified package is available yet. Keep PR #99 Draft; no PR-event run was returned for this SHA at last inspection.
- PR #99 base ref points to the #91 qualification branch, but the PR base SHA is still `d38745b49600e9b88c718caaaae4d6425ba86c6a`; current #91 head is `a94878361b84fc7bdbdaf034598db48d64acafb6`. Current divergence: #91→#99 = 39/103; #96→#99 = 44/120; #90→#99 = 44/80 (ahead/behind). Parent-first reconciliation and combined-head CI remain mandatory.
- No merge, release, package promotion, install, router/Tachyon Core/service change or deployment occurred.

## 2026-12-04 19:36 UTC — PR #99 exact-head CI update

Current head `32f1d759fb2146004c9e9447049aac54cb45f1a4`, run `47408638981`:

| Gate | State |
|---|---|
| Frontend/Locale | PASS |
| ShellCheck/Packager | PASS |
| rustfmt | PASS |
| Clippy Full/Light | PASS |
| Unit tests | PASS |
| Service-probe prerequisites | PASS |
| Pure-Rust dependency audit | PASS |
| MIPS32 64-bit atomic compatibility | PASS |
| musl cross-compilation | PASS |
| Frontend artifact download | PASS |
| ARMv6/ARMv7 release package | IN PROGRESS |
| ARM64 package qualification | Not reported for this run |

The run has not yet produced a qualified release package. PR #99 remains Draft and must still be reconciled with current #91/#96 before combined-head CI. Branch comparisons remain #91→#99 = 39/103, #96→#99 = 44/120, #90→#99 = 44/80 (ahead/behind).

The PR description now reflects the five changed files and the current exact-head evidence. No PR merge, release, package promotion, install, router/Tachyon Core/service change or deployment occurred.

## 2026-12-04 — latest source and cleanup checkpoint

### PR #99

Current head: `3c3077310a57fc2d571273f340f3863244c788b1`. Run `47410531338`: ShellCheck/Packager PASS; Frontend/Locale PASS; Rust Check/Test/Pure-Rust Audit running at last inspection; ARM package gate not yet reported.

Commit `3c3077310a57fc2d571273f340f3863244c788b1` adds narrow page projections to Telegram server/source list renderers and removes two full-store clones. It copies only display fields for the six visible rows rather than cloning full server configurations, client lists, outbound subscription settings, proxy links and cached nodes. Read guard is released before formatting/keyboard construction.

Menu full-store clone inventory: 52 remaining (29 read-only, 21 mutable candidate/transaction, 2 device snapshot), down from 54. No bulk deletion or transaction weakening.

Branch ahead/behind: #91→#99 = 40/103; #96→#99 = 45/120; #90→#99 = 45/80. Parent-first reconciliation and combined-head CI are still mandatory. PR #99 remains Draft.

### Cleanup

PR #82 exact-head run `47390790507` passed 4/4 jobs, including ARM64 package. It removes only the orphan README divider SVG and stale SFTP `.env.example`, and remains Draft/stacked. PR #83 removes only `tmp_msg.txt`; its content is represented in PR #103 tests and implementation, so deletion remains coordinated. PR #103 head `78dd19b` passed exact-head run `47398290924` 4/4 and remains Draft/stacked.

No PR merged, package promoted, release/install or router/Core/service deployment. No numeric performance gain claimed.

## 2026-12-04 — exact-head CI progress refresh

Current #99 head remains `3c3077310a57fc2d571273f340f3863244c788b1`, run `47410531338`. ShellCheck/Packager and Frontend/Locale passed. In Rust Check/Test/Pure-Rust Audit, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit and MIPS32 atomic compatibility have passed. Musl cross-compilation target check is running; frontend artifact download and ARMv6/ARMv7 package qualification have not yet started/completed. Do not mark the exact head fully qualified until the remaining steps and package gate pass.
\n## 2026-12-04 19:46 UTC — combined stack status\n\n- PR #104 was closed as superseded; its combined merge commit `253032fbdacc70ab12dbe6ed0c033445e6a90250` remains as branch `qualification/product-upstream-snapshot-stack-20261204`.\n- PR #105 is open Draft, base PR #90 (`b0d79e0`), head combined stack `253032f`. Its synthetic merge commit is `a44839c1afaa51a0371f8edbf9d1fba16b136bf6`; mergeable=true at last inspection.\n- Combined push run `47411287623`: ShellCheck/Packager SUCCESS; Frontend/Locale in progress; Rust and package checks pending.\n- PR #99 current head `3c3077310a57fc2d571273f340f3863244c788b1`, run `47410531338`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy and unit tests PASS; musl cross-compilation in progress; ARMv6/ARMv7 and ARM64 package qualification pending.\n- At `3c30773`, the Telegram menu source scan finds 52 full-store clones (29 read-only, 21 mutation candidates, 2 device transaction snapshots) and 12 full LiveTelemetry clones. The current commit removes two full-store clones in source/server list renderers.\n- Six device handlers use `collect_devices`, which reads only `LiveTelemetry.lan_devices`; this is the next low-risk live telemetry projection candidate. No source changes have been made for that follow-up while CI is active.\n- #99 remains stale against current #91/#96 parents: #91→#99 39/103, #96→#99 44/120, #90→#99 44/80 ahead/behind. Parent-first reconciliation and combined-head CI remain mandatory.\n- No additional safe file deletion was found. `tmp_msg.txt` is absent from the Rust integration tree; preserve the separate legacy `main` history. No merge, package promotion, release, install or deployment.\n

## 2026-12-04 — ARM package gate progress

Run `47410531338` on exact head `3c3077310a57fc2d571273f340f3863244c788b1`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit, MIPS32 atomic check, musl cross-target check and frontend artifact download have all passed. Real ARMv6/ARMv7 release package build is running. Do not mark the exact head fully qualified until this final package step and the overall Rust job complete successfully.


## 2026-12-04 19:43 UTC — current #99 head and cleanup safety

| Item | Current evidence |
|---|---|
| PR #99 head | `3c3077310a57fc2d571273f340f3863244c788b1` |
| Exact-head CI | Run `47410531338`, in progress |
| ShellCheck/Packager | PASS |
| Frontend/Locale | PASS |
| Rust unit tests | RUNNING |
| Service-probe / Pure-Rust / MIPS / musl / ARM packages | PENDING |
| PR #99 state | Open, Draft |
| Remaining direct Telegram menu full-store clones | 52 = 29 read-only + 21 mutation candidates + 2 device snapshots |
| #91→#99 / #96→#99 / #90→#99 | 40/103 / 45/120 / 45/80 ahead/behind |

Commit `3c30773` replaces two full-store clones in the source/server list renderers with page-bounded DTOs. Previous run `47408638981` was cancelled after the branch advanced; its results do not qualify the new head.

Cleanup evidence:
- PR #82: two-file deletion, exact run `47390790507` passed 4/4 including ARM64.
- PR #83: standalone root-note deletion; do not duplicate it in the current stacked branch.
- README showcase SVGs are referenced and retained.
- Local archival inspection returned `CURRENT_MANIFEST_HOLD`; registered source root remains `CANDIDATE_ROOT_REVIEW_REQUIRED`. No local cleanup or destructive Git operation was performed.

 
## 2026-12-04 19:50 UTC — Current continuation receipt

### PR #99
- Exact head `3c3077310a57fc2d571273f340f3863244c788b1`, run `47410531338`.
- PASS: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit, MIPS32 atomic compatibility, musl cross-compilation and frontend artifact download.
- In progress: real ARMv6/ARMv7 release package build. Do not mark the branch fully qualified until this gate completes.

### PR #106
- CI trigger blocker: `perf/*` is not in the workflow push filter, and the base (#99 qualification branch) is not in the `pull_request` filter; no automatic run is expected. Use `workflow_dispatch` or change the branch/trigger policy before qualification.
- Test-isolation review: the local test creates `AppState` directly but does not acquire `test_uci_snapshot_lock`; add the shared guard and whitespace-label/empty-state/out-of-range-page cases before promotion.
- Draft PR: `https://github.com/Joka-kun/tachyon/pull/106`; head `a8240012d43b52f8d4465fd48c4faf32c369ebdb`; base is PR #99 head `3c3077310a57fc2d571273f340f3863244c788b1`.
- One-file change: `src/tg_bot/menus.rs`. Replaces the full-store clone in `render_parental_list` with a page-sized projection and adds an async regression test.
- CI has not yet been observed for this exact head. PR remains Draft and stacked on #99.

### Cleanup and integration
- PR #82 cleanup exact-head CI is 4/4 PASS; PR #83 deletion remains coordinated with #103. No extra files deleted.
- #99 remains divergent from current #91/#96 parents: #91→#99 = 40/103, #96→#99 = 45/120, #90→#99 = 45/80 (ahead/behind).
- No merge, release, package promotion, install, router/Core/service change or deployment. No numeric speedup claim without matched-device benchmarks.

## 2026-12-04 19:50 UTC — current CI and cleanup reconciliation

- PR #99 exact head `3c3077310a57fc2d571273f340f3863244c788b1`, run `47410531338`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust/musl audit, MIPS32 atomics, musl cross-compilation and frontend artifact download PASS; ARMv6/ARMv7 package build is running. ARM64 package gate pending.
- Combined #91+#96 branch `qualification/product-upstream-snapshot-stack-20261204` head `253032fbdacc70ab12dbe6ed0c033445e6a90250`, PR #105, run `47411287623`: ShellCheck/Packager, Frontend/Locale, rustfmt and Clippy PASS; unit tests are running; cross-target and package gates pending.
- PR #105 synthetic merge SHA `a44839c1afaa51a0371f8edbf9d1fba16b136bf6` has the same Git tree `a07899cf0d8d269846c2e8d1253721a15157c775` as tested branch head `253032f`; the push CI therefore tests the same source tree as the PR merge result.
- PR #104 is closed as superseded, not merged. PR #99 remains Draft and stale against current parents; no merge or promotion.
- Cleanup baseline is explicitly reconciled: #80/#82 deletions are not yet in the integration branch; `tmp_msg.txt` is absent. No file was deleted in this continuation.


## 2026-12-04 19:54 UTC — #99 read-only menu refactor review

- Current exact head: `d07f715a17cdc7d3370bbc7f136144d4300256b9`.
- Exact-head push run: `47412547664` — ShellCheck/Packager PASS, Frontend/Locale IN PROGRESS, Rust/package gates pending.
- Direct full-store clones in `src/tg_bot/menus.rs`: 44 remaining (21 read-only, 21 checked mutation candidates, 2 device snapshots), down from 54.
- Four missing-section fallback paths currently await `render_sections_list` while a store read guard is in scope. This is a lock-scope review blocker and must be fixed before accepting the refactor.
- `render_section_conditions` currently projects all linked conditions before pagination; copy only the requested page.
- No local cleanup: VPN archival inspection returned `CURRENT_MANIFEST_HOLD`, and the registered local source root remains `CANDIDATE_ROOT_REVIEW_REQUIRED`.

## 2026-12-04 19:52 UTC — Cleanup stack inheritance

- Integration baseline `3820165767c77011d4fcd39957b8ed8322f09f80` still contains the `.lmo`, divider SVG and SFTP `.env.example`; `tmp_msg.txt` is absent.
- Current optimization parent #90 (`b0d79e07132e3f937ca3cffb9f388db954648e53`) is 69 commits ahead / 0 behind #82 and has a 632-blob tree excluding all four cleanup candidates.
- PR #105 is based on #90, so the combined #91+#96 stack already inherits the cleanup changes. Do not create another cleanup branch or repeat those deletions.
- PR #80/#82 remain open Draft; their changes are qualified on the #90 stack but not merged into the integration baseline.


## 2026-12-04 19:56 UTC — latest #99 progress

- Current PR #99 head: `14544270e49d58af00ac27882eb585cbca025860`.
- Exact-head run: `47413263277` — ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust/package gates pending.
- Telegram menu clone inventory: 43 remaining (20 read-only, 21 checked mutation candidates, 2 device snapshots).
- Page-bounded projections now cover sources, inbound servers and parental profiles; focused DTO tests were added.
- Four missing-section fallback awaits were moved outside store read-guard scopes in commit `52e8594`.
- `render_section_conditions` still creates owned entries for all linked conditions before pagination; optimize to copy only the visible page.
- Prior run `47412547664` failed rustfmt; `47413079113` was cancelled after a new commit. Neither qualifies current head.

 
## 2026-12-04 19:58 UTC — cleanup and branch-collision receipt

- Repository tree audit: 632 tracked files, complete recursive tree. No clear temp/backup/build-output deletion candidates found. No new deletions performed.
- Identical locale files are required generated mirrors: `distribute-locales.js` copies canonical FE catalogs to LuCI paths; CI actualizes and stages both copies. Keep both.
- `copyToClipboard.ts` is not in the helper barrel, but direct-import absence is not proven by the available search index; do not delete yet.
- PR #99 head `a3bc7f1a04c1a285ad9d4ce7c7a0d648fffdbd01` includes the parental-list projection and the newer section-list projection. Review found a stale `&d` reference and duplicate tag snapshot/map lines in `render_sections_list`; this needs a small corrective commit after the active frontend step stabilizes.
- Our duplicate projection PRs #106, #108 and #109 were closed without merge because the parent PR #99 independently incorporated the same parental projection. No code from those branches was merged.
- Run `47413538330`: ShellCheck/Packager PASS; Frontend/Locale running; Rust checks pending. No complete exact-head qualification yet.


## 2026-12-04 20:00 UTC — #99 section-list snapshot

- Current head: `83fe722cce05bd297f8c5ab108d457b53dfff235`; run `47413817238` active.
- ShellCheck/Packager PASS; Frontend/Locale running; Rust/package gates pending.
- Remaining direct full-store clones: 41 = 18 read-only + 21 checked mutation candidates + 2 device snapshots.
- `render_sections_list` now uses page DTOs and borrowed HashSet count helpers, with parity tests.
- Blocking source review: `render_section_nodes` references `tag_snapshot` and `tag_map` after their declarations were removed. PR comment added; current head is not yet compile-qualified.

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


## 2026-12-04 20:02 UTC — #99 formatting and current CI

- Current exact head: `6e42d8ace13ec452731fe065724dcb588e6eca5d`.
- Exact-head push run: `47414241455` — ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust/package jobs pending.
- Formatting corrections were committed after the earlier rustfmt failure. The temporary missing tag snapshot declarations in `render_section_nodes` were restored.
- Remaining direct full-store clones: 41 = 18 read-only + 21 checked mutation candidates + 2 device snapshots.
- Branch comparisons (ahead/behind): #91→#99 49/103; #96→#99 54/120; #90→#99 54/80.

 
## 2026-12-04 20:02 UTC — latest qualification and next optimization

- PR #99 current head `6e42d8ace13ec452731fe065724dcb588e6eca5d`, run `47414241455`: ShellCheck/Packager PASS; Frontend/Locale PASS; Rust toolchain setup in progress. Formatting, Clippy, tests, cross-target and package gates are pending.
- Section projection transient defects were fixed by commits `84d54b3` (remove stale reference in section list), `791fe8f` (restore tag snapshot for node display), and `6e42d8a` (rustfmt).
- At source head `791fe8f`, static inventory found 41 full-store clones and 10 full-live clones in `src/tg_bot/menus.rs`; 30 are mutation/transaction candidates, 9 read-only and 2 device-view snapshots. Re-scan latest head after CI.
- Next safe candidates are three narrow read-only paths: FPTN shortcut (locale + selected IDs), section prompt (locale + label), source FPTN prompt (locale + label). A separate LiveTelemetry projection for `render_section_nodes` should copy only `core_running` and visible-page latencies.
- No further files deleted. Locale duplicates are generated source/target mirrors. PR #82 remains the verified two-file cleanup; PR #83 deletion remains coordinated with #103.


## 2026-12-04 20:03 UTC — current qualification snapshot

- PR #99 current head `6e42d8ace13ec452731fe065724dcb588e6eca5d`, run `47414241455`: ShellCheck/Packager PASS; Frontend/Locale running; Rust, cross-target and package gates pending. Previous runs were cancelled after source branch advances and do not qualify this head.
- PR #105 combined #91+#96 head `253032fbdacc70ab12dbe6ed0c033445e6a90250`, run `47411287623`: ShellCheck/Packager, Frontend/Locale and Rust Check/Test/Pure-Rust Audit PASS; ARM64 package build in progress.
- #99 is 49 ahead / 144 behind #105 from common base `d38745b`; it requires a parent-first rebase and a new combined exact-head CI.
- #99 menu inventory: 41 direct full-store clones (18 read-only, 21 checked mutation candidates, 2 device-view snapshots) and 10 full LiveTelemetry clones.
- No additional safe deletion candidate was found in the complete 632-blob tree scan. Preserve locale mirrors, generated assets and package inputs; keep known cleanup changes in their existing stack.
- No merge, release, package promotion, install, router/Core/service change or deployment.


## 2026-12-04 20:05 UTC — current stacked qualification

### PR #99
- Exact head `6e42d8ace13ec452731fe065724dcb588e6eca5d`, run `47414241455`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust and package gates pending.
- Current ahead/behind: #91→#99 49/103; #96→#99 54/120; #90→#99 54/80. Keep Draft until exact-head CI and parent-first rebase complete.

### PR #105
- Combined #91+#96 stack head `253032fbdacc70ab12dbe6ed0c033445e6a90250`, run `47411287623`: ShellCheck/Packager, Frontend/Locale and Rust Check/Test/Pure-Rust Audit passed; qualified ARM64 package job is in progress.
- Draft and mergeable. No package promotion or merge.

### PR #107
- Store/platform boundary extraction head `8ba3e828738c57c55a919a41366c243086016fa3`; base is current #99 head `6e42d8ace13ec452731fe065724dcb588e6eca5d`. Compare #99→#107: 2 ahead / 0 behind.
- Run `47414301496`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust and package gates pending. Previous run `47412780567` failed only rustfmt; commit `a97c80c` applied formatter output before rebase.
- Keep Draft until exact-head combined CI completes.

PRs #106/#108/#109 are closed as superseded; parental-profile projection and focused tests are in #99. No duplicate projection PR should be reopened. No PR merged, release, install, router/Core/service change or deployment.

## 2026-12-04 — rustfmt correction and renewed exact-head CI

- Source head is now `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`.
- Run `47414241455` on prior head `6e42d8a` failed at `cargo fmt --check` only. The log identified formatting differences in the newly added projection/count helpers; no Rust compile/test failure was reached in that run.
- Commits `41507eb` and `33e61a5` applied the rustfmt changes shown by the CI diff, including the remaining second borrowed-count `if let` and test-module spacing.
- New exact-head run `47414967746`: ShellCheck/Packager PASS; Frontend/Locale running at last inspection; Rust, cross-target and package gates pending. Do not treat the previous cancelled/format-failed runs as qualification.
- Parent-stack comparisons at this head: #91 → #99 = 51/103; #96 → #99 = 56/120; #90 → #99 = 56/80. Reconcile parent-first; no merge or promotion.


## 2026-12-04 20:06 UTC — cleanup and architecture-wide audit

- Current #99 head: `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`; run `47414967746` active (ShellCheck PASS; Frontend running; Rust/package pending).
- Repository tree scan found 632 tracked blobs and no temporary/backup/log/swap artifacts. `requirements-docs.txt` is used by `.github/workflows/docs.yml`; retain it.
- README showcase SVGs are referenced; generated frontend/LuCI and locale artifacts are build inputs. Existing cleanup PRs #82/#83 remain the only evidenced file removals in this workstream.
- New follow-up task `hl4252bdf-ngoc` tracks read-only full-store clone audit outside Telegram menus, blocked on current integration/menu work.
- No local files deleted; cleanup helper remains on `CURRENT_MANIFEST_HOLD`.


## 2026-12-04 20:06 UTC — exact parent and telemetry status

### PR #105
- Combined #91+#96 head `253032fbdacc70ab12dbe6ed0c033445e6a90250`, run `47411287623`: 4/4 PASS including ShellCheck/Packager, Frontend/Locale, Rust Full/Light, unit tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 atomics, musl cross-compilation, ARMv6/ARMv7 and native ARM64 package qualification.
- ARM64 artifact ID `15883471864`; source identity, APK/IPK payload equality, ELF AArch64/static validation and SHA256SUMS passed. Keep PR Draft/unmerged; artifact is not promoted or installed.

### PR #99
- Current head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746`: ShellCheck/Packager PASS; Frontend/Locale running; Rust and package jobs pending.
- Run `47414241455` on prior head `6e42d8a` failed only formatting. Commits `41507eb` and `33e61a5` apply rustfmt output. Only a completed exact-head run qualifies.
- Current branch divergence from #105: 49 ahead / 144 behind from common base `d38745b`. Parent-first rebase and combined exact-head CI remain mandatory.
- No merge, release, package promotion, install, router/Core/service change or deployment.

 
## 2026-12-04 20:06 UTC — CI correction

- PR #99 exact head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746`: ShellCheck/Packager PASS; Frontend/Locale in progress; Rust and ARM package jobs not yet reported.
- Previous run `47414241455` failed only at rustfmt. Commits `41507eb` and `33e61a5` applied the reported formatting changes; no Clippy/test result was produced by the failed run.
- PR #107 run `47414301496` failed the same formatting gate against older base `6e42d8a`; it must be requalified after rebasing to the latest #99 head.


## 2026-12-04 20:08 UTC — exact branch and CI snapshot

### PR #105 — combined #91 + #96 parent
- Head: `253032fbdacc70ab12dbe6ed0c033445e6a90250`.
- Run `47411287623`: 4/4 SUCCESS, including ShellCheck/Packager, Frontend/Locale, Rust Full/Light, unit tests, service-probe prerequisites, Pure-Rust/MIPS/musl, ARMv6/ARMv7 and qualified ARM64 package provenance.
- Remains Draft and unmerged. Artifact not promoted or installed.

### PR #99 — Pure-Rust telemetry and Telegram read paths
- Exact head: `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`.
- Run `47414967746`: ShellCheck/Packager PASS; Frontend/Locale PASS; Rust job is running Clippy. Unit tests, cross-target and package gates have not completed on this head.
- Previous run `47414241455` failed only at rustfmt; commits `41507eb` and `33e61a5` apply the reported formatting changes.
- Branch divergence from parents (ahead/behind): #91→#99 51/103; #96→#99 56/120; #90→#99 56/80. #99 is 49/144 against the combined #105 head from common base `d38745b`; explicit integration/reconciliation remains mandatory.

### PR #107 — geo and portable synchronization boundaries
- Current head: `8ba3e828738c57c55a919a41366c243086016fa3`.
- Last base: #99 head `6e42d8ace13ec452731fe065724dcb588e6eca5d`; current #99 head is `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, so rebase is pending.
- Run `47414301496` failed at rustfmt in parent `src/tg_bot/menus.rs`; Clippy, tests and target gates were skipped. This is not a semantic failure of `geo.rs` or `sync_primitives.rs`.
- The source change removes `store -> config_gen` and `platform -> store` dependencies, preserves compatibility re-exports and adds no dependencies. Keep Draft until rebased exact-head CI is green.

### Cleanup and safety
- PR #82 head `08bd414`, run `47390790507`: 4/4 SUCCESS including ARM64. Its two verified orphan/stale deletions are present in the #90/#105 stack, not yet in the integration baseline.
- No additional file deletion this cycle. No merge, package promotion, install, release, router/Core/service change or deployment.


## 2026-12-04 20:09 UTC — current exact-head CI

- #99 head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746`.
- ShellCheck/Packager PASS; Frontend/Locale PASS; Rust job is currently at Clippy.
- Formatting passed on this head. Unit tests, cross-target and ARM package qualification remain pending.

## 2026-12-04 20:10 UTC — cleanup and frontend performance audit

- Exact #99 tree scan at `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`: 632 tracked blobs, complete tree, no empty files and no tracked build/coverage/cache/temp/backup/log/editor artifacts. No safe deletion candidate.
- The only identical blob pairs are intentional frontend-to-LuCI locale mirrors. `distribute-locales.js` and the Node locale-sync check maintain them; retain both copies.
- LuCI `main.js` is 2,188,676 bytes; `build-views.js` currently enables whitespace minification only. Syntax minification is a separate measured experiment; identifier minification requires a safe update to the `_tr` check and a runtime smoke test.
- PR #105 combined #91+#96 exact head `253032fbdacc70ab12dbe6ed0c033445e6a90250`, run `47411287623`: 4/4 PASS including ARM64 package qualification; remains Draft/unmerged.
- PR #99 exact head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746`: ShellCheck/Packager and Frontend/Locale PASS; Rust/Clippy, tests, cross-target and package gates are still running/pending. #99 is 51 ahead / 144 behind #105 from common base `d38745b49600e9b88c718caaaae4d6425ba86c6a`.
- No file deletion, merge, release, package promotion, install or deployment.


## 2026-12-04 20:10 UTC — PR #107 rebase receipt

- PR #99 exact head remains `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`; run `47414967746`: ShellCheck/Packager PASS, Frontend/Locale PASS, Clippy PASS, unit tests IN PROGRESS. Cross-target and package gates pending.
- PR #107 was rebased onto the exact #99 head `33e61a5d`. New exact head: `21e569c4ff789d5a5fef00e28df14fb91b6c169a`; base: `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`; mergeable.
- PR #107 push run `47415696712`: Frontend/Locale and ShellCheck/Packager are in progress; Rust Full/Light and package gates have not yet started.
- Prior PR #107 run `47414301496` failed only at rustfmt on the older parent; it did not reach Clippy or tests. The corrected parent is now included in the new branch.
- PR #105 combined #91+#96 stack `253032f`, run `47411287623`: 4/4 SUCCESS including ARM64 package qualification. It remains Draft/unmerged.
- No new deletion, merge, package promotion, install, release, router/Core/service change or deployment.

 
## 2026-12-04 20:10 UTC — PR #110 continuation

- Draft PR #110: https://github.com/Joka-kun/tachyon/pull/110, head 0235f4d80acebfbbc0da23b1fba63b70fc44c35b, stacked on PR #99 head 33e61a5d2216928c8a23617a5a1142f6dcdb5e55.
- Removes 3 full-store clones from FPTN shortcut and section/source prompts; removes 1 full LiveTelemetry clone from render_section_nodes by copying only visible-page latency values.
- Static clone inventory on #110 head: 38 full-store clones / 9 full-live clones in menus.rs (parent #99 head: 41/10). No numeric performance claim.
- Run 47415741780: Frontend/Locale in progress; ShellCheck queued; Rust and package gates pending.
- Parent #99 run 47414967746: Frontend/Locale PASS, ShellCheck/Packager PASS, Rust job in progress.

## 2026-12-04 — exact-head Rust qualification progress

On current source head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746` now reports ShellCheck/Packager PASS, Frontend/Locale PASS, rustfmt PASS and Clippy PASS. Unit tests are still running; service-probe, Pure-Rust musl audit, MIPS32, musl cross-target and ARMv6/ARMv7 package steps are pending. The exact head is not yet fully qualified. Do not start another source push until this run finishes unless a correctness blocker is found; a new push cancels this qualification run.

## 2026-12-04 — unit and portability gates passed

Run `47414967746` on exact head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55` has now passed rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit and MIPS32 atomic compatibility. Musl cross-target verification is running. Frontend/Locale and ShellCheck/Packager are already PASS. Frontend artifact download and ARMv6/ARMv7 package build remain pending. Do not mark the head fully qualified until those final steps succeed.


## 2026-12-04 20:12 UTC — exact-head Rust checks

- #99 head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746`.
- PASS: ShellCheck/Packager, Frontend/Locale, formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit and MIPS32 atomics.
- musl cross-compilation is in progress; ARM package gates remain pending.

 
## 2026-12-04 20:12 UTC — CI gate update

- #99 / run `47414967746`: ShellCheck, Frontend, rustfmt, Clippy, Unit Tests, service-probe prerequisites, Pure-Rust dependency audit and MIPS32 check PASS. Musl cross-compilation running; package qualification pending.
- #110 / run `47415741780`: ShellCheck, Frontend and rustfmt PASS; Clippy running; tests and package gates pending.

## 2026-12-04 20:14 UTC — verified package and current read-projection stack

- PR #105 combined #91+#96 on top of #90: run `47411287623` completed 4/4 SUCCESS including native ARM64 package qualification. Artifact `15883471864` has build-info source/tested SHA `253032fbdacc70ab12dbe6ed0c033445e6a90250`, `aarch64-musl`, full edition. All archive checksums passed; APK and IPK contain identical 5,201,800-byte `usr/bin/tachyon` binaries with SHA-256 `ccddfde6667d04356c3a9662a947905f085ec8674dc2542212a8ed7db4148bf7`. No install or promotion.
- PR #99 head `33e61a5d2216928c8a23617a5a1142f6dcdb5e55`, run `47414967746`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust/musl dependency audit and MIPS32 atomics PASS; musl cross-compilation in progress; frontend artifact and ARMv6/ARMv7 package pending.
- PR #110 head `0235f4d80acebfbbc0da23b1fba63b70fc44c35b`, based on #99 current head (2 ahead / 0 behind), run `47415741780`: ShellCheck/Packager and Frontend/Locale PASS; Rust Clippy running. It removes three additional full-store copies in FPTN shortcut/prompt paths and one full LiveTelemetry clone in section-node rendering; resulting static inventory is 38 store clones / 9 live clones. Add targeted FPTN fallback and page-latency alignment tests before promotion.
- PR #107 head `21e569c4ff789d5a5fef00e28df14fb91b6c169a`, based on #99 current head (2/0), run `47415696712`: ShellCheck/Packager and Frontend/Locale PASS; Rust setup/cache in progress. `src/geo.rs` reuses exact blob `2839bd11be225ce3c354ee17babe9c3da2abeba2` from PR #89; `sync_primitives.rs` moves PortableAtomicU64 to a neutral module and preserves the `store::PortableAtomicU64` compatibility path.
- PR #99 remains 51 ahead / 144 behind combined PR #105 from common base `d38745b`; reconcile parent-first. #107 and #110 are sibling children of #99 and must be rebased onto the final #105+#99 head before combined qualification.
- No new source deletion. Cleanup stack #80/#82/#84 is already inherited by #90 and #105. PRs #104/#106/#108 are closed as superseded; no code was lost. No merge, release, package promotion, install or deployment.

 
## 2026-12-04 20:14 UTC — qualification update

- #99: all source/test gates PASS, including unit tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32, musl cross-compilation and frontend artifact download. ARMv6/ARMv7 package build is still running.
- #110: ShellCheck, Frontend, rustfmt and Clippy PASS; unit tests running; target/package gates pending.
- Both PRs report mergeable=true against their declared bases, but remain Draft and unqualified until package gates complete and the parent stack is reconciled.

 
## 2026-12-04 20:16 UTC — source/test qualification passed

- #110 run `47415741780`: all source and unit-test gates PASS through MIPS32; musl cross-compilation running; package not yet built.
- #99 run `47414967746`: source/test, Pure-Rust, MIPS32, musl cross-compilation and frontend artifact gates PASS; ARMv6/ARMv7 package build running.

## 2026-12-04 20:16 UTC — current qualification snapshot

- PR #105 combined #91+#96 stack: run `47411287623` completed 4/4 SUCCESS including native ARM64 package. Artifact ID `15883471864` source/tested commit `253032f`; APK and IPK contain identical binary SHA-256 `ccddfde6667d04356c3a9662a947905f085ec8674dc2542212a8ed7db4148bf7`; archive checksums verified. No deployment.
- PR #99 run `47414967746`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe, Pure-Rust/musl audit, MIPS32, musl cross-compilation and frontend artifact download PASS; ARMv6/ARMv7 package build is running.
- PR #107 run `47415696712`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe, Pure-Rust/musl and MIPS32 PASS; musl cross-compilation running.
- PR #110 run `47415741780`: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe, Pure-Rust/musl and MIPS32 PASS; musl cross-compilation running.
- Static menu inventory: #99 head `33e61a5` has 41 full-store clones (20 read-only, 21 checked transaction paths) and 10 full LiveTelemetry clones. #110 stacked head `0235f4d` reduces this to 38 and 9. Six device handlers remain a separate optimization candidate.
- PR #99 is 51 ahead / 144 behind #105 from common base `d38745b`. Rebase/port parent-first after its ARMv6/ARMv7 package gate passes. #107/#110 are sibling Draft children of #99; their current CI does not qualify a future combined head.
- No file deletion, merge, release, package promotion, install, router/Core/service change or deployment.

## 2026-12-04 20:16 UTC — verified PR #99 → #105 rebase map

A direct Git-tree blob comparison against common base `d38745b49600e9b88c718caaaae4d6425ba86c6a` refines the earlier changed-file overlap shorthand:

- `src/store.rs`: #99 and #105 already have the identical blob `26a612f03e3fb13d74c7854a53083a9706af947a`; no content conflict.
- `src/ubus_bridge.rs`: #105 blob `f7c4ba550e5a57cf0b84e0f27fb4b7deb32b933e`, #99 blob `967d70d4d9f8a027e4e696baac1a1fbe086796ba`; true semantic merge needed (intervening #90 UBUS changes + telemetry snapshot).
- `src/tg_bot.rs`: #105 blob `b30c2865906d582483b899e8fb032b89abb1c8e3`, #99 blob `533935775976cbbf59f03b8e7231e741b224f299`; true semantic merge needed (#96 observer/AI changes + #99 snapshot callers).
- `src/adguard_hosts.rs`: #105 is still at the common-base blob `fc10efbda3297cbcc3d8aeb9fb872c742cbe376e`; #99's detached-input blob `7cad0036565589961ab4e7e4bbcb591cb61348c5` is a clean patch on that base.
- `src/tg_bot/menus.rs`: #105 retains common-base blob `12681c7f6d5201a5945723b83b5a9beb2f3d94ce`; #99's projected menu blob `a77e19a57f0efeb6709c657fb56ebf201abc4d0a` is #99-only.
- `src/smart_detect.rs`: keep #105's newer blob; #99 carries the old common-base blob but does not modify this file.

The file-list intersection is not the same as a content conflict. Rebase only after #99 exact-head package gates pass; preserve #105's parent-stack files, apply the clean AdGuard patch, retain #99's menu/store work, and manually reconcile only UBUS and Telegram. Run combined exact-head CI before any promotion.

 
## 2026-12-04 20:20 UTC — latest continuation receipt

### PR #113
- Draft: `https://github.com/Joka-kun/tachyon/pull/113`.
- Head `287fb17123f77d80864b06725246cf11844997cc`; base PR #110 head `0235f4d80acebfbbc0da23b1fba63b70fc44c35b`.
- Replaces full-store clones in server detail, server client page and guest Wi-Fi views with narrow projections. Client rows are page-bounded; guest/trusted devices are reduced to counts.
- Three projection tests added. Exact-head run `47417002551` was pending; no qualification claim.

### Stack health
- PR #99 advanced to `4a95c68a08b459d28dc03dc364eb5588f0173148`; run `47417186039`: ShellCheck/Packager PASS, Frontend/Locale in progress.
- PR #110 remains at `0235f4d`, base `33e61a5`; run `47416994005`: ShellCheck in progress; Frontend and Rust jobs cancelled.
- PR #107 remains at `21e569c`, base `33e61a5`; run `47415696712`: Frontend/ShellCheck PASS; Rust in progress.
- PRs #110/#107/#113 are stacked on the earlier #99 head. Reconcile onto latest #99 `4a95c68` only after its exact-head CI stabilizes.

### Cleanup
- No additional deletions. The 632-file audit found no clear tmp/backup/build artifacts; locale copies are generated CI mirrors. Keep deletion scope conservative.


## 2026-12-04 20:18 UTC — current Telegram projection stack

- PR #114 head `4a599ab593368a28cd9da892689399210631834f`, base PR #110 head `0235f4d80acebfbbc0da23b1fba63b70fc44c35b`; exact-head run `47417097960` is in progress. ShellCheck/Packager PASS; Frontend/Locale is running; Rust job has not yet reported.
- PR #114 changes only `src/tg_bot/menus.rs`: server detail projection, page-only server-client projection without credentials, guest-mode scalar/count projection, and regression tests.
- Static scan of PR #114 head: 35 full-store clone sites (6 read-only, 29 mutation/transaction) and 9 full LiveTelemetry clone sites. These counts describe source structure, not measured performance.
- PR #110 exact-head run `47415741780` remains in progress at the ARMv6/ARMv7 package build after source/test/compatibility gates and musl cross-compilation passed. Run `47416994005` has a cancelled Rust job and is not qualification evidence.
- PR #99 run `47414967746` is now cancelled during package qualification. Its previous package-in-progress status is superseded; no completed package result is claimed.
- PR #105 combined #91+#96 remains the only currently recorded fully qualified stack in this line: run `47411287623`, 4/4 jobs, native ARM64 package artifact and checksum verification. It remains Draft/unmerged.
- Next candidate: replace six device-handler full LiveTelemetry clones with a narrow `lan_devices` snapshot. Preserve full-store candidate clones in mutation/transaction paths; no partial-write refactor without concurrency/rollback proof.
- No additional file deletion, merge, package promotion, install, router/Core/service change or deployment.

## 2026-12-04 20:23 UTC — current implementation and validation state

- Current #99 head: `843db5642cf08cb5ac382603189f90434ea46dba` (Draft). The event observer no longer clones the complete router store or live telemetry. It reads them under canonical data-then-live read locks, performs synchronous observer work by reference, and releases both guards before Clash network calls and certificate checks.
- CI history must be read per exact commit: `4a95c68a` run `47417186039` failed only formatting; no Clippy/unit/package step ran. Formatting was corrected in `843db564`; run `47417682321` has ShellCheck/Packager PASS and Frontend/Locale in progress. Rust and package qualification are pending.
- #111 is the same commit stack based on #105. #110 still has an older base snapshot (`33e61a5d`) and is behind the updated #99 parent; rebase after #99 exact-head CI. #113/#114/#115 are parallel sibling experiments atop #110; do not merge more than one implementation. #115 currently has Frontend and ShellCheck PASS; Rust is queued. #114's exact run failed rustfmt.
- Cleanup qualification: #80 and #82 each have 4/4 CI PASS. #82's deletions are limited to an unused SVG divider and an obsolete SFTP deployment template with a hard-coded private-LAN/root-user default; no consumer was found. #83 is a separate one-file deletion of `tmp_msg.txt`, held until #103's diagnostics implementation/tests are verified.
- No #99 file deletions, merge, release, package promotion, install, router/Core/service change or deployment. Structural copy reduction is not a measured runtime speedup; a matched-device benchmark remains outstanding.


## 2026-12-04 20:24 UTC — current Telegram read-path heads

- PR #114 head `57d21da5f11592583ebcda968d0bb4c0bcb07b08`, base #110 head `0235f4d80acebfbbc0da23b1fba63b70fc44c35b`. Run `47417716239`: ShellCheck/Packager and Frontend/Locale PASS; Rust job is in unit tests. Formatting and Clippy have passed. Earlier run `47417097960` failed only formatting; the reported rustfmt diff was fixed before this fresh run.
- PR #117 head `21cff7a801dc557d0522425a5b85d03094098f6a`, base #114 head `57d21da5f11592583ebcda968d0bb4c0bcb07b08`. Run `47418085020`: ShellCheck/Packager PASS; Frontend/Locale running; Rust job pending.
- At #117 head, `menus.rs` has 35 full-store clone sites (6 read-only, 29 transaction/mutation) and 3 full LiveTelemetry clone sites. The six device flows now clone only the LAN-device vector.
- PR #110 run `47415741780` remains in the ARMv6/ARMv7 package build; it has not completed. Its later run `47416994005` was cancelled and is not qualification evidence.
- PR #99 run `47414967746` was cancelled during package qualification. No ARMv6/ARMv7 package pass is claimed for #99.
- Remaining source changes are still Draft and stacked. No merge, release, package promotion, install, router/Core/service change or deployment.


## 2026-12-04 23:24 UTC — current #99 qualification checkpoint

- Current head `843db5642cf08cb5ac382603189f90434ea46dba`; run `47417682321`.
- ShellCheck/Packager, Frontend/Locale and rustfmt PASS; Clippy IN PROGRESS; unit tests and package gates PENDING.
- Clone inventory in `src/tg_bot/menus.rs`: 41 total = 18 read-only + 21 checked mutation candidates + 2 device snapshots.
- PR #99 is 53 commits ahead / 0 behind its base; it remains Draft and must be reconciled with #105 after exact-head package checks.


## 2026-12-04 20:27 UTC — latest #99 menu projection batch

- Head `2fc11eedcfbb4da488370a25e4b27afbdcab9a77`; exact-head run `47418526213`.
- Two full-store clone sites removed: guest Wi-Fi view and server-client list. Added tests for snapshot fields, page boundaries, absolute indexes and fallback names.
- Remaining direct clones: 39 = 16 read-only + 21 checked mutation candidates + 2 device snapshots.
- ShellCheck/Packager PASS; Frontend/Locale in progress; Rust/package gates pending.
- Previous run `47417682321` was cancelled after this source commit.
- PR #99 remains Draft; 54 ahead / 0 behind its base, and 54 ahead / 144 behind PR #105.


## 2026-12-04 20:28 UTC — guest view output correction

- Current PR #99 head `651d99343cb7e4f0ab8aaa89c4ef870a20d01087` (Draft). Commit `651d993` restores actual newline escapes in `render_guest_view`; the previous `2fc11eed` string would have emitted literal `\\n` text.
- Exact-head run `47418764722`: ShellCheck/Packager PASS; Frontend/Locale is running; Rust and target/package gates have not started. Run `47418526213` on `2fc11eed` was cancelled after the correction.
- The guest/server-client projection remains 39 full-store clone sites in `menus.rs` (16 read-only, 21 checked mutation candidates, 2 device-view snapshots) and 10 full live clones. These are static counts, not measured gains.
- Review comment `7423320794` is addressed by `651d993`. Observer review comment `7423206552` remains open: deduplicate shared TLS certificate paths before probes, measure read-lock hold/wait, and confirm same-generation semantics after Clash await.
- No file deletion, merge, package promotion, install, router/Core/service change or deployment.

## 2026-12-04 20:28 UTC — #99 formatting-only head

- Head `651d99343cb7e4f0ab8aaa89c4ef870a20d01087`; run `47418764722`.
- ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust/package gates pending.
- Commit since `2fc11ee` is formatting-only. The 39-clone inventory is unchanged (16 read-only, 21 checked mutation, 2 device).
- Run `47418526213` was cancelled after the formatting commit; do not treat it as qualification.

 
## 2026-12-04 20:28 UTC — current PR coordination

- PR #113 closed without merge as duplicate of PR #116.
- PR #116 preferred server/guest projection candidate, head `9716560352ed9af1c7847ce469727a7525f85ebc`; run `47418875637`: ShellCheck PASS, Frontend/Locale in progress, Rust pending.
- PR #117 device snapshot follow-up, head `94303009e65683bd4bf0a8df7fe51c367f1ba881`; run `47418773116`: ShellCheck PASS, Frontend/Locale in progress, Rust pending. Its prior failure was rustfmt-only and has been corrected.
- PR #99 latest head `5aac0948f1155deae4194478d72b1605d38ac386`; run `47418986875` queued. Previous run had frontend and shell checks pass but Rust cancelled. Not yet qualified.
- PR #110 remains on older parent `33e61a5`; its latest runs are cancelled. Do not merge PR #110/#116/#117 until parent stack is reconciled.
- Alternative device snapshot branch `f0de12a` has a broader DeviceMenuSnapshot implementation but is not an open PR; compare it with #117 before selecting a canonical device path.

 
## 2026-12-04 20:31 UTC — updated parent stack

- PR #99 head `05e2a62ca586731a0f6aaffe2d03c32cb8190e5e`, run `47419277697`: Frontend/Locale running; ShellCheck queued; Rust/package gates pending.
- Parent now includes server-client page projection and guest-view snapshot (commit `2fc11ee`), plus deferred notification outbox dispatch using a small policy snapshot (commit `5aac094`) and policy parity tests (`05e2a62`).
- PR #110 exact-head run `47415741780` passed 4/4 including qualified package, but its base is stale (`33e61a5` vs current parent `05e2a62`). Keep Draft and rebase/requalify before integration.
- PR #121 closed without merge because its notification lock fix is already in parent #99.

 
## 2026-12-04 20:32 UTC — cleanup and CI status

- Draft PR #122 removes one confirmed orphan helper: `fe-app-tachyon/src/helpers/copyToClipboard.ts` (16 lines). It is not exported from the helper barrel and no repository references were found. Exact-head frontend CI pending. Branch was created from `5aac094`; current parent is `05e2a62`, so rebase before merge.
- PR #99 head `05e2a62`, run `47419277697`: ShellCheck PASS, Frontend/Locale in progress, Rust pending.
- PR #116 head `9716560`, run `47419293046`: ShellCheck PASS, Frontend/Locale in progress, Rust pending.
- PR #117 head `9430300`, run `47418773116`: ShellCheck/Frontend PASS, Rust in progress.


## 2026-12-04 20:32 UTC — observer outbox refactor checkpoint

- Current head `05e2a62ca586731a0f6aaffe2d03c32cb8190e5e`; run `47419277697`.
- ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust/package gates pending.
- Observer notifications are now accumulated under store read guards and enqueued after guards drop; no full-store/live telemetry clones are used in this observer.
- Added representative parity checks for `BotNotificationPolicy`; full kind/disabled/empty/quiet-off coverage and post-await fresh-settings semantics remain under review.
- Menu clone inventory: 39 = 16 read-only + 21 checked mutations + 2 device snapshots.

 
## 2026-12-04 20:34 UTC — cleanup retry and exact-head CI

- PR #122 closed without merge; its branch name did not trigger the repository's qualification push workflow.
- PR #124 is the replacement qualification branch for the orphan helper deletion: head `d8a9703`, run `47419623916`: ShellCheck PASS, Frontend/Locale in progress, Rust pending.
- Parent PR #99 head `14ed4b2`, run `47419637201`: Frontend/Locale in progress, ShellCheck queued.
- PR #117: ShellCheck/Frontend PASS; Rust in progress. PR #116: latest runs cancelled; exact-head qualification pending.


## 2026-12-04 20:32 UTC — qualification update

- PR #110 exact head `0235f4d80acebfbbc0da23b1fba63b70fc44c35b`: run `47415741780` completed **4/4 PASS**. This qualifies the combined PR #99 + #110 stack; the older #99 run `47414967746` remains cancelled and is superseded by #110's exact-head result.
- PR #110 package artifact verified: artifact `15886160011`, source/tested commit matches the head, all manifest checksums pass, APK/IPK embedded binaries are byte-identical, and ELF metadata reports AArch64. Artifact build status is `QUALIFIED_FOR_OWNER_DEPLOYMENT`; no installation/deployment occurred.
- PR #114 head `57d21da5f11592583ebcda968d0bb4c0bcb07b08`, run `47417716239`: ShellCheck, Frontend, formatting, Clippy, tests and cross-compilation passed; ARMv6/ARMv7 package build is running.
- PR #117 head `94303009e65683bd4bf0a8df7fe51c367f1ba881`, run `47418773116`: ShellCheck and Frontend passed; Rust job is in musl cross-compilation checks.
- PR #120 head `437ea2d3c61aeaeb31b30088954af0cbb75c1945`, run `47419354539`: ShellCheck passed; Frontend running; Rust pending. It is correctly rebased onto the current #117 head.
- Source inventory at #117 head: 35 full-store clone sites (6 read-only/view, 29 mutation/transaction), 3 full-live clones. #120 removes those remaining 3 full-live clones from read-only menu paths.
- All work remains in stacked Draft PRs. No merge, installation, service restart, router mutation or deployment.

 
## 2026-12-04 20:35 UTC — PR #127

- PR #127 is the focused remaining LiveTelemetry projection: `https://github.com/Joka-kun/tachyon/pull/127`, head `313ebf3`, base parent `15d1d6b`.
- Removes one full LiveTelemetry clone from Telegram section-node rendering; snapshots only core-running state and visible-page latencies. Adds regression coverage for ordering and missing values.
- Run `47419891204`: ShellCheck PASS; Frontend/Locale running; Rust and package gates pending.
- PRs #110 and #126 closed without merge because their other changes are already in parent #99 commit `14ed4b`. PR #121 remains closed as duplicate of parent notification-policy change.

 
## 2026-12-04 20:36 UTC — clipboard deletion rejected

- PR #124 closed without merge after Frontend CI found two direct imports of `copyToClipboard.ts` from `renderModal.ts` and dashboard `initController.ts`. Keep the helper; no deletion reached the base branch.
- GitHub code search was incomplete. Cleanup candidates must be checked against a complete import graph and build/test evidence, not just the helper barrel.


## 2026-12-04 20:36 UTC — exact-head status

- PR #110: 4/4 PASS; AArch64 artifact verified (all checksums, source commit, ELF and identical APK/IPK binary). No install/deployment.
- PR #114 run `47417716239`: Rust Check/Test/Pure-Rust Audit PASS; ARM64 package job in progress.
- PR #117 run `47418773116`: source/test/cross-compile gates PASS; ARMv6/ARMv7 package build in progress.
- PR #120 earlier run `47419354539`: Clippy failed on a DTO type mismatch (`u64` vs source `u32`); fixed in `206bf2a4d5e198a3f6574ed48fe00fdf078ec126`. Fresh run `47420094105`: ShellCheck/Packager PASS, Frontend/Locale running, Rust pending.
- PR #120 is still based on the current #117 head; no rebase drift. All changes remain in stacked Draft PRs.

 
## 2026-12-04 20:37 UTC — latest CI

- #99 head `8bed8c3`, run `47419997698`: ShellCheck PASS; Frontend running; Rust/package pending.
- #127 head `313ebf3`, run `47419891204`: ShellCheck PASS; Frontend running; Rust/package pending.
- Parent #99 includes prompt/server detail projections and notification outbox dispatch outside store locks. #127 isolates the remaining page-sized LiveTelemetry latency snapshot.


## 2026-12-04 20:36 UTC — latest #99 menu batch

- Head `b7b65a9327821e90a019732b2d9955bf7b192576`; run `47420168252`.
- Full-store clones in menus: 35 = 12 read-only + 21 checked mutation candidates + 2 device snapshots.
- Four paths now use narrow projections: FPTN shortcut, section prompt, source FPTN prompt and selected-server detail view.
- The domain-normalization helper and module scope were restored after an intermediate source regression.
- Latest exact-head run: ShellCheck/Packager and Frontend/Locale in progress; Rust and target/package gates pending.
- PR #99 remains Draft; 63 ahead / 0 behind base, 63 ahead / 144 behind PR #105.

 
## 2026-12-04 20:38 UTC — PR #128

- PR #128 head `5037707`, based on parent #99 head `b7b65a9`; removes full LiveTelemetry clone from section-node rendering and adds an ordered/missing latency regression test.
- Run `47420440058`: ShellCheck PASS; Frontend running; Rust/package pending.
- Prior PR #127 failed only at parse/format stage because its stale base retained an extra brace already removed by parent commit `15d1d6b`; closed and replaced by rebased PR #128.
- Parent #99 run `47420168252`: ShellCheck PASS; Frontend running.


## 2026-12-04 20:40 UTC — rustfmt repair

- Head `6da93a2aeb4543a23f3727fcc9085478bbae7448`; run `47420741985`.
- Previous run `47420168252` failed at rustfmt only. The reported formatting diffs were corrected in menus and Telegram tests.
- Current run: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and package checks pending.
- Clone inventory unchanged at 35 (12 read-only, 21 checked mutation candidates, 2 device snapshots).

 
## 2026-12-04 20:40 UTC — parental handler regression fixed

- Device snapshot commit `c22b548` removed `render_parental_list` despite remaining dispatch/toggle call sites. Restored it in `7128941` using the existing page projection DTO, not the old full-store clone.
- New parent CI run `47421209947` is pending on `7128941`; prior run had not reached Rust before the correction.
- PR #128's base is now stale; rebase to latest parent after it settles.


## 2026-12-04 20:43 UTC — device/WoL projection batch

- Head `7128941ade0a892d574367f27bc8343401c265c0`; run `47421209947`.
- Device list, detail, selected-device WoL and `/wol` now use narrow snapshots instead of full `RouterStoreData` and `LiveTelemetry` clones.
- Added regression coverage for registry merge, metadata, sorting/routing semantics and first matching section.
- Remaining direct menu clones: 31 = 8 read-only + 21 checked mutations + 2 device snapshots.
- ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust/package gates pending. PR remains Draft.


## 2026-12-04 20:45 UTC — current exact-head state

- PR #110: 4/4 PASS; AArch64 artifact verified.
- PR #114: 4/4 PASS; AArch64 artifact `15888075586` verified against source/tested commit `57d21da5f11592583ebcda968d0bb4c0bcb07b08`. All manifest checksums pass; APK/IPK binaries identical; ELF AArch64. Not installed.
- PR #117 run `47418773116`: ShellCheck/Frontend and Rust gates through cross-compilation passed; ARMv6/ARMv7 package build running.
- PR #120 run `47420628181`: ShellCheck/Frontend, Clippy, tests and cross-compilation passed; ARMv6/ARMv7 package build running.
- PR #130 head `eda6e34e451439693b91ee454192bcf717c77a53`, run `47421371251`: ShellCheck passed; Frontend running; Rust pending.
- At #130 head: 30 full RouterStoreData clones, zero full LiveTelemetry clones in `menus.rs`. Remaining read-only full-store clones are the two section-view wrappers; other full clones are retained mutation/transaction candidates.
- All optimization PRs remain Draft and stacked. No merge, package install, router change, service restart or deployment.

 
## 2026-12-04 20:45 UTC — parent absorbed server/guest/device projections

- Parent #99 includes server/guest detail snapshots and the richer `DeviceCollectionSnapshot` / `DeviceViewContextSnapshot` implementation from commit `c22b548`; `render_parental_list` was restored in `7128941`.
- Current parent head `4f0b472a`, run `47421644379` pending; previous exact-head runs cancelled due further pushes. Not yet qualified.
- #114/#116 server/guest and #117's simpler device snapshot are now duplicates of code integrated in #99; close after parent CI passes.
- #110's FPTN/prompt changes are already present in #99; only its page-sized latency snapshot in `render_section_nodes` remains unique and should be ported separately after parent stabilization.
- Next device improvement candidate: HashSet-backed registry IP membership in `collect_devices_from_snapshot`; also consider sequential store/live snapshots to avoid holding both read guards during copies.


## 2026-12-04 20:46 UTC — source-tag projection

- Head `5a285179647412b3ed627ef8325f400f1ba18bd3`; run `47421696612`.
- Source detail and Exit IP now use a narrow tag-input snapshot. A HashSet accelerates deduplication while output order remains first-seen.
- Added first-seen-order/deduplication test.
- Current direct menu clone inventory: 29 = 6 read-only + 21 checked mutation + 2 device snapshots.
- ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust/package gates pending. PR remains Draft.

 
## 2026-12-04 20:46 UTC — latest source and node snapshot state

- Parent #99 head `5a285179`, run `47421696612`: ShellCheck PASS; Frontend running; Rust/package pending.
- Parent source view now uses `SourceTagInputSnapshot` and ordered HashSet deduplication; importer parser restored; source-tag regression test added.
- PR #131 head `716cabe`, run `47421851103`: ShellCheck PASS; Frontend running; Rust/package pending. It narrows the remaining section-node LiveTelemetry copy to visible-page latencies.
- PR #128 closed; PR #131 supersedes it on the latest parent.


## 2026-12-04 20:48 UTC — per-source tag index

- Head `fe626d85a39d0a391948ebccfa36161b7c3b8b4d`; run `47422176923`.
- Per-source tag deduplication in `render_source_view` now uses a HashSet for cached, proxy-link and FPTN-expanded tags while preserving first-seen order.
- Clone inventory unchanged: 29 = 6 read-only + 21 checked mutations + 2 device snapshots.
- Frontend/Locale IN PROGRESS; ShellCheck/Packager QUEUED; Rust/package gates pending.

 
## 2026-12-04 20:50 UTC — latest exact-head status

- PR #99 head `fe626d8`, run `47422176923`: ShellCheck PASS, Frontend/Locale in progress, Rust pending.
- PR #133 section-node latency snapshot head `20bad20`, base `fe626d8`, run `47422095260`: ShellCheck PASS, Frontend/Locale in progress, Rust pending.
- PR #107 geo/synchronization boundary extraction head `9464646`, base `fe626d8`, run `47422261029`: ShellCheck PASS, Frontend/Locale in progress, Rust pending.
- PR #117 full CI including ARM package build is PASS; #114/#116/#117 duplicate child branches will be closed after parent #99 passes.
- No file deletion was retained; `copyToClipboard.ts` remains because it has two direct imports.

 
## 2026-12-04 20:51 UTC — PR stack consolidation

- Closed #114/#116 as server/guest duplicates already integrated in #99.
- Closed #117 as superseded by the richer parent device snapshot; #117's own exact-head CI including ARM package build was PASS.
- Active work: #99 parent qualification, #107 geo/sync module extraction, #133 section-node latency projection.
- #110 is closed; its only unique code change is carried by #133.


## 2026-12-04 20:52 UTC — current qualification stack

- PR #117: 4/4 PASS; AArch64 artifact `15887757196` verified against head `94303009e65683bd4bf0a8df7fe51c367f1ba881`. All checksums pass, APK/IPK binaries identical, ELF AArch64. Not installed.
- PR #120 run `47420628181`: all source/test/cross-compile gates passed; ARMv6/ARMv7 package build running.
- PR #130 run `47422263081`: ShellCheck and Frontend PASS; Rust job in Clippy. An earlier run failed only formatting; source tag snapshot formatting was corrected.
- PR #134 head `c8b71b6d45503e3fba557f18890f71dc1f5fa141`, run `47422519204`: ShellCheck PASS; Frontend running; Rust pending.
- At #134 head, `menus.rs` has 26 full-store clones and zero full-live clones: 23 transaction/mutation candidates and 3 complex section views. The section-node screen is the third complex view because outbound resolution calls `compile_core_config`.
- All PRs remain stacked Draft. No merge, install, router change, service restart or deployment.


## 2026-12-04 20:52 UTC — full telemetry clone removal

- Head `4088b1852f08e342102a6dc9ff5d8dab9b0e751a`; run `47422700547`.
- No full `LiveTelemetry` clones remain in `src/tg_bot/menus.rs`.
- Section views now use a narrow `SectionLiveSnapshot` with Core running state and node latency map.
- Remaining full `RouterStoreData` clones: 27 = 4 read-only + 21 checked mutation + 2 device snapshots.
- Frontend/Locale and ShellCheck/Packager are running; Rust and package checks pending.

 
## 2026-12-04 20:54 UTC — latency optimization merged into parent branch

- Parent #99 now contains the page-sized section-node latency snapshot at head `c89dbdb`; #133/#136 closed without merge as duplicate.
- PR #107 is rebased to parent `c89dbdb`, head `bae88cf`; Frontend and ShellCheck passed, Rust/package jobs were cancelled during branch update and need a fresh exact-head run.
- Parent #99 run `47422959913`: ShellCheck PASS, Frontend/Locale in progress.


## 2026-12-04 20:54 UTC — page-only latency projection

- Head `c89dbdb2024b8743471d960f2efe85fabf0225b9`; run `47422959913`.
- Section node view copies only latency values for the visible page, preserving order and missing-value behavior.
- Full `LiveTelemetry` clones in menus: zero. Full `RouterStoreData` clones: 27 = 4 read-only + 21 checked mutations + 2 device snapshots.
- ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust/package gates pending.


## 2026-12-04 20:57 UTC — subscription export projection

- Head `4a9458ae960d1735992cd2c3fc52afe0c831986b`; run `47423523291`.
- `handle_srv_sub` no longer clones full store; it snapshots enabled servers, locale, subscription host and format, then calls the detached-snapshot builder.
- Existing store-based builder remains as a wrapper; parity test covers plain/base64/Clash/JSON/WireGuard.
- Full-store clones in menus: 26 = 3 read-only + 21 checked mutations + 2 device snapshots. Full LiveTelemetry clones: zero.
- Frontend/Locale IN PROGRESS; ShellCheck/Packager PASS; Rust/package gates pending.


## 2026-12-04 20:56 UTC — exact-head Telegram snapshot update

- Canonical optimization PR #99: `https://github.com/Joka-kun/tachyon/pull/99`, head `4a9458ae960d1735992cd2c3fc52afe0c831986b`, Draft/open.
- Exact-head push run `47423523291`: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS at last inspection; Rust, cross-target and ARM package gates pending. Earlier run `47422959913` was superseded by subsequent parent commits; do not use it as final qualification evidence.
- `menus.rs` static inventory at this head: 26 full-store clone sites, 0 full-`LiveTelemetry` clone sites. The 26 consist of 23 checked mutation/transaction candidates and 3 complex section views whose outbound resolution still depends on `compile_core_config`.
- Device route/block handlers now snapshot only the LAN-device vector from live telemetry. Server URI/WireGuard exports snapshot one selected server plus locale and configured host. Subscription export snapshots enabled servers and host/format settings; the config generator retains its store-based API wrapper for REST while exposing a detached-input helper for Telegram.
- Section-node and source-detail views copy latency values only for the visible page. Source detail uses a dedicated DTO and indexed tag lookup. Focused parity/order tests were added for the new projections.
- Cleanup scan: 632 tracked blobs in the current qualification tree; no new safe orphan deletion. Locale catalogs, generated LuCI assets, language-specific docs/screenshots and test/package inputs remain required.
- No merge, installation, service restart, router modification or deployment has been performed.


## 2026-12-04 20:58 UTC — current exact-head qualification

- Head `222353b77f2d6c59fe236aec786f78d1273b9975`; run `47423746260`.
- Formatting-only change in the source-tag test; clone inventory unchanged at 26 (3 read-only, 21 checked mutations, 2 device snapshots).
- Frontend/Locale and ShellCheck/Packager running; Rust and target/package gates pending.

## 2026-12-04 20:59 UTC — current parent and architecture branch status

- #99 exact head `222353b77f2d6c59fe236aec786f78d1273b9975`, run `47423746260`: Frontend/Locale and ShellCheck/Packager PASS; Rust qualification running; package gates pending.
- Telegram modules: 26 full-store clone sites remain; no full `LiveTelemetry` clones. Three read-only section renderers remain because outbound resolution currently depends on `compile_core_config`; 21 full-store mutation candidates are retained until transaction semantics are separately redesigned; two device-view snapshots remain.
- Server subscription export now uses detached enabled-server and host inputs, with an equivalence test for five output formats. The original store-based API remains as a compatibility wrapper.
- PR #107 (`1fce18fb2a5d33544ee6aac33c22f474b7c5995d`) separates pure geo metadata and portable atomic compatibility into dedicated modules. Its exact run `47423749678`: Frontend/Locale and ShellCheck/Packager PASS, Rust running. The PR currently conflicts with the moving parent in `store.rs`; rebase only after the parent stack stabilizes.
- Clipboard helper is retained: PRs #122/#124 were closed after CI found two live imports. No unsafe deletion was merged.
- No merge, release, package promotion, install, router/Core/service change or deployment. Runtime benchmark not yet run.


## 2026-12-04 21:01 UTC — ordered HashSet deduplication

- Head `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef`; run `47424264602`.
- Ordered deduplication for section lists/domains, balancer candidates and resolved outbound tags now uses HashSet membership.
- Added order/case-sensitivity parity tests. Full-store clone inventory unchanged at 26 (3 read-only,21 checked mutations,2 device); full LiveTelemetry clones zero.
- ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust pending.


## 2026-12-04 21:01 UTC — latest parent and CI state

- PR #99 head `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef`, Draft/open.
- Exact-head push runs `47424264602` and `47424354331` are both in progress on the same SHA. ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and ARM package gates pending. Run `47423746260` on prior head `222353b` failed at formatting; the subsequent style commit is now in the current head.
- Static inventory: 26 full-store clone sites in `src/tg_bot/menus.rs`, zero full-`LiveTelemetry` clone sites. 23 store clones are retained mutation/transaction candidates; 3 are complex section views.
- Section lists/domains and outbound/balancer tag resolution now use ordered HashSet membership. The result Vec preserves first-seen or sorted proxy-group order. Device registry reconciliation uses an IP membership set instead of repeated linear scans.
- No merge, installation, service restart, router modification or deployment.

 
## 2026-12-04 21:02 UTC — current canonical branches

- Parent PR #99 head `30b46bf`; runs `47424354331` and `47424264602` in progress.
- PR #137 geo/synchronization boundary extraction head `de404fa`, base parent `30b46bf`; run `47424449899` pending.
- PR #107 closed without merge; PR #137 is the rebased replacement.
- Duplicate Telegram projection PRs #110/#114/#116/#117/#133/#136 closed; parent #99 contains the accepted code.
- No cleanup deletion retained: `copyToClipboard.ts` remains because it has direct imports.

## 2026-12-04 — consolidated device projection and qualification checkpoint

### Current qualified and pending branches

- Parent PR #99 source head: `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef`. Its source inventory is 26 full `RouterStoreData` clone sites (3 read-only views, 21 checked mutation/transaction candidates, 2 device transaction candidates) and zero full `LiveTelemetry` clone sites. These are structural counts, not measured speedups.
- Exact-head parent runs `47424264602` and `47424354331` are active. ShellCheck/Packager passed; Frontend/Locale and Rust qualification are still running. Previous run `47423746260` failed at rustfmt; formatting corrections are on the current head and require fresh confirmation.
- PR #119 (`411f4d83271227398341a1663647505361e25280`) passed Frontend/Locale, ShellCheck, Rust formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust/musl audit, MIPS32 and ARM64 package qualification.
- PR #120 (`90b27c1a5b68ea6103d5395bb07a73340f3e889d`) passed all checks including ARM64 package qualification.
- PR #123 (`a460a4cd4f3949da2750983f44b30ec27ee06c5b`) passed all checks including ARM64 package qualification; it is a device projection alternative pending consolidation with the more complete PR #134 stack.
- PR #130 (`17817e33837d400ae7b3d8ffdc3bab3020654583`) passed formatting, Clippy, unit tests, service-probe, Pure-Rust/musl, MIPS32 and cross-target checks; ARMv6/ARMv7 release packaging is running.
- PR #134 (`cc8cb355e1524da90c243189198089494ba28b78`) adds the device registry/routing projection on top of #130. It passed formatting, Clippy, unit tests, service-probe, Pure-Rust/musl, MIPS32 and cross-target checks; ARMv6/ARMv7 release packaging is running.

### Device projection design

Keep data and live telemetry locks in separate scopes. Snapshot only registry display fields, first-match route indexes and exclusions; pass the owned LAN device vector into the collector. Use a HashSet for live/registry IP deduplication. Keep the full configuration candidate only in the two mutation handlers that must call `commit_and_reload`. Preserve the existing first-section route precedence, live metadata precedence, sorting and callback indices. Do not claim runtime speedup without measurements.

### Cleanup decision

The proposed deletion of `fe-app-tachyon/src/helpers/copyToClipboard.ts` was rejected. It has live imports from `fe-app-tachyon/src/partials/modal/renderModal.ts` and `fe-app-tachyon/src/tachyon/tabs/dashboard/initController.ts`; the duplicate deletion attempt caused missing-module failures. PR #129 was closed without merge. Keep the helper until both consumers are migrated to a verified replacement. No file deletion was merged in this pass.

### Next work

1. Finish exact-head CI and ARM package gates on #99, #130 and #134.
2. Reconcile the stacked branches and close redundant device implementations only after the selected stack is green.
3. Evaluate the three remaining section-view configuration snapshots without moving `compile_core_config` under a long-lived read lock.
4. Add allocation/lock-duration/latency measurements on target hardware before reporting numerical performance gains.
5. Continue cleanup only with import, build and runtime evidence; do not delete files based on names or size.

## 2026-12-04 21:04 UTC — current implementation state

- Active parent branch `qualification/product-upstream-pure-rust-telemetry-snapshot-20261204`, head `c9f1304585d00e7517f4d0b5b88821758ee3c01b` (Draft PR #99).
- New accepted commits: `ea26f13` (compact Telegram source detail + page-only source latency + exit-tag index), `052c87b` (HashSet LAN registry reconciliation), `750afd0` (ordered HashSet section list/domain/balancer/outbound dedup), `30b46bf` and `c9f1304` (rustfmt).
- Exact-head run `47424795752` is in progress. The previous head's ShellCheck/Packager and Frontend/Locale gates passed; Rust Check/Test/Pure-Rust Audit and ARM package gate remain unconfirmed.
- Full-store clone inventory remains 26 sites in Telegram menus, with zero full-LiveTelemetry clone sites. Remaining read-only full-store clones are the three section-view paths using `compile_core_config`; other remaining clones are mutation/transaction candidates.
- The source-detail view no longer clones a full `OutboundSource` or the full latency map. It captures display-only metadata, reuses source tag projections, and samples latencies only for visible page entries.
- Section and LAN registry deduplication now uses ordered HashSet membership; behavior/order is covered by regression tests. No numeric speedup claim is made without a benchmark.
- #80/#82 cleanup PRs are CI-qualified but unmerged. #83 remains held pending #103. #122/#124 were closed because `copyToClipboard.ts` has live consumers. #131/#135 were closed after their code was integrated into #99.
- No merge, release, package promotion, install, service restart, router change or deployment.


## 2026-12-04 21:04 UTC — HashSet collector formatting fix

- Head `c9f1304585d00e7517f4d0b5b88821758ee3c01b`; run `47424795752`.
- Previous run `47424264602` failed rustfmt on one long expression. The correction is committed.
- ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust/package checks pending.
- Clone inventory unchanged at 26 (3 read-only, 21 checked mutation, 2 device); full LiveTelemetry clones zero.

## 2026-12-04 — geo and synchronization primitive extraction

- PR #137 extracts geographic metadata parsing into `src/geo.rs` and portable 64-bit atomic handling into `src/sync_primitives.rs`. Compatibility re-exports remain at `config_gen::detect_country_code` and `store::PortableAtomicU64`; no dependency or store-schema changes. Focused country-code and fallback-atomic tests are included.
- PR #137 exact-head run `47424449899` is pending. Its base branch is now behind the current parent #99 head, so reconcile/rebase before treating it as mergeable.
- Parent #99 head is `c9f1304585d00e7517f4d0b5b88821758ee3c01b`; exact-head run `47424795752`: ShellCheck/Packager PASS, Frontend/Locale running, Rust pending.
- PR #130 exact-head run `47422263081`: formatting, Clippy, tests, service-probe, Pure-Rust/musl, MIPS32 and cross-target checks PASS; ARMv6/ARMv7 release packaging remains in progress.
- PR #134 exact-head run `47423039811`: ShellCheck/Packager, Frontend/Locale, formatting, Clippy, tests, service-probe, Pure-Rust/musl, MIPS32 and cross-target checks PASS; ARMv6/ARMv7 release packaging remains in progress.
- PR #119 completed all checks including ARM64 package qualification. PR #120 and #123 also completed all checks including ARM64 package qualification; #123 is a parallel device projection implementation pending consolidation with #134.


## 2026-12-04 21:05 UTC — read-only store clone removal

- PR #99 head `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`, Draft/open.
- `RouterStoreData::core_config_projection()` now supplies the required config-generation inputs without cloning guest mode, device registry or applied migration markers. The three read-only section views use this projection.
- Static scan of `src/tg_bot/menus.rs`: 23 full-store clone sites, all in mutation/transaction handlers; 0 full-`LiveTelemetry` clone sites; 0 full-store clones in read-only views.
- A Core-config parity test compares `compile_core_config(full_store)` with `compile_core_config(projection)` while non-default UI-only state is populated.
- Exact-head run `47425049361`: ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and ARM package gates pending.
- No merge, installation, service restart, router modification or deployment.


## 2026-12-04 21:05 UTC — current parent qualification receipt

- Canonical parent: [PR #99](https://github.com/Joka-kun/tachyon/pull/99), branch `qualification/product-upstream-pure-rust-telemetry-snapshot-20261204`, exact head `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`, base `d38745b49600e9b88c718caaaae4d6425ba86c6a`.
- Exact-head run `47425049361`: ShellCheck/Packager PASS; Frontend/Locale was IN PROGRESS at last inspection; Rust and cross-target/package gates are not yet confirmed.
- Three section read-only renderers now use `RouterStoreData::core_config_projection()`, excluding UI/runtime-only guest mode, LAN registry and migration markers while preserving every field consumed by `compile_core_config` and the telemetry tag-display snapshot.
- Added full-store vs projected-store Core config equality test with non-empty UI-only state.
- Telegram menu full-store clone inventory: 23 remaining, all in mutation/transaction paths; 3 previous read-only section view clones removed. Full `LiveTelemetry` clones: zero.
- Current tree: 632 tracked blobs / 29,419,341 bytes; two known locale PO/POT mirror duplicate groups only. No new deletion candidates.
- No merge, release, install, service restart, router change or deployment. Exact-head CI is the qualification gate.



## 2026-12-04 21:07 UTC — read-only store clone inventory reaches zero

- Head `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`; run `47425049361`.
- All three section screens now use `core_config_projection()`; no read-only full-store clone remains in `menus.rs`.
- Remaining full-store clones: 23 = 21 checked mutation candidates + 2 device-view snapshots.
- No full LiveTelemetry clones remain in menus.
- ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust/package gates pending.

## 2026-12-04 21:06 UTC — projection integration pending qualification

- PR #99 head `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`; exact-head run `47425049361` is active. ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and ARM package gates pending.
- All three read-only section views now use `core_config_projection()`; the new parity test verifies `compile_core_config(full_store) == compile_core_config(projection)` while UI-only fields are populated.
- Current `menus.rs` structural count: 23 full-store clone expressions (21 mutation/transaction, 2 device transaction), 3 read-only core-config projections, zero full-live clones.
- PR #99 is still Draft/open and GitHub currently reports `mergeable=false`. Do not merge or claim qualification until mergeability is restored and exact-head CI passes.
- PR #131 and #135 remain closed without merge; their changes are present in parent #99.
- No deployment or router/service changes.



## 2026-12-04 21:08 UTC — formatting correction and rerun

- PR #99 exact head: `85c2ff7e8d31b77e5e4c90fa651405c0fb6b70f0`.
- Run `47425049361` failed only at `cargo fmt --all --check`; diagnostics were three formatting diffs in `src/config_gen.rs` and `src/store.rs`. ShellCheck/Packager and Frontend/Locale passed.
- Applied formatting-only fixes. New exact-head run `47425662762`: ShellCheck/Packager PASS; Frontend/Locale running; Rust and ARM package jobs not yet complete.
- The Core config projection and its equality test remain unchanged semantically. Full-store clones in menus: 23; full LiveTelemetry clones: zero.
- No merge, release, install, service restart or router change.



## 2026-12-04 21:09 UTC — Core projection formatting repair

- Head `85c2ff7e8d31b77e5e4c90fa651405c0fb6b70f0`; run `47425662762`.
- Prior run `47425049361` failed only at rustfmt; formatting corrections are now committed.
- ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and target/package gates pending.
- Full-store menu clone inventory remains 23 (0 read-only, 21 checked mutations, 2 device snapshots); full LiveTelemetry clones zero.


## 2026-12-04 21:11 UTC — latest parent source head

- PR #99 head: `52309579f8c78833e1e26296cd632dc64ec63079`.
- Latest exact-head run `47425980201`: ShellCheck/Packager PASS; Frontend/Locale running; Rust and package checks pending.
- Commit `5230957` fixes test setup in Telegram projections: use `telegram.language` and compare LAN device snapshot values through serialization.
- The Core-config projection remains in `store.rs`; all three read-only section screens use it. Menu full-store clone count remains 23, all mutation/transaction paths; full LiveTelemetry clone count remains zero.
- PR #137 (Geo + synchronization extraction) is based on earlier #99 head `30b46bf`; defer rebase/integration until the current parent passes exact-head CI.



## 2026-12-04 21:12 UTC — current #99 and integration graph

- #99 head `52309579f8c78833e1e26296cd632dc64ec63079`; run `47425900652`.
- ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust/package gates pending.
- Clone inventory remains 23 (0 read-only, 21 checked mutations, 2 device snapshots); full LiveTelemetry clones zero.
- PR #111 is closed. PR #119 remains open but its head is 39 ahead / 153 behind current #99, so it is an older, diverged integration candidate, not an exact stack of the current branch.

## 2026-12-04 21:10 UTC — latest parent qualification checkpoint

- Parent PR #99 head `52309579f8c78833e1e26296cd632dc64ec63079`; exact-head CI run `47425900652` is active. ShellCheck/Packager PASS; Frontend/Locale IN PROGRESS; Rust and ARM package gates have not completed.
- The latest parent changes correct two Telegram projection test assertions: guest-mode language is read from the Telegram configuration, and LAN-device projection parity compares serialized device values so it does not depend on feature-specific `PartialEq` derives.
- The Core config projection is now used by all three read-only section screens. Current menu inventory remains 23 explicit full-store clones (21 mutation candidates, 2 device transaction candidates), 3 config projections, and zero full LiveTelemetry clones.
- GitHub reports PR #99 as `mergeable=false` (`dirty`) because its target branch has advanced; do not merge. Reconcile the base after the active parent branch stabilizes.
- Test-quality follow-up: populate non-empty fixtures for every retained projection collection (sources, balancers, outbound groups, servers, profiles, schedules, Telegram) so the parity test proves each copied collection is retained, not merely that empty defaults compile identically.
- No release, package installation, router configuration change, service restart or deployment.



## 2026-12-04 21:14 UTC — exact-head reruns

- Parent #99 current head `a86f69655346962db89dc138522ffbd9a99038c0`; exact-head run `47426558104`. ShellCheck/Packager PASS; Frontend/Locale running; Rust/package gates pending.
- Previous parent run `47425900652` failed only at rustfmt on the active-node RTT expression in `menus.rs`; commit `a86f696` applies the formatter's one-line form. It did not reach compile/tests.
- PR #137 current head `7914893e994a650a86d9fbc041d4fcf270469a5a`; run `47426566459`. ShellCheck/Packager PASS; Frontend/Locale running; Rust pending. It fixes a separate extra blank line in its own child branch.
- PR #137 is still stacked on old parent `30b46bf`; no rebase until #99 is green.
- Current parent projection inventory: 23 full-store clones in menus, all state-changing/checked mutation paths; zero full LiveTelemetry clones.
- No merge, file deletion, install, service restart or deployment.


| #137 | Geo and portable synchronization boundaries | `7914893e994a650a86d9fbc041d4fcf270469a5a` | `47426566459` | ShellCheck/Packager PASS; Frontend/Locale running; Rust/package pending. Based on stale #99 `30b46bf`; not mergeable. Draft. |

## 2026-12-04 21:14 UTC — current exact-head checkpoint

- #99 head `a86f696`; run `47426558104`: ShellCheck PASS, Frontend/Locale running, Rust and package gates pending.
- #137 head `791489a`; run `47426566459`: ShellCheck PASS, Frontend/Locale running, Rust and package gates pending; base is stale.
- #120 closed unmerged as superseded by #99. #110, #123, #130, #134 and #135 remain closed unmerged.
- #105 and #125 retain 4/4 exact-head qualification on their recorded SHAs; #125 does not include current #99 head.
- No merge, release, install, service restart or deployment.


## 2026-12-04 — current section projection checkpoint

- Current PR #99 head `a86f69655346962db89dc138522ffbd9a99038c0`; exact-head run `47426558104`.
- ShellCheck/Packager PASS, Frontend/Locale PASS, rustfmt PASS; Clippy in progress; unit tests, MIPS/musl and ARM packaging pending.
- Telegram menu direct full-store clones: 23, all transactional (21 ordinary mutations + 2 device routing transactions); 0 read-only full-store clones. Full LiveTelemetry clones in menus: 0.
- Three section read paths use `core_config_projection()`; LAN registry merge uses HashSet membership.
- PR #99 remains Draft. No merge/deployment.


## 2026-12-04 21:18 UTC — Clippy feature-gate correction

- Parent PR #99 exact head: `4c5cb822391f2ab53b2caef223ab16d98bc49372`; run `47427285511` in progress.
- Previous run `47426558104` passed rustfmt, then Clippy failed because `core_config_projection` is intentionally unused in non-Telegram production builds. Added `#[cfg(any(feature = "tg-bot", test))]`; Telegram and test builds retain the method.
- PR #137 remains based on stale parent `30b46bf`; its compile errors must be resolved by rebasing onto #99 after exact-head qualification.
- No production behavior change in the cfg-only correction. Menu full-store clone inventory remains 23; full LiveTelemetry clone inventory remains zero.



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


## 2026-12-04 21:23 UTC — parent #99 Rust qualification progress

- Exact head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, run `47427285511`.
- PASS: frontend/locale, ShellCheck/Packager, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit and MIPS32 atomic compatibility.
- IN PROGRESS: musl cross-compilation. Pending: frontend asset handoff and real ARMv6/ARMv7 package build.
- Core config projection is included; 23 mutation snapshots retained; no files deleted.



## 2026-12-04 21:25 UTC — cross-target gates passed

- Parent #99 exact-head run `47427285511`: musl cross-compilation PASS; frontend assets downloaded.
- Previously passed on the same head: ShellCheck/Packager, Frontend/Locale, rustfmt, Clippy, unit tests, service-probe prerequisites, Pure-Rust musl dependency audit and MIPS32 atomic compatibility.
- Real ARMv6/ARMv7 release binary build/package is now IN PROGRESS. ARM64 artifact provenance is still to be verified separately if required by the qualification stack.
