#!/bin/sh
# Fixed TorrServer controls behind the existing, authenticated Tachyon panel.
set -eu
umask 077

state=/etc/tachyon/torrserver-manager
binary=/usr/bin/torrserver
service=/etc/init.d/torrserver
data=/opt/torrserver
silo_data=/opt/torrserver-silo
version_file=/etc/tachyon/torrserver-version
panel='http://192.168.2.1:1680'
manager=/usr/libexec/tachyon-torrserver-manager
releases='https://api.github.com/repos/YouROK/TorrServer/releases?per_page=24'
asset=TorrServer-linux-arm64

valid_version() {
    case "$1" in ''|*[!A-Za-z0-9.]*) return 1 ;; esac
    test "${#1}" -le 30 && printf '%s\n' "$1" | grep -Eq '^(MatriX|Silo)\.[0-9]+(\.[0-9]+)?$'
}

valid_firmware_revision() {
    printf '%s\n' "$1" | grep -Eq '^r[0-9]+-[0-9a-f]{7,40}$'
}

firmware_queue() {
    mkdir -p "$work"
    exec 8>"$work/queue.lock"
    flock -xn 8 && (flock -xn 7) 7>"$work/lock" || return 1
    case "$(cat "$work/status" 2>/dev/null || :)" in
        checking|queued|preparing|flashing) return 1 ;;
    esac
}

running_version() {
    if detected=$(curl --noproxy '*' -fsS --max-time 2 http://127.0.0.1:8090/echo 2>/dev/null); then
        detected=${detected#TorrServer }
        if valid_version "$detected"; then printf '%s\n' "$detected"; return 0; fi
    fi
    curl --noproxy '*' -fsS --max-time 2 -o /dev/null http://192.168.2.1:8090/api/system/ping 2>/dev/null || return 1
    for p in $(pidof torrserver); do
        [ "$(readlink "/proc/$p/exe")" = "$binary" ] || continue
        detected=$(timeout 5 "/proc/$p/exe" --version 2>/dev/null) || continue
        detected=${detected%% *}
        case "$detected" in Silo.*) valid_version "$detected" && { printf '%s\n' "$detected"; return 0; } ;; esac
    done
    return 1
}

# Adapt the 1.8.8 TorrServer Direct status contract to RC5's existing rule.
# The standby gateway belongs to the service cgroup even when MatriX is asleep.
direct_status() (
    enabled=$(jsonfilter -i /etc/tachyon/tachyon.json -e '@.settings.torrserver_direct_enabled' 2>/dev/null || :)
    case "$enabled" in true|1) enabled=true;; false|0) enabled=false;; *) enabled=null;; esac
    available=false
    rule=null
    parent=/sys/fs/cgroup/services/torrserver
    if [ -d "$parent" ]; then
        files=$(find "$parent" -name cgroup.procs -type f 2>/dev/null) || files=
        members=0
        dedicated=true
        for file in $files; do
            pids=$(cat "$file" 2>/dev/null) || { dedicated=false; break; }
            for pid in $pids; do
                case "$pid" in ''|*[!0-9]*) dedicated=false;break;; esac
                exe=$(readlink "/proc/$pid/exe" 2>/dev/null || :)
                case "$exe" in /usr/bin/torrserver|/usr/libexec/torrserver-on-demand) ;; *) dedicated=false;break;; esac
                if ! grep -Eq '^0::/services/torrserver(/|$)' "/proc/$pid/cgroup" 2>/dev/null; then dedicated=false;break;fi
                members=$((members+1))
            done
            [ "$dedicated" = true ] || break
        done
        if [ "$dedicated" = true ] && [ "$members" -gt 0 ]; then available=true;fi
        if rules=$(nft -a list chain inet TachyonTable mangle_output 2>/dev/null); then
            rule=false
            match=$(printf '%s\n' "$rules" | grep -F 'comment "tachyon-torrserver-direct"' || :)
            id=$(ls -di "$parent" | awk '{print $1}')
            case "$id" in ''|*[!0-9]*) id=INVALID;; esac
            pattern='^[[:space:]]*ip daddr != 198\.18\.0\.0/15 socket cgroupv2 level 2 ("services/torrserver"|'"$id"') meta mark set 0x40000000 counter packets [0-9]+ bytes [0-9]+ return comment "tachyon-torrserver-direct" # handle [0-9]+$'
            if [ "$(printf '%s\n' "$match" | grep -c .)" = 1 ] && printf '%s\n' "$match" | grep -Eq "$pattern";then rule=true;fi
        fi
    fi
    direct_active=null
    if [ "$enabled" = false ] || [ "$available" = false ] || [ "$rule" = false ];then direct_active=false
    elif [ "$enabled" = true ] && [ "$available" = true ] && [ "$rule" = true ];then direct_active=true;fi
    printf '{"enabled":%s,"available":%s,"active":%s,"rule_present":%s}' "$enabled" "$available" "$direct_active" "$rule"
)

