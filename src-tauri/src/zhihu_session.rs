use std::sync::mpsc;
use std::time::Duration;

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2CookieList, ICoreWebView2_2};
use webview2_com::{take_pwstr, GetCookiesCompletedHandler};
use windows::core::{Interface, HSTRING, PWSTR};

use crate::zhihu;

pub const LOGIN_LABEL: &str = "zhihu-login";
const HOME_URL: &str = "https://www.zhihu.com/";
const HOT_URL: &str = "https://www.zhihu.com/hot";
const IMPORTANT_COOKIES: [&str; 8] = [
    "z_c0", "d_c0", "_xsrf", "_zap", "SESSIONID", "BEC", "__snaker__id", "__zse_ck",
];

fn on_main<T, F>(app: &AppHandle, task: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> T + Send + 'static,
{
    let (sender, receiver) = mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = sender.send(task());
    })
    .map_err(|error| error.to_string())?;

    receiver
        .recv_timeout(Duration::from_secs(20))
        .map_err(|_| "主线程操作超时".to_string())
}

fn create_window(app: &AppHandle, visible: bool) -> Result<WebviewWindow, String> {
    if let Some(window) = app.get_webview_window(LOGIN_LABEL) {
        if visible {
            let _ = window.show();
            let _ = window.set_focus();
        }
        return Ok(window);
    }

    let url: tauri::Url = HOME_URL.parse().map_err(|error| format!("{error}"))?;

    let window = WebviewWindowBuilder::new(app, LOGIN_LABEL, WebviewUrl::External(url))
        .title("知乎登录")
        .inner_size(960.0, 760.0)
        .min_inner_size(720.0, 560.0)
        .center()
        .visible(visible)
        .build()
        .map_err(|error| error.to_string())?;

    // 有副屏就放到副屏，避免挡住主阅读窗口。
    if !crate::window::place_on_secondary(app, &window) {
        let _ = window.center();
    }

    Ok(window)
}

fn navigate(window: &WebviewWindow, url: &str) -> Result<(), String> {
    let window = window.clone();
    let parsed: tauri::Url = url.parse().map_err(|error| format!("{error}"))?;
    let app = window.app_handle().clone();
    on_main(&app, move || {
        window.navigate(parsed).map_err(|error| error.to_string())
    })?
}

unsafe fn collect_cookies(list: &ICoreWebView2CookieList, out: &mut Vec<(String, String)>) {
    let mut count = 0u32;
    if list.Count(&mut count).is_err() {
        return;
    }

    for index in 0..count {
        let Ok(cookie) = list.GetValueAtIndex(index) else {
            continue;
        };

        let mut name = PWSTR::null();
        let mut value = PWSTR::null();

        if cookie.Name(&mut name).is_err() || cookie.Value(&mut value).is_err() {
            continue;
        }

        let name = take_pwstr(name);
        let value = take_pwstr(value);

        if !name.is_empty() {
            out.push((name, value));
        }
    }
}

fn read_cookies(window: &WebviewWindow) -> Result<Vec<(String, String)>, String> {
    let (sender, receiver) = mpsc::channel();

    window
        .with_webview(move |webview| {
            let result = (|| -> Result<Vec<(String, String)>, String> {
                unsafe {
                    let core = webview
                        .controller()
                        .CoreWebView2()
                        .map_err(|error| error.to_string())?;
                    let core2: ICoreWebView2_2 = core.cast().map_err(|error| error.to_string())?;
                    let manager = core2.CookieManager().map_err(|error| error.to_string())?;

                    let (cookie_sender, cookie_receiver) = mpsc::channel();
                    let handler = GetCookiesCompletedHandler::create(Box::new(move |_hr, list| {
                        let mut cookies = Vec::new();
                        if let Some(list) = list {
                            collect_cookies(&list, &mut cookies);
                        }
                        let _ = cookie_sender.send(cookies);
                        Ok(())
                    }));

                    manager
                        .GetCookies(&HSTRING::from("https://www.zhihu.com"), &handler)
                        .map_err(|error| error.to_string())?;

                    webview2_com::wait_with_pump(cookie_receiver).map_err(|error| error.to_string())
                }
            })();

            let _ = sender.send(result);
        })
        .map_err(|error| error.to_string())?;

    receiver
        .recv_timeout(Duration::from_secs(15))
        .map_err(|_| "读取知乎 Cookie 超时".to_string())?
}

fn cookie_header(cookies: &[(String, String)]) -> String {
    cookies
        .iter()
        .filter(|(name, _)| IMPORTANT_COOKIES.contains(&name.as_str()))
        .map(|(name, value)| format!("{name}={value}"))
        .collect::<Vec<_>>()
        .join("; ")
}

