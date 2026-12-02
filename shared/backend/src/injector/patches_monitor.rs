use regex::Regex;
use super::PatchRecorder;

pub(crate) fn patch_monitor_switch_display(rec: &mut PatchRecorder, monitor: &str) -> Result<String, String> {
    let re = Regex::new(
        r#"async function\s+([A-Za-z0-9_$]+)\(\)\s*\{\s*if\s*\(\s*([A-Za-z0-9_$]+)\s*\)\s*return\s+([A-Za-z0-9_$]+)\s*;\s*([A-Za-z0-9_$]+)\s*=\s*([A-Za-z0-9_$]+)\(\)\s*;\s*try\s*\{\s*return await\s+([A-Za-z0-9_$]+)\s*;?\s*\}\s*finally\s*\{\s*([A-Za-z0-9_$]+)\s*=\s*null\s*;?\s*\}\s*\}"#,
    )
    .unwrap();
    let caps = re
        .captures_iter(monitor)
        .find(|c| {
            let cache = &c[2];
            let inner = &c[5];
            let needle = format!("async function {inner}(");
            cache == &c[3]
                && cache == &c[4]
                && cache == &c[6]
                && cache == &c[7]
                && monitor.find(&needle).is_some_and(|idx| {
                    let tail = &monitor[idx + needle.len()..];
                    let end = tail
                        .find("\nasync function ")
                        .map(|d| idx + needle.len() + d)
                        .unwrap_or(monitor.len());
                    monitor[idx..end].contains("\"set_main_window_monitor_bounds\"")
                })
        })
        .ok_or("缺少 switchDisplayMonitor 切屏入口锚点")?;
    let whole = caps[0].to_owned();
    let fn_name = caps[1].to_owned();
    let mut out = rec.replace(
        monitor,
        &whole,
        &format!(
            "{whole}\nif (typeof window !== \"undefined\") window.__WUWA_SWITCH_DISPLAY__ = async () => {{ window.__WUWA_SWITCH_DISPLAY_REASON__ = \"\"; return await {fn_name}(); }};"
        ),
    )?;
    let fail_re = Regex::new(r#"([A-Za-z0-9_$]+)\("desktop:display_switch_failed"\)\s*,\s*!1"#).unwrap();
    let fail_caps = fail_re
        .captures(&out)
        .ok_or("缺少 switchDisplayMonitor 失败打点锚点")?;
    let fail_whole = fail_caps[0].to_owned();
    let fail_emit = &fail_caps[1];
    out = rec.replace(
        &out,
        &fail_whole,
        &format!(
            "(typeof window !== \"undefined\" && (window.__WUWA_SWITCH_DISPLAY_REASON__ = \"failed\"), {fail_emit}(\"desktop:display_switch_failed\"), !1)"
        ),
    )?;
    Ok(out)
}

/// Convert `inspect_js.cjs` Unicode codepoint (char) indices into UTF-8 byte offsets.

pub(crate) fn patch_windows_monitor_autostart(monitor: &str) -> String {
    let mut out = monitor.to_owned();
    let status_re = Regex::new(
        r#"return [A-Za-z0-9_$]+\(\) \? await [A-Za-z0-9_$]+\("is_elevated_autostart_enabled"\) : await [A-Za-z0-9_$]+\(\)"#,
    )
    .unwrap();
    if let Some(m) = status_re.find(&out) {
        let rep = r#"return (await window.__WUWA_LOCAL_ATLAS__.request("/startup",{action:"status"})).enabled"#;
        out.replace_range(m.start()..m.end(), rep);
    } else {
        eprintln!("warn: 官方开机自启状态查询锚点变了，设置里的开关仍走官方实现");
    }

    let set_re =
        Regex::new(r"(async function ([A-Za-z0-9_$]+)\(([A-Za-z0-9_$]+)\) \{)\s*try \{\s*if \([A-Za-z0-9_$]+\(\)\)")
            .unwrap();
    if let Some(caps) = set_re.captures(&out) {
        let header = caps.get(1).unwrap();
        let arg = &caps[3];
        let insert_at = header.end();
        let snippet = format!(
            "\n return window.__WUWA_LOCAL_ATLAS__.request(\"/startup\",{{action:{arg}?\"enable\":\"disable\"}});"
        );
        out.insert_str(insert_at, &snippet);
    } else {
        eprintln!("warn: 官方开机自启开关锚点变了，设置里的开关仍走官方实现");
    }
    out
}

