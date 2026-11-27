use tauri::{AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder, WindowEvent};

pub const READER_LABEL: &str = "reader";

/// 把窗口放到非主屏（副屏）上；没有副屏时返回 false，交回默认居中。
/// 用于登录、调试一类辅助窗口，避免遮挡主阅读窗口。
pub fn place_on_secondary(app: &AppHandle, window: &tauri::WebviewWindow) -> bool {
    let Ok(monitors) = app.available_monitors() else {
        return false;
    };

    let primary = app
        .primary_monitor()
        .ok()
        .flatten()
        .map(|monitor| monitor.position().clone());

    let target = monitors
        .iter()
        .find(|monitor| Some(*monitor.position()) != primary.as_ref().copied());

    let Some(monitor) = target else {
        return false;
    };

    let Ok(size) = window.outer_size() else {
        return false;
    };

    let width = monitor.size().width as i32;
    let height = monitor.size().height as i32;
    let x = monitor.position().x + (width - size.width as i32) / 2;
    let y = monitor.position().y + (height - size.height as i32) / 2;

    window
        .set_position(PhysicalPosition::new(x.max(monitor.position().x), y.max(monitor.position().y)))
        .is_ok()
}

pub fn show_reader(app: &AppHandle) -> tauri::Result<()> {
    match app.get_webview_window(READER_LABEL) {
        Some(window) => {
            window.unminimize()?;
            window.show()?;
            window.set_focus()?;
        }
        None => create_reader(app)?,
    }

    Ok(())
}

fn create_reader(app: &AppHandle) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(app, READER_LABEL, WebviewUrl::App("index.html".into()))
        .title("SlackCat 阅读器")
        .inner_size(820.0, 860.0)
        .min_inner_size(480.0, 600.0)
        .decorations(false)
        .center()
        .build()?;

    let handle = window.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            let _ = handle.hide();
        }
    });

    Ok(())
}

