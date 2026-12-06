# Локальные расширения Tachyon с роутера

**Статус: импорт исходников для аудита; не включено в пакет и не предназначено для установки.**

Снимок получен с OpenWrt `netcraze,nc-1012`, target `mediatek/filogic`, revision `r38526-9a290a36d8` 2026-12-04. SHA256 каждого файла приведён в `ROUTER-SOURCE-MANIFEST.txt`.

## Что перенесено

- `ui/`: исходники TorrServer/OpenWrt карточек, launcher, system overview и LuCI menu link.
- `catalog/`: board-keyed каталог сборок OpenWrt. Он содержит только подтверждённую запись для текущего board/target; отсутствие другой записи не означает совместимость.
- Архив `reference/` сохранён в [исходном снимке Git](https://github.com/Joka-kun/tachyon/tree/8902bb3e51350f11107d47da24e9086e2fe02248/openwrt/router-local/reference). Legacy APK hook, сгенерированные settings/menu assets, TorrServer CGI/backend и init script удалены из рабочего дерева: это исторические доказательства, а не пакетные исходники. SHA256 в манифесте относятся к исходному снимку.

В текущем upstream `main.js` сохраняется version anchor и контейнер Updates, но legacy dashboard projection и notification-counter anchors из hook v9 отсутствуют. Hook может добавить extension и обновить Updates cards, однако dashboard projection и quickbar notification integration требуют отдельного port. Hook v9 также содержит дополнительный UI-патч native Core version picker; этот код не включать в новый installer.

Backend `tachyon-torrserver-manager` содержит firmware update actions и жёстко заданный адрес `192.168.2.1`; `torrserver.init` также содержит router-specific адрес. Поэтому backend/init/hook сохранены только в историческом снимке Git и не добавляются в APK/IPK. Сначала требуется отделить TorrServer manager от firmware lifecycle, убрать адресные/архитектурные предположения и протестировать firmware gates на mock fixtures.

## Настройки видимости

В исходнике `fe-app-tachyon/src/views/settings.ts` внесено точечное изменение массива `ALL_COMPONENTS`; generated LuCI `settings.js` формируется frontend CI: четыре независимых переключателя `tachyon`, `tachyon_core`, `torrserver`, `openwrt`; каждый имеет `defaultVisible:true` и `fixed:false`. Это управляет только видимостью UI. Оно не запускает/останавливает Core и не меняет его бинарник или конфигурацию.

## Что намеренно не импортировано

- `/etc/tachyon-local-release/upgrade.sh` и `restore.sh`: отдельный sysupgrade/restore lifecycle, включая операции с Core APK/config.
- `/etc/tachyon-local-ui/maintenance.sh` и local-maintenance service: router-specific cgroup/nftables/AWG maintenance.
- `/etc/sysupgrade.conf` и `required-files`: host-specific preserve lists с путями к network/firewall/DHCP/authorized_keys и сторонним Home Lab helpers.
- TorrServer и `torrserver-on-demand` binaries: бинарные артефакты не переносятся в исходный репозиторий.

## Ограничения

Этот PR не меняет package builder, APK/IPK payload, install hooks или router. Не запускает sysupgrade, не перезапускает Tachyon и не меняет Tachyon Core. Следующий этап — портировать extension на текущие LuCI modules, отделить firmware backend и добавить изолированные тесты до включения файлов в APK.
