# Tachyon Fork — Project Status

Last updated: 2026-12-05

## Current integration

- Repository: `Joka-kun/tachyon` (fork of `Dushnilin/tachyon`).
- Active integration PR: #119 — Integrated architecture qualification.
- PR state: open, Draft; no merge or promotion has been performed.
- Working branch: `qualification/product-upstream-architecture-stack-20261204`.
- Qualified HEAD: `e3a85107fab63ae4a9b634c5e530ef191bdbb419`.
- Parent CI run: `47448913835` — SUCCESS on the exact qualified HEAD.
- Parent branch: `qualification/product-upstream-telemetry-snapshot-stack-20261204`.

## Parent qualification evidence

All four workflow groups passed on the exact parent HEAD:

- Frontend CI: TypeScript/frontend checks and locale checks passed.
- Rust Check: Full/Light formatting, Clippy, unit tests, service-probe prerequisites, Pure-Rust dependency audit, MIPS32 atomic check and cross-target checks passed.
- Qualified ARM64 package: release-package build and provenance checks passed.
- ShellCheck/Packager: shell checks and package validation passed.

The AI Doctor tool-calling regression that previously overflowed the 512 KiB test stack now passes after heap-boxing the large async future. This result qualifies the parent HEAD only, not subsequent child branches.

## Active child PRs

| PR | Purpose | Exact head | CI state |
|---|---|---|---|
| #180 | Serialized JSON/UCI mirror publication outside Store read-lock scopes; includes snapshot restore/import/reset and Telegram paths | `79066c8ff10c2906b3c14a4f1bf281570c264048` | Run `47452894190` in progress |
| #178 | 77-field config-validation settings projection from 229-field GlobalSettings | `b817966aae24e7eadfee720d05c2ca56962aa8c5` | Run `47452970063` pending |
| #181 | Outbound-source snapshot for node-status generation | `316eb9accdeee6f235714b56033156f725f84949` | Run `47450409223` in progress |
| #182 | Lazy Store snapshot for independent CLI component commands | `b66889c29a85cf47e7beb366cf68937b22439542` | Run `47450522505` in progress |
| #183 | Iterative JSON redaction and in-place scrubbing of owned AI Doctor values | `a7609fe2b8b116600fe268c696ba34a7f3d53842` | Run `47452909878` in progress |
| #170 | Narrow test-only StoreDataLock accessor visibility | `3066b0d7b2c7d91e99b2f6d4e4c9d1c5dba4f0a2` | Exact-head CI not yet recorded |
| #184 | This documentation and roadmap refresh | `2b43a003781de058966ab04ade6c86f21a9e289b` | Documentation branch; no result claimed |

All child PRs remain Draft. The listed heads are the reviewed heads at this update; if a branch advances, its prior workflow result does not qualify the new commit.

## Superseded branches

- PR #168 was closed as superseded by #180, which carries the serialized publisher plus Telegram and snapshot call-site updates.
- PR #174 was closed as superseded by #180; its snapshot clone reductions were verified in the successor branch.
- PR #167 and #169 were closed; their follow-up optimizations continue in #182 and #181.
- PR #179 was closed in favor of this consolidated documentation PR.

## Upstream lineage

- Upstream main comparison point: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- The active qualification branch is 408 commits ahead and 0 behind upstream main.
- The fork default `main` (`dc2f08a1e26bd716f75df4baad090f338a276c05`) has no common ancestor with upstream main. Do not target or rebase active product work onto it until its lineage is intentionally repaired.

## Current technical caveats

- PR #180 uses a per-AppState mirror gate and an owned Store snapshot to move JSON/UCI/cache generation outside the Store read lock. The current snapshot is still a full `RouterStoreData` clone; a narrow cache projection remains a follow-up.
- The mirror gate orders publication calls, but an externally supplied replacement-section seed may still be stale relative to a newer frontend-only map if it waits behind another publisher. A generation/revision contract and an out-of-order regression are required before claiming that edge is fully closed.
- PR #178's projection has a 77-field settings copy list; the branch also gates the Full-only core projection to `tg-bot` and tests to avoid Light-only dead code. Its exact-head CI is pending.
- PR #183 now redacts owned AI Doctor tool results and arguments in place. The borrowed redaction API remains recursive for callers that require a separate copy; the remaining owned support-bundle call site should be reviewed separately.
- No runtime speedup is claimed: same-device CPU, RSS, allocation and lock-timing benchmarks have not yet been run.

## Repository hygiene and safety

- Tracked-tree audit: 637 paths; no safe deletion candidate was proven.
- The obvious temporary/generated candidates checked are absent from the current integration tree.
- `Cargo.lock` and frontend `package-lock.json` are retained.
- No Tachyon Core source or binary was modified.
- No live router configuration, service, package or deployment was changed.
- No PR was merged and no package was promoted.

## Immediate next actions

1. Finish exact-head CI for #180 and #178; address any formatting, Clippy, Full/Light or package failures before further rebases.
2. Add the out-of-order replacement-seed regression and generation/revision rule to #180.
3. Finish exact-head CI for #181, #182 and #183; review their test coverage and benchmark claims.
4. Reconcile #170 and the remaining older feature PRs against the qualified parent and the current canonical child branches.
5. Replace the full mirror snapshot only after the transitive field audit and parity tests; benchmark on the target hardware.
6. Keep PR #119 and all child PRs Draft until the final combined tree passes exact-head qualification.