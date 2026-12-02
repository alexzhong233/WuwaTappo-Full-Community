import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { cp, mkdtemp, readdir, readFile, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { parse } from '../../shared/tools/acorn.mjs';
import { getRegionProfile } from '../scripts/regions.mjs';
import { hasPreparedFrontend, requireFrontendAssets } from './frontend-context.mjs';

const repoRoot = path.resolve(import.meta.dirname, '..', '..');

function resolveInjectorCommand(tempRoot) {
  return {
    command: 'cargo',
    args: [
      'run',
      '--offline',
      '--locked',
      '--manifest-path',
      path.join(repoRoot, 'shared/backend/Cargo.toml'),
      '--bin',
      'assistant-core',
      '--',
      'inject',
      '--platform',
      'win',
      '--build-root',
      tempRoot,
      '--repo-root',
      repoRoot,
    ],
  };
}

test('Windows target injection produces valid Acorn-parseable JS with menu and hit-region hooks', async t => {
  const profile = getRegionProfile();
  const stageRoot = path.join(repoRoot, 'macos/build', `fullatlas-adapter-${profile.id}`);
  const baseDir = path.join(stageRoot, 'base');
  if (!existsSync(path.join(baseDir, 'js_structure.json')) || !hasPreparedFrontend) {
    if (requireFrontendAssets) {
      assert.fail(`缺少已抽取的官方基底：${baseDir}`);
    }
    return t.skip('缺少已提取官方基底，跳过 Windows 注入产物跨平台语法校验');
  }

  const tempRoot = await mkdtemp(path.join(tmpdir(), `wuwa-win-inject-${profile.id}-`));
  try {
    const tempBase = path.join(tempRoot, 'base');
    await cp(baseDir, tempBase, { recursive: true });
    await writeFile(path.join(tempRoot, 'current_base.txt'), `${tempBase}\n`);
    await writeFile(
      path.join(tempRoot, 'local_config.json'),
      JSON.stringify({
        port: 43229,
        region: profile.region,
        api_base: `https://${profile.apiHost}`,
        client_version: '1.0.6',
        mod_version: '1.4.2-beta.1',
      }),
    );

    const { command, args } = resolveInjectorCommand(tempRoot);
    const run = spawnSync(command, args, {
      cwd: repoRoot,
      encoding: 'utf8',
      maxBuffer: 16 * 1024 * 1024,
    });
    assert.equal(run.status, 0, `Windows inject failed:\n${run.stderr || run.stdout}`);

    const outAssets = path.join(tempRoot, 'frontend_v2/assets');
    const jsFiles = (await readdir(outAssets)).filter(name => name.endsWith('.js')).sort();
    assert.ok(jsFiles.length >= 19, `expected extracted JS bundles, got ${jsFiles.length}`);

    let combined = '';
    for (const file of jsFiles) {
      const code = await readFile(path.join(outAssets, file), 'utf8');
      parse(code, { ecmaVersion: 'latest', sourceType: 'module' });
      combined += `\n${code}`;
    }

    assert.ok(combined.includes('createDesktopContextMenu'), 'Windows bundle includes context menu');
    assert.ok(combined.includes('window.__WUWA_SWITCH_DISPLAY__'), 'Windows bundle exposes display switch');
    assert.ok(combined.includes('window.__WUWA_SYNC_HIT_REGION__'), 'Windows bundle exposes hit-region sync');
    assert.ok(combined.includes('updateLocalPreset'), 'Windows bundle guards local preset updates');
  } finally {
    await rm(tempRoot, { recursive: true, force: true });
  }
});
