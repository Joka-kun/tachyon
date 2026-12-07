# Fork Tachyon — Worker Cycle 2
**Дата контрольной точки:** 2026-12-05 12:15 UTC  
**Координатор:** Role 01 — Chief Coordinator  
**Репозиторий:** https://github.com/Joka-kun/tachyon  
**Upstream:** https://github.com/Dushnilin/tachyon

## Общие правила цикла

Продолжайте прежние Task ID: FT-20261205-02 … FT-20261205-16. Это следующий этап, а не новые независимые задачи.

Базовая архитектурная ветка: qualification/product-upstream-architecture-stack-20261204  
Базовый SHA: e3a85107fab63ae4a9b634c5e530ef191bdbb419

Обязательные ограничения:
- Не использовать Beads. GitHub Issues не включены; проектный реестр — существующие Markdown-документы.
- Не выполнять merge, auto-merge, force-push, rebase, удаление веток, закрытие PR, release promotion или deployment.
- Не менять Tachyon Core, работающий роутер, его конфигурацию, DNS, WireGuard, маршрутизацию и работающие службы.
- Не создавать второй PR для уже существующей задачи.
- Перед работой заново проверить HEAD SHA, base SHA, PR state, CI и фактический diff.
- Если ветка diverged или PR не mergeable, не пытаться самостоятельно чинить историю: подготовить диагностику/patch proposal и остановиться.
- Не объявлять PASS без доказательства на exact HEAD SHA.
- Все выводы и результаты отправлять Role 01.

### Owner-authorized cleanup exception — 2026-12-06

Владелец репозитория отдельно разрешил Role 01 (координатору) сокращать дублирующие PR и ветки. Это узкое исключение к общему запрету на cleanup и не передаёт такие полномочия worker-ролям.

- Только Role 01 может закрыть PR или удалить ветку после переноса всех уникальных production changes и тестов в один канонический PR.
- Перед закрытием проверить exact HEAD/base SHA, CI, unique commits, а также отсутствие открытых PR, использующих ветку как head или base.
- В закрываемом PR оставить комментарий с причиной, ссылкой на канонический PR и перечнем перенесённых изменений.
- Не трогать default/protected/backup branches, ветки активных PR и ветки с неперенесёнными уникальными изменениями.
- Workers по-прежнему не удаляют ветки, не закрывают PR, не выполняют merge/rebase/force-push/release/deployment.
- Это исключение не разрешает интеграцию кода или изменение работающего роутера.

### Coordinator status update — 2026-12-06

Этот блок актуальнее исторических SHA/CI snapshots ниже; перед каждым действием роли всё равно обязаны проверить live GitHub HEAD/base и CI.

**Канонические кандидаты / активная квалификация**
- #253 — HEAD `c3a1c3320e9dd0fa0aec3022025aca3db9e617db`: UCI/mirror serialization, canonical lite-mode mirror publication, Clash selector persistence и четыре новых lock-order regression tests; Frontend/ShellCheck PASS, Rust qualification выполняется.
- #273 — HEAD `29b442be2e426cc2c508669be7d6ecebd5756f19`: narrow network snapshots, feature-matrix tests и `fix_dnsmasq` snapshot; 4/4 checks PASS, включая Qualified ARM64 package.
- #257 — HEAD `0a9001c601d528e36d5e89113b9b4dc6bab91b0d`: publisher test получил изолированный mirror baseline, CLI regression разделён на version/unknown-method и futures pinned; Frontend/ShellCheck выполняются, Rust qualification ещё не завершена.
- #286 — HEAD `88f4793743e6474957dc41ec95d74a73319c02e4`: единственный оставленный кандидат Store writer gate; formatting, snapshot future pinning и subscription due fixture исправлены; Frontend/ShellCheck PASS, Rust qualification выполняется. Не интегрировать до полного PASS.
- #279 — HEAD `f4957b6cfe35afc604c3d0bde362131ac02cde6c`: 4/4 checks PASS.
- #289 — HEAD `c8f872ef7142979c596181c4188aa7e77b8c1801`: detached selector mirror publisher; Frontend/ShellCheck PASS, Rust qualification выполняется.

**Закрытые как перенесённые / дублирующие**
- #284 → #253: selector persistence helper и четыре UCI/mirror gate tests перенесены.
- #290 → #286: `src/store.rs` и `src/transaction.rs` совпадали по blob SHA; #286 оставлен как кандидат с более широкими tests.
- #291 → #273: network projection test, `fix_dnsmasq` projection и engineering note перенесены.

