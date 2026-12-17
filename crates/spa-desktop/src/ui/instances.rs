//! The instance list and the heading of the selected instance (`InstancesState`).

use super::{new_model, open_external, set_rows};
use crate::{InstanceRow, InstancesState, MainWindow};
use slint::ComponentHandle;
use spa_app::{Controller, InstanceVm, LibraryVm};

pub fn init(ui: &MainWindow) {
    ui.global::<InstancesState>().set_rows(new_model::<InstanceRow>());
}

pub fn rows(ui: &MainWindow, items: Vec<InstanceVm>, selected: i32) {
    let state = ui.global::<InstancesState>();
    set_rows(
        state.get_rows(),
        items.into_iter().map(|i| InstanceRow { name: i.name.into(), detail: i.detail.into() }).collect(),
    );
    state.set_selected(selected);
}

/// The selected instance, or none.
pub fn current(ui: &MainWindow, library: Option<&LibraryVm>) {
    let state = ui.global::<InstancesState>();
    state.set_has_current(library.is_some());
    if let Some(library) = library {
        state.set_name(library.title.as_str().into());
        state.set_environment(library.environment.as_str().into());
        state.set_directory(library.directory.as_str().into());
    }
}

pub fn wire(ui: &MainWindow, c: &Controller) {
    on!(ui, c, InstancesState, on_select, |index| c.select_instance(index));
    on!(ui, c, InstancesState, on_create, || c.open_new_instance());
    on!(ui, c, InstancesState, on_edit, || c.open_edit_instance());
    on!(ui, c, InstancesState, on_unregister, || c.unregister_instance());
    on!(ui, c, InstancesState, on_open_folder, || {
        if let Some(directory) = c.server_directory() {
            open_external(&ui, directory);
        }
    });
}
