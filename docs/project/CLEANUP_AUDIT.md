# Cleanup audit — Tachyon Fork

## Scope

Reviewed the exact consolidated build candidate base 0d6221e95f59684df4cc1efeb8fafbc35589a487 (#78), not an arbitrary working tree.

## Removed

- assets/readme/divider_stream.svg — 202-byte horizontal divider with no remaining repository references. Checked both root READMEs, all English/Russian chapter Markdown, MkDocs configuration and HTML override. Removal is isolated in [PR #85](https://github.com/Joka-kun/tachyon/pull/85).

## Retained intentionally

- docs/images/en and docs/images/ru: all 36 screenshots are referenced by the matching documentation chapters or README.
- fe-app-tachyon/locales/tachyon.pot and luci-app-tachyon/po/templates/tachyon.pot, plus the corresponding Russian PO pair: byte-identical generated copies are consumed from different frontend/LuCI packaging paths. Removing either would break a consumer.
- Tracked src/*.rs files: all top-level Rust modules are declared in src/main.rs, including feature-gated modules.
- tools/ and tests/fixtures/: scripts serve package building, RPC generation, CI checks, explicit Keenetic integration testing, documentation screenshots and the service-probe fixture. Absence from the default CI path alone is not proof of dead code.
- EntWare/OpenWrt LuCI resources and generated Full/Light frontend assets: packaging/runtime inputs, not disposable duplicates.

## Code simplification

- [PR #84](https://github.com/Joka-kun/tachyon/pull/84) extracts one shared DNS self-test CLI parser/runner from duplicated match arms. It also corrects the option offsets: process arguments already exclude the executable name, so direct dns-selftest starts at index 1 and nested dns selftest starts at index 2. Two tests cover both aliases and invalid duration fallback.

## Safety rule

No bulk deletion. A file is removable only after references, build/package inputs and runtime consumers have been checked. Keep generated duplicate files where different package layouts require them. CI is required before promotion.