**Остальные действия**
- #208 закрыт как superseded: полезное упрощение `set_lite_mode` перенесено в #253; legacy `language` alias synchronization сохранён намеренно, а внешний повторный UCI lock не перенесён из-за риска deadlock.
- #293 — отдельный Draft cleanup PR для удаления неиспользуемого `tmp_msg.txt` и точного ignore-паттерна.
- Tachyon Core, router runtime и deployment не затрагивались.

---

## ROLE 02 — PRODUCT ANALYST
**TASK_ID:** FT-20261205-02  
**Режим:** READ-ONLY

**База:** qualification/product-upstream-architecture-stack-20261204 @ e3a85107fab63ae4a9b634c5e530ef191bdbb419  
**PR context:** https://github.com/Joka-kun/tachyon/pull/119

### Следующий шаг

Продолжи продуктовый аудит, но теперь закрой конкретный P0: смешение Google AI и Google Services в миграции и wizard.

1. Проследи реальные import, migration, wizard, policy-generation и runtime paths.
2. Зафиксируй, какие домены/правила относятся к Google AI и какие — к обычным Google Services.
3. Проверь, где именно они объединяются и какое пользовательское поведение из-за этого меняется.
4. Подготовь source-to-runtime matrix: source field → migration → generated rule → routing policy → expected behavior.
5. Сформулируй отдельные acceptance tests для Google AI через proxy и обычных Google Services через DIRECT.
6. Проверь Full/Light parity и backward compatibility.
7. Не предлагай сетевое восстановление: пользователь подтвердил, что Google работает.

**Deliverable:** точные файлы/строки, воспроизводимый сценарий, требования, acceptance criteria, P0/P1 backlog и рекомендация по минимальному исправлению.

**Запрет:** не менять код, не создавать ветку/PR.

---

## ROLE 03 — RESEARCH & TECHNOLOGY ENGINEER
**TASK_ID:** FT-20261205-03  
**Режим:** READ-ONLY / RESEARCH

**PR #229:** https://github.com/Joka-kun/tachyon/pull/229  
Branch: qualification/product-upstream-deflate-miniz-oxide-parent214-20261205  
HEAD: 01d0fe0e301306a6010e060c04eb0b73fd1581d4

**PR #214:** https://github.com/Joka-kun/tachyon/pull/214  
HEAD: 2ed66c988967d89e7d799a2414b78b202365cafb

### Следующий шаг

Углуби сравнение двух bounded DEFLATE реализаций. Предварительная рекомендация — #229 / miniz_oxide 0.9.1; это ещё не окончательное архитектурное решение.

1. Подтверди exact-HEAD CI #229: все 4 check jobs должны быть PASS.
2. Проверь прямые и транзитивные лицензии, notices и условия распространения.
3. Проверь реальные лимиты decoded output, memory growth, malformed/truncated input и error propagation.
4. Подготовь differential test corpus для сравнения #214 и #229.
5. Определи доступные ARMv6/ARMv7/MIPS проверки и что реально можно выполнить без целевого оборудования.
6. Измеряй peak memory и latency только воспроизводимым методом; при отсутствии оборудования подготовь benchmark protocol, не выдумывай цифры.
7. Сравни стоимость поддержки собственного декодера с готовой библиотекой.

**Deliverable:** ADR recommendation #214 vs #229, license evidence, boundedness proof/test plan, target compatibility matrix и оставшиеся риски.

**Запрет:** не менять код и не создавать PR.

---

## ROLE 04 — SYSTEM ARCHITECT
**TASK_ID:** FT-20261205-04  
**Режим:** READ-ONLY / ADR

### Следующий шаг

Подготовь окончательный архитектурный ADR для единого Store / UCI / JSON / Mirror writer protocol.

