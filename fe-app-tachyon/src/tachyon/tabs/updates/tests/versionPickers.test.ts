import { describe, expect, it, vi } from 'vitest';
import type { Tachyon } from '../../../types';
import { VersionPickers } from '../versionPickers';

const messages = {
  unavailable: 'unavailable',
  empty: 'empty',
  failed: 'failed',
};

function release(tag: string): Tachyon.ComponentRelease {
  return { tag, name: tag, published: '', prerelease: false, release_url: '' };
}

describe('independent component version pickers', () => {
  it('asks the backend again on revisiting the same page or reopening', async () => {
    const pickers = new VersionPickers();
    const changed = vi.fn();
    const fetchPage = vi
      .fn(async () => ({ success: true as const, data: [release('v3')] }))
      .mockResolvedValueOnce({ success: true, data: [release('v1')] })
      .mockResolvedValueOnce({ success: true, data: [release('v2')] });
    const first = pickers.open('tachyon');
    await pickers.load('tachyon', 1, fetchPage, messages, changed);
    expect(first.releases[0].tag).toBe('v1');
    await pickers.load('tachyon', 1, fetchPage, messages, changed);
    expect(first.releases[0].tag).toBe('v2');
    pickers.close('tachyon');
    const reopened = pickers.open('tachyon');
    await pickers.load('tachyon', 1, fetchPage, messages, changed);
    expect(reopened.releases[0].tag).toBe('v3');
    expect(fetchPage).toHaveBeenCalledTimes(3);
    expect(changed).toHaveBeenCalledTimes(6);
  });

  it('ignores a pending response after reopening while a new load runs', async () => {
    const pickers = new VersionPickers();
    const changed = vi.fn();
    type Result = Tachyon.MethodResponse<Tachyon.ComponentRelease[]>;
    let resolveOld!: (result: Result) => void;
    let resolveNew!: (result: Result) => void;
    const old = new Promise<Result>((resolve) => {
      resolveOld = resolve;
    });
    const next = new Promise<Result>((resolve) => {
      resolveNew = resolve;
    });
    pickers.open('tachyon');
    const first = pickers.load('tachyon', 1, () => old, messages, changed);
    pickers.close('tachyon');
    const state = pickers.open('tachyon');
    const second = pickers.load('tachyon', 1, () => next, messages, changed);
    resolveOld({ success: true, data: [release('old')] });
    await first;
    expect(state.loading).toBe(true);
    expect(state.releases).toEqual([]);
    expect(changed).toHaveBeenCalledTimes(2);
    resolveNew({ success: true, data: [release('new')] });
    await second;
    expect(state.releases[0].tag).toBe('new');
    expect(state.loading).toBe(false);
    expect(changed).toHaveBeenCalledTimes(3);
  });

  it('distinguishes empty, failed and successful retry without cached data', async () => {
    const pickers = new VersionPickers();
    const changed = vi.fn();
    const state = pickers.open('tachyon-core');
    const load = (
      fetchPage: () => Promise<
        Tachyon.MethodResponse<Tachyon.ComponentRelease[]>
      >,
    ) => pickers.load('tachyon-core', 1, fetchPage, messages, changed);
    await load(async () => ({ success: false, error: 'offline' }));
    expect(state.error).toBe('offline');
    expect(state.loading).toBe(false);
    await load(async () => ({ success: true, data: [] }));
    expect(state.error).toBe('empty');
    await load(async () => {
      throw new Error('transport');
    });
    expect(state.error).toBe('failed');
    await load(async () => ({ success: true, data: [release('fresh')] }));
    expect(state.error).toBeNull();
    expect(state.releases[0].tag).toBe('fresh');
  });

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
