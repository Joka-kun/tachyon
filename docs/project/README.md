# Инженерная документация Tachyon Fork

Этот каталог — целевой канонический источник инженерной документации форка `Joka-kun/tachyon`. Миграция проходит в [PR #156](https://github.com/Joka-kun/tachyon/pull/156); до его принятия рабочая версия находится в ветке `docs/project-source-of-truth-20261204`.

## Документы

- [ARCHITECTURE.md](ARCHITECTURE.md) — фактическая архитектура, границы модулей, связность и целевая схема.
- [ROADMAP.md](ROADMAP.md) — компактный актуальный план, приоритеты, зависимости и критерии завершения.
- [PROJECT_STATUS.md](PROJECT_STATUS.md) — текущие ветки, PR, точные SHA, CI и блокеры.
- [ENGINEERING_NOTES.md](ENGINEERING_NOTES.md) — исходные аудиты, технические доказательства, решения и исторические детали.
- [CLEANUP_AUDIT.md](CLEANUP_AUDIT.md) — доказательства использования файлов и обоснование удалений/сохранения.

## Правила ведения

1. После каждого продолжения проекта обновлять `ROADMAP.md` и `PROJECT_STATUS.md`.
2. `ROADMAP.md` — план следующих работ, а не журнал каждого действия.
3. `PROJECT_STATUS.md` — один актуальный снимок состояния; не дублировать в нём историю запросов.
4. Обновлять `ENGINEERING_NOTES.md` при новом source-backed аудите, архитектурном решении или реализации.
5. Обновлять `CLEANUP_AUDIT.md` при изменении доказательств использования или удалении файлов.
6. Фиксировать точные branch names, полные commit SHA, PR, CI run IDs и результаты. Не переносить PASS со старого commit на новый.
7. Upstream mirror `2.0` держать чистым; продуктовые изменения проводить через qualification branches и PR.
8. Не выполнять merge, product promotion, release, deployment и изменения роутера/Tachyon Core без отдельного разрешения.
9. Не сохранять API keys, credentials, tunnel secrets и чувствительные данные конфигурации роутера.

## Источник истины

После принятия PR #156 эти файлы в GitHub становятся рабочей версией. До слияния рабочая версия находится в ветке `docs/project-source-of-truth-20261204`. Копии в ChatGPT Library `/VPN/Tachyon/` являются архивным снимком и не должны обновляться параллельно.

## Documentation source-of-truth PR #156

- PR: https://github.com/Joka-kun/tachyon/pull/156
- Branch: `docs/project-source-of-truth-architecture-stack-r3-20261205`
- Base: `qualification/product-upstream-architecture-stack-20261204` at `8f6c6e22f408745c3ffd23ccc5820f031f6d0590`
- Scope: canonical engineering documentation and root README references; no runtime changes or file deletions.
- Draft until the parent stack is qualified; merge remains a separate approval gate.