Исследуй:
- #180: https://github.com/Joka-kun/tachyon/pull/180 — HEAD a36063fcea12627366df3932f1f93a584b39b939
- #253: https://github.com/Joka-kun/tachyon/pull/253 — HEAD 9d96089b171d99f2bec262aa2b033b6deb29d611
- #257: https://github.com/Joka-kun/tachyon/pull/257 — HEAD e8105b6c2e3624a47c9116348355d04683d1a274
- #284: https://github.com/Joka-kun/tachyon/pull/284 — HEAD 2ac9be72fa9debfa4946aa74dc58decb53f5de6b
- #286: https://github.com/Joka-kun/tachyon/pull/286 — HEAD e69f8b152b4d32de4f3393f0d60c0600a96c93ae
- #289: https://github.com/Joka-kun/tachyon/pull/289 — HEAD 3cb48e4de868cd2e9d182dfa9e5ea0fd428296bb
- #290: https://github.com/Joka-kun/tachyon/pull/290 — HEAD 3fa9ab857a877cd7ecb56880194bdd9395d0f46a
- #291: https://github.com/Joka-kun/tachyon/pull/291 — HEAD 965762f17a8f00ee46102e89141b1bb0f04ca3b2
- Alternative network projection #273: https://github.com/Joka-kun/tachyon/pull/273 — HEAD 3d33199f21a647263e74209abf2ba2c94ed7c787

Фактические Git-сравнения выявили:
- #257 находится на 61 коммит впереди #180, без отставания.
- #253 diverged относительно #180: 24 ahead / 1 behind.
- #286 diverged относительно текущей ветки #257: 6 ahead / 4 behind.
- #289 diverged относительно текущей ветки #257: 6 ahead / 3 behind.
- #290 и #291 diverged относительно ветки #289.
- #284 diverged относительно своей закрытой родительской ветки.

Также CI:
- #253 exact HEAD: все 4 checks PASS.
- #257: Rust test compilation FAIL, E0308 в subscription helper.
- #286: rustfmt FAIL.
- #289: unit-test stack overflow.
- #290/#291: Clippy FAIL на let_underscore_future.
- #273: все 4 checks PASS, включая ARM64 package qualification.

### Deliverable

1. Один ADR с выбранным lock order и ownership model.
2. Dependency DAG с точными base/head SHA.
3. Таблица: keep / superseded / blocked / needs patch.
4. Обоснование, какие writer gate и publisher варианты не должны сосуществовать.
5. План последовательной интеграции и тестов.
6. Явно укажи, какие ветки diverged и почему их нельзя просто объединить.

**Запрет:** не менять код, не rebase, не merge, не закрывать PR.

---

## ROLE 05 — BACKEND / DOMAIN ENGINEER
**TASK_ID:** FT-20261205-05  
**Режим:** IMPLEMENTATION — только существующий PR #279

PR: https://github.com/Joka-kun/tachyon/pull/279  
Branch: qualification/product-upstream-subscription-refresh-plan-parent275-20261205  
HEAD: e27044b9f59e92f35d95f4babf8ef3903ba37c81  
Base SHA: 794ec571499015246145497febeb107cc945982e

### Следующий шаг

Clippy fix уже находится в PR, но exact-HEAD CI run 47514375811 завершился FAIL.

Rust job: 840 passed / 1 failed. Единственная ошибка:
core_mgr::core_mgr_tests::subscription_due_respects_interval_and_empty_cache_retry  
src/core_mgr.rs:9170  
assertion failed: subscription_source_is_due(&src, 0, 1_900)

1. Воспроизведи тест на exact HEAD.
2. Проверь семантику due interval, empty-cache retry, timestamps и test fixture.
3. Сравни поведение с базовой веткой, чтобы отделить регрессию от существовавшего дефекта.
4. Исправь только причину сбоя, не ослабляя assertion и не меняя production semantics ради PASS.
5. Сохрани three-way merge concurrent user edits, no-op refresh без лишнего Store revision/commit и StoreDataWriteGuard на production mutation path.
6. Запусти fmt, Full/Light Clippy и Full/Light unit tests.
7. Обнови только существующий PR #279.

**Deliverable:** новый HEAD SHA, изменённые файлы, причина тестового сбоя, тесты и exact CI URL.

**Запрет:** не менять #257/#289, не создавать новый PR, не rebase и не merge.

---

## ROLE 06 — FRONTEND / CLIENT ENGINEER
**TASK_ID:** FT-20261205-06  
**Режим:** IMPLEMENTATION — только существующий PR #269

PR: https://github.com/Joka-kun/tachyon/pull/269  
Branch: qualification/product-upstream-locale-mirror-generated-20261205  
HEAD: 9b4fb549d4125e3ead15260e1546ca24d1c8d1bf  
Base: e3a85107fab63ae4a9b634c5e530ef191bdbb419

