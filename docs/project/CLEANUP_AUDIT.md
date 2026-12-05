# Cleanup Audit — Tachyon Fork

Last audited: 2026-12-05

## Confirmed cleanup candidates

- **PR #80 — compiled LuCI LMO:** removes the obsolete `luci-app-tachyon/po/ru/tachyon.ru.lmo` (364,404 bytes) and adds the ignore rule. Latest exact-head run `47375805717`: 4/4 jobs SUCCESS, including ARM64 package qualification.
- **PR #82 — stale assets:** removes the unreferenced `assets/readme/divider_stream.svg` and stale `fe-app-tachyon/.env.example` SFTP template. Current aligned head `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d`; exact-head run `47379867917`: 4/4 jobs PASS.
- **PR #84 — CLI dedup:** now explicitly stacked on the current #82 head; its diff relative to #82 is only `src/main.rs`. Current head `e7dfbaa34432bd96cf524f79ed5ffc2ad1cffe80`; exact-head run `47380146614`: 4/4 jobs SUCCESS, including ARM64 package qualification. Artifact `15865242739` was independently inspected: `source_commit=tested_source_commit=e7dfbaa`, APK/IPK payloads are byte-identical and match `binary_sha256=ca1e4baa…`. No install or deployment.
- **PR #83 — `tmp_msg.txt`:** targets legacy `main`; the path is absent from the Rust 2.0 integration tree. Do not transplant this deletion into the 2.0 line.

- **PR #138 documentation deduplication:** removed branch-local copies of `docs/project/ROADMAP.md`, `PROJECT_STATUS.md` and `ENGINEERING_NOTES.md` from the feature branch after centralizing the canonical set in PR #42. No runtime source, generated asset, locale, test fixture or package input was removed by this cleanup.

## Keep intentionally

- Duplicate PO/POT blobs: each exact pair is consumed from separate frontend and LuCI packaging paths.
- Documentation screenshots and remaining README images: referenced by documentation/build consumers.
- `Cargo.lock`, manifests, build/install/uninstall scripts, package hooks, generated Full/Light UI assets, tests, fixtures, RPC contracts and OpenWrt/Entware platform files.

## Evidence

- Current parent #119 tree (`40221e149460671851e55feec0b5259332435cf4`): 634 blobs / 29,506,095 bytes.
- Current child #143 tree (`343e3c484ee75f8184a3878f94cd58c0cedbeae4`): 634 blobs / 29,505,745 bytes; one existing Rust source file changed, with no path added or removed.
- Only two exact duplicate-blob groups were found: the active PO and POT locale mirrors.
- No additional safe orphan deletion is established by the current tree/reference audit.
- OpenWrt package builder and Entware package builder are functional build inputs, not disposable files. Evaluate native archive tooling before removing custom packaging code.

## Removal rule

A file is removable only after checking tracked references, generators, tests, build/package inputs, install/uninstall scripts and runtime consumers on the exact candidate commit. No bulk deletion by filename, age or duplicate content.

## Reconciliation after cleanup stack #78 → #80 → #82

- Exact #82 head `6fc20c3019956927bb369460edb88ce31cc999f1` recursive tree contains 632 blobs. Confirmed absent from that Rust 2.0 tree: `luci-app-tachyon/po/ru/tachyon.ru.lmo`, `assets/readme/divider_stream.svg`, `fe-app-tachyon/.env.example`, and `tmp_msg.txt`.
- #80/#82 cleanup is reversible and isolated to obsolete binary/template/README assets. No runtime performance improvement is implied.
- No additional safe orphan deletion was identified. Preserve PO/POT locale mirrors, docs screenshots, generated Full/Light assets, test fixtures and platform/package inputs.
- Local Home Lab VPN worktree is not a deletion target: 27 untracked entries and two tracked journal edits remain under `HOLD_INVALID_INDEX_RECEIPT`. Do not run git clean or archive/remove files until a valid manifest and ownership map exist.

## 2026-12-04 17:20 UTC — cleanup safety recheck

