//! The installed-plugin table, its commands and its column layout (`LibraryState`).

use super::{new_model, set_rows};
use crate::{ColumnRow, LibraryState, MainWindow, PluginRow};
use slint::{ComponentHandle, Model};
use spa_app::columns::clamp_width;
use spa_app::i18n::{tr, trf};
use spa_app::{ColumnVm, Controller, LibraryVm};

pub fn init(ui: &MainWindow) {
    let state = ui.global::<LibraryState>();
    state.set_plugins(new_model::<PluginRow>());
    state.set_columns(new_model::<ColumnRow>());
}

pub fn show(ui: &MainWindow, vm: LibraryVm) {
    let state = ui.global::<LibraryState>();
    state.set_summary(vm.summary.into());
    state.set_empty(vm.empty);
    state.set_selected_count(vm.selected_count as i32);
    state.set_selected_text(trf("library.selected", &[&vm.selected_count]).into());
    state.set_update_count(vm.update_count as i32);
    let rows = vm
        .plugins
        .into_iter()
        .map(|p| PluginRow {
            file: p.file_name.into(),
            version: p.version.into(),
            source: p.source.into(),
            state: p.state.into(),
            update: p.update.into(),
            updated_at: p.updated_at.into(),
            checked_at: p.checked_at.into(),
            enabled: p.enabled,
            linked: p.linked,
            has_update: p.has_update,
            checked: p.checked,
        })
        .collect();
    set_rows(state.get_plugins(), rows);
}

pub fn columns(ui: &MainWindow, columns: Vec<ColumnVm>) {
    let rows = columns
        .into_iter()
        .map(|c| ColumnRow { id: c.id.into(), title: c.title.into(), visible: c.visible, width: c.width })
        .collect();
    set_rows(ui.global::<LibraryState>().get_columns(), rows);
    update_table_width(ui);
}

/// Row padding (24), checkbox (28) and its gap (10) plus every visible column.
fn update_table_width(ui: &MainWindow) {
    let state = ui.global::<LibraryState>();
    let columns: f32 = state.get_columns().iter().filter(|c| c.visible).map(|c| c.width).sum();
    state.set_table_width(62.0 + columns);
}

pub fn wire(ui: &MainWindow, c: &Controller) {
    on!(ui, c, LibraryState, on_filter_edited, |text| c.filter_library(&text));
    on!(ui, c, LibraryState, on_check, |file, checked| c.check_plugin(&file, checked));
    on!(ui, c, LibraryState, on_check_all, |checked| c.check_all(checked));
    on!(ui, c, LibraryState, on_refresh, || c.refresh_library());
    on!(ui, c, LibraryState, on_link, || c.link_plugins());
    on!(ui, c, LibraryState, on_check_updates, || c.check_updates());
    on!(ui, c, LibraryState, on_update, |all| c.update_plugins(all));
    on!(ui, c, LibraryState, on_toggle, || c.toggle_plugins());
    on!(ui, c, LibraryState, on_remove, || c.remove_plugins());
    on!(ui, c, LibraryState, on_import_jars, || {
        let files = rfd::FileDialog::new()
            .set_title(tr("library.import"))
            .add_filter(tr("file.jar"), &["jar", "disabled"])
            .pick_files();
        if let Some(files) = files {
            c.import_jars(files);
        }
    });
    on!(ui, c, LibraryState, on_export_as, |script| {
        let (key, filter, extension) = if script {
            ("library.export_script", "file.script", "sh")
        } else {
            ("library.export_zip", "file.zip", "zip")
        };
        let file = rfd::FileDialog::new()
            .set_title(tr(key))
            .add_filter(tr(filter), &[extension])
            .set_file_name(c.export_file_name(script))
            .save_file();
        if let Some(file) = file {
            c.export(file, script);
        }
    });
    // Dragging only changes the view; the controller validates and persists on release.
    on!(ui, c, LibraryState, on_column_drag, |index, width| {
        let model = ui.global::<LibraryState>().get_columns();
        if let Some(mut row) = model.row_data(index as usize) {
            row.width = clamp_width(&row.id, width);
            model.set_row_data(index as usize, row);
            update_table_width(&ui);
        }
    });
    on!(ui, c, LibraryState, on_column_resized, |index| {
        if let Some(row) = ui.global::<LibraryState>().get_columns().row_data(index as usize) {
            c.set_column_width(&row.id, row.width);
        }
    });
    on!(ui, c, LibraryState, on_column_visible, |id, visible| c.set_column_visible(&id, visible));
    on!(ui, c, LibraryState, on_columns_reset, || c.reset_columns());
}
