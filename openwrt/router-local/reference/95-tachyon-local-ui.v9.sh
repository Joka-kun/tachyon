#!/bin/sh
# Reattach the local card to the current panel after APK installs and at boot.
set -eu
case "${1:-}" in
    post-commit|boot|apply) ;;
    *) exit 0 ;;
esac

asset=/www/luci-static/resources/view/tachyon/main.js
extension=/etc/tachyon-local-ui/torrserver.js
backup=/etc/tachyon-local-ui/main.stock.js
marker='/* tachyon-local-torrserver-card:v9 */'
anchor='^var TACHYON_LUCI_APP_VERSION = '
projection='const te=E2(A,W,oe);'
counter='P=()=>{if(!y)return;const B=X.get();const M=qL(B.diagnosticsSystemInfo,B.updatesChecks);'
counter_replacement='P=()=>{if(!y)return;window.tachyonLocalRefreshComponentNotifications=P;const B=X.get();const M=qL(B.diagnosticsSystemInfo,B.updatesChecks).concat(typeof window.tachyonLocalComponentUpdates==="function"?window.tachyonLocalComponentUpdates():[]);'

exec 9>/var/lock/tachyon-local-ui.lock
flock -xn 9 || exit 0
umask 077

patch_luci_menu() (
    menu=$1
    menu_script=/etc/tachyon-local-ui/luci-menu-link.js
    [ -s "$menu" ] && [ ! -L "$menu" ] || exit 0
    grep -Fxq '/* tachyon-local-luci-menu:v1 */' "$menu_script"
    grep -Fq '/* tachyon-local-luci-menu:v1 */' "$menu" && exit 0
    [ "$(grep -Fo 'return baseclass.extend(' "$menu" | wc -l)" -eq 1 ] || exit 0
    staged=$(mktemp "$menu.local.XXXXXX")
    trap 'rm -f "$staged"' EXIT
    cp -p "$menu" "$staged"
    awk -v addition="$menu_script" '
      {
        start=index($0, "return baseclass.extend(")
        if (start > 0) {
          print substr($0,1,start-1)
          while ((getline line < addition) > 0) print line
          close(addition)
          $0=substr($0,start)
        }
        print
      }
    ' "$menu" >"$staged"
    grep -Fxq '/* tachyon-local-luci-menu:v1 */' "$staged"
    mv -f "$staged" "$menu"
)

install_local_view() (
    target=$1 source=$2
    [ -s "$target" ] && [ ! -L "$target" ] && [ -s "$source" ] || exit 0
    cmp -s "$target" "$source" && exit 0
    stage=$(mktemp "$target.local.XXXXXX")
    trap 'rm -f "$stage"' EXIT
    cp -p "$target" "$stage"
    cat "$source" >"$stage"
    mv -f "$stage" "$target"
)

launcher=/www/luci-static/resources/view/tachyon/launcher.js
local_launcher=/etc/tachyon-local-ui/luci-launcher.js
if [ -s "$launcher" ] && [ -s "$local_launcher" ]; then
    patch_luci_menu /www/luci-static/resources/menu-footstrap.js
    patch_luci_menu /www/luci-static/resources/menu-bootstrap.js
    install_local_view "$launcher" "$local_launcher"
fi
install_local_view /www/luci-static/resources/view/status/include/10_system.js /etc/tachyon-local-ui/luci-system-overview.js

[ -s "$asset" ] && [ ! -L "$asset" ] && [ -s "$extension" ] || exit 0
grep -Fq "$marker" "$asset" && exit 0

if ! grep -Fq 'tachyon_updates-components' "$asset" ||
   ! grep -Fq 'tachyon_updates-page__component__header-version' "$asset" ||
   [ "$(grep -c "$anchor" "$asset")" != 1 ] ||
   grep -Fq 'createTorrServerCard' "$asset"; then
    logger -t tachyon-local-ui 'Panel layout is unsupported; kept original asset'
    exit 0
fi
grep -Fxq "$marker" "$extension"

updated=$(mktemp "$asset.local-ui.XXXXXX")
original=$(mktemp "$backup.XXXXXX")
trap 'rm -f "$updated" "$original"' EXIT
trap 'exit 1' HUP INT TERM
cp "$asset" "$original"
if [ -f "$backup" ] && ! cmp -s "$original" "$backup"; then
    mv -f "$backup" "$backup.previous"
