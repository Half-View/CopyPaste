use crate::Panel;
use slint::ComponentHandle;
use std::cell::{Cell, RefCell};
use std::time::Duration;

pub const NEXT_FRAME: Duration = Duration::from_millis(16);
const OUT: Duration = if cfg!(target_os = "macos") {
    Duration::ZERO
} else {
    Duration::from_millis(130)
};
pub const SLOW: Duration = Duration::from_millis(100);

thread_local! {
    // Option so quit can drop the timer while the event loop is still alive,
    // instead of touching it during thread-local teardown (TLS AccessError on Windows).
    static CURTAIN: RefCell<Option<slint::Timer>> = RefCell::new(Some(slint::Timer::default()));
    static SIZING: Cell<bool> = const { Cell::new(false) };
}

pub fn sizing() -> bool {
    SIZING.with(Cell::get)
}

pub fn set_sizing(on: bool) {
    SIZING.with(|held| held.set(on));
}

pub fn place(panel: &Panel) {
    let theme = panel.global::<crate::Theme>();
    let zoom = f64::from(theme.get_zoom());
    let size = (
        f64::from(theme.get_width()) * zoom,
        f64::from(theme.get_height()) * zoom,
    );
    beside_pointer(panel.window(), size);
}

pub fn kept_inside(window: &slint::Window, (width, height): (f64, f64)) {
    let Some(screen) = crate::app::handle_of(window).and_then(crate::here::screen_of) else {
        return;
    };
    let now = window.position();
    let (x, y) = crate::placing::kept_within(
        (f64::from(now.x), f64::from(now.y)),
        (width * screen.scale, height * screen.scale),
        screen.area,
    );
    #[allow(clippy::cast_possible_truncation)]
    window.set_position(slint::PhysicalPosition::new(
        x.round() as i32,
        y.round() as i32,
    ));
}

pub fn beside_pointer(window: &slint::Window, (width, height): (f64, f64)) {
    let Some(pointer) = crate::here::pointer() else {
        return;
    };
    let scale = pointer.scale;
    if pointer.physical {
        let (x, y) = crate::placing::beside(
            pointer.at,
            pointer.area,
            (width * scale, height * scale),
            scale,
        );
        #[allow(clippy::cast_possible_truncation)]
        window.set_position(slint::PhysicalPosition::new(
            x.round() as i32,
            y.round() as i32,
        ));
    } else {
        let (x, y) = crate::placing::beside(pointer.at, pointer.area, (width, height), 1.0);
        #[allow(clippy::cast_possible_truncation)]
        window.set_position(slint::LogicalPosition::new(x as f32, y as f32));
    }
}

pub fn rescaled(window: &slint::Window, zoom: f32) -> Option<f32> {
    use i_slint_backend_winit::WinitWindowAccessor;
    let device = window.with_winit_window(|winit| winit.scale_factor())?;
    #[allow(clippy::cast_possible_truncation)]
    let wanted = (device * f64::from(zoom)) as f32;
    if (window.scale_factor() - wanted).abs() < 0.001 {
        return None;
    }
    window.dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged {
        scale_factor: wanted,
    });
    Some(wanted)
}

pub fn zoom(panel: &Panel) {
    let window = panel.window();
    let theme = panel.global::<crate::Theme>();
    let factor = rescaled(window, theme.get_zoom()).unwrap_or_else(|| window.scale_factor());
    fit(window, &theme, factor);
}

pub fn resize_to(panel: &Panel, width: f32, height: f32) {
    let theme = panel.global::<crate::Theme>();
    let width = width.clamp(
        f32::from(cp_config::PANEL_WIDTH_MIN),
        f32::from(cp_config::PANEL_WIDTH_MAX),
    );
    let height = height.clamp(
        f32::from(cp_config::PANEL_HEIGHT_MIN),
        f32::from(cp_config::PANEL_HEIGHT_MAX),
    );
    theme.set_width(width);
    theme.set_height(height);
    let window = panel.window();
    let factor = window.scale_factor();
    fit(window, &theme, factor);
    let zoom = f64::from(theme.get_zoom());
    kept_inside(window, (f64::from(width) * zoom, f64::from(height) * zoom));
}

