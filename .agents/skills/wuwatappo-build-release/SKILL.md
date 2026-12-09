---
name: wuwatappo-build-release
description: >-
  Use this skill when running verification tests, rebuilding or injecting the Windows PE bundle, checking for locked running app processes, or cutting a version bump and GitHub Release in WuwaTappo-Full-Community.
---

# WuwaTappo 构建、验证与发版清单

## 前置约束
- Windows PowerShell 中调用 npm 必须使用 **`npm.cmd`**（避免被 `npm.ps1` 执行策略拦截）。
- 运行构建或部署前先检查桌宠进程是否在运行：
  `Get-Process -Name "*WuwaTappo*","*local_gallery*" -ErrorAction SilentlyContinue`
  若 `WuwaTappo.Local` 正在运行（可能为管理员权限启动），**不要强行覆盖 `windows/app/`**；改为执行 `-NoDeploy -NoRuntime` 验证 PE 构建并提示用户先手动退出桌宠再部署。

## 1. 全量验证流程（改动后与发版前必跑）
1. **Rust 后端测试**（包含 54 个 lib + 11 个 `local_gallery_host` + 2 个 `windows_launcher`）：
   ```powershell
   cargo test --locked --manifest-path shared/backend/Cargo.toml
   ```
2. **双区域 Node / 契约 / 控制器回归测试**：
   ```powershell
   npm.cmd test
   $env:WUWA_REGION='global'; npm.cmd test
   ```
   （覆盖 `sync-frontend.mjs --check`、`host-routes`、`dashboard-and-emote`、`fullatlas-controller` 等，并确保唯一源与双区配置一致。）
3. **Windows PE 注入构建与语法校验**（即使不部署到 `windows/app/` 也应验证 `--locked` Release 编译与注入锚点）：
   ```powershell
   powershell -ExecutionPolicy Bypass -File windows/tools/build.ps1 -NoDeploy -NoRuntime
   ```
   随后使用 `acorn` 校验 `windows/build/frontend_v2/assets/` 下注入产物（`index-BelNnexT.js`、`index-BGIVWra7.js`、`index-Gk2CevxF.js`、`switchDisplayMonitor-CKvd7TTl.js`）以 `ecmaVersion: 2022, sourceType: 'module'` 解析无报错。
4. **本地实机部署**（确认无运行中的 `WuwaTappo.Local` 后执行）：
   ```powershell
   npm.cmd run build:win -- --no-runtime
   ```

## 2. 发版与合并主干清单（仅在用户明确要求发版时执行）
1. **合入 `main`**：在工作分支提交改动 → `git switch main` → `git pull --ff-only origin main` → `git merge --no-ff <branch>`。
2. **统一升版本（单一真源）**：
   ```powershell
   node scripts/bump-version.mjs <ver>
   ```
   该脚本会同步更新 `package.json`、`package-lock.json`、两份 `tauri*.conf.json`、两份 `Cargo.toml`/`Cargo.lock` 与 `shared/frontend/desktop_assistant.js` 共 9 个文件；另需手动检查 `README.md` 中的版本说明文本。
3. **编写准确公告**：新增 `docs/RELEASE_NOTES_<ver>.md`（`.github/workflows/release.yml` 会自动读取并在末尾追加国服/国际服官方基底版本号），并用 `node scripts/release-assets.mjs list --version <ver>` 核对产物文件名。仅写入本版本真实实现与实测结果，避免引用历史 beta 已删功能。
4. **验证并打 Tag 推送**：按第 1 节在 `main` 上重跑全部测试与 `-NoDeploy -NoRuntime` 构建确认无误 → `git commit -m "release: v<ver>"` → `git tag -a v<ver> -m "v<ver>"` → 推送 `main` 与 tag `v<ver>` 触发 `.github/workflows/release.yml` 自动构建双端产物并发布（不手动在网页预建 Release 占位）。
