import { describe, expect, it, vi } from 'vitest';
import { CatalogCheck } from '../catalogCheck';

function deferred<T>() {
  let resolve!: (value: T) => void;
  let reject!: (reason: Error) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

describe('independent catalogue checks', () => {
  it('deduplicates checks while keeping both cards independent', async () => {
    const firmware = new CatalogCheck<string>();
    const torrServer = new CatalogCheck<string>();
    const pending = deferred<string>();
    const load = vi.fn(() => pending.promise);
    const changed = vi.fn();

    const first = firmware.run(load, 'failed', changed);
    await firmware.run(load, 'failed', changed);
    await torrServer.run(async () => 'torr', 'failed', changed);

    expect(load).toHaveBeenCalledTimes(1);
    expect(firmware.loading).toBe(true);
    expect(torrServer.result).toBe('torr');
    pending.resolve('firmware');
    await first;
    expect(firmware.result).toBe('firmware');
    expect(firmware.loading).toBe(false);
  });

  it('isolates a rejected check and allows retry', async () => {
    const card = new CatalogCheck<string>();
    const pending = deferred<string>();
    const changed = vi.fn();
    const run = card.run(() => pending.promise, 'failed', changed);
    pending.reject(new Error('offline'));
    await run;
    expect(card.result).toBe('failed');
    expect(card.loading).toBe(false);
    await card.run(async () => 'ok', 'failed', changed);
    expect(card.result).toBe('ok');
  });

  it('ignores a previous mount response without clearing a newer check', async () => {
    const card = new CatalogCheck<string>();
    const old = deferred<string>();
    const next = deferred<string>();
    const changed = vi.fn();
    const first = card.run(() => old.promise, 'failed', changed);
    card.invalidatePending();
    const second = card.run(() => next.promise, 'failed', changed);
    old.resolve('stale');
    await first;
    expect(card.loading).toBe(true);
    expect(card.result).toBeNull();
    expect(changed).toHaveBeenCalledTimes(2);
    next.resolve('current');
    await second;
    expect(card.result).toBe('current');
    expect(changed).toHaveBeenCalledTimes(3);
  });

  it('preserves completed results but ignores an invalidated rejection', async () => {
    const card = new CatalogCheck<string>();
    const changed = vi.fn();
    await card.run(async () => 'ok', 'failed', changed);
    card.invalidatePending();
    expect(card.result).toBe('ok');

    const pending = deferred<string>();
    const run = card.run(() => pending.promise, 'failed', changed);
    card.invalidatePending();
    pending.reject(new Error('stale'));
    await run;
    expect(card.result).toBeNull();
    expect(card.loading).toBe(false);
    expect(changed).toHaveBeenCalledTimes(3);
  });
});
