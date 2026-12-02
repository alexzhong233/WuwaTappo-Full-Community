use regex::Regex;
use serde_json::Value;
use super::{PatchRecorder, Platform};

pub(crate) fn patch_accessory_transform(
    rec: &mut PatchRecorder,
    text: &str,
    alias: &str,
) -> Result<String, String> {
    let pattern = format!(
        r"(?s)([A-Za-z0-9_$]+)\s*=\s*([A-Za-z0-9_$]+)\(\(\)\s*=>\s*\{{\s*const\s*\{{\s*x:\s*([A-Za-z0-9_$]+),\s*y:\s*([A-Za-z0-9_$]+)\s*\}}\s*=\s*{}\(\s*(.*?)\s*\)\s*;\s*return\s*\{{\s*transform:\s*`translate\(\$\{{[^}}]+\}}px,\s*\$\{{[^}}]+\}}px\)`\s*\}}\s*\}}\s*\)",
        regex::escape(alias)
    );
    let re = Regex::new(&pattern).map_err(|error| error.to_string())?;
    let Some(caps) = re.captures(text) else {
        return Err(format!("accessory transform binding missing: {alias}"));
    };
    let whole = caps.get(0).ok_or("accessory transform match missing")?.as_str();
    let name = &caps[1];
    let computed = &caps[2];
    let x = &caps[3];
    let y = &caps[4];
    let user = &caps[5];
    let declaration = if whole.trim_start().starts_with("const ") { "const " } else { "" };
    let replacement = "__DECL____NAME__=__COMP(()=>{const{x:__X,y:__Y}=__ALIAS(__USER);const __t=window.__WUWA_LOCAL_ATLAS__?.accessoryTransform?.(__USER);return __t?{transform:`translate(${__X+__t.dx}px, ${__Y+__t.dy}px) rotate(${__t.rotate}deg) scale(${__t.scale})`,transformOrigin:'50% 50%'}:{transform:`translate(${__X}px, ${__Y}px)`}})"
        .replace("__DECL__", declaration)
        .replace("__NAME__", name)
        .replace("__COMP", computed)
        .replace("__ALIAS", alias)
        .replace("__USER", user)
        .replace("__X", x)
        .replace("__Y", y);
    rec.replace(text, whole, &replacement)
}

pub(crate) const MOD_NAME_FALLBACK_OLD: &str = r#"function resolveAssetDisplayName(e, t) {
  const n = t?.trim() ?? "";
  if (!n) return "";
  const s = String(e ?? "").trim().toLowerCase();
  return s === "character_skin" || s === "character_skin_atlas" ? resolveCharacterSkinDisplayName(n) : s === "accessory" || s === "accessory_atlas" ? resolveAccessoryDisplayName(n) : s === "emote" || s === "emote_atlas" ? resolveEmoteDisplayName(n) : ""
}"#;

pub(crate) const MOD_NAME_FALLBACK_NEW: &str = r#"function resolveAssetDisplayName(e, t) {
  const n = t?.trim() ?? "";
  if (!n) return "";
  const s = String(e ?? "").trim().toLowerCase();
  const resolved = s === "character_skin" || s === "character_skin_atlas" ? resolveCharacterSkinDisplayName(n) : s === "accessory" || s === "accessory_atlas" ? resolveAccessoryDisplayName(n) : s === "emote" || s === "emote_atlas" ? resolveEmoteDisplayName(n) : "";
  // 本机 Mod 的名字不在官方远端字典里：查不到就直接用条目名，否则图鉴/背包只剩空白或占位符。
  const mods = typeof window !== "undefined" ? window.__WUWA_MOD_NAMES__ : null;
  return resolved || (mods && mods.has(n) ? n : "")
}"#;

pub fn patch_mod_display_name(rec: &mut PatchRecorder, text: &str) -> Result<String, String> {
    rec.replace(text, MOD_NAME_FALLBACK_OLD, MOD_NAME_FALLBACK_NEW)
}

pub fn patch_mod_asset_url(rec: &mut PatchRecorder, text: &str) -> Result<String, String> {
    let re = Regex::new(r"function buildAssetUrl\(([^)]*)\)\s*\{").unwrap();
    let caps = re
        .captures(text)
        .ok_or("official buildAssetUrl contract changed")?;
    let whole = caps.get(0).unwrap().as_str().to_owned();
    let params: Vec<&str> = caps[1].split(',').map(str::trim).collect();
    if params.len() != 2 || params.iter().any(|p| p.is_empty()) {
        return Err(format!("buildAssetUrl 参数列表异常：{:?}", params));
    }
    let injection = format!(
        "{whole}\n  const modAssetPath = (typeof window !== \"undefined\" && window.__WUWA_MOD_ASSET_PATH__) ? window.__WUWA_MOD_ASSET_PATH__({}) : \"\";\n  if (modAssetPath) return modAssetPath;",
        params[1]
    );
    rec.replace(text, &whole, &injection)
}

