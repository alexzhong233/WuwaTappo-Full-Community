// @author zhongzhaorui
import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { mkdtemp, rm, stat } from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { patchCssFontUnicodeRange } from '../scripts/font-subset.mjs';

const ROOT = fileURLToPath(new URL('../', import.meta.url));

test('patchCssFontUnicodeRange splits target WOFF2 faces while preserving overrides and remaining idempotent', () => {
  const entries = new Map([
    ['975MaruSC-Bold-iviPgHHc.woff2', { subsetFile: '975MaruSC-Bold-iviPgHHc-ascii.ttf', format: 'truetype' }],
    ['GenSenRounded-B-BZwrY0nR.woff2', { subsetFile: 'GenSenRounded-B-BZwrY0nR-ascii.ttf', format: 'truetype' }],
  ]);
  const css = [
    '@font-face{font-family:"975MaruSC-Bold";src:url(./975MaruSC-Bold-iviPgHHc.woff2) format("woff2");font-weight:500;font-style:normal;font-display:swap}',
    '@font-face{font-family:GenSenRounded-B;src:url(./GenSenRounded-B-BZwrY0nR.woff2) format("woff2");font-weight:500;font-style:normal;font-display:swap;ascent-override:98.8%;descent-override:19.6%;line-gap-override:0%}',
    '@font-face{font-family:Prompt-Bold;src:url(./Prompt-Bold-DMiQg2kd.woff2) format("woff2");font-weight:500;font-style:normal;font-display:swap}',
  ].join('');

  const patched = patchCssFontUnicodeRange(css, entries);
  assert.match(
    patched,
    /@font-face\{font-family:"975MaruSC-Bold";src:url\(\.\/975MaruSC-Bold-iviPgHHc-ascii\.ttf\) format\("truetype"\);font-weight:500;font-style:normal;font-display:swap;unicode-range:U\+0020-007E\}/
  );
  assert.match(
    patched,
    /@font-face\{font-family:"975MaruSC-Bold";src:url\(\.\/975MaruSC-Bold-iviPgHHc\.woff2\) format\("woff2"\);font-weight:500;font-style:normal;font-display:swap;unicode-range:U\+0080-FFFF,U\+10000-10FFFF\}/
  );
  assert.match(
    patched,
    /GenSenRounded-B-BZwrY0nR-ascii\.ttf\) format\("truetype"\);font-weight:500;font-style:normal;font-display:swap;ascent-override:98\.8%;descent-override:19\.6%;line-gap-override:0%;unicode-range:U\+0020-007E\}/
  );
  assert.ok(
    patched.includes('@font-face{font-family:Prompt-Bold;src:url(./Prompt-Bold-DMiQg2kd.woff2) format("woff2");font-weight:500;font-style:normal;font-display:swap}'),
    'unrelated small fonts are untouched'
  );
  assert.equal(patchCssFontUnicodeRange(patched, entries), patched, 'patching is idempotent');
});

test('subset-font.swift extracts a valid compact ASCII TTF from 975MaruSC-Bold', {
  skip: process.platform !== 'darwin' || !existsSync(path.join(ROOT, 'frontend/assets/975MaruSC-Bold-iviPgHHc.woff2')),
}, async () => {
  const dir = await mkdtemp(path.join(os.tmpdir(), 'wuwa-font-subset-'));
  try {
    const input = path.join(ROOT, 'frontend/assets/975MaruSC-Bold-iviPgHHc.woff2');
    const output = path.join(dir, '975MaruSC-Bold-ascii.ttf');
    const res = spawnSync('swift', [path.join(ROOT, 'scripts/subset-font.swift'), input, output], {
      encoding: 'utf8',
    });
    assert.equal(res.status, 0, res.stderr || res.stdout);
    const info = await stat(output);
    assert.ok(info.size > 5 * 1024 && info.size < 60 * 1024, `expected compact TTF under 60 KB, got ${info.size}`);
  } finally {
    await rm(dir, { recursive: true, force: true });
  }
});
