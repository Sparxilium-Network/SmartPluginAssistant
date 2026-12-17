//! Window operations of the frameless main window (custom title bar): drag, minimize,
//! maximize / restore, close and resizing from the edges.

use crate::{MainWindow, WindowChrome};
use slint::winit_030::winit::event::WindowEvent;
use slint::winit_030::winit::window::ResizeDirection;
use slint::winit_030::{EventResult, WinitWindowAccessor};
use slint::{CloseRequestResponse, ComponentHandle};
use std::rc::Rc;

/// `may_close` is asked by the title bar's close button and by the system's close request
/// (Alt+F4, the task bar); the window only closes when it returns true.
pub fn init(ui: &MainWindow, may_close: impl Fn() -> bool + 'static) {
    let chrome = ui.global::<WindowChrome>();

    let weak = ui.as_weak();
    chrome.on_drag(move || {
        if let Some(ui) = weak.upgrade() {
            ui.window().with_winit_window(|window| {
                let _ = window.drag_window();
            });
        }
    });

    let weak = ui.as_weak();
    chrome.on_minimize(move || {
        if let Some(ui) = weak.upgrade() {
            ui.window().set_minimized(true);
        }
    });

    let weak = ui.as_weak();
    chrome.on_toggle_maximize(move || {
        if let Some(ui) = weak.upgrade() {
            let maximized = !ui.window().is_maximized();
            ui.window().set_maximized(maximized);
            ui.global::<WindowChrome>().set_maximized(maximized);
        }
    });

    let may_close = Rc::new(may_close);
    let weak = ui.as_weak();
    let allowed = may_close.clone();
    chrome.on_close(move || {
        if allowed() {
            if let Some(ui) = weak.upgrade() {
                let _ = ui.hide();
            }
        }
    });
    ui.window().on_close_requested(move || {
        if may_close() {
            CloseRequestResponse::HideWindow
        } else {
            CloseRequestResponse::KeepWindowShown
        }
    });

    let weak = ui.as_weak();
    chrome.on_resize(move |edge| {
        let (Some(direction), Some(ui)) = (resize_direction(edge), weak.upgrade()) else { return };
        ui.window().with_winit_window(|window| {
            let _ = window.drag_resize_window(direction);
        });
    });

    // Keep the maximize button and the outline in step when the system maximizes or restores
    // (Win+Up, dragging to the top). A frameless window has square corners; Windows 11 can
    // round them. The winit window exists only once shown, so this runs on its first event.
    let rounded = std::cell::Cell::new(false);
    let weak = ui.as_weak();
    ui.window().on_winit_window_event(move |window, event| {
        if !rounded.replace(true) {
            round_corners(window);
        }
        if let (WindowEvent::Resized(_), Some(ui)) = (event, weak.upgrade()) {
            let maximized = ui.window().is_maximized();
            let chrome = ui.global::<WindowChrome>();
            if chrome.get_maximized() != maximized {
                chrome.set_maximized(maximized);
            }
        }
        EventResult::Propagate
    });
}

#[cfg(windows)]
fn round_corners(window: &slint::Window) {
    use slint::winit_030::winit::platform::windows::{CornerPreference, WindowExtWindows};
    window.with_winit_window(|window| window.set_corner_preference(CornerPreference::Round));
}

#[cfg(not(windows))]
fn round_corners(_: &slint::Window) {}

fn resize_direction(edge: i32) -> Option<ResizeDirection> {
    Some(match edge {
        0 => ResizeDirection::North,
        1 => ResizeDirection::South,
        2 => ResizeDirection::West,
        3 => ResizeDirection::East,
        4 => ResizeDirection::NorthWest,
        5 => ResizeDirection::NorthEast,
        6 => ResizeDirection::SouthWest,
        7 => ResizeDirection::SouthEast,
        _ => return None,
    })
}
