import { describe, expect, it, vi } from 'vitest';
import { resolveUpdatesFocus } from '../componentFocus';

interface Control {
  id: string;
}

describe('updates component focus after rerender', () => {
  it('restores a retained local control without an id', () => {
    const control: Control = { id: '' };
    const findById = vi.fn(() => null);
    expect(resolveUpdatesFocus(control, () => true, findById)).toBe(control);
    expect(findById).not.toHaveBeenCalled();
  });

  it('prefers the retained element over another element with the same id', () => {
    const control = { id: 'check' };
    const findById = vi.fn(() => ({ id: 'check' }));
    expect(resolveUpdatesFocus(control, () => true, findById)).toBe(control);
    expect(findById).not.toHaveBeenCalled();
  });

  it('resolves a replaced native control by id inside the container', () => {
    const previous = { id: 'check' };
    const next = { id: 'check' };
    expect(
      resolveUpdatesFocus(previous, (element) => element === next, () => next),
    ).toBe(next);
  });

  it('does not move focus outside the component container', () => {
    const previous = { id: 'check' };
    expect(resolveUpdatesFocus(previous, () => false, () => previous)).toBeNull();
  });

  it('does not look up a detached control without an id', () => {
    const findById = vi.fn(() => null);
    expect(resolveUpdatesFocus({ id: '' }, () => false, findById)).toBeNull();
    expect(findById).not.toHaveBeenCalled();
  });

  it('returns null when the native control was removed', () => {
    expect(
      resolveUpdatesFocus({ id: 'removed' }, () => false, () => null),
    ).toBeNull();
  });

  it('does not change focus when no control was active', () => {
    const findById = vi.fn(() => null);
    expect(resolveUpdatesFocus<Control>(null, () => false, findById)).toBeNull();
    expect(findById).not.toHaveBeenCalled();
  });
});
