# Release Notes — 1.4.2

本版基于 `1.4.1` 正式版并完成官方 `1.0.6`（国服 / 国际服）全量适配，涵盖 `1.4.2-beta.1` 的全部功能增强，并重点治理了 macOS 长期挂机的内存占用与 Dock 图标显隐问题，同时为双端加入了可调的鼠标追踪频率节流。

## 一、官方 1.0.6 基线适配

- **CN / Global 官方 `1.0.6` 资源锁与契约同步**：更新 `shared/upstream/cn.json` 与 `shared/upstream/global.json` 至官方 `1.0.6`（含 Windows 官方主程序 SHA-256 与字节长度指纹），完成契约快照与网络端点契约校验。
- **随机穿搭（`cm()`）与混合装备栏同步**：`syncPanelState` 与 `viewUser` 在官方随机切换装扮时实时同步未覆盖槽位并保留本地锁定外观；同时为本地预设补齐就地更新（`updateLocalPreset`）回归防护。

## 二、内存占用优化与 macOS 原生修复

- **官方字体 ASCII 子集化（解决 macOS `WebKit.GPU` 字体副本暴涨）**：构建期由原生 CoreText 自动将大体积 TrueType 官方字体（含 `975MaruSC` 家族）切分出 `U+0020-007E`（数字、符号与 ASCII）微型子集（例如 `975MaruSC-Bold` 数字子集从 15 MB 降至约 20.7 KB）并配对 `unicode-range` 规则；高频跳动的点击计数条不再反复触发整套字库的跨进程拷贝，免用户安装字体且 100% 保留官方圆体外观。
- **macOS 输入事件定向投递与三档频率节流（消除 `WebContent` 脚本对象累积）**：`input.rs` 全局键鼠事件改用 `app.emit_to("main", ...)` 仅投递给主宠窗口；并在控制台 **「系统与更新 → 性能与省内存渲染」** 新增 **「鼠标追踪频率」** 三档开关（**省电（仅悬停/拖动）** / **均衡（30 Hz）** / **流畅（60 Hz）**）。macOS 从原生 `CGEventTap` 事件源按主宠命中区与拖动状态实时拦截，Windows 与 macOS 双端共享注入器同时对前端 `mouse-move` 与 `mouse-leave` 监听执行 leading + trailing 节流，不影响打字动画、点击计数与悬停拖动。
- **修复 macOS 取消勾选「显示任务栏图标」后 Dock 图标仍残留**：应用默认启用 `LSUIElement` / `ActivationPolicy::Accessory` 代理模式并在切换回隐藏时自动恢复当前可见面板窗口。

## 三、功能增强与工程质量

- **Mod 管理全面升级**：支持浏览器拖拽 `.zip` 上传经纯 Rust Base64 接口导入（最大 32 MB ZIP / 48 MB 载荷，仅对该路由放开）、单个资源包启用/停用独立开关（`.pack-state.json`）、条目点击多帧全图 Lightbox 预览、本地套装预设上限提升至 20 套、预设/挂饰微调/收藏一键 JSON 备份与还原，以及内置一键 Mod 打包与魔数校验工具（PNG / JPG / WebP / GIF）。
- **官方随机表情互斥防冲突**：检测到官方开启 `randomEmoteProbability > 0` 时自动停用社区打字自动表情并灰显禁用对应设置（不接管官方开关），保留 `Alt+1～5` 全局快捷表情热键。
- **挂饰微调、联机与统计增强**：挂饰微调新增「头顶 / 左肩 / 右肩 / 归零」快捷预设与 rAF 预览节流；联机成员排位新增「两侧护法（`flank`）」与「角落叠放（`corner`）」阵型及去过房间备注；「统计与记录」新增实时/峰值 APM、今日摸鱼日报与 PNG 卡片导出；新增双端共享 420×140 透明 OBS 直播挂件服务。
- **注入器模块化与跨平台测试**：将共享注入器拆分为 `injector/{mod.rs,helpers.rs,patches_shared.rs,patches_main.rs,patches_monitor.rs,tests.rs}`，并补齐 Windows 目标注入与 Acorn AST 语法对等校验。

## 四、下载与升级说明

- **已安装旧版（1.4.0 / 1.4.1 / 1.4.2-beta.*）**：进入控制台 **「系统与更新」 → 「检查更新」**，支持后台自动下载、校验并重启覆盖升级（保留账号、本地预设、Mod 资源包与设置）。
- **首次安装 / 手动升级**：根据地区与系统下载对应安装包并核对 `SHA256SUMS.txt`：
  - **Windows x64**：国服 `WuwaTappo-Full-CN-Community-Windows-x64-1.4.2.exe` / 国际服 `WuwaTappo-Full-Global-Community-Windows-x64-1.4.2.exe`（程序内更新包分别为 `WuwaTappo-Full-CN-Community-1.4.2-win-x64-update.zip` 与 `WuwaTappo-Full-Global-Community-1.4.2-win-x64-update.zip`）。
  - **macOS (Apple Silicon, macOS 13+)**：国服 `WuwaTappo-Full-CN-Community-1.4.2-macOS-arm64.dmg` / 国际服 `WuwaTappo-Full-Global-Community-1.4.2-macOS-arm64.dmg`（因临时签名，首次安装或原地升级重启后若提示权限，请按引导在系统设置重新勾选一次「输入监控」）。
