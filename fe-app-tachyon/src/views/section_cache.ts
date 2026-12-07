/* eslint-disable-next-line @typescript-eslint/ban-ts-comment -- LuCI injects required globals at runtime. */
// @ts-nocheck

function createSectionCacheApi(deps) {
  const {
    fs,
    uci,
    UCI_PACKAGE,
    plainObject,
    normalizeOptionValues,
    currentSourceOptionValues,
    getRuleResolvedAction,
    readItemSettingsMap,
    normalizeDynamicListItems,
  } = deps;
  const SECTION_CACHE_DIR = '/var/run/tachyon/section-cache';

  function safeCacheSectionName(section_id) {
    return /^[A-Za-z0-9_-]+$/.test(`${section_id || ''}`);
  }

  function filteredOutboundMetadataFromCache(cache, sectionId = '') {
    const metadata = plainObject(plainObject(cache).outboundMetadata);
    const names = plainObject(metadata.names);
    const countries = plainObject(metadata.countries);
    const protocols = plainObject(metadata.protocols);
    const transports = plainObject(metadata.transports);
    const securities = plainObject(metadata.securities);
    const ports = plainObject(metadata.ports);
    const prefixes = plainObject(metadata.prefixes);
    const sources = plainObject(metadata.sources);
    const sourceIds = plainObject(metadata.source_ids);
    const sourceNames = plainObject(metadata.source_names);
    const internalHidden = plainObject(metadata.internal_hidden);
    const candidateTags = Array.isArray(cache.urltestCandidateTags)
      ? cache.urltestCandidateTags
      : [];
    const groups = plainObject(cache.urltestGroups);
    const result = {
      names: {},
      countries: {},
      protocols: {},
      transports: {},
      securities: {},
      ports: {},
      prefixes: {},
      sources: {},
      source_ids: {},
      source_names: {},
    };

    const sectionSubSourceByIndex = new Map();
    if (sectionId) {
      const secSrcRefs = normalizeOptionValues(
        uci.get(UCI_PACKAGE, sectionId, 'outbound_source_refs'),
      );
      let subIdx = 0;
      secSrcRefs.forEach((sid) => {
        const srcObj = uci.get(UCI_PACKAGE, sid);
        if (!srcObj || srcObj.enabled === '0') return;
        const stype = String(srcObj.source_type || 'subscription')
          .trim()
          .toLowerCase();
        if (stype === 'subscription' || String(srcObj.url || '').trim()) {
          subIdx += 1;
          sectionSubSourceByIndex.set(`sub:${subIdx}`, {
            id: sid,
            name: String(srcObj.name || srcObj.label || sid).trim(),
            prefix:
              srcObj.prefix_nodes === '0'
                ? ''
                : String(srcObj.node_prefix || '').trim(),
          });
        }
      });
    }

    const enrichTagSourceMeta = (tag) => {
      const rawSrc = String(result.sources[tag] || '').trim();
      if (!result.source_ids[tag] && rawSrc) {
        const mapped = sectionSubSourceByIndex.get(rawSrc.toLowerCase());
        if (mapped) {
          result.source_ids[tag] = mapped.id;
          if (!result.source_names[tag] && mapped.name) {
            result.source_names[tag] = mapped.name;
          }
          if (!result.prefixes[tag] && mapped.prefix) {
            result.prefixes[tag] = mapped.prefix;
          }
        } else if (!/^sub:\d+$/i.test(rawSrc) && rawSrc !== 'manual') {
          const srcObj = uci.get(UCI_PACKAGE, rawSrc);
          if (srcObj && srcObj['.type'] === 'outbound_source') {
            result.source_ids[tag] = rawSrc;
            const sname = String(srcObj.name || srcObj.label || rawSrc).trim();
            if (!result.source_names[tag] && sname) {
              result.source_names[tag] = sname;
            }
          }
        }
      } else if (result.source_ids[tag] && !result.source_names[tag]) {
        const sid = String(result.source_ids[tag]).trim();
        const srcObj = uci.get(UCI_PACKAGE, sid);
        if (srcObj) {
          const sname = String(srcObj.name || srcObj.label || sid).trim();
          if (sname) result.source_names[tag] = sname;
        }
      }
    };

    if (candidateTags.length > 0) {
      candidateTags.forEach((tag) => {
        tag = `${tag || ''}`;
        if (!tag || internalHidden[tag]) {
          return;
        }
        if (names[tag] != null) {
          result.names[tag] = names[tag];
        }
        if (countries[tag] != null) {
          result.countries[tag] = countries[tag];
        }
        if (protocols[tag] != null) {
          result.protocols[tag] = protocols[tag];
        }
        if (transports[tag] != null) {
          result.transports[tag] = transports[tag];
        }
        if (securities[tag] != null) {
          result.securities[tag] = securities[tag];
        }
        if (ports[tag] != null) {
          result.ports[tag] = ports[tag];
        }
        if (prefixes[tag] != null) {
          result.prefixes[tag] = prefixes[tag];
        }
        if (sources[tag] != null) {
          result.sources[tag] = sources[tag];
        }
        if (sourceIds[tag] != null) {
          result.source_ids[tag] = sourceIds[tag];
        }
        if (sourceNames[tag] != null) {
          result.source_names[tag] = sourceNames[tag];
        }
        enrichTagSourceMeta(tag);
      });
      return result;
    }

    Object.entries(names).forEach(([tag, name]) => {
      if (!groups[tag] && !internalHidden[tag]) {
        result.names[tag] = name;
      }
    });
    Object.entries(countries).forEach(([tag, country]) => {
      if (!groups[tag] && !internalHidden[tag]) {
        result.countries[tag] = country;
      }
    });
    Object.entries(protocols).forEach(([tag, protocol]) => {
      if (!groups[tag] && !internalHidden[tag]) {
        result.protocols[tag] = protocol;
      }
    });
    Object.entries(transports).forEach(([tag, transport]) => {
      if (!groups[tag] && !internalHidden[tag]) {
        result.transports[tag] = transport;
      }
    });
    Object.entries(securities).forEach(([tag, security]) => {
      if (!groups[tag] && !internalHidden[tag]) {
        result.securities[tag] = security;
      }
    });
    Object.entries(ports).forEach(([tag, port]) => {
      if (!groups[tag] && !internalHidden[tag]) {
        result.ports[tag] = port;
      }
    });
    Object.entries(prefixes).forEach(([tag, prefix]) => {
      if (!groups[tag] && !internalHidden[tag]) {
        result.prefixes[tag] = prefix;
      }
    });
    Object.entries(sources).forEach(([tag, source]) => {
      if (!groups[tag] && !internalHidden[tag]) {
        result.sources[tag] = source;
      }
    });
    Object.entries(sourceIds).forEach(([tag, sourceId]) => {
      if (!groups[tag] && !internalHidden[tag]) {
        result.source_ids[tag] = sourceId;
      }
    });
    Object.entries(sourceNames).forEach(([tag, sourceName]) => {
      if (!groups[tag] && !internalHidden[tag]) {
        result.source_names[tag] = sourceName;
      }
    });
    Object.keys(result.names).forEach(enrichTagSourceMeta);

    return result;
  }

  function emptySectionCacheMetadata() {
    return {
      names: {},
      countries: {},
      protocols: {},
      transports: {},
      securities: {},
      ports: {},
      prefixes: {},
      sources: {},
      source_ids: {},
      source_names: {},
    };
  }

  function readSingleSectionCacheMetadata(targetId) {
    if (!safeCacheSectionName(targetId)) {
      return Promise.resolve(emptySectionCacheMetadata());
    }

    const cachePath = `${SECTION_CACHE_DIR}/${targetId}.json`;
    const isNotFoundErr = (err) => {
      const msg = `${String((err && err.name) || '')} ${String(
        (err && err.message) || err || '',
      )}`;
      return /NotFoundError|ENOENT|No such file or directory|Object not found|-32000/i.test(
        msg,
      );
    };
    return fs
      .read(cachePath)
      .catch((err) => {
        if (isNotFoundErr(err)) return '{}';
        return typeof fs.read_direct === 'function'
          ? fs.read_direct(cachePath, 'text')
          : typeof fs.exec_direct === 'function'
            ? fs.exec_direct('/bin/cat', [cachePath], 'text')
            : fs
                .exec('/bin/cat', [cachePath])
                .then((res) => (res && res.stdout) || '{}');
      })
      .then((raw) =>
        filteredOutboundMetadataFromCache(JSON.parse(raw || '{}'), targetId),
      )
      .catch(() => emptySectionCacheMetadata());
  }

  function resolveEffectiveSectionOutboundSourceIds(section_id) {
    const targetId = section_id || 'Main';
    const dpiTypes = new Set(['desync']);
    const isNonDpiSource = (srcObj) => {
      if (!srcObj || srcObj.enabled === '0') return false;
      const stype = String(srcObj.source_type || 'subscription')
        .trim()
        .toLowerCase();
      return !dpiTypes.has(stype);
    };
    const allSources = (
      uci.sections(UCI_PACKAGE, 'outbound_source') || []
    ).filter((s) => s && s['.name'] && s.enabled !== '0');
    const allNonDpiSourceIds = allSources
      .filter(isNonDpiSource)
      .map((s) => s['.name']);

    const rawSourceRefs = currentSourceOptionValues(
      targetId,
      'outbound_source_refs',
    );
    const resultIds = [];
    const seen = new Set();
    const addSourceId = (id) => {
      const sid = `${id || ''}`.trim();
      if (!sid || seen.has(sid)) return;
      if (uci.get(UCI_PACKAGE, sid, 'enabled') === '0') return;
      seen.add(sid);
      resultIds.push(sid);
    };

    rawSourceRefs.forEach(addSourceId);

    const memberIds =
      getRuleResolvedAction(targetId) === 'group'
        ? currentSourceOptionValues(targetId, 'group_members')
        : [];
    memberIds.forEach((mId) => {
      normalizeOptionValues(
        uci.get(UCI_PACKAGE, mId, 'outbound_source_refs'),
      ).forEach(addSourceId);
    });

    const addGroupById = (grpId) => {
      const gid = `${grpId || ''}`.trim();
      if (!gid) return;
      const grp = uci.get(UCI_PACKAGE, gid);
      if (!grp || grp.enabled === '0') return;
      const gSrcs = [
        ...normalizeOptionValues(grp.primary_refs),
        ...normalizeOptionValues(grp.backup_refs),
        ...normalizeOptionValues(grp.source_refs),
      ];
      if (gSrcs.length === 0 || gSrcs.includes('*')) {
        allNonDpiSourceIds.forEach(addSourceId);
      } else {
        gSrcs.forEach(addSourceId);
      }
    };

    [
      ...currentSourceOptionValues(targetId, 'outbound_group_ref'),
      ...currentSourceOptionValues(targetId, 'outbound_group_refs'),
    ].forEach(addGroupById);

    const hasExplicitNonDpi = resultIds.some((sid) =>
      isNonDpiSource(uci.get(UCI_PACKAGE, sid)),
    );

    const balSettingsMap = readItemSettingsMap(targetId, 'balancer_settings');
    currentSourceOptionValues(targetId, 'balancer_refs').forEach((balId) => {
      const bid = `${balId || ''}`.trim();
      if (!bid) return;
      const bal = uci.get(UCI_PACKAGE, bid);
      if (!bal || bal.enabled === '0') return;
      const balSrcs = normalizeOptionValues(bal.source_refs);
      const balGrps = normalizeOptionValues(bal.group_refs);
      const balSt = (balSettingsMap && balSettingsMap[bid]) || {};
      const balLvls = normalizeDynamicListItems(
        balSt.outbound_group_levels ||
          uci.get(UCI_PACKAGE, targetId, 'outbound_group_levels') ||
          bal.outbound_group_levels ||
          [],
      );
      if (!hasExplicitNonDpi) {
        balSrcs.forEach(addSourceId);
        balGrps.forEach(addGroupById);
      }
      let addedFromPrefixes = false;
      if (!hasExplicitNonDpi && balSrcs.length === 0 && balGrps.length === 0) {
        const effMode = String(
          balSt.filter_mode ||
            balSt.urltest_filter_mode ||
            bal.filter_mode ||
            bal.urltest_filter_mode ||
            '',
        )
          .trim()
          .toLowerCase();
        if (effMode !== 'disabled' && effMode !== 'exclude') {
          let incPfxs = normalizeDynamicListItems(
            balSt.include_prefixes || balSt.urltest_include_prefixes || [],
          );
          if (incPfxs.length === 0) {
            incPfxs = normalizeDynamicListItems(
              bal.include_prefixes || bal.urltest_include_prefixes || [],
            );
          }
          if (incPfxs.length > 0) {
            const pfxSet = new Set(
              incPfxs
                .map((p) =>
                  String(p || '')
                    .trim()
                    .replace(/^\[|\]$/g, '')
                    .toLowerCase(),
                )
                .filter(Boolean),
            );
            allSources.forEach((src) => {
              if (!isNonDpiSource(src)) return;
              const sidL = String(src['.name'] || '')
                .trim()
                .toLowerCase();
              const snameL = String(src.name || src.label || '')
                .trim()
                .toLowerCase();
              const spfxL = String(src.node_prefix || '')
                .trim()
                .toLowerCase();
              if (
                (sidL && pfxSet.has(sidL)) ||
                (snameL && pfxSet.has(snameL)) ||
                (spfxL && pfxSet.has(spfxL))
              ) {
                addSourceId(src['.name']);
                addedFromPrefixes = true;
              }
            });
          }
        }
        if (!addedFromPrefixes && balLvls.length === 0) {
          allNonDpiSourceIds.forEach(addSourceId);
        }
      }
      balLvls.forEach((lvlRef) => {
        const ref = String(lvlRef || '').trim();
        if (!ref || ref.toLowerCase() === 'direct') return;
        if (!ref.startsWith('srv:')) {
          const refSec = uci.get(UCI_PACKAGE, ref);
          if (refSec && refSec['.type'] === 'outbound_source') {
            addSourceId(ref);
            return;
          }
          if (refSec && refSec['.type'] === 'outbound_group') {
            addGroupById(ref);
            return;
          }
        }
        if (!hasExplicitNonDpi) {
          allNonDpiSourceIds.forEach(addSourceId);
        }
      });
    });

    return {
      rawSourceRefs,
      effectiveSourceIds: resultIds,
      memberIds,
    };
  }

  function readOutboundMetadataFromSectionCache(section_id) {
    const targetId = section_id || 'Main';
    const { rawSourceRefs, effectiveSourceIds, memberIds } =
      resolveEffectiveSectionOutboundSourceIds(targetId);
    const hasSourceConstraint =
      rawSourceRefs.length > 0 || effectiveSourceIds.length > 0;
    const allowedSourcesLower = new Set();
    const allowedPrefixesLower = new Set();
    effectiveSourceIds.forEach((id) => {
      allowedSourcesLower.add(String(id).toLowerCase());
      const url = String(uci.get(UCI_PACKAGE, id, 'url') || '').trim();
      if (url) allowedSourcesLower.add(url.toLowerCase());
      const name = String(
        uci.get(UCI_PACKAGE, id, 'name') ||
          uci.get(UCI_PACKAGE, id, 'label') ||
          '',
      ).trim();
      if (name) {
        allowedSourcesLower.add(name.toLowerCase());
        allowedPrefixesLower.add(name.toLowerCase());
      }
      const prefix = String(
        uci.get(UCI_PACKAGE, id, 'node_prefix') || '',
      ).trim();
      if (prefix) allowedPrefixesLower.add(prefix.toLowerCase());
    });

    const filterMetaByAllowedSources = (meta, isTargetSectionCache = false) => {
      if (!meta || !hasSourceConstraint) return meta;
      if (effectiveSourceIds.length === 0) {
        return emptySectionCacheMetadata();
      }
      const hasAnySourceTag =
        Object.keys(meta.sources || {}).length > 0 ||
        Object.keys(meta.source_ids || {}).length > 0 ||
        Object.keys(meta.source_names || {}).length > 0 ||
        Object.keys(meta.prefixes || {}).length > 0;
      if (!hasAnySourceTag) {
        return isTargetSectionCache ? meta : emptySectionCacheMetadata();
      }
      const out = emptySectionCacheMetadata();
      Object.keys(meta.names || {}).forEach((tag) => {
        const src = String((meta.sources && meta.sources[tag]) || '').trim();
        const srcId = String(
          (meta.source_ids && meta.source_ids[tag]) || '',
        ).trim();
        const srcName = String(
          (meta.source_names && meta.source_names[tag]) || '',
        ).trim();
        const pfx = String((meta.prefixes && meta.prefixes[tag]) || '').trim();
        const matched =
          (!src && !srcId && !srcName && !pfx && isTargetSectionCache) ||
          (srcId && allowedSourcesLower.has(srcId.toLowerCase())) ||
          (srcName &&
            (allowedSourcesLower.has(srcName.toLowerCase()) ||
              allowedPrefixesLower.has(srcName.toLowerCase()))) ||
          (src && allowedSourcesLower.has(src.toLowerCase())) ||
          (pfx && allowedPrefixesLower.has(pfx.toLowerCase())) ||
          (isTargetSectionCache &&
            !srcId &&
            !srcName &&
            !pfx &&
            /^sub:\d+$/i.test(src));
        if (matched) {
          out.names[tag] = meta.names[tag];
          if (meta.countries && meta.countries[tag] != null)
            out.countries[tag] = meta.countries[tag];
          if (meta.protocols && meta.protocols[tag] != null)
            out.protocols[tag] = meta.protocols[tag];
          if (meta.transports && meta.transports[tag] != null)
            out.transports[tag] = meta.transports[tag];
          if (meta.securities && meta.securities[tag] != null)
            out.securities[tag] = meta.securities[tag];
          if (meta.ports && meta.ports[tag] != null)
            out.ports[tag] = meta.ports[tag];
          if (meta.prefixes && meta.prefixes[tag] != null)
            out.prefixes[tag] = meta.prefixes[tag];
          if (meta.sources && meta.sources[tag] != null)
            out.sources[tag] = meta.sources[tag];
          if (meta.source_ids && meta.source_ids[tag] != null)
            out.source_ids[tag] = meta.source_ids[tag];
          if (meta.source_names && meta.source_names[tag] != null)
            out.source_names[tag] = meta.source_names[tag];
        }
      });
      return out;
    };

    const otherSectionIds = (uci.sections(UCI_PACKAGE, 'section') || [])
      .map((s) => s && s['.name'])
      .filter((id) => id && id !== targetId && safeCacheSectionName(id));
    const fallbackSectionIds = [
      ...new Set([...memberIds, 'Main', ...otherSectionIds]),
    ].filter((id) => id && id !== targetId && safeCacheSectionName(id));

    return readSingleSectionCacheMetadata(targetId)
      .then((targetMeta) => filterMetaByAllowedSources(targetMeta, true))
      .then((filteredTargetMeta) => {
        const coveredSourceIds = new Set();
        Object.values(filteredTargetMeta.source_ids || {}).forEach((sid) => {
          if (sid) coveredSourceIds.add(String(sid).toLowerCase());
        });
        const allSourcesCovered =
          effectiveSourceIds.length > 0 &&
          effectiveSourceIds.every((sid) =>
            coveredSourceIds.has(String(sid).toLowerCase()),
          );
        if (
          Object.keys(filteredTargetMeta.names || {}).length > 0 &&
          (allSourcesCovered || fallbackSectionIds.length === 0)
        ) {
          return filteredTargetMeta;
        }

        if (fallbackSectionIds.length === 0) {
          return filteredTargetMeta;
        }

        return Promise.all(
          fallbackSectionIds.map((secId) =>
            readSingleSectionCacheMetadata(secId).then((m) =>
              filterMetaByAllowedSources(m, memberIds.includes(secId)),
            ),
          ),
        ).then((extraMetaList) => {
          const merged = emptySectionCacheMetadata();
          const seenSourceServerKey = new Set();
          const appendMeta = (meta) => {
            if (!meta || !meta.names) return;
            Object.keys(meta.names).forEach((tag) => {
              const name = String(meta.names[tag] || '').trim();
              const sid = String(
                (meta.source_ids && meta.source_ids[tag]) ||
                  (meta.source_names && meta.source_names[tag]) ||
                  (meta.prefixes && meta.prefixes[tag]) ||
                  (meta.sources && meta.sources[tag]) ||
                  '',
              )
                .trim()
                .toLowerCase();
              const proto = String(
                (meta.protocols && meta.protocols[tag]) || '',
              )
                .trim()
                .toLowerCase();
              const port = String((meta.ports && meta.ports[tag]) || '').trim();
              const dedupKey = `${sid}|${name}|${proto}|${port}`;
              if (name && seenSourceServerKey.has(dedupKey)) return;
              if (name) seenSourceServerKey.add(dedupKey);
              const targetTag =
                merged.names[tag] != null
                  ? `${tag}_${seenSourceServerKey.size}`
                  : tag;
              merged.names[targetTag] = meta.names[tag];
              if (meta.countries && meta.countries[tag] != null)
                merged.countries[targetTag] = meta.countries[tag];
              if (meta.protocols && meta.protocols[tag] != null)
                merged.protocols[targetTag] = meta.protocols[tag];
              if (meta.transports && meta.transports[tag] != null)
                merged.transports[targetTag] = meta.transports[tag];
              if (meta.securities && meta.securities[tag] != null)
                merged.securities[targetTag] = meta.securities[tag];
              if (meta.ports && meta.ports[tag] != null)
                merged.ports[targetTag] = meta.ports[tag];
              if (meta.prefixes && meta.prefixes[tag] != null)
                merged.prefixes[targetTag] = meta.prefixes[tag];
              if (meta.sources && meta.sources[tag] != null)
                merged.sources[targetTag] = meta.sources[tag];
              if (meta.source_ids && meta.source_ids[tag] != null)
                merged.source_ids[targetTag] = meta.source_ids[tag];
              if (meta.source_names && meta.source_names[tag] != null)
                merged.source_names[targetTag] = meta.source_names[tag];
            });
          };
          appendMeta(filteredTargetMeta);
          extraMetaList.forEach(appendMeta);
          return merged;
        });
      });
  }

  return {
    emptySectionCacheMetadata,
    resolveEffectiveSectionOutboundSourceIds,
    readOutboundMetadataFromSectionCache,
  };
}

export default { createSectionCacheApi };
