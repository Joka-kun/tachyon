# Архитектурная карта UBUS Bridge

Дата аудита: 2026-12-04  
База анализа: qualification base `qualification/product-upstream-20261204`, consolidated PR #39 и его exit-country follow-up.

## Назначение

`ubus_bridge.rs` — адаптер между HTTP/LuCI API, UBUS/UCI-совместимым интерфейсом, CLI и внутренними сервисами Tachyon. Это не отдельный runtime и не самостоятельный сервис. Декомпозиция должна оставаться внутри одного Rust-бинарника и сохранять публичные точки входа через фасад `ubus_bridge`.

На момент аудита исходный файл содержал около 23,5 тыс. строк вместе с тестами. Проблема — не только размер, а сосредоточение нескольких независимых доменов и их вспомогательных кэшей в одном модуле.

## Внешние точки интеграции

### Из `api.rs`

- LuCI/UI: `serve_login_page`, `serve_luci_shell`, `resolve_static_asset`, `translations_etag`, `serve_translations_js`, `TACHYON_FAVICON_SVG`.
- UBUS: `handle_ubus_post`.
- UCI HTTP actions: `handle_uci_http_action`.
- CGI: `handle_cgi_direct`.
- Status и exit-country: `build_status_json`, `get_exit_country`.
- Conntrack: `filter_core_connections_for_state`, `read_filtered_conntrack_for_state`.
- Cache/state synchronization: `sync_from_store_to_json_and_cache`, `sync_section_cache`, `get_json_sections_snapshot`, `set_json_sections_snapshot`, `sync_telegram_section_to_json`.

### Из `main.rs`

- Daemon lifecycle: `mark_daemon_mode`.
- Runtime/CLI dispatch и синхронизация store/cache.
- Launcher installation/synchronization.

### Из других внутренних модулей

- `store.rs` и `api.rs` используют синхронизацию JSON sections и metadata cache.
- `api.rs` обращается к bridge для UCI/config lifecycle, diagnostics, telemetry и status.

Эти точки нужно сохранять через re-export до тех пор, пока отдельный API migration не будет обоснован и протестирован.

## Функциональная карта исходного файла

| Домен | Содержимое | Целевая граница |
|---|---|---|
| UI и static assets | Login page, LuCI shell, subview sanitization, translations, asset lookup, favicon | `ui.rs` |
| UBUS RPC и файловый bridge | JSON-RPC dispatch, forwarding allowlists, file list/stat/read/write/remove/exec | `rpc.rs` + `files.rs` |
| CLI и rulesets | CLI help/dispatch, fast paths, command execution, ruleset fetch/validation | `cli.rs` + `rulesets.rs` |
| Status и platform payloads | Status JSON, capabilities, platform/system snapshots | `status.rs` |
| Exit-country | Active exit-node, Clash probe, Cloudflare/IPWhois fallback, cache | `exit_country.rs` |
| Clash API | Proxy/group selection, switch history, latency and proxy requests | `clash.rs` |
| Metadata/subscriptions | Section/source metadata, metadata caches, subscription jobs | `metadata.rs` |
| Telemetry | Device traffic, connections, failover/balancer and tag display | `telemetry.rs` |
| Firewall/DNS diagnostics | nft/fw4/uci parsing, inbound checks, DNS parsing and probes | `network_diagnostics.rs` |
| Conntrack/infrastructure | Infra endpoint discovery, connection filtering and conntrack parsing | `conntrack.rs` |
| UCI persistence | Snapshot, rollback, section sync, UCI parse and apply | `uci.rs` |
| CGI/service probes | Direct CGI helpers, route/service targets, HTTP/SOCKS probe | `service_probes.rs` |
| DNS/outbound/leak probes | DNS benchmark, outbound URL probes, leak-check aggregation | `probes.rs` |

Целевая карта — ориентир, а не требование создать все файлы сразу. Объединять модули можно, если реальная связность показывает, что граница будет искусственной.

## Выполнено

### Exit-country extraction — follow-up to PR #39

- Вынесен workflow определения страны выхода в `src/ubus_bridge/exit_country.rs`.
- Сохранён фасадный путь `ubus_bridge::get_exit_country`.
- Не изменены HTTP route `GET /api/exit-country`, JSON-ответ, порядок Clash/Cloudflare/IPWhois fallback и правила кэширования.
- Существующие regression tests остались в родительском test module; внутренние helper items доступны родителю только в рамках текущей архитектуры/test build.
- Единственная заметная внутренняя связь с большим bridge — общий Clash group resolver; URL component encoding использует существующий helper из store. Не создавать дубликаты этих функций.

## Порядок дальнейшей декомпозиции

1. UI/static assets и translations — небольшой изолированный блок с небольшим количеством внешних зависимостей.
2. UBUS JSON-RPC и file operations — сохранить allowlists и все проверки безопасности как единый регрессионный контур.
3. CLI/rulesets — отделить dispatch от извлечения/валидации rulesets.
4. Clash API и metadata — разделить запросы к Core, кэширование и форматирование ответов.
5. Telemetry/conntrack и firewall/DNS diagnostics — разделять по источнику данных и контракту, а не по произвольным диапазонам строк.
6. UCI persistence — выделять только после фиксации порядка lock acquisition и тестов rollback/sync.

## Правила безопасного переноса

- Не менять JSON-RPC, UBUS, HTTP, CLI, UCI и frontend payload contracts.
- Сначала перемещать существующую реализацию, не переписывать алгоритмы одновременно с переносом.
- Сохранять внешние функции в `ubus_bridge` через узкие re-export.
- Переносить тесты вместе с доменом только тогда, когда это не требует искусственно расширять видимость; до этого допустим test-only import.
- Не добавлять crates, framework, dependency-injection контейнеры, новые сервисы или runtime-процессы.
- Не дублировать helpers; общие функции выделять отдельно только при наличии нескольких реальных потребителей.
- Для каждой границы: diff review, fmt, clippy, unit tests (full/light), MIPS32 compatibility, cross-target, package checks.
- Не менять Tachyon Core, router runtime, DNS, WireGuard или настройки роутера в рамках модульного переноса.


### UI/static assets extraction — follow-up to PR #45

- Перенесены login page, LuCI shell, subview validation, embedded PO translation fallback, ETag, MIME lookup и static asset resolution в `src/ubus_bridge/ui.rs`.
- В `ubus_bridge.rs` сохранён фасадный API через re-export: `serve_login_page`, `serve_luci_shell`, `translations_etag`, `serve_translations_js`, `resolve_static_asset`, `TACHYON_FAVICON_SVG`.
- Subview sanitization и static-root resolver оставлены приватными; их регрессионные тесты перемещены внутрь `ui.rs`, shell contract tests остаются в родительском модуле.
- Перемещены translation `OnceLock` caches вместе с их единственным потребителем; общий `file_mtime_ns` не дублируется.
- HTTP routes и все JSON/HTML/ETag/MIME/static-root behavior не переписывались; тесты разделены по владельцу: UI helpers в `ui.rs`, внешний shell contract — в родительском test module.
- Изменение структурное: без новых зависимостей, сервисов, процессов, runtime behavior или Tachyon Core/router изменений. Требуются Full/Light Rust tests, fmt, Clippy и cross-target CI.


Implementation note: UI submodule owns its translation caches and root-scoped asset resolver; the parent bridge exposes only the pre-existing entry points. Tests for path sanitization and static-root traversal stay with the UI owner, while HTTP shell contract tests remain at the bridge boundary. This extraction intentionally does not split UBUS RPC, UCI persistence or CLI dispatch.
