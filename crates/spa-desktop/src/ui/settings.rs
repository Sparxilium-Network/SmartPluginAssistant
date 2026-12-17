//! The settings view (`SettingsState`). Changes are saved as they are made.

use super::{open_external, position};
use crate::{MainWindow, ProviderRow, SettingsState};
use slint::{ComponentHandle, ModelRc, VecModel};
use spa_app::settings::{ACCENTS, IMAGE_CACHE_MB, LANGUAGES, THEMES};
use spa_app::{Controller, SettingsVm};

pub fn show(ui: &MainWindow, vm: SettingsVm) {
    let state = ui.global::<SettingsState>();
    state.set_theme_index(position(&THEMES, &vm.theme));
    state.set_accent_index(position(&ACCENTS, &vm.accent));
    state.set_language_index(position(&LANGUAGES, &vm.language));
    state.set_images(vm.images_enabled);
    state.set_cache_mb(vm.cache_mb as i32);
}

pub fn cache_usage(ui: &MainWindow, text: String) {
    ui.global::<SettingsState>().set_usage(text.into());
}

pub fn storage(ui: &MainWindow, text: String) {
    ui.global::<SettingsState>().set_storage(text.into());
}

fn pick(values: &[&str], index: i32) -> String {
    values[usize::try_from(index).unwrap_or(0).min(values.len() - 1)].to_string()
}

pub fn wire(ui: &MainWindow, c: &Controller) {
    let state = ui.global::<SettingsState>();
    state.set_cache_mb_min(*IMAGE_CACHE_MB.start() as i32);
    state.set_cache_mb_max(*IMAGE_CACHE_MB.end() as i32);
    let providers: Vec<ProviderRow> = c
        .providers()
        .into_iter()
        .map(|p| ProviderRow { name: p.name.into(), id: p.id.into(), homepage: p.homepage.into() })
        .collect();
    state.set_providers(ModelRc::new(VecModel::from(providers)));
    let about = Controller::about();
    state.set_about_version(about.version.into());
    state.set_about_license(about.license.into());
    state.set_about_repository(about.repository.into());

    on!(ui, c, SettingsState, on_save, || {
        let state = ui.global::<SettingsState>();
        c.save_settings(SettingsVm {
            theme: pick(&THEMES, state.get_theme_index()),
            accent: pick(&ACCENTS, state.get_accent_index()),
            language: pick(&LANGUAGES, state.get_language_index()),
            images_enabled: state.get_images(),
            cache_mb: u32::try_from(state.get_cache_mb()).unwrap_or(0),
        });
    });
    on!(ui, c, SettingsState, on_clear_cache, || c.clear_image_cache());
    on!(ui, c, SettingsState, on_open_data, || open_external(&ui, c.data_dir()));
    // Only the provider home pages and the repository shown on the settings pages are opened.
    on!(ui, c, SettingsState, on_open_link, |url| {
        let url = url.to_string();
        let known = c.providers().iter().any(|p| p.homepage == url) || url == Controller::about().repository;
        if known && url.starts_with("https://") {
            open_external(&ui, &url);
        }
    });
}