pub fn patch_online_services(rec: &mut PatchRecorder, text: &str) -> Result<String, String> {
    let old = "loaderModule.init(kurodataConfig);\nwindow.kurodata = loaderModule;\ninitTrackCommonProps();\ninitFrontendAlertReporting();";
    let new = r#"let localOnlineServicesStarted = false;
function localStartOnlineServices() {
 if (localOnlineServicesStarted) return;
 localOnlineServicesStarted = true;
 loaderModule.init(kurodataConfig); window.kurodata = loaderModule;
 initTrackCommonProps(); initFrontendAlertReporting();
}"#;
    rec.replace(text, old, new)
}

pub fn patch_display_version(
    text: &str,
    community_version: &str,
    official_version: &str,
) -> Result<String, String> {
    let community_json = serde_json::to_string(community_version.trim()).unwrap();
    let official_json = serde_json::to_string(official_version.trim()).unwrap();

    let telemetry_re = Regex::new(r"cachedAppVersion\s*=\s*await getVersion\(\)").unwrap();
    let telemetry_count = telemetry_re.find_iter(text).count();
    if telemetry_count != 1 {
        return Err(format!(
            "cachedAppVersion telemetry anchor count={telemetry_count} (expected 1)"
        ));
    }
    let text = telemetry_re
        .replace(text, format!("cachedAppVersion = {official_json}").as_str())
        .into_owned();

    let version_re =
        Regex::new(r#"async function getVersion\(\)\s*\{\s*return invoke(?:\$1)?\("plugin:app\|version"\);?\s*\}"#)
            .unwrap();
    let version_count = version_re.find_iter(&text).count();
    if version_count != 1 {
        return Err(format!(
            "official getVersion anchor count={version_count} (expected 1)"
        ));
    }
    let replacement = format!(
        "async function getVersion() {{\n  let c = {community_json};\n  try {{\n    const r = await window.__WUWA_LOCAL_ATLAS__?.request?.(\"/community/version\", {{}});\n    if (r && typeof r.current === \"string\" && r.current.trim()) c = r.current.trim();\n  }} catch {{}}\n  const b = {official_json};\n  return b ? c + \" · 基底 \" + b : c;\n}}"
    );
    Ok(version_re.replace(&text, replacement.as_str()).into_owned())
}

pub fn patch_invoke_guard(
    rec: &mut PatchRecorder,
    text: &str,
    strict: bool,
) -> Result<String, String> {
    let mut found = Vec::new();
    for name in ["invoke$1", "invoke"] {
        let anchor = format!("async function {name}(e, t = {{}}, n) {{");
        if text.contains(&anchor) {
            found.push(anchor);
        }
    }
    if strict && found.is_empty() {
        return Err("tauri invoke wrapper contract missing".into());
    }
    let mut out = text.to_owned();
    for anchor in found {
        let replacement = format!(
            "{anchor}\n window.__WUWA_LOCAL_ATLAS__?.checkInvoke(e, t);"
        );
        out = rec.replace(&out, &anchor, &replacement)?;
    }
    Ok(out)
}

pub fn patch_taskbar_default(rec: &mut PatchRecorder, text: &str) -> Result<String, String> {
    let taskbar_default = "showTaskbarIcon: !0";
    let clamp_anchor = "function clampPetScale(e) {";
    if text.matches(taskbar_default).count() != 1 || text.matches(clamp_anchor).count() != 1 {
        eprintln!("warn: 官方前端里找不到任务栏图标默认值，跳过「默认隐藏」这一项");
        return Ok(text.to_owned());
    }
    let out = rec.replace(text, taskbar_default, "showTaskbarIcon: !1")?;
    let migration = r#"// 社区版：默认不占任务栏/程序坞图标；历史设置只迁移一次，避免每次启动覆盖用户选择。
(function () {
  try {
    const key = "wuwatappo-settings", marker = "wuwatappo-settings-community-taskbar-v1";
    if (window.localStorage.getItem(marker)) return;
    const saved = JSON.parse(window.localStorage.getItem(key) || "null");
    if (saved && typeof saved === "object" && "showTaskbarIcon" in saved) {
      saved.showTaskbarIcon = false;
      window.localStorage.setItem(key, JSON.stringify(saved));
    }
    window.localStorage.setItem(marker, "1");
  } catch (error) {
    console.warn("[community] taskbar default skipped", error);
  }
})();

function clampPetScale(e) {"#;
    rec.replace(&out, clamp_anchor, migration)
}

pub const ACTIVITY_LOADING_GUARD: &str = r#"
 // 活动配置是后台刷新（挂机开箱、切页、重连都会触发），不该用全屏遮罩。
 if (t && typeof t.url === "string" && t.url.indexOf("api/common/activity-config") !== -1) t.loading = !1;"#;

pub fn patch_atlas_guards(
    rec: &mut PatchRecorder,
    text: &str,
    extra_interceptor: &str,
) -> Result<String, String> {
    // Local resources augment the official catalog; they must never replace
    // the official catalog fetch or prevent the official network catalog from
    // applying. The panel snapshot merges only missing local entries later.
    let text = text.to_owned();
    let interceptor = format!(
        "this.instance.interceptors.request.use(t => {{\n if (window.__WUWA_LOCAL_ATLAS__?.enabled.value && window.__WUWA_LOCAL_ATLAS__.restricted(t.url,t.method)) throw window.__WUWA_LOCAL_ATLAS__.offlineError();{ACTIVITY_LOADING_GUARD}{extra_interceptor}"
    );
    rec.replace(
        &text,
        "this.instance.interceptors.request.use(t => {",
        &interceptor,
    )
}

pub(crate) fn prepare_mac_shared(rec: &mut PatchRecorder, shared: &str) -> Result<String, String> {
    let mut out = shared.to_owned();
    for name in [
        "resolveAppearanceAssetUrl",
        "resolveAppearanceAssetDisplayUrl",
        "resolveAppearanceAtlasUrl",
    ] {
        let sig_re = Regex::new(&format!(r"function {name}\([^\n]*\) \{{")).unwrap();
        let m = sig_re
            .find(&out)
            .ok_or_else(|| format!("Mac shared patch missing function {name}"))?;
        let start = m.start();
        let after_sig = &out[m.end()..];
        let mut end = (start + 3500).min(out.len());
        while !out.is_char_boundary(end) {
            end -= 1;
        }
        let next_fn = ["\nfunction ", "\nasync function "]
            .into_iter()
            .filter_map(|needle| after_sig.find(needle).map(|off| m.end() + off))
            .min();
        if let Some(boundary) = next_fn {
            if boundary <= end {
                end = boundary;
            }
        }
        let original = out[start..end].to_owned();
        if original[1..].contains("\nfunction ") {
            return Err(format!("{name} regex matched past function boundary"));
        }
        let updated = original.replace("/^https?:\\/\\//i", "/^(?:https?|asset):\\/\\//i");
        if updated == original {
            return Err(format!("{name} did not contain https scheme regex"));
        }
        out = rec.replace(&out, &original, &updated)?;
    }
    Ok(out)
}

pub(crate) fn transport_options(platform: Platform, config: &Value) -> Result<String, String> {
    match platform {
        Platform::Mac => Ok(concat!(
            "origin: window.__WUWATAPPO_PROFILE__.assetHost, ",
            "request: (route,payload) => window.__TAURI_INTERNALS__.invoke('fullatlas_request',{action:route.replace(/^\\//,''),payload:payload||{}}).catch(e=>{throw e instanceof Error?e:new Error(typeof e==='string'?e:String(e?.message||e||'本地服务请求失败'));}), ",
            "token: null, customAssetUrl: () => \"\""
        )
        .to_owned()),
        Platform::Windows => {
            let port = config
                .get("port")
                .and_then(Value::as_u64)
                .ok_or("local_config.json 缺少有效的 port")?;
            let origin = serde_json::to_string(&format!("http://127.0.0.1:{port}")).unwrap();
            Ok(format!(
                "origin: {origin}, token: null, customAssetUrl: reference => {origin} + \"/\" + reference.split(\"/\").map(encodeURIComponent).join(\"/\")"
            ))
        }
    }
}

pub(crate) fn controller_init(platform: Platform, config: &Value, controller: &str) -> Result<String, String> {
    let transport = transport_options(platform, config)?;
    let prefix_json = serde_json::to_string(platform.startup_error_prefix()).unwrap();
    let api_base = serde_json::to_string(
        config.get("api_base").and_then(Value::as_str).unwrap_or(""),
    ).unwrap();
    Ok(format!(
        "{controller}\nconst localAtlasRoute = ['/', '/panel'].includes((window.location.hash || '#/').slice(1).split('?')[0]);\n\
let localAtlasController = null;\n\
const __wuwaModAssetIds = new Set(), __wuwaModAtlasIds = new Set();\n\
if (localAtlasRoute) try {{\n\
 localAtlasController = createLocalAtlasController({{\n\
ref, window, storage: localStorage, {transport}, normalizeAtlasList, resolvePetAssetIdFromAppearanceId, getAppearanceAssetById,\n\
apiBase: {api_base}, synthesisAtlas, synthesisAtlasSame, refreshBag: getBagList,\n\
fetchBag: async () => {{ const raw = unwrapApiData(await getBagList()); return normalizeBagList(Array.isArray(raw) ? raw : Array.isArray(raw?.list) ? raw.list : []); }},\n\
resolveAssetUrl: (item, host) => resolveBagAppearanceImageUrl(host || loadedAssetsHost || '', item),\n\
onSynthesisComplete: () => {{ invoke('plugin:event|emit',{{event:'cat-panel-action',payload:{{type:'synthesis-success'}}}}).catch(()=>{{}}); }},\n\
snapshotCatalog: () => ({{assets: appearanceAssetCatalog.value, atlases: appearanceAtlasCatalog.value, host: loadedAssetsHost, ts: loadedAssetsJsonTs}}),\n\
getAccountCumulative: () => globalStore.userInfo ? isFrozenClickCount(globalStore.serverClickTotal) ? globalStore.serverClickTotal : clampClickCountSum(globalStore.serverClickTotal+globalStore.localClickCount) : parseSafeClickCount(globalStore.localClickCount),\n\
getAccountPending: () => parseSafeClickCount(globalStore.localClickCount),\n\
catalogConsumer: localAtlasRoute,\n\
applyOfflineCatalog: (payload, host) => applyCatalog(buildCatalogMaps(payload), host, Date.now()),\n\
mergeModCatalog: (payload) => {{\n\
 const mod = payload ? buildCatalogMaps(payload) : {{ assets: new Map(), atlases: new Map() }};\n\
 const assets = new Map(appearanceAssetCatalog.value);\n\
 const atlases = new Map(appearanceAtlasCatalog.value);\n\
 let changed = false;\n\
 for (const id of __wuwaModAssetIds) {{ if (!mod.assets.has(id) && assets.delete(id)) changed = true; }}\n\
 for (const id of __wuwaModAtlasIds) {{ if (!mod.atlases.has(id) && atlases.delete(id)) changed = true; }}\n\
 __wuwaModAssetIds.clear(); __wuwaModAtlasIds.clear();\n\
 for (const [k, v] of mod.assets) {{\n\
  __wuwaModAssetIds.add(k);\n\
  const cur = assets.get(k);\n\
  if (!cur || cur.url !== v.url || cur.body1?.url !== v.body1?.url || cur.head1?.url !== v.head1?.url || cur.body2?.url !== v.body2?.url || cur.head2?.url !== v.head2?.url || cur.body3?.url !== v.body3?.url) {{\n\
   assets.set(k, v);\n\
   changed = true;\n\
  }}\n\
 }}\n\
 for (const [k, v] of mod.atlases) {{\n\
  __wuwaModAtlasIds.add(k);\n\
  const cur = atlases.get(k);\n\
  if (!cur || cur.url !== v.url || cur.height_light_id !== v.height_light_id) {{\n\
   atlases.set(k, v);\n\
   changed = true;\n\
  }}\n\
 }}\n\
 if (!changed) return;\n\
 applyCatalog({{ assets, atlases }}, loadedAssetsHost, loadedAssetsJsonTs);\n\
}},\n\
restoreCatalog: saved => applyCatalog({{assets: saved.assets, atlases: saved.atlases}}, saved.host, saved.ts),\n\
onError: error => console.error('[local-gallery]', error)\n\
}});\n\
}} catch (error) {{ console.error('[local-gallery] controller init failed; using official UI', error); }}\n\
window.__WUWA_LOCAL_ATLAS__ = localAtlasController;\n\
if (localAtlasController) {{\n\
localAtlasController.ready.then(async () => {{ localStartOnlineServices(); await bootstrap(); localAtlasController.startOverlay(); }}).catch(error => {{\n\
 console.error('[local-gallery] startup failed; falling back to official UI', {prefix_json}, error);\n\
 localAtlasController.enabled.value = false;\n\
 localStartOnlineServices();\n\
 return bootstrap();\n\
}});\n\
watch(localAtlasController.enabled, on => {{ if (!on) localStartOnlineServices(); }});\n\
watch(appearanceAssetCatalog, () => {{ localAtlasController?.syncModCatalog?.(); }});\n\
}} else {{ localStartOnlineServices(); bootstrap(); }}\n",
        api_base = api_base
    ))
}