- The cleanup candidate stack #80/#82/#83 remains Draft/unmerged; removals are limited to the proven obsolete .lmo, orphan README divider SVG, stale SFTP .env.example, and root tmp_msg.txt on its separate legacy-main PR. No new deletion candidate is established.
- The Home Lab cleanup inspection returned CURRENT_MANIFEST_HOLD; backup relocation inspection returned VPN_BACKUP_RELOCATION_HOLD SOURCE_PATH. The source worktree still has 27 untracked entries, two modified journal files and HOLD_INVALID_INDEX_RECEIPT.
- Therefore no local files were deleted, moved, archived, or cleaned. Do not run git clean, reset, index repair, or backup relocation until a valid manifest and exact source path are admitted.
- PR #94's duplicate geo extraction was closed; it is not a cleanup candidate. The canonical #39 → #48 → #89 architecture line remains separate from the cleanup #82 line.


## 2026-12-04 17:28 UTC — follow-up deletion audit

- Rechecked cleanup scope while the performance and module-extraction branches continued. No additional unreferenced file was established.
- Keep removals limited to the already verified compiled `.lmo`, orphan README divider SVG and stale SFTP `.env.example`. Do not delete generated PO/POT locales, Full/Light frontend assets, fixtures, platform adapters, or packaging scripts.
- PR #94 is closed as a duplicate of the canonical geo extraction. No other branch/file cleanup was performed.

## 2026-12-04 19:50 UTC — integration baseline reconciliation

- Rechecked exact integration baseline `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`: 634 blobs / 29,675,522 bytes.
- On this integration baseline, `luci-app-tachyon/po/ru/tachyon.ru.lmo`, `assets/readme/divider_stream.svg` and `fe-app-tachyon/.env.example` are still present; `tmp_msg.txt` is absent.
- PR #80 (head `0779925a6abcdf5900e64699ad1b2927b3097468`) and PR #82 (head `08bd4145664e8329786c709434af3ec4a9731b42`) are both still open Draft. Their previously recorded green exact-head CI applies to those branches, not to the integration baseline; do not describe the deletions as already present in integration.
- PR #83 (head `3785b40fd671e75efbca6ba7cdb0210cc2ef6aad`) is also open Draft and targets the separate legacy `main` line. `tmp_msg.txt` is absent from the Rust 2.0 integration baseline; do not transplant that deletion.
- PR #42 documentation branch is open and unmerged. Its removal of the divider asset is not yet applied to the integration baseline. Preserve the separation between documentation work and the cleanup stack.
- No file was deleted in this continuation. No additional safe orphan deletion was found; integrate the verified cleanup stack on the correct product base and rerun exact-head package CI before treating any candidate as removed.

## 2026-12-04 19:52 UTC — Cleanup stack ancestry — PR #90

- The cleanup deletions are not present on the integration baseline `3820165767c77011d4fcd39957b8ed8322f09f80`, but they are already included in the qualification parent stack used by current optimization work.
- PR ancestry: #80 head `0779925a6abcdf5900e64699ad1b2927b3097468` → #82 head `08bd4145664e8329786c709434af3ec4a9731b42` → #84 head `7badeca9f72532febdb6f10fec7b0721d190be5b` → #90 head `b0d79e07132e3f937ca3cffb9f388db954648e53`.
- Compare #82→#90 is 69 ahead / 0 behind. The exact #90 tree has 632 blobs / 29,352,278 bytes and excludes the obsolete `.lmo`, `assets/readme/divider_stream.svg`, `fe-app-tachyon/.env.example` and `tmp_msg.txt`.
- Therefore PR #105 (combined #91+#96 on top of #90) inherits the verified cleanup stack. Do not duplicate those deletions in another product branch or transplant legacy-main changes.
- PR #80/#82 remain open Draft and unmerged into the integration baseline. Their deletion effects are present in the #90 qualification stack, not yet in `integration/product-upstream-20261204`.


## 2026-12-04 19:55 UTC — exact-reference and package qualification recheck

