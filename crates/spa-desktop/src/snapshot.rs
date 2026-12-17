//! Offscreen UI probe: drives the real window and controller with Slint's software renderer and
//! writes PNG snapshots. Used for visual verification without a display session.

use crate::{
    CardRow, Dialogs, InstanceDialogState, InstancesState, LibraryState, MainWindow, MarketState, SettingsState, Shell,
};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{EventLoopProxy, Platform, PointerEventButton, WindowAdapter, WindowEvent};
use slint::{ComponentHandle, EventLoopError, Model, PlatformError, Rgb8Pixel};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type Queue = Arc<Mutex<VecDeque<Box<dyn FnOnce() + Send>>>>;

struct Proxy(Queue);

impl EventLoopProxy for Proxy {
    fn quit_event_loop(&self) -> Result<(), EventLoopError> {
        Ok(())
    }

    fn invoke_from_event_loop(&self, event: Box<dyn FnOnce() + Send>) -> Result<(), EventLoopError> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).push_back(event);
        Ok(())
    }
}

struct OffscreenPlatform {
    window: Rc<MinimalSoftwareWindow>,
    queue: Queue,
    start: Instant,
}

impl Platform for OffscreenPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, PlatformError> {
        Ok(self.window.clone())
    }

    fn new_event_loop_proxy(&self) -> Option<Box<dyn EventLoopProxy>> {
        Some(Box::new(Proxy(self.queue.clone())))
    }

    fn duration_since_start(&self) -> Duration {
        self.start.elapsed()
    }
}

pub struct Probe {
    window: Rc<MinimalSoftwareWindow>,
    queue: Queue,
    width: u32,
    height: u32,
    output: PathBuf,
}

/// Installs the offscreen platform; call before creating any Slint component.
pub fn install(output: &Path, width: u32, height: u32) -> Probe {
    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    window.set_size(slint::PhysicalSize::new(width, height));
    let queue: Queue = Arc::default();
    slint::platform::set_platform(Box::new(OffscreenPlatform {
        window: window.clone(),
        queue: queue.clone(),
        start: Instant::now(),
    }))
    .expect("platform not yet initialized");
    std::fs::create_dir_all(output).expect("snapshot directory");
    Probe { window, queue, width, height, output: output.to_path_buf() }
}

impl Probe {
    fn pump(&self) {
        loop {
            let next = self.queue.lock().unwrap_or_else(|e| e.into_inner()).pop_front();
            match next {
                Some(task) => task(),
                None => break,
            }
        }
        slint::platform::update_timers_and_animations();
    }

    /// Processes events until `done` holds or the timeout passes.
    pub fn wait(&self, ui: &MainWindow, timeout: Duration, done: impl Fn(&MainWindow) -> bool) -> bool {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            self.pump();
            if done(ui) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        false
    }

    pub fn settle(&self, ui: &MainWindow, duration: Duration) {
        self.wait(ui, duration, |_| false);
    }

    pub fn capture(&self, name: &str) {
        self.pump();
        self.window.request_redraw();
        let mut buffer = vec![Rgb8Pixel::default(); (self.width * self.height) as usize];
        self.window.draw_if_needed(|renderer| {
            renderer.render(&mut buffer, self.width as usize);
        });
        let bytes: Vec<u8> = buffer.iter().flat_map(|p| [p.r, p.g, p.b]).collect();
        let path = self.output.join(format!("{name}.png"));
        image::RgbImage::from_raw(self.width, self.height, bytes)
            .expect("buffer size")
            .save(&path)
            .expect("write snapshot");
        println!("snapshot {}", path.display());
    }
}

fn loaded_artwork(ui: &MainWindow) -> usize {
    let cards = ui.global::<MarketState>().get_cards();
    (0..cards.row_count()).filter_map(|i| cards.row_data(i)).filter(|c: &CardRow| c.loaded).count()
}

fn busy(ui: &MainWindow) -> bool {
    ui.global::<Shell>().get_busy()
}

fn status(ui: &MainWindow) -> String {
    ui.global::<Shell>().get_status().into()
}

fn cards(ui: &MainWindow) -> usize {
    ui.global::<MarketState>().get_cards().row_count()
}

fn plugins(ui: &MainWindow) -> usize {
    ui.global::<LibraryState>().get_plugins().row_count()
}

fn view(ui: &MainWindow, view: i32) {
    ui.global::<Shell>().invoke_view_chosen(view);
}

