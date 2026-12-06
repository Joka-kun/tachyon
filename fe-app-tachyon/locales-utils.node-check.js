import assert from 'node:assert/strict';
import { copyFile, mkdir, mkdtemp, readFile, rm, stat, utimes, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { spawnSync } from 'node:child_process';
import { copyLocaleIfChanged, writeLocaleIfChanged } from './locales-utils.js';
import { extractTranslationKeys } from './translation-keys.js';

function locale(date, body = 'msgid "Hello"\nmsgstr "Привет"\n') {
    return 'msgid ""\nmsgstr ""\n' +
        '"POT-Creation-Date: ' + date + '\\n"\n' +
        '"PO-Revision-Date: ' + date + '\\n"\n\n' + body;
}

test('locale regeneration preserves bytes and mtime only for unchanged content', async () => {
    const dir = await mkdtemp(join(tmpdir(), 'tachyon-locale-'));
    try {
        const path = join(dir, 'test.po');
        const original = locale('2026-01-01 00:00+0000');
        const later = locale('2026-01-02 00:00+0000');
        assert.equal(await writeLocaleIfChanged(path, original), true);
        await utimes(path, 1000000000, 1000000000);
        const before = (await stat(path)).mtimeMs;
        assert.equal(await writeLocaleIfChanged(path, later), false);
        assert.equal(await readFile(path, 'utf8'), original);
        assert.equal((await stat(path)).mtimeMs, before);

        const changed = locale('2026-01-02 00:00+0000', 'msgid "Hello"\nmsgstr "Здравствуйте"\n');
        assert.equal(await writeLocaleIfChanged(path, changed), true);
        assert.equal(await readFile(path, 'utf8'), changed);

        const body1 = locale('old', 'msgid "a"\nmsgstr ""\n"POT-Creation-Date: old\\n"\n');
        const body2 = locale('new', 'msgid "a"\nmsgstr ""\n"POT-Creation-Date: new\\n"\n');
        assert.equal(await writeLocaleIfChanged(path, body1), true);
        assert.equal(await writeLocaleIfChanged(path, body2), true);
        assert.equal(await readFile(path, 'utf8'), body2);
        await assert.rejects(writeLocaleIfChanged(dir, changed));
    } finally {
        await rm(dir, { recursive: true, force: true });
    }
});

test('locale distribution mirrors exact bytes and skips only identical files', async () => {
    const dir = await mkdtemp(join(tmpdir(), 'tachyon-locale-copy-'));
    try {
        const source = join(dir, 'source.po');
        const target = join(dir, 'target.po');
        const original = locale('old');
        const later = locale('new');
        await writeFile(source, original);
        assert.equal(await copyLocaleIfChanged(source, target), true);
        assert.equal(await readFile(target, 'utf8'), original);
        await utimes(target, 1000000000, 1000000000);
        const before = (await stat(target)).mtimeMs;
        assert.equal(await copyLocaleIfChanged(source, target), false);
        assert.equal((await stat(target)).mtimeMs, before);

        // The canonical source must be mirrored even for date-only differences.
        await writeFile(source, later);
        assert.equal(await copyLocaleIfChanged(source, target), true);
        assert.equal(await readFile(target, 'utf8'), later);
        assert.equal(await copyLocaleIfChanged(source, target), false);
        await assert.rejects(copyLocaleIfChanged(source, dir));
        await assert.rejects(copyLocaleIfChanged(join(dir, 'missing.po'), target));
        assert.equal(await readFile(target, 'utf8'), later);
    } finally {
        await rm(dir, { recursive: true, force: true });
    }
});

test('real locale scripts are idempotent and propagate substantive changes', async () => {
    const dir = await mkdtemp(join(tmpdir(), 'tachyon-locale-pipeline-'));
    const frontend = join(dir, 'fe-app-tachyon');
    const source = join(frontend, 'locales');
    const calls = join(source, 'calls.json');
    const pot = join(source, 'tachyon.pot');
    const po = join(source, 'tachyon.ru.po');
    const mirrorPot = join(dir, 'luci-app-tachyon/po/templates/tachyon.pot');
    const mirrorPo = join(dir, 'luci-app-tachyon/po/ru/tachyon.po');
    const outputs = [pot, po, mirrorPot, mirrorPo];
    function run(script, args = [], expected = 0) {
        const result = spawnSync(process.execPath, [join(frontend, script), ...args], {
            cwd: frontend,
            encoding: 'utf8',
            timeout: 10000,
        });
        assert.ifError(result.error);
        assert.equal(result.status, expected, result.stdout + result.stderr);
    }
    function generate() {
        run('generate-pot.js');
        run('generate-po.js', ['ru']);
        run('distribute-locales.js');
    }
    try {
        await mkdir(source, { recursive: true });
        await writeFile(join(frontend, 'package.json'), '{"type":"module"}');
        for (const script of ['locales-utils.js', 'generate-pot.js', 'generate-po.js', 'distribute-locales.js']) {
            await copyFile(new URL(script, import.meta.url), join(frontend, script));
        }
        const first = { key: 'Hello', ru: 'Привет', places: ['src/main.ts:1'] };
        await writeFile(calls, JSON.stringify([first]));
        generate();

        // Simulate older generated headers without waiting for the clock to tick.
        for (const path of [pot, po]) {
            const data = await readFile(path, 'utf8');
            const older = data.replace(/^(\"(?:POT-Creation-Date|PO-Revision-Date): )[^"\r\n]*\\n"$/gm,
                (_, prefix) => prefix + '2000-01-01 00:00+0000\\n"');
            assert.notEqual(older, data);
            await writeFile(path, older);
        }
        run('distribute-locales.js');
        for (const path of outputs) await utimes(path, 1000000000, 1000000000);
        const before = await Promise.all(outputs.map(async path => ({
            content: await readFile(path, 'utf8'),
            mtime: (await stat(path)).mtimeMs,
        })));
        generate();
        for (const [i, path] of outputs.entries()) {
            assert.equal(await readFile(path, 'utf8'), before[i].content);
            assert.equal((await stat(path)).mtimeMs, before[i].mtime);
        }
        assert.equal(await readFile(pot, 'utf8'), await readFile(mirrorPot, 'utf8'));
        assert.equal(await readFile(po, 'utf8'), await readFile(mirrorPo, 'utf8'));

        await writeFile(calls, JSON.stringify([first, { key: 'Goodbye', ru: 'Пока', places: ['src/main.ts:2'] }]));
        generate();
        assert.match(await readFile(pot, 'utf8'), /msgid "Goodbye"/);
        assert.match(await readFile(po, 'utf8'), /msgid "Goodbye"\nmsgstr "Пока"/);
        assert.equal(await readFile(pot, 'utf8'), await readFile(mirrorPot, 'utf8'));
        assert.equal(await readFile(po, 'utf8'), await readFile(mirrorPo, 'utf8'));

        await rm(calls);
        run('generate-pot.js', [], 1);
        run('generate-po.js', ['ru'], 1);
    } finally {
        await rm(dir, { recursive: true, force: true });
    }
});


test('Light locale key extraction decodes escaped JavaScript string literals', () => {
    const generated = [
        '_("Adaptive 2.0 \\u2014 Recommended");',
        "_('e.g. \\\\|WL\\\\| or Bypass');",
        '_("\\\"%s\\\" is not part of this section");',
        'translate("Translated label");',
        'tr("Русский", "English tr label");',
        '_tr("Русский", "English _tr label");',
    ].join('\n');
    const keys = extractTranslationKeys(generated);
    assert.deepEqual([...keys].sort(), [
        '"%s" is not part of this section',
        'Adaptive 2.0 — Recommended',
        'English tr label',
        'English _tr label',
        'Translated label',
        'e.g. \\|WL\\| or Bypass',
    ].sort());
});