save_job() {
    printf '{"phase":"%s","version":"%s"}\n' "$1" "$2" > "$state/job.new"
    mv -f "$state/job.new" "$state/job.json"
}

refresh_catalog() {
    now=$(date +%s)
    stamp=$(sed -n '1p' "$state/catalog-v2" 2>/dev/null || :)
    case "$stamp" in
        ''|*[!0-9]*) stamp=0 ;;
    esac
    if [ "$stamp" -le "$now" ] && [ "$((now - stamp))" -lt "${1:-900}" ]; then return 0; fi

    (
        flock -n 8 || exit 1
        tmp=$(mktemp "$state/catalog.XXXXXX")
        trap 'rm -f "$tmp" "$tmp.download"' EXIT
        curl --noproxy '*' --proto '=https' -fsS --max-time 10 --max-filesize 2000000 \
            -H 'Accept: application/vnd.github+json' -o "$tmp.download" "$releases" || exit 1
        printf '%s\n' "$now" > "$tmp"
        ucode - "$tmp.download" <<'UCODE' >> "$tmp" || exit 1
let fs = require('fs'), entries = json(fs.readfile(ARGV[0])), count = 0;
if (type(entries) != 'array') die('invalid releases response');
for (let r in entries) {
    if (r.draft || r.prerelease || !match(r.tag_name, /^(MatriX|Silo)\.[0-9]+(\.[0-9]+)?$/)) continue;
    for (let a in r.assets ?? []) {
        if (a.name != 'TorrServer-linux-arm64' || type(a.digest) != 'string' || !match(a.digest, /^sha256:[a-f0-9]{64}$/) ||
            type(a.size) != 'int' || a.size < 8000000 || a.size > 100000000) continue;
        let published = substr(r.published_at ?? '', 0, 10);
        if (!match(published, /^[0-9]{4}-[0-9]{2}-[0-9]{2}$/)) published = '-';
        printf('%s %s %d %s\n', r.tag_name, substr(a.digest, 7), a.size, published);
        count++;
    }
}
if (!count) die('no verified TorrServer releases found');
UCODE
        mv -f "$tmp" "$state/catalog-v2"
    ) 8>"$state/catalog.lock" || test -s "$state/catalog-v2"
}

wait_for_version() {
    for attempt in 1 2 3 4 5 6 7 8 9 10; do
        current=$(running_version) || current=
        if [ -n "$current" ] && { [ -z "$1" ] || [ "$current" = "$1" ]; }; then
            if curl --noproxy '*' -fsS --max-time 2 http://127.0.0.1:8090/__tachyon_local_status 2>/dev/null |
                jsonfilter -e '@.sleeping' | grep -Exq 'true|false'; then
                curl --noproxy '*' -fsS -o /dev/null --max-time 16 http://127.0.0.1:8090/ || return 1
                [ "$(curl --noproxy '*' -fsS --max-time 3 http://127.0.0.1:18090/echo)" = "$current" ] || return 1
            fi
            return 0
        fi
        sleep 1
    done
    return 1
}

