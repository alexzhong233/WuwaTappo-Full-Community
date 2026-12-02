use regex::{Captures, Regex};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    path::Path,
};
use super::{Platform, SETTINGS_CONTRACT};

pub(crate) fn capture<'a>(caps: &Captures<'a>, name: &str) -> &'a str {
    caps.name(name).map(|m| m.as_str()).unwrap_or("")
}

pub fn char_to_byte_map(text: &str) -> Vec<usize> {
    let mut map = Vec::with_capacity(text.chars().count() + 1);
    for (byte_idx, _) in text.char_indices() {
        map.push(byte_idx);
    }
    map.push(text.len());
    map
}

pub(crate) fn map_offset(map: &[usize], char_offset: usize, label: &str) -> Result<usize, String> {
    map.get(char_offset)
        .copied()
        .ok_or_else(|| format!("AST 偏移量越界 ({label}): {char_offset} >= {}", map.len()))
}

#[derive(Clone, Debug, Deserialize)]
pub struct FunctionMeta {
    pub name: String,
    pub start: usize,
    pub end: usize,
    pub body: usize,
    #[serde(rename = "bodyEnd")]
    pub body_end: usize,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ComponentMeta {
    pub name: String,
    pub start: usize,
    pub end: usize,
    #[serde(default)]
    pub variable: Option<String>,
    pub body: usize,
    #[serde(rename = "bodyEnd")]
    pub body_end: usize,
    #[serde(rename = "returnStart", default)]
    pub return_start: Option<usize>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ContainerMeta {
    pub start: usize,
    #[allow(dead_code)]
    pub end: usize,
    pub array: usize,
}

#[derive(Clone, Debug, Deserialize)]
pub struct RoomConditionMeta {
    pub start: usize,
    #[allow(dead_code)]
    pub end: usize,
    pub test: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SnapshotMeta {
    pub start: usize,
    pub end: usize,
    pub fields: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct FileMeta {
    #[serde(default)]
    pub imports: BTreeMap<String, String>,
    #[serde(default)]
    pub functions: Vec<FunctionMeta>,
    #[serde(default)]
    pub components: Vec<ComponentMeta>,
    #[serde(default)]
    pub containers: Vec<ContainerMeta>,
    #[serde(rename = "roomConditions", default)]
    pub room_conditions: Vec<RoomConditionMeta>,
    #[serde(default)]
    pub cases: BTreeMap<String, String>,
    #[serde(default)]
    pub snapshots: Vec<SnapshotMeta>,
}

impl FileMeta {
    pub(crate) fn convert_offsets_to_bytes(&mut self, map: &[usize]) -> Result<(), String> {
        for f in &mut self.functions {
            f.start = map_offset(map, f.start, &f.name)?;
            f.end = map_offset(map, f.end, &f.name)?;
            f.body = map_offset(map, f.body, &f.name)?;
            f.body_end = map_offset(map, f.body_end, &f.name)?;
        }
        for c in &mut self.components {
            c.start = map_offset(map, c.start, &c.name)?;
            c.end = map_offset(map, c.end, &c.name)?;
            c.body = map_offset(map, c.body, &c.name)?;
            c.body_end = map_offset(map, c.body_end, &c.name)?;
            if let Some(rs) = c.return_start {
                c.return_start = Some(map_offset(map, rs, &c.name)?);
            }
        }
        for container in &mut self.containers {
            container.start = map_offset(map, container.start, "container")?;
            container.end = map_offset(map, container.end, "container")?;
            container.array = map_offset(map, container.array, "container.array")?;
        }
        for cond in &mut self.room_conditions {
            cond.start = map_offset(map, cond.start, "roomCondition")?;
            cond.end = map_offset(map, cond.end, "roomCondition")?;
        }
        for snap in &mut self.snapshots {
            snap.start = map_offset(map, snap.start, "snapshot")?;
            snap.end = map_offset(map, snap.end, "snapshot")?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct JsStructure {
    pub shared: String,
    #[allow(dead_code)]
    #[serde(default)]
    pub exports: BTreeMap<String, String>,
    pub files: BTreeMap<String, FileMeta>,
}

#[derive(Clone, Debug)]
pub struct Edit {
    pub start: usize,
    pub end: usize,
    pub value: String,
}

impl Edit {
    pub fn new(start: usize, end: usize, value: impl Into<String>) -> Self {
        Self {
            start,
            end,
            value: value.into(),
        }
    }
}

/// Apply span edits in reverse offset order so earlier indices stay valid.
pub fn apply_edits(text: &str, edits: Vec<Edit>) -> Result<String, String> {
    let mut indexed: Vec<(usize, Edit)> = edits.into_iter().enumerate().collect();
    // Preserve reverse tie-break behavior on identical `(start, end)` if ever present.
    indexed.sort_by(|(idx_a, a), (idx_b, b)| {
        b.start
            .cmp(&a.start)
            .then_with(|| b.end.cmp(&a.end))
            .then_with(|| idx_b.cmp(idx_a))
    });
    let mut out = text.to_owned();
    let mut last = out.len();
    for (_, edit) in indexed {
        if !(edit.start <= edit.end && edit.end <= last) {
            return Err(format!(
                "编辑区间无效或重叠：({}, {}), last={last}",
                edit.start, edit.end
            ));
        }
        if !out.is_char_boundary(edit.start) || !out.is_char_boundary(edit.end) {
            return Err(format!(
                "编辑区间不在 UTF-8 字符边界上：({}, {})",
                edit.start, edit.end
            ));
        }
        out.replace_range(edit.start..edit.end, &edit.value);
        last = edit.start;
    }
    Ok(out)
}

pub fn function_for<'a>(
    functions: &'a [FunctionMeta],
    text: &str,
    needle: &str,
) -> Result<&'a FunctionMeta, String> {
    functions
        .iter()
        .filter(|f| {
            text.get(f.start..f.end)
                .is_some_and(|slice| slice.contains(needle))
        })
        .min_by_key(|f| f.end.saturating_sub(f.start))
        .ok_or_else(|| format!("未找到包含特征 '{needle}' 的函数"))
}

pub fn named<'a>(functions: &'a [FunctionMeta], name: &str) -> Result<&'a FunctionMeta, String> {
    let mut matches = functions.iter().filter(|f| f.name == name);
    let first = matches
        .next()
        .ok_or_else(|| format!("未找到命名函数：{name}"))?;
    if matches.next().is_some() {
        return Err(format!("命名函数不唯一：{name}"));
    }
    Ok(first)
}

/// 在已解析的 AST 函数区间（优先组件内部函数，再回退顶层函数）里读取首个形参名，
/// 避免同名函数出现在文件更靠前位置时被全局正则误匹配。
pub fn fn_param_in_scope(
    text: &str,
    component_functions: &[FunctionMeta],
    all_functions: &[FunctionMeta],
    fn_name: &str,
) -> Result<Option<String>, String> {
    let meta = named(component_functions, fn_name).or_else(|_| named(all_functions, fn_name))?;
    let header = text
        .get(meta.start..meta.body)
        .ok_or_else(|| format!("函数 {fn_name} 区间越界"))?;
    let re = Regex::new(&format!(
        r"(?:async\s+)?function\s+{}\(\s*([A-Za-z0-9_$]+)",
        regex::escape(fn_name)
    ))
    .unwrap();
    Ok(re.captures(header).map(|c| c[1].to_owned()))
}

pub(crate) fn require_import<'a>(imports: &'a BTreeMap<String, String>, key: &str) -> Result<&'a str, String> {
    imports
        .get(key)
        .map(String::as_str)
        .ok_or_else(|| format!("js_structure 缺少导入绑定：{key}"))
}

pub(crate) fn with_alias(imports: &mut BTreeMap<String, String>, canonical: &str) {
    if imports.contains_key(canonical) {
        return;
    }
    let alt = format!("{canonical}$1");
    if let Some(value) = imports.get(&alt).cloned() {
        imports.insert(canonical.to_owned(), value);
    }
}

pub(crate) fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let ty = entry.file_type().map_err(|e| e.to_string())?;
        let target = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else if ty.is_file() {
            fs::copy(entry.path(), target).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Render a module directly from `shared/frontend/<name>` for the target platform,
/// substituting `__WUWA_BRAND__`, `__WUWA_PLATFORM__`, and `__WUWA_ASSISTANT_DEFAULTS__`.
pub fn render_frontend_module(
    repo_root: &Path,
    name: &str,
    platform: Platform,
) -> Result<String, String> {
    let source_path = repo_root.join("shared/frontend").join(name);
    let raw = fs::read_to_string(&source_path)
        .map_err(|e| format!("读取共享前端模块 {} 失败：{e}", source_path.display()))?;
    render_frontend_source(name, &raw, platform)
}

pub fn render_frontend_source(
    name: &str,
    raw: &str,
    platform: Platform,
) -> Result<String, String> {
    let mut rendered = raw
        .replace("__WUWA_BRAND__", platform.brand())
        .replace("__WUWA_PLATFORM__", platform.platform_label());
    if name == "desktop_assistant.js" {
        let contract: Value = serde_json::from_str(SETTINGS_CONTRACT)
            .map_err(|e| format!("解析 assistant-settings.json 失败：{e}"))?;
        let defaults = contract
            .get("defaults")
            .ok_or("assistant-settings.json 缺少 defaults")?;
        let defaults_json = serde_json::to_string(defaults).map_err(|e| e.to_string())?;
        rendered = rendered.replace("__WUWA_ASSISTANT_DEFAULTS__", &defaults_json);
    }
    for placeholder in [
        "__WUWA_BRAND__",
        "__WUWA_PLATFORM__",
        "__WUWA_ASSISTANT_DEFAULTS__",
    ] {
        if rendered.contains(placeholder) {
            return Err(format!("{name} 渲染后仍保留占位符 {placeholder}"));
        }
    }
    Ok(rendered)
}


pub(crate) fn find_component<'a>(meta: &'a FileMeta, name: &str) -> Result<&'a ComponentMeta, String> {
    meta.components
        .iter()
        .find(|c| c.name == name)
        .ok_or_else(|| format!("缺少组件 {name}"))
}

pub(crate) fn find_char_boundary_backward(text: &str, pos: usize) -> usize {
    let mut i = pos.min(text.len());
    while i > 0 && !text.is_char_boundary(i) {
        i -= 1;
    }
    i
}

pub(crate) fn read_normalized_js(path: &Path) -> Result<String, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("读取 JS 失败 ({}): {e}", path.display()))?;
    if raw.contains("\r\n") {
        Ok(raw.replace("\r\n", "\n"))
    } else {
        Ok(raw)
    }
}
