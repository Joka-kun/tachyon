import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
  renderCatalogCard,
  renderComponentCardAction,
  renderComponentCardActionRow,
  renderComponentCardFrame,
} from '../partials/renderComponentCardFrame';

const renderButton = vi.hoisted(() => vi.fn());

vi.mock('../../../../partials/button/renderButton', () => ({ renderButton }));

interface TestNode {
  id?: string;
  tag: string;
  attrs: Record<string, unknown>;
  children: TestNode[] | string;
}

describe('shared native update card frame', () => {
  beforeEach(() => {
    vi.stubGlobal(
      'E',
      (
        tag: string,
        attrs: Record<string, unknown>,
        children: TestNode[] | string = [],
      ): TestNode => ({ tag, attrs, children }),
    );
    renderButton.mockImplementation(() => ({
      tag: 'button',
      attrs: {},
      children: [],
    }));
  });

  afterEach(() => {
    vi.unstubAllGlobals();
    renderButton.mockReset();
  });

  function render(
    id: string,
    loading = false,
    disabled = false,
    version?: string,
  ) {
    const onCheck = vi.fn();
    const details = [{ tag: 'div', attrs: {}, children: 'details' }];
    const root = renderCatalogCard({
      id,
      title: id,
      version,
      details: details as unknown as Node[],
      actionText: 'Check',
      loading,
      disabled,
      onCheck,
    }) as unknown as TestNode;
    const [header, body, actions] = root.children as TestNode[];
    const [main] = header.children as TestNode[];
    const [actionRow] = actions.children as TestNode[];
    const [button] = actionRow.children as TestNode[];
    return { root, header: main, body, button, onCheck, details };
  }

  it('uses the same frame and independent stable action ids', () => {
    const openwrt = render('openwrt', false, false, '25.12');
    const torrserver = render('torrserver');
    expect(openwrt.root.attrs.class).toBe(torrserver.root.attrs.class);
    expect(openwrt.root.attrs.id).toBe('openwrt');
    expect(torrserver.root.attrs.id).toBe('torrserver');
    expect(openwrt.button.id).toBe('openwrt-check');
    expect(torrserver.button.id).toBe('torrserver-check');
    expect(render('openwrt').button.id).toBe(openwrt.button.id);
    expect(openwrt.header.children).toHaveLength(2);
    expect(torrserver.header.children).toHaveLength(1);
    expect(openwrt.body.children).toBe(openwrt.details);
  });

  it.each(['tachyon', 'tachyon-core'])(
    'preserves version, badge, tools and supplied action rows for %s',
    (component) => {
      const badge = E('span', {}, 'badge');
      const tool = E('a', {}, 'release');
      const details = [E('div', {}, 'details')];
      const actions = [E('div', {}, 'actions'), E('div', {}, 'versions')];
      const card = renderComponentCardFrame({
        id: component,
        title: component,
        version: '2.0',
        badge,
        headerTools: [tool],
        details,
        actions,
      }) as unknown as TestNode;
      const [header, body, footer] = card.children as TestNode[];
      const [main, tools] = header.children as TestNode[];
      const nodes = main.children as TestNode[];
      expect(card.attrs.id).toBe(component);
      expect(card.attrs.class).toBe(render('openwrt').root.attrs.class);
      expect(nodes[1]).toBe(badge);
      expect(nodes[2].attrs.title).toBe('2.0');
      expect(tools.children).toEqual([tool]);
      expect(body.children).toBe(details);
      expect(footer.children).toBe(actions);
    },
  );

  it('omits empty optional sections without losing the action container', () => {
    const card = renderComponentCardFrame({
      id: 'core',
      title: 'Core',
      details: [],
      actions: [],
    }) as unknown as TestNode;
    const [header, footer] = card.children as TestNode[];
    expect(card.children).toHaveLength(2);
    expect(header.children).toHaveLength(1);
    expect(footer.attrs.class).toBe('tachyon_updates-page__component__actions');
  });

  it('shares stable identity, action styling and lock state across managed cards', () => {
    const onClick = vi.fn();
    const props = {
      id: 'tachyon-component-tachyon-install',
      text: 'Install',
      classNames: ['cbi-button-save'],
      onClick,
    };
    const first = renderComponentCardAction(props);
    const blocked = renderComponentCardAction({ ...props, blocked: true });
    expect(first.id).toBe(blocked.id);
    expect(renderButton).toHaveBeenLastCalledWith({
      text: 'Install',
      classNames: ['cbi-button-save'],
      onClick,
      disabled: true,
    });
    const row = renderComponentCardActionRow([
      first,
      blocked,
    ]) as unknown as TestNode;
    expect(row.attrs.class).toBe(
      'tachyon_updates-page__component__actions-main',
    );
    expect(row.children).toEqual([first, blocked]);
  });

  it.each([
    [false, false, false],
    [true, false, true],
    [false, true, true],
  ])(
    'passes independent loading and disabled state',
    (loading, disabled, expected) => {
      const { onCheck } = render('card', loading, disabled);
      expect(renderButton).toHaveBeenLastCalledWith({
        text: 'Check',
        loading,
        disabled: expected,
        onClick: onCheck,
      });
    },
  );
});
