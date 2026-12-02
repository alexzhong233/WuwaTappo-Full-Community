//! 本机离线图片与 Mod 图片路由。
//!
//! 官方渲染器虽然放行 `asset://`，但 WKWebView 从 `tauri://localhost` 页面里
//! 取 `asset://` 子资源会受到协议作用域和来源限制，实测拿不到图（表现为 404）。
//! 这里起一个只监听回环地址的极小 HTTP 服务，将应用数据目录下的：
//! - `custom-assets/<包>/<文件>` 映射到 `<app_data_dir>/custom-atlas/`
//! - `assets/<sha256>.png` 与分类预览路径（`character/`、`accessory/`、`emote/` 等）
//!   映射到 `<app_data_dir>/cache/`
//! 与 Windows 侧 `LocalGalleryHost` 保持完全一致的路径契约。
//!
//! 安全边界：
//! - 只 bind 127.0.0.1，端口由系统分配；
//! - 路径前缀是每次启动随机生成的 token，别的进程/网页猜不到；
//! - 只服务校验过的相对键，拒绝 `..`、反斜杠、盘符、编码穿越；
//! - 规范化后的真实路径必须仍在对应根目录内（挡住符号链接逃逸）。

use serde_json::{json, Value};
use std::{
    fs,
    net::TcpListener as StdListener,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
};
use wuwatappo_assistant_core::{obs_widget, service::FullAtlasService};

const MAX_REQUEST: usize = 2048;
const MAX_FILE: u64 = 32 * 1024 * 1024;

/// 已启动的取图服务。`base` 形如 `http://127.0.0.1:53421/3f9c.../`。
pub struct ModAssetHost {
    base: String,
}

impl ModAssetHost {
    pub fn base(&self) -> &str {
        &self.base
    }

    pub fn obs_widget_info(&self, theme: &str) -> Value {
        let theme = obs_widget::normalize_theme(Some(theme));
        if self.base.is_empty() {
            return json!({
                "url": "",
                "data_url": "",
                "theme": theme,
                "width": 420,
                "height": 140,
            });
        }
        json!({
            "url": format!("{}obs-widget?theme={theme}", self.base),
            "data_url": format!("{}obs-widget/data", self.base),
            "theme": theme,
            "width": 420,
            "height": 140,
        })
    }
}

struct Inner {
    root: PathBuf,
    token: String,
    service: Option<Arc<FullAtlasService>>,
}

fn query_param<'a>(target: &'a str, key: &str) -> Option<&'a str> {
    let (_, query) = target.split_once('?')?;
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                return Some(v.split('#').next().unwrap_or(v));
            }
        }
    }
    None
}

impl Inner {
    fn handle_obs(&self, target: &str) -> Option<(&'static str, &'static str, Vec<u8>)> {
        let path = target
            .split(|value| value == '?' || value == '#')
            .next()
            .unwrap_or_default();
        let decoded = percent_decode(path);
        let key = decoded.strip_prefix(&format!("/{}/", self.token))?;
        if key == "obs-widget" {
            let theme = obs_widget::normalize_theme(query_param(target, "theme"));
            let data_url = format!("/{}/obs-widget/data", self.token);
            let html = obs_widget::render_widget_html(&data_url, theme);
            return Some(("200 OK", "text/html; charset=utf-8", html.into_bytes()));
        }
        if key == "obs-widget/data" {
            let payload = match self
                .service
                .as_ref()
                .map(|svc| svc.assistant("state", &json!({}), true))
            {
                Some(Ok(snap)) => {
                    let data = obs_widget::widget_data(&snap);
                    return Some((
                        "200 OK",
                        "application/json; charset=utf-8",
                        serde_json::to_vec(&data).unwrap_or_else(|_| b"{}".to_vec()),
                    ));
                }
                Some(Err(err)) => json!({"error": err.message}),
                None => json!({"error": "assistant service unavailable"}),
            };
            return Some((
                "503 Service Unavailable",
                "application/json; charset=utf-8",
                serde_json::to_vec(&payload).unwrap_or_else(|_| b"{}".to_vec()),
            ));
        }
        None
    }

