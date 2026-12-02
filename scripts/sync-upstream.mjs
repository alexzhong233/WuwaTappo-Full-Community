import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { access, mkdir, mkdtemp, readFile, rename, rm, writeFile } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { setTimeout as delay } from 'node:timers/promises';
import { extractApplicationPayload } from './extract-assets.mjs';
import { getRegionProfile } from './regions.mjs';

const root = fileURLToPath(new URL('../macos/', import.meta.url));
const cn = getRegionProfile('cn');
export const configUrl = cn.configUrl;
export const assetsOrigin = cn.assetsOrigin;

export function officialAssetUrl(value, profile = cn) {
  const url = new URL(value);
  if (url.origin !== profile.assetsOrigin || url.username || url.password || url.hash) {
    throw new Error(`资源地址必须来自${profile.region === 'CN' ? '国服' : '国际服'}官方 HTTPS 域名。`);
  }
  return url.href;
}

export function parseManifest(manifest, manifestUrl, profile = cn) {
  officialAssetUrl(manifestUrl, profile);
  const version = manifest?.version;
  if (typeof version !== 'string' || !/^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?$/.test(version)) {
    throw new Error('官方版本号无效。');
  }
  const url = officialAssetUrl(manifest?.platforms?.['windows-x86_64']?.url, profile);
  if (new URL(url).pathname.split('/').at(-1) !== `WuwaTappo-${profile.id}_${version}_x64-setup.exe`) {
    throw new Error(`官方清单必须提供与版本一致的${profile.region === 'CN' ? '国服' : '国际服'}安装包。`);
  }
  const signature = manifest.platforms['windows-x86_64'].signature;
  if (typeof signature !== 'string' || !signature.trim()) throw new Error('官方清单缺少安装包签名。');
  return { schemaVersion: 2, region: profile.region, version, manifestUrl, installer: { url, signature } };
}

export function validateLock(lock, profile = cn) {
  if (lock?.schemaVersion !== 2 || lock.region !== profile.region) throw new Error(`资源锁必须是 schemaVersion 2 的 ${profile.region} 配置。`);
  parseManifest({ version: lock.version, platforms: { 'windows-x86_64': lock.installer } }, lock.manifestUrl, profile);
  if (!/^[a-f0-9]{64}$/.test(lock.installer.sha256) || !Number.isSafeInteger(lock.installer.size) || lock.installer.size <= 0) {
    throw new Error('资源锁缺少有效的 SHA-256 或文件大小。');
  }
  return lock;
}

export function verifyInstaller(bytes, lock, profile = cn) {
  validateLock(lock, profile);
  if (bytes.length !== lock.installer.size) throw new Error(`${profile.region} 安装包大小不匹配，请重新下载锁定版本。`);
  const sha256 = createHash('sha256').update(bytes).digest('hex');
  if (sha256 !== lock.installer.sha256) throw new Error(`${profile.region} 安装包 SHA-256 不匹配，已停止构建。`);
  return { sha256, size: bytes.length };
}

// 官方安装包的代码签名身份：CN 是发行主体，CA 是 DigiCert 的 EV 代码签名中间证书。
// 只认「谁签的」，不绑指纹——证书到期续期不该让构建挂掉，指纹变化只记日志。
export const OFFICIAL_SIGNER = {
  subject: 'CN=广州库洛数界科技有限公司',
  issuer: 'DigiCert Trusted G4 Code Signing',
};

/// 从 osslsigncode 的输出里取出所有 Subject / Issuer。
///
/// 输出里这两项会出现多次（签名证书、时间戳证书），所以全部收集再判定，
/// 不能只取第一行——时间戳证书的主体是时间戳服务，只取第一行会误杀。
export function readSigner(text) {
  const all = pattern => [...String(text).matchAll(pattern)].map(match => match[1].trim());
  return {
    subjects: all(/Subject\s*:\s*(.+)/g),
    issuers: all(/Issuer\s*:\s*(.+)/g),
  };
}

/// 断言签名来自官方发行方。调用前必须先过 osslsigncode 的链验证（退出码 0），
/// 否则「主体名对得上但链不可信」的自签证书能混进来。
export function assertOfficialSigner(text, expected = OFFICIAL_SIGNER) {
  const { subjects, issuers } = readSigner(text);
  if (!subjects.length) throw new Error('安装包里读不到签名主体，可能是未签名的包。');
  const subject = subjects.find(value => value.includes(expected.subject));
  if (!subject) throw new Error(`安装包签名主体不是官方发行方：${subjects.join(' | ')}`);
  const issuer = issuers.find(value => value.includes(expected.issuer));
  if (!issuer) throw new Error(`安装包签名证书不是官方 EV 签发：${issuers.join(' | ')}`);
  return { subject, issuer };
}

