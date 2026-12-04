/* tachyon-local-torrserver-card:v9 */
(() => {
'use strict';

function E(tag, attributes, children) {
  const node = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) {
    if (value === undefined) continue;
    if (name === 'click' || name === 'change') node.addEventListener(name, value);
    else node.setAttribute(name, value);
  }
  node.append(...(Array.isArray(children) ? children : children == null ? [] : [children]));
  return node;
}

const torrServerManager = {
  status: null,
  releases: [],
  branch: '',
  page: 1,
  dates: {},
  error: '',
  loading: false,
  submitting: false,
  started: false,
  poll: null,
  showVersions: false,
};

const torrServerCardId = 'tachyon-torrserver-card';
const torrServerHost = window.location.hostname;
const torrServerWeb = 'http://' + torrServerHost + ':8090/';
const torrServerApi = 'http://' + torrServerHost + '/cgi-bin/tachyon-torrserver-manager?action=';
const torrServerRepo = 'https://github.com/YouROK/TorrServer';
const torrServerBranches = ['MatriX', 'Silo'];
let firmwareState;
let firmwarePoll;
let showFirmwareVersions = false;
let torrVersionQuery = '';
let firmwareVersionQuery = '';
let firmwareVersionPage = 1;
let snapshotCatalog = null;
let snapshotCatalogPending = false;
let snapshotCatalogError = false;
let snapshotCatalogUnsupported = false;
let snapshotCatalogFetched = 0;
let snapshotBuildsURL = 'https://downloads.openwrt.org/snapshots/';
const callSystemBoard = rpc.declare({ object: 'system', method: 'board', expect: { '': {} } });
let snapshotDeviceInfo = null;
let snapshotDeviceInfoPending = null;
let snapshotDeviceInfoAttempted = false;
async function loadSnapshotDeviceInfo() {
  if (snapshotDeviceInfo) return snapshotDeviceInfo;
  if (snapshotDeviceInfoPending) return snapshotDeviceInfoPending;
  if (snapshotDeviceInfoAttempted) return null;
  snapshotDeviceInfoAttempted = true;
  snapshotDeviceInfoPending = (async () => {
    const board = await callSystemBoard();
    const target = String(board?.release?.target || '').trim();
    const boardName = String(board?.board_name || '').trim();
    if (!/^[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+$/.test(target) || !boardName) throw new Error("device identity unavailable");
    snapshotBuildsURL = 'https://downloads.openwrt.org/snapshots/targets/' + target + '/';
    snapshotDeviceInfo = { target, board: boardName };
    return snapshotDeviceInfo;
  })().catch(() => {
    snapshotDeviceInfoAttempted = false;
    return null;
  }).finally(() => { snapshotDeviceInfoPending = null; });
  return snapshotDeviceInfoPending;
}
let snapshotKnown = new Map();
/* Per-board revision aliases are loaded from the matching catalog. */
function snapshotRows(data, installed, candidate) {
  const valid = value => /^r\d+-[a-f0-9]{7,40}$/.test(value || '');
  const known = new Map(snapshotKnown);
  for (const r of [installed,candidate]) if (valid(r)) known.set(r.split('-')[1],r);
  const out=[], seen=new Set();
  for (const b of Array.isArray(data?.rows)?data.rows:[]) {
    if (!b || !/^[a-f0-9]{40}$/.test(b.hash||'') || !Number.isSafeInteger(b.number) || b.number<1 || !Number.isSafeInteger(b.completed) || b.completed<1 || b.completed>4102444800 || b.board_verified!==true || seen.has(b.hash)) continue;
    // A successful target build alone does not establish that the board image was published.
    if (b.evidence !== 'exact sysupgrade filename in target upload log' && ![installed,candidate].some(r => valid(r) && b.hash.startsWith(r.split('-')[1]))) continue;
    seen.add(b.hash);
    const rev = [...known].find(([h])=>b.hash.startsWith(h))?.[1] ||
      (valid(b.revision) && b.hash.startsWith(b.revision.split('-')[1]) ? b.revision : '');
    out.push({revision:rev, hash:b.hash, number:b.number, date:new Date(b.completed*1000).toISOString().slice(0,10), completed:b.completed, source:rev===installed?'installed':rev===candidate?'candidate':'history'});
  }
  for (const [revision, source] of [[installed,'installed'],[candidate,'candidate']]) {
    if (!valid(revision) || out.some(b => b.revision===revision || b.hash.startsWith(revision.split('-')[1]))) continue;
    out.push({revision,hash:revision.split('-')[1],number:0,date:'',completed:0,source});
  }
  out.sort((a,b)=>Number(b.source==='candidate')-Number(a.source==='candidate') || b.completed-a.completed || b.number-a.number);
  return out.slice(0,30);
}
function snapshotLabel(b) {
  return 'SNAPSHOT ' + (b.revision || ('#'+b.number+'-'+b.hash.slice(0,10)));
}
async function loadSnapshotCatalog(force=false) {
  if (snapshotCatalogPending || (!force && snapshotCatalogFetched && Date.now()-snapshotCatalogFetched<60000)) return;
  snapshotCatalogPending=true; snapshotCatalogError=false; snapshotCatalogUnsupported=false;
  const controller=new AbortController();
  const timer=window.setTimeout(()=>controller.abort(),10000);
  try {
    const device=await loadSnapshotDeviceInfo();
    if (!device?.target || !device?.board) {
      snapshotCatalog=null; snapshotKnown=new Map(); snapshotDates=new Map();
      snapshotCatalogUnsupported=true;
      return;
    }
    const url=typeof L!=='undefined'&&typeof L.resource==='function'?L.resource('view/tachyon/openwrt-build-history.json'):'/luci-static/resources/view/tachyon/openwrt-build-history.json';
    const response=await fetch(url,{credentials:'same-origin',cache:'no-store',signal:controller.signal});
    if(!response.ok)throw new Error('catalog unavailable');
    const payload=await response.json();
    if(payload.schema!==1||!Array.isArray(payload.catalogs)||payload.catalogs.length>100)throw new Error('catalog invalid');
    const data=payload.catalogs.find(item=>item&&item.target===device.target&&item.board===device.board);
    if(!data) {
      snapshotCatalog=null; snapshotKnown=new Map(); snapshotDates=new Map();
      snapshotCatalogUnsupported=true;
      return;
    }
    if(data.schema!==1||!Number.isSafeInteger(data.builder)||data.builder<1||typeof data.branch!=='string'||!data.branch||data.target!==device.target||data.board!==device.board||!Array.isArray(data.rows)||data.rows.length>30)throw new Error('catalog invalid');
    snapshotCatalog=data;
    snapshotKnown=new Map(Object.entries(data.known_revisions||{}));
    snapshotDates=new Map(Object.entries(data.dates||{}));
  } catch {
    snapshotCatalogError=true;
    snapshotCatalogUnsupported=false;
  } finally {
    window.clearTimeout(timer);snapshotCatalogFetched=Date.now();snapshotCatalogPending=false;
    const card=document.getElementById('tachyon-openwrt-card');
    if(card&&showFirmwareVersions)renderFirmwareCard(card);
  }
}
let snapshotDates = new Map();
const snapshotDateRequests = new Map();
function snapshotDate(revision) {
  const span = E('span', {class:'tachyon-version-picker__date',
    title:torrText('Дата исходного коммита Snapshot (UTC)', 'Snapshot source commit date (UTC)')}, snapshotDates.get(revision) || '—');
  if (!snapshotDates.has(revision) && /^r[0-9]+-[0-9a-f]{7,40}$/.test(revision)) {
    if (!snapshotDateRequests.has(revision)) {
      const hash = revision.split('-')[1];
      const controller = new AbortController();
      const timeout = window.setTimeout(() => controller.abort(), 8000);
      snapshotDateRequests.set(revision, fetch('https://api.github.com/repos/openwrt/openwrt/commits/' + hash,
        {credentials:'omit',signal:controller.signal}).then(r => {
        if (!r.ok) throw new Error('date unavailable'); return r.json();
      }).then(d => {
        const date = d.commit?.committer?.date;
        if (typeof d.sha !== 'string' || !d.sha.startsWith(hash) || !/^\d{4}-\d{2}-\d{2}T/.test(date || '')) return '—';
        const day = date.slice(0,10); snapshotDates.set(revision,day); return day;
      }).catch(()=>'—').finally(()=>window.clearTimeout(timeout)));
    }
    snapshotDateRequests.get(revision).then(date => { if (span.isConnected) span.textContent = date; });
  }
  return span;
}
function matchesVersion(tag, query) {
  return String(tag).toLowerCase().includes(String(query).trim().toLowerCase());
}
function localVersionSearch(id, value, change) {
  const input = E('input', { id, type: 'text', class: 'cbi-input-text tachyon-version-picker__custom-input',
    placeholder: torrText('Поиск версии…', 'Search versions…'), 'aria-label': torrText('Поиск версии', 'Search versions') });
  input.value = value;
  const apply = () => {
    const pos = input.selectionStart;
    change(input.value);
    const next = document.getElementById(id);
    if (next && next !== input) {
      next.focus();
      if (pos != null) next.setSelectionRange(pos, pos);
    }
  };
  input.addEventListener('input', event => { if (!event.isComposing) apply(); });
  input.addEventListener('compositionend', apply);
  return E('div', { class: 'tachyon-version-picker__custom' }, input);
}
let dashboardTorrCard;
let dashboardTorrLastCheck = 0;
let dashboardTorrPending = false;
const dashboardAutoTags = new Map([
  ['sec_nocascade', 'bal-sec_nocascade-bal_nocascade_auto'],
  ['sec_global', 'bal-sec_global-bal_global_auto'],
]);

// Use the running selector for the two managed sections, even when it has no
// members. The subscription cache is still used by the native view for labels.
window.tachyonLocalProjectDashboardSection = (section, outbounds, proxies) => {
  const autoCode = dashboardAutoTags.get(section);
  if (!autoCode) return outbounds;

  const runtime = new Map(proxies.map(proxy => [proxy.code, proxy.value]));
  const selector = runtime.get('sel-' + section);
  const auto = runtime.get(autoCode);
  const available = new Set(selector?.all || []);
  const autoMembers = new Set(auto?.all || []);
  const selected = selector?.now || '';
  const selectedMember = autoMembers.has(auto?.now) ? auto.now : '';
  const known = new Map(outbounds.map(outbound => [outbound.code, outbound]));

  return outbounds.flatMap(outbound => {
    const info = outbound.priorityInfo || outbound.urlTestInfo;
    if (outbound.code !== autoCode) {
      return available.has(outbound.code) && runtime.has(outbound.code)
        ? [{ ...outbound, selected: selected === outbound.code }]
        : [];
    }
    if (!info) return [];
    const members = new Map((info.outbounds || []).map(member => [member.code, member]));
    const currentMembers = Array.from(autoMembers, code => {
      const proxy = runtime.get(code);
      if (!proxy) return null;
      const member = members.get(code) || known.get(code) || {};
      return {
        ...member,
        code,
        displayName: member.displayName || proxy.name || code,
        type: member.type || proxy.type,
        latency: proxy.history?.[0]?.delay || 0,
        selected: code === selectedMember,
      };
    }).filter(Boolean);
    const active = currentMembers.find(member => member.selected);
    const currentInfo = {
      ...info,
      outbounds: currentMembers,
      selectedCode: active?.code,
      selectedName: active?.displayName,
      isManualSelection: false,
    };
    return [{
      ...outbound,
      displayName: available.has(autoCode) ? outbound.displayName
        : outbound.displayName + (auto ? torrText(' · нет доступных узлов', ' · no available nodes')
          : torrText(' · статус недоступен', ' · status unavailable')),
      selected: selected === autoCode,
      latency: active?.latency || 0,
      ...(outbound.priorityInfo ? { priorityInfo: currentInfo } : { urlTestInfo: currentInfo }),
    }];
  });
};

function torrText(ru, en) {
  return document.documentElement.lang.toLowerCase().startsWith('ru') ? ru : en;
}

function nativeComponent() {
  return document.querySelector('#tachyon_updates-components > .tachyon_updates-page__component:not(#tachyon-torrserver-card):not(#tachyon-openwrt-card)');
}

function torrButton(text, disabled, handler, primary = false, nativeIconSelector) {
  const icon = nativeIconSelector && nativeComponent()?.querySelector(nativeIconSelector)?.cloneNode(true);
  const classes = ['btn', 'tachyon-partial-button'];
  if (primary) classes.push('cbi-button-save');
  if (disabled) classes.push('tachyon-partial-button--disabled');
  if (icon) classes.push('tachyon-partial-button--with-icon');
  return E('button', {
    class: classes.join(' '),
    type: 'button', disabled: disabled || undefined,
    click: handler,
  }, [icon, E('span', {}, text)].filter(Boolean));
}

async function torrRequest(action, body) {
  const headers = body ? { 'Content-Type': 'application/json' } : {};
  const response = await fetch(torrServerApi + action, {
    method: body ? 'POST' : 'GET', credentials: 'include', cache: 'no-store', headers,
    body: body ? JSON.stringify(body) : undefined,
  });
  if (response.status === 401) throw new Error(torrText('Войдите снова в Tachyon.', 'Sign in to Tachyon again.'));
  if (response.status === 409) throw new Error(torrText('TorrServer уже обновляется или его версия недоступна.', 'TorrServer is busy or its version could not be determined.'));
  if (!response.ok) throw new Error(torrText('Не удалось получить данные TorrServer.', 'Could not load TorrServer details.'));
  return response.json();
}

function torrVersionOrder(a, b) {
  const x = a.split('.').slice(1).map(Number);
  const y = b.split('.').slice(1).map(Number);
  return y[0] - x[0] || (y[1] || 0) - (x[1] || 0);
}

function torrBranch(version) {
  return version.split('.')[0];
}

function torrTool(label, link, glyph, nativeIndex) {
  const nativeIcon = nativeComponent()?.querySelectorAll('.tachyon_updates-page__component__header-tools svg')[nativeIndex];
  return E('a', {
    class: 'tachyon_updates-page__component__repo-link', href: link,
    title: label, 'aria-label': label, target: '_blank', rel: 'noopener noreferrer',
  }, nativeIcon?.cloneNode(true) || E('span', { 'aria-hidden': 'true' }, glyph));
}

function torrComponentUpdate() {
  const current = torrServerManager.status?.version || '';
  if (!current) return null;
  const latest = torrServerManager.releases.find(v => torrBranch(v) === torrBranch(current));
  return latest && torrVersionOrder(current, latest) > 0
    ? { id: 'torrserver', label: 'TorrServer', current, latest }
    : null;
}

function firmwareComponentUpdate() {
  const { enabled, installed, candidate } = firmwareState || {};
  const revision = value => typeof value === 'string' && /^r\d+-[a-f0-9]{7,40}$/.test(value)
    ? Number(value.slice(1).split('-')[0]) : NaN;
  return enabled && revision(candidate) > revision(installed)
    ? { id: 'openwrt', label: 'OpenWrt', current: 'SNAPSHOT ' + installed, latest: 'SNAPSHOT ' + candidate }
    : null;
}

function localComponentUpdates() {
  return [torrComponentUpdate(), firmwareComponentUpdate()].filter(Boolean);
}
window.tachyonLocalComponentUpdates = localComponentUpdates;
let localUpdateSignature = '';

function publishLocalComponentUpdates() {
  const signature = localComponentUpdates().map(u => u.id + '@' + u.current + '>' + u.latest).join('|');
  if (signature === localUpdateSignature || typeof window.tachyonLocalRefreshComponentNotifications !== 'function') return;
  window.tachyonLocalRefreshComponentNotifications();
  localUpdateSignature = signature;
}

// One initial read of the existing authenticated component status paths,
// including when the user has not opened the updates page yet.
let firmwareStatusStarted = false;
function startLocalComponentChecks() {
  if (!document.querySelector('.tachyon-sidebar__update-badge')) return;
  if (!torrServerManager.started) {
    torrServerManager.started = true;
    queueMicrotask(() => void refreshTorrServer());
  }
  if (!firmwareStatusStarted) {
    firmwareStatusStarted = true;
    scheduleFirmwareStatus();
  }
}

function localComponentDetails(label, statusStyle, releaseLink) {
  if (!label) return null;
  const prefix = 'tachyon_updates-page__component__';
  const children = [E('span', { class: prefix + 'info-label' }, label)];
  if (releaseLink) children.push(E('span', {
    class: prefix + 'info-value ' + prefix + 'info-value--latest',
  }, releaseLink));
  return E('div', { class: prefix + 'details' }, E('div', {
    class: prefix + 'info-row' + (statusStyle ? ' ' + prefix + 'info-row' + statusStyle : ''),
    role: 'status',
  }, children));
}

function updateTorrServerCard() {
  publishLocalComponentUpdates();
  const card = document.getElementById(torrServerCardId);
  if (card) renderTorrServerControls(card);
}

function scheduleTorrStatus() {
  if (torrServerManager.poll !== null) return;
  torrServerManager.poll = window.setTimeout(async () => {
    torrServerManager.poll = null;
    try {
      torrServerManager.status = await torrRequest('status');
      torrServerManager.error = '';
    } catch (error) {
      torrServerManager.error = error.message;
    }
    updateTorrServerCard();
    if (torrServerManager.status?.busy) scheduleTorrStatus();
  }, 2200);
}

async function refreshTorrServer(force = false) {
  if (torrServerManager.loading) return;
  torrServerManager.loading = true;
  torrServerManager.error = '';
  updateTorrServerCard();
  try {
    torrServerManager.status = await torrRequest('status');
    updateTorrServerCard();
    const { versions, dates = {} } = await torrRequest(force ? 'releases&refresh=1' : 'releases');
    torrServerManager.dates = dates;
    torrServerManager.releases = versions.sort((a, b) =>
      torrServerBranches.indexOf(torrBranch(a)) - torrServerBranches.indexOf(torrBranch(b)) || torrVersionOrder(a, b));
    if (!versions.some(tag => torrBranch(tag) === torrServerManager.branch)) {
      torrServerManager.branch = torrBranch(torrServerManager.status.version || versions[0] || '');
      if (!versions.some(tag => torrBranch(tag) === torrServerManager.branch))
        torrServerManager.branch = torrBranch(versions[0] || '');
      torrServerManager.page = 1;
    }
  } catch (error) {
    torrServerManager.error = error.message;
  } finally {
    torrServerManager.loading = false;
    updateTorrServerCard();
    if (torrServerManager.status?.busy) scheduleTorrStatus();
  }
}

async function installTorrServer(version) {
  if (!version || torrServerManager.submitting || torrServerManager.status?.busy) return;
  const message = torrText(
    `Установить TorrServer ${version}? Во время перезапуска воспроизведение прервётся.`,
    `Install TorrServer ${version}? Streaming will pause while the service restarts.`,
  );
  if (!window.confirm(message)) return;
  torrServerManager.submitting = true;
  torrServerManager.error = '';
  updateTorrServerCard();
  try {
    await torrRequest('install', { version });
    torrServerManager.status = { ...torrServerManager.status, busy: true, job: { phase: 'queued', version } };
    scheduleTorrStatus();
  } catch (error) {
    torrServerManager.error = error.message;
  } finally {
    torrServerManager.submitting = false;
    updateTorrServerCard();
  }
}

function torrJobText(status) {
  const job = status?.job;
  if (!job?.phase) return '';
  if (status.busy) {
    return job.phase === 'restarting' ? torrText('Перезапускаем TorrServer…', 'Restarting TorrServer…')
      : torrText(`Скачиваем ${job.version}…`, `Downloading ${job.version}…`);
  }
  if (job.phase === 'done') return torrText(`Установлена ${job.version}.`, `${job.version} was installed.`);
  if (job.phase === 'restored') return torrText('Установка не прошла. Предыдущая версия восстановлена.', 'Installation failed. The previous version was restored.');
  if (job.phase === 'recovery_required') return torrText('TorrServer требует восстановления из копии.', 'TorrServer needs recovery from its backup.');
  return torrText('Установка не завершилась.', 'Installation did not complete.');
}

function notesCommitLines(data) {
  return (Array.isArray(data) ? data : []).filter(c => /^[a-f0-9]{40}$/.test(c?.sha || '') && typeof c.commit?.message === 'string').map(c =>
    '- ' + c.sha.slice(0,8) + ' — ' + c.commit.message.split('\n')[0].replace(/[\r\t]/g,' ').slice(0,400));
}

async function componentNotesJSON(url, signal) {
  const response = await fetch(url, {credentials:'omit',signal,cache:'no-store'});
  if (!response.ok) throw new Error('notes unavailable');
  return response.json();
}

function notesRange(kind, version, base) {
  const validHash = value => /^[a-f0-9]{7,40}$/.test(value || '');
  const validTag = value => /^(?:MatriX|Silo)\.[0-9]+(?:\.[0-9]+)*$/.test(value || '');
  const valid = kind === 'commit' ? validHash : validTag;
  if (!valid(base) || !valid(version) || base === version) return null;
  if (kind === 'release' && torrBranch(base) !== torrBranch(version)) return null;
  const repo = kind === 'commit' ? 'openwrt/openwrt' : 'YouROK/TorrServer';
  return 'https://api.github.com/repos/' + repo + '/compare/' + encodeURIComponent(base) + '...' + encodeURIComponent(version) + '?per_page=100';
}

async function notesFromRange(kind, version, base, signal) {
  const url = notesRange(kind,version,base);
  if (!url) return null;
  const d = await componentNotesJSON(url,signal);
  if (d.status !== 'ahead' || d.behind_by !== 0 || !Number.isSafeInteger(d.total_commits) || d.total_commits < 1) return null;
  const lines = notesCommitLines(d.commits);
  if (!lines.length || lines.length > d.total_commits) return null;
  const caption = kind === 'commit'
    ? torrText('Изменения исходного кода между сборками (все платформы)', 'Source changes between builds (all platforms)')
    : torrText('Изменения между релизами', 'Changes between releases');
  return '## ' + caption + '\n' + base + ' → ' + version + '\n' +
    torrText('Коммитов: ', 'Commits: ') + d.total_commits + (lines.length < d.total_commits ? torrText(' (показано ', ' (showing ') + lines.length + ')' : '') + '\n\n' + lines.join('\n');
}

function previousTorrTag(version) {
  const same = torrServerManager.releases.filter(tag => torrBranch(tag) === torrBranch(version));
  const index = same.indexOf(version);
  return index >= 0 ? same[index+1] : undefined;
}

function onlyChangelogLink(body) {
  return !body.trim() || /^\s*(?:\*\*)?Full Changelog(?:\*\*)?:?\s*https:\/\/github\.com\/YouROK\/TorrServer\/(?:compare|commits)\/[^\s]+\s*$/i.test(body);
}

function localReleaseNotes(label, url, api, kind, version, linkText, comparison) {
  const component = kind === 'commit' ? 'OpenWrt' : 'TorrServer';
  const icon = typeof pb === 'function' ? pb() : E('span', { 'aria-hidden': 'true' }, 'ⓘ');
  const button = linkText
    ? E('a', { href: '#', class: 'tachyon_updates-page__component__release-version-link',
        title: torrText('Что нового', "What's new"), 'aria-label': label }, linkText)
    : E('button', { type:'button', class:'tachyon_updates-page__component__repo-link',
        title:torrText('Что нового', "What's new"), 'aria-label':label }, icon);
  button.addEventListener('click', async event => {
    event.preventDefault();
    if (button.disabled) return;
    if (typeof Ly !== 'function') {
      window.open(url, '_blank', 'noopener,noreferrer');
      return;
    }
    button.disabled = true;
    button.setAttribute('aria-busy','true');
    const controller = new AbortController();
    const timeout = window.setTimeout(() => controller.abort(), 18000);
    let notes;
    try {
      const data = await componentNotesJSON(api,controller.signal);
      const value = kind === 'commit' ? data.commit?.message : data.body;
      const body = typeof value === 'string' ? value.trim() : '';
      notes = body ? body.slice(0,50000) : torrText('Описание не опубликовано.', 'No description published.');
      if (kind === 'commit') {
        let changes = null;
        try { changes = await notesFromRange('commit',comparison?.head,comparison?.base,controller.signal); } catch {}
        notes = changes || torrText('Изменения отдельного коммита: сравнение сборок недоступно.', 'Single commit changes: build comparison unavailable.') + '\n\n' + notes;
      } else if (onlyChangelogLink(body)) {
        let changes = null;
        const base = previousTorrTag(version);
        try { changes = await notesFromRange('release',version,base,controller.signal); } catch {}
        if (!changes && /^(?:MatriX|Silo)\.[0-9]+(?:\.[0-9]+)*$/.test(version)) {
          try {
            const history = await componentNotesJSON('https://api.github.com/repos/YouROK/TorrServer/commits?sha='+encodeURIComponent(version)+'&per_page=20',controller.signal);
            const lines = notesCommitLines(history);
            if (lines.length) changes = '## ' + torrText('Последние коммиты на теге (не полный список релиза)', 'Recent commits at tag (not a complete release changelog)') + '\n\n' + lines.join('\n');
          } catch {}
        }
        if (changes) notes = changes + (body ? '\n\n' + body : '');
      }
    } catch {
      notes = torrText('Не удалось загрузить официальное описание.', 'Could not load official notes.');
    } finally {
      window.clearTimeout(timeout);
      button.disabled = false;
      button.removeAttribute('aria-busy');
    }
    if (!button.isConnected) return;
    notes = notes + '\n\n' + torrText('Оригинал: ', 'Original: ') + url;
    // Use the same native modal, renderer, header, copy and close controls as Tachyon.
    await Ly({component:kind === 'commit' ? 'openwrt' : 'torrserver',title:component,version,notes,releaseUrl:url});
  });
  return button;
}
function torrComponentReleaseNotes(version, linkText) {
  return localReleaseNotes(torrText('Что нового', "What's new"), torrServerRepo + '/releases/tag/' + encodeURIComponent(version), 'https://api.github.com/repos/YouROK/TorrServer/releases/tags/' + encodeURIComponent(version), 'release', version, linkText);
}
function openwrtRevisionNotes(value, linkText) {
  const build=typeof value==='object'&&value?value:null;
  const match=/^r[0-9]+-([0-9a-f]{7,40})$/.exec(typeof value==='string'?value:'');
  const hash=build?.hash || match?.[1];
  if(!/^[a-f0-9]{7,40}$/.test(hash||''))return null;
  const version=build?snapshotLabel(build):'SNAPSHOT '+value;
  const {installed,candidate}=firmwareState || {};
  const history=snapshotRows(snapshotCatalog,installed,candidate);
  const index=history.findIndex(b => b.hash.startsWith(hash) || hash.startsWith(b.hash));
  const base=(value===candidate && installed!==candidate) ? installed?.split('-')[1] : index>=0 ? history[index+1]?.hash : undefined;
  return localReleaseNotes(torrText('Что нового', "What's new"), 'https://github.com/openwrt/openwrt/commit/' + hash, 'https://api.github.com/repos/openwrt/openwrt/commits/' + hash, 'commit', version, linkText,{head:hash,base});
}
function torrBranchSelector() {
  const { branch, releases } = torrServerManager;
  const branches = torrServerBranches.map(name => {
    const active = name === branch;
    const available = releases.some(tag => torrBranch(tag) === name);
    return E('button', {
      id: 'torrserver-branch-' + name,
      type: 'button',
      class: 'tachyon-mode-switcher__btn' + (active ? ' is-active' : ''),
      'aria-pressed': String(active),
      disabled: available ? undefined : 'disabled',
      style: 'height:26px;padding:0 10px;display:inline-flex;align-items:center;justify-content:center;flex:1;box-sizing:border-box' + (available ? '' : ';opacity:.4;cursor:not-allowed'),
      click: () => {
        if (!available || torrServerManager.branch === name) return;
        torrServerManager.branch = name;
        torrServerManager.page = 1;
        torrVersionQuery = '';
        updateTorrServerCard();
        document.getElementById('torrserver-branch-' + name)?.focus();
      },
    }, name);
  });
  return E('div', {
    class: 'tachyon-mode-switcher tachyon_updates-page__component__branch-selector',
    role: 'group', 'aria-label': torrText('Ветка', 'Branch'),
    style: 'height:32px;padding:2px;box-sizing:border-box;flex-shrink:0;margin:0;gap:0;white-space:nowrap',
  }, branches);
}

function torrReleasePicker(busy) {
  const { branch, dates, releases, status } = torrServerManager;
  const entries = releases.filter(tag => torrBranch(tag) === branch && matchesVersion(tag, torrVersionQuery));
  const perPage = 5;
  const lastPage = Math.max(1, Math.ceil(entries.length / perPage));
  const page = Math.min(torrServerManager.page, lastPage);
  function go(next, focus) {
    torrServerManager.page = next;
    updateTorrServerCard();
    document.querySelector(focus)?.focus();
  }
  const rows = entries.slice((page - 1) * perPage, page * perPage).map(tag => {
    const tagInfo = [E('span', { class: 'tachyon-version-picker__tag' }, tag)];
    if (dates[tag]) tagInfo.push(E('span', { class: 'tachyon-version-picker__date' }, dates[tag]));
    const actions = E('span', { class: 'tachyon-version-picker__actions' }, [
      localReleaseNotes(torrText(`Что нового в ${tag}`, `What's new in ${tag}`),
        torrServerRepo + '/releases/tag/' + encodeURIComponent(tag), 'https://api.github.com/repos/YouROK/TorrServer/releases/tags/' + encodeURIComponent(tag), 'release', tag),
      torrButton(torrText('Установить', 'Install'),
        busy, () => void installTorrServer(tag)),
    ]);
    return E('div', { class: 'tachyon-version-picker__item', 'data-version': tag }, [...tagInfo, actions]);
  });
  const previous = torrButton(torrText('← Назад', '← Previous'), page <= 1,
    () => go(page - 1, '#torrserver-previous'));
  const next = torrButton(torrText('Вперёд →', 'Next →'), page >= lastPage,
    () => go(page + 1, '#torrserver-next'));
  previous.id = 'torrserver-previous';
  next.id = 'torrserver-next';
  return E('div', { class: 'tachyon-version-picker', id: 'torrserver-versions' }, [
    localVersionSearch('torrserver-version-search', torrVersionQuery, value => {
      torrVersionQuery = value; torrServerManager.page = 1; updateTorrServerCard();
    }),
    E('div', { class: 'tachyon-version-picker__list' }, rows.length ? rows : E('div', {class:'tachyon-version-picker__empty'}, torrText('Версии не найдены', 'No versions found'))),
    E('div', { class: 'tachyon-version-picker__pagination' }, [
      previous, E('span', { class: 'tachyon-version-picker__page-num', tabindex: '-1' },
        torrText(`Страница ${page}`, `Page ${page}`)), next,
    ]),
  ]);
}

function renderTorrServerControls(card) {
  const { status, releases, loading, submitting, error, showVersions } = torrServerManager;
  const current = status?.version || '';
  const latest = releases.find(version => torrBranch(version) === torrBranch(current));
  const busy = Boolean(status?.busy || submitting);
  const hasUpdate = Boolean(torrComponentUpdate());

  const version = E('span', { class: 'tachyon_updates-page__component__header-version', title: current },
    current || (status ? torrText('Версия недоступна', 'Version unavailable') : torrText('Загрузка…', 'Loading…')));
  const title = E('b', { class: 'tachyon_updates-page__component__title' }, 'TorrServer');
  const tools = E('div', { class: 'tachyon_updates-page__component__header-tools' }, [
    torrTool(torrText('Открыть TorrServer', 'Open TorrServer'), torrServerWeb, '↗'),
    torrTool(torrServerRepo + '/releases', torrServerRepo + '/releases', '↗', 0),
    (latest || current) ? torrComponentReleaseNotes(latest || current) : torrTool(torrText('Что нового', "What's new"), torrServerRepo + '/releases', 'ⓘ', 1),
  ]);
  const header = E('div', { class: 'tachyon_updates-page__component__header' }, [
    E('div', { class: 'tachyon_updates-page__component__header-main' }, [title, version]), tools,
  ]);

  const upgradeActions = [torrButton(torrText('Проверить обновление', 'Check for updates'), loading || busy,
    () => void refreshTorrServer(true), false, 'button .tachyon-partial-button__icon')];
  if (hasUpdate) upgradeActions.push(torrButton(torrText(`Обновить (${current} → ${latest})`, `Update (${current} → ${latest})`), busy,
    () => void installTorrServer(latest), true, 'button.cbi-button-save .tachyon-partial-button__icon'));
  if (current && releases.includes(current)) upgradeActions.push(torrButton(
    torrText('Переустановить', 'Reinstall'), busy, () => void installTorrServer(current), true,
    'button.cbi-button-save .tachyon-partial-button__icon'));
  const versionsButton = torrButton(showVersions ? torrText('Скрыть версии', 'Hide versions') : torrText('Версии', 'Versions'),
    !releases.length, () => {
    torrServerManager.showVersions = !showVersions;
    updateTorrServerCard();
    card.querySelector('[aria-controls="torrserver-versions"]')?.focus();
  });
  versionsButton.setAttribute('aria-controls', 'torrserver-versions');
  versionsButton.setAttribute('aria-expanded', torrServerManager.showVersions);
  upgradeActions.push(versionsButton);
  if (showVersions) upgradeActions.push(torrBranchSelector());

  const latestInstalled = current && current === latest;
  const operationText = error || torrJobText(status);
  const showUpdate = hasUpdate && !operationText;
  const explanation = operationText || (hasUpdate
    ? torrText('Доступна новая версия:', 'Update is available:')
    : latestInstalled ? torrText('Установлена последняя версия', 'Latest version is installed') : '');
  const details = localComponentDetails(explanation,
    operationText ? '' : showUpdate ? '--outdated' : latestInstalled ? '--latest' : '',
    showUpdate ? torrComponentReleaseNotes(latest, current + ' → ' + latest) : null);
  const actions = E('div', { class: 'tachyon_updates-page__component__actions-main' }, upgradeActions);
  const releasesPane = showVersions ? torrReleasePicker(busy) : E('div', { id: 'torrserver-versions', hidden: '' });
  const controls = [header, ...(details ? [details] : []), E('div', { class: 'tachyon_updates-page__component__actions' }, [actions, releasesPane])];
  card.replaceChildren(...controls);
}

function createTorrServerCard() {
  const card = E('div', { class: 'tachyon_updates-page__component', id: torrServerCardId });
  renderTorrServerControls(card);
  if (!torrServerManager.started) {
    torrServerManager.started = true;
    queueMicrotask(() => void refreshTorrServer());
  } else if (torrServerManager.status?.busy) {
    queueMicrotask(scheduleTorrStatus);
  }
  return card;
}

function torrDirectLabel(status) {
  const d = status?.direct;
  if (!d || d.enabled == null) return torrText('DIRECT: статус неизвестен', 'DIRECT: status unknown');
  if (d.enabled === false) return torrText('DIRECT выключен', 'DIRECT disabled');
  if (d.available === false) return torrText('DIRECT недоступен', 'DIRECT unavailable');
  if (d.active === true) return status.sleeping === true
    ? torrText('DIRECT готов', 'DIRECT ready')
    : torrText('DIRECT включён', 'DIRECT enabled');
  return torrText('DIRECT не подтверждён', 'DIRECT unverified');
}

function renderDashboardTorrServer(status) {
  const listening = status?.running === true;
  const known = typeof status?.running === 'boolean';
  const starting = listening && status?.starting === true;
  const ready = listening && status?.sleeping === true && !starting;
  const running = listening && status?.sleeping === false && !starting && !status?.busy;
  const availability = !status ? torrText('Проверка…', 'Checking…')
    : status.busy ? torrText('Обновление…', 'Updating…')
    : starting ? torrText('Запускается…', 'Starting…')
    : ready ? torrText('Ожидание', 'Waiting')
    : running ? torrText('Работает', 'Running')
    : status.running === false ? torrText('Остановлен', 'Stopped')
    : torrText('Статус недоступен', 'Status unavailable');
  const name = E('span', {
    class: 'tachyon-inbound-card__name tachyon-inbound-chip__name',
    title: status?.version || 'TorrServer',
  }, 'TorrServer');
  const top = E('div', { class: 'tachyon-inbound-card__top' }, [
    E('div', { class: 'tachyon-inbound-card__title-group tachyon-inbound-chip__left' }, [
      E('span', {
        class: 'tachyon-service-dot ' + (listening ? 'tachyon-service-dot--online' : known ? 'tachyon-service-dot--offline' : ''),
        'aria-hidden': 'true',
      }),
      name,
    ]),
    E('div', { class: 'tachyon-inbound-card__badges' }, [
      E('span', { class: 'tachyon-protocol-pill', title: torrText('Локальная сеть', 'Local network') }, 'LAN'),
      E('span', {
        class: 'tachyon-service-pill ' + (listening ? 'tachyon-port-pill--online' : known ? 'tachyon-port-pill--offline' : ''),
      }, ':8090'),
    ]),
  ]);
  const bottom = E('div', { class: 'tachyon-inbound-card__bottom' }, [
    E('div', { class: 'tachyon-inbound-card__metrics' }, [
      E('span', { class: 'tachyon-stat-pill ' + (running ? 'tachyon-stat-pill--conns' : 'tachyon-stat-pill--idle'), role: 'status' }, availability),
      E('span', { class: 'tachyon-stat-pill ' + (status?.direct?.active === true ? 'tachyon-stat-pill--conns' : 'tachyon-stat-pill--idle'), title: torrText('Состояние правила и выделенной cgroup, не счётчик трафика', 'Rule and dedicated cgroup state, not traffic counter') }, torrDirectLabel(status)),
    ]),
    E('div', { class: 'tachyon-inbound-card__actions tachyon-inbound-chip__right' },
      torrTool(torrText('Открыть TorrServer', 'Open TorrServer'), torrServerWeb, '↗')),
  ]);
  // Same theme tokens as native AmneziaWG card; do not claim native selection.
  const action = bottom.querySelector('button, a');
  if (action) {
    action.className = 'tachyon-inbound-mini-btn';
    action.style.boxSizing = 'border-box';
    action.style.textDecoration = 'none';
  }
  dashboardTorrCard.replaceChildren(top, bottom);
}

function mountDashboardTorrServer() {
  const grid = document.querySelector('#dashboard-widget-inbounds .tachyon-inbounds-chip-grid');
  if (!grid) return;
  if (!dashboardTorrCard) {
    dashboardTorrCard = E('div', {
      id: 'tachyon-dashboard-torrserver',
      class: 'tachyon-inbound-card tachyon-inbound-chip',
    });
    renderDashboardTorrServer(torrServerManager.status);
  }
  if (dashboardTorrCard.parentElement !== grid) grid.append(dashboardTorrCard);
  const now = Date.now();
  if (dashboardTorrPending || now - dashboardTorrLastCheck < 5000 || !grid.getClientRects().length || document.hidden) return;
  dashboardTorrLastCheck = now;
  dashboardTorrPending = true;
  void torrRequest('status').then(renderDashboardTorrServer, () => renderDashboardTorrServer({})).finally(() => { dashboardTorrPending = false; });
}

function firmwareIsWorking(phase) {
  return ['checking', 'queued', 'preparing', 'flashing'].includes(phase);
}

async function requestFirmware(card, action, body, phase, failure) {
  firmwareState.phase = phase;
  renderFirmwareCard(card);
  try {
    await torrRequest(action, body);
    scheduleFirmwareStatus();
  } catch {
    firmwareState.phase = failure;
    renderFirmwareCard(card);
  }
}

function renderFirmwareCard(card) {
  if (!snapshotDeviceInfoAttempted) {
    void loadSnapshotDeviceInfo().then(device => {
      if (device && card && card.isConnected) renderFirmwareCard(card);
    });
  }
  const { phase, enabled, installed, candidate, prepared } = firmwareState || {};
  const running = firmwareIsWorking(phase);
  const update = firmwareComponentUpdate();
  const available = Boolean(update);
  const showUpdate = available && !running && !['failed', 'check_failed'].includes(phase);
  const status = ({
    checking: torrText('Проверяем версии OpenWrt…', 'Checking OpenWrt versions…'),
    queued: torrText('Проверяем образ и резервную копию…', 'Checking image and backup…'),
    preparing: torrText('Проверяем образ и резервную копию…', 'Checking image and backup…'),
    flashing: torrText('Прошивка и перезапуск…', 'Installing and restarting…'),
    failed: torrText('Обновление остановлено проверкой.', 'The upgrade was stopped by validation.'),
    check_failed: torrText('Не удалось проверить новые версии.', 'Could not check for new versions.'),
  })[phase] || (!firmwareState ? torrText('Загрузка…', 'Loading…')
    : !enabled ? torrText('Комплект восстановления не подтверждён.', 'The recovery bundle is unverified.')
    : available ? torrText('Доступна новая версия:', 'Update is available:')
    : candidate && candidate === installed ? torrText('Установлена последняя версия', 'Latest version is installed')
    : torrText('Проверьте обновления OpenWrt.', 'Check for OpenWrt updates.'));
  const install = () => {
    return; // Disk-only upgrade workflow is not qualified yet.
    if (window.confirm(torrText(
      `Установить OpenWrt SNAPSHOT ${candidate} с сохранением Tachyon? Роутер перезапустится.`,
      `Install OpenWrt SNAPSHOT ${candidate} and retain Tachyon? The router will restart.`,
    ))) void requestFirmware(card, 'firmware-upgrade', { confirm: true, revision: candidate }, 'queued', 'failed');
  };
  const check = torrButton(torrText('Проверить обновление', 'Check for updates'), !enabled || running,
    () => void requestFirmware(card, 'firmware-check', { refresh: true }, 'checking', 'check_failed'),
    false, 'button .tachyon-partial-button__icon');
  const transition = available ? installed.split('-')[0] + ' → ' + candidate.split('-')[0] : '';
  const button = torrButton(transition ? torrText('Обновить (' + transition + ')', 'Update (' + transition + ')') : torrText('Обновить OpenWrt', 'Upgrade OpenWrt'), true, install, true, 'button.cbi-button-save .tachyon-partial-button__icon');
  button.title = torrText('Обновление приостановлено: требуется подготовка образа и копии на накопителе.', 'Upgrade paused: disk-backed image and backup staging required.');
  const reinstall = torrButton(torrText('Переустановить', 'Reinstall'), true, install, true, 'button.cbi-button-save .tachyon-partial-button__icon');
  reinstall.title = torrText('Переустановка OpenWrt недоступна: нужен проверенный образ текущей сборки и сценарий восстановления.', 'OpenWrt reinstall unavailable: verified current-build image and recovery workflow required.');
  const toggle = torrButton(showFirmwareVersions ? torrText('Скрыть версии', 'Hide versions') : torrText('Версии', 'Versions'),
    !installed, () => {
      showFirmwareVersions = !showFirmwareVersions;
      if (showFirmwareVersions) void loadSnapshotCatalog();
      renderFirmwareCard(card);
      card.querySelector('[aria-controls="tachyon-openwrt-versions"]')?.focus();
    });
  toggle.setAttribute('aria-expanded', showFirmwareVersions);
  toggle.setAttribute('aria-controls', 'tachyon-openwrt-versions');
  const prefix = 'tachyon_updates-page__component__';
  const observed = snapshotRows(snapshotCatalog,installed,enabled ? candidate : '');
  const filtered = observed.filter(b => matchesVersion(snapshotLabel(b)+' '+b.hash+' '+b.date, firmwareVersionQuery));
  const pageSize = 5;
  const pages = Math.max(1, Math.ceil(filtered.length / pageSize));
  const page = Math.min(firmwareVersionPage, pages);
  function move(next) { firmwareVersionPage = next; renderFirmwareCard(card); }
  const holdReason = torrText('Установка заблокирована до проверки дисковой подготовки и сохранения патчей.', 'Installation blocked until disk staging and patch preservation are verified.');
  const rows = filtered.slice((page-1)*pageSize,page*pageSize).map(build => {
    const disabledInstall = torrButton(torrText('Установить','Install'), true, () => {});
    const label=snapshotLabel(build);
    return E('div', { class: 'tachyon-version-picker__item' }, [
      E('span', { class: 'tachyon-version-picker__tag', title: build.source==='candidate' ? torrText('Кандидат штатной проверки обновлений; установка пока заблокирована','Candidate from native update check; installation blocked') : build.source==='installed' ? torrText('Установленная версия','Installed version') : torrText('Историческая сборка: наличие образа сейчас не подтверждено','Historical build: image availability not confirmed') }, label),
      build.date ? E('span', {class:'tachyon-version-picker__date',title:torrText('Дата завершения сборки (UTC)','Build completion date (UTC)')},build.date) : snapshotDate(build.revision),
      E('span', { class: 'tachyon-version-picker__actions' }, [openwrtRevisionNotes(build),
        E('span', { title: holdReason }, disabledInstall)].filter(Boolean)),
    ]);
  });
  const versions = E('div', { id: 'tachyon-openwrt-versions', class: 'tachyon-version-picker',
    style: showFirmwareVersions ? undefined : 'display:none' }, [
    localVersionSearch('openwrt-version-search', firmwareVersionQuery, value => {
      firmwareVersionQuery = value; firmwareVersionPage = 1; renderFirmwareCard(card);
    }),
    E('div', { class: 'tachyon-version-picker__list' }, rows.length ? rows : E('div', {class:'tachyon-version-picker__empty'}, torrText('Версии не найдены','No versions found'))),
    E('div', { class:'tachyon-version-picker__pagination' }, [
      torrButton(torrText('← Назад','← Previous'), page <= 1, () => move(page-1)),
      E('span', {class:'tachyon-version-picker__page-num'}, torrText('Страница ' + page,'Page ' + page)),
      torrButton(torrText('Вперёд →','Next →'), page >= pages, () => move(page+1))
    ]),
    E('div', { class: 'tachyon-version-picker__loading' }, torrText('История сборок для текущей платформы. Наличие старых образов не подтверждено.', 'Build history for the current platform. Older image availability is not confirmed.')),
    ...(snapshotCatalogError ? [E('div',{class:'tachyon-version-picker__loading'},torrText('Каталог недоступен.','Catalog unavailable.'))] : []),
    ...(snapshotCatalogUnsupported ? [E('div',{class:'tachyon-version-picker__loading'},torrText('Для этой платформы нет подтверждённого каталога сборок.','No verified build catalog is available for this platform.'))] : [])
  ]);
  card.replaceChildren(
    E('div', { class: prefix + 'header' }, [E('div', { class: prefix + 'header-main' }, [
      E('b', { class: prefix + 'title' }, 'OpenWrt'),
      installed ? E('span', { class: prefix + 'header-version' }, 'SNAPSHOT ' + installed) : '',
    ]), E('div', { class: prefix + 'header-tools' }, [torrTool(snapshotBuildsURL, snapshotBuildsURL, '↗', 0), openwrtRevisionNotes(candidate || installed)].filter(Boolean))]),
    localComponentDetails(status, showUpdate ? '--outdated' : enabled && !running && candidate && candidate === installed && !['failed', 'check_failed'].includes(phase) ? '--latest' : '',
      showUpdate ? openwrtRevisionNotes(candidate, installed + ' → ' + candidate) : null),
    E('div', { class: prefix + 'actions' }, [
      E('div', { class: prefix + 'actions-main' }, [check, button, reinstall, toggle]), versions,
    ]),
  );
}

function scheduleFirmwareStatus() {
  if (firmwarePoll != null) return;
  firmwarePoll = window.setTimeout(async () => {
    firmwarePoll = null;
    try {
      firmwareState = await torrRequest('firmware-status');
      publishLocalComponentUpdates();
      const card = document.getElementById('tachyon-openwrt-card');
      if (card) renderFirmwareCard(card);
    } catch {
      // The panel is temporarily unavailable while the router restarts.
    }
    if (firmwareIsWorking(firmwareState?.phase)) scheduleFirmwareStatus();
  }, 2500);
}

function tachyonLocalCardVisible(id){try{const acc=typeof Dk==="function"?Dk():null;if(!acc)return true;const v=acc("tachyon","settings","show_component_"+id);if(v===void 0||v===null||v==="")return true;return String(v)==="1"||v===1}catch(e){return true}}
function mountTorrServerCard() {
  const list = document.getElementById('tachyon_updates-components');
  if (!list?.querySelector('.tachyon_updates-page__component')) return;
  // Native rendering owns this container and can replace its children on navigation.
  const showTorr = tachyonLocalCardVisible('torrserver');
  const showOpenWrt = tachyonLocalCardVisible('openwrt');
  const torrCard = list.querySelector('#' + torrServerCardId);
  if (showTorr) {
    if (!torrCard) list.appendChild(createTorrServerCard());
  } else if (torrCard) {
    torrCard.remove();
  }
  const owCard = list.querySelector('#tachyon-openwrt-card');
  if (showOpenWrt) {
    if (!owCard) {
      const card = E('div', { class: 'tachyon_updates-page__component', id: 'tachyon-openwrt-card' });
      renderFirmwareCard(card);
      list.appendChild(card);
      scheduleFirmwareStatus();
    }
  } else if (owCard) {
    owCard.remove();
  }
}

function mountLocalCards() {
  mountTorrServerCard();
  startLocalComponentChecks();
  mountDashboardTorrServer();
}

new MutationObserver(mountLocalCards).observe(document.documentElement, { childList: true, subtree: true });
mountLocalCards();
window.setInterval(mountDashboardTorrServer, 5000);
})();
