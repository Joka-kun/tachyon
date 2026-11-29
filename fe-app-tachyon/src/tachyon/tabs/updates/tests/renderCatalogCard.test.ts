import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { renderCatalogCard } from '../partials/renderCatalogCard';

const renderButton = vi.hoisted(() => vi.fn());

vi.mock('../../../../partials/button/renderButton', () => ({ renderButton }));

interface TestNode {
  id?: string;
  tag: string;
  attrs: Record<string, unknown>;
  children: TestNode[] | string;
}

describe('native catalogue card frame', () => {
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
    const [button] = actions.children as TestNode[];
    return { root, header, body, button, onCheck, details };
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

  it.each([
    [false, false, false],
    [true, false, true],
    [false, true, true],
  ])('passes independent loading and disabled state', (loading, disabled, expected) => {
    const { onCheck } = render('card', loading, disabled);
    expect(renderButton).toHaveBeenLastCalledWith({
      text: 'Check',
      loading,
      disabled: expected,
      onClick: onCheck,
    });
  });
});
