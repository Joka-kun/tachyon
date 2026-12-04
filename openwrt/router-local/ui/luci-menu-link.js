/* tachyon-local-luci-menu:v1 */
(() => {
  const route = /\/admin\/services\/tachyon\/?$/;
  const panel = new URL(window.location.href);
  panel.protocol = 'http:';
  panel.port = '1680';
  panel.pathname = '/';
  panel.search = '';
  panel.hash = '';

  function wireLink(link) {
    if (link.dataset.tachyonNewTab) return true;
    const url = new URL(link.href, window.location.href);
    if (url.origin !== window.location.origin || !route.test(url.pathname)) return false;
    link.dataset.tachyonNewTab = '1';
    link.href = panel.href;
    link.target = '_blank';
    link.rel = 'noopener noreferrer';
    return true;
  }

  function wireAddedLinks(node) {
    if (node.nodeType !== 1) return;
    if (node.matches('a[href]')) wireLink(node);
    node.querySelectorAll('a[href]').forEach(wireLink);
  }

  wireAddedLinks(document.documentElement);
  new MutationObserver(records => {
    for (const { addedNodes } of records) addedNodes.forEach(wireAddedLinks);
  }).observe(document.documentElement, { childList: true, subtree: true });
  document.addEventListener('click', event => {
    const link = event.target.closest?.('a[href]');
    if (link && wireLink(link)) event.stopImmediatePropagation();
  }, true);
})();
