'use strict';
'require baseclass';
'require rpc';
'require uci';

var getTime = rpc.declare({object: 'luci', method: 'getUnixtime', expect: {result: 0}});
var getLuCI = rpc.declare({object: 'luci', method: 'getVersion'});
var getBoard = rpc.declare({object: 'system', method: 'board'});
var getSystem = rpc.declare({object: 'system', method: 'info'});

function formatLocalTime(time) {
    if (!time) return null;
    var date = new Date(time * 1000);
    var zone = (uci.get('system', '@system[0]', 'zonename') || 'UTC').replaceAll(' ', '_');
    var style = uci.get('system', '@system[0]', 'clock_timestyle');
    var cycle = uci.get('system', '@system[0]', 'clock_hourcycle');
    var options = {dateStyle: 'medium', timeStyle: style && style !== '0' ? 'full' : 'long', timeZone: zone};
    if (['h11', 'h12', 'h23', 'h24'].indexOf(cycle) >= 0) options.hourCycle = cycle;
    try {
        return new Intl.DateTimeFormat(undefined, options).format(date);
    } catch (e) {
        return date.toUTCString();
    }
}

return baseclass.extend({
    title: _('System'),
    load: function() {
        return Promise.all([
            L.resolveDefault(getBoard(), {}),
            L.resolveDefault(getSystem(), {}),
            L.resolveDefault(getLuCI(), {revision: _('unknown version'), branch: 'LuCI'}),
            L.resolveDefault(getTime(), 0),
            L.resolveDefault(uci.load('system'), null),
        ]);
    },
    render: function(data) {
        var board = data[0], system = data[1], luci = data[2], release = board.release || {};
        var fields = [
            [_('Hostname'), board.hostname],
            [_('Model'), board.model],
            [_('Architecture'), board.system],
            [_('Target Platform'), release.target],
            [_('Firmware Version'), [release.description, [luci.branch, luci.revision].filter(Boolean).join(' ')].filter(Boolean).join(' / ')],
            [_('Kernel Version'), board.kernel],
            [_('Local Time'), formatLocalTime(data[3])],
            [_('Uptime'), system.uptime ? '%t'.format(system.uptime) : null],
            [_('Load Average'), Array.isArray(system.load)
                ? system.load.map(function(sample) { return (sample / 65535).toFixed(2); }).join(', ') : null],
        ];
        return E('table', {class: 'table'}, fields.map(function(field) {
            return E('tr', {class: 'tr'}, [
                E('td', {class: 'td left', width: '33%'}, field[0]),
                E('td', {class: 'td left'}, field[1] == null ? '?' : field[1]),
            ]);
        }));
    },
});