### Следующий шаг

PR удаляет дублирующие LuCI PO/POT зеркала и делает FE locale catalogs каноническими. В diff 8 файлов, +22 / -37124. На exact HEAD GitHub API пока не показывает ни одного check run.

1. Проверь, что 15 русских переводов действительно внесены в canonical source, а не только в generated output.
2. Подтверди, что build генерирует оба LuCI PO/POT mirror файла.
3. Проверь clean checkout → frontend build → locale sync → diff cleanliness.
4. Проверь, что удаление tracked mirror catalogs не ломает LuCI packaging, source archive и downstream build.
5. Проверь locale tests, Full/Light builds, TypeScript, ESLint, Vitest.
6. Выясни, почему для exact HEAD 9b4fb549d4125e3ead15260e1546ca24d1c8d1bf нет GitHub Actions runs.
7. Если проблема в workflow filters, подготовь минимальный patch proposal; не создавай искусственный пустой commit только ради запуска CI.
8. Продолжай только существующий PR #269.

**Deliverable:** exact-head CI evidence, generated-file verification, translation coverage, build/package evidence и новый SHA, если потребовалась реальная правка.

**Запрет:** не менять backend, API, package workflow вне необходимого locale scope; не создавать второй PR.

---

## ROLE 07 — API & INTEGRATION ENGINEER
**TASK_ID:** FT-20261205-07  
**Режим:** READ-ONLY CONTRACT AUDIT

PR context:
- https://github.com/Joka-kun/tachyon/pull/237
- https://github.com/Joka-kun/tachyon/pull/119

### Следующий шаг

Переведи предыдущий аудит в доказуемый API defect register.

Проверь и локализуй:
1. REST route-explain: query parameter игнорируется.
2. Quick-fix: небезопасное значение по умолчанию.
3. OpenAPI: неполное описание контрактов.
4. MCP: validation и error mapping gaps.
5. Full/Light: несовпадающие Core response contracts.
6. CLI: drift между documented и implemented methods.

Для каждой проблемы:
- точный файл и строки;
- endpoint/method;
- входной пример;
- фактический ответ;
- ожидаемый ответ;
- severity;
- backward compatibility impact;
- regression test proposal.

Отдельно проверь, не перекрывает ли #237 существующие API изменения и как его тестовый stack overflow влияет на квалификацию.

**Deliverable:** API contract matrix, P1/P2 defect list и минимальный patch plan с приоритетами.

**Запрет:** не менять код и не создавать PR. Не дублировать работу Role 11 по воспроизведению CI.

---

## ROLE 08 — DATA / UCI ENGINEER
**TASK_ID:** FT-20261205-08  
**Режим:** DIAGNOSIS FIRST — существующий PR #289

PR: https://github.com/Joka-kun/tachyon/pull/289  
Branch: qualification/product-upstream-selector-mirror-schedule-parent257-r2-20261205  
HEAD: 3cb48e4de868cd2e9d182dfa9e5ea0fd428296bb

### Следующий шаг

Предыдущий Clippy fix для detached Tokio task уже есть. Новый CI run 47513925355 завершился FAIL: stack overflow в тесте
ubus_bridge::tests::execute_tachyon_cli_normalizes_hyphens_and_rejects_unknown_methods.

Также branch diverged относительно текущей publisher base: 6 ahead / 3 behind; PR mergeable=false.

1. Не делай rebase и не обновляй base.
2. Воспроизведи stack overflow на exact HEAD.
3. Определи, является ли сбой регрессией #289, конфликтом глобального test state или исходным дефектом базовой линии.
4. Проверь detached publication semantics: task действительно должна быть detached; drop должен быть явным; lock lifetime и cancellation guarantees не должны ухудшиться.
5. Проверь все selector mutation call sites: публикация только после фактического изменения Store.
6. Сверь lock order с архитектурной моделью UCI → mirror → Store.
7. Если ошибка относится к #289, подготовь минимальное исправление в виде patch proposal. Если не относится — предоставь доказательство и точку передачи владельцу.
8. Из-за diverged history останови push до решения Role 01.

**Deliverable:** воспроизведение, regression classification, patch proposal, exact SHA и CI evidence.

**Запрет:** не менять #257/#290/#291, не rebase, не force-push, не merge.

---

