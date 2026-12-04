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

- **Cleanup stack #80 → #82.** #80 head: `0779925a6abcdf5900e64699ad1b2927b3097468`. #82 head: `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d`, base точно совпадает с #80 head. На #82 ShellCheck PASS, Frontend ещё выполняется; полного exact-head Rust/ARM64 результата пока нет.
- **Performance stack #90 / #91 / #96.** Все три PR основаны на прежнем cleanup head `6fc20c3019956927bb369460edb88ce31cc999f1`, тогда как #82 уже продвинут до `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d`. Сначала согласовать base, затем выполнить combined exact-head CI.
- **CLI stack #93.** PR #93 основан на #84 (`4bd6a88800eab6c7be5c60465a629decd08e1d06`). Не объединять его с #90 механически: оба направления меняют UBUS/API границы, нужен проверенный combined head.
- **URI stack #48 → #87 → #95; HTTP #92.** Текущий #48 head — `2f6194e9fb687caed05e97c09a578e4256c9219a`, но #87 и #92 всё ещё основаны на старом #48 head `474badac6ce8da9f2d997a36170398a32a27931a`. GitHub отмечает #87 и #92 как not mergeable; обновить базу/разрешить расхождение до дальнейшего продвижения. #95 построен поверх #87 и ждёт согласования родителя.
- **#94 не продвигать:** его geo extraction дублирует #39/#89; использовать одну оптимизированную реализацию из существующего стека.
- **Транзакции:** сначала согласовать #57 → #60 → #66 → #73 и #79. Не создавать конкурирующий store/transaction engine и не заменять ignored results массово без классификации side effects.

### 2. Точные CI-гейты и текущие блокеры

| PR | Текущий HEAD | Состояние проверок | Следующее действие |
|---|---|---|---|
| #82 cleanup | `1ef66bb38cd6847f5d98247240bb1d80b5b2b68d` | Run `47379867917`: Frontend/ShellCheck SUCCESS; Rust musl cross-target in progress; package pending | Дождаться exact-head CI |
| #90 JSON/MCP/route snapshots | `2e8e91fb11b7ed91929ca5c924dd4f3a7c834b6a` | Run `47380386891`: Frontend/ShellCheck SUCCESS; Rust Clippy in progress. Route snapshot still calls side-effectful `RouterStoreData::default()` | Replace projection tail with `RouterStoreData::empty_base()`, add no-seed regression, then exact-head CI |
| #91 AdGuard/Smart Detect | `d38745b49600e9b88c718caaaae4d6425ba86c6a` | Previous HEAD `d8b39d2` passed 4/4; current `empty_base()` correction is in run `47380505668` (Frontend/ShellCheck SUCCESS; Rust setup in progress) | Add no-seed regression and rerun exact-head; then reconcile on current cleanup stack |
| #93 UBUS CLI modules | `9283f9a19860dbc0642f0d511814c88f07eb48b2` | Frontend/ShellCheck PASS; Rust job in progress | Проверить Full/Light, CLI output parity и imports |
| #96 Telegram/AI Doctor snapshots | `a64f2fcb034f0a68f93c8d4c642b97455a2` | Frontend/ShellCheck PASS; Rust job in progress | Дождаться Full/Light и package gates |
| #87 WDTT/CSQTT | branch HEAD `b96cf3b3e44d007c86165b565decec04cefb0553` (generated locale child) | Code SHA `f7126d4e477d8b9b3a4144d2d621ebf139cbdede`; run `47377349206`: Rust/Frontend/ShellCheck pass, ARM64 package in progress. Base still stale/not mergeable | Finish package, reconcile on current #48, rerun combined CI |
| #92 incremental HTTP scan | branch HEAD `dbb48c7f25dc290c02b697f5f6ba6328df010a99` (generated locale child) | Code SHA `bfa5038b6ea8a29cf37fe69e84d954e99a8f59f7`; run `47376015091` passed 4/4 including qualified ARM64 package; base still stale | Reconcile on current #48 and rerun combined CI |
| #95 URI dispatcher | `d2debc8c86b5c4fc8fb516b4cab2e22397989a03` | Check runs отсутствуют; parent #87 не квалифицирован | Не продвигать до #87 |
| #94 geo duplicate | `57e0c0a52968476b40d9986d0d59144378c87a49` | Дублирует #39/#89 | Закрыть/снять с продвижения после сверки стека |
| #42 docs | live head смотреть в PR | Open, не merged; документационные изменения | Обновлять только эту docs-ветку |

**Правило:** PASS родителя или соседнего PR не квалифицирует combined head. Автоматические locale/format commits могут менять HEAD и отменять предыдущие workflow runs. Перед каждым продвижением фиксировать exact code SHA, exact branch HEAD и соответствующий CI run.

## P1 — архитектура и производительность

1. **Сокращение копирований и блокировок.** #90 уменьшает JSON clones, redaction allocations и read-lock lifetime; #91/#96 сужают worker/telemetry snapshots. Это structural improvements, а не измеренный speedup. Запрещено использовать `RouterStoreData::default()` для проекций: он импортирует legacy-файлы, может seed-ить defaults и запускает миграции. #91 исправлен через `empty_base()` в `d38745b`; #90 ещё должен заменить конструктор и добавить тест, что пустой вход не порождает seeded sections. После стабилизации веток выполнить одинаковый workload benchmark на одном устройстве: p50/p95 latency, CPU, peak RSS, одинаковые Core binary/config/edition/warm-up/window.
2. **UBUS CLI.** #93 выносит около 3.6k строк из `ubus_bridge.rs` в четыре private submodules. Каждый модуль пока использует `use super::*`; это скрытая зависимость от родителя. Заменить wildcard на минимальные явные imports, сохранить command dispatch/result parity и Full/Light builds. Не считать файловое разделение runtime-оптимизацией.
   - **AI Doctor follow-up (#96).** Помимо нового узкого v4 snapshot, в execute_readonly_tool остаются два полных LiveTelemetry clone: fallback get_core_health читает 4 поля, get_config_diff — 3. После текущего exact-head CI решить, включать ли это в #96 или вынести в небольшой follow-up; source review comment #96 ID 7418113287. Не менять JSON contract.
3. **URI compiler.** #95 выносит около 1,028 строк dispatcher в `config_gen/proxy_uri.rs`, но `config_gen.rs` остаётся крупным монолитом (~1.37 MB / 36,139 lines на просмотренной ветке). Dispatcher использует `use super::*`, а protocol decoders остаются в parent. Сначала явные imports; затем переносить отдельные protocol families небольшими PR с golden tests и сохранением совместимого `parse_proxy_uri` entry point.
4. **WDTT/CSQTT.** #87 уже показывает более узкую модель модуля с явными imports и тестами сканера CSQTT. Сначала устранить drift базы и получить exact-head CI.
5. **Альтернативы.** Проверять готовые решения как PoC, а не внедрять по популярности:
   - OpenWrt `ipkg-build` / `apk mkpkg` — только для archive assembly; сохранить staging, scripts, metadata, ABI и payload verification до доказанной эквивалентности.
   - Rust MCP SDK `rmcp` 3.12.1 — проверить feature graph, adapter к существующему Tokio HTTP host, conformance, cross-target, binary size и RAM; не считать Tower service drop-in replacement.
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