    async fn serve(&self, mut stream: TcpStream) {
        let mut buffer = [0u8; MAX_REQUEST];
        let read = match tokio::time::timeout(Duration::from_secs(5), stream.read(&mut buffer)).await
        {
            Ok(Ok(count)) if count > 0 => count,
            _ => return,
        };
        let head = String::from_utf8_lossy(&buffer[..read]);
        let mut lines = head.lines();
        let mut request = lines.next().unwrap_or_default().split(' ');
        let method = request.next().unwrap_or_default();
        let target = request.next().unwrap_or_default();
        if method != "GET" && method != "HEAD" {
            return respond(&mut stream, "405 Method Not Allowed", "text/plain", b"", false, false).await;
        }
        if let Some((status, content_type, body)) = self.handle_obs(target) {
            return respond(&mut stream, status, content_type, &body, method == "HEAD", false).await;
        }
        let Some((file, cache_immutable)) = self.lookup(target) else {
            return respond(
                &mut stream,
                "404 Not Found",
                "text/plain",
                b"",
                false,
                false,
            )
            .await;
        };
        let body = match fs::metadata(&file) {
            Ok(meta) if meta.len() <= MAX_FILE => match fs::read(&file) {
                Ok(bytes) => bytes,
                Err(_) => {
                    return respond(
                        &mut stream,
                        "404 Not Found",
                        "text/plain",
                        b"",
                        false,
                        false,
                    )
                    .await
                }
            },
            _ => {
                return respond(
                    &mut stream,
                    "404 Not Found",
                    "text/plain",
                    b"",
                    false,
                    false,
                )
                .await
            }
        };
        respond(
            &mut stream,
            "200 OK",
            mime_type(&file),
            &body,
            method == "HEAD",
            cache_immutable,
        )
        .await;
    }

    fn lookup(&self, target: &str) -> Option<(PathBuf, bool)> {
        let path = target
            .split(|value| value == '?' || value == '#')
            .next()
            .unwrap_or_default();
        let decoded = percent_decode(path);
        let key = decoded.strip_prefix(&format!("/{}/", self.token))?;
        if key.starts_with("custom-assets/") {
            wuwatappo_assistant_core::custom_resources::resolve_asset_file(
                &self.root.join("custom-atlas"),
                key,
            )
            .map(|file| (file, false))
        } else {
            let immutable = key.starts_with("assets/");
            wuwatappo_assistant_core::resource_cache::resolve_cached_asset(
                &self.root.join("cache"),
                key,
            )
            .map(|file| (file, immutable))
        }
    }
}

fn mime_type(path: &Path) -> &'static str {
    wuwatappo_assistant_core::custom_resources::asset_mime_type(path)
}

async fn respond(
    stream: &mut TcpStream,
    status: &str,
    kind: &str,
    body: &[u8],
    head_only: bool,
    cache_immutable: bool,
) {
    // assets/<sha256>.png 是内容寻址的不可变官方素材，允许 WebView 内核复用；
    // custom-assets 与分类别名每次更新都可能换文件，继续保持 no-store。
    // ACAO 只是兜底：图片走 <img>，但官方有些预览会 fetch 成 blob，跨源要它。
    let cache_control = if cache_immutable {
        "private, max-age=3600, immutable"
    } else {
        "no-store"
    };
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: {cache_control}\r\nAccess-Control-Allow-Origin: *\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes()).await;
    if !head_only {
        let _ = stream.write_all(body).await;
    }
    let _ = stream.flush().await;
    let _ = stream.shutdown().await;
}

