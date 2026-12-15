use regex::{Captures, Regex};
use std::collections::BTreeMap;
use super::{helpers::*, FileMeta, PatchRecorder};

pub(crate) fn patch_emotion_menu_raf(
    rec: &mut PatchRecorder,
    main: &str,
    watch_sym: &str,
) -> Result<String, String> {
    let pattern = r#"(?s)function\s+(?P<fn_name>[A-Za-z0-9_$]+)\(\s*(?P<ts_param>[A-Za-z0-9_$]+)\s*\)\s*\{\s*const\s+(?P<u_var>[A-Za-z0-9_$]+)\s*=\s*Math\.min\(\s*\(\s*(?P<ts_in_min>[A-Za-z0-9_$]+)\s*-\s*(?P<clock_var>[A-Za-z0-9_$]+)\s*\)\s*\/\s*1e3\s*,\s*\.028\s*\)\s*;\s*(?P<clock_assign>[A-Za-z0-9_$]+)\s*=\s*(?P<ts_assign>[A-Za-z0-9_$]+)\s*;\s*(?P<raf_inner>[\s\S]*?;)\s*(?P<raf_var>[A-Za-z0-9_$]+)\s*=\s*requestAnimationFrame\(\s*(?P<fn_in_raf>[A-Za-z0-9_$]+)\s*\)\s*\}\s*;?\s*return\s+(?P<on_mounted>[A-Za-z0-9_$]+)\(\s*\(\s*\)\s*=>\s*\{\s*(?P<clock_reset>[A-Za-z0-9_$]+)\s*=\s*performance\.now\(\s*\)\s*,\s*(?P<raf_start>[A-Za-z0-9_$]+)\s*=\s*requestAnimationFrame\(\s*(?P<fn_start>[A-Za-z0-9_$]+)\s*\)\s*,\s*window\.addEventListener\(\s*["']resize["']\s*,\s*(?P<resize_fn>[A-Za-z0-9_$]+)\s*\)\s*\}\s*\)\s*,\s*(?P<on_unmounted>[A-Za-z0-9_$]+)\(\s*\(\s*\)\s*=>\s*\{\s*cancelAnimationFrame\(\s*(?P<raf_stop>[A-Za-z0-9_$]+)\s*\)\s*,\s*window\.removeEventListener\(\s*["']resize["']\s*,\s*(?P<resize_off>[A-Za-z0-9_$]+)\s*\)\s*,\s*(?P<unmount_tail>[\s\S]*?)\s*\}\s*\)\s*,\s*(?P<render_head>\(\s*[A-Za-z0-9_$]+(?:\s*,\s*[A-Za-z0-9_$]+){0,2}\s*\)\s*=>\s*(?P<open_ref>[A-Za-z0-9_$.]+)\.value\s*\?)"#;
    let re = Regex::new(pattern).map_err(|error| error.to_string())?;
    let matches: Vec<Captures<'_>> = re.captures_iter(main).collect();
    if matches.len() != 1 {
        return Err(format!(
            "EmotionMenu 动画循环锚点数量异常：{}（期望 1）",
            matches.len()
        ));
    }
    let caps = &matches[0];
    let same = capture(caps, "fn_name") == capture(caps, "fn_in_raf")
        && capture(caps, "fn_name") == capture(caps, "fn_start")
        && capture(caps, "ts_param") == capture(caps, "ts_in_min")
        && capture(caps, "ts_param") == capture(caps, "ts_assign")
        && capture(caps, "clock_var") == capture(caps, "clock_assign")
        && capture(caps, "clock_var") == capture(caps, "clock_reset")
        && capture(caps, "raf_var") == capture(caps, "raf_start")
        && capture(caps, "raf_var") == capture(caps, "raf_stop")
        && capture(caps, "resize_fn") == capture(caps, "resize_off");
    if !same {
        return Err("EmotionMenu 动画循环变量绑定不一致".into());
    }
    let whole = caps.get(0).map(|m| m.as_str()).unwrap_or_default();
    let replacement = "let __wuwaRafLast = 0;\nfunction __FN__(__TS__) {\n const __p = __lg.perf?.value || {};\n if (__p.idlePause !== false && !__OPEN__.value) { __RAF__ = 0; return; }\n const __cap = Number(__p.fpsCap) || 0;\n if (!(__cap > 0 && __wuwaRafLast > 0 && __TS__ - __wuwaRafLast < 1000 / __cap - 1)) { __wuwaRafLast = __TS__; const __U__ = Math.min((__TS__ - __CLOCK__) / 1e3, .028); __CLOCK__ = __TS__; __INNER__ }\n __RAF__ = requestAnimationFrame(__FN__)\n}\nfunction __wuwaWakeRaf() { if (!__RAF__) { __CLOCK__ = performance.now(); __wuwaRafLast = 0; __RAF__ = requestAnimationFrame(__FN__); } }\n__WATCH__([__OPEN__, () => __lg.perf?.value?.idlePause], ([__open, __idle]) => { if (__open || __idle === false) __wuwaWakeRaf(); }, { flush: \"sync\" });\nreturn __MOUNTED__(() => { window.addEventListener(\"resize\", __RESIZE__); __wuwaWakeRaf(); }), __UNMOUNTED__(() => { cancelAnimationFrame(__RAF__); __RAF__ = 0; window.removeEventListener(\"resize\", __RESIZE__); __TAIL__ }), __HEAD__"
        .replace("__FN__", capture(caps, "fn_name"))
        .replace("__TS__", capture(caps, "ts_param"))
        .replace("__OPEN__", capture(caps, "open_ref"))
        .replace("__RAF__", capture(caps, "raf_var"))
        .replace("__CLOCK__", capture(caps, "clock_var"))
        .replace("__U__", capture(caps, "u_var"))
        .replace("__INNER__", capture(caps, "raf_inner"))
        .replace("__WATCH__", watch_sym)
        .replace("__MOUNTED__", capture(caps, "on_mounted"))
        .replace("__UNMOUNTED__", capture(caps, "on_unmounted"))
        .replace("__RESIZE__", capture(caps, "resize_fn"))
        .replace("__TAIL__", capture(caps, "unmount_tail"))
        .replace("__HEAD__", capture(caps, "render_head"));
    rec.replace(main, whole, &replacement)
}