## ROLE 09 — DEVOPS / BUILD ENGINEER
**TASK_ID:** FT-20261205-09  
**Режим:** READ-ONLY QUALIFICATION FOLLOW-UP

Базовый candidate: e3a85107fab63ae4a9b634c5e530ef191bdbb419  
Успешный network projection candidate #273: 3d33199f21a647263e74209abf2ba2c94ed7c787

### Следующий шаг

Первичный packaging audit завершён. Закрой оставшиеся пробелы доказательств:

1. MIPS32 exact-SHA build/provenance: подтвердить toolchain, compile result и binary SHA.
2. Docker end-to-end package test: clean build, install в disposable container, file/payload checks, uninstall/rollback.
3. Сопоставить CI artifact commit SHA, package metadata и embedded binary.
4. Проверить Full/Light package identity и отсутствие смешения артефактов.
5. Проверить, что release workflow не может опубликовать непроверенный или не соответствующий SHA артефакт.
6. Отдельно укажи, что ARM64 qualification #273 прошла, но это не доказывает MIPS32.

**Deliverable:** MIPS32 evidence, Docker E2E log, artifact provenance matrix и release-gate recommendations.

**Запрет:** не менять workflow, не выпускать пакеты, не устанавливать на роутер и не делать deployment.

---

## ROLE 10 — SECURITY ENGINEER
**TASK_ID:** FT-20261205-10  
**Режим:** READ-ONLY SECURITY AUDIT

База: e3a85107fab63ae4a9b634c5e530ef191bdbb419  
Существующие security PR для контекста: #55, #56, #59, #63, #64, #76.

### Следующий шаг

Преобразуй предыдущие SEC-01…SEC-14 в проверяемый security register.

1. Установи точные file:line для каждой находки.
2. Раздели подтверждённые дефекты, потенциальные риски и недоказанные гипотезы.
3. Приоритизируй Critical/High/Medium/Low с объяснением attack preconditions.
4. Проверь default credentials, installer/Core TLS/checksum, API memory limits, IPC token exposure, MCP authorization, mirror integrity, CI token scope, UBUS filesystem enumeration, redaction, listener/HTTP transport и password hashing.
5. Для каждой находки предложи безопасный regression test.
6. Dynamic validation выполнять только в disposable isolated environment; никаких атак на роутер или production Core.
7. Укажи, что требует Role 07 API contract, Role 09 package provenance и Role 12 resource limits.

**Deliverable:** security findings register, threat scenarios, evidence, minimal mitigations и test plan.

**Запрет:** не менять код, secrets, repository settings и production systems.

---

## ROLE 11 — QA / TEST AUTOMATION
**TASK_ID:** FT-20261205-11  
**Режим:** READ-ONLY INDEPENDENT QUALIFICATION

### Следующий шаг

Собери новую матрицу на exact current HEAD и классифицируй сбои как regression / pre-existing / infrastructure / branch divergence.

Обязательные кандидаты:
- #237 HEAD 025d0a8ae96cc73d60fa37925ca900ad672877d3 — stack overflow в API tests.
- #253 HEAD 9d96089b171d99f2bec262aa2b033b6deb29d611 — все 4 checks PASS.
- #257 HEAD e8105b6c2e3624a47c9116348355d04683d1a274 — E0308 при тестовой компиляции.
- #269 HEAD 9b4fb549d4125e3ead15260e1546ca24d1c8d1bf — check runs отсутствуют.
- #273 HEAD 3d33199f21a647263e74209abf2ba2c94ed7c787 — все 4 checks PASS.
- #279 HEAD e27044b9f59e92f35d95f4babf8ef3903ba37c81 — 840 passed / 1 failed: subscription_due_respects_interval_and_empty_cache_retry.
- #286 HEAD e69f8b152b4d32de4f3393f0d60c0600a96c93ae — rustfmt failure.
- #289 HEAD 3cb48e4de868cd2e9d182dfa9e5ea0fd428296bb — stack overflow.
- #290 HEAD 3fa9ab857a877cd7ecb56880194bdd9395d0f46a — let_underscore_future.
- #291 HEAD 965762f17a8f00ee46102e89141b1bb0f04ca3b2 — let_underscore_future.
- #229 HEAD 01d0fe0e301306a6010e060c04eb0b73fd1581d4 — все 4 checks PASS.