worker() {
    target=$1 digest=$2 bytes=$3
    valid_version "$target" || exit 1
    printf '%s\n' "$digest" | grep -Eq '^[a-f0-9]{64}$'
    printf '%s\n' "$bytes" | grep -Eq '^[0-9]{8,9}$'
    test "$(uname -m)" = aarch64
    test -x "$binary" && test ! -L "$binary" && test -x "$service"
    target_data=$data
    case "$target" in Silo.*) target_data=$silo_data ;; esac
    test ! -L "$target_data"
    had_data=false
    if [ -d "$target_data" ]; then had_data=true; fi

    scratch=$(mktemp -d /tmp/torrserver-release.XXXXXX)
    stage= backup= stopped=false swapped=false completed=false
    old=$(running_version) || old=
    cleanup() {
        if [ "$completed" = false ]; then
            result=failed
            if [ "$stopped" = true ]; then
                if [ "$swapped" = true ]; then
                    "$service" stop >/dev/null 2>&1 || :
                    result=restored
                    if ! mv -f "$backup/torrserver" "$binary"; then result=recovery_required; fi
                    if [ -d "$target_data" ] && ! mv "$target_data" "$backup/failed-data"; then
                        result=recovery_required
                    fi
                    if [ "$had_data" = true ] && ! cp -a "$backup/data" "$target_data"; then
                        result=recovery_required
                    fi
                else
                    result=restored
                fi
                if ! "$service" start >/dev/null 2>&1 || ! wait_for_version "$old"; then
                    result=recovery_required
                fi
            fi
            save_job "$result" "$target"
        fi
        if [ -n "$stage" ]; then rm -f "$stage"; fi
        rm -rf "$scratch"
    }
    trap cleanup EXIT
    trap 'exit 1' HUP INT TERM

    required=$((bytes / 1024 + 16384))
    test "$(df -Pk /tmp | awk 'NR==2{print $4}')" -gt "$required"
    test "$(df -Pk /usr/bin | awk 'NR==2{print $4}')" -gt "$required"
    if [ "$had_data" = true ]; then test "$(du -sk "$target_data" | awk '{print $1}')" -lt 16384; fi
    save_job downloading "$target"
    curl --noproxy '*' --proto '=https' --proto-redir '=https' --max-redirs 5 -fLsS \
        --connect-timeout 10 --max-time 160 --max-filesize "$bytes" -o "$scratch/asset" \
        "https://github.com/YouROK/TorrServer/releases/download/$target/$asset"
    test "$(wc -c < "$scratch/asset")" -eq "$bytes"
    printf '%s  %s\n' "$digest" "$scratch/asset" | sha256sum -c >/dev/null

    stage=$(mktemp /usr/bin/.torrserver-release.XXXXXX)
    cp "$scratch/asset" "$stage"
    chmod 755 "$stage"
    reported=$(timeout 10 "$stage" --version 2>/dev/null)
    reported=${reported#TorrServer }
    test "${reported%% *}" = "$target"
    backup=$(mktemp -d "$state/rollback.XXXXXX")
    ln "$binary" "$backup/torrserver" || cp -p "$binary" "$backup/torrserver"
    printf '%s\n' "$old" > "$backup/version"

    save_job restarting "$target"
    "$service" stop
    stopped=true
    if [ "$had_data" = true ]; then cp -a "$target_data" "$backup/data"; fi
    mv -f "$stage" "$binary"
    swapped=true
    "$service" start
    wait_for_version "$target"
    printf '%s\n' "$target" > "$version_file.new"
    mv -f "$version_file.new" "$version_file"
    completed=true
    save_job done "$target"

    previous=$(cat "$state/previous" 2>/dev/null || :)
    printf '%s\n' "$backup" > "$state/previous.new"
    mv -f "$state/previous.new" "$state/previous"
    if [ "$previous" != "$backup" ] &&
        printf '%s\n' "$previous" | grep -Eq '^/etc/tachyon/torrserver-manager/rollback\.[A-Za-z0-9]{6}$'; then
        rm -rf "$previous"
    fi
}

if [ -z "${REQUEST_METHOD:-}${GATEWAY_INTERFACE:-}" ] && [ "${1:-}" = --worker ]; then
    shift
    flock -n 9
    worker "$@"
    exit 0
fi

if [ "${HTTP_ORIGIN:-}" != "$panel" ]; then
    printf 'Status: 403 Forbidden\r\nContent-Type: application/json\r\n\r\n{"error":"origin"}\n'
    exit 0
fi
printf 'Access-Control-Allow-Origin: %s\r\nAccess-Control-Allow-Credentials: true\r\nVary: Origin\r\n' "$panel"
respond() { printf 'Status: %s\r\nContent-Type: application/json\r\nCache-Control: no-store\r\n\r\n%s\n' "$1" "$2"; }
if [ "${REQUEST_METHOD:-}" = OPTIONS ]; then
    printf 'Status: 204 No Content\r\nAccess-Control-Allow-Methods: GET, POST\r\nAccess-Control-Allow-Headers: Content-Type\r\n\r\n'
    exit 0
