import { describe, expect, it, vi } from 'vitest';
import { resolveUpdatesFocus } from '../componentFocus';

interface Control {
  id: string;
}

describe('updates component focus after rerender', () => {
  it('restores a retained local control without an id', () => {
    const control: Control = { id: '' };
    const findById = vi.fn(() => null);
    const result = resolveUpdatesFocus(control, () => true, findById);
    expect(result).toBe(control);
    expect(findById).not.toHaveBeenCalled();
  });

  it('prefers retained identity over a duplicate id', () => {
    const control = { id: 'check' };
    const findById = vi.fn(() => ({ id: 'check' }));
    const result = resolveUpdatesFocus(control, () => true, findById);
    expect(result).toBe(control);
    expect(findById).not.toHaveBeenCalled();
  });

  it('resolves a replaced native control inside the container', () => {
    const previous = { id: 'check' };
    const next = { id: 'check' };
    const contains = (element: Control) => element === next;
    const result = resolveUpdatesFocus(previous, contains, () => next);
    expect(result).toBe(next);
  });

  it('does not move focus outside the component container', () => {
    const previous = { id: 'check' };
    const outside = () => false;
    const find = () => previous;
    const result = resolveUpdatesFocus(previous, outside, find);
    expect(result).toBeNull();
  });

  it('does not look up a detached control without an id', () => {
    const findById = vi.fn(() => null);
    const result = resolveUpdatesFocus({ id: '' }, () => false, findById);
    expect(result).toBeNull();
    expect(findById).not.toHaveBeenCalled();
  });

  it('returns null when the native control was removed', () => {
    const removed = { id: 'removed' };
    const outside = () => false;
    const find = () => null;
    const result = resolveUpdatesFocus(removed, outside, find);
    expect(result).toBeNull();
  });

  it('does not change focus when no control was active', () => {
    const findById = vi.fn(() => null);
    const result = resolveUpdatesFocus<Control>(null, () => false, findById);
    expect(result).toBeNull();
    expect(findById).not.toHaveBeenCalled();
  });
});
