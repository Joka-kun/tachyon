# Tachyon Fork — project status

Last verified: 2026-12-04 17:41 UTC

## Repository baseline

- Fork: [Joka-kun/tachyon](https://github.com/Joka-kun/tachyon); upstream: [Dushnilin/tachyon](https://github.com/Dushnilin/tachyon).
- Clean upstream 2.0 mirror: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Integration base: `integration/product-upstream-20261204`, `3820165767c77011d4fcd39957b8ed8322f09f80`, 90 ahead / 0 behind upstream; 12 changed paths and no Rust source changes in the original fork delta.
- Current inventory: **54 open PRs / 155 branches**.
- PR #42 branch `docs/project-source-of-truth-20261204` is the only engineering-doc source of truth. ROADMAP is the current action list; ENGINEERING_NOTES is append-only history.
- `main` remains the historical ucode line; `product` is separately diverged. Neither is the Rust 2.0 integration base.

## Router snapshot — read-only, unchanged

- ARM64/aarch64; reported Tachyon `2.0.0-rc.5`; Core running.
- RAM: 494,912 KiB total / 254,528 KiB available.
- Core RSS: 38,043,648 bytes.
- Overlay: 84% used / 30,132 KiB available.
- Installed source commit/package hash is not matched to a repository artifact.
- Router audit remains `SERVICE_RUNNING_HOLD`; general health probe failed. No service stopped and no router files/configuration changed.

## Current PR / CI ledger

All code PRs remain unmerged and undeployed. A green run on an older head does not qualify a newer head. PR metadata and branch refs can lag; DAG counts below come from current branch-to-branch comparisons.

| PR | Current PR HEAD | DAG / latest known CI | Status |
|---|---|---|---|
| #80 | `0779925a6abcdf5900e64699ad1b2927b3097468` | Run `47375805717`: 4/4 SUCCESS including ARM64 | LMO cleanup; parent of #82 |
| #82 | PR metadata `06bcead0309cff5605cad537a040b2afa46423f8`; branch compare sees newer ref `11d53638ee9bb85cf8369fcb3d617b81768d210f` | 10 ahead / 0 behind #80; run `47389569899` is on the metadata head, no run confirmed for newer branch ref | Shared inert projection base; current ref needs exact-head CI |
| #84 | `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80` | 7 ahead / 7 behind current #82; run `47380146614` passed 4/4 on this older head | DNS self-test dedup; rebase required |
| #93 | `a7a9b47b6de8a3b859ba83ed3f2f4c5dc83921e9` | 37 ahead / 3 behind current #84; run `47389296884` in progress | UBUS CLI extraction; all four modules use explicit imports; rebase required |
| #48 | `c0cdf9043e2e9a23fead40bf3171898608cdf684` | No exact-head workflow run observed | MASQUE parser parent; qualify before children |
| #87 | `78aad7cced35eed4a287b866cde4dc190d229ad4` | 32 ahead / 0 behind #48; no exact-head run | WDTT/CSQTT parser; re-run after rebase |
| #89 | `642e206b746e32834ab3239e346b2038c5b45d7a` | 17 ahead / 0 behind #48; no exact-head run | Country-detection allocation reduction |
| #92 | `27c67d53dfac9fe21003acc64e3298cebb12a1b9` | 10 ahead / 0 behind #48; no exact-head run | Incremental HTTP header scan |
| #95 | `4ced63b0b4260cf7ad05aad452e4a9076df88c9f` | 15 ahead / 4 behind current #87; no current-head run | URI dispatcher; rebase after #87 |
| #90 | `18653599366bac0e5fc6547d91d778f034158f8d` | 47 ahead / 5 behind current #82; run `47389313509` in progress | JSON/MCP/route/CLI snapshots; previous heads are not current qualification |
| #91 | `f472ecc85c74dfbb946b56d52eb2176fe5625a86` | 17 ahead / 4 behind current #82; run `47389328815` in progress | AdGuard/Smart Detect snapshots; previous head `d38745b` passed 4/4, current head not qualified |
| #96 | `c5d85c860e8dfc572ebbd1097f43bbe4619f6a74` | 32 ahead / 9 behind current #82; run `47389394877` in progress | Telegram/AI Doctor snapshots; generated credentials cleared; rebase required |
| #97 | `07b74ef513754ee4824a725fce030d920f60a825` | 19 ahead / 23 behind current #90; run `47389356236` in progress | Doctor/Leak/FakeIP snapshots; highly diverged child |
| #98 | `8a6f5d5a2adbd03213848248f37d89068a358bea` | 16 ahead / 22 behind current #90; run `47389369492` in progress | UBUS leak-check snapshot; recheck resolver lock duration |
| #99 | `7eabb0d1c4f6ca9a645872c25d1380ffa28a1cf2` | 13 ahead / 17 behind current #91; run `47389384756` in progress | Pure-Rust telemetry snapshot; compact balancer counts and parity tests |
| #100 | `ed32099e94f5ccc510f579c9741e24cace7b95c4` | 2 ahead / 23 behind current #90; run `47387932191` in progress | API bootstrap snapshot; lock/consistency review required |
| #101 | `d71a5275a5cc429fab60e9fbd324732a2df6abeb` | 6 ahead / 7 behind current #82; run `47389213420` in progress | Superseded duplicate of #82 projection base; do not merge |

## Architecture facts and constraints

- One Rust control-plane daemon and a separate external Tachyon Core data-plane process.
- OpenWrt procd and Entware init/firmware hooks remain separate integrations.
- OpenWrt nftables and Entware iptables/ipset remain distinct adapters.
- Baseline Cargo.toml has 9 direct Rust dependencies; Cargo.lock has 56 packages; frontend package.json has no runtime dependencies.
- `RouterStoreData::default()` may import legacy files, seed defaults and run migrations. Snapshot projections must use #82's inert `RouterStoreData::empty_base()`.
- Current #82 implementation: `RouterStoreData::empty_base()` calls private `GlobalSettings::build_default(false, false)` through `base_with_settings()`. This avoids credential/token generation, platform-path lookup, LAN-interface probing and duplicate settings initialization. Normal `Default` and `factory_defaults()` retain full behavior.
- PR #101 proposes another empty-settings constructor; it is redundant and less narrow. Do not merge it.
- #96's explicit credential clearing is defensive on its old base. After rebasing onto #82, remove redundant field clears only if tests prove the inert base is sufficient.
- #100 serializes the full store to a JSON Value while holding the read guard and samples live telemetry separately. This may trade clone cost for longer lock hold and non-atomic store/live sampling; verify API contract and benchmark.
- #99 still parses custom JSON into a Value, serializes a tag-only string and parses it again; measure before further optimization.
- No numeric performance claim without same-device, same-Core, same-config, same-workload benchmarks.
- No additional orphan-file deletion is justified beyond #80/#82. Preserve PO/POT mirrors, screenshots, Full/Light assets, tests, fixtures, Cargo.lock, manifests and package hooks.
- No new dependencies, daemons, databases, wholesale framework replacement or mass module rewrites without measured benefit and compatibility proof.

## Integration order

1. Qualify the live #82 branch ref; then rebase #84 onto #82 and qualify the combined head.
2. Rebase #93 onto current #84 and run exact-head CI.
3. Qualify #48; then exact-head CI for #87/#89/#92; reconcile #95 onto #87.
4. Reconcile #90/#91/#96 onto #82. Do not use old-head green runs as current qualification.
5. Rebase #97/#98/#100 onto #90 and #99 onto #91. Review overlapping files and run combined CI.
6. Keep #101 superseded. Freeze new branch creation until the current stacks are reconciled.

## Safety boundary

No merge, release, install, production deployment, router configuration change, service interruption or Tachyon Core change without separate authorization. No file deletion without an exact reference audit.
