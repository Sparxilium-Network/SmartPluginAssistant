//! Binds the Slint window to the `spa_app::Controller`. Each area of the window has a module
//! that maps its `UiEvent`s onto its Slint global and forwards that global's callbacks to the
//! controller; no application behaviour lives here.

use crate::{Dialogs, MainWindow, Shell, Theme, Tr};
use slint::{ComponentHandle, Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString, VecModel};
use spa_app::artwork::Rgba;
use spa_app::i18n::{tr, trf};
use spa_app::settings::{ACCENTS, THEMES};
use spa_app::{Controller, UiEvent};
use std::ffi::OsStr;
use std::rc::Rc;

/// Connects one callback of a Slint global: `on!(ui, c, Global, on_callback, |args| body)`.
/// Inside `body`, `ui` is the window and `c` the controller.
macro_rules! on {
    ($ui:ident, $c:ident, $global:ty, $setter:ident, || $body:expr) => {
        on!($ui, $c, $global, $setter, | | $body)
    };
    ($ui:ident, $c:ident, $global:ty, $setter:ident, |$($arg:ident),*| $body:expr) => {{
        let controller = $c.clone();
        let weak = $ui.as_weak();
        $ui.global::<$global>().$setter(move |$($arg),*| {
            let Some($ui) = weak.upgrade() else { return };
            let $c = &controller;
            let _ = (&$ui, $c);
            $body;
        });
    }};
}

mod dialogs;
mod instances;
mod library;
mod market;
mod settings;

// ---------- model helpers ----------

fn new_model<T: Clone + 'static>() -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::<T>::default()))
}

fn vec_model<T: Clone + 'static>(model: &ModelRc<T>) -> &VecModel<T> {
    model.as_any().downcast_ref::<VecModel<T>>().expect("models are VecModel")
}

fn set_rows<T: Clone + 'static>(model: ModelRc<T>, rows: Vec<T>) {
    vec_model(&model).set_vec(rows);
}

fn strings(values: Vec<String>) -> Vec<SharedString> {
    values.into_iter().map(SharedString::from).collect()
}

fn image(rgba: &Rgba) -> Image {
    Image::from_rgba8(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&rgba.pixels, rgba.width, rgba.height))
}

fn position(values: &[&str], value: &str) -> i32 {
    values.iter().position(|v| *v == value).unwrap_or(0) as i32
}

pub fn show_message(ui: &MainWindow, title: String, text: String, error: bool) {
    let dialogs = ui.global::<Dialogs>();
    dialogs.set_message_title(title.into());
    dialogs.set_message_text(text.into());
    dialogs.set_message_error(error);
    dialogs.set_message_open(true);
}

/// Opens a folder or an address with the system's default application.
fn open_external(ui: &MainWindow, target: impl AsRef<OsStr>) {
    if let Err(e) = open::that_detached(target) {
        show_message(ui, tr("app.failed"), trf("app.error_detail", &[&e]), true);
    }
}

/// Gives every list an empty model and connects the translations. Call once, before any event.
pub fn init(ui: &MainWindow) {
    ui.global::<Tr>().on_lookup(|key, _| tr(&key).into());
    instances::init(ui);
    library::init(ui);
    market::init(ui);
    dialogs::init(ui);
}

/// Connects every callback of the window to the controller.
pub fn wire(ui: &MainWindow, c: &Controller) {
    on!(ui, c, Shell, on_view_chosen, |view| show_view(&ui, c, view));
    instances::wire(ui, c);
    library::wire(ui, c);
    market::wire(ui, c);
    settings::wire(ui, c);
    dialogs::wire(ui, c);
}

/// Switches the main view: 0 installed plugins, 1 discover, 2 settings. Discovery only loads
/// while it is shown, and the settings pages are filled when they open.
pub fn show_view(ui: &MainWindow, c: &Controller, view: i32) {
    let shell = ui.global::<Shell>();
    if shell.get_view() == view {
        return;
    }
    shell.set_view(view);
    c.market_activated(view == 1);
    if view == 2 {
        c.open_settings();
    }
}

/// Renders one presenter event. Runs on the Slint event loop thread.
pub fn apply(ui: &MainWindow, event: UiEvent) {
    match event {
        UiEvent::Busy(busy) => ui.global::<Shell>().set_busy(busy),
        UiEvent::Status(text) => ui.global::<Shell>().set_status(text.into()),
        UiEvent::Message { title, text, error } => show_message(ui, title, text, error),
        UiEvent::Appearance { theme, accent } => {
            let globals = ui.global::<Theme>();
            globals.set_appearance(position(&THEMES, &theme));
            globals.set_accent_id(position(&ACCENTS, &accent));
        }
        UiEvent::Language(_) => {
            let tr = ui.global::<Tr>();
            tr.set_revision(tr.get_revision() + 1);
        }
        UiEvent::Instances { items, selected } => instances::rows(ui, items, selected),
        UiEvent::Library(library) => {
            instances::current(ui, library.as_ref());
            if let Some(library) = library {
                library::show(ui, library);
            }
        }
        UiEvent::Columns(columns) => library::columns(ui, columns),
        UiEvent::MarketSources { names, selected } => market::sources(ui, names, selected),
        UiEvent::MarketReset => market::reset(ui),
        UiEvent::MarketAppend(cards) => market::append(ui, cards),
        UiEvent::MarketStatus(status) => market::status(ui, status),
        UiEvent::Artwork { url, image } => market::artwork(ui, &url, image.as_ref()),
        UiEvent::Detail(detail) => market::detail(ui, detail),
        UiEvent::Releases(releases) => market::releases(ui, releases),
        UiEvent::Confirm(text) => dialogs::confirm(ui, text),
        UiEvent::Plan(plan) => dialogs::plan(ui, plan),
        UiEvent::InstanceDialog(dialog) => dialogs::instance(ui, dialog),
        UiEvent::Catalog(catalog) => dialogs::catalog(ui, catalog),
        UiEvent::Extras(extras) => dialogs::extras(ui, extras),
        UiEvent::CloseInstanceDialog => dialogs::close_instance(ui),
        UiEvent::Settings(vm) => settings::show(ui, vm),
        UiEvent::CacheUsage(text) => settings::cache_usage(ui, text),
        UiEvent::Storage(text) => settings::storage(ui, text),
    }
}