pub fn remember_size(panel: &Panel) {
    let theme = panel.global::<crate::Theme>();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let width = theme.get_width().round().clamp(
        f32::from(cp_config::PANEL_WIDTH_MIN),
        f32::from(cp_config::PANEL_WIDTH_MAX),
    ) as u16;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let height = theme.get_height().round().clamp(
        f32::from(cp_config::PANEL_HEIGHT_MIN),
        f32::from(cp_config::PANEL_HEIGHT_MAX),
    ) as u16;
    let Some(dir) = crate::here::data_dir() else {
        return;
    };
    let path = cp_config::at(&dir);
    let Ok(mut config) = cp_config::read(&path) else {
        return;
    };
    config.panel_width = (width != cp_config::PANEL_WIDTH).then_some(width);
    config.panel_height = (height != cp_config::PANEL_HEIGHT).then_some(height);
    if let Err(why) = cp_config::write(&path, &config) {
        crate::note::note(&format!("the panel size could not be kept: {why}"));
    }
}

fn fit(window: &slint::Window, theme: &crate::Theme<'_>, factor: f32) {
    use i_slint_backend_winit::WinitWindowAccessor;
    let side = |logical: f32| (logical * factor).round().max(1.0) as u32;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let size = slint::PhysicalSize::new(side(theme.get_width()), side(theme.get_height()));
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let min = i_slint_backend_winit::winit::dpi::PhysicalSize::new(
        side(f32::from(cp_config::PANEL_WIDTH_MIN)),
        side(f32::from(cp_config::PANEL_HEIGHT_MIN)),
    );
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let max = i_slint_backend_winit::winit::dpi::PhysicalSize::new(
        side(f32::from(cp_config::PANEL_WIDTH_MAX)),
        side(f32::from(cp_config::PANEL_HEIGHT_MAX)),
    );
    window.with_winit_window(|winit| {
        winit.set_min_inner_size(Some(min));
        winit.set_max_inner_size(Some(max));
    });
    window.set_size(size);
}

pub fn nudge(panel: &Panel, dx: f32, dy: f32) {
    let window = panel.window();
    let at = window.position();
    let scale = window.scale_factor();
    #[allow(clippy::cast_possible_truncation)]
    window.set_position(slint::PhysicalPosition::new(
        at.x + (dx * scale).round() as i32,
        at.y + (dy * scale).round() as i32,
    ));
}

fn with_curtain(f: impl FnOnce(&slint::Timer)) {
    CURTAIN.with(|slot| {
        if let Some(timer) = slot.borrow().as_ref() {
            f(timer);
        }
    });
}

fn drop_curtain() {
    CURTAIN.with(|slot| {
        if let Some(timer) = slot.borrow_mut().take() {
            timer.stop();
            drop(timer);
        }
    });
}

/// Stop fade timers and hide now, before the event loop is asked to quit.
pub fn prepare_to_leave(ui: &Panel) {
    drop_curtain();
    ui.set_sheet_open(false);
    ui.set_shown(0.0);
    let _ = ui.hide();
}

/// Drop the curtain timer while the process is still fully alive.
pub fn dispose_curtain() {
    drop_curtain();
}

pub fn appear(ui: &Panel) {
    crate::note::tell("shown");
    ui.set_shown(0.0);
    let weak = ui.as_weak();
    with_curtain(|timer| {
        timer.stop();
        timer.start(slint::TimerMode::SingleShot, NEXT_FRAME, move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_shown(1.0);
            }
        });
    });
}

pub fn vanish(ui: &Panel) {
    if sizing() {
        return;
    }
    ui.set_sheet_open(false);
    ui.set_shown(0.0);
    let weak = ui.as_weak();
    let mut delayed = false;
    with_curtain(|timer| {
        timer.stop();
        if OUT.is_zero() {
            return;
        }
        delayed = true;
        timer.start(slint::TimerMode::SingleShot, OUT, move || {
            if let Some(ui) = weak.upgrade() {
                let _ = ui.hide();
            }
        });
    });
    if !delayed {
        let _ = ui.hide();
    }
}

pub fn leave_when_left(panel: &Panel, hides: impl Fn() -> bool + 'static) {
    use i_slint_backend_winit::winit::event::WindowEvent;
    use i_slint_backend_winit::{EventResult, WinitWindowAccessor};
    let weak = panel.as_weak();
    panel.window().on_winit_window_event(move |_, event| {
        if let WindowEvent::ScaleFactorChanged { .. } = event {
            let later = weak.clone();
            slint::Timer::single_shot(Duration::ZERO, move || {
                if let Some(ui) = later.upgrade() {
                    zoom(&ui);
                }
            });
        }
        if let WindowEvent::Focused(false) = event
            && let Some(ui) = weak.upgrade()
            && ui.window().is_visible()
            && !sizing()
            && hides()
        {
            let later = ui.as_weak();
            slint::Timer::single_shot(Duration::ZERO, move || {
                if let Some(ui) = later.upgrade() {
                    vanish(&ui);
                }
            });
        }
        EventResult::Propagate
    });
}
