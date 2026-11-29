import { describe, expect, it } from 'vitest';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { spawnSync } from 'node:child_process';

function fixture(run) {
  const cwd = mkdtempSync(join(tmpdir(), 'tachyon-locales-'));
  try {
    mkdirSync(join(cwd, 'locales'));
    const path = name => join(cwd, 'locales', name);
    const write = (name, value) => writeFileSync(path(name), value);
    const read = name => readFileSync(path(name), 'utf8');
    const generate = (name, ...args) => {
      const entry = fileURLToPath(new URL('../' + name, import.meta.url));
      const result = spawnSync(process.execPath, [entry, ...args], {
        cwd, encoding: 'utf8', timeout: 5000,
      });
      if (result.error) throw result.error;
      return result.status;
    };
    run({ write, read, generate });
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
}

const calls = [{ key: 'Hello', places: ['src/example.ts:1'], ru: 'Привет' }];
const prior = 'msgid "Hello"\nmsgstr "Сохранённый перевод"\n\nmsgid "Manual"\nmsgstr "Ручной"\n';

describe('locale generation failure boundaries', () => {
  it('fails on missing, malformed, empty or duplicate extraction without replacing existing files', () => {
    fixture(({ write, read, generate }) => {
      write('tachyon.pot', 'previous POT');
      write('tachyon.ru.po', prior);
      for (const raw of [null, '{', '[]', '{}', JSON.stringify([...calls, ...calls]), JSON.stringify([{key:'Hello',places:[]}])]) {
        if (raw !== null) write('calls.json', raw);
        expect(generate('generate-pot.js')).not.toBe(0);
        expect(generate('generate-po.js', 'ru')).not.toBe(0);
        expect(read('tachyon.pot')).toBe('previous POT');
        expect(read('tachyon.ru.po')).toBe(prior);
      }
    });
  });
  it('generates valid files while preserving translations and manual entries', () => {
    fixture(({ write, read, generate }) => {
      write('calls.json', JSON.stringify(calls));
      write('tachyon.ru.po', prior);
      expect(generate('generate-pot.js')).toBe(0);
      expect(generate('generate-po.js', 'ru')).toBe(0);
      expect(read('tachyon.pot')).toContain('#: src/example.ts:1\nmsgid "Hello"');
      expect(read('tachyon.ru.po')).toContain('msgid "Hello"\nmsgstr "Сохранённый перевод"');
      expect(read('tachyon.ru.po')).toContain('msgid "Manual"\nmsgstr "Ручной"');
    });
  });
  it('permits a genuinely new language file when the previous PO does not exist', () => {
    fixture(({ write, read, generate }) => {
      write('calls.json', JSON.stringify(calls));
      expect(generate('generate-po.js', 'ru')).toBe(0);
      expect(read('tachyon.ru.po')).toContain('msgid "Hello"\nmsgstr "Привет"');
    });
  });
});