- Rust 2.0 integration baseline: `3820165767c77011d4fcd39957b8ed8322f09f80`. Its recursive tree contains 731 entries; `assets/readme/divider_stream.svg` and `fe-app-tachyon/.env.example` are present, while `tmp_msg.txt` is absent.
- PR #82 current head: `08bd4145664e8329786c709434af3ec4a9731b42`; exact-head CI run `47390790507` completed all four jobs successfully, including the qualified ARM64 package job. The PR removes exactly the two paths above. It remains Draft/open and has not been merged into the integration baseline.
- `fe-app-tachyon/.env.example` contains only an old SFTP upload template (`SFTP_HOST/PORT/USER/PASS`, `LOCAL_DIR_*`, `REMOTE_DIR_*`). The template is not referenced by tracked code: inspected `build.sh`, `install.sh`, `uninstall.sh`, `fe-app-tachyon/package.json`, frontend build/localization scripts, package builders, package tests, service tests and `docs/hooks.py`; none references `SFTP_HOST`, `LOCAL_DIR_FE`, `SFTP_PASS`, `dotenv` or the template. The only environment-variable consumers found in those tools are unrelated build inputs such as `SOURCE_DATE_EPOCH` and `IPC_TOK`. This supports treating the SFTP file as an orphaned manual deployment template, not runtime configuration.
- `assets/readme/divider_stream.svg` is not referenced by either root `README.md` or `README.en.md`, nor by the inspected build/package scripts; repository code search returned no tracked reference. It is a standalone README asset with no current consumer.
- PR #83 still targets legacy `main`; `tmp_msg.txt` is already absent from the Rust 2.0 integration tree. Do not transplant its deletion.
- No further safe orphan deletion was established. Keep generated locale files, frontend bundles, documentation screenshots, tests/fixtures, contracts, package/build scripts, OpenWrt/Entware integrations and platform files.


## 2026-12-04 20:56 UTC — qualification-tree cleanup recheck

- Exact tree inspected at parent PR #99 head `4a9458ae960d1735992cd2c3fc52afe0c831986b`: 729 tree entries / 632 tracked blobs.
- Previously proven cleanup paths are absent from this qualification tree: `luci-app-tachyon/po/ru/tachyon.ru.lmo`, `assets/readme/divider_stream.svg`, `fe-app-tachyon/.env.example`, and `tmp_msg.txt`.
- No new safe orphan was identified. The matching POT/PO files remain in both the frontend and LuCI localization trees; the CI locale-actualization step explicitly stages both trees. English/Russian docs and screenshots are separate language assets. These are not safe deletion candidates.
- The only path matching the earlier broad suspicious-name scan was `luci-app-tachyon/po/templates`, which contains the active LuCI gettext template and must be retained.
- No files were deleted in this pass. Do not remove source, tests, generated frontend/LuCI bundles, translation catalogs, platform adapters or package inputs based on size or duplicate basename alone.
## 2026-12-04 — clipboard helper dependency verification

- `fe-app-tachyon/src/helpers/copyToClipboard.ts` has live consumers in `fe-app-tachyon/src/partials/modal/renderModal.ts` and `fe-app-tachyon/src/tachyon/tabs/dashboard/initController.ts`.
- A repository code-search query returned no matches, but that result was incomplete; exact frontend imports and a missing-module CI failure on the duplicate deletion attempt are stronger evidence.
- Keep the helper. Any future removal must first migrate both consumers to a verified replacement and pass the frontend build. PR #129 was closed without merge; no deletion was merged.


## 2026-12-04 21:01 UTC — post-optimization deletion check

- Reconfirmed the qualification tree at PR #99 head `30b46bf3e0b35090dbb4f2711d1906a320bfc8ef` still has no newly established orphan file. The previously removed `.lmo`, README divider SVG and stale SFTP template remain absent from the current stack; `tmp_msg.txt` remains absent.
- No new deletion is justified by the ordered-HashSet changes: these are source-level algorithm changes and introduce no generated artifacts or dependencies.
- Keep mirrored locale catalogs, generated LuCI/frontend files, docs screenshots, fixtures and package inputs. No file was deleted, moved or archived in this pass.


