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

- [PR #84](https://github.com/Joka-kun/tachyon/pull/84) extracts one shared DNS self-test parser/runner and a single dns_selftest_options_start dispatch detector. It corrects option offsets because process args already exclude the executable: direct dns-selftest starts at index 1, nested dns selftest at index 2. Tests cover both aliases, unknown dns subcommands, invalid duration fallback, and local CLI allowlist. Latest source commit b28bed71c90557eb6f46eb22fac7cddfc37dfc7b; CI run 47366985635 pending. Cleanup PR #85 run 47364931873 has Frontend, ShellCheck/Packager and Rust/Full/Light/musl/ARMv6-ARMv7 gates SUCCESS; final ARM64 package step in progress.

## Safety rule

No bulk deletion. A file is removable only after references, build/package inputs and runtime consumers have been checked. Keep generated duplicate files where different package layouts require them. CI is required before promotion.
