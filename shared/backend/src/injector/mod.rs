//! Unified frontend injector for both macOS and Windows.
//!
//! Replaces the historical Python pipeline (`inject_core.py`, `fullatlas_core.py`,
//! `assistant_core.py`, `fullatlas-integration.py`, `build_integration.py`, and
//! `integrate_assistant.py`) while rendering the desktop overlay modules directly from
//! `shared/frontend/` + `shared/contracts/assistant-settings.json`.

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

const SETTINGS_CONTRACT: &str = include_str!("../../../contracts/assistant-settings.json");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Platform {
    Mac,
    Windows,
}

impl Platform {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "mac" | "macos" => Ok(Self::Mac),
            "win" | "windows" => Ok(Self::Windows),
            other => Err(format!("未知注入目标平台：{other}（期望 mac 或 win）")),
        }
    }

    pub fn brand(self) -> &'static str {
        match self {
            Self::Mac => "WUWA TAPPO FULLATLAS / MAC",
            Self::Windows => "WUWA TAPPO / 后台助手",
        }
    }

    pub fn platform_label(self) -> &'static str {
        match self {
            Self::Mac => "macOS",
            Self::Windows => "Windows",
        }
    }

    pub fn startup_error_prefix(self) -> &'static str {
        match self {
            Self::Mac => "Mac 全图鉴启动失败：",
            Self::Windows => {
                "本地素材服务没有启动，请用桌面快捷方式重新打开；仍不行请查看安装目录下的 host.stderr.log。"
            }
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PatchLogEntry {
    pub anchor: String,
    pub matches: usize,
}

#[derive(Default)]
pub struct PatchRecorder {
    pub entries: Vec<PatchLogEntry>,
}

impl PatchRecorder {
    pub fn replace(&mut self, text: &str, old: &str, new: &str) -> Result<String, String> {
        self.replace_n(text, old, new, 1)
    }

    pub fn replace_n(
        &mut self,
        text: &str,
        old: &str,
        new: &str,
        expected: usize,
    ) -> Result<String, String> {
        if old.is_empty() {
            return Err("替换锚点不能为空".into());
        }
        let actual = text.match_indices(old).count();
        if actual != expected {
            let preview: String = old.chars().take(100).collect();
            return Err(format!(
                "注入锚点匹配数量异常：'{preview}'（实际 {actual}，期望 {expected}）"
            ));
        }
        let preview: String = old.chars().take(100).collect();
        self.entries.push(PatchLogEntry {
            anchor: preview,
            matches: actual,
        });
        Ok(text.replace(old, new))
    }
}


mod helpers;
mod patches_main;
mod patches_monitor;
mod patches_shared;

pub use helpers::{
    apply_edits, char_to_byte_map, fn_param_in_scope, function_for, named,
    render_frontend_module, render_frontend_source, ComponentMeta, ContainerMeta, Edit,
    FileMeta, FunctionMeta, JsStructure, RoomConditionMeta, SnapshotMeta,
};
pub use patches_shared::{
    patch_atlas_guards, patch_display_version, patch_invoke_guard, patch_mod_asset_url,
    patch_mod_display_name, patch_online_services, patch_taskbar_default, ACTIVITY_LOADING_GUARD,
};

use helpers::*;
use patches_main::*;
use patches_monitor::*;
use patches_shared::*;

pub struct IntegrationResult {
    pub manifest: Value,
    pub patch_log: Vec<PatchLogEntry>,
    pub shared_name: String,
    pub main_name: String,
    pub panel_name: String,
    pub extra_patched_assets: Vec<String>,
    pub base_dir: PathBuf,
    pub frontend_dir: PathBuf,
}

/// Execute the complete official frontend integration pipeline for either macOS or Windows.
pub fn integrate_build(
    platform: Platform,
    build_root: &Path,
    repo_root: &Path,
) -> Result<IntegrationResult, String> {
    let base_text = fs::read_to_string(build_root.join("current_base.txt"))
        .map_err(|e| format!("读取 current_base.txt 失败：{e}"))?;
    let base_dir = PathBuf::from(base_text.trim().trim_start_matches('\u{feff}'));
    let structure_raw = fs::read_to_string(base_dir.join("js_structure.json"))
        .map_err(|e| format!("读取 js_structure.json 失败：{e}"))?;
    let mut structure: JsStructure = serde_json::from_str(&structure_raw)
        .map_err(|e| format!("解析 js_structure.json 失败：{e}"))?;

    let config_raw = fs::read_to_string(build_root.join("local_config.json"))
        .map_err(|e| format!("读取 local_config.json 失败：{e}"))?;
    let config: Value = serde_json::from_str(config_raw.trim_start_matches('\u{feff}'))
        .map_err(|e| format!("解析 local_config.json 失败：{e}"))?;

    let shared_name = structure.shared.clone();
    let readable_assets = base_dir.join("readable_js/assets");
    let shared_orig = read_normalized_js(&readable_assets.join(&shared_name))?;

    let router_pos = shared_orig
        .find("const router = createRouter")
        .ok_or("shared 模块缺少 const router = createRouter")?;
    let route_region = &shared_orig[router_pos..];
    let route_re =
        Regex::new(r#"(?s)path:\s*"([^"]+)"[\s\S]*?import\("\./([^"]+)"\)"#).unwrap();
    let mut routes = BTreeMap::new();
    for caps in route_re.captures_iter(route_region).take(9) {
        routes.insert(caps[1].to_owned(), caps[2].to_owned());
    }
    let main_name = routes
        .get("/")
        .cloned()
        .ok_or("路由表缺少 '/' 入口模块")?;
    let panel_name = routes
        .get("/panel")
        .cloned()
        .ok_or("路由表缺少 '/panel' 入口模块")?;

    let main_orig = read_normalized_js(&readable_assets.join(&main_name))?;
    let panel_orig = read_normalized_js(&readable_assets.join(&panel_name))?;

    // Convert inspect_js char offsets to UTF-8 byte offsets for main and panel before slicing.
    let main_map = char_to_byte_map(&main_orig);
    let panel_map = char_to_byte_map(&panel_orig);
    if let Some(m) = structure.files.get_mut(&main_name) {
        m.convert_offsets_to_bytes(&main_map)?;
    }
    if let Some(p) = structure.files.get_mut(&panel_name) {
        p.convert_offsets_to_bytes(&panel_map)?;
    }

    let frontend_dir = build_root.join("frontend_v2");
    if frontend_dir.exists() {
        fs::remove_dir_all(&frontend_dir).map_err(|e| e.to_string())?;
    }
    copy_dir_recursive(&base_dir.join("frontend"), &frontend_dir)?;

    let mut rec = PatchRecorder::default();

    // Aligned cross-platform order: prepare_shared -> mod_display_name -> rest.
    let mut shared = match platform {
        Platform::Mac => prepare_mac_shared(&mut rec, &shared_orig)?,
        Platform::Windows => shared_orig.clone(),
    };
    shared = patch_mod_display_name(&mut rec, &shared)?;
    shared = patch_taskbar_default(&mut rec, &shared)?;
    shared = patch_mod_asset_url(&mut rec, &shared)?;
    shared = rec.replace(
        &shared,
        "const BAG_RARITY_SORT_ORDER = [\"epic\", \"rare\", \"uncommon\", \"common\"];",
        "const BAG_RARITY_SORT_ORDER = [\"mod\", \"epic\", \"rare\", \"uncommon\", \"common\"];",
    )?;
    shared = patch_online_services(&mut rec, &shared)?;

    let pkg_json: Value = serde_json::from_str(
        &fs::read_to_string(repo_root.join("package.json"))
            .map_err(|e| format!("读取 package.json 失败：{e}"))?,
    )
    .map_err(|e| e.to_string())?;
    let community_version = config
        .get("community_version")
        .and_then(Value::as_str)
        .or_else(|| config.get("mod_version").and_then(Value::as_str))
        .or_else(|| pkg_json.get("version").and_then(Value::as_str))
        .unwrap_or("")
        .trim()
        .to_owned();
    let official_version = config
        .get("client_version")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_owned();
    if official_version.is_empty() {
        return Err("Official client version missing from app config".into());
    }
    shared = patch_display_version(&shared, &community_version, &official_version)?;
    shared = patch_invoke_guard(&mut rec, &shared, true)?;
    shared = patch_atlas_guards(&mut rec, &shared, "")?;

    let controller = render_frontend_module(repo_root, "local_atlas_controller.js", platform)?;
    let init = controller_init(platform, &config, &controller)?;
    shared = rec.replace(
        &shared,
        "bootstrap();\nexport {",
        &format!("{init}\nexport {{ localAtlasController as zzLocalAtlas,\n"),
    )?;

    // Main renderer edits
    let m_raw = structure
        .files
        .get(&main_name)
        .ok_or_else(|| format!("js_structure 缺少 {main_name}"))?
        .clone();
    let mut mi = m_raw.imports.clone();
    for canonical in ["listen", "invoke", "watch", "onMounted", "onUnmounted"] {
        with_alias(&mut mi, canonical);
    }
    if !mi.contains_key("invoke$1") {
        if let Some(inv) = mi.get("invoke").cloned() {
            mi.insert("invoke$1".into(), inv);
        }
    }

    let main_component = find_component(&m_raw, "index")?;
    let component_functions: Vec<FunctionMeta> = m_raw
        .functions
        .iter()
        .filter(|fn_meta| {
            fn_meta.start > main_component.body && fn_meta.start < main_component.body_end
        })
        .cloned()
        .collect();
    if m_raw.snapshots.len() != 1 {
        return Err(format!(
            "主渲染器 snapshot 数量异常：{}（期望 1）",
            m_raw.snapshots.len()
        ));
    }
    let snapshot = &m_raw.snapshots[0];
    let f = &snapshot.fields;
    let req_field = |k: &str| -> Result<&str, String> {
        f.get(k)
            .map(String::as_str)
            .ok_or_else(|| format!("snapshot 缺少字段：{k}"))
    };

    let store = require_import(&mi, "globalStore")?;
    let watch_sym = require_import(&mi, "watch")?;
    let computed_sym = require_import(&mi, "computed")?;
    let show_toast_sym = require_import(&mi, "showToast")?;
    let appear_catalog_sym = require_import(&mi, "appearanceAssetCatalog")?;
    let getchar_sym = require_import(&mi, "getUserCharacterAssetName")?;
    let getaccess_sym = require_import(&mi, "getUserAccessoryAssetName")?;
    let getaccess_id_sym = require_import(&mi, "getUserAccessoryAssetId")?;
    let getemotes_sym = require_import(&mi, "getUserEmoteAssets")?;
    let role = req_field("selectedRoleId")?;
    let accessory = req_field("selectedPartId")?;
    let host = req_field("assetsCdnHost")?;
    let bag = req_field("bagList")?;
    let atlas = req_field("atlasList")?;
    let preset_list_field = req_field("presetList")?;
    let preset_loading_field = req_field("presetListLoading")?;
    let user_info_field = req_field("userInfo")?;
    let selected_emotes_field = req_field("selectedEmoteAssetIds")?;

    let emote_re = Regex::new(&format!(
        r"(?s){}\(\(\) => {}\.isLoggedIn \? {}\({}\.userInfo\)[\s\S]{{0,250}}?\}}\)\) : ([A-Za-z0-9_$]+)\.value\)",
        regex::escape(computed_sym),
        regex::escape(store),
        regex::escape(getemotes_sym),
        regex::escape(store)
    ))
    .unwrap();
    let emotes_cap = emote_re
        .captures(&main_orig)
        .ok_or("Emote selection computed layout changed")?;
    let emotes = format!("{}.value", &emotes_cap[1]);

    let mut edits = vec![Edit::new(
        0,
        0,
        format!("import {{zzLocalAtlas as __lg}} from \"./{shared_name}\";\n"),
    )];
    let insert_fn = |edits: &mut Vec<Edit>, name: &str, code: String| -> Result<(), String> {
        let pos = named(&component_functions, name)?.body + 1;
        edits.push(Edit::new(pos, pos, format!("\n{code}\n")));
        Ok(())
    };

    let get_bag_list = require_import(&mi, "getBagList")?;
    let activity_info_imp = require_import(&mi, "activityInfo")?;
    let get_preset_list = require_import(&mi, "getPresetList")?;

    let bag_loader = function_for(&component_functions, &main_orig, &format!("await {get_bag_list}()"))?;
    let activity_loader =
        function_for(&component_functions, &main_orig, &format!("await {activity_info_imp}()"))?;

    insert_fn(&mut edits, &activity_loader.name, "try {".into())?;
    edits.push(Edit::new(
        activity_loader.body_end - 1,
        activity_loader.body_end - 1,
        "}finally{if(__lg.enabled.value)__localRefresh();}",
    ));

    let param_of = |fn_name: &str| -> Result<Option<String>, String> {
        fn_param_in_scope(&main_orig, &component_functions, &m_raw.functions, fn_name)
    };

    let select_name = m_raw
        .cases
        .get("select-appearance")
        .ok_or("缺少 case select-appearance")?;
    let select_param = param_of(select_name)?.ok_or("select-appearance 缺少参数")?;
    let select_fn = named(&component_functions, select_name)?;
    let select_source = &main_orig[select_fn.start..select_fn.end];
    let max_emotes = Regex::new(r"\.length >= ([A-Za-z0-9_$]+) \|\|")
        .unwrap()
        .captures(select_source)
        .ok_or("Emote capacity guard changed")?[1]
        .to_owned();
    let reorder_name = m_raw
        .cases
        .get("reorder-emotes")
        .ok_or("缺少 case reorder-emotes")?
        .clone();
    let reorder_param = param_of(&reorder_name)?.ok_or("reorder-emotes 缺少参数")?;

    insert_fn(
        &mut edits,
        select_name,
        format!(
            "if(!__skipLocalSelectChoice){{
 const __applyOfficialItem=async __item=>{{
  __skipLocalSelectChoice=true;
  __officialApplyDepth++;
  try{{
   const __off={store}.userInfo;
   let __req=__item&&typeof __item==='object'?{{...__item}}:__item;
   if(__off){{
    const __offChar={getchar_sym}(__off);
    {role}=__offChar?__offChar.replace(/\\.png$/i,''):'';
    {accessory}={getaccess_sym}(__off)||null;
   }}
   if(__req?.__wuwaRemove&&__req.__wuwaTarget==='official'){{
    if(__req.asset_type==='accessory'){{
     const __offAccId=__off?({getaccess_id_sym}(__off)||Number(__off?.accessory?.id)||0):0;
     const __offAccName=__off?({getaccess_sym}(__off)||__off?.accessory?.name||''):({accessory}||'');
     __req.asset_id=Number(__req.asset_id)||__offAccId;
     __req.asset_name=__req.asset_name||__offAccName||(__req.asset_id?'accessory_'+__req.asset_id:'');
     if(__req.asset_name){accessory}=__req.asset_name;
    }}else if(__req.asset_type==='emote'){{
     const __list=__off?{getemotes_sym}(__off):{emotes};
     const __idx=Number(__req.__wuwaSlotIndex);
     const __hit=(Array.isArray(__list)?__list:[]).find(x=>Number(x?.id)===Number(__req.asset_id))||(Number.isInteger(__idx)&&Array.isArray(__list)?__list[__idx]:null);
     if(__hit?.id){{__req.asset_id=Number(__hit.id);__req.asset_name=__req.asset_name||__hit.name||('emote_'+__hit.id);}}
    }}
   }}
   return await {select_name}(__req);
  }}finally{{
   __skipLocalSelectChoice=false;
   __officialApplyDepth--;
   __localRefresh();
  }}
 }};
 const __isModItem=Boolean(__lg.isModAsset?.({select_param})||__lg.isModAsset?.({select_param}?.asset_id));
 if(__isModItem&&!{select_param}?.__wuwaReorder){{
  if({select_param}?.__wuwaRemove){{
   if({select_param}?.__wuwaTarget!=='official'){{__lg.beginSelect({{...{select_param},__wuwaTarget:'local'}},{store}.userInfo,{max_emotes},null,{{noDialog:true}});__localRefresh();}}
   return;
  }}
  try{{
   if(!__lg.enabled.value)await (__lg.activateLocalIfReady?.()||__lg.startOverlay?.());
   __lg.select({select_param},{store}.userInfo,{max_emotes},{select_param}?.__wuwaTarget==='local'?{{forceEquip:true,slotIndex:{select_param}.__wuwaSlotIndex}}:{{}});
   __localRefresh();
  }}catch(error){{{show_toast_sym}(error.message);}}
  return;
 }}
 if({select_param}?.wuwa_choice){{
  const __choice={select_param}.wuwa_choice;
  if(__choice==='local'){{
   try{{
    if(!__lg.enabled.value)await (__lg.activateLocalIfReady?.()||__lg.startOverlay?.());
    __lg.select({select_param},{store}.userInfo,{max_emotes});
    __localRefresh();
   }}catch(error){{{show_toast_sym}(error.message);}}
   return;
  }}
  if(__isModItem||{select_param}.owned===false)return;
  await __applyOfficialItem({select_param});
  __lg.setMark({select_param}.asset_id,{select_param}.asset_type,'official',true);
  return;
 }}
 if(__lg.enabled.value || {select_param}?.__wuwaReorder || {select_param}?.__wuwaTarget){{
  if({select_param}?.__wuwaReorder){{
   const __ids=Array.isArray({select_param}.emoteAssetIds)?{select_param}.emoteAssetIds:[];
   if({select_param}.__wuwaTarget==='official'){{
    __skipLocalReorder=true;__officialApplyDepth++;
    Promise.resolve({reorder_name}(__ids)).finally(()=>{{__officialApplyDepth--;__skipLocalReorder=false;__localRefresh();}}).catch(err=>console.error('[reorder-official]',err));
   }}else{{
    __lg.reorder(__ids,{store}.userInfo);__localRefresh();
   }}
   return;
  }}
  if(__lg.beginSelect({select_param},{store}.userInfo,{max_emotes},()=>__applyOfficialItem({select_param}),{{noDialog:true}})){{
   __localRefresh();
   return;
  }}
 }}
}}"
        ),
    )?;

    insert_fn(
        &mut edits,
        &reorder_name,
        format!(
            "if(!__skipLocalReorder && ((__lg.enabled.value && Array.isArray(__lg.selection.value?.emote)) || (Array.isArray({reorder_param}) && {reorder_param}.some(__id=>__lg.isModAsset?.(__id))))){{if(__lg.enabled.value)__lg.reorder({reorder_param},{store}.userInfo);__localRefresh();return;}}"
        ),
    )?;

    let favorite_name = m_raw
        .cases
        .get("collect-change")
        .ok_or("缺少 case collect-change")?;
    let favorite_param = param_of(favorite_name)?.ok_or("collect-change 缺少参数")?;
    insert_fn(
        &mut edits,
        favorite_name,
        format!(
            "if(__lg.isModAsset?.({favorite_param}.assetId)){{__lg.favorite({favorite_param}.assetId,{favorite_param}.is_collect===1);return;}}"
        ),
    )?;

    let preset_loader =
        function_for(&component_functions, &main_orig, &format!("await {get_preset_list}()"))?;
    let preset_source = &main_orig[preset_loader.start..preset_loader.end];
    let preset_normalize_re = Regex::new(&format!(
        r"(?:{}|const\s+[A-Za-z0-9_$]+)\s*=\s*[^\n]+\.map\(([A-Za-z0-9_$]+)\)",
        regex::escape(preset_list_field)
    ))
    .unwrap();
    let preset_normalize = preset_normalize_re
        .captures(preset_source)
        .ok_or("Preset list normalization changed")?[1]
        .to_owned();
    let create_preset_fn = named(
        &component_functions,
        m_raw
            .cases
            .get("create-preset")
            .ok_or("缺少 case create-preset")?,
    )?;
    let preset_limit_re =
        Regex::new(&format!(r"{}\.length >= ([A-Za-z0-9_$]+)", regex::escape(preset_list_field)))
            .unwrap();
    let preset_limit = preset_limit_re
        .captures(&main_orig[create_preset_fn.start..create_preset_fn.end])
        .ok_or("Preset capacity guard changed")?[1]
        .to_owned();

    let create_op = format!("__lg.createLocalPreset({store}.userInfo,{preset_limit})");
    let update_op = format!("__lg.updateLocalPreset(Number(__pid),{store}.userInfo)");
    let mut preset_actions = vec![
        ("create-preset", create_op.as_str()),
        ("delete-preset", "__lg.deleteLocalPreset(Number(__pid))"),
        ("apply-preset", "__lg.applyLocalPreset(Number(__pid))"),
    ];
    if m_raw.cases.contains_key("update-preset") {
        preset_actions.push(("update-preset", update_op.as_str()));
    }
    for (action, template) in preset_actions {
        let action_name = m_raw
            .cases
            .get(action)
            .ok_or_else(|| format!("缺少 case {action}"))?;
        let arg = param_of(action_name)?.unwrap_or_else(|| "null".into());
        let op = template.replace("{arg}", &arg);
        let guard = match action {
            "create-preset" => format!(
                "if(__lg.enabled.value && __lg.shouldCreateLocalPreset({store}.userInfo)){{try{{{op};__localRefresh();}}catch(error){{{show_toast_sym}(error.message);}}return;}}"
            ),
            _ => format!(
                "const __pid=typeof {arg}==='object'&&{arg}!==null?{arg}.preset_id:{arg};\n\
                 if(Number(__pid)<0){{if(__lg.enabled.value){{try{{{op};__localRefresh();}}catch(error){{{show_toast_sym}(error.message);}}}}return;}}"
            ),
        };
        insert_fn(&mut edits, action_name, guard)?;
    }

    let snapshot_fn = function_for(&component_functions, &main_orig, "streamId:")?
        .name
        .clone();
    let snap_push_re = Regex::new(&format!(
        r"function ([A-Za-z0-9_$]+)\(\) \{{\s*[A-Za-z0-9_$]+\.value && [A-Za-z0-9_$]+\({}\(\)\)",
        regex::escape(&snapshot_fn)
    ))
    .unwrap();
    let snap_push_fn = snap_push_re
        .captures(&main_orig)
        .ok_or("snapshot push helper changed")?[1]
        .to_owned();

    let mut snap_text = main_orig[snapshot.start..snapshot.end].to_owned();
    snap_text = snap_text.replace(
        &format!("bagList: {bag}"),
        &format!("bagList: __lg.inventory({atlas},{bag})"),
    );
    snap_text = snap_text.replace(
        &format!("atlasList: {atlas}"),
        &format!("atlasList: __lg.enabled.value ? __lg.mergeAtlas({atlas}) : {atlas}"),
    );
    snap_text = snap_text.replace(
        &format!("presetList: {preset_list_field}"),
        &format!(
            "presetList: __lg.enabled.value ? __lg.mergePresets(__lg.presetList().map({preset_normalize}), {preset_list_field}) : {preset_list_field}"
        ),
    );
    snap_text = snap_text.replace(
        &format!("presetListLoading: {preset_loading_field}"),
        &format!("presetListLoading: {preset_loading_field}"),
    );
    let rewritten_user_info = user_info_field.replace(
        &format!("{store}.userInfo"),
        &format!("__lg.viewUser({store}.userInfo)"),
    );
    snap_text = rec.replace(
        &snap_text,
        &format!("userInfo: {user_info_field}"),
        &format!(
            "userInfo: {rewritten_user_info},\n          officialUserInfo: {user_info_field},\n          localSelection: __lg.selection.value"
        ),
    )?;
    snap_text = snap_text.replace(
        &format!("selectedEmoteAssetIds: {selected_emotes_field}"),
        &format!(
            "selectedEmoteAssetIds: {getemotes_sym}(__lg.viewUser({store}.userInfo)).map(item=>item.id)"
        ),
    );
    edits.push(Edit::new(snapshot.start, snapshot.end, snap_text));

    for meaning in [
        "getUserCharacterAssetId",
        "getUserCharacterAssetName",
        "getUserAccessoryAssetId",
        "getUserAccessoryAssetName",
        "getUserEmoteAssets",
        "getUserAccessoryOffset",
        "getUserCharacterMyOffset",
    ] {
        let alias = require_import(&mi, meaning)?;
        let call_re =
            Regex::new(&format!(r"{}\({}\.userInfo\)", regex::escape(alias), regex::escape(store)))
                .unwrap();
        for m in call_re.find_iter(&main_orig) {
            if !(snapshot.start <= m.start() && m.start() < snapshot.end) {
                edits.push(Edit::new(
                    m.start(),
                    m.end(),
                    format!("{alias}(__effectiveUser({store}.userInfo))"),
                ));
            }
        }
    }

    let local_code = format!(
        r#"
 let __localSaved=null,__skipLocalSelectChoice=false,__skipLocalReorder=false,__officialApplyDepth=0;
function __effectiveUser(u){{return __officialApplyDepth>0?u:__lg.viewUser(u);}}
function __localRefresh(){{
 if(!__lg.enabled.value||__officialApplyDepth>0)return;
 const user=__lg.viewUser({store}.userInfo);
 {host}=__lg.assetsHost;
 const name={getchar_sym}(user);if(name){role}=name.replace(/\.png$/i,'');
 {accessory}={getaccess_sym}(user)||null;
 {emotes}={getemotes_sym}(user).map(item=>({{id:item.id,name:item.name}}));
 {atlas}=__lg.mergeAtlas({atlas});
 {snap_push_fn}();
}}
{watch_sym}(__lg.enabled,on=>{{
 if(on){{__localSaved={{role:{role},accessory:{accessory},emotes:[...{emotes}],host:{host},atlas:{atlas}}};__localRefresh();}}
 else if(__localSaved){{{role}=__localSaved.role;{accessory}=__localSaved.accessory;{emotes}=__localSaved.emotes;{host}=__localSaved.host;{atlas}=__localSaved.atlas;__localSaved=null;{act_fn}({{force:true}}).then(()=>{{{bag_fn}()}}).catch(()=>{{}});}}
}},{{immediate:true}});
{watch_sym}([__lg.selection,__lg.revision,{appear_catalog_sym}],()=>{{if(__lg.enabled.value)__localRefresh();}});
{watch_sym}([()=>{role},()=>{accessory},()=>{host}],()=>{{if(__lg.enabled.value)__localRefresh();}});
"#,
        act_fn = activity_loader.name,
        bag_fn = bag_loader.name,
    );
    let main_return = main_component
        .return_start
        .ok_or("主组件缺少 returnStart")?;
    edits.push(Edit::new(main_return, main_return, local_code));
    let mut main = apply_edits(&main_orig, edits)?;
    let accessory_alias = require_import(&mi, "getUserAccessoryOffset")?;
    main = patch_accessory_transform(&mut rec, &main, accessory_alias)?;
    main = patch_emotion_menu_raf(&mut rec, &main, watch_sym)?;
    main = patch_mouse_move_throttle(&mut rec, &main)?;
    let on_unmounted_m = require_import(&mi, "onUnmounted")?;
    main = patch_room_layout_hooks(&mut rec, &main, on_unmounted_m)?;
    main = patch_main_hit_region(&mut rec, &main)?;
    main = patch_sync_emotion(&mut rec, &main)?;
    // Panel edits
    let p_raw = structure
        .files
        .get(&panel_name)
        .ok_or_else(|| format!("js_structure 缺少 {panel_name}"))?;
    let mut pi = p_raw.imports.clone();
    for canonical in ["listen", "invoke", "watch", "onMounted", "onUnmounted"] {
        with_alias(&mut pi, canonical);
    }
    let settings = find_component(p_raw, "SettingsModule")?;
    let atlas_component = find_component(p_raw, "MainPanelAtlasTab")?;
    let container = p_raw
        .containers
        .iter()
        .find(|c| settings.body < c.start && c.start < settings.body_end)
        .ok_or("SettingsModule 缺少 panel-content 容器")?;
    let h = require_import(&pi, "createBaseVNode")?;
    let with_modifiers = require_import(&pi, "withModifiers")?;
    let show_toast_p = require_import(&pi, "showToast")?;

    let setup = format!(
        "const __localBusy=__lg.busy,__localSync=__lg.syncStatus,__localCache=__lg.cacheReady;\n\
async function __syncLocal(){{try{{const status=await __lg.syncCache(true);{show_toast_p}('素材缓存已同步：'+(status.result?.atlas_count||'')+'项');}}catch(error){{{show_toast_p}(error.message);}}}}\n\
function __openCommunityUpdate(event){{try{{event&&event.stopPropagation&&event.stopPropagation();__lg.assistant.openPanel('update');}}catch(error){{console.error('[assistant]',error);}}}}\n"
    );
    let row = format!(
        "{h}('div',{{class:'setting-item','data-local-gallery-setting':'true'}},[\n\
 {h}('div',{{class:'setting-label'}},[{h}('div',{{class:'setting-title'}},'外观与挂饰调节'),{h}('div',{{class:'setting-sub'}},'官方图鉴、背包和联机保持原样；本地资源只补充本机显示。',1)]),\n\
 {h}('div',{{class:'setting-content'}},[{h}('button',{{class:'setting-btn',type:'button',style:'white-space:nowrap',onMousedown:{with_modifiers}(()=>{{}},['stop']),onClick:()=>__lg.assistant.openPanel('mods')}},'外观与挂饰')])]),\n\
 {h}('div',{{class:'setting-item','data-local-gallery-sync':'true'}},[{h}('div',{{class:'setting-label'}},[{h}('div',{{class:'setting-title'}},'同步素材缓存'),{h}('div',{{class:'setting-sub'}},__localSync.value.status==='running'?'正在同步 '+__localSync.value.done+'/'+__localSync.value.total:!__localCache.value?'首次启动需要联网补齐素材缓存':'本机素材缓存已就绪',1)]),{h}('div',{{class:'setting-content'}},[{h}('button',{{class:'setting-btn',type:'button',disabled:__localBusy.value||__localSync.value.status==='running',onClick:__syncLocal}},'检查并同步')])]),\n\
");
    let mut panel_edits = vec![
        Edit::new(
            0,
            0,
            format!("import {{zzLocalAtlas as __lg}} from \"./{shared_name}\";\n"),
        ),
        Edit::new(settings.body + 1, settings.body + 1, setup),
        Edit::new(container.array + 1, container.array + 1, row),
    ];

    // Native Console tab in panel (extend_panel)
    let module_component = find_component(p_raw, "MainModulePanel")?;
    let module_text = &panel_orig[module_component.start..module_component.end];
    let nav_iter =
        Regex::new(r"([A-Za-z0-9_$]+)\(([A-Za-z0-9_$]+)\(([A-Za-z0-9_$]+)\), ([A-Za-z0-9_$]+) =>")
            .unwrap()
            .captures(module_text)
            .ok_or("navigation iterator changed")?;
    let (nav_render, nav_unref, nav_items, nav_item) =
        (&nav_iter[1], &nav_iter[2], &nav_iter[3], &nav_iter[4]);
    let nav_state = Regex::new(r#"([A-Za-z0-9_$]+)\.activeTab === "bag""#)
        .unwrap()
        .captures(module_text)
        .ok_or("navigation state binding changed")?[1]
        .to_owned();
    let nav_label = Regex::new(r#"return ([A-Za-z0-9_$]+)\.key === "toggle""#)
        .unwrap()
        .captures(module_text)
        .ok_or("navigation label binding changed")?[1]
        .to_owned();

    let define_component = require_import(&pi, "defineComponent")?;
    let ref_p = require_import(&pi, "ref")?;
    let on_mounted_p = require_import(&pi, "onMounted")?;
    let on_unmounted_p = require_import(&pi, "onUnmounted")?;
    let computed_p = require_import(&pi, "computed")?;
    let watch_p = require_import(&pi, "watch")?;
    let unref_p = require_import(&pi, "unref")?;
    let open_block_p = require_import(&pi, "openBlock")?;
    let create_elem_block_p = require_import(&pi, "createElementBlock")?;
    let create_block_p = require_import(&pi, "createBlock")?;

    let console_component = format!(
        "\nconst __ConsolePage={define_component}({{\n\
 __name:'WuwaNativeConsole',setup(){{\n\
  const target={ref_p}(null);\n\
  {on_mounted_p}(()=>__lg.assistant.mountConsole(target.value));\n\
  {on_unmounted_p}(()=>__lg.assistant.closePanel());\n\
  return ()=>{h}('div',{{class:'module-block',style:{{height:'100%',minHeight:0,position:'relative',overflow:'hidden',paddingTop:'6px'}}}},[{h}('div',{{ref:target,style:{{height:'100%',minHeight:0,overflow:'auto'}}}})]);\n\
 }}\n\
}});\n\
const __consoleTabs={computed_p}(()=>{unref_p}({nav_items}).flatMap(item=>item.key==='setting'?[{{key:'console',labelKey:'console'}},item]:[item]));\n"
    );
    panel_edits.push(Edit::new(
        module_component.body + 1,
        module_component.body + 1,
        console_component,
    ));

    let icon_re = Regex::new(&format!(
        r#"{}\("span", \{{\s*class: [A-Za-z0-9_$]+\(\["tab-btn__icon", `tab-btn__icon--\$\{{{}\.key\}}`\]\)\s*\}}, null, 2\)"#,
        regex::escape(h),
        regex::escape(nav_item)
    ))
    .unwrap();
    let icon_match = icon_re
        .find(module_text)
        .ok_or("native navigation icon layout changed")?;
    let console_icon = format!(
        "{nav_item}.key==='console'?({open_block_p}(),{create_elem_block_p}('svg',{{key:'console-icon',class:'tab-btn__icon tab-btn__icon--console',viewBox:'0 0 40 54','aria-hidden':'true','data-console-icon':'sliders',style:{{color:{nav_state}.activeTab==='console'?'#9c6541':'#f4d5a5'}}}},[\n\
 {h}('rect',{{x:7,y:15,width:26,height:25,rx:5,fill:'none',stroke:'currentColor','stroke-width':2.5}}),\n\
 {h}('path',{{d:'M14 21v13M20 21v13M26 21v13',fill:'none',stroke:'currentColor','stroke-width':2.2,'stroke-linecap':'round'}}),\n\
 {h}('circle',{{cx:14,cy:25,r:2.6,fill:'currentColor'}}),{h}('circle',{{cx:20,cy:30,r:2.6,fill:'currentColor'}}),{h}('circle',{{cx:26,cy:24,r:2.6,fill:'currentColor'}})\n\
],4)):{}",
        icon_match.as_str()
    );
    panel_edits.push(Edit::new(
        module_component.start + icon_match.start(),
        module_component.start + icon_match.end(),
        console_icon,
    ));

    for (old, new) in [
        (
            format!("return {nav_label}.key === \"toggle\""),
            format!(
                "return {nav_label}.key === \"console\" ? \"控制台\" : {nav_label}.key === \"toggle\""
            ),
        ),
        (
            format!("{nav_render}({nav_unref}({nav_items}),"),
            format!("{nav_render}(__consoleTabs.value,"),
        ),
        (
            format!("{nav_state}.activeTab === \"bag\" ?"),
            format!(
                "{nav_state}.activeTab === \"console\" ? ({open_block_p}(),{create_block_p}(__ConsolePage,{{key:\"console\"}})) : {nav_state}.activeTab === \"bag\" ?"
            ),
        ),
    ] {
        if module_text.match_indices(&old).count() != 1 {
            return Err(format!("native console anchor '{old}' not unique"));
        }
        let pos = module_component.start + module_text.find(&old).unwrap();
        panel_edits.push(Edit::new(pos, pos + old.len(), new));
    }

    let module_emit = Regex::new(r#"([A-Za-z0-9_$]+)\("apply-preset","#)
        .unwrap()
        .captures(module_text)
        .ok_or("MainModulePanel apply-preset emit missing")?[1]
        .to_owned();
    let char_confirm_re =
        Regex::new(r#"if \(([A-Za-z0-9_$]+)\.asset_type === "character_skin"\) \{"#).unwrap();
    let char_confirm_matches: Vec<_> = char_confirm_re.captures_iter(module_text).collect();
    if char_confirm_matches.len() != 1 {
        return Err("MainModulePanel character confirm guard changed".into());
    }
    let cc_m = &char_confirm_matches[0];
    let cc_span = cc_m.get(0).unwrap();
    let cc_var = &cc_m[1];
    panel_edits.push(Edit::new(
        module_component.start + cc_span.start(),
        module_component.start + cc_span.end(),
        format!(
            "if ({cc_var}.asset_type === \"character_skin\" && {cc_var}.__wuwaTarget !== \"local\" && {cc_var}.wuwa_choice !== \"local\" && !{cc_var}.__wuwaRemove) {{"
        ),
    ));
    let preset_confirm_re = Regex::new(
        r#"const ([A-Za-z0-9_$]+) = [A-Za-z0-9_$]+\.bagList\.find\(([A-Za-z0-9_$]+) => ([A-Za-z0-9_$]+)\.asset_type === "character_skin" && ([A-Za-z0-9_$]+)\.asset_id === ([A-Za-z0-9_$]+)\.character_asset_id\);"#,
    )
    .unwrap();
    let pc_matches: Vec<_> = preset_confirm_re
        .captures_iter(module_text)
        .filter(|c| &c[2] == &c[3] && &c[2] == &c[4])
        .collect();
    if pc_matches.len() != 1 {
        return Err("MainModulePanel preset apply guard changed".into());
    }
    let pc_m = &pc_matches[0];
    let pc_span = pc_m.get(0).unwrap();
    let pc_param = &pc_m[5];
    panel_edits.push(Edit::new(
        module_component.start + pc_span.start(),
        module_component.start + pc_span.start(),
        format!("if (Number({pc_param}?.preset_id) < 0) {{ {module_emit}(\"apply-preset\", {pc_param}); return; }}\n        "),
    ));

    let bag_item = find_component(p_raw, "BagAtlasItem")?;
    let bag_item_text = &panel_orig[bag_item.start..bag_item.end];
    let props_var = Regex::new(r#""atlas-item--active":\s*([A-Za-z0-9_$]+)\.active"#)
        .unwrap()
        .captures(bag_item_text)
        .ok_or("BagAtlasItem active prop binding changed")?[1]
        .to_owned();
    let div_click_re = Regex::new(
        r#"(\{\s*class:\s*[A-Za-z0-9_$]+\(\["atlas-item",[\s\S]{0,400}?\]\),\s*)(onClick:\s*[A-Za-z0-9_$]+)"#,
    )
    .unwrap();
    let div_m = div_click_re
        .captures(bag_item_text)
        .ok_or("BagAtlasItem div onClick anchor changed")?;
    let div_click = div_m.get(2).unwrap();
    panel_edits.push(Edit::new(
        bag_item.start + div_click.start(),
        bag_item.start + div_click.end(),
        format!(
            "\"data-wuwa-asset-id\": {props_var}.item?.asset_id, \"data-wuwa-asset-type\": {props_var}.item?.asset_type, \"data-wuwa-asset-name\": {props_var}.item?.asset_name, {}",
            &div_m[2]
        ),
    ));
    let end_flag_rel = bag_item_text
        .rfind("], 2))")
        .filter(|pos| bag_item_text.len() - pos < 45)
        .ok_or("BagAtlasItem root patchFlag changed")?;
    panel_edits.push(Edit::new(
        bag_item.start + end_flag_rel,
        bag_item.start + end_flag_rel + "], 2))".len(),
        "], 10, [\"data-wuwa-asset-id\", \"data-wuwa-asset-type\", \"data-wuwa-asset-name\"]))",
    ));

    let panel_root = find_component(p_raw, "index")?;
    let root_source = &panel_orig[panel_root.body..panel_root.body_end];
    let state_ref_re = Regex::new(&format!(
        r"const ([A-Za-z0-9_$]+) = {}\(null\)",
        regex::escape(ref_p)
    ))
    .unwrap();
    let state_ref_name = if let Some(caps) = state_ref_re.captures(root_source) {
        caps[1].to_owned()
    } else {
        let sub_re = Regex::new(
            r"(?s)=\s*await\s+[A-Za-z0-9_$]+\(\s*([A-Za-z0-9_$]+)\s*=>\s*\{(.{0,800}?)\n\s*\}\)",
        )
        .unwrap();
        let sub_caps = sub_re
            .captures(root_source)
            .ok_or("Panel snapshot subscription changed")?;
        let param = &sub_caps[1];
        let body = &sub_caps[2];
        let got_re =
            Regex::new(&format!(r"([A-Za-z0-9_$]+)\.value = {}\b", regex::escape(param))).unwrap();
        got_re
            .captures(body)
            .ok_or("Panel snapshot state assignment changed")?[1]
            .to_owned()
    };
    let ready_retry = format!(
        "\nlet __panelDisposed=false;\n\
{watch_p}({state_ref_name},__s=>{{if(__s)__lg.syncPanelState?.(__s);}},{{immediate:true}});\n\
{on_unmounted_p}(()=>{{__panelDisposed=true;}});\n\
{on_mounted_p}(()=>{{
 for(const delay of [500,1500,3000,6000,10000])window.setTimeout(()=>{{
  if(!__panelDisposed&&!{state_ref_name}.value)window.__TAURI_INTERNALS__.invoke('plugin:event|emit',{{event:'cat-panel-action',payload:{{type:'ready'}}}}).catch(()=>{{}});
 }},delay);
}});\n"
    );
    let panel_return = panel_root
        .return_start
        .ok_or("面板根组件缺少 returnStart")?;
    panel_edits.push(Edit::new(panel_return, panel_return, ready_retry));

    let atlas_text = &panel_orig[atlas_component.start..atlas_component.end];
    let atlas_emit = Regex::new(r#"([A-Za-z0-9_$]+)\("select-appearance","#)
        .unwrap()
        .captures(atlas_text)
        .ok_or("MainPanelAtlasTab select-appearance emit missing")?[1]
        .to_owned();
    let atlas_owned_re = Regex::new(
        r"if \(!([A-Za-z0-9_$]+)\.owned \|\| !([A-Za-z0-9_$]+)\.asset_id\) return null;",
    )
    .unwrap();
    let atlas_owned_m = atlas_owned_re
        .captures_iter(atlas_text)
        .find(|c| &c[1] == &c[2])
        .ok_or("MainPanelAtlasTab owned guard changed")?;
    let ao_span = atlas_owned_m.get(0).unwrap();
    let ao_var = &atlas_owned_m[1];
    panel_edits.push(Edit::new(
        atlas_component.start + ao_span.start(),
        atlas_component.start + ao_span.end(),
        format!("if ((!<v>.owned && !__lg.enabled.value && !window.__WUWA_PENDING_CHOICE__) || !<v>.asset_id) return null;").replace("<v>", ao_var),
    ));
    let atlas_sanitize_re = Regex::new(
        r"(?s)(star_level:\s*([A-Za-z0-9_$]+)\.star_level)(\s*\}\s*:\s*null)",
    )
    .unwrap();
    if let Some(caps) = atlas_sanitize_re.captures(atlas_text) {
        let field_end = caps.get(1).unwrap().end();
        let src_var = &caps[2];
        panel_edits.push(Edit::new(
            atlas_component.start + field_end,
            atlas_component.start + field_end,
            format!(", wuwa_choice: {src_var}.wuwa_choice || window.__WUWA_PENDING_CHOICE__"),
        ));
    }
    let atlas_click_re = Regex::new(&format!(
        r#"([A-Za-z0-9_$]+) && ([A-Za-z0-9_$]+)\(([A-Za-z0-9_$]+)\) && {}\("select-appearance", ([A-Za-z0-9_$]+)\)"#,
        regex::escape(&atlas_emit)
    ))
    .unwrap();
    let atlas_click_m = atlas_click_re
        .captures_iter(atlas_text)
        .find(|c| &c[1] == &c[4])
        .ok_or("MainPanelAtlasTab click handler changed")?;
    let ac_span = atlas_click_m.get(0).unwrap();
    panel_edits.push(Edit::new(
        atlas_component.start + ac_span.start(),
        atlas_component.start + ac_span.end(),
        format!(
            "{w} && (window.__WUWA_PENDING_CHOICE__ === \"local\" ? Boolean({arg}?.asset_id) : (__lg.enabled.value ? __lg.canSelect({arg}) : {h_fn}({arg}))) && {atlas_emit}(\"select-appearance\", {w})",
            w = &atlas_click_m[1],
            h_fn = &atlas_click_m[2],
            arg = &atlas_click_m[3],
        ),
    ));

    let merge_check_re = Regex::new(&format!(
        r"[A-Za-z0-9_$]+ = {}\(\(\) => [A-Za-z0-9_$]+\([A-Za-z0-9_$]+\([A-Za-z0-9_$]+\.atlasList, [A-Za-z0-9_$]+\.bagList\)\)\)",
        regex::escape(computed_p)
    ))
    .unwrap();
    if !merge_check_re.is_match(atlas_text) {
        return Err("atlas row merge computed changed".into());
    }
    let category_re = Regex::new(&format!(
        r"([A-Za-z0-9_$]+) = {}\(\(\) => \{{\s*const [A-Za-z0-9_$]+ = [A-Za-z0-9_$]+\[([A-Za-z0-9_$]+)\.value\];",
        regex::escape(computed_p)
    ))
    .unwrap();
    let cat_caps = category_re
        .captures(atlas_text)
        .ok_or("atlas category computed changed")?;
    let (category_rows, category_index) = (&cat_caps[1], &cat_caps[2]);
    let atlas_loading_re = Regex::new(&format!(
        r"([A-Za-z0-9_$]+) = {}\(\(\) => [A-Za-z0-9_$]+\.bagListLoading \|\| [A-Za-z0-9_$]+\.atlasListLoading\)",
        regex::escape(computed_p)
    ))
    .unwrap();
    let atlas_loading_var = atlas_loading_re
        .captures(atlas_text)
        .ok_or("atlas loading computed changed")?[1]
        .to_owned();
    let atlas_return = atlas_component
        .return_start
        .ok_or("MainPanelAtlasTab 缺少 returnStart")?;
    let global_store_p = require_import(&pi, "globalStore")?;
    panel_edits.push(Edit::new(
        atlas_return,
        atlas_return,
        format!(
            "const __atlasProgress={computed_p}(()=>__lg.collectionProgress({category_rows}.value,{atlas_loading_var}.value)),__atlasProgressTitle={computed_p}(()=>['全图鉴收集进度','全角色收集进度','全配件收集进度','全表情收集进度'][{category_index}.value]||'全图鉴收集进度');\n\
             let __disposeAtlasEquip=null;\n\
             {on_mounted_p}(()=>{{__disposeAtlasEquip=__lg.mountEquipmentBar?.(document.body,{{page:'atlas',floating:true,emitSelect:x=>{atlas_emit}('select-appearance',x)}})||null;}});\n\
             {on_unmounted_p}(()=>{{__disposeAtlasEquip?.();__disposeAtlasEquip=null;}});\n"
        ),
    ));
    let tab_anchor = "null, 8, [\"modelValue\", \"tabs\"]),";
    if atlas_text.match_indices(tab_anchor).count() != 1 {
        return Err("atlas tab header changed".into());
    }
    let progress_ui = format!(
        " ({open_block_p}(true),{create_elem_block_p}('section',{{key:'account-atlas-progress','data-atlas-progress':'online',style:{{padding:'12px 4px 14px',width:'100%',boxSizing:'border-box'}}}},[\n\
 {h}('div',{{style:{{display:'flex',justifyContent:'space-between',alignItems:'center',gap:'12px',fontSize:'14px',color:'#927b65',marginBottom:'8px'}}}},[\n\
 {h}('span',null,__atlasProgressTitle.value),{h}('strong',{{style:{{fontVariantNumeric:'tabular-nums',color:'#996644'}}}},\n\
 !{global_store_p}.isLoggedIn?'登录后查看':{atlas_loading_var}.value?'正在读取…':__atlasProgress.value.collected+'/'+__atlasProgress.value.total+' · '+__atlasProgress.value.percent.toFixed(1)+'%')]),\n\
 {h}('div',{{role:'progressbar','aria-label':'真实账号'+__atlasProgressTitle.value,'aria-valuemin':0,'aria-valuemax':__atlasProgress.value.total,'aria-valuenow':__atlasProgress.value.collected,'aria-busy':{atlas_loading_var}.value,style:{{height:'9px',width:'100%',background:'#ecddc4',borderRadius:'20px',overflow:'hidden'}}}},[\n\
 {h}('span',{{style:{{display:'block',height:'100%',width:({global_store_p}.isLoggedIn?__atlasProgress.value.percent:0)+'%',background:'linear-gradient(90deg,#e4b56f,#c58b51)',borderRadius:'inherit',transition:'width .25s ease'}}}})])],-2)),"
    );
    let progress_at = atlas_component.start + atlas_text.find(tab_anchor).unwrap() + tab_anchor.len();
    panel_edits.push(Edit::new(progress_at, progress_at, progress_ui));

    let bag_merge_re = Regex::new(
        r"\(\s*([A-Za-z0-9_$]+)\(\s*([A-Za-z0-9_$]+)\.atlasList\s*,\s*([A-Za-z0-9_$]+)\.bagList\s*\)\s*\)",
    )
    .unwrap();
    if let Some(m) = bag_merge_re.captures(&panel_orig) {
        let span = m.get(0).unwrap();
        panel_edits.push(Edit::new(
            span.start(),
            span.end(),
            format!(
                "({}({}.atlasList, window.__WUWA_LOCAL_ATLAS__?.ownedBag?.() || {}.bagList))",
                &m[1], &m[2], &m[3]
            ),
        ));
    } else {
        eprintln!("warn: 找不到图鉴与背包的合并点，跳过「未拥有角标」");
    }

    let clickable_re = Regex::new(r#""is-item-clickable":\s*([A-Za-z0-9_$]+)"#).unwrap();
    for caps in clickable_re.captures_iter(&panel_orig) {
        let m = caps.get(0).unwrap();
        if panel_orig.as_bytes().get(m.end()) == Some(&b'.') {
            continue;
        }
        let name = &caps[1];
        panel_edits.push(Edit::new(
            m.start(),
            m.end(),
            format!(
                "\"is-item-clickable\": (__c => window.__WUWA_LOCAL_ATLAS__ ? Boolean(__c?.asset_id) : {name}(__c))"
            ),
        ));
    }

    let preset_add_re = Regex::new(
        r#"\{\s*"preset-item--add":\s*([A-Za-z0-9_$]+)\.kind\s*===\s*"add"\s*\}"#,
    )
    .unwrap();
    for caps in preset_add_re.captures_iter(&panel_orig) {
        let m = caps.get(0).unwrap();
        let item = &caps[1];
        panel_edits.push(Edit::new(
            m.start(),
            m.end(),
            format!(
                "{{\"preset-item--add\": {item}.kind === \"add\", \"preset-item--account\": {item}.kind === \"preset\" && ({item}.preset?.preset_id ?? 0) > 0, \"preset-item--local\": {item}.kind === \"preset\" && ({item}.preset?.preset_id ?? 0) <= 0}}"
            ),
        ));
    }

    let bag_component = find_component(p_raw, "MainPanelBagTab")?;
    let bag_text = &panel_orig[bag_component.start..bag_component.end];
    let panel_select_re = Regex::new(r"onSelectItem\s*:\s*([A-Za-z0-9_$]+)\s*,").unwrap();
    let mut wrapped_panel_select = 0usize;
    for (range, force_official) in [
        (atlas_component.start..atlas_component.end, false),
        (bag_component.start..bag_component.end, true),
    ] {
        for caps in panel_select_re.captures_iter(&panel_orig[range.clone()]) {
            let m = caps.get(0).unwrap();
            let handler = &caps[1];
            wrapped_panel_select += 1;
            panel_edits.push(Edit::new(
                range.start + m.start(),
                range.start + m.end(),
                format!(
                    "onSelectItem: (__c => {{ const __lg=window.__WUWA_LOCAL_ATLAS__; if(__lg?.beginPanelSelect) return __lg.beginPanelSelect(__c, __next=>{{ window.__WUWA_PENDING_CHOICE__=__next.wuwa_choice; try{{return {handler}(__next);}}finally{{window.__WUWA_PENDING_CHOICE__=null;}} }}, {force_official}); return {handler}(__c); }}),"
                ),
            ));
        }
    }
    if wrapped_panel_select != 2 {
        return Err(format!("MainPanelAtlasTab/BagTab onSelectItem anchor count changed: {wrapped_panel_select}"));
    }
    let bag_emit = Regex::new(r#"([A-Za-z0-9_$]+)\("select-appearance","#)
        .unwrap()
        .captures(bag_text)
        .ok_or("MainPanelBagTab select-appearance emit missing")?[1]
        .to_owned();
    let bag_click_re = Regex::new(&format!(
        r#"([A-Za-z0-9_$]+)\(([A-Za-z0-9_$]+)\) && {}\("select-appearance", ([A-Za-z0-9_$]+)\)"#,
        regex::escape(&bag_emit)
    ))
    .unwrap();
    let bag_click_m = bag_click_re
        .captures_iter(bag_text)
        .find(|c| &c[2] == &c[3])
        .ok_or("MainPanelBagTab click handler changed")?;
    let bc_span = bag_click_m.get(0).unwrap();
    panel_edits.push(Edit::new(
        bag_component.start + bc_span.start(),
        bag_component.start + bc_span.end(),
        format!(
            "(window.__WUWA_PENDING_CHOICE__ === \"local\" ? Boolean({arg}?.asset_id) : (__lg.enabled.value ? __lg.canSelect({arg}) : {chk}({arg}))) && {bag_emit}(\"select-appearance\", {arg})",
            chk = &bag_click_m[1],
            arg = &bag_click_m[2],
        ),
    ));

    let rem_owned_re = Regex::new(&format!(
        r#"(const ([A-Za-z0-9_$]+) = [A-Za-z0-9_$]+\.bagList\.find\([^\n]+?\);\s*if \([A-Za-z0-9_$]+\) \{{\s*{}\("select-appearance", )([A-Za-z0-9_$]+)(\);)"#,
        regex::escape(&bag_emit)
    ))
    .unwrap();
    let rem_owned_m = rem_owned_re
        .captures_iter(bag_text)
        .find(|c| &c[2] == &c[3])
        .ok_or("MainPanelBagTab emote remove branch changed")?;
    let ro_span = rem_owned_m.get(0).unwrap();
    panel_edits.push(Edit::new(
        bag_component.start + ro_span.start(),
        bag_component.start + ro_span.end(),
        format!(
            "{}{{...{}, __wuwaRemove: !0}}{}",
            &rem_owned_m[1], &rem_owned_m[3], &rem_owned_m[4]
        ),
    ));
    let rem_fallback_re = Regex::new(&format!(
        r#"([A-Za-z0-9_$]+ && {}\("select-appearance", \{{\s*)(asset_code: "",)"#,
        regex::escape(&bag_emit)
    ))
    .unwrap();
    let rem_fb_m = rem_fallback_re
        .captures(bag_text)
        .ok_or("MainPanelBagTab emote remove fallback changed")?;
    let rf_span = rem_fb_m.get(0).unwrap();
    panel_edits.push(Edit::new(
        bag_component.start + rf_span.start(),
        bag_component.start + rf_span.end(),
        format!("{}__wuwaRemove: !0,\n          {}", &rem_fb_m[1], &rem_fb_m[2]),
    ));

    let bag_list_re = Regex::new(
        r"return ([A-Za-z0-9_$]+) \? ([A-Za-z0-9_$]+)\.bagList\.filter\(([A-Za-z0-9_$]+) => ([A-Za-z0-9_$]+)\.asset_type === ([A-Za-z0-9_$]+)\) : ([A-Za-z0-9_$]+)\.bagList",
    )
    .unwrap();
    let bl_m = bag_list_re
        .captures_iter(bag_text)
        .find(|c| &c[1] == &c[5] && &c[2] == &c[6] && &c[3] == &c[4])
        .ok_or("MainPanelBagTab bagList computed changed")?;
    let bl_span = bl_m.get(0).unwrap();
    panel_edits.push(Edit::new(
        bag_component.start + bl_span.start(),
        bag_component.start + bl_span.end(),
        format!(
            "const __mb=__lg.mergeBag?__lg.mergeBag({src}.bagList):{src}.bagList; return {tab} ? __mb.filter({it} => {it}.asset_type === {tab}) : __mb",
            src = &bl_m[2],
            tab = &bl_m[1],
            it = &bl_m[3],
        ),
    ));

    let bag_return = bag_component
        .return_start
        .ok_or("MainPanelBagTab 缺少 returnStart")?;
    panel_edits.push(Edit::new(
        bag_return,
        bag_return,
        format!(
            "let __disposeBagEquip=null;\n\
             {on_mounted_p}(()=>{{__disposeBagEquip=__lg.mountEquipmentBar?.(document.body,{{page:'bag',floating:true,emitSelect:x=>{bag_emit}('select-appearance',x)}})||null;}});\n\
             {on_unmounted_p}(()=>{{__disposeBagEquip?.();__disposeBagEquip=null;}});\n"
        ),
    ));

    let bag_guard = format!("if (!{global_store_p}.isLoggedIn)");
    if bag_text.match_indices(&bag_guard).count() != 2 {
        return Err("preset login guard layout changed".into());
    }
    for (idx, _) in bag_text.match_indices(&bag_guard) {
        panel_edits.push(Edit::new(
            bag_component.start + idx,
            bag_component.start + idx + bag_guard.len(),
            format!("if (!{global_store_p}.isLoggedIn && !__lg.enabled.value)"),
        ));
    }
    let delete_guard_re = Regex::new(&format!(
        r"if \([A-Za-z0-9_$]+\.stopPropagation\(\), !{}\.isLoggedIn\)",
        regex::escape(global_store_p)
    ))
    .unwrap();
    let del_m = delete_guard_re
        .find(bag_text)
        .ok_or("preset delete login guard changed")?;
    let del_str = del_m.as_str();
    panel_edits.push(Edit::new(
        bag_component.start + del_m.start(),
        bag_component.start + del_m.end(),
        format!(
            "{} && !__lg.enabled.value)",
            &del_str[..del_str.len() - 1]
        ),
    ));

    let mut panel = apply_edits(&panel_orig, panel_edits)?;
    panel = rec.replace(
        &panel,
        "= [\"common\", \"uncommon\", \"rare\", \"epic\"];",
        "= [\"mod\", \"common\", \"uncommon\", \"rare\", \"epic\"];",
    )?;
    let bs_re = Regex::new(
        r"const ([A-Za-z0-9_$]+) = [A-Za-z0-9_$]+\.trim\(\)\.toLowerCase\(\);\s*return [A-Za-z0-9_$]+\(`select_rarity_\$\{([A-Za-z0-9_$]+)\}`",
    )
    .unwrap();
    let bs_m = bs_re
        .captures_iter(&panel)
        .find(|c| &c[1] == &c[2])
        .ok_or("BagAtlasFilters rarity label helper changed")?;
    let bs_whole = bs_m.get(0).unwrap().as_str().to_owned();
    let bs_var = bs_m[1].to_owned();
    let bs_new = bs_whole.replacen(
        "return ",
        &format!("if ({bs_var} === \"mod\") return \"MOD\";\n  return "),
        1,
    );
    panel = rec.replace(&panel, &bs_whole, &bs_new)?;
    let panel_accessory_alias = require_import(&pi, "getUserAccessoryOffset")?;
    if let Ok(patched) = patch_accessory_transform(&mut rec, &panel, panel_accessory_alias) {
        panel = patched;
    }
    let update_marker = "\"setting-btn btn-check-update\"";
    if panel.match_indices(update_marker).count() != 1 {
        return Err("official update button contract changed".into());
    }
    let marker_at = panel.find(update_marker).unwrap();
    let call_at = panel[marker_at..]
        .find("onClick:")
        .map(|o| marker_at + o)
        .ok_or("official update button onClick missing")?;
    let mod_call = format!("{with_modifiers}(");
    let handler_rel = panel[call_at..]
        .find(&mod_call)
        .map(|o| call_at + o + mod_call.len())
        .ok_or("official update button withModifiers( missing")?;
    let handler_end = panel[handler_rel..]
        .find(',')
        .map(|o| handler_rel + o)
        .ok_or("official update button handler delimiter missing")?;
    let raw_handler = &panel[handler_rel..handler_end];
    let handler = raw_handler.trim();
    if handler.is_empty()
        || !handler
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$')
    {
        return Err(format!("official update handler invalid: {raw_handler}"));
    }
    let trimmed_start = handler_rel + raw_handler.find(handler).unwrap();
    panel.replace_range(
        trimmed_start..trimmed_start + handler.len(),
        "__openCommunityUpdate",
    );

    let unfav = require_import(&pi, "unfavoriteAsset")?;
    let fav = require_import(&pi, "favoriteAsset")?;
    let fav_re = Regex::new(&format!(
        r"([A-Za-z0-9_$]+)\.value \? await ([A-Za-z0-9_$]+)\(await {}\(([A-Za-z0-9_$]+)\.item\.asset_id\)\) : await ([A-Za-z0-9_$]+)\(await {}\(([A-Za-z0-9_$]+)\.item\.asset_id\)\)",
        regex::escape(unfav),
        regex::escape(fav)
    ))
    .unwrap();
    let fav_caps = fav_re
        .captures_iter(&panel)
        .find(|c| &c[2] == &c[4] && &c[3] == &c[5])
        .ok_or("Favorite toggle layout changed")?;
    let fav_pos = fav_caps.get(0).unwrap().start();
    let fav_flag = fav_caps[1].to_owned();
    let fav_item = fav_caps[3].to_owned();
    panel.insert_str(
        fav_pos,
        &format!("(__lg.isModAsset?.({fav_item}.item) || (__lg.enabled.value && {fav_item}.item?.owned === false)) ? __lg.favorite({fav_item}.item.asset_id,!{fav_flag}.value) : "),
    );

    // Phase 2: Desktop assistant + platform hooks (assistant_core + WindowsHooks)
    let mut facade_files = vec!["assistant_dashboard.js", "desktop_assistant.js"];
    if platform == Platform::Windows {
        facade_files.push("desktop_context_menu.js");
    }
    let mut factory_parts = Vec::with_capacity(facade_files.len());
    for fname in facade_files {
        factory_parts.push(render_frontend_module(repo_root, fname, platform)?);
    }
    let factory = factory_parts.join("\n");

    let mut handlers = Vec::with_capacity(2);
    for event in ["key-press", "key-release"] {
        let listen_sym = require_import(&mi, "listen")?;
        let re = Regex::new(&format!(
            r#"{}\("{event}", (\w+) => \{{\s*([A-Za-z0-9_$]+)\(([A-Za-z0-9_$]+)\.payload\)"#,
            regex::escape(listen_sym)
        ))
        .unwrap();
        let caps = re
            .captures_iter(&main_orig)
            .find(|c| &c[1] == &c[3])
            .ok_or_else(|| format!("缺少键盘事件监听：{event}"))?;
        handlers.push(caps[2].to_owned());
    }
    let press_fn = named(&m_raw.functions, &handlers[0])?;
    let press_text = &main_orig[press_fn.start..press_fn.end];
    let first_guard_caps = Regex::new(r"if \(([^\n]+)\) return;")
        .unwrap()
        .captures(press_text)
        .ok_or("按键处理缺少守卫条件")?;
    let press_param = param_of(&handlers[0])?.unwrap_or_else(|| "e".into());
    let release_param = param_of(&handlers[1])?.unwrap_or_else(|| "e".into());
    let held_guard = Regex::new(&format!(
        r"[A-Za-z0-9_$]+\.has\({}\)",
        regex::escape(&press_param)
    ))
    .unwrap()
    .find_iter(&first_guard_caps[1])
    .last()
    .ok_or("按键守卫缺少 held_guard")?
    .as_str()
    .to_owned();
    main = rec.replace(
        &main,
        &format!("function {}({press_param}) {{", handlers[0]),
        &format!("function {}({press_param},__assistantVirtual=false) {{", handlers[0]),
    )?;
    main = rec.replace(
        &main,
        &first_guard_caps[0],
        &format!(
            "if (__assistantVirtual ? {held_guard} : ({})) return;\n        if (!__assistantVirtual) __lg.assistant?.onGlobalKey?.({press_param}, true);",
            &first_guard_caps[1]
        ),
    )?;
    // 官方 1.0.6 在按键反馈旁加入了概率表情触发 `ga()`；虚拟 F24 连点不应触发官方概率表情。
    let random_emote_pair_re = Regex::new(
        r"([A-Za-z0-9_$]+\(\)),\s*([A-Za-z0-9_$]+\(\)),\s*([A-Za-z0-9_$]+\s*&&\s*[A-Za-z0-9_$]+\(\))",
    )
    .unwrap();
    if let Some(pair_caps) = random_emote_pair_re.captures(press_text) {
        let old_pair = pair_caps[0].to_owned();
        let new_pair = format!(
            "{}, !__assistantVirtual && {}, {}",
            &pair_caps[1], &pair_caps[2], &pair_caps[3]
        );
        main = rec.replace(&main, &old_pair, &new_pair)?;
    }
    main = rec.replace(
        &main,
        &format!("function {}({release_param}) {{", handlers[1]),
        &format!(
            "function {}({release_param}) {{\n        __lg.assistant?.onGlobalKey?.({release_param}, false);",
            handlers[1]
        ),
    )?;

    let chest_fn = function_for(&m_raw.functions, &main_orig, "openChest failed")?;
    let chest_text = &main_orig[chest_fn.start..chest_fn.end];
    let cost = Regex::new(&format!(r"{}\.totalClickCount < ([A-Za-z0-9_$]+)", regex::escape(store)))
        .unwrap()
        .captures(chest_text)
        .ok_or("chest cost anchor missing")?[1]
        .to_owned();
    let anim_caps = Regex::new(r"const (\w+) = ([A-Za-z0-9_$]+)\(e\);")
        .unwrap()
        .captures(chest_text)
        .ok_or("chest animation anchor missing")?;
    let anim_var = anim_caps[1].to_owned();
    let animation = anim_caps[2].to_owned();

    let ready_re = Regex::new(&format!(
        r"([A-Za-z0-9_$]+) = {}\(\(\) => ([A-Za-z0-9_$]+)\.value \|\| ![A-Za-z0-9_$]+\.isLoggedIn \? !0 : ([A-Za-z0-9_$]+)\.value <= 0\)",
        regex::escape(computed_sym)
    ))
    .unwrap();
    let ready_pairs: Vec<(String, String)> = ready_re
        .captures_iter(&main_orig)
        .map(|c| (c[1].to_owned(), c[3].to_owned()))
        .collect();
    if ready_pairs.len() != 2 {
        return Err(format!(
            "chest readiness contract (expected two ready computeds, got {})",
            ready_pairs.len()
        ));
    }
    let (left_ready, left_rem) = &ready_pairs[0];
    let (right_ready, right_rem) = &ready_pairs[1];
    let busy_caps = Regex::new(r"if \(([A-Za-z0-9_$]+)\.value \|\| ([A-Za-z0-9_$]+)\.value\) return;")
        .unwrap()
        .captures(chest_text)
        .ok_or("chest busy guard contract missing")?;
    let (busy_open, blocked_chest) = (&busy_caps[1], &busy_caps[2]);

    shared = rec.replace(
        &shared,
        "c === 10002 || c === 10003 || r === 401 || r === 403",
        "c === 10002 || c === 10003 || r === 401",
    )?;
    shared = rec.replace(
        &shared,
        "function isAppUpdaterEnabled() {",
        "function isAppUpdaterEnabled() {\n return false;",
    )?;
    shared = rec.replace(
        &shared,
        "function isForceUpdateLocked() {",
        "function isForceUpdateLocked() {\n return window.__WUWA_LOCAL_ATLAS__?.assistant?.updateRequired.value === true;",
    )?;
    shared = rec.replace(
        &shared,
        "function schedulePreloadAppUiImages() {",
        "function schedulePreloadAppUiImages() {\n return;",
    )?;
    shared = rec.replace(
        &shared,
        "gameMode: t(\"setting_game_mode\"),",
        "gameMode: t(\"setting_game_mode\"),\n    switchDisplay: t(\"setting_screen_btn\"),",
    )?;

    let report_sticker = require_import(&mi, "reportSendSticker")?;
    let emote_fn = function_for(&m_raw.functions, &main_orig, &format!("{report_sticker}({{"))?;
    let emote_text = &main_orig[emote_fn.start..emote_fn.end];
    if !emote_text.contains("e.src") || !emote_text.contains(".push({") {
        return Err("manual emote rendering contract changed".into());
    }
    let emote_items = Regex::new(&format!(
        r#""emote-items": ([A-Za-z0-9_$]+)\.value,\s*onSelect: {}"#,
        regex::escape(&emote_fn.name)
    ))
    .unwrap()
    .captures(&main_orig)
    .ok_or("emote selection binding changed")?[1]
        .to_owned();
    let emote_url = Regex::new(&format!(
        r#""asset-url": ([A-Za-z0-9_$]+),\s*"emote-items": {}"#,
        regex::escape(&emote_items)
    ))
    .unwrap()
    .captures(&main_orig)
    .ok_or("emote asset url binding changed")?[1]
        .to_owned();
    let sync_call_caps = Regex::new(&format!(
        r"{}\.isLoggedIn && ([A-Za-z0-9_$]+)\(e\.id\)",
        regex::escape(store)
    ))
    .unwrap()
    .captures(emote_text)
    .ok_or("original room emote send contract changed")?;
    main = rec.replace(
        &main,
        &sync_call_caps[0],
        &format!(
            "{store}.isLoggedIn && (!__lg.enabled.value || __lg.officialOwned?.(e.id, 'emote')) && {}(e.id)",
            &sync_call_caps[1]
        ),
    )?;

    let mut facade_locals = String::from(
        "\nif(localAtlasController)localAtlasController.assistant=createDesktopAssistant({ref,window,atlas:localAtlasController,displayName:resolveAssetDisplayName,officialSettings:loadDesktopCatSettings});\nwindow.__WUWA_OPEN_PANEL_TAB__=tab=>invoke(\"open_panel_window\",{payload:{tab}}).then(()=>true).catch(()=>false);",
    );
    if platform == Platform::Windows {
        facade_locals.push_str(
            "\nif(localAtlasController)localAtlasController.contextMenu=createDesktopContextMenu({invoke,request:(path,body)=>localAtlasController.request(path,body),settings:loadDesktopCatSettings,visible:()=>petDockVisibleForMenu,labels:async()=>{try{return await getNativeMenuLabels(formatShortcut((await getAppShortcuts()).togglePet));}catch(error){return {};}},report:details=>localAtlasController.request('/diagnostic',details)});",
        );
    }
    shared = rec.replace(
        &shared,
        "window.__WUWA_LOCAL_ATLAS__ = localAtlasController;",
        &format!("{factory}\nwindow.__WUWA_LOCAL_ATLAS__ = localAtlasController;{facade_locals}"),
    )?;
    shared = rec.replace(
        &shared,
        "localAtlasController.ready.then(async () => { localStartOnlineServices(); await bootstrap(); localAtlasController.startOverlay(); })",
        "Promise.all([localAtlasController.ready,localAtlasController.assistant.ready]).then(async () => { localStartOnlineServices(); await bootstrap(); localAtlasController.startOverlay(); })",
    )?;

    main = rec.replace(
        &main,
        &format!("const {anim_var} = {animation}(e);"),
        &format!(
            "const __assistantAttempt=__lg.assistant.beginChest(e);\n        const {anim_var} = {animation}(e);"
        ),
    )?;
    let report_reward_succ = require_import(&mi, "reportRewardClaimSucc")?;
    let reward_re = Regex::new(&format!(
        r"(?m)^([ \t]*){}\(\{{\s*\n\s*itemId:\s*([A-Za-z0-9_$]+)\.data\.asset_id,",
        regex::escape(report_reward_succ)
    ))
    .unwrap();
    let reward_caps = reward_re
        .captures(&main)
        .ok_or("chest reward success anchor missing")?;
    let reward_whole = reward_caps[0].to_owned();
    let reward_indent = &reward_caps[1];
    let reward_var = &reward_caps[2];
    main = rec.replace(
        &main,
        &reward_whole,
        &format!(
            "{reward_indent}__lg.assistant.chestSucceeded(__assistantAttempt,{reward_var}.data);\n{reward_whole}"
        ),
    )?;

    let room_field = req_field("currentRoomId")?;
    let room_members_field = req_field("roomMembers")?;
    let members = format!(
        "{}.value",
        &Regex::new(r"^([A-Za-z0-9_$]+)\.value")
            .unwrap()
            .captures(room_members_field)
            .ok_or("roomMembers 格式异常")?[1]
    );
    let input_room = req_field("roomIdInput")?;
    let join_fn = m_raw
        .cases
        .get("join-room")
        .ok_or("缺少 case join-room")?;
    let with_mod_m = require_import(&mi, "withModifiers")?;
    let open_settings = Regex::new(&format!(
        r#"class: "settings-btn"[\s\S]{{0,300}}?onClick: {}\(([A-Za-z0-9_$]+),"#,
        regex::escape(with_mod_m)
    ))
    .unwrap()
    .captures(&main_orig)
    .ok_or("settings-btn onClick 锚点丢失")?[1]
        .to_owned();
    let open_tab = function_for(&m_raw.functions, &main_orig, "[panel] open tab failed")?
        .name
        .clone();
    let quit_fn = Regex::new(r#""tray-quit", \(\) => \{\s*([A-Za-z0-9_$]+)\(\)"#)
        .unwrap()
        .captures(&main_orig)
        .ok_or("tray-quit 锚点丢失")?[1]
        .to_owned();
    let persist_imp = require_import(&mi, "listenPersistClicksBeforeExit")?;
    let persist_original = Regex::new(&format!(
        r"(?s){}\(async \(\) => \{{\s*([\s\S]+?)\n\s*\}}\)",
        regex::escape(persist_imp)
    ))
    .unwrap()
    .captures(&main_orig)
    .ok_or("listenPersistClicksBeforeExit 锚点丢失")?[1]
        .to_owned();
    main = rec.replace(
        &main,
        &format!("async function {quit_fn}() {{"),
        &format!("async function {quit_fn}() {{\n try{{await __lg.assistant.flush();}}catch{{}}"),
    )?;

    let tab_pos = main
        .find(&format!("function {open_tab}("))
        .ok_or("open_tab definition missing in patched main")?;
    let search_start = find_char_boundary_backward(&main, tab_pos.saturating_sub(6));
    let search_end = {
        let mut e = (tab_pos + 600).min(main.len());
        while e < main.len() && !main.is_char_boundary(e) {
            e += 1;
        }
        e
    };
    let tab_guard_re = Regex::new(&format!(
        r"(?:async )?function {}\(([A-Za-z0-9_$]+)\)\s*\{{\s*if \(([A-Za-z0-9_$]+)\(\)\) \{{\s*{}\(",
        regex::escape(&open_tab),
        regex::escape(show_toast_sym)
    ))
    .unwrap();
    let tab_caps = tab_guard_re
        .captures(&main[search_start..search_end])
        .ok_or("panel update-lock guard changed")?;
    let old_guard = tab_caps[0].to_owned();
    let tab_param = &tab_caps[1];
    let lock_fn = &tab_caps[2];
    let new_guard = old_guard.replacen(
        &format!("if ({lock_fn}()) {{"),
        &format!("if ({tab_param} !== \"console\" && {lock_fn}()) {{"),
        1,
    );
    main = rec.replace(&main, &old_guard, &new_guard)?;

    let mut code_prefix = String::new();
    let mut blocked_expr = "__lg.assistant.updateRequired.value".to_owned();
    let on_mounted_m = require_import(&mi, "onMounted")?;
    if platform == Platform::Windows {
        let (patched_main, ctx_patch) =
            patch_windows_context_menu(&main, &main_orig, &m_raw, &mi, &open_tab)?;
        main = patched_main;
        code_prefix = format!(
            "\n{on_mounted_m}(()=>{{window.setTimeout(()=>__lg?.contextMenu?.initialize({}).catch(error=>console.warn('[context-menu] initialize',error)),1500);}});",
            ctx_patch.context_actions
        );
        blocked_expr = "__lg.assistant.updateRequired.value||Boolean(__lg.contextMenu?.isOpen())".into();
    }

    let invoke_m = require_import(&mi, "invoke$1")?;
    let listen_m = require_import(&mi, "listen")?;
    let on_unmounted_m = require_import(&mi, "onUnmounted")?;
    let code = format!(
        "{code_prefix}\n\
let __unlistenSwitchDisplay=null;\n\
{on_mounted_m}(async()=>{{__unlistenSwitchDisplay=await {listen_m}('tray-switch-display',async()=>{{if(__lg.assistant?.updateRequired?.value)return;try{{const ok=await window.__WUWA_SWITCH_DISPLAY__?.();if(ok===false){show_toast_sym}(window.__WUWA_SWITCH_DISPLAY_REASON__==='failed'?'切换屏幕失败':'未检测到其他可切换的显示器');}}catch(error){{{show_toast_sym}(error?.message||'切换屏幕失败');}}}});}});\n\
{on_unmounted_m}(()=>{{__unlistenSwitchDisplay?.();}});\n\
{on_mounted_m}(()=>{{window.setTimeout(()=>__lg.assistant.startMain({{\n\
 total:()=>{store}.cumulativeClickCount,balance:()=>{store}.totalClickCount,\n\
 account:()=>String({store}.userInfo?.cuid||{store}.userInfo?.user_id||{store}.userInfo?.uid||'guest'),\n\
 loggedIn:()=>{store}.isLoggedIn,blocked:()=>{blocked_expr},\n\
 press:key=>{press_h}(key,true),release:{release_h},chestCost:{cost},\n\
 chests:()=>({{left:{{remaining:Math.max(0,{left_rem}.value),ready:{left_ready}.value}},right:{{remaining:Math.max(0,{right_rem}.value),ready:{right_ready}.value}},cooldown:1800000,busy:{busy_open}.value||{blocked_chest}.value}}),\n\
 emotes:()=>({emote_items}.value||[]).map(item=>({{id:item.id,name:item.name,src:item.src||(item.name?((window.__WUWA_MOD_ASSET_PATH__&&window.__WUWA_MOD_ASSET_PATH__('emote/'+item.name))||{emote_url}('emote/'+item.name)):'')}})),\n\
 sendEmote:item=>{emote_send}(item),\n\
 toast:{show_toast_sym},\n\
 openSettings:{open_settings},\n\
 openView:async view=>{{\n\
   if(__lg.assistant.updateRequired.value)return;\n\
   await {open_tab}(view==='atlas'?'atlas':(['settings','setting'].includes(view)?'setting':'console'));\n\
   const send=()=>{{{invoke_m}('plugin:event|emit',{{event:'local-assistant-view',payload:view}}).catch(()=>{{}});}};\n\
   send();window.setTimeout(send,800);window.setTimeout(send,2200);\n\
 }},\n\
 quit:{quit_fn},\n\
 persistOriginal:async()=>{{{persist_original}}},\n\
 refreshBag:async()=>{{await {bag_fn}();}},\n\
 listenClicks:callback=>{watch_sym}(()=>{store}.localClickCount,(next,prev)=>{{if(Number(next)===Number(prev)+1)callback(1);}},{{flush:'sync'}}),\n\
 listenRoom:callback=>{watch_sym}([()=>{room_field},()=>{members}.map(x=>[x.id,x.nickname,x.isOwner]).join('|')],()=>{{
   const owner={members}.find(x=>x.isOwner);if({room_field})callback(String({room_field}),owner?.nickname||'').catch(()=>{{}});
 }},{{immediate:true}}),\n\
 listenJoin:callback=>{listen_m}('local-assistant-join',event=>callback(String(event.payload))),\n\
 join:async code=>{{{input_room}=code;await {join_fn}();}}\n\
}}).catch(error=>console.error('[assistant]',error)),3000);}});\n",
        press_h = handlers[0],
        release_h = handlers[1],
        emote_send = emote_fn.name,
        bag_fn = bag_loader.name,
    );
    main = rec.replace(
        &main,
        "let __localSaved=null,__skipLocalSelectChoice=false,__skipLocalReorder=false,__officialApplyDepth=0;",
        &format!("{code}\nlet __localSaved=null,__skipLocalSelectChoice=false,__skipLocalReorder=false,__officialApplyDepth=0;"),
    )?;

    let monitor_name = fs::read_dir(&readable_assets)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .find(|name| name.starts_with("switchDisplayMonitor-") && name.ends_with(".js"))
        .ok_or("缺少 switchDisplayMonitor-*.js 模块")?;
    let mut monitor = read_normalized_js(&readable_assets.join(&monitor_name))?;
    let rn_re = Regex::new(
        r"return \[\.\.\.([A-Za-z0-9_$]+)\]\.sort\(\(([A-Za-z0-9_$]+), ([A-Za-z0-9_$]+)\) => \{\s*if \(([A-Za-z0-9_$]+)\.owned !== ([A-Za-z0-9_$]+)\.owned\) return ([A-Za-z0-9_$]+)\.owned \? -1 : 1;",
    )
    .unwrap();
    let rn_caps = rn_re
        .captures_iter(&monitor)
        .find(|c| &c[2] == &c[4] && &c[2] == &c[6] && &c[3] == &c[5])
        .ok_or("atlas flat sort rn() anchor changed")?;
    let rn_whole = rn_caps[0].to_owned();
    let rn_a = rn_caps[2].to_owned();
    let rn_b = rn_caps[3].to_owned();
    let rn_new = rn_whole.replacen(
        &format!("if ({rn_a}.owned !== {rn_b}.owned)"),
        &format!(
            "const __tm=({rn_a}.rarity||\"\").toLowerCase()===\"mod\",__am=({rn_b}.rarity||\"\").toLowerCase()===\"mod\";if(__tm!==__am)return __tm?-1:1;\n    if ({rn_a}.owned !== {rn_b}.owned)"
        ),
        1,
    );
    monitor = rec.replace(&monitor, &rn_whole, &rn_new)?;
    let tab_guard =
        "return e === \"bag\" || e === \"atlas\" || e === \"exchange\" || e === \"room\" || e === \"setting\"";
    monitor = rec.replace(&monitor, tab_guard, &format!("{tab_guard} || e === \"console\""))?;
    monitor = patch_monitor_switch_display(&mut rec, &monitor)?;
    if platform == Platform::Windows {
        monitor = patch_windows_monitor_autostart(&monitor);
    }
    fs::write(frontend_dir.join("assets").join(&monitor_name), monitor.as_bytes())
        .map_err(|e| e.to_string())?;

    let assistant_row = format!(
        "{h}('div',{{class:'setting-item','data-desktop-assistant':'true'}},[{h}('div',{{class:'setting-label'}},[{h}('div',{{class:'setting-title'}},'桌宠助手'),{h}('div',{{class:'setting-sub'}},'自动点击与开箱、每日统计、Mod 与挂饰及版本更新')]),{h}('button',{{class:'setting-btn',type:'button',onClick:()=>__lg.assistant.openPanel()}},'打开控制台')]),"
    );
    let gallery_anchor =
        format!("{h}('div',{{class:'setting-item','data-local-gallery-setting':'true'}},[");
    panel = rec.replace(
        &panel,
        &gallery_anchor,
        &format!("{assistant_row}\n{gallery_anchor}"),
    )?;

    let pair_re = Regex::new(r"await [A-Za-z0-9_$]+\(\), await [A-Za-z0-9_$]+\(\)").unwrap();
    let pair_calls: HashSet<String> = pair_re
        .find_iter(&panel)
        .map(|m| m.as_str().to_owned())
        .collect();
    if !pair_calls
        .iter()
        .any(|call| panel.match_indices(call.as_str()).count() == 2)
        && panel.match_indices("await ds(), await xt()").count() != 2
    {
        return Err("panel close lifecycle changed".into());
    }
    let listen_p = require_import(&pi, "listen")?;
    panel = rec.replace(
        &panel,
        "let __panelDisposed=false;",
        &format!(
            "let __assistantViewUnlisten=null;\n\
{on_mounted_p}(async()=>{{__assistantViewUnlisten=await {listen_p}('local-assistant-view',event=>{{\n\
 const view=event.payload;\n\
 if(['overview','rewards','daily','automation','records','rooms','mods','system','update'].includes(view))__lg.assistant.openPanel(view).catch(error=>console.error('[assistant-view]',error));\n\
 else if(['atlas','settings','setting'].includes(view))__lg.assistant.closePanel();\n\
}});}});\n\
{on_unmounted_p}(()=>{{__assistantViewUnlisten?.();}});\n\
let __panelDisposed=false;"
        ),
    )?;

    for (name, text) in [
        (&shared_name, &shared),
        (&main_name, &main),
        (&panel_name, &panel),
    ] {
        fs::write(frontend_dir.join("assets").join(name), text.as_bytes())
            .map_err(|e| e.to_string())?;
    }

    let mut extra_patched_assets = Vec::new();
    for entry in fs::read_dir(base_dir.join("frontend/assets")).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let fname = entry.file_name().to_string_lossy().into_owned();
        if !fname.starts_with("switchDisplayMonitor-") || !fname.ends_with(".js") {
            continue;
        }
        let orig_bytes = fs::read(entry.path()).map_err(|e| e.to_string())?;
        let new_bytes = fs::read(frontend_dir.join("assets").join(&fname)).map_err(|e| e.to_string())?;
        if orig_bytes != new_bytes {
            extra_patched_assets.push(fname);
        }
    }

    let manifest = json!({
        "shared": shared_name,
        "main": main_name,
        "panel": panel_name,
        "settingsSymbol": settings.variable,
        "atlasSymbol": atlas_component.variable,
        "base": base_dir.to_string_lossy(),
        "version": official_version,
    });
    fs::write(
        build_root.join("build_manifest_v2.json"),
        serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    Ok(IntegrationResult {
        manifest,
        patch_log: rec.entries,
        shared_name,
        main_name,
        panel_name,
        extra_patched_assets,
        base_dir,
        frontend_dir,
    })
}

#[cfg(test)]
mod tests;
