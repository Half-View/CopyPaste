use std::sync::Mutex;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Runtime, WebviewUrl, WebviewWindowBuilder};

pub struct Said<R: Runtime>(Mutex<Vec<MenuItem<R>>>);

#[derive(Default)]
pub struct Shown(Mutex<Option<cp_core::trouble::Trouble>>);

pub fn tongue(locale: Option<&str>) -> cp_core::tongue::Tongue {
    let asked = locale
        .map(str::to_owned)
        .or_else(sys_locale::get_locale)
        .unwrap_or_default();
    cp_core::tongue::Tongue::from_tag(&asked)
}

/// Tray lock row: lock now, or open the password gate when already sealed (unit-tested).
#[must_use]
pub fn lock_said(tongue: cp_core::tongue::Tongue, enabled: bool, sealed: bool) -> &'static str {
    if enabled && sealed {
        match tongue {
            cp_core::tongue::Tongue::Spanish => "Desbloquear…",
            cp_core::tongue::Tongue::English => "Unlock…",
            cp_core::tongue::Tongue::Chinese => "解除锁定…",
        }
    } else {
        match tongue {
            cp_core::tongue::Tongue::Spanish => "Bloquear",
            cp_core::tongue::Tongue::English => "Lock",
            cp_core::tongue::Tongue::Chinese => "锁定",
        }
    }
}

fn lock_enabled() -> bool {
    crate::settings::folder().is_some_and(|dir| {
        cp_lock::try_read(&cp_lock::at(&dir))
            .ok()
            .flatten()
            .is_some()
    })
}

fn lock_sealed() -> bool {
    crate::settings::folder().is_some_and(|dir| cp_lock::is_sealed(&dir))
}

fn worded(tongue: cp_core::tongue::Tongue) -> [&'static str; 5] {
    let locks = lock_said(tongue, lock_enabled(), lock_sealed());
    match tongue {
        cp_core::tongue::Tongue::Spanish => [
            "Mostrar el panel",
            "Ajustes…",
            locks,
            "Reiniciar el panel",
            "Salir de CoPanda",
        ],
        cp_core::tongue::Tongue::English => [
            "Show the panel",
            "Settings…",
            locks,
            "Restart the panel",
            "Quit CoPanda",
        ],
        cp_core::tongue::Tongue::Chinese => [
            "显示面板",
            "设置…",
            locks,
            "重启面板",
            "退出 CoPanda",
        ],
    }
}

#[cfg(target_os = "macos")]
const BAR: &[u8] = include_bytes!("../icons/tray/macos@2x.png");
#[cfg(not(target_os = "macos"))]
const BAR: &[u8] = include_bytes!("../icons/tray/windows-32.png");

fn leave<R: Runtime>(app: &AppHandle<R>) {
    if app
        .try_state::<crate::backup::Crossing>()
        .is_some_and(|crossing| crossing.underway())
    {
        surface(app);
        return;
    }
    app.exit(0);
}

fn revive<R: Runtime>(app: &AppHandle<R>) {
    if app
        .try_state::<crate::backup::Crossing>()
        .is_some_and(|crossing| crossing.underway())
    {
        surface(app);
        return;
    }
    crate::panel::quit(app);
    if let Err(why) = crate::panel::relight(app) {
        crate::note::note(&format!("the panel would not come back: {why}"));
    }
}

pub fn raise<R: Runtime>(app: &AppHandle<R>, tongue: cp_core::tongue::Tongue) -> Option<()> {
    let [shows, asks, locks, again, leaves] = worded(tongue);
    let panel = MenuItem::with_id(app, "panel", shows, true, None::<&str>).ok()?;
    let settings = MenuItem::with_id(app, "settings", asks, true, None::<&str>).ok()?;
    let lock = MenuItem::with_id(app, "lock", locks, lock_enabled(), None::<&str>).ok()?;
    let restart = MenuItem::with_id(app, "restart", again, true, None::<&str>).ok()?;
    let quit = MenuItem::with_id(app, "quit", leaves, true, None::<&str>).ok()?;
    let menu = Menu::with_items(app, &[&panel, &settings, &lock, &restart, &quit]).ok()?;

    let tray = TrayIconBuilder::with_id("copypaste")
        .icon(Image::from_bytes(BAR).ok()?)
        .tooltip("CoPanda")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "panel" => crate::panel::show(app),
            "settings" => surface(app),
            "lock" => on_lock(app),
            "restart" => revive(app),
            "quit" => leave(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                crate::panel::show(tray.app_handle());
            }
        })
        .build(app)
        .ok()?;

    #[cfg(target_os = "macos")]
    let _ = tray.set_icon_as_template(true);
    #[cfg(not(target_os = "macos"))]
    let _ = &tray;

    app.manage(Said(Mutex::new(vec![panel, settings, lock, restart, quit])));
    app.manage(Shown::default());

    Some(())
}

#[cfg(target_os = "macos")]
const CLOSES: &str = "close-window";
#[cfg(target_os = "macos")]
const QUITS: &str = "close-window-on-quit";

