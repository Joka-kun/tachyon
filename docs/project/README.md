# Инженерная документация Tachyon Fork

Этот каталог — целевой канонический источник инженерной документации форка `Joka-kun/tachyon`. Миграция проходит в [PR #42](https://github.com/Joka-kun/tachyon/pull/42); после его принятия эти файлы заменят Library-копии как рабочий источник.

## Документы

- [ROADMAP.md](ROADMAP.md) — приоритеты, этапы, зависимости, критерии завершения и следующие действия.
- [PROJECT_STATUS.md](PROJECT_STATUS.md) — подтверждённое состояние upstream, веток, PR, CI и ограничений.
- [ENGINEERING_NOTES.md](ENGINEERING_NOTES.md) — технические аудиты, архитектурные решения, инварианты, риски и планы тестирования.

## Правила ведения

1. После каждого продолжения проекта обновлять `ROADMAP.md` и `PROJECT_STATUS.md`.
2. Обновлять `ENGINEERING_NOTES.md` при появлении нового source-backed аудита, архитектурного решения или реализации.
3. Фиксировать точные branch names, полные commit SHA, PR, CI run IDs и результаты.
4. Разделять подтверждённое, ожидающее проверки и предположения. Старый CI PASS не переносить на новый commit.
5. Upstream mirror `2.0` держать чистым; продуктовые изменения проводить через qualification branches и PR.
6. Не выполнять merge, product promotion, release, deployment и изменения роутера/Tachyon Core без отдельного разрешения.
7. Не сохранять в документации API keys, credentials, tunnel secrets и чувствительные данные конфигурации роутера.

## Источник истины

После принятия PR #42 именно эти файлы в GitHub являются рабочей версией. До слияния рабочая версия находится в ветке `docs/project-source-of-truth-20261204`; Library-копии сохранены без дальнейших обновлений. Существующие копии в ChatGPT Library `/VPN/Tachyon/` сохранены как архивный снимок миграции и не должны обновляться параллельно.


## Documentation migration PR #42 — 2026-12-04

- PR: https://github.com/Joka-kun/tachyon/pull/42
- Branch: `docs/project-source-of-truth-20261204`
- Head at checkpoint: `54bb9fcb5bbc23832b2681cab6b700c88e7bbf73`
- Base: `qualification/product-upstream-20261204` at `3820165767c77011d4fcd39957b8ed8322f09f80`.
- Diff: 5 files, +1,388 / 0 deletions: 4 new files under `docs/project/` and root `README.md` links.
- GitHub reports PR open, not merged, not Draft, mergeable=true. No runtime or router files changed.
- Do not merge automatically; merge remains a separate approval gate.
