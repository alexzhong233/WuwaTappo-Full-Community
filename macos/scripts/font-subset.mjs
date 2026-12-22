// @author zhongzhaorui
import { spawnSync } from 'node:child_process';
import { readdir, readFile, stat, writeFile } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const TRUETYPE_FLAVOR = 0x00010000;
const MIN_UNCOMPRESSED_BYTES = 2 * 1024 * 1024;
const MAX_SUBSET_BYTES = 128 * 1024;
const SUBSET_SCRIPT = fileURLToPath(new URL('./subset-font.swift', import.meta.url));

/**
 * Splits matched `@font-face` rules into an ASCII subset rule (`U+0020-007E`) and
 * the complementary original WOFF2 rule (`U+0080-FFFF,U+10000-10FFFF`),
 * preserving metrics overrides so non-ASCII glyphs fall back without shifting layout.
 */
export function patchCssFontUnicodeRange(css, subsetEntries) {
  if (!css || !subsetEntries || subsetEntries.size === 0) return css;
  return css.replace(/@font-face\s*\{([^}]*)\}/gi, (rule, body) => {
    if (/unicode-range\s*:/i.test(body)) return rule;
    const match = body.match(/src\s*:\s*url\(\s*["']?(?:\.\/)?([^"')]+?\.woff2)["']?\s*\)\s*format\(\s*["']?woff2["']?\s*\)/i);
    if (!match) return rule;
    const entry = subsetEntries.get(match[1]);
    if (!entry) return rule;
    const format = entry.format || 'truetype';
    const subsetBody = body.replace(
      match[0],
      `src:url(./${entry.subsetFile}) format("${format}")`
    );
    return `@font-face{${subsetBody};unicode-range:U+0020-007E}@font-face{${body};unicode-range:U+0080-FFFF,U+10000-10FFFF}`;
  });
}

/**
 * Reads the WOFF2 header to check whether the font uses TrueType outlines and
 * exceeds the uncompressed threshold where `WebKit.GPU` copies become large.
 */
export async function isLargeTrueTypeWoff2(filePath) {
  const buf = await readFile(filePath);
  if (buf.length < 20 || buf.toString('ascii', 0, 4) !== 'wOF2') return false;
  const flavor = buf.readUInt32BE(4);
  const totalSfntSize = buf.readUInt32BE(16);
  return flavor === TRUETYPE_FLAVOR && totalSfntSize > MIN_UNCOMPRESSED_BYTES;
}

/**
 * Generates compact ASCII `.ttf` subsets for large TrueType WOFF2 fonts in `assetsDir`
 * and rewrites matching CSS `@font-face` rules with paired `unicode-range` descriptors.
 */
export async function prepareAsciiFontSubsets(assetsDir, { swiftBin = 'swift', platform = process.platform } = {}) {
  if (platform !== 'darwin') return { subsetCount: 0, patchedCssCount: 0 };

  const names = await readdir(assetsDir);
  const cssFiles = names.filter(name => name.endsWith('.css'));
  const candidates = new Map();

  for (const name of names) {
    if (!name.endsWith('.woff2')) continue;
    const fullPath = path.join(assetsDir, name);
    if (!(await isLargeTrueTypeWoff2(fullPath))) continue;
    const subsetFile = name.replace(/\.woff2$/, '-ascii.ttf');
    candidates.set(name, {
      sourcePath: fullPath,
      subsetFile,
      subsetPath: path.join(assetsDir, subsetFile),
      format: 'truetype',
    });
  }

  if (candidates.size === 0) return { subsetCount: 0, patchedCssCount: 0 };

  const args = [SUBSET_SCRIPT];
  for (const entry of candidates.values()) {
    args.push(entry.sourcePath, entry.subsetPath);
  }
  const result = spawnSync(swiftBin, args, { encoding: 'utf8' });
  if (result.error) throw result.error;
  if (result.status !== 0) {
    throw new Error(`Font subsetting failed (${result.status}): ${result.stderr || result.stdout}`);
  }

  for (const entry of candidates.values()) {
    const info = await stat(entry.subsetPath);
    if (info.size <= 0 || info.size >= MAX_SUBSET_BYTES) {
      throw new Error(`Unexpected ASCII subset size for ${entry.subsetFile}: ${info.size} bytes`);
    }
  }

  let patchedCssCount = 0;
  for (const cssName of cssFiles) {
    const cssPath = path.join(assetsDir, cssName);
    const before = await readFile(cssPath, 'utf8');
    const after = patchCssFontUnicodeRange(before, candidates);
    if (after !== before) {
      await writeFile(cssPath, after);
      patchedCssCount += 1;
    }
  }

  return { subsetCount: candidates.size, patchedCssCount };
}
