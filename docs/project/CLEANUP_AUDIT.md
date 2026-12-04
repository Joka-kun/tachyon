# Cleanup audit — Tachyon Fork

## Scope

Reviewed the Rust 2.0 qualification base `integration/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80` and the exact cleanup candidate branches. A file is removable only after references, build/package inputs and runtime consumers have been checked.

## Removed or proposed for removal

- `assets/readme/divider_stream.svg` — 202-byte horizontal divider with no remaining repository references in the audited README, documentation, MkDocs and HTML override paths. Its deletion is present in the documentation migration PR #42 and also in the stacked cleanup candidate #82; treat this as one logical removal, not two. PR #85 is closed unmerged and must not be cited as the active cleanup.
- `fe-app-tachyon/.env.example` — stale manual SFTP deployment template with a hard-coded private-LAN endpoint, root username and local/remote paths. The repository has no consumer for this file. Removal is in PR #82, exact head `6fc20c3019956927bb369460edb88ce31cc999f1`; CI run `47365236027` completed 4/4 jobs successfully.
- `luci-app-tachyon/po/ru/tachyon.ru.lmo` — obsolete compiled LuCI dictionary; runtime uses `i18n_ru.js` / PO fallback. Removal and ignore rule are in PR #80, exact head `be12d3d35f85fd338c4290ebe863b7aaf97e49df`; CI run `47363633622` completed 4/4 jobs successfully.

## Retained intentionally

- All 36 documentation screenshots: referenced by matching English/Russian chapters or README.
- Duplicate POT/PO files: byte-identical copies are consumed from different frontend and LuCI packaging paths.
- Rust modules: all top-level tracked modules are declared in `src/main.rs`, including feature-gated modules.
- `tools/` and `tests/fixtures/`: scripts have package, RPC-generation, CI, manual integration or fixture roles. Absence from the default CI path alone is not proof of dead code.
- EntWare/OpenWrt LuCI resources and generated Full/Light frontend assets: packaging/runtime inputs, not disposable duplicates.

## Code simplification

- PR #84 extracts shared DNS self-test parsing/dispatch; exact head `b28bed71c90557eb6f46eb22fac7cddfc37dfc7b`, CI run `47366985635`: 4/4 jobs SUCCESS.
- PR #39/#48/#87 form an existing architecture stack; #87's run `47369259449` was cancelled, so its parser extraction is not yet qualified.
- PR #89 removes temporary allocations in ASCII country detection; CI run `47371848455` is still in progress. Do not claim runtime benchmark improvement.

## Safety rule

No bulk deletion. Do not remove generated assets, translations, tests, package inputs, compatibility resources or platform files based on names or duplicate hashes alone. Do not merge, release or deploy before exact-head qualification and explicit approval.