pub(crate) fn patch_mouse_move_throttle(
    rec: &mut PatchRecorder,
    main: &str,
) -> Result<String, String> {
    let pattern = r#"(?s)(?P<lc>[A-Za-z0-9_$]+)\s*=\s*await\s+(?P<listen>[A-Za-z0-9_$]+)\(\s*["']mouse-move["']\s*,\s*(?P<ev>[A-Za-z0-9_$]+)\s*=>\s*\{\s*if\s*\(\s*!\s*(?P<disable_ptr>[A-Za-z0-9_$]+)\.value\s*\)\s*\{\s*(?P<move_body>if\s*\(\s*(?P<mx>[A-Za-z0-9_$]+)\.value\s*=\s*Math\.round\(\s*(?P<ev2>[A-Za-z0-9_$]+)\.payload\.x\s*\)\s*,\s*(?P<my>[A-Za-z0-9_$]+)\.value\s*=\s*Math\.round\(\s*(?P<ev3>[A-Za-z0-9_$]+)\.payload\.y\s*\)\s*,\s*(?P<ev4>[A-Za-z0-9_$]+)\.payload\.memberId\s*&&\s*[A-Za-z0-9_$]+\?\.recordNativeRoutedMemberEvent\(\s*["']move["']\s*,\s*(?P<ev5>[A-Za-z0-9_$]+)\.payload\.memberId\s*\)\s*,\s*(?P<kt>[A-Za-z0-9_$]+)\s*&&\s*(?P<room_drag>[A-Za-z0-9_$]+)\.value\s*!==\s*null\s*\)\s*\{[^{}]*\}\s*if\s*\([^{}]*,\s*(?P<kt2>[A-Za-z0-9_$]+)\s*&&\s*(?P<dock_drag>[A-Za-z0-9_$]+)\.value\s*\)\s*\{[^{}]*\(\s*\(\s*\)\s*=>\s*\{[^{}]*\}\s*\)\s*;?\s*\}\s*)\}\s*\}\s*\)\s*,\s*(?P<cc>[A-Za-z0-9_$]+)\s*=\s*await\s+(?P<listen2>[A-Za-z0-9_$]+)\(\s*["']mouse-leave["']\s*,\s*\(\s*\)\s*=>\s*\{\s*(?P<leave_body>[A-Za-z0-9_$]+\(\s*\)\s*,\s*(?P<room_drag2>[A-Za-z0-9_$]+)\.value\s*===\s*null\s*&&\s*[A-Za-z0-9_$]+\(\s*\)\s*,\s*(?P<dock_drag2>[A-Za-z0-9_$]+)\.value\s*\|\|\s*\(\s*(?P<hover_ref>[A-Za-z0-9_$]+)\.value\s*=\s*!1\s*\)\s*;?)\s*\}\s*\)"#;
    let re = Regex::new(pattern).map_err(|error| error.to_string())?;
    let matches: Vec<Captures<'_>> = re.captures_iter(main).collect();
    if matches.len() != 1 {
        return Err(format!(
            "mouse-move 监听锚点数量异常：{}（期望 1）",
            matches.len()
        ));
    }
    let caps = &matches[0];
    let ev = capture(caps, "ev");
    let same = ev == capture(caps, "ev2")
        && ev == capture(caps, "ev3")
        && ev == capture(caps, "ev4")
        && ev == capture(caps, "ev5")
        && capture(caps, "listen") == capture(caps, "listen2")
        && capture(caps, "kt") == capture(caps, "kt2")
        && capture(caps, "room_drag") == capture(caps, "room_drag2")
        && capture(caps, "dock_drag") == capture(caps, "dock_drag2");
    if !same {
        return Err("mouse-move 监听变量绑定不一致".into());
    }
    let whole = caps.get(0).map(|m| m.as_str()).unwrap_or_default();
    let replacement = "await (async () => {\n let __wuwaMmLast = 0, __wuwaMmTimer = 0, __wuwaMmPending = null;\n const __wuwaMmRun = __EV__ => { __wuwaMmLast = performance.now(); __MOVE_BODY__ };\n __LC__ = await __LISTEN__(\"mouse-move\", __EV__ => {\n  if (__DISABLE__.value) return;\n  __MX__.value = Math.round(__EV__.payload.x);\n  __MY__.value = Math.round(__EV__.payload.y);\n  const __mode = __lg.perf?.value?.mouseMoveMode || \"balanced\";\n  const __active = __ROOM_DRAG__.value !== null || __DOCK_DRAG__.value || Boolean(__EV__.payload.memberId) || __HOVER__.value;\n  const __minMs = __mode === \"smooth\" ? 16 : (__mode === \"powerSave\" && !__active ? 120 : 33);\n  const __elapsed = performance.now() - __wuwaMmLast;\n  if (__elapsed >= __minMs) {\n   if (__wuwaMmTimer) { clearTimeout(__wuwaMmTimer); __wuwaMmTimer = 0; __wuwaMmPending = null; }\n   __wuwaMmRun(__EV__);\n  } else {\n   __wuwaMmPending = __EV__;\n   if (!__wuwaMmTimer) {\n    __wuwaMmTimer = setTimeout(() => {\n     __wuwaMmTimer = 0;\n     const __next = __wuwaMmPending;\n     __wuwaMmPending = null;\n     if (__next && !__DISABLE__.value) __wuwaMmRun(__next);\n    }, Math.max(1, Math.ceil(__minMs - __elapsed)));\n   }\n  }\n });\n __CC__ = await __LISTEN__(\"mouse-leave\", () => {\n  if (__wuwaMmTimer) { clearTimeout(__wuwaMmTimer); __wuwaMmTimer = 0; __wuwaMmPending = null; }\n  __LEAVE_BODY__\n });\n})()"
        .replace("__LC__", capture(caps, "lc"))
        .replace("__CC__", capture(caps, "cc"))
        .replace("__LISTEN__", capture(caps, "listen"))
        .replace("__EV__", ev)
        .replace("__DISABLE__", capture(caps, "disable_ptr"))
        .replace("__MX__", capture(caps, "mx"))
        .replace("__MY__", capture(caps, "my"))
        .replace("__ROOM_DRAG__", capture(caps, "room_drag"))
        .replace("__DOCK_DRAG__", capture(caps, "dock_drag"))
        .replace("__HOVER__", capture(caps, "hover_ref"))
        .replace("__MOVE_BODY__", capture(caps, "move_body"))
        .replace("__LEAVE_BODY__", capture(caps, "leave_body"));
    rec.replace(main, whole, &replacement)
}

