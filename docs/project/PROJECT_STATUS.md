# Tachyon Fork — project status

Last verified: 2026-12-04 17:40 UTC

## Repository baseline

- Fork: [Joka-kun/tachyon](https://github.com/Joka-kun/tachyon); upstream: [Dushnilin/tachyon](https://github.com/Dushnilin/tachyon).
- Upstream 2.0 mirror: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Integration base: `integration/product-upstream-20261204`, `3820165767c77011d4fcd39957b8ed8322f09f80`, 90 ahead / 0 behind upstream; 12 changed paths and no Rust source changes in the original fork delta.
- Current GitHub inventory: **54 open PRs / 155 branches**.
- Engineering documentation is maintained only in PR #42 branch `docs/project-source-of-truth-20261204`. This file and ROADMAP are the current summaries; ENGINEERING_NOTES is append-only history.
- `main` remains the historical ucode line; `product` is separately diverged. Do not use either as the Rust 2.0 integration base.

## Router snapshot — read-only, unchanged

- ARM64/aarch64; reported Tachyon `2.0.0-rc.5`; Core running.
- RAM: 494,912 KiB total / 254,528 KiB available.
- Core RSS: 38,043,648 bytes.
- Overlay: 84% used / 30,132 KiB available.
- Installed source commit/package hash is not matched to a repository artifact.
- Router audit remains `SERVICE_RUNNING_HOLD`; general health probe failed. No service stopped and no router files/configuration changed.

## Current PR / CI ledger

All code PRs remain unmerged and undeployed. A green run on an older head does not qualify a newer head.

| PR | Current HEAD | Branch comparison / current CI | Status |
|---|---|---|---|
| #80 | `0779925a6abcdf5900e64699ad1b2927b3097468` | Run `47375805717`: 4/4 SUCCESS including ARM64 | LMO cleanup; parent of #82 |
| #82 | `a9abe5e510200944340c00d003abc335465c8149` | 7 ahead / 0 behind #80; run `47388504695` in progress | Shared inert projection base plus verified cleanup; canonical snapshot foundation |
| #84 | `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80` | 7 ahead / 4 behind current #82; run `47380146614` passed 4/4 on this head | DNS self-test dedup; rebase required |
| #93 | `b9732b3fd8d0d67956bda3bf17da706144538fb9` | 30 ahead / 3 behind current #84; run `47388530340` in progress | Four CLI modules have explicit imports; rebase after #84 |
| #48 | `c0cdf9043e2e9a23fead40bf3171898608cdf684` | No exact-head workflow run observed | MASQUE parser parent; qualify before children |
| #87 | `78aad7cced35eed4a287b866cde4dc190d229ad4` | 32 ahead / 0 behind #48; no exact-head run observed | WDTT/CSQTT parser; re-run after rebase |
| #89 | `642e206b746e32834ab3239e346b2038c5b45d7a` | 17 ahead / 0 behind #48; no exact-head run observed | Country-detection allocation reduction |
| #92 | `27c67d53dfac9fe21003acc64e3298cebb12a1b9` | 10 ahead / 0 behind #48; no exact-head run observed | Incremental HTTP header scan |
| #95 | `4ced63b0b4260cf7ad05aad452e4a9076df88c9f` | 15 ahead / 4 behind current #87; no current-head run | URI dispatcher; rebase after #87 |
| #90 | `cd7a817a45c5f2cfa37863be69f195b7219b8474` | 42 ahead / 2 behind current #82; run `47388689280` in progress | JSON/MCP/route/CLI snapshots; previous head passed 4/4, current head not yet qualified |
| #91 | `bbea55e3c3f4e3c5cbe4a418c6ec4802352b3f3a` | 13 ahead / 1 behind current #82; run `47388685414` cancelled | AdGuard/Smart Detect snapshots; previous head `d38745b` passed 4/4, current head not qualified |
| #96 | `94ff86a29607841047f9e948baf2807e1c6857de` | 28 ahead / 6 behind current #82; run `47388640329` cancelled | Telegram/AI Doctor snapshots; generated credentials are cleared; rebase then remove redundant clears if safe |
| #97 | `9a009847cee28ca0df7964350963b47cfbacc28e` | 16 ahead / 18 behind current #90; run `47388393386` failed rustfmt | Doctor/Leak/FakeIP snapshots; rebase before further qualification |
| #98 | `a790daa3a7d937fdf0b9407293969824c28cbc8e` | 13 ahead / 17 behind current #90; run `47388491973` in progress | UBUS leak-check snapshot; borrowed first DNS address; review lock duration |
| #99 | `d5a5c22fbeb84a3b19411d25238dc311759a241f` | 9 ahead / 13 behind current #91; run `47388509144` cancelled | Pure-Rust telemetry snapshot; compact balancer counts and parity tests |
| #100 | `ed32099e94f5ccc510f579c9741e24cace7b95c4` | 2 ahead / 18 behind current #90; run `47387932191` in progress | API bootstrap snapshot; redaction coverage expanded; lock/consistency review required |
| #101 | `1b45a487602b1d4c4aed7a4039f886cc3220f7b8` | 4 ahead / 4 behind current #82; run `47388602358` cancelled | Superseded duplicate of #82 projection base; do not merge |

## Branch graph and integration rules

- Cleanup: #80 → #82 → #84 → #93. #82 is aligned on #80. #84 is 7/4 against current #82; #93 is 30/3 against current #84.
- Parser: #48 → #87 → #95, with #89 and #92 as siblings of #87. #87/#89/#92 are aligned on current #48 but have no exact-head CI; #95 is 15/4 against current #87.
- Performance: #90/#91/#96 are siblings based on old #82 and compare 42/2, 13/1 and 28/6 against current #82. #97/#98/#100 are stale children of #90 (16/18, 13/17, 2/18). #99 is a stale child of #91 (9/13).
- #101 duplicates #82's private `GlobalSettings::projection_base()`; it also adds a public constructor and has diverged 4/4. Do not merge it.
- Use actual branch-to-branch compare results; PR base SHA metadata and `mergeable` can lag behind branch refs.
- Freeze new branch creation. Rebase parent-first, then run exact-head CI on the combined head.

## Architecture facts and constraints

- One Rust control-plane daemon and a separate external Tachyon Core data-plane process.
- OpenWrt procd and Entware init/firmware hooks remain separate integrations.
- OpenWrt nftables and Entware iptables/ipset remain distinct adapters.
- Baseline Cargo.toml has 9 direct Rust dependencies; Cargo.lock has 56 packages; frontend package.json has no runtime dependencies.
- `RouterStoreData::default()` may import legacy files, seed defaults and run migrations. Snapshot projections must use the #82 inert `RouterStoreData::empty_base()` path.
- #82's private `GlobalSettings::projection_base()` avoids credential/token generation, platform-path lookup and LAN-interface probing; `base_with_settings()` avoids constructing and then replacing settings. Normal `Default` and `factory_defaults()` retain their full behavior.
- #96's explicit credential clearing is defensive on its current old base; after rebase onto #82, remove redundant field clears only after tests prove the inert base is sufficient.
- #100 builds a redacted JSON Value while holding the store read guard and samples live telemetry separately. This may trade clone cost for longer lock hold and non-atomic store/live sampling; verify API contract and benchmark.
- #99 still parses custom JSON into a Value, serializes a tag-only string and parses it again; measure before further optimization.
- No numeric performance claim without same-device, same-Core, same-config, same-workload benchmarks.
- No additional orphan-file deletion is justified beyond #80/#82. Preserve PO/POT mirrors, screenshots, Full/Light assets, tests, fixtures, Cargo.lock, manifests and package hooks.
- No new dependencies, daemons, databases, wholesale framework replacement or mass module rewrites without measured benefit and compatibility proof.

## Immediate next actions

1. Finish exact-head CI for #82. Treat its `projection_base()` as the sole common inert settings constructor.
2. Reconcile #84 onto #82; then reconcile #93 onto #84.
3. Qualify #48, then run exact-head CI for #87/#89/#92; reconcile #95 onto #87.
4. Reconcile #90/#91/#96 onto #82; do not use old-head green runs as current qualification.
5. Rebase #97/#98/#100 onto #90 and #99 onto #91. Review file overlap and run combined CI.
6. Keep #101 superseded; do not introduce a second empty-settings API.

## Safety boundary

No merge, release, install, production deployment, router configuration change, service interruption or Tachyon Core change without separate authorization. No file deletion without an exact reference audit.


## 2026-12-04 17:40 UTC — latest branch heads and CI

| PR | Latest head | Latest exact-head CI | Note |
|---|---|---|---|
| #90 | `9f30bdc4321d77e0999391e4aab5505c886ddaae` | `47389074838` active; ShellCheck PASS, Frontend running | Old #82 base; currently unmergeable. |
| #93 | `09a55145d4c21989adb1f25c6cf9d846611c3b06` | `47389188695` queued; ShellCheck PASS, Frontend installing | Feature-gated explicit imports; old #84 base. |
| #96 | `cf32847246af9cb07ed93a2b76d36d9164a14b33` | `47389105634` active; ShellCheck PASS, Frontend running | Formatting fix included; old #82 base; unmergeable. |
| #97 | `c3edc56f6c4c29c059aac21d584bb38028016621` | `47388997095` active; ShellCheck PASS, Frontend running | Three diagnostic snapshots use inert settings base. |
| #98 | `bf3b141ff5e61347b56f7d5ace64a26248e699cb` | `47389010190` active; ShellCheck PASS, Frontend running | Old #90 base; mergeable but stale. |
| #99 | `73d96ff4a8468b1a24e5aca93e270a2b4dfb5408` | No exact-head run observed; prior code-head run cancelled | Latest commit is formatting-only; current PR unmergeable. |
| #100 | `ed32099e94f5ccc510f579c9741e24cace7b95c4` | `47387932191` active at ARMv6/ARMv7 package build | Adds YACD/GitHub token redaction; old #90 base; mergeability stale. |

- #91 passed 4/4 on its exact head. #100's predecessor passed 4/4; current redaction-enhanced head still needs exact-head completion.
- No merges, package promotions, installs or router/service changes.