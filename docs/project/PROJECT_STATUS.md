# Tachyon Fork — project status

Last verified: 2026-12-04 17:45 UTC

## Repository baseline

- Fork: [Joka-kun/tachyon](https://github.com/Joka-kun/tachyon)
- Upstream: [Dushnilin/tachyon](https://github.com/Dushnilin/tachyon)
- Upstream 2.0 mirror: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`
- Rust integration base: `integration/product-upstream-20261204`, `3820165767c77011d4fcd39957b8ed8322f09f80` — 90 commits ahead / 0 behind upstream; 12 changed paths, no Rust source changes in the original fork delta.
- Historical `main` is the ucode line; `product` is diverged. Neither is the Rust 2.0 integration base.
- Documentation source of truth is maintained in [PR #42](https://github.com/Joka-kun/tachyon/pull/42), branch `docs/project-source-of-truth-20261204`. PR #42 remains open and unmerged.

## Current PR and exact-head CI state

Statuses below refer to the current branch heads listed, not older successful runs. “Rust pending” means no completed exact-head Rust qualification is currently visible.

| PR | Current HEAD | Base | Current exact-head evidence | Scope / next action |
|---|---|---|---|---|
| #82 | `95a6b5fbc6e196219c42ac154ae4da4c84c9b9ae` | #80 `0779925a6abcdf5900e64699ad1b2927b3097468` | Frontend and ShellCheck in progress; Rust not yet reported | Cleanup plus canonical inert projection base; finish CI |
| #90 | `18653599366bac0e5fc6547d91d778f034158f8d` | Old #82 `6fc20c3019956927bb369460edb88ce31cc999f1` | ShellCheck PASS; Frontend in progress; Rust pending | JSON/MCP/route/CLI snapshots; reconcile onto #82 |
| #91 | `f472ecc85c74dfbb946b56d52eb2176fe5625a86` | Old #82 `6fc20c3019956927bb369460edb88ce31cc999f1` | ShellCheck PASS; Frontend in progress; Rust pending | AdGuard/Smart Detect snapshots; reconcile onto #82 |
| #93 | `a7a9b47b6de8a3b859ba83ed3f2f4c5dc83921e9` | Old #84 `4bd6a88800eab6c7be5c60465a629decd08e1d06` | ShellCheck PASS; Frontend in progress; Rust pending | Four CLI modules now use explicit, feature-gated imports; rebase after #84 |
| #95 | `4ced63b0b4260cf7ad05aad452e4a9076df88c9f` | Old #87 `b96cf3b3e44d007c86165b565decec04cefb0553` | No current-head checks observed | URI dispatcher with explicit imports; rebase after #87 |
| #96 | `c5d85c860e8dfc572ebbd1097f43bbe4619f6a74` | Old #82 `6fc20c3019956927bb369460edb88ce31cc999f1` | ShellCheck PASS; Frontend in progress; Rust pending | Telegram observer / AI Doctor snapshots; prior credential assertion failure addressed by inert base; reconcile onto #82 |
| #97 | `07b74ef513754ee4824a725fce030d920f60a825` | Old #90 `32f02512a21747563db645be098367ffec24384e` | ShellCheck PASS; Frontend in progress; Rust pending | Local Doctor, Leak Check and FakeIP projections; referenced condition projection present; rebase onto #90 |
| #98 | `8a6f5d5a2adbd03213848248f37d89068a358bea` | Old #90 `2e8e91fb11b7ed91929ca5c924dd4f3a7c834b6a` | ShellCheck PASS; Frontend in progress; Rust queued | UBUS leak-check settings snapshot, borrowed DNS address and route fixture fix; rebase onto #90 |
| #99 | `7eabb0d1c4f6ca9a645872c25d1380ffa28a1cf2` | Old #91 `d38745b49600e9b88c718caaaae4d6425ba86c6a` | ShellCheck PASS; Frontend in progress; Rust pending | Pure-Rust telemetry snapshot; typed balancer member counts and failover-output parity tests; rebase onto #91 |
| #100 | `ed32099e94f5ccc510f579c9741e24cace7b95c4` | Old #90 `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4` | Frontend and ShellCheck PASS; Rust in progress | API bootstrap redaction includes YACD/GitHub credentials; review lock duration and sampling consistency; rebase onto #90 |
| #101 | `d71a5275a5cc429fab60e9fbd324732a2df6abeb` | #82 `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` | Draft; not a promotion candidate | Superseded duplicate of #82's private projection base; do not merge |

### Branch graph

- Cleanup: #80 → #82 → #84 → #93. #82 is based on #80; #84 and #93 still require reconciliation with the current parent heads.
- Performance/snapshot siblings: #90, #91 and #96 are based on an older #82 head. Reconcile them before combined qualification.
- Snapshot children: #97, #98 and #100 are based on older #90 heads; #99 is based on an older #91 head.
- Parser: #48 → #87 → #95, with #89 and #92 as related parser/geo branches. #95 still targets an old #87 head.
- PR #101 is intentionally Draft and superseded by #82's narrower private constructor. Do not merge it.
- PR #94's geo extraction duplicates the existing #39/#89 boundary; do not promote separately.

## Architecture facts and decisions

- One Rust control-plane daemon; Tachyon Core remains a separate data-plane process.
- OpenWrt procd and Entware init/firmware hooks remain separate platform integrations.
- OpenWrt nftables and Entware iptables/ipset remain distinct adapters.
- Baseline Cargo.toml has 9 direct Rust dependencies; Cargo.lock has 56 packages; frontend package.json has no runtime dependencies.
- Snapshot constructors are not interchangeable with runtime defaults. `RouterStoreData::default()` can import legacy files, seed defaults and run migrations. The canonical #82 projection path uses private `GlobalSettings::projection_base()`, `RouterStoreData::base_with_settings()` and `RouterStoreData::empty_base()` to avoid credentials, password hashing, platform-path lookup, LAN-interface probing and duplicate settings initialization.
- Real `GlobalSettings::default()`, `RouterStoreData::default()` and `factory_defaults()` preserve normal runtime defaults and generated bootstrap credentials.
- #90/#91/#96 still contain branch-local constructor variants; remove those duplicates after rebasing onto #82.
- #99's balancer projection now carries metadata plus a compact member-count map rather than cloning nested member vectors. The custom-JSON tag extraction round trip remains a measurement candidate.
- #100 trades full Rust clones for serialization under a read guard; lock hold time, writer wait, peak RSS and mixed-time store/live sampling need review.
- No numeric latency/CPU/RSS improvement has been measured. Snapshot work is currently a source-level allocation/lock reduction, not a benchmarked speedup.

## Cleanup status

- Confirmed removals: #80 stale generated LMO; #82 unused divider SVG and obsolete SFTP `.env.example`.
- No additional safe orphan has been proven in the current tree audit.
- Preserve PO/POT mirrors, screenshots, generated Full/Light assets, tests, fixtures, Cargo.lock, package scripts, install/uninstall hooks and platform files.
- Every future deletion requires reference, generator, build/package-input, test and runtime-consumer checks.

## Safety / deployment boundary

- No router configuration or files changed in this pass.
- No service was stopped or restarted.
- No Tachyon Core change, merge, release, install or deployment was performed.
- Keep all code PRs Draft until exact-head CI, branch reconciliation and output-parity review are complete.


## 2026-12-04 17:45 UTC — consolidated projection base and branch DAG

| PR | Current head | Current base / comparison | Exact-head CI |
|---|---|---|---|
| #82 | `11d53638ee9bb85cf8369fcb3d617b81768d210f` | #80 | `47389660243` active; shared `projection_base()` and `base_with_settings()` implementation. |
| #90 | `8ef92bf36d326710a1a5f83431d185dd890c2e13` | old #82; diverged 49/5 | `47390061834` active. |
| #91 | `9cdef0ebcc40faebc7a6cd94226d84fb595cb1e1` | old #82; diverged 19/4 | `47390076285` active. |
| #93 | `6dfc66fd3ede9e2386a1259b1516956622dcfc48` | old #84; diverged 38/3 | `47389937763` active. |
| #96 | `2b1b5e4a503c247c5d8cf01ba9ee11a65ca87ff4` | old #82; diverged 33/9 | `47390090561` active. |
| #97 | `2e0bf6766272fc1c3867da5644851eb06070b87c` | old #90; diverged 20/25 | `47390104463` queued; four inert projection bases verified in source. |
| #98 | `b0f70d68b227243eb506e027779c4d2ef7a6bf1c` | old #90; diverged 17/24 | `47390121578` active. |
| #99 | `cc4194e0908666c41478ab0c72617fadfce6f7d9` | old #91; diverged 14/19 | `47390134536` pending. |
| #100 | `ed32099e94f5ccc510f579c9741e24cace7b95c4` | old #90; diverged 2/25 | `47387932191` active; adds YACD/GitHub credential redaction. |
| #101 | `d71a5275a5cc429fab60e9fbd324732a2df6abeb` | closed, not merged | Superseded: identical `src/store.rs` blob already present in #82. |

- The common projection base is owned by #82; do not merge or reopen #101.
- No branch has been merged in this checkpoint.