/// 只解码 `%XX`；`+` 在路径里就是加号，不能当空格。
fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).unwrap_or_default();
            if let Ok(byte) = u8::from_str_radix(hex, 16) {
                out.push(byte);
                index += 3;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// 启动取图服务；起不来只降级（`base` 为空，前端退回旧路径），不影响应用启动。
pub fn start(root: PathBuf, service: Arc<FullAtlasService>) -> ModAssetHost {
    match bind(root, service) {
        Ok(host) => host,
        Err(error) => {
            eprintln!("Mod 图片服务未启动：{error}");
            ModAssetHost {
                base: String::new(),
            }
        }
    }
}

fn bind(root: PathBuf, service: Arc<FullAtlasService>) -> Result<ModAssetHost, String> {
    let listener = StdListener::bind(("127.0.0.1", 0))
        .map_err(|error| format!("本机图片服务启动失败：{error}"))?;
    let port = listener
        .local_addr()
        .map_err(|error| error.to_string())?
        .port();
    listener
        .set_nonblocking(true)
        .map_err(|error| error.to_string())?;
    let token = wuwatappo_assistant_core::random_token_hex();
    let inner = Arc::new(Inner {
        root,
        token: token.clone(),
        service: Some(service),
    });
    tauri::async_runtime::spawn(async move {
        let Ok(listener) = TcpListener::from_std(listener) else {
            return;
        };
        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    let inner = inner.clone();
                    tauri::async_runtime::spawn(async move { inner.serve(stream).await });
                }
                Err(error) => {
                    // 连接被中断是常态，不该把整个循环带走。
                    eprintln!("Mod 图片服务 accept 失败：{error}");
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
            }
        }
    });
    Ok(ModAssetHost {
        base: format!("http://127.0.0.1:{port}/{token}/"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use wuwatappo_assistant_core::custom_resources::{asset_mime_type, resolve_asset_file};

    fn root() -> PathBuf {
        std::env::temp_dir().join(format!(
            "wuwa-mod-assets-{}",
            wuwatappo_assistant_core::random_token_hex()
        ))
    }

    #[test]
    fn only_plain_asset_keys_inside_the_pack_folder_are_served() {
        let base = root();
        let pack = base.join("mod-0123456789abcdef").join("assets");
        fs::create_dir_all(&pack).unwrap();
        fs::write(pack.join("icon.png"), b"png").unwrap();

        let key = "custom-assets/mod-0123456789abcdef/icon.png";
        assert_eq!(
            resolve_asset_file(&base, key).map(|path| path.file_name().unwrap().to_owned()),
            Some("icon.png".into())
        );

        for rejected in [
            "custom-assets/../icon.png",
            "custom-assets/mod-0123456789abcdef/../../etc/passwd",
            "custom-assets/mod-0123456789abcdef/",
            "custom-assets/.stage-1/icon.png",
            "assets/mod-0123456789abcdef/icon.png",
            "custom-assets/mod-0123456789abcdef\\icon.png",
            "custom-assets/C:/Windows/System32/icon.png",
            "custom-assets/mod-0123456789abcdef/missing.png",
        ] {
            assert!(resolve_asset_file(&base, rejected).is_none(), "{rejected}");
        }
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn lookup_serves_both_custom_assets_and_cached_official_assets() {
        let base = root();
        let custom_pack = base.join("custom-atlas/mod-1/assets");
        let official_assets = base.join("cache/assets");
        fs::create_dir_all(&custom_pack).unwrap();
        fs::create_dir_all(&official_assets).unwrap();
        fs::write(custom_pack.join("图.png"), b"mod").unwrap();
        fs::write(official_assets.join("deadbeef.png"), b"official").unwrap();
        fs::write(
            base.join("cache/asset_manifest.json"),
            serde_json::json!({
                "records": [{"file": "deadbeef.png", "source": "https://cdn.example/emote/wave.png", "size": 8}],
                "errors": []
            })
            .to_string(),
        )
        .unwrap();

        let inner = Inner {
            root: base.clone(),
            token: "abc123".into(),
            service: None,
        };
        assert_eq!(
            inner.lookup("/abc123/custom-assets/mod-1/%E5%9B%BE.png").unwrap(),
            (custom_pack.join("图.png").canonicalize().unwrap(), false)
        );
        assert_eq!(
            inner.lookup("/abc123/assets/deadbeef.png?t=1").unwrap(),
            (official_assets.join("deadbeef.png").canonicalize().unwrap(), true)
        );
        assert_eq!(
            inner.lookup("/abc123/emote/wave.png").unwrap(),
            (official_assets.join("deadbeef.png").canonicalize().unwrap(), false)
        );
        assert!(inner.lookup("/wrong/assets/deadbeef.png").is_none());
        assert!(inner.lookup("/abc123/assets/../secret.png").is_none());
        assert!(inner.lookup("/abc123/custom-assets/../icon.png").is_none());
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn only_known_image_extensions_get_an_image_content_type() {
        assert_eq!(asset_mime_type(Path::new("a.PNG")), "image/png");
        assert_eq!(asset_mime_type(Path::new("a.webp")), "image/webp");
        assert_eq!(
            asset_mime_type(Path::new("a.json")),
            "application/octet-stream"
        );
    }

    #[test]
    fn obs_widget_routes_require_token_and_serve_html_and_json() {
        let base = root();
        fs::create_dir_all(&base).unwrap();
        let svc = Arc::new(
            FullAtlasService::new(wuwatappo_assistant_core::service::ServiceConfig {
                root: base.clone(),
                persistence: wuwatappo_assistant_core::service::PersistenceMode::CombinedFile(
                    "fullatlas.json".into(),
                ),
                region_id: "cn".into(),
                region_code: "CN".into(),
                community_version: "1.4.2".into(),
                client_version: "1.0.6".into(),
                expected_asset_count: None,
                on_sync_complete: None,
            })
            .unwrap(),
        );
        let inner = Inner {
            root: base.clone(),
            token: "tok99".into(),
            service: Some(svc),
        };
        assert!(inner.handle_obs("/wrong/obs-widget").is_none());
        let (status_html, mime_html, body_html) = inner
            .handle_obs("/tok99/obs-widget?theme=minimal")
            .unwrap();
        assert_eq!(status_html, "200 OK");
        assert_eq!(mime_html, "text/html; charset=utf-8");
        let html_str = String::from_utf8(body_html).unwrap();
        assert!(html_str.contains("theme-minimal"));
        assert!(html_str.contains("/tok99/obs-widget/data"));

        let (status_json, mime_json, body_json) =
            inner.handle_obs("/tok99/obs-widget/data").unwrap();
        assert_eq!(status_json, "200 OK");
        assert_eq!(mime_json, "application/json; charset=utf-8");
        let parsed: Value = serde_json::from_slice(&body_json).unwrap();
        assert_eq!(parsed["clicks"], 0);
        let _ = fs::remove_dir_all(&base);
    }
}