/// 联机大厅的成员显示/位置布局全部落本机：可见性、恢复落点、跨窗口 arrange/reset 与拖拽保存。
pub(crate) fn patch_room_layout_hooks(
    rec: &mut PatchRecorder,
    main: &str,
    on_unmounted_sym: &str,
) -> Result<String, String> {
    // 钩子 A：成员可见性判断追加本机隐藏名单。
    let vis_re = Regex::new(
        r#"(?s)function\s+(?P<vo_fn>[A-Za-z0-9_$]+)\(\s*(?P<vo_arg>[A-Za-z0-9_$]+)\s*\)\s*\{\s*return\s+(?P<ho>[A-Za-z0-9_$]+)\.value\s*&&\s*(?P<vo_arg2>[A-Za-z0-9_$]+)\s*!==\s*(?P<ao>[A-Za-z0-9_$]+)\.value\s*\|\|\s*(?P<jo>[A-Za-z0-9_$]+)\.value\.has\(\s*(?P<vo_arg3>[A-Za-z0-9_$]+)\s*\)\s*\}"#,
    )
    .map_err(|error| error.to_string())?;
    let vis_matches: Vec<Captures<'_>> = vis_re.captures_iter(main).collect();
    if vis_matches.len() != 1 {
        return Err(format!(
            "联机成员可见性锚点数量异常：{}（期望 1）",
            vis_matches.len()
        ));
    }
    let vis = &vis_matches[0];
    let vo_arg = capture(vis, "vo_arg");
    if vo_arg != capture(vis, "vo_arg2") || vo_arg != capture(vis, "vo_arg3") {
        return Err("联机成员可见性变量绑定不一致".into());
    }
    let vis_whole = vis.get(0).map(|m| m.as_str()).unwrap_or_default();
    let vis_out = format!(
        "function {}({vo_arg}) {{ return {}.value && {vo_arg} !== {}.value || {}.value.has({vo_arg}) || Boolean(__lg.isRoomMemberHidden?.({vo_arg})) }}",
        capture(vis, "vo_fn"),
        capture(vis, "ho"),
        capture(vis, "ao"),
        capture(vis, "jo"),
    );
    let main = rec.replace(main, vis_whole, &vis_out)?;

    // 钩子 B：位置恢复 + 实时排列/重置监听。
    let layout_re = Regex::new(
        r#"(?s)function\s+(?P<ep_fn>[A-Za-z0-9_$]+)\(\s*(?P<ep_arg>[A-Za-z0-9_$]+)\s*\)\s*\{\s*if\s*\(\s*(?P<pt_set>[A-Za-z0-9_$]+)\.has\(\s*(?P<ep_arg2>[A-Za-z0-9_$]+)\.id\s*\)\s*\|\|\s*!\s*(?P<ready>[A-Za-z0-9_$]+)\.value\s*\)\s*return\s*;\s*const\s+(?P<t_var>[A-Za-z0-9_$]+)\s*=\s*(?P<ue_ref>[A-Za-z0-9_$]+)\.value\?\.querySelector\(\s*["']\.cat-wrap["']\s*\)\s*;\s*if\s*\(\s*!\s*(?P<t_var2>[A-Za-z0-9_$]+)\s*\)\s*return\s*;\s*const\s+(?P<o_var>[A-Za-z0-9_$]+)\s*=\s*(?P<t_var3>[A-Za-z0-9_$]+)\.getBoundingClientRect\(\s*\)\s*,\s*(?P<l_var>[A-Za-z0-9_$]+)\s*=\s*(?P<o_var2>[A-Za-z0-9_$]+)\.width\s*\/\s*(?P<base_w>[A-Za-z0-9_$]+)\s*;\s*if\s*\(\s*!\s*\(\s*(?P<l_var2>[A-Za-z0-9_$]+)\s*>\s*0\s*\)\s*\|\|\s*!\s*Number\.isFinite\(\s*(?P<o_var3>[A-Za-z0-9_$]+)\.left\s*\)\s*\|\|\s*!\s*Number\.isFinite\(\s*(?P<o_var4>[A-Za-z0-9_$]+)\.top\s*\)\s*\)\s*return\s*;\s*const\s+(?P<d_var>[A-Za-z0-9_$]+)\s*=\s*(?P<clamp_fn>[A-Za-z0-9_$]+)\(\s*(?P<o_var5>[A-Za-z0-9_$]+)\.left\s*\+\s*(?P<ep_arg3>[A-Za-z0-9_$]+)\.left\s*\*\s*(?P<l_var3>[A-Za-z0-9_$]+)\s*,\s*(?P<o_var6>[A-Za-z0-9_$]+)\.top\s*\+\s*(?P<ep_arg4>[A-Za-z0-9_$]+)\.top\s*\*\s*(?P<l_var4>[A-Za-z0-9_$]+)\s*\)\s*;\s*(?P<ep_arg5>[A-Za-z0-9_$]+)\.left\s*=\s*(?P<d_var2>[A-Za-z0-9_$]+)\.left\s*,\s*(?P<ep_arg6>[A-Za-z0-9_$]+)\.top\s*=\s*(?P<d_var3>[A-Za-z0-9_$]+)\.top\s*,\s*(?P<pt_set2>[A-Za-z0-9_$]+)\.add\(\s*(?P<ep_arg7>[A-Za-z0-9_$]+)\.id\s*\)\s*,\s*(?P<zi_fn>[A-Za-z0-9_$]+)\(\s*(?P<ep_arg8>[A-Za-z0-9_$]+)\s*\)\s*\}\s*async\s+function\s+(?P<ml_fn>[A-Za-z0-9_$]+)\(\s*\)\s*\{\s*if\s*\(\s*await\s+(?P<tick_fn>[A-Za-z0-9_$]+)\(\s*\)\s*,\s*!!\s*(?P<ready2>[A-Za-z0-9_$]+)\.value\s*\)\s*\{\s*for\s*\(\s*const\s*\[\s*(?P<k_var>[A-Za-z0-9_$]+)\s*,\s*(?P<v_var>[A-Za-z0-9_$]+)\s*\]\s*of\s*(?P<members_comp>[A-Za-z0-9_$]+)\.value\.entries\(\s*\)\s*\)\s*(?P<il_fn>[A-Za-z0-9_$]+)\(\s*(?P<v_var2>[A-Za-z0-9_$]+)\s*,\s*(?P<k_var2>[A-Za-z0-9_$]+)\s*\)\s*,\s*(?P<ep_fn2>[A-Za-z0-9_$]+)\(\s*(?P<v_var3>[A-Za-z0-9_$]+)\s*\)\s*;\s*(?P<ta_fn>[A-Za-z0-9_$]+)\(\s*\)\s*,\s*await\s+(?P<tick_fn2>[A-Za-z0-9_$]+)\(\s*\)\s*,\s*(?P<ea_fn>[A-Za-z0-9_$]+)\(\s*\)\s*\}\s*\}\s*function\s+(?P<jn_fn>[A-Za-z0-9_$]+)\(\s*\)\s*\{\s*(?P<ml_fn2>[A-Za-z0-9_$]+)\(\s*\)\s*\}"#,
    )
    .map_err(|error| error.to_string())?;
    let layout_matches: Vec<Captures<'_>> = layout_re.captures_iter(&main).collect();
    if layout_matches.len() != 1 {
        return Err(format!(
            "联机成员布局锚点数量异常：{}（期望 1）",
            layout_matches.len()
        ));
    }
    let lay = &layout_matches[0];
    let ep_arg = capture(lay, "ep_arg");
    let t_var = capture(lay, "t_var");
    let o_var = capture(lay, "o_var");
    let l_var = capture(lay, "l_var");
    let d_var = capture(lay, "d_var");
    let v_var = capture(lay, "v_var");
    let same = ep_arg == capture(lay, "ep_arg2")
        && ep_arg == capture(lay, "ep_arg3")
        && ep_arg == capture(lay, "ep_arg4")
        && ep_arg == capture(lay, "ep_arg5")
        && ep_arg == capture(lay, "ep_arg6")
        && ep_arg == capture(lay, "ep_arg7")
        && ep_arg == capture(lay, "ep_arg8")
        && t_var == capture(lay, "t_var2")
        && t_var == capture(lay, "t_var3")
        && o_var == capture(lay, "o_var2")
        && o_var == capture(lay, "o_var3")
        && o_var == capture(lay, "o_var4")
        && o_var == capture(lay, "o_var5")
        && o_var == capture(lay, "o_var6")
        && l_var == capture(lay, "l_var2")
        && l_var == capture(lay, "l_var3")
        && l_var == capture(lay, "l_var4")
        && d_var == capture(lay, "d_var2")
        && d_var == capture(lay, "d_var3")
        && capture(lay, "pt_set") == capture(lay, "pt_set2")
        && capture(lay, "ready") == capture(lay, "ready2")
        && capture(lay, "ep_fn") == capture(lay, "ep_fn2")
        && capture(lay, "ml_fn") == capture(lay, "ml_fn2")
        && capture(lay, "tick_fn") == capture(lay, "tick_fn2")
        && capture(lay, "k_var") == capture(lay, "k_var2")
        && v_var == capture(lay, "v_var2")
        && v_var == capture(lay, "v_var3");
    if !same {
        return Err("联机成员布局变量绑定不一致".into());
    }
    let layout_whole = lay.get(0).map(|m| m.as_str()).unwrap_or_default();
    let template = "function __EP__(__ARG__) { if (__SET__.has(__ARG__.id) || !__READY__.value) return; const __T__ = __UE__.value?.querySelector(\".cat-wrap\"); if (!__T__) return; const __O__ = __T__.getBoundingClientRect(), __L__ = __O__.width / __BASE__; if (!(__L__ > 0) || !Number.isFinite(__O__.left) || !Number.isFinite(__O__.top)) return; const __others = __MEMBERS__.value.filter(__m => __m.id !== __ARG__.id && __SET__.has(__m.id)).map(__m => ({ left: __m.left, top: __m.top })); const __saved = __lg.savedRoomMemberPosition?.(__ARG__.id, __others, Math.max(80, Math.round(132 * __L__)), Math.max(80, Math.round(152 * __L__))); const __D__ = __saved ? __CLAMP__(__saved.left, __saved.top) : __CLAMP__(__O__.left + __ARG__.left * __L__, __O__.top + __ARG__.top * __L__); __ARG__.left = __D__.left, __ARG__.top = __D__.top, __SET__.add(__ARG__.id), __ZI__(__ARG__) }\nasync function __ML__() { if (await __TICK__(), !!__READY__.value) { for (const [__K__, __V__] of __MEMBERS__.value.entries()) __IL__(__V__, __K__), __EP__(__V__); __TA__(), await __TICK__(), __EA__() } }\nfunction __JN__() { __ML__() }\nfunction __wuwaRoomStorage(event) {\n if (!event || event.key !== \"wuwatappo-room-action-v1\" || !event.newValue) return;\n let payload = null;\n try { payload = JSON.parse(event.newValue); } catch (error) { return; }\n if (!payload || typeof payload !== \"object\") return;\n if (payload.action === \"arrange\") {\n  const __visible = __MEMBERS__.value.filter(__m => !__lg.isRoomMemberHidden?.(__m.id));\n  const __positions = __lg.arrangeRoomMembers?.(__visible, payload.mode || \"horizontal\", { width: window.innerWidth, height: window.innerHeight }) || [];\n  for (const __pos of __positions) {\n   const __m = __MEMBERS__.value.find(__item => __item.id === __pos.id);\n   if (!__m) continue;\n   const __c = __CLAMP__(__pos.left, __pos.top);\n   __m.left = __c.left; __m.top = __c.top; __SET__.add(__m.id); __ZI__(__m); __lg.saveRoomMemberPosition?.(__m.id, __c.left, __c.top);\n  }\n  __JN__();\n } else if (payload.action === \"reset-positions\") {\n  for (const __m of __MEMBERS__.value) { __SET__.delete(__m.id); __m.left = 0; __m.top = 0; }\n  __JN__();\n }\n}\nwindow.addEventListener(\"storage\", __wuwaRoomStorage);\n__UNMOUNTED__(() => window.removeEventListener(\"storage\", __wuwaRoomStorage));";
    let layout_out = template
        .replace("__EP__", capture(lay, "ep_fn"))
        .replace("__ARG__", ep_arg)
        .replace("__SET__", capture(lay, "pt_set"))
        .replace("__READY__", capture(lay, "ready"))
        .replace("__T__", t_var)
        .replace("__UE__", capture(lay, "ue_ref"))
        .replace("__O__", o_var)
        .replace("__L__", l_var)
        .replace("__BASE__", capture(lay, "base_w"))
        .replace("__CLAMP__", capture(lay, "clamp_fn"))
        .replace("__D__", d_var)
        .replace("__ZI__", capture(lay, "zi_fn"))
        .replace("__MEMBERS__", capture(lay, "members_comp"))
        .replace("__ML__", capture(lay, "ml_fn"))
        .replace("__TICK__", capture(lay, "tick_fn"))
        .replace("__K__", capture(lay, "k_var"))
        .replace("__V__", v_var)
        .replace("__IL__", capture(lay, "il_fn"))
        .replace("__TA__", capture(lay, "ta_fn"))
        .replace("__EA__", capture(lay, "ea_fn"))
        .replace("__JN__", capture(lay, "jn_fn"))
        .replace("__UNMOUNTED__", on_unmounted_sym);
    let main = rec.replace(&main, layout_whole, &layout_out)?;

    // 钩子 C：拖拽结束后落点入库。
    let drag_re = Regex::new(
        r#"(?s)(?P<drag_obj>[A-Za-z0-9_$]+)\s*&&\s*(?P<drag_test>[A-Za-z0-9_$]+)\(\s*(?P<drag_obj2>[A-Za-z0-9_$]+)\s*\)\s*&&\s*\(\s*(?P<bounce>[A-Za-z0-9_$]+)\s*\?\s*(?P<settle>[A-Za-z0-9_$]+)\(\s*(?P<drag_obj3>[A-Za-z0-9_$]+)\s*,\s*\{\s*left:\s*(?P<left_val>[A-Za-z0-9_$]+)\s*,\s*top:\s*(?P<top_val>[A-Za-z0-9_$]+)\s*\}\s*\)\s*:\s*\(\s*(?P<drag_obj4>[A-Za-z0-9_$]+)\.left\s*=\s*(?P<pos_var>[A-Za-z0-9_$]+)\.left\s*,\s*(?P<drag_obj5>[A-Za-z0-9_$]+)\.top\s*=\s*(?P<pos_var2>[A-Za-z0-9_$]+)\.top\s*,\s*(?P<settle2>[A-Za-z0-9_$]+)\(\s*(?P<drag_obj6>[A-Za-z0-9_$]+)\s*,\s*(?P<pos_var3>[A-Za-z0-9_$]+)\s*\)\s*\)\s*\)\s*;"#,
    )
    .map_err(|error| error.to_string())?;
    let drag_matches: Vec<Captures<'_>> = drag_re.captures_iter(&main).collect();
    if drag_matches.len() != 1 {
        return Err(format!(
            "联机成员拖拽锚点数量异常：{}（期望 1）",
            drag_matches.len()
        ));
    }
    let drag = &drag_matches[0];
    let drag_obj = capture(drag, "drag_obj");
    let pos_var = capture(drag, "pos_var");
    let same = drag_obj == capture(drag, "drag_obj2")
        && drag_obj == capture(drag, "drag_obj3")
        && drag_obj == capture(drag, "drag_obj4")
        && drag_obj == capture(drag, "drag_obj5")
        && drag_obj == capture(drag, "drag_obj6")
        && pos_var == capture(drag, "pos_var2")
        && pos_var == capture(drag, "pos_var3");
    if !same {
        return Err("联机成员拖拽变量绑定不一致".into());
    }
    let drag_whole = drag.get(0).map(|m| m.as_str()).unwrap_or_default();
    let bounce = capture(drag, "bounce");
    let left_val = capture(drag, "left_val");
    let top_val = capture(drag, "top_val");
    let drag_out = format!(
        "{drag_whole} if ({drag_obj} && {}({drag_obj})) __lg.saveRoomMemberPosition?.({drag_obj}.id, {bounce} ? {left_val} : {pos_var}.left, {bounce} ? {top_val} : {pos_var}.top);",
        capture(drag, "drag_test")
    );
    rec.replace(&main, drag_whole, &drag_out)
}