fn ensure_window(app: &AppHandle, visible: bool) -> Result<WebviewWindow, String> {
    let mut last_error = String::new();

    for attempt in 0..4 {
        let handle = app.clone();
        let created = on_main(app, move || create_window(&handle, visible))?;

        match created {
            Ok(window) => return Ok(window),
            Err(error) => {
                last_error = error;
                if attempt < 3 {
                    std::thread::sleep(Duration::from_millis(500));
                }
            }
        }
    }

    Err(last_error)
}

fn sync_cookie(app: &AppHandle, visible: bool) -> Result<zhihu::ZhihuStatus, String> {
    let window = ensure_window(app, visible)?;

    let interactive = window.is_visible().unwrap_or(false);
    if !interactive {
        navigate(&window, HOT_URL)?;
    }

    let mut latest = String::new();

    for _ in 0..6 {
        std::thread::sleep(Duration::from_secs(2));

        let header = cookie_header(&read_cookies(&window)?);
        if header.contains("z_c0=") {
            latest = header;
            if zhihu::cookie_expiry_public(&latest).is_some() {
                break;
            }
        }
    }

    if !latest.contains("z_c0=") {
        return Err("登录窗口里没有拿到 z_c0".to_string());
    }

    zhihu::store_cookie(app, &latest)?;
    Ok(zhihu::status_for(app))
}


fn place_beside_reader(app: &AppHandle, window: &WebviewWindow) {
    let Some(reader) = app.get_webview_window("reader") else {
        return;
    };

    let (Ok(position), Ok(size)) = (reader.outer_position(), reader.outer_size()) else {
        return;
    };

    let (Ok(login_size), monitor) = (window.outer_size(), reader.current_monitor().ok().flatten()) else {
        return;
    };

    let (mon_left, mon_top, mon_right, mon_bottom) = match monitor {
        Some(monitor) => (
            monitor.position().x,
            monitor.position().y,
            monitor.position().x + monitor.size().width as i32,
            monitor.position().y + monitor.size().height as i32,
        ),
        None => (0, 0, i32::MAX, i32::MAX),
    };

    let width = login_size.width as i32;
    let height = login_size.height as i32;
    let gap = 12;

    let mut x = position.x + size.width as i32 + gap;
    if x + width > mon_right {
        x = position.x - width - gap;
    }
    if x < mon_left {
        x = mon_left;
    }

    let mut y = position.y;
    if y + height > mon_bottom {
        y = (mon_bottom - height).max(mon_top);
    }

    let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
}

#[tauri::command]
pub fn zhihu_hide_login(app: AppHandle) -> bool {
    match app.get_webview_window(LOGIN_LABEL) {
        Some(window) => window.hide().is_ok(),
        None => true,
    }
}

#[tauri::command]
pub async fn zhihu_read_cookie(app: AppHandle) -> Result<zhihu::ZhihuStatus, String> {
    let Some(window) = app.get_webview_window(LOGIN_LABEL) else {
        return Ok(zhihu::status_for(&app));
    };

    let header = cookie_header(&read_cookies(&window)?);

    if header.contains("z_c0=") {
        zhihu::store_cookie(&app, &header)?;
    }

    Ok(zhihu::status_for(&app))
}

#[tauri::command]
pub async fn zhihu_login(app: AppHandle) -> Result<(), String> {
    let window = ensure_window(&app, true)?;
    place_beside_reader(&app, &window);
    navigate(&window, HOME_URL)?;

    let handle = app.clone();
    on_main(&handle, move || {
        let _ = window.show();
        let _ = window.set_focus();
    })?;

    Ok(())
}

#[tauri::command]
pub async fn zhihu_sync(app: AppHandle) -> Result<zhihu::ZhihuStatus, String> {
    sync_cookie(&app, false)
}
pub fn spawn_auto_renew(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(6));
        match ensure_window(&app, false) {
            Ok(_) => {}
            Err(error) => eprintln!("failed to preload zhihu login window: {error}"),
        }

        std::thread::sleep(Duration::from_secs(14));

        loop {
            if app.get_webview_window(LOGIN_LABEL).is_some() && zhihu::has_cookie(&app) {
                match sync_cookie(&app, false) {
                    Ok(status) => {
                        if status.expires_at == None {
                            eprintln!("zhihu auto renew: cookie parsed but no expiry");
                        }
                    }
                    Err(error) => eprintln!("zhihu auto renew skipped: {error}"),
                }
            }

            std::thread::sleep(Duration::from_secs(4 * 60 * 60));
        }
    });
}
