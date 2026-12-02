import { readFile, appendFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { getRegionProfile } from './regions.mjs';
import { compareUpstream, discoverUpstream, isTransientOfficialError, validateLock } from './sync-upstream.mjs';

// 探测官方是否发新版。这一步刻意不下载安装包（200 MB × 2），
// 只读清单，让"每天看一眼"的成本可以忽略。

const root = fileURLToPath(new URL('../macos/', import.meta.url));

export async function detectUpstream({
  regions = ['cn', 'global'],
  projectRoot = root,
  fetcher = fetch,
  allowTransientSkip = false,
  attempts = 5,
  backoffMs = 2000,
  allowCurlFallback = fetcher === fetch,
  sleep,
  warn = message => console.warn(message),
} = {}) {
  const results = [];
  for (const region of regions) {
    const profile = getRegionProfile(region);
    const lock = validateLock(JSON.parse(await readFile(path.join(projectRoot, profile.upstreamLock), 'utf8')), profile);
    try {
      const latest = await discoverUpstream(fetcher, profile, { attempts, backoffMs, allowCurlFallback, sleep });
      results.push(compareUpstream(lock, latest));
    } catch (error) {
      if (allowTransientSkip && isTransientOfficialError(error)) {
        warn(`::warning::[${profile.region}] 官方版本探测遇到瞬时网络超时，本次跳过，等待下次定时巡检重试：${error.message}`);
        results.push({
          region: profile.region,
          regionId: profile.id,
          changed: false,
          currentVersion: lock.version,
          latestVersion: '',
          installerUrl: lock.installer.url,
          skipped: true,
          reason: error.message,
        });
        continue;
      }
      throw error;
    }
  }
  return results;
}

export function detectOutputs(results) {
  const byRegion = Object.fromEntries(results.map(item => [item.regionId, item]));
  const outputs = { need_update: results.some(item => item.changed) ? 'true' : 'false' };
  for (const id of ['cn', 'global']) {
    const item = byRegion[id];
    outputs[`${id}_changed`] = item?.changed ? 'true' : 'false';
    outputs[`${id}_version`] = item?.latestVersion || '';
  }
  return outputs;
}

export async function main({ target = process.env.TARGET || 'both', projectRoot = root, eventName = process.env.GITHUB_EVENT_NAME || '' } = {}) {
  const regions = target === 'both' ? ['cn', 'global'] : [target];
  const allowTransientSkip = eventName === 'schedule';
  const results = await detectUpstream({ regions, projectRoot, allowTransientSkip });
  const outputs = detectOutputs(results);
  if (process.env.GITHUB_OUTPUT) {
    await appendFile(process.env.GITHUB_OUTPUT, Object.entries(outputs).map(([key, value]) => `${key}=${value}\n`).join(''));
  }
  return { ...outputs, regions: results };
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main()
    .then(result => console.log(JSON.stringify(result)))
    .catch(error => { console.error(error.message); process.exitCode = 1; });
}