fi

session=$(printf '%s' "${HTTP_COOKIE:-}" | tr ';' '\n' | sed -n 's/^[[:space:]]*tachyon_session=//p' | head -1)
if ! printf '%s\n' "$session" | grep -Eq '^[A-Za-z0-9_-]{24,192}$' ||
    [ "$(jsonfilter -i /etc/tachyon/tachyon.json -e '@.settings.panel_auth_enabled')" != true ] ||
    [ "$(curl --noproxy '*' -sS --max-time 2 -o /dev/null -w '%{http_code}' http://127.0.0.1:1680/api/components/status)" != 401 ] ||
    ! printf 'cookie = "tachyon_session=%s"\n' "$session" | curl --noproxy '*' -fsS \
      --max-time 4 --config - -o /dev/null http://127.0.0.1:1680/api/components/status; then
    respond '401 Unauthorized' '{"error":"login"}'
    exit 0
fi

case "${REQUEST_METHOD:-}:${QUERY_STRING:-}" in
    GET:action=status)
        if current=$(running_version); then
            running=true
        else
            running=false
            current=$(cat "$version_file" 2>/dev/null || :)
        fi
        valid_version "$current" || current=
        sleeping=$(curl --noproxy '*' -fsS --max-time 2 http://127.0.0.1:8090/__tachyon_local_status 2>/dev/null |
            jsonfilter -e '@.sleeping' || :)
        case "$sleeping" in
            true|false) ;;
            *) case "$current:$running" in Silo.*:true) sleeping=false;; *) sleeping=null;; esac;;
        esac
        direct=$(direct_status) || direct='{"enabled":null,"available":null,"active":null,"rule_present":null}'
        busy=false
        if ! (flock -n 9) 9>"$state/install.lock"; then busy=true; fi
        job=$(cat "$state/job.json" 2>/dev/null || printf '{}')
        respond '200 OK' "{\"version\":\"$current\",\"running\":$running,\"sleeping\":$sleeping,\"busy\":$busy,\"job\":$job,\"direct\":$direct}"
        ;;
    GET:action=releases|GET:action=releases\&refresh=1)
        age=900
        if [ "$QUERY_STRING" = 'action=releases&refresh=1' ]; then age=30; fi
        if ! refresh_catalog "$age"; then respond '503 Service Unavailable' '{"error":"catalog"}'; exit 0; fi
        list=$(sed '1d' "$state/catalog-v2" | awk 'BEGIN{printf "["} {printf "%s\"%s\"",sep,$1;sep=","} END{printf "]"}')
        dates=$(sed '1d' "$state/catalog-v2" | awk 'BEGIN{printf "{"} NF==4 && $4!="-" {printf "%s\"%s\":\"%s\"",sep,$1,$4;sep=","} END{printf "}"}')
        respond '200 OK' "{\"versions\":$list,\"dates\":$dates}"
        ;;
    GET:action=firmware-status)
        firmware=/etc/tachyon-local-release
        work=/tmp/tachyon-openwrt-upgrade
        phase=$(cat "$work/status" 2>/dev/null || :)
        case "$phase" in checking|check_failed|queued|preparing|flashing|failed) ;; *) phase=idle ;; esac
        installed=$(ubus call system board | jsonfilter -e '@.release.revision')
        candidate=$(cat "$work/candidate" 2>/dev/null || :)
        prepared=$(cat "$work/image.revision" 2>/dev/null || :)
        valid_firmware_revision "$installed" || installed=
        valid_firmware_revision "$candidate" || candidate=
        if [ ! -s "$work/firmware.bin" ] || ! valid_firmware_revision "$prepared"; then prepared=; fi
        enabled=false
        if [ -f "$firmware/ready" ] &&
            [ "$(sha256sum /usr/bin/tachyon | cut -d ' ' -f 1)" = "$(cat "$firmware/patched.sha")" ] &&
            [ "$(sha256sum /usr/bin/tachyon-core | cut -d ' ' -f 1)" = "$(cat "$firmware/core.sha")" ]; then enabled=true; fi
        respond '200 OK' "{\"enabled\":$enabled,\"phase\":\"$phase\",\"installed\":\"$installed\",\"candidate\":\"$candidate\",\"prepared\":\"$prepared\"}"
        ;;
    POST:action=firmware-check)
        firmware=/etc/tachyon-local-release
        work=/tmp/tachyon-openwrt-upgrade
        if [ ! -f "$firmware/ready" ] || [ "${CONTENT_TYPE:-}" != application/json ] ||
            [ "${CONTENT_LENGTH:-}" != 16 ] || [ "$(head -c 16)" != '{"refresh":true}' ]; then
            respond '409 Conflict' '{"error":"firmware_preflight"}'
            exit 0
        fi
        if ! firmware_queue; then respond '409 Conflict' '{"error":"busy"}'; exit 0; fi
        printf 'checking\n' >"$work/status"
        env -i PATH=/usr/sbin:/usr/bin:/sbin:/bin /usr/bin/setsid "$firmware/upgrade.sh" --catalog \
            </dev/null >"$work/check.log" 2>&1 8>&- &
        respond '202 Accepted' '{"ok":true}'
        ;;
    POST:action=firmware-upgrade)
        firmware=/etc/tachyon-local-release
        work=/tmp/tachyon-openwrt-upgrade
        if [ ! -f "$firmware/ready" ] || [ "${CONTENT_TYPE:-}" != application/json ] ||
            ! printf '%s\n' "${CONTENT_LENGTH:-}" | grep -Eq '^[0-9]{1,3}$' || [ "$CONTENT_LENGTH" -gt 128 ]; then
            respond '409 Conflict' '{"error":"firmware_preflight"}'
            exit 0
        fi
        revision=$(ucode -e 'let f=require("fs"), d=json(f.readfile("/dev/stdin")); if(d?.confirm===true&&type(d.revision)=="string")print(d.revision);' 2>/dev/null) || revision=
        if ! valid_firmware_revision "$revision" || [ "$revision" != "$(cat "$work/candidate" 2>/dev/null || :)" ]; then
            respond '409 Conflict' '{"error":"firmware_revision"}'
            exit 0
        fi
        if ! firmware_queue; then respond '409 Conflict' '{"error":"busy"}'; exit 0; fi
        printf 'queued\n' >"$work/status"
        env -i PATH=/usr/sbin:/usr/bin:/sbin:/bin /usr/bin/setsid "$firmware/upgrade.sh" --upgrade "$revision" \
            </dev/null >"$work/upgrade.log" 2>&1 8>&- &
        respond '202 Accepted' '{"ok":true}'
        ;;
    POST:action=install)
        case "${CONTENT_TYPE:-}" in
            application/json|application/json\;*) ;;
            *) respond '415 Unsupported Media Type' '{"error":"content_type"}'; exit 0 ;;
        esac
        if ! printf '%s\n' "${CONTENT_LENGTH:-}" | grep -Eq '^[0-9]{1,3}$' || [ "$CONTENT_LENGTH" -gt 256 ]; then
            respond '400 Bad Request' '{"error":"request_size"}'; exit 0
        fi
        target=$(ucode -e 'let f=require("fs"), d=json(f.readfile("/dev/stdin")); if(type(d.version)=="string") print(d.version);' 2>/dev/null) || target=
        if ! valid_version "$target"; then respond '400 Bad Request' '{"error":"version"}'; exit 0; fi
        current=$(running_version) || current=
        if [ -z "$current" ]; then
            current=$(cat "$version_file" 2>/dev/null || :)
        fi
        if ! valid_version "$current"; then respond '409 Conflict' '{"error":"version_unknown"}'; exit 0; fi
        if ! refresh_catalog; then respond '503 Service Unavailable' '{"error":"catalog"}'; exit 0; fi
        entry=$(awk -v tag="$target" '$1==tag{print $2, $3;exit}' "$state/catalog-v2")
        if [ -z "$entry" ]; then respond '404 Not Found' '{"error":"release"}'; exit 0; fi
        read -r digest bytes <<EOF
$entry
EOF
        exec 9>"$state/install.lock"
        if ! flock -n 9; then respond '409 Conflict' '{"error":"busy"}'; exit 0; fi
        save_job queued "$target"
        env -i PATH=/usr/sbin:/usr/bin:/sbin:/bin /usr/bin/setsid "$manager" --worker "$target" "$digest" "$bytes" \
            </dev/null >/dev/null 2>&1 &
        respond '202 Accepted' '{"ok":true}'
        ;;
    *) respond '405 Method Not Allowed' '{"error":"method"}' ;;
esac