1. Воспроизведи #279 failing test на base и head.
2. Воспроизведи #289 stack overflow на base и head.
3. Для #237 проверь stack overflow отдельно от изменённых API tests.
4. Для #257 классифицируй E0308 и покажи минимальную причину.
5. Для #286/#290/#291 подтверди exact failing lint/format.
6. Подтверди PASS #273/#229/#253 на указанных SHA.
7. Для #269 зафиксируй отсутствие CI, не подменяй его локальными тестами.

**Deliverable:** PR × SHA × CI job × test result × regression classification × evidence.

**Запрет:** не исправлять код, не менять ветки, не увеличивать RUST_MIN_STACK для сокрытия дефекта.

---

## ROLE 12 — PERFORMANCE / RELIABILITY
**TASK_ID:** FT-20261205-12  
**Режим:** READ-ONLY BENCHMARK

PR #273: https://github.com/Joka-kun/tachyon/pull/273  
HEAD: 3d33199f21a647263e74209abf2ba2c94ed7c787  
PR #291: https://github.com/Joka-kun/tachyon/pull/291  
HEAD: 965762f17a8f00ee46102e89141b1bb0f04ca3b2

### Следующий шаг

Сравни narrow network projection с полной копией Store.

1. Используй #273 как прошедший CI кандидат.
2. Сравни его с исходной реализацией на одном и том же dataset и hardware.
3. Измерь latency, allocations, peak RSS, CPU и lock hold time.
4. Проверь, что projection содержит все поля, читаемые net_stack/net_stack_iptables и kill-switch paths.
5. Проверь, что mutation candidates и Core config compilation не переведены на неполный snapshot.
6. #291 сейчас основан на diverged #289 и имеет Clippy failure; не пытайся его интегрировать.
7. Определи, даёт ли #291 самостоятельную ценность сверх #273 или это дублирующая реализация.
8. Не заявляй ускорение без воспроизводимого A/B benchmark.

**Deliverable:** benchmark report, методика, сырые результаты, completeness proof и рекомендация по одному canonical projection.

**Запрет:** не менять код, не менять сетевую конфигурацию, не трогать Core.

---

## ROLE 13 — DOCUMENTATION / DEVELOPER EXPERIENCE
**TASK_ID:** FT-20261205-13  
**Режим:** DOCS PATCH PROPOSAL

PR:
- #189: https://github.com/Joka-kun/tachyon/pull/189
- #207: https://github.com/Joka-kun/tachyon/pull/207
- #264: https://github.com/Joka-kun/tachyon/pull/264

### Следующий шаг

Продолжай документационную консолидацию через существующую цепочку #189 → #207.

PR #264 diverged: 20 ahead / 6 behind, mergeable=false. Не делай rebase, force-push или update base.

Подготовь актуализацию:
- docs/project/ROADMAP.md
- docs/project/ENGINEERING_NOTES.md

Не создавай дублирующие PROJECT_STATUS.md, CLEANUP_AUDIT.md или ARCHITECTURE.md: единый актуальный статус и план веди в ROADMAP.md, технические контракты — в ENGINEERING_NOTES.md.

Отрази exact SHA, реальные CI outcomes, #273/#229/#253 PASS, #257/#279/#289/#286/#290/#291 failures, branch divergence, canonical integration decision (пока pending Role 04), отсутствие deployment.

Не объявляй PR готовым только потому, что его документы написаны.

**Deliverable:** точный patch proposal на основе актуального состояния GitHub, список противоречий в документации и безопасный порядок обновления #189/#207.

**Запрет:** не создавать новый PR, не rebase #264, не редактировать upstream docs.

---

## ROLE 14 — GIT / REPOSITORY MANAGER
**TASK_ID:** FT-20261205-14  
**Режим:** READ-ONLY REPOSITORY GOVERNANCE

### Следующий шаг

Заверши полную инвентаризацию репозитория, а не только выборку.

Ранее обнаружено 387 branches, 291 PR и 15 групп веток с одинаковыми HEAD SHA. Перепроверь актуальные цифры с полной пагинацией.

