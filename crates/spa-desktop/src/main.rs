//! Slint frontend. It only maps `UiEvent` view models onto Slint models and forwards user
//! actions to the `spa_app::Controller`; no application behaviour lives here.
//!
//! - `ui/`: one module per area of the window, bound to that area's Slint global.
//! - `window`: moving, resizing and closing the frameless window.
//! - `snapshot`: offscreen walkthrough that writes PNGs, for checking the UI without a display.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

slint::include_modules!();

mod snapshot;
mod ui;
mod window;

use slint::ComponentHandle;
use spa_app::context::{adopt_default_data_dir, builtin_providers, DataDir};
use spa_app::i18n::{tr, trf};
use spa_app::{AppContext, AppSettings, Controller};
use std::path::{Path, PathBuf};
use std::sync::Arc;

struct Args {
    data: DataDir,
    smoke: bool,
    snapshot: Option<PathBuf>,
}

fn parse_args() -> Args {
    let mut data_dir = None;
    let mut smoke = false;
    let mut snapshot = None;
    for arg in std::env::args().skip(1) {
        if let Some(value) = arg.strip_prefix("--data-dir=") {
            data_dir = Some(PathBuf::from(value));
        } else if let Some(value) = arg.strip_prefix("--snapshot=") {
            snapshot = Some(PathBuf::from(value));
        } else if arg == "--smoke" {
            smoke = true;
        }
    }
    // Only the default location adopts data left by earlier versions; an explicit directory
    // is used as given.
    let data = match data_dir {
        Some(root) => DataDir { root, moved_from: None },
        None => adopt_default_data_dir(&dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))),
    };
    Args { data, smoke, snapshot }
}

fn startup_failure(error: impl std::fmt::Display) -> ! {
    log::error!("Startup failed: {error}");
    eprintln!("{}: {error}", tr("app.startup_failed"));
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title(tr("app.startup_failed"))
        .set_description(trf("app.error_detail", &[&error]))
        .show();
    std::process::exit(1);
}

/// Non-interactive check used by packaging: opens the workspace and builds the window.
fn smoke(controller: &Controller, data_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let providers = controller.provider_ids();
    let result = serde_json::json!({ "success": true, "providers": providers });
    std::fs::write(data_dir.join("smoke-result.json"), serde_json::to_vec_pretty(&result)?)?;
    println!("{result}");
    Ok(())
}

fn main() {
    let args = parse_args();
    let data_dir = args.data.root.as_path();
    spa_app::logging::init(data_dir);
    log::info!("Starting with data directory {}", data_dir.display());
    if let Some(legacy) = &args.data.moved_from {
        log::info!("Moved the data directory from {}", legacy.display());
    }
    let ctx = AppContext::open(data_dir, builtin_providers()).unwrap_or_else(|e| startup_failure(e));
    let settings = AppSettings::load(&ctx.db).unwrap_or_else(|e| {
        log::warn!("Using default settings: {e}");
        AppSettings::default()
    });
    spa_app::i18n::set_language(&settings.language);

    let probe = args.snapshot.as_deref().map(|dir| snapshot::install(dir, 1360, 860));
    let window = MainWindow::new().unwrap_or_else(|e| startup_failure(e));
    ui::init(&window);
    let weak = window.as_weak();
    let controller = Controller::new(
        ctx,
        settings.clone(),
        Arc::new(move |event| {
            let weak = weak.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(window) = weak.upgrade() {
                    ui::apply(&window, event);
                }
            });
        }),
    );
    if args.smoke {
        if let Err(e) = smoke(&controller, data_dir) {
            startup_failure(e);
        }
        return;
    }
    ui::wire(&window, &controller);
    controller.start();
    if let Some(probe) = probe {
        snapshot::run(&probe, &window);
        return;
    }
    {
        // Closing waits for running work, whichever way it was asked for.
        let controller = controller.clone();
        let weak = window.as_weak();
        window::init(&window, move || {
            let busy = controller.is_busy();
            if busy {
                if let Some(window) = weak.upgrade() {
                    ui::show_message(&window, tr("app.title"), tr("app.close_busy"), false);
                }
            }
            !busy
        });
    }
    window.window().set_size(slint::LogicalSize::new(settings.width as f32, settings.height as f32));
    if let Err(e) = window.run() {
        startup_failure(e);
    }
    let size = window.window().size().to_logical(window.window().scale_factor());
    controller.shutdown(f64::from(size.width), f64::from(size.height));
    log::info!("Closed");
}

#[cfg(test)]
mod tests {
    /// Every label used by the window and its bindings exists in both catalogs.
    #[test]
    fn ui_and_binding_keys_exist_in_catalogs() {
        for source in [
            include_str!("../ui/app.slint"),
            include_str!("../ui/widgets.slint"),
            include_str!("../ui/title_bar.slint"),
            include_str!("../ui/sidebar.slint"),
            include_str!("../ui/library_page.slint"),
            include_str!("../ui/market_page.slint"),
            include_str!("../ui/settings_page.slint"),
            include_str!("../ui/dialogs/instance.slint"),
            include_str!("../ui/dialogs/plan.slint"),
            include_str!("../ui/dialogs/simple.slint"),
            include_str!("main.rs"),
            include_str!("ui/mod.rs"),
            include_str!("ui/instances.rs"),
            include_str!("ui/library.rs"),
            include_str!("ui/market.rs"),
            include_str!("ui/settings.rs"),
            include_str!("ui/dialogs.rs"),
        ] {
            assert_eq!(spa_app::i18n::missing_keys(source), Vec::<String>::new());
        }
    }
}