/// 联机房间的 `syncEmotion`（`wt("re", { e: emoteId })`）只发给官方服务端，
/// 本机 Mod 表情 ID 不在服务端字典里，发送会返回 `code.1`（「网络繁忙」）。
pub(crate) fn patch_sync_emotion(rec: &mut PatchRecorder, main: &str) -> Result<String, String> {
    let re = Regex::new(
        r#"(?s)function\s+([A-Za-z0-9_$]+)\(\s*([A-Za-z0-9_$]+)\s*\)\s*\{\s*([A-Za-z0-9_$]+)\.value\s*&&\s*([A-Za-z0-9_$]+)\(\s*["']re["']\s*,\s*\{\s*e:\s*([A-Za-z0-9_$]+)\s*\}\s*\)\s*\}"#,
    )
    .unwrap();
    let matches: Vec<Captures<'_>> = re.captures_iter(main).collect();
    if matches.len() != 1 {
        return Err(format!(
            "房间同步表情锚点数量异常：{}（期望 1）",
            matches.len()
        ));
    }
    let caps = &matches[0];
    if &caps[2] != &caps[5] {
        return Err("房间同步表情参数绑定不一致".into());
    }
    let whole = caps.get(0).unwrap().as_str();
    let replacement = whole.replacen(
        '{',
        &format!("{{ if (__lg.isModAsset?.({arg})) return;", arg = &caps[2]),
        1,
    );
    rec.replace(main, whole, &replacement)
}