#[cfg(target_os = "macos")]
pub fn settle_menu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    use tauri::menu::{PredefinedMenuItem, Submenu};
    let closes = MenuItem::with_id(app, CLOSES, "Close Window", true, Some("CmdOrCtrl+W"))?;
    let quits = MenuItem::with_id(app, QUITS, "Close", true, Some("CmdOrCtrl+Q"))?;
    let ours = Submenu::with_items(
        app,
        "CoPanda",
        true,
        &[
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &closes,
            &quits,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;
    app.set_menu(Menu::with_items(app, &[&ours, &edit])?)?;
    app.on_menu_event(|app, event| {
        if ![CLOSES, QUITS].contains(&event.id().as_ref()) {
            return;
        }
        for window in app.webview_windows().into_values() {
            if window.is_focused().unwrap_or(false) {
                let _ = window.close();
            }
        }
    });
    Ok(())
}

pub fn reword_tip<R: Runtime>(app: &AppHandle<R>, tongue: cp_core::tongue::Tongue) {
    let shown = app
        .try_state::<Shown>()
        .and_then(|state| state.0.lock().ok().and_then(|shown| *shown));
    tell_in(app, shown, tongue);
}

pub fn tell<R: Runtime>(app: &AppHandle<R>, trouble: Option<cp_core::trouble::Trouble>) {
    let locale = crate::settings::settings().ok().and_then(|one| one.locale);
    tell_in(app, trouble, tongue(locale.as_deref()));
}

pub fn tell_in<R: Runtime>(
    app: &AppHandle<R>,
    trouble: Option<cp_core::trouble::Trouble>,
    tongue: cp_core::tongue::Tongue,
) {
    if let Some(state) = app.try_state::<Shown>()
        && let Ok(mut shown) = state.0.lock()
    {
        *shown = trouble;
    }
    let said = trouble.map_or_else(
        || "CoPanda".to_owned(),
        |what| format!("CoPanda: {}", what.worded(tongue)),
    );
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(tray) = handle.tray_by_id("copypaste") {
            let _ = tray.set_tooltip(Some(said));
        }
    });
}

pub fn reword<R: Runtime>(app: &AppHandle<R>, tongue: cp_core::tongue::Tongue) {
    let Some(items) = app.try_state::<Said<R>>() else {
        return;
    };
    let Ok(items) = items.0.lock() else {
        return;
    };
    for (item, said) in items.iter().zip(worded(tongue)) {
        let _ = item.set_text(said);
    }
    if let Some(lock) = items.get(2) {
        let _ = lock.set_enabled(lock_enabled());
    }
}

/// Keep the tray lock row in sync after seal/unlock (also from panel via lock_status poll).
pub fn refresh_lock<R: Runtime>(app: &AppHandle<R>) {
    let locale = crate::settings::settings().ok().and_then(|one| one.locale);
    reword(app, tongue(locale.as_deref()));
}

fn on_lock<R: Runtime>(app: &AppHandle<R>) {
    if !lock_enabled() {
        return;
    }
    if lock_sealed() {
        // Open settings so LockGate asks for the password — never clear sealed here.
        surface(app);
        return;
    }
    crate::lock::seal_now(app);
    refresh_lock(app);
}

pub fn surface<R: Runtime>(app: &AppHandle<R>) {
    surface_at(app, None);
}

pub fn surface_at<R: Runtime>(app: &AppHandle<R>, rail: Option<&str>) {
    crate::panel::hide(app);
    crate::ready::close(app);
    crate::welcome::unpin(app);
    if let Some(window) = app.get_webview_window("main") {
        if let Some(rail) = rail {
            let _ = app.emit("rail", rail);
        }
        let _ = window.show();
        let _ = window.unminimize();
        ahead(&window);
        return;
    }

    let page = rail.map_or(WebviewUrl::default(), |rail| {
        WebviewUrl::App(format!("index.html#{rail}").into())
    });
    let built = framed(crate::looks::dressed(
        WebviewWindowBuilder::new(app, "main", page)
            .title("CoPanda")
            .inner_size(780.0, 580.0)
            .min_inner_size(620.0, 460.0)
            .center(),
    ))
    .build();
    if let Ok(window) = built {
        ahead(&window);
    }
}

#[cfg(target_os = "macos")]
fn framed<'a, R: Runtime, M: Manager<R>>(
    builder: WebviewWindowBuilder<'a, R, M>,
) -> WebviewWindowBuilder<'a, R, M> {
    builder
        .title_bar_style(tauri::TitleBarStyle::Overlay)
        .hidden_title(true)
        .maximizable(true)
        .traffic_light_position(tauri::LogicalPosition::new(14.0, 17.0))
}

#[cfg(not(target_os = "macos"))]
fn framed<'a, R: Runtime, M: Manager<R>>(
    builder: WebviewWindowBuilder<'a, R, M>,
) -> WebviewWindowBuilder<'a, R, M> {
    builder.decorations(false)
}

fn ahead<R: Runtime>(window: &tauri::WebviewWindow<R>) {
    let was = window.is_always_on_top().unwrap_or(false);
    let _ = window.set_always_on_top(true);
    let _ = window.set_focus();
    if !was {
        let _ = window.set_always_on_top(false);
    }
}

#[cfg(test)]
#[path = "tray_test.rs"]
mod tests;
