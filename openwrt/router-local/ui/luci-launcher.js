'use strict';
'require view';

return view.extend({
  render: function() {
    var panel = new URL(window.location.href);
    panel.protocol = 'http:';
    panel.port = '1680';
    panel.pathname = '/';
    panel.search = '';
    panel.hash = '';
    var ru = (document.documentElement.lang || '').toLowerCase().startsWith('ru');
    return E('div', { class: 'cbi-section' }, [
      E('h2', {}, 'Tachyon'),
      E('a', {
        class: 'cbi-button cbi-button-apply',
        href: panel.href,
        target: '_blank',
        rel: 'noopener noreferrer',
      }, ru ? 'Открыть в новой вкладке' : 'Open in new tab'),
    ]);
  },
  handleSaveApply: null,
  handleSave: null,
  handleReset: null,
});