fi
cp -p "$asset" "$updated"
replacement='const te=E2(A,window.tachyonLocalProjectDashboardSection(A[".name"],W,r),oe);'
if [ "$(grep -Fo "$projection" "$original" | wc -l)" -ne 1 ]; then
    projection='const de=E2(I,V,oe);'
    replacement='const de=E2(I,window.tachyonLocalProjectDashboardSection(I[".name"],V,r),oe);'
    if [ "$(grep -Fo "$projection" "$original" | wc -l)" -ne 1 ]; then
        logger -t tachyon-local-ui 'Panel projection is incompatible; kept native projection'
        projection=''
    fi
fi
if [ "$(grep -Fo "$counter" "$original" | wc -l)" -ne 1 ]; then
    logger -t tachyon-local-ui 'Panel notification contract is incompatible; kept native count'
    counter=''
fi
# LuCI wraps the bundle in a function whose final return ends execution.
awk -v extension="$extension" -v projection="$projection" -v replacement="$replacement" -v counter="$counter" -v counter_replacement="$counter_replacement" '
  /^var TACHYON_LUCI_APP_VERSION = / {
    while ((getline line < extension) > 0) print line
    close(extension)
  }
  {
    if (projection != "" && (start=index($0, projection)) > 0)
      $0=substr($0, 1, start-1) replacement substr($0, start+length(projection))
    if (counter != "" && (start=index($0, counter)) > 0)
      $0=substr($0, 1, start-1) counter_replacement substr($0, start+length(counter))
    print
  }