## 2026-12-04 21:05 UTC — exact-head cleanup inventory

- Audited recursive Git tree for parent PR #99 exact head `63c9c2b2f1d5ec244c9a66d94abacbbe99156dbf`: 729 tree entries, 632 blobs, 29,419,341 bytes.
- Only duplicate-blob groups are the known English PO/POT mirror and Russian PO mirror across frontend and LuCI localization trees. Both consumers are active localization inputs; retain them.
- No new safe orphan was identified. The Core config projection changes are source/test-only and create no generated or temporary files.
- Previously proven cleanup candidates remain absent from this qualification tree: obsolete Russian compiled `.lmo`, unreferenced README divider SVG, stale SFTP `.env.example`, and `tmp_msg.txt`. This does not imply they have been merged into the integration baseline.
- No files deleted, moved or archived in this pass. Keep the 23 checked mutation snapshots, generated locale catalogs, frontend/LuCI assets, screenshots, tests, fixtures, and platform/package inputs.

## 2026-12-04 21:14 UTC — post-Telegram cleanup recheck

- Rechecked cleanup scope after the Telegram read-model consolidation. No new source, test, build, frontend, locale, runtime or package file is proven unused.
- PR #120 was closed unmerged as superseded; this did not delete files or remove a unique implementation.
- The verified cleanup stack remains #80 → #82 → #84 in the qualified #90 → #105 → #125 ancestry. It is not yet merged into the Rust 2.0 product baseline.
- No file was deleted, moved, archived or cleaned in this continuation. Preserve generated assets, locale mirrors, fixtures and platform/package inputs.


## 2026-12-04 21:28 UTC — parent #99 exact-head cleanup inventory

- Audited recursive Git tree at parent PR #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372`, tree `5020bd59d38a785304a352a02b3aacdb676da553`: 729 entries, 632 blobs, 29,419,092 bytes; tree is not truncated.
- Exactly two duplicate-content groups remain:
  - `fe-app-tachyon/locales/tachyon.pot` and `luci-app-tachyon/po/templates/tachyon.pot`.
  - `fe-app-tachyon/locales/tachyon.ru.po` and `luci-app-tachyon/po/ru/tachyon.po`.
- Both pairs are active frontend/LuCI localization catalogs. They are not safe deletion candidates.
- No new temp, backup, cache, build-output or unreferenced asset candidates identified. Core projection work only modifies existing Rust source/tests.
- No file deleted, moved or archived in this pass.


## 2026-12-04 — recheck after PR #138 device projection

- Current PR #138 diff is code-only: `src/config_gen.rs`, `src/store.rs` and `src/tg_bot/menus.rs`. The three duplicate documentation copies were removed from the feature branch after exact-head CI passed; canonical documents remain on PR #42.
- The change removes duplicated snapshot structure and narrows copied state; it does not create generated outputs, caches or temporary artifacts.
- No additional orphan file is established. Keep the existing verified cleanup set unchanged; preserve PO/POT locale mirrors, frontend/LuCI generated assets, fixtures, screenshots, platform adapters and package inputs.


## 2026-12-04 21:32 UTC — repeat cleanup check

PR #138 removes only duplicate documentation copies from its feature branch; no runtime source, generated asset, package input or test fixture was deleted. The prior cleanup candidates remain the only source-file removals justified by consumer-level evidence.

## 2026-12-04 21:43 UTC — exact qualification-branch tree comparison

- Recursive tree for #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372`: complete, 632 blobs, 29,419,092 bytes.
- Recursive tree for #138 head `b87645a3fa73eec425446de133386d70f4d93a3f`: complete, 635 blobs, 30,047,260 bytes.
- Path-set delta: exactly three added paths and zero removed paths — `docs/project/ENGINEERING_NOTES.md`, `docs/project/PROJECT_STATUS.md`, `docs/project/ROADMAP.md`. The source-code edits modify existing paths.
- Scan found no path matching temporary, backup, cache, dist/build-output, log, swap, orig or reject patterns.
- The three documentation files are branch-local copies that overlap canonical PR #42. Consolidate them only after the parent branch inherits the canonical documentation; then rerun the exact-head CI. Do not delete any source or generated file on this evidence.


