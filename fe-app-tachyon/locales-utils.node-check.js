import assert from 'node:assert/strict';
import { mkdtemp, readFile, rm, stat, utimes } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { writeLocaleIfChanged } from './locales-utils.js';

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