1. Собери полный список веток и PR.
2. Для каждой ветки укажи HEAD SHA, upstream/base, associated PR и unique commits.
3. Найди duplicate HEAD, stale branches и branches без PR.
4. Построй dependency graph для #180/#253/#257/#284/#286/#289/#290/#291.
5. Зафиксируй фактические divergence:
   - #253: 24 ahead / 1 behind относительно #180.
   - #286: 6 ahead / 4 behind относительно текущей publisher base.
   - #289: 6 ahead / 3 behind относительно текущей publisher base.
   - #290: 7 ahead / 3 behind относительно ветки #289.
   - #291: 5 ahead / 2 behind относительно ветки #289.
   - #284: diverged относительно закрытой parent branch.
   - #264: 20 ahead / 6 behind относительно docs base.
6. Проверь branch protection/rulesets и предложи минимальные правила защиты.
7. Подготовь безопасный cleanup plan с точными условиями, но ничего не удаляй.

**Deliverable:** полный CSV/Markdown inventory, dependency graph, duplicate groups, stale list и cleanup proposal.

**Запрет:** не удалять, не закрывать, не переименовывать ветки/PR, не менять repository settings.

---

## ROLE 15 — INDEPENDENT CODE REVIEWER
**TASK_ID:** FT-20261205-15  
**Режим:** READ-ONLY INDEPENDENT REVIEW

### Следующий шаг

Заверши построчное ревью writer protocol. Не ограничивайся предварительным списком замечаний.

Обязательные PR: #180, #253, #257, #284, #286, #289, #290, #291.

Проверь:
- lock ordering и ownership;
- stale snapshot / lost update;
- revision pinning;
- cancellation safety;
- rollback;
- detached task semantics;
- Store writer coverage;
- все production call sites;
- deadlock possibilities;
- regression tests;
- branch divergence и базовые SHA.

Сопоставь review с ADR Role 04, но не подменяй независимое заключение архитектурным выбором.

Отдельно оцени #273 как самостоятельную оптимизацию, не смешивая её с writer gate.

**Deliverable:** по каждому PR — ACCEPT / ACCEPT WITH FIXES / REJECT, findings с file:line, severity, reproduction, required correction. В конце укажи один минимальный набор кандидатов, который имеет смысл квалифицировать.

**Запрет:** не исправлять код, не создавать PR, не выполнять merge.

---

## ROLE 16 — INTEGRATION / ACCEPTANCE ENGINEER
**TASK_ID:** FT-20261205-16  
**Режим:** READ-ONLY ACCEPTANCE GATE

### Следующий шаг

Сформируй acceptance plan для единого продукта, но не запускай интеграцию поверх конфликтующих веток.

Проверенные кандидаты:
- #273 — exact-head CI PASS.
- #229 — exact-head CI PASS.
- #253 — exact-head CI PASS.
- #257 — E0308.
- #279 — 1 unit test FAIL.
- #289 — stack overflow.
- #286 — rustfmt FAIL.
- #290/#291 — Clippy FAIL.
- #269 — no exact-head checks.

1. Раздели acceptance на независимые кандидаты и общий release gate.
2. Определи обязательную последовательность после ADR Role 04.
3. Определи зависимости от QA Role 11, Review Role 15, Build Role 09, Security Role 10.
4. Подготовь критерии clean build, Full/Light, ARM64, MIPS32, OpenWrt/Entware packages, install/upgrade/migration/backup/restore/rollback и REST/MCP/UBUS compatibility.
5. Для каждого критерия укажи точный evidence source и exact SHA.
6. Не считай несколько независимых PASS PR доказательством интегрированной сборки.
7. Не проводить установку на работающем роутере.

**Deliverable:** acceptance matrix, release blockers, dependency gates и чёткое условие, при котором интеграционную квалификацию можно начать.

**Запрет:** не объединять PR, не создавать integration branch, не выполнять deployment.

---

## Обязательный формат отчёта каждого воркера

TASK_ID:  
ROLE:  
STATUS: DONE / BLOCKED / NEEDS REVIEW  
CHECKED_AT_UTC:  

SOURCE_BRANCH:  
SOURCE_SHA:  
BASE_BRANCH:  
BASE_SHA:  

RESULT:  
CHANGED_FILES:  
COMMIT_SHA:  
PR_URL:  

CI_RUNS:  
TESTS:  
FINDINGS:  
REGRESSION_CLASSIFICATION:  
REMAINING_BLOCKERS:  
NEXT_ACTION:  

Каждый статус должен подтверждаться точным SHA и ссылкой на GitHub evidence. Если данных нет — прямо писать NOT VERIFIED.

**Все результаты передавать Role 01. Интеграционное решение принимает только Role 01 после ADR, QA и independent review.**