/// Scripted walkthrough using live provider APIs in an isolated data directory.
pub fn run(probe: &Probe, ui: &MainWindow) {
    let long = Duration::from_secs(30);
    let brief = Duration::from_millis(300);
    let (instances, library, market) =
        (ui.global::<InstancesState>(), ui.global::<LibraryState>(), ui.global::<MarketState>());
    let (dialogs, form, settings) =
        (ui.global::<Dialogs>(), ui.global::<InstanceDialogState>(), ui.global::<SettingsState>());
    ui.show().expect("show window");
    probe.settle(ui, brief);
    probe.capture("01-empty");

    instances.invoke_create();
    let catalog = probe.wait(ui, long, |ui| {
        let form = ui.global::<InstanceDialogState>();
        !form.get_loading() && form.get_loaders().row_count() > 0
    });
    println!("catalog loaded: {catalog}");
    form.set_name("Survival 生存".into());
    probe.capture("02-instance-dialog");
    form.invoke_save();
    probe.wait(ui, long, |ui| ui.global::<InstancesState>().get_has_current());
    probe.settle(ui, Duration::from_millis(500));
    probe.capture("03-library");

    view(ui, 1);
    let loaded = probe.wait(ui, long, |ui| cards(ui) > 0);
    println!("modrinth cards: {} ({loaded})", cards(ui));
    probe.wait(ui, Duration::from_secs(15), |ui| loaded_artwork(ui) >= 5);
    market.set_selected_card(0);
    market.invoke_select_card(0);
    probe.wait(ui, long, |ui| ui.global::<MarketState>().get_releases_state() >= 2);
    probe.settle(ui, Duration::from_secs(1));
    println!("releases: {} state {}", market.get_releases().row_count(), market.get_releases_state());
    probe.capture("04-discover-modrinth");

    market.set_source_index(1);
    market.invoke_set_source(1);
    probe.wait(ui, long, |ui| cards(ui) > 0);
    probe.wait(ui, Duration::from_secs(15), |ui| loaded_artwork(ui) >= 5);
    market.set_selected_card(0);
    market.invoke_select_card(0);
    probe.wait(ui, long, |ui| ui.global::<MarketState>().get_releases_state() >= 2);
    probe.settle(ui, Duration::from_secs(1));
    println!("hangar cards: {} releases {}", cards(ui), market.get_releases().row_count());
    probe.capture("05-discover-hangar");

    let before = cards(ui);
    market.invoke_load_more();
    let more = probe.wait(ui, long, |ui| cards(ui) > before);
    println!("load more: {before} -> {} ({more})", cards(ui));

    dialogs.set_url_text("".into());
    dialogs.set_kind("url".into());
    probe.settle(ui, brief);
    probe.capture("05b-url-dialog");
    dialogs.set_kind("".into());

    if market.get_selected_release() >= 0 {
        market.invoke_review(market.get_selected_release(), false);
        probe.wait(ui, long, |ui| ui.global::<Dialogs>().get_kind() == "plan");
        probe.capture("06-plan");
        // Real install into the isolated data directory, then an update check.
        dialogs.set_kind("".into());
        dialogs.invoke_plan_install();
        let installed = probe.wait(ui, Duration::from_secs(120), |ui| !busy(ui) && plugins(ui) > 0);
        println!("installed plugins: {} ({installed}) status: {}", plugins(ui), status(ui));
        view(ui, 0);
        library.invoke_check_updates();
        probe.settle(ui, brief);
        probe.wait(ui, long, |ui| !busy(ui));
        println!("update check: {}", status(ui));
        probe.capture("06b-library-installed");
        // Checking a row replaces the summary with the commands for the checked plugins.
        if let Some(first) = library.get_plugins().row_data(0) {
            library.invoke_check(first.file.clone(), true);
            probe.settle(ui, brief);
            println!("selected plugins: {}", library.get_selected_count());
            probe.capture("06c-library-selection");
            library.invoke_remove();
            probe.wait(ui, long, |ui| ui.global::<Dialogs>().get_kind() == "confirm");
            probe.capture("06d-confirm");
            dialogs.set_kind("".into());
            dialogs.invoke_confirm_answer(false);
            library.invoke_check_all(false);
        }
        // Real pointer input: a click outside an open menu closes it.
        let window = ui.window();
        let click = |x: f32, y: f32| {
            let position = slint::LogicalPosition::new(x, y);
            window.dispatch_event(WindowEvent::PointerMoved { position });
            window.dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left });
            window.dispatch_event(WindowEvent::PointerReleased { position, button: PointerEventButton::Left });
        };
        for (menu, name) in [(1, "06e-local-menu"), (2, "06f-export-menu")] {
            library.set_menu_x(1320.0);
            library.set_menu_y(180.0);
            library.set_menu(menu);
            probe.settle(ui, brief);
            probe.capture(name);
            click(500.0, 700.0);
            probe.settle(ui, brief);
            println!("menu {menu} closed by outside click: {}", library.get_menu() == 0);
        }
        // A hidden column and a drag-resized one, then wider than the view: the table scrolls
        // sideways instead of clipping.
        library.invoke_column_visible("source".into(), false);
        library.invoke_column_drag(0, 320.0);
        library.invoke_column_resized(0);
        probe.settle(ui, Duration::from_millis(500));
        probe.capture("06g-library-columns");
        library.invoke_column_drag(0, 800.0);
        probe.settle(ui, brief);
        probe.capture("06h-library-wide");
        library.invoke_columns_reset();
        probe.settle(ui, brief);
    }

    view(ui, 2);
    probe.wait(ui, long, |ui| !ui.global::<SettingsState>().get_usage().is_empty());
    probe.settle(ui, brief);
    probe.capture("07-settings-appearance");
    for page in ["columns", "images", "storage", "providers", "about"] {
        settings.set_page(page.into());
        probe.settle(ui, brief);
        probe.capture(&format!("07-settings-{page}"));
    }
    // Changes are saved as they are made: dark with the violet accent, in English.
    settings.set_page("appearance".into());
    settings.set_theme_index(2);
    settings.set_accent_index(2);
    settings.set_language_index(1);
    settings.invoke_save();
    probe.settle(ui, Duration::from_secs(2));
    probe.capture("08-settings-dark-english");
    view(ui, 1);
    probe.settle(ui, Duration::from_secs(2));
    probe.capture("08-discover-dark-english");
    view(ui, 0);
    probe.settle(ui, Duration::from_millis(500));
    probe.capture("09-library-dark-english");
    instances.invoke_edit();
    probe.wait(ui, long, |ui| {
        let form = ui.global::<InstanceDialogState>();
        !form.get_loading() && form.get_loaders().row_count() > 0
    });
    probe.capture("10-instance-edit-dark");
}
