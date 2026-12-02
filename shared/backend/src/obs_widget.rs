//! 跨平台 OBS 透明 Browser Source 直播挂件（420×140）。

use serde_json::{json, Value};

/// 归一化挂件主题；仅允许 `dark` / `light` / `minimal`。
pub fn normalize_theme(raw: Option<&str>) -> &'static str {
    match raw.map(str::trim).unwrap_or_default() {
        "light" => "light",
        "minimal" => "minimal",
        _ => "dark",
    }
}

/// 从 `AssistantCore::snapshot` 提取 OBS 挂件展示所需的轻量字段。
pub fn widget_data(snapshot: &Value) -> Value {
    let report = snapshot.get("daily_report");
    let clicks = report
        .and_then(|r| r.get("clicks"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let normal_clicks = report
        .and_then(|r| r.get("normal_clicks"))
        .and_then(Value::as_u64)
        .unwrap_or(clicks);
    let session_clicks = snapshot
        .get("session")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let apm = snapshot
        .get("current_apm")
        .and_then(Value::as_u64)
        .or_else(|| report.and_then(|r| r.get("apm")).and_then(Value::as_u64))
        .unwrap_or(0);
    let peak_apm = report
        .and_then(|r| r.get("peak_apm"))
        .and_then(Value::as_u64)
        .unwrap_or(apm)
        .max(apm);
    let chests = report
        .and_then(|r| r.get("chests"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let active_character = snapshot
        .get("active_character")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            report
                .and_then(|r| r.get("active_character"))
                .and_then(Value::as_str)
        })
        .unwrap_or("鸣潮桌宠")
        .to_string();
    let rank = report
        .and_then(|r| r.get("rank"))
        .and_then(Value::as_str)
        .unwrap_or("初来乍到")
        .to_string();
    let date = report
        .and_then(|r| r.get("date"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let top_emotes = report
        .and_then(|r| r.get("top_emotes"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();

    json!({
        "clicks": clicks,
        "normal_clicks": normal_clicks,
        "session_clicks": session_clicks,
        "apm": apm,
        "peak_apm": peak_apm,
        "chests": chests,
        "active_character": active_character,
        "rank": rank,
        "top_emotes": top_emotes,
        "date": date,
    })
}

/// 生成自包含 OBS 透明 Browser Source 页面；所有动态文本均通过 `textContent` 更新。
pub fn render_widget_html(data_url: &str, theme: &str) -> String {
    let theme = normalize_theme(Some(theme));
    let safe_url_literal = serde_json::to_string(data_url)
        .unwrap_or_else(|_| "\"\"".to_string())
        .replace("</", "<\\/");
    format!(
        r#"<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>WuwaTappo OBS Widget</title>
<style>
  *{{box-sizing:border-box;margin:0;padding:0}}
  html,body{{width:420px;height:140px;overflow:hidden;background:transparent;font:600 13px/1.35 -apple-system,"Segoe UI","Microsoft YaHei",sans-serif}}
  .card{{width:420px;height:140px;padding:14px 16px;border-radius:16px;display:flex;flex-direction:column;justify-content:space-between;backdrop-filter:blur(10px)}}
  .card.theme-dark{{background:rgba(20,22,28,.82);color:#f7f2e7;border:1px solid rgba(235,204,142,.35);box-shadow:0 8px 24px rgba(0,0,0,.35)}}
  .card.theme-light{{background:rgba(255,252,246,.88);color:#352c22;border:1px solid rgba(190,152,96,.42);box-shadow:0 8px 24px rgba(52,38,16,.18)}}
  .card.theme-minimal{{background:rgba(15,17,22,.42);color:#fff;border:1px solid rgba(255,255,255,.22)}}
  .top{{display:flex;align-items:center;justify-content:space-between;gap:10px}}
  .char{{font-size:15px;font-weight:700;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}}
  .rank{{font-size:11px;padding:2px 9px;border-radius:999px;background:rgba(235,198,125,.24);color:#e6bc70;white-space:nowrap}}
  .theme-light .rank{{background:#f5e6c8;color:#7a531e}}
  .metrics{{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:8px}}
  .cell{{padding:7px 9px;border-radius:10px;background:rgba(255,255,255,.07)}}
  .theme-light .cell{{background:rgba(180,145,90,.1)}}
  .val{{font-size:18px;font-weight:800;font-variant-numeric:tabular-nums;line-height:1.15}}
  .lbl{{font-size:10px;opacity:.72;margin-top:2px}}
  .foot{{display:flex;justify-content:space-between;font-size:11px;opacity:.8;white-space:nowrap;overflow:hidden}}
</style>
</head>
<body>
  <div class="card theme-{theme}" id="card">
    <div class="top">
      <span class="char" id="char">鸣潮桌宠</span>
      <span class="rank" id="rank">初来乍到</span>
    </div>
    <div class="metrics">
      <div class="cell"><div class="val" id="clicks">0</div><div class="lbl">今日点击</div></div>
      <div class="cell"><div class="val" id="apm">0</div><div class="lbl">当前 APM</div></div>
      <div class="cell"><div class="val" id="peak">0</div><div class="lbl">峰值 APM</div></div>
      <div class="cell"><div class="val" id="chests">0</div><div class="lbl">今日宝箱</div></div>
    </div>
    <div class="foot">
      <span id="emote">常用表情：暂无</span>
      <span id="status">实时同步中</span>
    </div>
  </div>
  <script>
    const DATA_URL={safe_url_literal};
    const el=id=>document.getElementById(id);
    function paint(d){{
      if(!d||typeof d!=='object')return;
      el('char').textContent=String(d.active_character||'鸣潮桌宠');
      el('rank').textContent=String(d.rank||'初来乍到');
      el('clicks').textContent=String(Number(d.clicks||0).toLocaleString());
      el('apm').textContent=String(Number(d.apm||0));
      el('peak').textContent=String(Number(d.peak_apm||0));
      el('chests').textContent=String(Number(d.chests||0));
      const top=Array.isArray(d.top_emotes)&&d.top_emotes[0];
      el('emote').textContent=top?('最爱表情：'+top.name+' ×'+top.count):'常用表情：暂无';
      el('status').textContent='本轮 '+Number(d.session_clicks||0).toLocaleString();
    }}
    let delay=500;
    async function poll(){{
      try{{
        const res=await fetch(DATA_URL,{{cache:'no-store'}});
        if(res.ok){{paint(await res.json());delay=500;}}
        else delay=Math.min(4000,delay*2);
      }}catch{{delay=Math.min(4000,delay*2);}}
      setTimeout(poll,delay);
    }}
    poll();
  </script>
</body>
</html>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_themes_and_escapes_script_url_safely() {
        assert_eq!(normalize_theme(None), "dark");
        assert_eq!(normalize_theme(Some("light")), "light");
        assert_eq!(normalize_theme(Some("minimal")), "minimal");
        assert_eq!(normalize_theme(Some("<script>")), "dark");

        let html = render_widget_html("/obs-widget/data?token=a</script><script>alert(1)", "light");
        assert!(html.contains("theme-light"));
        assert!(!html.contains("</script><script>alert(1)"));
        assert!(html.contains("<\\/script>"));
        assert!(!html.contains("innerHTML"));
    }

    #[test]
    fn widget_data_extracts_safe_fields() {
        let snap = json!({
            "session": 88,
            "current_apm": 150,
            "active_character": "守岸人",
            "daily_report": {
                "date": "2026-12-02",
                "clicks": 3200,
                "normal_clicks": 3200,
                "apm": 150,
                "peak_apm": 240,
                "chests": 3,
                "active_character": "守岸人",
                "rank": "摸鱼大师",
                "top_emotes": [{"name": "赞", "count": 9}]
            }
        });
        let data = widget_data(&snap);
        assert_eq!(data["clicks"], 3200);
        assert_eq!(data["session_clicks"], 88);
        assert_eq!(data["apm"], 150);
        assert_eq!(data["peak_apm"], 240);
        assert_eq!(data["chests"], 3);
        assert_eq!(data["active_character"], "守岸人");
        assert_eq!(data["rank"], "摸鱼大师");
        assert_eq!(data["top_emotes"][0]["name"], "赞");
    }
}