' "$original" >"$updated"
patch_native_versions() (
    VPN_UI_PATCH_PATH="$1" ucode - <<'VPN_NATIVE_VERSIONS_UCODE'
let fs=require('fs');
let file=getenv('VPN_UI_PATCH_PATH');
let source=fs.readfile(file);
if(type(source)!="string") die("NATIVE_VERSIONS_READ_HOLD");
let edits=[["var Ua=null;var pa=1;var wr=false;var xr=null;var $a=[];var Ml={};","var Ua=new Map;var Ml={};"],["async function oL(e){if(Ua===e){Ua=null;wr=false;xr=null;Ba();return}Ua=e;pa=1;await Ay(e,1)}async function Ay(e,t){const n=`${e}:${t}`;xr=null;pa=t;if(Ml[n]){$a=Ml[n];wr=false;Ba();return}wr=true;$a=[];Ba();try{const o=await le.componentListReleases(e,5,t);if(Ua!==e||pa!==t){return}if(!o.success){xr=o.error||_(\"No versions found\");$a=[]}else if(!o.data||o.data.length===0){xr=t>1?_(\"No more versions found\"):_(\"No versions found\");$a=[]}else{$a=o.data;Ml[n]=o.data;xr=null}}catch(o){if(Ua!==e||pa!==t){return}xr=_(\"Failed to load versions\");$a=[]}finally{if(Ua===e&&pa===t){wr=false;Ba()}}}","async function oL(e){if(Ua.has(e)){Ua.delete(e);Ba();return}Ua.set(e,{page:1,loading:false,error:null,releases:[],request:0});await Ay(e,1)}async function Ay(e,t){const state=Ua.get(e);if(!state||!Number.isSafeInteger(t)||t<1)return;const request=++state.request;const current=()=>Ua.get(e)===state&&state.request===request;const n=`${e}:${t}`;state.error=null;state.page=t;if(Ml[n]){state.releases=Ml[n];state.loading=false;Ba();return}state.loading=true;state.releases=[];Ba();try{const o=await le.componentListReleases(e,5,t);if(!current())return;if(!o.success){state.error=o.error||_(\"No versions found\");state.releases=[]}else if(!o.data||o.data.length===0){state.error=t>1?_(\"No more versions found\"):_(\"No versions found\");state.releases=[]}else{state.releases=o.data;Ml[n]=o.data;state.error=null}}catch(o){if(!current())return;state.error=_(\"Failed to load versions\");state.releases=[]}finally{if(current()){state.loading=false;Ba()}}}"],["async function Ey(e,t){Ua=null;Ba();","async function Ey(e,t){Ua.delete(e);Ba();"],["function rL(e){const t=E(\"div\",{class:\"tachyon-version-picker\"});const n=E(\"input\",{type:\"text\",class:\"cbi-input-text tachyon-version-picker__custom-input\",placeholder:_(\"Custom tag (e.g. v1.2.3)\"),id:`tachyon-version-picker-custom-${e}`,value:Cy[e]||\"\"});n.value=Cy[e]||\"\";n.addEventListener(\"input\",()=>{Cy[e]=n.value});const o=ve({text:_(\"Install\"),loading:false,disabled:zl(),onClick:()=>{const c=n.value?.trim();if(c){void Ey(e,c)}}});n.addEventListener(\"keydown\",c=>{if(c.key===\"Enter\"){c.preventDefault();const d=n.value?.trim();if(d){void Ey(e,d)}}});const a=E(\"div\",{class:\"tachyon-version-picker__custom\"},[n,o]);t.appendChild(a);if(wr){t.appendChild(E(\"div\",{class:\"tachyon-version-picker__loading\"},_(\"Loading versions...\")))}else if(xr){t.appendChild(E(\"div\",{class:\"tachyon-version-picker__error\"},xr))}else if($a.length===0){t.appendChild(E(\"div\",{class:\"tachyon-version-picker__empty\"},_(\"No versions found\")))}else{const c=E(\"div\",{class:\"tachyon-version-picker__list\"});for(const d of $a){const l=[E(\"span\",{class:\"tachyon-version-picker__tag\"},d.tag)];if(d.published){l.push(E(\"span\",{class:\"tachyon-version-picker__date\",title:d.published},aL(d.published)))}if(d.prerelease){l.push(E(\"span\",{class:\"tachyon-version-picker__prerelease\"},_(\"pre-release\")))}l.push(E(\"span\",{class:\"tachyon-version-picker__actions\"},[Nw({component:e,title:ep(e),version:d.tag,notes:d.body,releaseUrl:d.release_url}),ve({text:_(\"Install\"),loading:false,disabled:zl(),onClick:()=>void Ey(e,d.tag)})]));c.appendChild(E(\"div\",{class:\"tachyon-version-picker__item\"},l))}t.appendChild(c)}const r=$a.length>=5;const s=E(\"div\",{class:\"tachyon-version-picker__pagination\"},[ve({text:\"← \"+_(\"Previous\"),loading:false,disabled:wr||pa<=1,onClick:()=>{if(pa>1){void Ay(e,pa-1)}}}),E(\"span\",{class:\"tachyon-version-picker__page-num\"},`${_(\"Page\")} ${pa}`),ve({text:_(\"Next\")+\" →\",loading:false,disabled:wr||!r,onClick:()=>{void Ay(e,pa+1)}})]);t.appendChild(s);return t}","function rL(e){const picker=Ua.get(e);if(!picker)return E(\"div\",{class:\"tachyon-version-picker\"});const {page:localPage,loading:localLoading,error:localError,releases:localReleases}=picker;const t=E(\"div\",{class:\"tachyon-version-picker\"});const n=E(\"input\",{type:\"text\",class:\"cbi-input-text tachyon-version-picker__custom-input\",placeholder:_(\"Custom tag (e.g. v1.2.3)\"),id:`tachyon-version-picker-custom-${e}`,value:Cy[e]||\"\"});n.value=Cy[e]||\"\";n.addEventListener(\"input\",()=>{Cy[e]=n.value});const o=ve({text:_(\"Install\"),loading:false,disabled:zl(),onClick:()=>{const c=n.value?.trim();if(c){void Ey(e,c)}}});n.addEventListener(\"keydown\",c=>{if(c.key===\"Enter\"){c.preventDefault();const d=n.value?.trim();if(d){void Ey(e,d)}}});const a=E(\"div\",{class:\"tachyon-version-picker__custom\"},[n,o]);t.appendChild(a);if(localLoading){t.appendChild(E(\"div\",{class:\"tachyon-version-picker__loading\"},_(\"Loading versions...\")))}else if(localError){t.appendChild(E(\"div\",{class:\"tachyon-version-picker__error\"},localError))}else if(localReleases.length===0){t.appendChild(E(\"div\",{class:\"tachyon-version-picker__empty\"},_(\"No versions found\")))}else{const c=E(\"div\",{class:\"tachyon-version-picker__list\"});for(const d of localReleases){const l=[E(\"span\",{class:\"tachyon-version-picker__tag\"},d.tag)];if(d.published){l.push(E(\"span\",{class:\"tachyon-version-picker__date\",title:d.published},aL(d.published)))}if(d.prerelease){l.push(E(\"span\",{class:\"tachyon-version-picker__prerelease\"},_(\"pre-release\")))}l.push(E(\"span\",{class:\"tachyon-version-picker__actions\"},[Nw({component:e,title:ep(e),version:d.tag,notes:d.body,releaseUrl:d.release_url}),ve({text:_(\"Install\"),loading:false,disabled:zl(),onClick:()=>void Ey(e,d.tag)})]));c.appendChild(E(\"div\",{class:\"tachyon-version-picker__item\"},l))}t.appendChild(c)}const r=localReleases.length>=5;const s=E(\"div\",{class:\"tachyon-version-picker__pagination\"},[ve({text:\"← \"+_(\"Previous\"),loading:false,disabled:localLoading||localPage<=1,onClick:()=>{if(localPage>1){void Ay(e,localPage-1)}}}),E(\"span\",{class:\"tachyon-version-picker__page-num\"},`${_(\"Page\")} ${localPage}`),ve({text:_(\"Next\")+\" →\",loading:false,disabled:localLoading||!r,onClick:()=>{void Ay(e,localPage+1)}})]);t.appendChild(s);return t}"],["e.supportsVersions&&Ua===e.component","e.supportsVersions&&Ua.has(e.component)"],["loading:w&&wr,disabled:o||n,onClick:()=>void oL(e.component)","loading:w&&Ua.get(e.component).loading,disabled:o||n,onClick:()=>void oL(e.component)"],["function $w(){Oa=false;Rl+=1;Ua=null;","function $w(){Oa=false;Rl+=1;Ua.clear();"],["const s=Ew(\"tachyon-core\",\"tachyonCoreCheck\",\"tachyonCoreInstall\",n);","const s=Ew(\"tachyon-core\",\"tachyonCoreCheck\",\"tachyonCoreInstall\",n);const localCoreTag=String(e.tachyon_core_version||\"\").trim().replace(/^v/i,\"\");if(n&&/^\\d+\\.\\d+\\.\\d+(?:-[0-9A-Za-z.-]+)?$/.test(localCoreTag)){s.push({key:\"tachyonCoreInstall\",text:_(\"Reinstall\"),icon:un,component:\"tachyon-core\",action:\"install_version\",localReinstall:true,targetVersion:\"v\"+localCoreTag})}"],["C.action===\"install\"||C.action===\"reinstall\"","C.action===\"install\"||C.action===\"reinstall\"||C.localReinstall===true"],["else if(C.action.startsWith(\"install_\")){x.push(C)}else{g.push(C)}","else if(C.action.startsWith(\"install_\")&&!C.localReinstall){x.push(C)}else{g.push(C)}"],[".tachyon_updates-page__component__actions {\n    display: flex;\n    flex-direction: column;\n    gap: 8px;\n    margin-top: auto;\n    padding-top: 2px;\n}",".tachyon_updates-page__component__actions {\n    display: flex;\n    flex-direction: column;\n    gap: 8px;\n    margin-top: 0;\n    padding-top: 2px;\n}"]];
for(let edit in edits) {
    let before=edit[0], after=edit[1], pos=index(source,before);
    if(pos<0 || index(substr(source,pos+length(before)),before)>=0) die("NATIVE_VERSIONS_ANCHOR_HOLD");
    source=substr(source,0,pos)+after+substr(source,pos+length(before));
}
if(fs.writefile(file,source)!=length(source)) die("NATIVE_VERSIONS_WRITE_HOLD");
VPN_NATIVE_VERSIONS_UCODE
)
if ! patch_native_versions "$updated"; then
    logger -t tachyon-local-ui 'Native versions contract incompatible; kept native picker'
fi
grep -Fxq "$marker" "$updated"
cmp -s "$asset" "$original" || exit 0
mv -f "$original" "$backup"
mv -f "$updated" "$asset"
logger -t tachyon-local-ui 'TorrServer card attached to installed panel'