## 2026-12-04 21:55 UTC — documentation de-duplication recheck

- PR #138 now contains only three existing source files: `src/config_gen.rs`, `src/store.rs` and `src/tg_bot/menus.rs`. Duplicate `ROADMAP.md`, `PROJECT_STATUS.md` and `ENGINEERING_NOTES.md` copies were removed from that feature branch; canonical copies remain on PR #42.
- Recursive tree at #138 head `1a2ba68751059175ce50a1cd9dbb81349d33be49`: 632 blobs / 29,427,938 bytes, down from 635 blobs / 30,047,260 bytes before the three duplicate docs were removed.
- No product/runtime source, test, generated asset or package input was removed. No additional orphan is established.
- The #119 tree contains zero tracked `.lmo` files; the wildcard ignore rule does not hide any current tracked asset. Preserve PO/POT sources and generated locale inputs.


## 2026-12-05 — PR #138 documentation deduplication

- The three duplicate project documentation files formerly present in the #138 branch were removed after the original source head b87645a3fa73eec425446de133386d70f4d93a3f completed exact-head CI 4/4.
- The current PR #138 diff is code-only: src/config_gen.rs, src/store.rs, src/tg_bot/menus.rs. The duplicate docs remain maintained in PR #42; no canonical documentation was deleted.
- The previous #138 ARM64 artifact was downloaded and independently checksum-verified. No build/cache/temp artifacts were added to the repository.
- No additional source, test, generated asset, localization or package file has been proven unused. Preserve all active PO/POT mirrors, generated frontend/LuCI assets, fixtures, screenshots, platform adapters and package inputs.


## 2026-12-04 21:56 UTC — code-only projection tree and duplicate cleanup

- After PR #138's previous source head `b87645a3fa73eec425446de133386d70f4d93a3f` completed exact-head run `47429563614` with 4/4 PASS, the three duplicate project documents were removed from the feature branch.
- Current code-only head `1a2ba68751059175ce50a1cd9dbb81349d33be49` has 632 blobs / 29,427,938 bytes. Its complete recursive tree has the same 632 paths as #99 head `4c5cb822391f2ab53b2caef223ab16d98bc49372`; no paths were added or removed. The only modified paths are `src/config_gen.rs`, `src/store.rs` and `src/tg_bot/menus.rs`.
- Exact-head run `47432938522` is in progress. The previous ARM64 artifact `15894500279` belongs to the old source head and does not qualify this commit.
- PR #42 and PR #82 both remove `assets/readme/divider_stream.svg`; count that deletion once. PR #82's unique additional deletion is `fe-app-tachyon/.env.example`; PR #80 removes the obsolete compiled `.lmo`.
- No other source, generated asset, locale catalog, test, fixture, platform adapter or package input is proven unused.


## 2026-12-05 — PR #139 source-only recheck

- PR #139 changes two existing Rust source files only: `src/diagnostics.rs` and `src/ubus_bridge.rs`. No new generated output, temporary file, backup, dependency manifest, lockfile, package input or runtime asset was added.
- No tracked file was deleted, moved or archived in this continuation.
- The old diagnostics/UBUS projection branches were not merged wholesale. Only applicable source hunks were ported; current Route Explain code and existing store projection helpers were retained.
- No additional unused-file candidate is proven. Preserve translations, generated frontend/LuCI assets, test fixtures, screenshots, package scripts, platform adapters and service hooks.
- Exact-head PR #139 CI is still running; do not treat source-level patch application or historical CI as qualification.


## 2026-12-05 — parent test-only advance and PR #139 recheck

- PR #138 advanced to `586d07f9085d6aeddc127638e5ef47409c5796fd`; the only parent change from the previous head is a `#[cfg(test)]` annotation on a test-only device collection helper. No file was added or removed.
- PR #139 changes only `src/diagnostics.rs` and `src/ubus_bridge.rs`; it adds no generated file, dependency, package artifact or temporary output.
- No additional tracked deletion candidate was proven. No file was deleted, moved or archived.


