import { describe, expect, it, vi } from 'vitest';
import sectionCache from '../../views/section_cache';

describe('section cache metadata', () => {
  it('returns stable empty metadata when a section cache is absent', async () => {
    const missing = new Error('not found');
    missing.name = 'NotFoundError';
    const fs = {
      read: vi.fn().mockRejectedValue(missing),
    };
    const uci = {
      get: vi.fn(() => null),
      sections: vi.fn(() => []),
    };
    const api = sectionCache.createSectionCacheApi({
      fs,
      uci,
      UCI_PACKAGE: 'tachyon',
      plainObject: (value) =>
        value && typeof value === 'object' && !Array.isArray(value)
          ? value
          : {},
      normalizeOptionValues: (value) =>
        Array.isArray(value) ? value : value == null ? [] : [value],
      currentSourceOptionValues: () => [],
      getRuleResolvedAction: () => '',
      readItemSettingsMap: () => ({}),
      normalizeDynamicListItems: (value) => (Array.isArray(value) ? value : []),
    });

    await expect(
      api.readOutboundMetadataFromSectionCache('Main'),
    ).resolves.toEqual(api.emptySectionCacheMetadata());
    expect(fs.read).toHaveBeenCalledWith(
      '/var/run/tachyon/section-cache/Main.json',
    );
  });
});
