# WuwaTappo Full Community 工程护栏

双端共用 `shared/frontend/`（单一源）与 `shared/backend/`（Rust）。改动前需遵守以下不变量：

## 1. 官方面板窗口结构与外延抽屉
- **禁止破坏官方 DOM 结构**：注入面板页面（`MainPanelAtlasTab` / `MainPanelBagTab`）时，扩展 UI（如 `.wuwa-equip-dock`）必须挂载在 `document.body` 上，不得插入或挤压 `.atlas-content` / `.panel-content` 等官方容器。
- **右侧外延扩张与回滚**：`.wuwa-equip-dock` 展开时通过 Tauri `plugin:window|inner_size` / `scale_factor` / `set_size` 仅向右拓宽透明 `panel` 窗口（`--wuwa-equip-wing` + `html[data-wuwa-equip-wing]`），保持 `.panel-window-root` 宽度锁定为 `calc(100% - var(--wuwa-equip-wing, 0px))`；若 `set_size` 失败或不支持，必须清除 `data-wuwa-equip-wing` 避免挤压官方界面；收起、切到非图鉴/背包页或 `pagehide` 时收回窗口宽度。

## 2. WebView2 点击生命周期与跨窗口状态同步
- **禁止高频状态广播重建交互控件 DOM**：Windows 每次鼠标按下都会触发全局钩子刷新 `localClickCount` 并推送 `cat-panel-state`。`notifyEquipmentBars()` 与 `syncPanelState()` 必须调用非强制的 `bar.sync()`（签名未变则跳过 `slotsWrap` 重绘），防止在 `mousedown` 与 `mouseup` 之间销毁 `.wuwa-equip-remove`（`×`）导致 `click` 事件丢失；仅显式刷新使用 `bar.refresh()`。
- **主窗 → 面板双向镜像**：`Tc()` 快照需携带 `localSelection: __lg.selection.value`，并在面板 `syncPanelState()` 中直接同步 `selection.value`，不单独依赖 WebView2 跨窗口 `storage` 事件。
- **Mock DOM 兼容**：前端模块需兼顾测试里的轻量 Mock DOM（如 `richDocument()` 缺 `style.removeProperty`、单段选择器等，见 `macos/tests/fullatlas-controller.test.mjs` 与 `shared/tests/dashboard-and-emote.cjs`），避免无保护调用进阶 CSS 选择器或 DOM 方法。

## 3. 多窗口弹窗边界与官方链路防污染
- **主宠窗口禁止弹来源选择框**：桌宠主窗（Main）视口较小，点击/选装路径必须传入 `{ noDialog: true }`，绝不渲染 `.wt-source-choice`；来源选择框仅在面板侧 `beginPanelSelect` 弹出。
- **Mod 与仅本地条目隔离**：背包里的 Mod / `wuwa_local_only` 条目绝不允许出现「设为官方」选项，且不得进入官方外观请求或统计埋点。

## 4. 全局快捷键键名跨平台兼容
- `desktop_assistant.js` 的 `onGlobalKey(key, pressed)` 必须同时兼容 Windows `rdev::Key`（`Num1`～`Num5`、`Kp1`～`Kp5`、`Alt`、`AltGr`）、macOS 键名（`1`～`5`）及标准 DOM `code`（`Digit1`～`Digit5`、`Numpad1`～`Numpad5`、`AltLeft`/`AltRight`），并与 DOM `keydown` 做短时窗去重。

## 5. 桌宠控制台页签与向后兼容
- `assistant_dashboard.js` 保持 6 个规范页签：`overview`、`automation`、`records`、`rooms`、`mods`、`system`。
- `showTab()` 与 `initialTab` 必须维持旧 Key 别名路由：`settings → automation`、`rewards/daily → records`、`update → system`，确保托盘与 `injector.rs` 深链接不失效。
