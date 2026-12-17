//! The dialogs drawn over the window: questions, the install plan and the instance form
//! (`Dialogs`, `InstanceDialogState`).

use super::{new_model, set_rows, strings};
use crate::{ChoiceRow, Dialogs, InstanceDialogState, MainWindow};
use slint::{ComponentHandle, Model, ModelRc, SharedString};
use spa_app::i18n::tr;
use spa_app::{CatalogVm, Choice, Controller, InstanceDialogVm, InstanceForm, PlanVm};

pub fn init(ui: &MainWindow) {
    let state = ui.global::<InstanceDialogState>();
    state.set_loaders(new_model::<SharedString>());
    state.set_versions(new_model::<SharedString>());
    state.set_extras(new_model::<ChoiceRow>());
}

pub fn confirm(ui: &MainWindow, text: String) {
    let dialogs = ui.global::<Dialogs>();
    dialogs.set_confirm_text(text.into());
    dialogs.set_kind("confirm".into());
}

pub fn plan(ui: &MainWindow, plan: PlanVm) {
    let dialogs = ui.global::<Dialogs>();
    dialogs.set_plan_summary(plan.summary.into());
    dialogs.set_plan_manual(plan.manual.into());
    dialogs.set_plan_needs_confirm(plan.needs_confirmation);
    dialogs.set_plan_accepted(false);
    dialogs.set_kind("plan".into());
}

pub fn instance(ui: &MainWindow, vm: InstanceDialogVm) {
    let state = ui.global::<InstanceDialogState>();
    state.set_editing(vm.editing);
    state.set_name(vm.name.into());
    state.set_directory(vm.directory.into());
    state.set_prerelease(vm.prerelease);
    set_rows(state.get_loaders(), Vec::new());
    set_rows(state.get_versions(), Vec::new());
    set_rows(state.get_extras(), Vec::new());
    state.set_loader_index(-1);
    state.set_version_index(-1);
    ui.global::<Dialogs>().set_kind("instance".into());
}

pub fn catalog(ui: &MainWindow, catalog: CatalogVm) {
    let state = ui.global::<InstanceDialogState>();
    state.set_status(catalog.status.into());
    state.set_loading(catalog.loading);
    state.set_failed(catalog.failed);
    if !catalog.loading {
        set_rows(state.get_loaders(), strings(catalog.loaders));
        set_rows(state.get_versions(), strings(catalog.versions));
        state.set_loader_index(catalog.loader_index);
        state.set_version_index(catalog.version_index);
        extras(ui, catalog.extras);
    }
}

pub fn extras(ui: &MainWindow, extras: Vec<Choice>) {
    let rows = extras.into_iter().map(|c| ChoiceRow { name: c.name.into(), checked: c.checked }).collect();
    set_rows(ui.global::<InstanceDialogState>().get_extras(), rows);
}

pub fn close_instance(ui: &MainWindow) {
    let dialogs = ui.global::<Dialogs>();
    if dialogs.get_kind() == "instance" {
        dialogs.set_kind("".into());
    }
}

pub fn wire(ui: &MainWindow, c: &Controller) {
    on!(ui, c, Dialogs, on_confirm_answer, |accepted| c.confirm(accepted));
    on!(ui, c, Dialogs, on_plan_install, || c.execute_plan());
    on!(ui, c, Dialogs, on_plan_cancel, || c.cancel_plan());
    on!(ui, c, Dialogs, on_url_submit, |text| {
        if !text.trim().is_empty() {
            c.add_by_url(&text);
        }
    });

    on!(ui, c, InstanceDialogState, on_browse, || {
        if let Some(folder) = rfd::FileDialog::new().set_title(tr("instance.directory")).pick_folder() {
            ui.global::<InstanceDialogState>().set_directory(folder.to_string_lossy().into_owned().into());
        }
    });
    on!(ui, c, InstanceDialogState, on_refresh, || c.refresh_catalog());
    on!(ui, c, InstanceDialogState, on_cancel, || c.cancel_instance_dialog());
    on!(ui, c, InstanceDialogState, on_loader_changed, |loader| c.loader_changed(&loader));
    on!(ui, c, InstanceDialogState, on_extra_toggled, |index, checked| {
        let model = ui.global::<InstanceDialogState>().get_extras();
        if let Some(mut row) = model.row_data(index as usize) {
            row.checked = checked;
            model.set_row_data(index as usize, row);
        }
    });
    on!(ui, c, InstanceDialogState, on_save, || {
        let state = ui.global::<InstanceDialogState>();
        let pick = |model: ModelRc<SharedString>, index: i32| {
            usize::try_from(index).ok().and_then(|i| model.row_data(i)).map(String::from).unwrap_or_default()
        };
        c.save_instance(InstanceForm {
            name: state.get_name().into(),
            directory: state.get_directory().into(),
            loader: pick(state.get_loaders(), state.get_loader_index()),
            version: pick(state.get_versions(), state.get_version_index()),
            extras: state.get_extras().iter().filter(|e| e.checked).map(|e| e.name.into()).collect(),
            prerelease: state.get_prerelease(),
        });
    });
}
