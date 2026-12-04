# ROADMAP — Tachyon Fork

Last updated: 2026-12-04

> Текущий план действий. История итераций и промежуточные результаты остаются в Git history и обсуждениях PR. Не создавать параллельные версии roadmap.

## Базовая линия и неизменяемые ограничения

- Форк: [Joka-kun/tachyon](https://github.com/Joka-kun/tachyon); upstream: [Dushnilin/tachyon](https://github.com/Dushnilin/tachyon).
- Чистое зеркало upstream 2.0: `0d3109340aad4ccbbce6602b6c9bac3f1a555e13`.
- Интеграционная база: `integration/product-upstream-20261204`, `3820165767c77011d4fcd39957b8ed8322f09f80` — 90 commits ahead / 0 behind; 12 изменённых путей, без Rust source changes в исходном fork delta.
- `main` — историческая ucode-линия; `product` отдельно разошлась. Не использовать их как базу Rust 2.0.
- Сохранять отдельный процесс Tachyon Core, один control-plane daemon, OpenWrt procd и отдельные Entware hooks.
- Не менять Core, рабочий роутер, конфигурацию, сервисы, не выполнять merge/release/deploy без отдельного разрешения.
- GitHub PR #42 — единственная рабочая ветка инженерной документации до её merge. Library snapshots — архив, не параллельный источник.

## P0 — стабилизировать текущий граф веток

### 1. Сначала согласовать существующие стеки, новые ветки не создавать

- **Cleanup #80 → #82 → #84 → #93.** #80 exact-head run `47375805717` passed 4/4, including ARM64 package. #82 current head `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` is based on current #80 head; run `47379867917` is active (ShellCheck PASS, Frontend in progress; Rust/ARM64 pending). #84 run `47373433526` passed 4/4 and its artifact `15860744410` was independently checked. #93 is based on #84; reconcile the full stack before promotion.
- **Performance #90 / #91 / #96.** All three branches were based on the older cleanup head `6fc20c3019956927bb369460edb88ce31cc999f1`, while #82 now points to `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d`. Reconcile bases and run combined-head CI. #91's earlier head `d8b39d2630b904fd040c40009e5ac28857b07588` passed 4/4, but the current head has advanced to `d38745b49600e9b88c718caaaae4d6425ba86c6a` and needs fresh qualification.
- **CLI #93.** Current head `9283f9a19860dbc0642f0d511814c88f07eb48b2`, based on #84. Run `47378354695`: Frontend/ShellCheck and Rust checks passed; ARMv6/ARMv7 package gate remains active. This is structural only; its child modules still use `use super::*`. Reconcile with #90 because both affect UBUS/diagnostics surfaces.
- **URI #48 → #87 → #95; HTTP #92.** #87 current head `b96cf3b3e44d007c86165b565decec04cefb0553`, code-bearing SHA `f7126d4e477d8b9b3a4144d2d621ebf139cbdede`; run `47377349206` has passed Rust/Frontend/ShellCheck and is at ARM64 package qualification. #95 current head `5b84c2fded32477e29064376ed56e193a50ce4c9`, code SHA `50452c48c26e2d2c3639e6d8e97269e3693c66be`; run `47380474142` has Frontend/ShellCheck PASS and Rust unit tests in progress. #87/#95 inherit the old #48 base; #95 must wait for #87 reconciliation.
- **HTTP #92.** Code SHA `bfa5038b6ea8a29cf37fe69e84d954e99a8f59f7`; current head `dbb48c7f25dc290c02b697f5f6ba6328df010a99` differs only by generated PO/POT timestamps. Run `47376015091` completed 4/4 SUCCESS including ARM64 package, but its old #48 base is still not mergeable.
- **Geo #89 / duplicate #94.** #89 code SHA `ca21a24c09196ede72d53d7764a8164112cf3372`; current head `08b966b03d1ca13d2c2b8bd17ba826ded7b11953` is locale-only. Run `47376023912` completed 4/4 SUCCESS including ARM64 package. #94 duplicates the geo boundary already in #39; do not merge it separately.
- **Rollback #88.** Current head `a5d8cda3aa373a8b1377f3f687f0c84d67998b74`; run `47379344906` active on code-bearing SHA `be0806f76c434576d679410b9c79049443d9c3a1` (current head differs only by generated locale timestamps). ShellCheck/Frontend passed; Rust ARMv6/ARMv7 packaging is in progress.
- **Transactions:** reconcile #57 → #60 → #66 → #73 and #79 before any competing store refactor. Do not mechanically replace ignored results; classify persistence/apply/rollback side effects first.

### 2. Current exact-head qualification

| PR | Current branch HEAD / code SHA | Evidence and next gate |
|---|---|---|
| #80 | `0779925a6abcdf5900e64699ad1b2927b3097468` | Run `47375805717` 4/4 SUCCESS, including ARM64 package |
| #82 | `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` | Run `47379867917`: ShellCheck PASS, Frontend in progress; Rust/ARM64 pending |
| #84 | `4bd6a88800eab6c7be5c60465a629decd08e1d06` | Run `47373433526` 4/4 SUCCESS; artifact `15860744410` source/payload hashes verified |
| #87 | HEAD `b96cf3b3e44d007c86165b565decec04cefb0553`; code `f7126d4e477d8b9b3a4144d2d621ebf139cbdede` | Run `47377349206`: Rust, Frontend, ShellCheck, tests and cross-target checks PASS; ARM64 package in progress |
| #88 | HEAD `a5d8cda3aa373a8b1377f3f687f0c84d67998b74`; code `be0806f76c434576d679410b9c79049443d9c3a1` | Run `47379344906`: ShellCheck/Frontend PASS; ARMv6/ARMv7 package in progress |
| #89 | HEAD `08b966b03d1ca13d2c2b8bd17ba826ded7b11953`; code `ca21a24c09196ede72d53d7764a8164112cf3372` | Run `47376023912` 4/4 SUCCESS including ARM64; old #48 base still requires reconciliation |
| #90 | `96d2a1b8278ccd7d6e1b9954e1d0cad0d3c8f6a4` | Run `47381539881`: ShellCheck/Frontend PASS; Rust/Full/Light in progress. Review blocker fixed: route projection now uses `RouterStoreData::empty_base()` and its test uses the same side-effect-free base; exact-head CI pending |
| #91 | `d38745b49600e9b88c718caaaae4d6425ba86c6a` | Run `47380505668`: ShellCheck PASS; Frontend/Rust setup in progress. The `empty_base()` correction is included but not yet qualified on this head |
| #92 | HEAD `dbb48c7f25dc290c02b697f5f6ba6328df010a99`; code `bfa5038b6ea8a29cf37fe69e84d954e99a8f59f7` | Run `47376015091` 4/4 SUCCESS including ARM64; old #48 base still requires reconciliation |
| #93 | `9283f9a19860dbc0642f0d511814c88f07eb48b2` | Run `47378354695`: Frontend/ShellCheck and Rust checks PASS; ARMv6/ARMv7 package in progress |
| #95 | HEAD `5b84c2fded32477e29064376ed56e193a50ce4c9`; code `50452c48c26e2d2c3639e6d8e97269e3693c66be` | Run `47380474142`: Frontend/ShellCheck PASS; Rust unit tests in progress; prior rustfmt import-order failure fixed |
| #96 | `86c532508fc7eefaace3cc9289c55b8fada20e86` | Run `47381610217`: ShellCheck PASS; Frontend in progress; Rust checks not yet reported. Also replaces two remaining AI Doctor full LiveTelemetry clones with borrowed read guards |

**Правило:** generated PO/POT commits могут менять HEAD без изменения продуктового кода. Всегда записывать code SHA отдельно от branch HEAD. PASS отдельного PR не квалифицирует combined head. Новые ветки не создавать до согласования #48/#82/#84 DAG.
## P1 — архитектура и производительность

1. **Сокращение копирований и блокировок (#90/#91/#96).** #90 убирает повторные JSON tree copies, заимствует MCP params, сокращает read-lock lifetime и теперь строит route projection через side-effect-free `RouterStoreData::empty_base()`; #91 сужает AdGuard/Smart Detect snapshots; #96 сужает LiveTelemetry для Telegram/AI Doctor и заменяет два оставшихся полных LiveTelemetry clones в read-only AI Doctor tools на borrowed guards. Это structural improvements, не измеренный speedup. После согласования баз выполнить same-device workload benchmark: p50/p95 latency, CPU, peak RSS, одинаковые Core binary/config/edition/warm-up/window.
2. **UBUS CLI (#93).** Вынесено около 3.6k строк из `ubus_bridge.rs` в четыре private modules. Это упрощает навигацию, но не ускоряет runtime. Заменить `use super::*` на минимальные явные imports, проверить command-output parity и Full/Light builds.
3. **URI compiler (#95).** Dispatcher (~1,028 строк) вынесен в `config_gen/proxy_uri.rs`; текущая версия использует явный список imports и сохраняет публичный `parse_proxy_uri` через re-export. Protocol decoders пока остаются в parent. Code SHA `50452c48c26e2d2c3639e6d8e97269e3693c66be` проходит CI run `47380474142` (Frontend/ShellCheck PASS; Rust in progress). Следующий шаг — отдельные protocol-family modules с golden tests, только после квалификации #87 и согласования #48.
4. **WDTT/CSQTT (#87).** Сохранять explicit imports и byte-oriented CSQTT key scan; тестировать concatenated keys, UTF-8 byte offsets, version prefixes и literal `v=` values. Не объединять со старым #48 base.
5. **Telegram observer follow-up (#96).** В `observe_and_notify_events` остаётся полный `RouterStoreData` clone. Сначала описать точные reads: language, Telegram flags, WAN failover, subscription status/cache counts, parental quota, Smart Detect count, active section tags, outbound selection and TLS certificate paths. Затем typed projection + output-parity tests; не держать lock во время Core requests/notifications.
6. **Альтернативы — только через PoC и измерения.**
   - OpenWrt `ipkg-build` / `apk mkpkg` — только archive assembly; сохранить staging, scripts, metadata, ABI и payload verification до доказанной эквивалентности.
   - Rust MCP SDK `rmcp` 3.12.1 — проверить feature graph, adapter к существующему Tokio HTTP host, conformance, cross-target, binary size и RAM; Tower service не drop-in replacement.
   - `uhttpd-mod-ubus` — только OpenWrt adapter; не заменяет REST/MCP и Entware targets.
   - Hyper/Axum и `regex-lite` — только после fuzzing, compatibility и resource benchmarks.

## P2 — очистка

- Подтверждённые удаления: #80 — сгенерированный устаревший LMO; #82 — неиспользуемый README divider SVG и старый SFTP `.env.example`.
- В текущем cleanup audit дополнительных безопасных orphan-файлов не найдено. Не удалять PO/POT mirrors, документационные screenshots, Full/Light assets, тесты, fixtures, package hooks, manifests, Cargo.lock и platform files.
- Каждое удаление должно иметь exact-tree audit: references, generators, tests, build/package inputs, install/uninstall scripts и runtime consumers. Никаких bulk deletes.

## Критерии завершения

- Full/Light Rust tests, rustfmt, Clippy, pure-Rust audit, musl/cross-target checks.
- Frontend tests/build, locale sync, ShellCheck, package-builder and service-hook tests.
- Exact-head ARMv6/ARMv7 и ARM64 package qualification; независимая проверка APK/IPK payload SHA-256, modes и metadata.
- Regression tests для REST/UBUS/MCP, generated Core JSON, URI parsing, checked transactions, backup/rollback и recovery.
- Read-only router provenance/RAM/flash checks до любого deployment decision.
- Численный performance claim — только по воспроизводимому same-device benchmark.

## Safety boundary

Не выполнять merge, release, install, production deployment, router configuration changes, service interruption или Tachyon Core changes без отдельного разрешения. Не удалять файлы без доказательств. Не создавать новые параллельные ветки до согласования перечисленных стеков.
