#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{
    menu::{MenuBuilder, MenuItem, PredefinedMenuItem, SubmenuBuilder},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_opener::OpenerExt;
use url::Url;

const URL_BILLING: &str = "https://billing.ezybizsolutions.in";
const URL_TAILORING: &str = "https://tailoring.ezybizsolutions.in";
const URL_GAMING: &str = "https://gaming.ezybizsolutions.in";
const URL_MAIN: &str = "https://ezybizsolutions.in";

fn is_internal_url(url: &Url) -> bool {
    match url.scheme() {
        "tauri" | "asset" | "about" | "data" | "blob" => return true,
        "http" | "https" => {}
        _ => return false,
    }
    let Some(host) = url.host_str() else {
        return false;
    };
    let h = host.to_ascii_lowercase();
    h == "tauri.localhost"
        || h == "localhost"
        || h == "ezybizsolutions.in"
        || h.ends_with(".ezybizsolutions.in")
        || h == "razorpay.com"
        || h.ends_with(".razorpay.com")
        || h == "accounts.google.com"
        || h.ends_with(".googleusercontent.com")
        || h.ends_with(".gstatic.com")
        || h.ends_with(".googleapis.com")
}

fn navigate_main(app: &tauri::AppHandle, target: &str) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        let js = format!("window.location.href = {:?};", target);
        let _ = window.eval(&js);
    }
}

fn go_home_launcher(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
        let _ = window.eval("window.location.href = 'http://tauri.localhost/index.html?home=1';");
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Native OS Menu Bar (never overlaps web app buttons, receipts, or modals)
            let home_item = MenuItem::with_id(app, "nav_home", "Home Launcher", true, None::<&str>)?;
            let billing_item = MenuItem::with_id(app, "nav_billing", "Billing SaaS", true, None::<&str>)?;
            let tailoring_item = MenuItem::with_id(app, "nav_tailoring", "Tailoring SaaS", true, None::<&str>)?;
            let gaming_item = MenuItem::with_id(app, "nav_gaming", "GameDesk", true, None::<&str>)?;
            let portal_item = MenuItem::with_id(app, "nav_portal", "EzyBiz Main Portal", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "app_quit", "Quit EzyBiz", true, None::<&str>)?;

            let switch_menu = SubmenuBuilder::new(app, "Switch App")
                .item(&home_item)
                .separator()
                .item(&billing_item)
                .item(&tailoring_item)
                .item(&gaming_item)
                .separator()
                .item(&portal_item)
                .separator()
                .item(&quit_item)
                .build()?;

            let back_item = MenuItem::with_id(app, "view_back", "Back", true, None::<&str>)?;
            let forward_item = MenuItem::with_id(app, "view_forward", "Forward", true, None::<&str>)?;
            let reload_item = MenuItem::with_id(app, "view_reload", "Reload Page", true, None::<&str>)?;

            let view_menu = SubmenuBuilder::new(app, "View")
                .item(&back_item)
                .item(&forward_item)
                .item(&reload_item)
                .build()?;

            let menu = MenuBuilder::new(app)
                .items(&[&switch_menu, &view_menu])
                .build()?;
            app.set_menu(menu)?;

            // System Tray Menu
            let tray_show = MenuItem::with_id(app, "tray_show", "Open EzyBiz", true, None::<&str>)?;
            let tray_billing = MenuItem::with_id(app, "nav_billing", "Billing SaaS", true, None::<&str>)?;
            let tray_tailoring = MenuItem::with_id(app, "nav_tailoring", "Tailoring SaaS", true, None::<&str>)?;
            let tray_gaming = MenuItem::with_id(app, "nav_gaming", "GameDesk", true, None::<&str>)?;
            let tray_sep = PredefinedMenuItem::separator(app)?;
            let tray_quit = MenuItem::with_id(app, "app_quit", "Quit", true, None::<&str>)?;

            let tray_menu = MenuBuilder::new(app)
                .item(&tray_show)
                .item(&tray_sep)
                .item(&tray_billing)
                .item(&tray_tailoring)
                .item(&tray_gaming)
                .separator()
                .item(&tray_quit)
                .build()?;

            if let Some(icon) = app.default_window_icon().cloned() {
                TrayIconBuilder::new()
                    .icon(icon)
                    .tooltip("EzyBiz Solutions")
                    .menu(&tray_menu)
                    .on_tray_icon_event(|tray, event| {
                        if let TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        } = event
                        {
                            if let Some(win) = tray.app_handle().get_webview_window("main") {
                                let _ = win.show();
                                let _ = win.unminimize();
                                let _ = win.set_focus();
                            }
                        }
                    })
                    .build(app)?;
            }

            // Build main window explicitly so navigation rules & external links work everywhere
            if app.get_webview_window("main").is_none() {
                let app_handle = app.handle().clone();
                let app_handle_new = app.handle().clone();
                WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                    .title("EzyBiz Solutions")
                    .inner_size(1280.0, 820.0)
                    .min_inner_size(900.0, 620.0)
                    .center()
                    .on_navigation(move |url| {
                        if is_internal_url(url) {
                            true
                        } else {
                            let _ = app_handle.opener().open_url(url.as_str(), None::<&str>);
                            false
                        }
                    })
                    .on_new_window(move |url, _features| {
                        if !is_internal_url(&url) {
                            let _ = app_handle_new.opener().open_url(url.as_str(), None::<&str>);
                        } else if let Some(win) = app_handle_new.get_webview_window("main") {
                            let js = format!("window.location.href = {:?};", url.as_str());
                            let _ = win.eval(&js);
                        }
                        tauri::webview::NewWindowResponse::Deny
                    })
                    .build()?;
            }

            Ok(())
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "tray_show" => {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.show();
                    let _ = win.unminimize();
                    let _ = win.set_focus();
                }
            }
            "nav_home" => go_home_launcher(app),
            "nav_billing" => navigate_main(app, URL_BILLING),
            "nav_tailoring" => navigate_main(app, URL_TAILORING),
            "nav_gaming" => navigate_main(app, URL_GAMING),
            "nav_portal" => navigate_main(app, URL_MAIN),
            "view_back" => {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.eval("window.history.back();");
                }
            }
            "view_forward" => {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.eval("window.history.forward();");
                }
            }
            "view_reload" => {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.eval("window.location.reload();");
                }
            }
            "app_quit" => app.exit(0),
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("error while running EzyBiz Solutions desktop client");
}
