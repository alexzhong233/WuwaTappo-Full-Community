# WuwaTappo Full Community 1.4.2-beta.1

## 官方 1.0.6 基线适配

- **CN / Global 官方 `1.0.6` 资源锁与契约同步**：更新 `shared/upstream/cn.json` 与 `shared/upstream/global.json` 至官方 `1.0.6`（含 Windows 官方主程序 SHA-256 与字节长度指纹），完成契约快照与 25 项网络端点契约校验。
- **随机穿搭（`cm()`）与混合装备栏同步**：`syncPanelState` 与 `viewUser` 在官方随机切换装扮时实时同步未覆盖槽位并保留本地锁定外观；同时为本地预设补齐就地更新（`updateLocalPreset`）回归防护。

## 工程质量与跨平台稳定性

- **注入器模块化拆分**：将 `shared/backend/src/injector.rs` 拆分为 `injector/{mod.rs,helpers.rs,patches_shared.rs,patches_main.rs,patches_monitor.rs,tests.rs}`，提升可读性与维护性。
- **Windows 目标注入与 Acorn 语法对等测试**：新增 `macos/tests/injector-win-parity.test.mjs`，实测覆盖 CN/Global 下 `--platform win` 生成产物的 Acorn AST 语法解析及菜单/命中区钩子（并在首轮验证中定位修复了注入脚本字面量残留问题）。
- **上游锁自动指纹提取**：`scripts/sync-upstream.mjs --update-lock` 支持自动解包校验官方 Windows EXE 签名并写入 `platforms.windows.executable.{sha256,size}`。

## 功能增强与新特性

- **Mod 管理全面升级**：支持浏览器拖拽 `.zip` 上传并经纯 Rust Base64 接口导入（最大 32 MB ZIP / 48 MB 载荷，仅对该路由放开）、单个资源包启用/停用独立开关（`.pack-state.json`）、条目点击弹出多帧全图 Lightbox 预览、本地套装预设上限提升至 20 套，以及本地预设/挂饰微调/收藏的一键 JSON 备份与还原。
- **官方随机表情互斥防冲突**：检测到官方 `randomEmoteProbability > 0` 时自动关闭社区打字自动表情并灰显禁用下方对应触发设置（不接管官方开关），同时保留 `Alt+1～5` 全局快捷表情热键可用。
- **挂饰微调快捷预设与实时预览**：新增「头顶 / 左肩 / 右肩 / 归零」一键位置预设按钮，并使用 `requestAnimationFrame` 节流优化滑杆拖动实时预览体验。
- **联机房间阵型与房间备注**：成员一键排位新增「两侧护法（`flank`）」与「角落叠放（`corner`）」阵型并记住上次选择；去过的房间列表新增行内「备注」编辑（`room-note`，跨重访自动保留）。
- **实时手速（APM）与今日摸鱼日报**：「统计与记录」页新增实时/峰值 APM、今日点击/开箱、常用表情 Top 5 与摸鱼称号卡片，支持一键复制日报文案及 Canvas 2D 导出 PNG 分享卡片。
- **内置一键 Mod 打包与魔数校验工具**：无需手写 JSON，支持多图实时魔数（PNG / JPG / WebP / GIF）校验，使用纯 JS CRC32 + STORE 生成规范 ZIP 并可直接下载或一键导入。
- **跨平台 OBS 透明直播挂件（420×140）**：新增双端共享 `obs_widget` 服务与控制台复制面板，支持 `dark` / `light` / `minimal` 三种透明主题，500ms 轮询实时展示角色、点击、APM、宝箱与常用表情（经 token 鉴权与纯 `textContent` 安全渲染）。