/// 校验安装包的 Authenticode 签名。
///
/// 这是唯一独立于本仓库的可信依据：哈希由流水线自己算、自己写回锁，锁被改就一起通过；
/// 签名由库洛私钥产生，镜像被换、锁被改都绕不过去。
export function verifyPublisher(bytes, { execute = process.platform === 'win32' ? runWindowsAuthenticode : runOsslsigncode } = {}) {
  const result = execute(bytes);
  const output = `${result.stdout || ''}\n${result.stderr || ''}`;
  if (result.status !== 0) {
    throw new Error(`官方安装包签名校验失败：${output.trim() || `退出码 ${result.status}`}`);
  }
  return assertOfficialSigner(output);
}

function runOsslsigncode(bytes) {
  const work = mkdtempSync(path.join(tmpdir(), 'wuwatappo-sign-'));
  try {
    const file = path.join(work, 'setup.exe');
    writeFileSync(file, bytes);
    // 只读校验，绝不执行安装包。
    const result = spawnSync('osslsigncode', ['verify', '-in', file], { encoding: 'utf8', maxBuffer: 8 * 1024 * 1024 });
    if (result.error?.code === 'ENOENT') {
      throw new Error('缺少 osslsigncode，无法校验官方安装包签名（macOS: brew install osslsigncode）。');
    }
    if (result.error) throw result.error;
    return result;
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

// PowerShell 7（GitHub Actions `shell: pwsh`）下的 PSModulePath 会污染子进程 Windows PowerShell 5.1，
// 导致 Microsoft.PowerShell.Security 模块（Get-AuthenticodeSignature）加载失败。
export function sanitizeWindowsPowerShellEnv(baseEnv = process.env, extra = {}) {
  const clean = {};
  for (const [key, value] of Object.entries(baseEnv)) {
    if (!/^psmodulepath$/i.test(key)) clean[key] = value;
  }
  return { ...clean, ...extra };
}

function runWindowsAuthenticode(bytes) {
  const work = mkdtempSync(path.join(tmpdir(), 'wuwatappo-sign-'));
  try {
    const file = path.join(work, 'setup.exe');
    const outFile = path.join(work, 'signer.txt');
    writeFileSync(file, bytes);
    const sysRoot = process.env.SystemRoot || 'C:\\Windows';
    const ps51 = path.join(sysRoot, 'System32', 'WindowsPowerShell', 'v1.0', 'powershell.exe');
    const psExe = existsSync(ps51) ? ps51 : 'powershell.exe';
    // 只读校验 Authenticode 签名链，绝不执行安装包；直写无 BOM UTF-8 文件避免英文系统 OEM 代码页把中文主体替换成 ?。
    const psCommand = [
      '[Console]::OutputEncoding = [System.Text.Encoding]::UTF8',
      "$ErrorActionPreference = 'Stop'",
      'Import-Module Microsoft.PowerShell.Security -ErrorAction Stop',
      '$sig = Get-AuthenticodeSignature -LiteralPath $env:WUWA_SIGN_TARGET',
      "if ($sig.Status -ne 'Valid' -or -not $sig.SignerCertificate) {",
      '  Write-Error ("Authenticode status: " + $sig.Status + " " + $sig.StatusMessage)',
      '  exit 1',
      '}',
      '$lines = @("Subject : " + $sig.SignerCertificate.Subject, "Issuer  : " + $sig.SignerCertificate.Issuer) -join "`n"',
      '[System.IO.File]::WriteAllText($env:WUWA_SIGN_OUT, $lines, (New-Object System.Text.UTF8Encoding($false)))',
    ].join('; ');
    const result = spawnSync(psExe, ['-NoProfile', '-NonInteractive', '-Command', psCommand], {
      encoding: 'utf8',
      maxBuffer: 8 * 1024 * 1024,
      env: sanitizeWindowsPowerShellEnv(process.env, {
        WUWA_SIGN_TARGET: file,
        WUWA_SIGN_OUT: outFile,
      }),
    });
    if (result.error?.code === 'ENOENT') {
      throw new Error('缺少 powershell.exe，无法读取安装包 Authenticode 签名。');
    }
    if (result.error) throw result.error;
    if (result.status === 0 && existsSync(outFile)) {
      return { ...result, stdout: readFileSync(outFile, 'utf8') };
    }
    return result;
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

export function compareUpstream(current, latest) {
  if (current.region !== latest.region) throw new Error('不能比较不同服务器的资源锁。');
  return {
    region: latest.region,
    regionId: latest.region.toLowerCase(),
    changed: current.version !== latest.version || current.installer.url !== latest.installer.url || current.installer.signature !== latest.installer.signature,
    currentVersion: current.version,
    latestVersion: latest.version,
    installerUrl: latest.installer.url,
  };
}

const retryableStatuses = new Set([408, 429, 500, 502, 503, 504]);
const retryableCodes = new Set(['ECONNRESET', 'ETIMEDOUT', 'EAI_AGAIN', 'ECONNREFUSED', 'UND_ERR_CONNECT_TIMEOUT', 'UND_ERR_HEADERS_TIMEOUT', 'UND_ERR_BODY_TIMEOUT', 'UND_ERR_SOCKET']);

function errorDetails(error) {
  const details = [];
  for (let cause = error; cause instanceof Error && !details.includes(cause); cause = cause.cause) details.push(cause);
  return details;
}

export function isTransientOfficialError(error) {
  const causes = errorDetails(error);
  if (causes.some(cause => (cause.status >= 400 && cause.status < 500 && !retryableStatuses.has(cause.status)) || /CERT|^ERR_TLS_|^UNABLE_TO_VERIFY_LEAF_SIGNATURE$/.test(cause.code || ''))) {
    return false;
  }
  return causes.some(cause => retryableStatuses.has(cause.status) || retryableCodes.has(cause.code) || cause.name === 'TimeoutError');
}

function curlJsonFallback(url, { timeout = 30_000 } = {}) {
  const connectTimeout = String(Math.max(10, Math.min(20, Math.ceil(timeout / 2000))));
  const maxTime = String(Math.max(15, Math.ceil(timeout / 1000)));
  const result = spawnSync('curl', [
    '--fail',
    '--silent',
    '--show-error',
    '--proto', '=https',
    '--max-redirs', '0',
    '--connect-timeout', connectTimeout,
    '--max-time', maxTime,
    url,
  ], { encoding: 'utf8', maxBuffer: 4 * 1024 * 1024 });
  if (result.error) throw result.error;
  if (result.status !== 0) {
    throw new Error(String(result.stderr || `curl exit ${result.status}`).trim());
  }
  return JSON.parse(result.stdout);
}

export async function fetchOfficial(url, { fetcher = fetch, read = response => response.json(), stage, timeout = 30_000, sleep = delay, attempts = 3, backoffMs = 250, allowCurlFallback = false } = {}) {
  let lastError;
  let lastAttempt = 0;
  for (let attempt = 1; attempt <= attempts; attempt += 1) {
    lastAttempt = attempt;
    try {
      const response = await fetcher(url, { redirect: 'error', signal: AbortSignal.timeout(timeout) });
      if (!response.ok) {
        const error = new Error(`HTTP ${response.status}`);
        error.status = response.status;
        await response.body?.cancel();
        throw error;
      }
      return await read(response);
    } catch (error) {
      lastError = error;
      const transient = isTransientOfficialError(error);
      if (transient && attempt < attempts) {
        await sleep(backoffMs * 2 ** (attempt - 1));
        continue;
      }
      break;
    }
  }
  if (allowCurlFallback && fetcher === fetch && isTransientOfficialError(lastError)) {
    try {
      return curlJsonFallback(url, { timeout });
    } catch {
      // Preserve the primary fetch error so diagnostics match the official request failure contract.
    }
  }
  const causes = errorDetails(lastError);
  const reason = causes.map(cause => `${cause.message}${cause.code ? ` (${cause.code})` : ''}`).join(' → ') || String(lastError);
  throw new Error(`${stage || '读取官方资源'}失败：${url}；第 ${lastAttempt} 次请求：${reason}`, { cause: lastError });
}

export async function discoverUpstream(fetcher = fetch, profile = cn, options = {}) {
  const req = {
    fetcher,
    attempts: options.attempts ?? 3,
    backoffMs: options.backoffMs ?? 250,
    allowCurlFallback: options.allowCurlFallback ?? false,
    ...(options.sleep ? { sleep: options.sleep } : {}),
  };
  const config = await fetchOfficial(profile.configUrl, { ...req, stage: `${profile.region} 活动配置` });
  if (config.code !== 0 || typeof config.data?.assets_host !== 'string') throw new Error(`${profile.region} 活动配置无效。`);
  const host = officialAssetUrl(config.data.assets_host, profile);
  if (new URL(host).pathname !== '/') throw new Error(`${profile.region} 资源根地址无效。`);
  const pointer = await fetchOfficial(new URL(`/app/json-host/${profile.updaterHostFile}`, host).href, { ...req, stage: `${profile.region} 版本指针` });
  const manifestUrl = officialAssetUrl(pointer.url, profile);
  return parseManifest(await fetchOfficial(manifestUrl, { ...req, stage: `${profile.region} 版本清单` }), manifestUrl, profile);
}

async function exists(filename) {
  try { await access(filename); return true; }
  catch (error) { if (error.code === 'ENOENT') return false; throw error; }
}

export function findSevenZip(explicit, environment = process.env) {
  const candidates = [explicit, environment.SEVENZIP, '7zz', '7z'];
  if (process.platform === 'win32') {
    candidates.push('C:\\Program Files\\7-Zip\\7z.exe', 'C:\\Program Files (x86)\\7-Zip\\7z.exe');
  }
  for (const candidate of candidates.filter(Boolean)) {
    const probe = spawnSync(candidate, ['i'], { encoding: 'utf8', maxBuffer: 1024 * 1024 });
    if (!probe.error && probe.status === 0) return candidate;
    if (candidate === explicit || candidate === environment.SEVENZIP) throw new Error(`无法运行指定的 7-Zip：${candidate}`);
  }
  throw new Error('未找到 7-Zip。请先安装 7zip，或通过 --sevenzip /路径/7zz 指定。');
}

function installerCachePath(url, work, profile) {
  const parts = new URL(officialAssetUrl(url, profile)).pathname.split('/').filter(Boolean).map(encodeURIComponent);
  return path.join(work, 'installers', ...parts);
}

export function pinnedInstallerCache(lock, projectRoot = root, profile = cn) {
  validateLock(lock, profile);
  return {
    key: `official-installer-v1-${profile.id}-${lock.installer.size}-${lock.installer.sha256}-${encodeURIComponent(new URL(lock.installer.url).pathname)}`,
    path: installerCachePath(lock.installer.url, path.join(projectRoot, '.work'), profile),
  };
}

export function windowsOfficialCache(lock, _projectRoot = path.resolve(root, '..'), profile = cn) {
  validateLock(lock, profile);
  const urlhash = createHash('sha256').update(String(lock.installer.url), 'utf8').digest('hex').slice(0, 16);
  const buildDir = profile.id === 'global' ? 'build-global' : 'build';
  return {
    version: lock.version,
    urlhash,
    key: `windows-official-${profile.id}-${lock.version}-${urlhash}`,
    path: [
      `windows/${buildDir}/official/*/*setup.exe`,
      `windows/${buildDir}/official/*/base/WuwaTappo.official.exe`,
    ].join('\n'),
  };
}

export function installerMirrorAssetName(lock, profile = cn) {
  validateLock(lock, profile);
  return `${lock.installer.sha256}-${new URL(lock.installer.url).pathname.split('/').at(-1)}`;
}

export function installerMirrorUrl(lock, profile = cn, environment = process.env) {
  const filename = installerMirrorAssetName(lock, profile);
  const repository = environment.GITHUB_REPOSITORY;
  if (environment.GITHUB_ACTIONS !== 'true' || environment.GITHUB_SERVER_URL !== 'https://github.com' || !/^[A-Za-z0-9][A-Za-z0-9_.-]*\/[A-Za-z0-9][A-Za-z0-9_.-]*$/.test(repository)) {
    throw new Error('安装包镜像仅支持明确配置的本仓库 GitHub Actions 构建。');
  }
  const expected = `https://github.com/${repository}/releases/download/upstream-resources`;
  const base = new URL(environment.WUWA_INSTALLER_MIRROR_BASE);
  if (base.href.replace(/\/$/, '') !== expected || base.username || base.password || base.search || base.hash) {
    throw new Error('安装包镜像必须是本仓库固定的 upstream-resources GitHub Release。');
  }
  return `${expected}/${encodeURIComponent(filename)}`;
}

function mirrorEligibleFailure(error) {
  const causes = errorDetails(error);
  if (causes.some(cause => (cause.status >= 400 && cause.status < 500) || /CERT|^ERR_TLS_|^UNABLE_TO_VERIFY_LEAF_SIGNATURE$/.test(cause.code || ''))) return false;
  return causes.some(cause => retryableStatuses.has(cause.status) || retryableCodes.has(cause.code) || cause.name === 'TimeoutError');
}

async function fetchInstallerMirror(url, fetcher) {
  try {
    let response = await fetcher(url, { redirect: 'manual', signal: AbortSignal.timeout(300_000) });
    if ([301, 302, 303, 307, 308].includes(response.status)) {
      const location = response.headers.get('location');
      const asset = location ? new URL(location, url) : null;
      if (!asset || asset.origin !== 'https://release-assets.githubusercontent.com' || asset.username || asset.password || asset.hash) {
        throw Object.assign(new Error('GitHub Release redirect must target its HTTPS asset host'), { code: 'UNTRUSTED_MIRROR_REDIRECT' });
      }
      await response.body?.cancel();
      response = await fetcher(asset.href, { redirect: 'error', signal: AbortSignal.timeout(300_000) });
    }
    if (!response.ok) throw Object.assign(new Error(`HTTP ${response.status}`), { status: response.status });
    return Buffer.from(await response.arrayBuffer());
  } catch (error) {
    // Signed CDN query parameters must not appear in CI logs.
    const reason = errorDetails(error).map(cause => cause.status ? `HTTP ${cause.status}` : cause.code || cause.name).join(' → ');
    throw new Error(`GitHub 安装包镜像下载失败：${url}；${reason}`, { cause: error });
  }
}

export async function downloadInstaller(lock, { profile = cn, updateLock = false, environment = process.env, fetcher = fetch, sleep = delay, log = console.warn } = {}) {
  if (updateLock) parseManifest({ version: lock.version, platforms: { 'windows-x86_64': lock.installer } }, lock.manifestUrl, profile);
  else validateLock(lock, profile);
  let bytes;
  try {
    bytes = await fetchOfficial(lock.installer.url, {
      stage: `${profile.region} 安装包下载`, timeout: 300_000, fetcher, sleep,
      read: async response => Buffer.from(await response.arrayBuffer()),
    });
  } catch (error) {
    if (updateLock || !environment.WUWA_INSTALLER_MIRROR_BASE || !mirrorEligibleFailure(error)) throw error;
    const mirror = installerMirrorUrl(lock, profile, environment);
    log(`[${profile.region}] 官方安装包请求耗尽：${error.message}\n[${profile.region}] 使用显式构建源镜像（仍校验官方锁定大小及 SHA-256）：${mirror}`);
    bytes = await fetchInstallerMirror(mirror, fetcher);
  }
  if (lock.installer.sha256) verifyInstaller(bytes, lock, profile);
  return bytes;
}

async function installerBytes(lock, options, work, profile) {
  if (options.installer) return { filename: path.resolve(options.installer), bytes: await readFile(options.installer) };
  const filename = installerCachePath(lock.installer.url, work, profile);
  if (!options.updateLock && await exists(filename)) return { filename, bytes: await readFile(filename) };
  const bytes = await downloadInstaller(lock, { profile, updateLock: options.updateLock, fetcher: options.fetcher });
  await mkdir(path.dirname(filename), { recursive: true });
  await writeFile(`${filename}.download`, bytes);
  await rename(`${filename}.download`, filename);
  return { filename, bytes };
}

export async function syncUpstream(options = {}, projectRoot = root) {
  const profile = options.profile || getRegionProfile();
  const lockPath = path.join(projectRoot, profile.upstreamLock);
  const current = validateLock(JSON.parse(await readFile(lockPath, 'utf8')), profile);
  const latest = options.check || options.updateLock ? await discoverUpstream(options.fetcher || fetch, profile) : current;
  const comparison = compareUpstream(current, latest);
  if (options.check) return comparison;
  const target = options.updateLock ? latest : current;
  const sevenzip = (options.extractAssets && (!options.updateLock || options.extractExecutable))
    ? (options.sevenzip || '')
    : findSevenZip(options.sevenzip);
  const work = path.join(projectRoot, '.work');
  await mkdir(work, { recursive: true });
  const { filename, bytes } = await installerBytes(target, options, work, profile);
  if (options.updateLock) {
    target.installer = { ...target.installer, sha256: createHash('sha256').update(bytes).digest('hex'), size: bytes.length };
    // A same-version download must not silently replace a previously pinned artifact.
    if (!comparison.changed) verifyInstaller(bytes, current, profile);
  }
  verifyInstaller(bytes, target, profile);
  // 哈希只证明「和锁里记的是同一份字节」，不证明它来自官方——锁本身也会被流水线改写。
  // 签名是唯一独立于本仓库的凭据，放在这个统一收口上，缓存、直连、镜像回退三条路都要过。
  (options.signatureCheck || verifyPublisher)(bytes);
  const staging = await mkdtemp(path.join(work, `upstream-${profile.id}-`));
  const output = path.join(staging, 'frontend');
  const frontend = path.join(projectRoot, profile.frontendDir);
  const backup = path.join(staging, 'previous-frontend');
  try {
    let extracted;
    if (options.extractAssets) {
      extracted = await options.extractAssets({ filename, sevenzip, output, bytes });
      await mkdir(output, { recursive: true });
    } else {
      const projectExtractor = path.join(projectRoot, 'scripts/extract-assets.mjs');
      const extractor = existsSync(projectExtractor)
        ? projectExtractor
        : fileURLToPath(new URL('./extract-assets.mjs', import.meta.url));
      const result = spawnSync(process.execPath, [extractor,
        '--installer', filename, '--sevenzip', sevenzip, '--output', output], { encoding: 'utf8', maxBuffer: 8 * 1024 * 1024 });
      if (result.error) throw result.error;
      if (result.status !== 0) throw new Error(`${profile.region} 资源提取失败：${result.stderr.trim() || result.stdout.trim()}`);
      extracted = JSON.parse(result.stdout);
      await writeFile(path.join(work, profile.id === 'cn' ? 'upstream-extraction.json' : `upstream-${profile.id}-extraction.json`), result.stdout);
    }
    const hadFrontend = await exists(frontend);
    if (hadFrontend) await rename(frontend, backup);
    try { await rename(output, frontend); }
    catch (error) { if (hadFrontend) await rename(backup, frontend); throw error; }
    if (options.updateLock) {
      target.schemaVersion = 2;
      const extractExe = options.extractExecutable || extractApplicationPayload;
      const signExe = options.signatureCheck || verifyPublisher;
      const { bytes: exeBytes } = await extractExe(bytes, sevenzip);
      signExe(exeBytes);
      const exeSha256 = createHash('sha256').update(exeBytes).digest('hex');
      target.platforms = {
        windows: {
          executable: {
            sha256: exeSha256,
            size: exeBytes.length,
          },
          adapterNotes: `${profile.region === 'CN' ? '国服' : '国际服'} ${target.version} 官方主程序指纹；由 sync-upstream 自动提取并校验。`,
        },
      };
      await writeFile(lockPath, `${JSON.stringify(target, null, 2)}\n`);
    }
    return { ...comparison, version: target.version, region: target.region, files: extracted.count, staticReferences: extracted.staticReferences };
  } finally { await rm(staging, { recursive: true, force: true }); }
}

export function parseOptions(args) {
  const options = {};
  for (let index = 0; index < args.length; index += 1) {
    const arg = args[index];
    if (arg === '--check') options.check = true;
    else if (arg === '--update-lock') options.updateLock = true;
    else if (arg === '--installer' || arg === '--sevenzip') {
      const value = args[++index];
      if (!value || value.startsWith('--')) throw new Error(`${arg} 需要路径。`);
      options[arg.slice(2)] = value;
    } else throw new Error(`未知参数：${arg}`);
  }
  if (options.check && (options.updateLock || options.installer || options.sevenzip)) throw new Error('--check 只检查版本，不能与下载或提取参数同时使用。');
  if (options.updateLock && options.installer) throw new Error('--update-lock 必须从官方地址下载，不能使用本地安装包。');
  return options;
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  Promise.resolve().then(() => syncUpstream(parseOptions(process.argv.slice(2))))
    .then(result => console.log(JSON.stringify(result)))
    .catch(error => { console.error(error.message); process.exitCode = 1; });
}