## 2026-12-05 — PR #139 supersession and parent integration recheck

- PR #139 was closed unmerged after its snapshot implementation and tests were verified as already present in #119/#140. No source functionality was removed by closing the PR; its branch remains for audit.
- #140's source diff is limited to existing Rust files `src/config_gen.rs`, `src/store.rs` and `src/tg_bot/menus.rs`; diagnostic/UBUS snapshots are inherited from the parent, not newly generated files.
- No tracked file was deleted, moved or archived in this continuation.
- No new unused-file candidate is proven. Preserve current localization mirrors, frontend/LuCI assets, fixtures, tests, package scripts, platform adapters and service hooks.

## 2026-12-05 — cleanup and duplication checkpoint

- PR #119 is the active integration candidate; PR #141 was closed without merge and its candidate branch is retained for audit. The original #99 head is protected by `backup/pr99-before-integration-20261205`.
- The latest device snapshot port changes existing Rust source and tests only; it introduces no new files, dependencies or generated artifacts.
- No new safe source-file deletions were identified. Keep locale mirrors, generated frontend/LuCI assets, fixtures and package inputs.
- PR #138's duplicate project documentation files were removed from its branch earlier; canonical project docs remain on the PR #42 documentation branch. Do not delete the only copy of project documentation from the active architecture stack until the canonical documentation branch is inherited.


## 2026-12-05 — current #119/#143 tracked-tree recheck

- Exact recursive tree at #119 head `3746405c03dca31fa2ecee9f19cc3f69df32467e`: 634 tracked blobs, 29,503,143 bytes, 13 root-level files, not truncated.
- Exact recursive tree at #143 head `61f36115a18d7c07f04ad032126ec4e4e26e8147`: 634 tracked blobs, 29,505,928 bytes, 13 root-level files, not truncated. The PR changes one existing source file; no path was added or removed.
- The only duplicate blob groups remain `fe-app-tachyon/locales/tachyon.pot` with `luci-app-tachyon/po/templates/tachyon.pot`, and `fe-app-tachyon/locales/tachyon.ru.po` with `luci-app-tachyon/po/ru/tachyon.po`. Both are active localization inputs consumed by separate frontend and LuCI packaging paths.
- No new duplicate group, unused source asset or safe orphan deletion was established. Preserve locale mirrors, generated UI assets, fixtures, screenshots, package/build scripts, platform adapters and service hooks.
- PRs #140/#141/#142 were closed without merge; their branches remain available for audit. No files or branches were deleted by those closures.

## 2026-12-05 — integrated-head tree audit

Exact recursive Git tree for PR #119 head `40221e149460671851e55feec0b5259332435cf4`: complete (not truncated), 634 blobs, 29,506,095 bytes. No path matched temporary/temp, backup, cache, dist/build output, log, swap, orig or reject patterns. The recent Telegram device refactor modifies existing Rust source and tests only; it adds no files or dependencies. No further safe deletion is justified.

## 2026-12-05 — exact duplicate-blob scan

At current integration head 8f8d1676, the recursive Git tree contains 634 tracked blobs (731 tree entries; no truncation). Only two exact duplicate-blob groups were found:

- fe-app-tachyon/locales/tachyon.pot ↔ luci-app-tachyon/po/templates/tachyon.pot
- fe-app-tachyon/locales/tachyon.ru.po ↔ luci-app-tachyon/po/ru/tachyon.po

These are mirrored localization catalogs in two separate frontend/package trees. Their identical content alone is not proof that either path is unused; both are retained because their build/package consumers are distinct. No file deletion is justified by this scan.


## 2026-12-05 — latest #119/#143 tracked-tree recheck

