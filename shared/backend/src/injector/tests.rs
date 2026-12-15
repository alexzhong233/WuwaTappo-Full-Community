    use super::*;

    #[test]
    fn replace_asserts_anchor_count() {
        let mut rec = PatchRecorder::default();
        assert_eq!(rec.replace_n("a b a", "a", "x", 2).unwrap(), "x b x");
        assert!(rec.replace("a b a", "a", "x").is_err());
        assert!(rec.replace("a b", "zzz", "x").is_err());
    }

    #[test]
    fn apply_edits_keeps_earlier_offsets_stable() {
        let edits = vec![Edit::new(8, 10, "AB"), Edit::new(0, 1, "zero")];
        assert_eq!(apply_edits("0123456789", edits).unwrap(), "zero1234567AB");
        assert!(apply_edits("abc", vec![Edit::new(0, 99, "x")]).is_err());
    }

    #[test]
    fn char_to_byte_map_handles_multibyte_chinese_and_astral_chars() {
        let text = "const 提示='中文😀'; function target() { return 1; }";
        let map = char_to_byte_map(text);
        let char_pos = text.chars().take_while(|&c| c != '{').count();
        let byte_pos = map_offset(&map, char_pos, "body").unwrap();
        assert_eq!(&text[byte_pos..byte_pos + 1], "{");
        let meta = vec![FunctionMeta {
            name: "target".into(),
            start: map[text.chars().count() - 28],
            end: text.len(),
            body: byte_pos,
            body_end: text.len(),
        }];
        assert_eq!(function_for(&meta, text, "return 1").unwrap().name, "target");
    }

    #[test]
    fn function_for_picks_innermost_and_named_requires_unique() {
        let functions = vec![
            FunctionMeta {
                name: "outer".into(),
                start: 0,
                end: 20,
                body: 5,
                body_end: 20,
            },
            FunctionMeta {
                name: "inner".into(),
                start: 5,
                end: 15,
                body: 10,
                body_end: 15,
            },
        ];
        let text = &"x".repeat(30);
        assert_eq!(function_for(&functions, text, "x").unwrap().name, "inner");
        assert!(function_for(&functions[..1], "abc", "zzz").is_err());
        assert_eq!(named(&functions, "outer").unwrap().end, 20);
        let dup = vec![functions[0].clone(), functions[0].clone()];
        assert!(named(&dup, "outer").is_err());
    }

    #[test]
    fn shared_patches_match_contract() {
        let mut rec = PatchRecorder::default();
        let url_out =
            patch_mod_asset_url(&mut rec, "function buildAssetUrl(e, t) {\n  return 1\n}")
                .unwrap();
        assert!(url_out.contains("__WUWA_MOD_ASSET_PATH__(t)"));
        assert!(url_out.contains("if (modAssetPath) return modAssetPath;"));
        assert!(!url_out.contains("withAssetUrlCacheBust"));
        assert!(patch_mod_asset_url(&mut rec, "function buildAssetUrl(e) {\n}").is_err());

        let name_out = patch_mod_display_name(&mut rec, MOD_NAME_FALLBACK_OLD).unwrap();
        assert!(name_out.contains("__WUWA_MOD_NAMES__"));
        assert!(!name_out.contains("return s === \"character_skin\""));

        let online_out = patch_online_services(
            &mut rec,
            "loaderModule.init(kurodataConfig);\nwindow.kurodata = loaderModule;\ninitTrackCommonProps();\ninitFrontendAlertReporting();",
        )
        .unwrap();
        assert!(online_out.contains("function localStartOnlineServices() {"));
        assert!(online_out.contains("if (localOnlineServicesStarted) return;"));

        let inv_out = patch_invoke_guard(
            &mut rec,
            "async function invoke$1(e, t = {}, n) {\n}\n",
            false,
        )
        .unwrap();
        assert!(inv_out.contains("checkInvoke(e, t)"));
        assert!(patch_invoke_guard(&mut rec, "no wrapper here", true).is_err());
        assert_eq!(
            patch_invoke_guard(&mut rec, "no wrapper here", false).unwrap(),
            "no wrapper here"
        );

        let guard_src = "async function ensureAppearanceAssetCatalog(e) {\n}\nfunction applyCatalog(e, t, n) {\n}\nfunction atlas() {\n}\nthis.instance.interceptors.request.use(t => {\n";
        let guard_out = patch_atlas_guards(&mut rec, guard_src, "\n PLATFORM_EXTRA").unwrap();
        assert!(guard_out.contains("api/common/activity-config"));
        assert!(guard_out.contains("PLATFORM_EXTRA"));
        assert!(guard_out.contains("offlineError()"));
        assert_eq!(
            guard_out
                .match_indices("this.instance.interceptors.request.use")
                .count(),
            1
        );

        let taskbar_out = patch_taskbar_default(
            &mut rec,
            "const defaults = { showTaskbarIcon: !0 };\nfunction clampPetScale(e) {}",
        )
        .unwrap();
        assert!(taskbar_out.contains("showTaskbarIcon: !1"));
        assert!(taskbar_out.contains("wuwatappo-settings-community-taskbar-v1"));

        for invoke_fn in ["invoke", "invoke$1"] {
            let ver_src = format!(
                "try {{ cachedAppVersion = await getVersion() }} catch {{}}\nasync function getVersion() {{ return {invoke_fn}(\"plugin:app|version\") }}\n"
            );
            let ver_out = patch_display_version(&ver_src, "1.3.2-beta.2", "1.0.4").unwrap();
            assert!(ver_out.contains("cachedAppVersion = \"1.0.4\""));
            assert!(ver_out.contains("c + \" · 基底 \" + b"));
            assert!(ver_out.contains("\"/community/version\""));
            assert!(!ver_out.contains("plugin:app|version"));
        }
    }

    #[test]
    fn render_frontend_module_substitutes_platform_placeholders() {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap();
        let mac_da = render_frontend_module(repo, "desktop_assistant.js", Platform::Mac).unwrap();
        let win_da =
            render_frontend_module(repo, "desktop_assistant.js", Platform::Windows).unwrap();
        assert!(mac_da.contains("macOS input queue"));
        assert!(win_da.contains("Windows input queue"));
        assert!(!mac_da.contains("__WUWA_ASSISTANT_DEFAULTS__"));

        let mac_dash =
            render_frontend_module(repo, "assistant_dashboard.js", Platform::Mac).unwrap();
        let win_dash =
            render_frontend_module(repo, "assistant_dashboard.js", Platform::Windows).unwrap();
        assert!(mac_dash.contains("WUWA TAPPO FULLATLAS / MAC"));
        assert!(win_dash.contains("WUWA TAPPO / 后台助手"));
    }

    #[test]
    fn accessory_transform_patch_wraps_the_official_computed() {
        let source = "const Be = V(gi),\n        sn = pe(() => {\n          const {\n            x: e,\n            y: t\n          } = Du(A.userInfo);\n          return {\n            transform: `translate(${e}px, ${t}px)`\n          }\n        }),\n        next = 1;";
        let mut rec = PatchRecorder::default();
        let out = patch_accessory_transform(&mut rec, source, "Du").unwrap();
        assert!(out.contains("accessoryTransform?.(A.userInfo)"), "{out}");
        assert!(out.contains("rotate(${__t.rotate}deg)"), "{out}");
        assert!(out.contains("sn=pe(()=>"), "{out}");
        assert!(!out.contains("NAME=pe(()=>"), "{out}");
    }

    #[test]
    fn emotion_menu_raf_patch_injects_idle_and_fps_guards() {
        let source = r#"function De(X) {
  const U = Math.min((X - C) / 1e3, .028);
  C = X;
  for (const [Q, z] of M) z.style.transform = `translate(${Q}px, ${z}px)`;
  L = requestAnimationFrame(De)
}
return al(() => {
  C = performance.now(), L = requestAnimationFrame(De), window.addEventListener("resize", f)
}), Di(() => {
  cancelAnimationFrame(L), window.removeEventListener("resize", f), r(); console.log("cleanup")
}), (A, B) => ce.value ? A("open") : null;
"#;
        let mut rec = PatchRecorder::default();
        let out = patch_emotion_menu_raf(&mut rec, source, "watch").unwrap();
        assert!(out.contains("let __wuwaRafLast = 0;\nfunction De(X) {"), "{out}");
        assert!(out.contains("const __p = __lg.perf?.value || {};"), "{out}");
        assert!(
            out.contains("if (__p.idlePause !== false && !ce.value) { L = 0; return; }"),
            "{out}"
        );
        assert!(out.contains("const __cap = Number(__p.fpsCap) || 0;"), "{out}");
        assert!(
            out.contains("if (!(__cap > 0 && __wuwaRafLast > 0 && X - __wuwaRafLast < 1000 / __cap - 1)) { __wuwaRafLast = X;"),
            "{out}"
        );
        assert!(
            out.contains("const U = Math.min((X - C) / 1e3, .028); C = X; for (const [Q, z] of M) z.style.transform = `translate(${Q}px, ${z}px)`; }"),
            "{out}"
        );
        assert!(out.contains("\n L = requestAnimationFrame(De)\n}"), "{out}");
        assert!(!out.contains("requestAnimationFrame(De); return; }"), "{out}");
        assert_eq!(out.match_indices("requestAnimationFrame").count(), 2);
        assert!(
            out.contains("function __wuwaWakeRaf() { if (!L) { C = performance.now(); __wuwaRafLast = 0; L = requestAnimationFrame(De); } }"),
            "{out}"
        );
        assert!(
            out.contains("watch([ce, () => __lg.perf?.value?.idlePause], ([__open, __idle]) => { if (__open || __idle === false) __wuwaWakeRaf(); }, { flush: \"sync\" });"),
            "{out}"
        );
        assert!(
            out.contains("return al(() => { window.addEventListener(\"resize\", f); __wuwaWakeRaf(); }), Di(() => { cancelAnimationFrame(L); L = 0; window.removeEventListener(\"resize\", f); r(); console.log(\"cleanup\") }), (A, B) => ce.value ?"),
            "{out}"
        );

        let broken = source.replace("C = performance.now()", "D = performance.now()");
        assert!(patch_emotion_menu_raf(&mut rec, &broken, "watch").is_err());
    }

    #[test]
    fn room_layout_hooks_patch_visibility_restore_and_actions() {
        let source = r#"function vo(e) { return fe.value && e !== go.value || xo.value.has(e) }
function ep(t) { if (pt.has(t.id) || !ready.value) return; const u = zr.value?.querySelector(".cat-wrap"); if (!u) return; const o = u.getBoundingClientRect(), l = o.width / 800; if (!(l > 0) || !Number.isFinite(o.left) || !Number.isFinite(o.top)) return; const d = cl(o.left + t.left * l, o.top + t.top * l); t.left = d.left, t.top = d.top, pt.add(t.id), zi(t) }
async function ml() { if (await tick(), !!ready.value) { for (const [k, v] of members.value.entries()) il(v, k), ep(v); ta(), await tick(), ea() } }
function jn() { ml() }
function drag(x) { x && hit(x) && (bounce ? settle(x, { left: tx, top: oy }) : (x.left = pos.left, x.top = pos.top, settle(x, pos))); }
"#;
        let mut rec = PatchRecorder::default();
        let out = patch_room_layout_hooks(&mut rec, source, "onUnmounted").unwrap();
        assert!(
            out.contains("function vo(e) { return fe.value && e !== go.value || xo.value.has(e) || Boolean(__lg.isRoomMemberHidden?.(e)) }"),
            "{out}"
        );
        assert!(
            out.contains("const __others = members.value.filter(__m => __m.id !== t.id && pt.has(__m.id)).map(__m => ({ left: __m.left, top: __m.top }));"),
            "{out}"
        );
        assert!(
            out.contains("const __saved = __lg.savedRoomMemberPosition?.(t.id, __others, Math.max(80, Math.round(132 * l)), Math.max(80, Math.round(152 * l)));"),
            "{out}"
        );
        assert!(
            out.contains("const d = __saved ? cl(__saved.left, __saved.top) : cl(o.left + t.left * l, o.top + t.top * l);"),
            "{out}"
        );
        assert!(out.contains("t.left = d.left, t.top = d.top, pt.add(t.id), zi(t)"), "{out}");
        assert!(
            out.contains("async function ml() { if (await tick(), !!ready.value) { for (const [k, v] of members.value.entries()) il(v, k), ep(v); ta(), await tick(), ea() } }"),
            "{out}"
        );
        assert!(out.contains("function __wuwaRoomStorage(event) {"), "{out}");
        assert!(out.contains("window.addEventListener(\"storage\", __wuwaRoomStorage);"), "{out}");
        assert!(
            out.contains("onUnmounted(() => window.removeEventListener(\"storage\", __wuwaRoomStorage));"),
            "{out}"
        );
        assert!(
            out.contains("const __visible = members.value.filter(__m => !__lg.isRoomMemberHidden?.(__m.id));"),
            "{out}"
        );
        assert!(
            out.contains("__lg.arrangeRoomMembers?.(__visible, payload.mode || \"horizontal\", { width: window.innerWidth, height: window.innerHeight }) || [];"),
            "{out}"
        );
        assert!(
            out.contains("__lg.saveRoomMemberPosition?.(__m.id, __c.left, __c.top);"),
            "{out}"
        );
        assert!(out.contains("payload.action === \"arrange\""), "{out}");
        assert!(out.contains("payload.action === \"reset-positions\""), "{out}");
        assert!(
            out.contains("for (const __m of members.value) { pt.delete(__m.id)"),
            "{out}"
        );
        assert!(
            out.contains("if (x && hit(x)) __lg.saveRoomMemberPosition?.(x.id, bounce ? tx : pos.left, bounce ? oy : pos.top);"),
            "{out}"
        );

        let broken = source.replace("xo.value.has(e)", "xo.value.has(q)");
        assert!(patch_room_layout_hooks(&mut rec, &broken, "onUnmounted").is_err());
    }

    #[test]
    fn fn_param_in_scope_ignores_earlier_same_named_function() {
        let text = "function yn(){return 1}\nfunction an(F,T){return F}\nasync function yn(e){\nreturn e\n}\nasync function an(e){\nreturn e\n}\n";
        let comp = vec![
            FunctionMeta {
                name: "yn".into(),
                start: 51,
                end: 83,
                body: 71,
                body_end: 82,
            },
            FunctionMeta {
                name: "an".into(),
                start: 84,
                end: 116,
                body: 104,
                body_end: 115,
            },
        ];
        assert_eq!(
            fn_param_in_scope(text, &comp, &[], "yn").unwrap(),
            Some("e".into())
        );
        assert_eq!(
            fn_param_in_scope(text, &comp, &[], "an").unwrap(),
            Some("e".into())
        );
    }

    #[test]
    fn sync_emotion_patch_skips_mod_assets() {
        let source = "function Mt(w) {\n  z.value && wt(\"re\", {\n    e: w\n  })\n}";
        let mut rec = PatchRecorder::default();
        let out = patch_sync_emotion(&mut rec, source).unwrap();
        assert!(out.contains("if (__lg.isModAsset?.(w)) return;"), "{out}");
    }

    #[test]
    fn patch_log_records_every_hit() {
        let mut rec = PatchRecorder::default();
        assert_eq!(rec.replace_n("a b a", "a", "x", 2).unwrap(), "x b x");
        assert_eq!(rec.entries.len(), 1);
        assert_eq!(rec.entries[0].matches, 2);
        assert_eq!(rec.entries[0].anchor, "a");
    }

    #[test]
    fn monitor_switch_display_patch_exposes_global_hook() {
        let source = r#"
async function Na() {
  try {
    await u("set_main_window_monitor_bounds", { payload: {} });
    return true;
  } catch (e) {
    return pe("desktop:display_switch_failed"), !1;
  }
}
async function On() {
  if (C) return C;
  C = Na();
  try {
    return await C
  } finally {
    C = null
  }
}
"#;
        let mut rec = PatchRecorder::default();
        let out = patch_monitor_switch_display(&mut rec, source).unwrap();
        assert!(
            out.contains("window.__WUWA_SWITCH_DISPLAY__ = async () => { window.__WUWA_SWITCH_DISPLAY_REASON__ = \"\"; return await On(); };"),
            "{out}"
        );
        assert!(
            out.contains("window.__WUWA_SWITCH_DISPLAY_REASON__ = \"failed\""),
            "{out}"
        );

        let unrelated = source.replace("set_main_window_monitor_bounds", "other");
        assert!(patch_monitor_switch_display(&mut rec, &unrelated).is_err());
    }

    #[test]
    fn main_hit_region_patch_includes_interactive_overlays_and_exposes_sync() {
        let source = r#"
function Mn(F = qo) {
  const T = [];
  for (const te of document.querySelectorAll(".pet-anchored-toast")) $e(T, te, F);
  return T;
}
function sync() {
  return {
    syncMainHitRegion: He,
    retryNativeInputSync: Ce,
  };
}
"#;
        let mut rec = PatchRecorder::default();
        let out = patch_main_hit_region(&mut rec, source).unwrap();
        assert!(
            out.contains("document.querySelectorAll(\".pet-anchored-toast,[data-wuwa-interactive]\")"),
            "{out}"
        );
        assert!(out.contains("window.__WUWA_SYNC_HIT_REGION__ = He;"), "{out}");
        assert!(
            patch_main_hit_region(&mut rec, &source.replace(".pet-anchored-toast", ".other"))
                .is_err()
        );
    }

    #[test]
    fn mouse_move_throttle_patch_wraps_move_and_leave_with_trailing_guard() {
        let source = r#"
oa = setInterval(() => { ns() }, 1500), y.value && vv(), fc = await ot("native-input-sync-failed", rh), lc = await ot("mouse-move", e => {
  if (!Je.value) {
    if (fe.value = Math.round(e.payload.x), ye.value = Math.round(e.payload.y), e.payload.memberId && nn?.recordNativeRoutedMemberEvent("move", e.payload.memberId), Kt && Bt.value !== null) {
      const t = an(e.payload.x, e.payload.y);
      t && Op(t.x, t.y);
      return
    }
    if (ch(e.payload.x, e.payload.y), Xl(e.payload.x, e.payload.y, e.payload.memberId), Pa(e.payload.x, e.payload.y), Kt && br(e.payload.x, e.payload.y), Kt && ao.value) {
      const t = an(e.payload.x, e.payload.y);
      t ? Fc(t.x, t.y) : rn(!0).then(() => {
        const n = an(e.payload.x, e.payload.y);
        n && Fc(n.x, n.y)
      })
    }
  }
}), cc = await ot("mouse-leave", () => {
  Lc(), Bt.value === null && Zn(), ao.value || (D.value = !1)
}), Bi = await gv(e => { tr.value = e });
"#;
        let mut rec = PatchRecorder::default();
        let out = patch_mouse_move_throttle(&mut rec, source).unwrap();
        assert!(out.contains("fc = await ot(\"native-input-sync-failed\", rh), await (async () => {"), "{out}");
        assert!(out.contains("__mode === \"smooth\" ? 16 : (__mode === \"powerSave\" && !__active ? 120 : 33)"), "{out}");
        assert!(out.contains("lc = await ot(\"mouse-move\", e => {"), "{out}");
        assert!(out.contains("cc = await ot(\"mouse-leave\", () => {\n  if (__wuwaMmTimer) { clearTimeout(__wuwaMmTimer); __wuwaMmTimer = 0; __wuwaMmPending = null; }"), "{out}");
        assert!(out.contains("})(), Bi = await gv(e =>"), "{out}");

        let mismatched = source.replace("Bt.value === null && Zn()", "Other.value === null && Zn()");
        assert!(patch_mouse_move_throttle(&mut rec, &mismatched).is_err());
    }
