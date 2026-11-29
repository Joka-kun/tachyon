import { describe, expect, it } from 'vitest';
import { VersionPickers } from '../versionPickers';

describe('independent component version pickers', () => {
  it('keeps pages, loading and errors independent', () => {
    const pickers = new VersionPickers();
    const tachyon = pickers.open('tachyon');
    const core = pickers.open('tachyon-core');
    const request = pickers.begin('tachyon', 2)!;
    request.state.loading = true;
    request.state.error = 'test';
    expect(core.page).toBe(1);
    expect(core.loading).toBe(false);
    expect(core.error).toBeNull();
    expect(tachyon.page).toBe(2);
    expect(request.current()).toBe(true);
    pickers.close('tachyon');
    expect(pickers.get('tachyon-core')).toBe(core);
    expect(request.current()).toBe(false);
  });

  it('rejects stale requests even when reopening the same page', () => {
    const pickers = new VersionPickers();
    pickers.open('tachyon');
    const first = pickers.begin('tachyon', 1)!;
    const second = pickers.begin('tachyon', 1)!;
    expect(first.current()).toBe(false);
    expect(second.current()).toBe(true);
    pickers.close('tachyon');
    pickers.open('tachyon');
    expect(second.current()).toBe(false);
    expect(pickers.begin('tachyon', 1)!.current()).toBe(true);
  });

  it('clears only on unmount and rejects invalid pages', () => {
    const pickers = new VersionPickers();
    expect(pickers.begin('tachyon', 1)).toBeUndefined();
    pickers.open('tachyon');
    pickers.open('tachyon-core');
    expect(pickers.begin('tachyon', 0)).toBeUndefined();
    expect(pickers.begin('tachyon', NaN)).toBeUndefined();
    const core = pickers.begin('tachyon-core', 1)!;
    pickers.clear();
    expect(core.current()).toBe(false);
    expect(pickers.get('tachyon')).toBeUndefined();
  });
});