- Exact recursive tree at #119 head `8f8d1676f35208df5e81c161bcb5661d16710d99`: 634 tracked blobs, 29,508,148 bytes, 13 root-level files, not truncated.
- Exact recursive tree at #143 head `d5b19de52fef702fb8af75871d423a52c85d6aa6`: 634 tracked blobs, 29,507,798 bytes, 13 root-level files, not truncated. The PR changes one existing Rust source file; no path was added or removed.
- The only duplicate blob groups remain the active PO/POT locale mirrors: `fe-app-tachyon/locales/tachyon.pot` with `luci-app-tachyon/po/templates/tachyon.pot`, and `fe-app-tachyon/locales/tachyon.ru.po` with `luci-app-tachyon/po/ru/tachyon.po`.
- No new duplicate group or safe orphan deletion was established. No files were deleted in this continuation.


## 2026-12-05 — integrated projection update

- PR #119 head 8f8d1676f35208df5e81c161bcb5661d16710d99 and child PR #143 head d5b19de52fef702fb8af75871d423a52c85d6aa6 modify existing Rust source only; both exact-head CI runs are in progress.
- UBUS validation now consumes a Core-only store projection rather than cloning the full persistent store. This is not a file cleanup and adds no dependencies.
- PR #143 changes only src/tg_bot/menus.rs; it narrows Telegram device view rows and shortens the store/live read-lock overlap. No source, generated asset, locale catalog, test fixture or package input was deleted.
- No additional cleanup deletion is justified. Retain the already-audited candidates #80/#82 until the integrated parent qualifies and consumer references are rechecked.


## 2026-12-05 — transaction revision implementation file audit

- Parent #119 head `6ad097f6c9e641e1ee2121321abdfcfbf190f8aa` changes existing Rust source files only: `src/store.rs`, `src/transaction.rs`, `src/core_mgr.rs`, `src/api.rs`, `src/ubus_bridge.rs`, `src/snapshots.rs` and `src/diagnostics.rs`.
- No tracked path was added or removed, no generated asset/locale/test fixture/package input was deleted, and no dependency was added.
- The revision field is process-local and serde-skipped; it does not alter persistent store JSON or package payload format.
- This change does not establish a new orphan or justify deleting the existing 634 tracked blobs. Preserve the active PO/POT locale mirrors and all package/runtime inputs. Re-run the exact recursive tree audit after CI.

## 2026-12-05 — tracked-tree cleanup recheck

Audited the recursive Git tree at parent #119 head `a7da3a0cc5a7a2127a3125ba74504147f8c18be4`:

- 634 tracked blobs, 29,525,321 bytes total, 13 root-level files; recursive tree was complete (not truncated).
- No tracked `target/`, `node_modules/`, `dist/`, `coverage/`, cache, Python bytecode, log, swap, reject, package archive or compiled `.lmo` artifact matched the cleanup scan.
- Previously reviewed candidates are already absent: `luci-app-tachyon/po/ru/tachyon.ru.lmo`, `assets/readme/divider_stream.svg`, `fe-app-tachyon/.env.example` and `tmp_msg.txt`. `.gitignore` already excludes `*.lmo`.
- Duplicate locale PO/POT content is retained: frontend and LuCI catalogs are separate toolchain inputs, not safe duplicate deletions.
- No tracked file was deleted in this pass because the current tree contains no verified orphan. Avoid deleting runtime/package inputs based only on filename or apparent duplication.

The latest source changes modify existing Rust files only; no new dependencies or tracked files were introduced. Re-run the tree audit after future merges because the parent/child branches are still being reconciled.


## 2026-12-05 — PR #148 documentation de-duplication

- PR #148 initially added root `ROADMAP.md` and `docs/development/architecture.md`. These duplicate the canonical `docs/project/ROADMAP.md` and `docs/project/ARCHITECTURE.md` already linked from the root README.
- The useful flow-offload design and qualification details have been transferred into the canonical project roadmap/status/architecture documents.
- Remove only the two duplicate documentation paths from the #148 feature branch. Retain its Rust source changes in `src/diagnostics.rs`, `src/net_stack.rs` and `src/store.rs`.
- This cleanup does not remove runtime code, tests, generated assets, localization catalogs, package inputs or dependencies. The post-cleanup #148 head must receive a fresh exact-head CI run.

## 2026-12-05 — current integration cleanup recheck