pub(crate) fn patch_main_hit_region(rec: &mut PatchRecorder, main: &str) -> Result<String, String> {
    let out = rec.replace(
        main,
        "document.querySelectorAll(\".pet-anchored-toast\")",
        "document.querySelectorAll(\".pet-anchored-toast,[data-wuwa-interactive]\")",
    )?;
    let ret_re = Regex::new(
        r"return\s*\{\s*syncMainHitRegion\s*:\s*([A-Za-z0-9_$]+)\s*,\s*retryNativeInputSync\s*:",
    )
    .unwrap();
    let caps = ret_re
        .captures(&out)
        .ok_or("缺少 syncMainHitRegion 导出锚点")?;
    let whole = caps[0].to_owned();
    let sync_fn = &caps[1];
    rec.replace(
        &out,
        &whole,
        &format!(
            "if (typeof window !== \"undefined\") window.__WUWA_SYNC_HIT_REGION__ = {sync_fn};\n  {whole}"
        ),
    )
}


pub(crate) struct WindowsContextMenuPatch {
    pub(crate) context_actions: String,
}

pub(crate) fn patch_windows_context_menu(
    main: &str,
    source: &str,
    main_meta: &FileMeta,
    mi: &BTreeMap<String, String>,
    open_tab: &str,
) -> Result<(String, WindowsContextMenuPatch), String> {
    let popup_re = Regex::new(
        r#"await ([A-Za-z0-9_$]+)\("popup_main_dock_context_menu", \{\s*x: ([A-Za-z0-9_$]+),\s*y: ([A-Za-z0-9_$]+)\s*\}\)"#,
    )
    .unwrap();
    let popup = popup_re
        .captures(main)
        .ok_or("native dock menu anchor changed")?;
    let popup_whole = popup[0].to_owned();
    let popup_x = popup[2].to_owned();
    let popup_y = popup[3].to_owned();

    let popup_fn = function_for(&main_meta.functions, source, "\"popup_main_dock_context_menu\"")?;
    let popup_source = &source[popup_fn.start..popup_fn.end];
    let cancel_re =
        Regex::new(r"finally\s*\{[\s\S]*?,\s*([A-Za-z0-9_$]+)\(\),\s*[A-Za-z0-9_$]+ && window\.setTimeout")
            .unwrap();
    let cancel_gesture = cancel_re
        .captures(popup_source)
        .ok_or("dock cleanup binding changed")?[1]
        .to_owned();
    let ptr_re = Regex::new(r"cancelDockPointerGesture:\s*([A-Za-z0-9_$]+)").unwrap();
    let ptr_matches: Vec<String> = ptr_re
        .captures_iter(source)
        .map(|c| c[1].to_owned())
        .collect();
    if !ptr_matches.contains(&cancel_gesture) {
        return Err("dock cleanup binding changed (cancelDockPointerGesture mismatch)".into());
    }

    let swallow_fn = function_for(&main_meta.functions, source, "\"set_main_swallow_mouse\"")?;
    let swallow_source = &source[swallow_fn.start..swallow_fn.end];
    let swallow_re = Regex::new(r"function ([A-Za-z0-9_$]+)\(([A-Za-z0-9_$]+)\) \{").unwrap();
    let swallow_caps = swallow_re
        .captures(swallow_source)
        .ok_or("mouse interception binding changed")?;
    let swallow_whole = swallow_caps[0].to_owned();
    let swallow_arg = swallow_caps[2].to_owned();

    let mut rec = PatchRecorder::default();
    let main = rec.replace(
        main,
        &swallow_whole,
        &format!("{swallow_whole}\n if(__lg.contextMenu?.isOpen()) {swallow_arg}=false;"),
    )?;
    let native_invoke = mi
        .get("invoke$1")
        .or_else(|| mi.get("invoke"))
        .map(String::as_str)
        .ok_or("Windows context menu 缺少 invoke 导入")?;
    let context_actions = format!(
        "{{openTab:{open_tab},openConsole:async()=>{{await __lg.assistant.openPanel();}},before:async()=>{{await {cancel_gesture}();await {native_invoke}('set_main_swallow_mouse',{{enabled:false}});}},after:async()=>{{await {native_invoke}('set_main_swallow_mouse',{{enabled:false}});await {cancel_gesture}();}}}}"
    );
    let main = rec.replace(
        &main,
        &popup_whole,
        &format!(
            "try{{await __lg.contextMenu.popup({popup_x},{popup_y},{context_actions});}}\n            catch(error){{console.warn('[context-menu] native extension unavailable',error);{popup_whole};}}"
        ),
    )?;
    Ok((main, WindowsContextMenuPatch { context_actions }))
}