- Formatting repair `34c6637` changes no file inventory; it only adjusts Rust formatting in four existing files.
- Current #119 branch adds three `docs/project` files in its own PR history, while PR #42 carries the fuller five-document canonical set. Do not merge competing documentation copies independently; reconcile on one canonical docs branch before promotion.
- No new product/runtime file is proven unused by this checkpoint. Preserve locale PO/POT sources, generated LuCI/frontend assets, platform adapters, fixtures, package inputs and screenshots unless a fresh reference/build/package audit proves otherwise.
- No files or dependencies were added or deleted by the formatting repair. Existing cleanup candidates remain separate, parent-first PR work; no bulk cleanup is authorized.

## 2026-12-05 — Clippy cleanup housekeeping

- PRs #162 and #164 contained only the same Clippy fixes now committed directly to #119; both were closed as superseded. Their branches were not deleted.
- The only source cleanup in this step was removal of unused `StoreDataLock::blocking_read` and `blocking_write` wrappers after confirming no repository call sites. No tracked files, dependencies, generated assets, locale catalogs, fixtures or package inputs were deleted.
- Keep other cleanup candidates separate and evidence-based; no bulk deletion or broad ignore rule was added.

## 2026-12-05 — correction: synchronous Store lock accessors

- Correction to the previous checkpoint: `blocking_read` and `blocking_write` are used by test fixtures. They were briefly removed, causing E0599 in the Rust test build, then restored under `#[cfg(test)]` in #119 commit `377f8a4`. No production call site remains; no functionality is removed from test builds.
- PR #166 was closed as superseded after its exact test-only gating was applied to #119. PRs #162 and #164 remain closed as duplicate Clippy fixes. PR #150 remains closed as duplicate documentation.
- No tracked files, dependencies, generated assets, locale catalogs, fixtures or package inputs were deleted in this step.

## 2026-12-05 — constrained-stack test repair

- AI Doctor v4 future heap-boxing is a source change, not a file cleanup. It preserves the 512 KiB test stack and keeps the tool-loop/redaction test enabled.
- No tracked files, dependencies, locale sources, generated assets, fixtures or package inputs were deleted in this step.


## Qualification-stack audit — 2026-12-05

A separate audit was performed against the active qualification parent, not the integration branch baseline above.

- Branch: `qualification/product-upstream-architecture-stack-20261204`
- Exact head: `e3a85107fab63ae4a9b634c5e530ef191bdbb419`
- Tracked tree: **637 blobs**, including **34 Rust source files**.
- No tracked paths matched temporary/backup/old/scratch naming patterns.
- The previously discussed `tmp_msg.txt`, `tachyon.ru.lmo`, `divider_stream.svg` and `fe-app-tachyon/.env.example` paths are absent from this tree.
- Locale `.po`/`.pot` sources and referenced frontend helpers were retained; they are project inputs, not disposable artifacts.
- **No files were deleted**: this pass found no safe orphan or generated artifact whose removal could be justified from the repository evidence.


## 2026-12-05 — qualification-parent tree audit after projection work

Exact recursive Git tree at `qualification/product-upstream-architecture-stack-20261204` head `e3a85107fab63ae4a9b634c5e530ef191bdbb419`:

- 637 tracked blobs, 29,547,083 bytes; recursive tree complete (not truncated).
- Only exact duplicate blob groups are the active locale mirrors:
  - `fe-app-tachyon/locales/tachyon.pot` ↔ `luci-app-tachyon/po/templates/tachyon.pot`
  - `fe-app-tachyon/locales/tachyon.ru.po` ↔ `luci-app-tachyon/po/ru/tachyon.po`
- No tracked path matched temporary/temp, backup, old, unused, deprecated, build/cache, log, swap, orig or reject patterns.
- Large files are active product assets or source modules (`main.js`, `config_gen.rs`, `ubus_bridge.rs`, `store.rs`, `diagnostics.rs`); file size alone is not evidence that they are disposable.
- PR #190 changes one existing Rust source file and introduces no new tracked file or dependency. No safe deletion is established by this pass; preserve all locale, generated UI, fixture, package and platform inputs.
