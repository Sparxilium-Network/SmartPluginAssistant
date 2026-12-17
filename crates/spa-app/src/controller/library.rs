//! The installed-plugin table of the selected instance: scanning, selection, file operations,
//! update checks, exports and the column layout.

use super::format::{date_time, export_file_name, failures_text};
use super::{Controller, Inner, Pending};
use crate::columns::{self, ColumnSetting};
use crate::i18n::{tr, trf};
use crate::settings::AppSettings;
use crate::vm::*;
use spa_core::inventory::InstalledPlugin;
use spa_core::manager::Update;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

impl Inner {
    pub(super) fn emit_library(&self) {
        let state = self.lock();
        let Some(instance) = state.instance() else {
            drop(state);
            return self.emit(UiEvent::Library(None));
        };
        let filter = state.filter.to_lowercase();
        let plugins = state
            .plugins
            .iter()
            .filter(|p| {
                filter.is_empty()
                    || p.file_name.to_lowercase().contains(&filter)
                    || p.version.to_lowercase().contains(&filter)
            })
            .map(|p| {
                let update = state.updates.get(&p.file_name);
                PluginVm {
                    file_name: p.file_name.clone(),
                    version: if p.version.is_empty() { tr("update.none") } else { p.version.clone() },
                    source: p
                        .provider_id
                        .as_deref()
                        .map(|id| self.provider_name(id))
                        .unwrap_or_else(|| tr("source.local")),
                    state: tr(if p.enabled { "state.enabled" } else { "state.disabled" }),
                    update: update
                        .map(|u| trf("update.available", &[&u.release.version]))
                        .unwrap_or_else(|| tr("update.none")),
                    updated_at: date_time(p.updated_at),
                    checked_at: date_time(p.checked_at),
                    enabled: p.enabled,
                    linked: p.linked(),
                    has_update: update.is_some(),
                    checked: state.checked.contains(&p.file_name),
                }
            })
            .collect();
        let linked = state.plugins.iter().filter(|p| p.linked()).count();
        let vm = LibraryVm {
            title: instance.name.clone(),
            environment: trf("app.environment", &[&instance.target.loader, &instance.target.minecraft_version]),
            directory: instance.directory.clone(),
            summary: trf("app.inventory_count", &[&state.plugins.len(), &linked]),
            update_count: state.updates.len(),
            plugins,
            empty: state.plugins.is_empty(),
            selected_count: state.checked.len(),
        };
        drop(state);
        self.emit(UiEvent::Library(Some(vm)));
    }

    pub(super) fn emit_columns(&self) {
        let columns = self.settings.lock().unwrap_or_else(|e| e.into_inner()).library_columns.clone();
        self.emit(UiEvent::Columns(
            columns
                .into_iter()
                .map(|c| ColumnVm {
                    title: tr(&format!("column.{}", c.id)),
                    id: c.id,
                    visible: c.visible,
                    width: c.width,
                })
                .collect(),
        ));
    }

    /// Applies a layout change, persists it and re-emits the normalized result. A rejected
    /// change (such as hiding the last column) re-emits the current layout so the view reverts.
    pub(super) fn change_columns(&self, change: impl FnOnce(&mut Vec<ColumnSetting>)) {
        {
            let mut settings = self.settings.lock().unwrap_or_else(|e| e.into_inner());
            let mut next = settings.library_columns.clone();
            change(&mut next);
            let next = columns::normalize(next);
            if next != settings.library_columns {
                let candidate = AppSettings { library_columns: next, ..settings.clone() };
                match candidate.save(&self.ctx.db) {
                    Ok(()) => *settings = candidate,
                    Err(e) => log::error!("Cannot save column layout: {e}"),
                }
            }
        }
        self.emit_columns();
    }

    pub(super) fn set_plugins(&self, plugins: Vec<InstalledPlugin>, clear_updates: bool) {
        let mut state = self.lock();
        let names: HashSet<_> = plugins.iter().map(|p| p.file_name.clone()).collect();
        state.checked.retain(|n| names.contains(n));
        if clear_updates {
            state.updates.clear();
        }
        state.plugins = plugins;
        drop(state);
        self.emit_library();
    }

    pub(super) fn scan_library(self: &Arc<Self>) {
        let Some(instance) = self.lock().instance() else { return };
        let inner = self.clone();
        std::thread::spawn(move || match inner.ctx.inventory.scan(&instance) {
            Ok(plugins) if inner.lock().selected == Some(instance.id) => inner.set_plugins(plugins, false),
            Ok(_) => {}
            Err(e) => inner.fail(e),
        });
    }

    pub(super) fn selection(&self) -> Vec<InstalledPlugin> {
        let state = self.lock();
        state.plugins.iter().filter(|p| state.checked.contains(&p.file_name)).cloned().collect()
    }
}

impl Controller {
    pub fn refresh_library(&self) {
        self.inner.scan_library();
    }

    pub fn filter_library(&self, text: &str) {
        self.inner.lock().filter = text.trim().to_string();
        self.inner.emit_library();
    }

    pub fn check_plugin(&self, file_name: &str, checked: bool) {
        {
            let mut state = self.inner.lock();
            if checked {
                state.checked.insert(file_name.to_string());
            } else {
                state.checked.remove(file_name);
            }
        }
        self.inner.emit_library();
    }

    pub fn check_all(&self, checked: bool) {
        {
            let mut state = self.inner.lock();
            let filter = state.filter.to_lowercase();
            let visible: Vec<String> = state
                .plugins
                .iter()
                .filter(|p| filter.is_empty() || p.file_name.to_lowercase().contains(&filter))
                .map(|p| p.file_name.clone())
                .collect();
            for name in visible {
                if checked {
                    state.checked.insert(name);
                } else {
                    state.checked.remove(&name);
                }
            }
        }
        self.inner.emit_library();
    }

    pub fn import_jars(&self, sources: Vec<PathBuf>) {
        if sources.is_empty() {
            return;
        }
        self.inner.mutate(
            move |inner, instance| {
                let mut failures = Vec::new();
                let mut count = 0;
                for source in &sources {
                    match inner.ctx.files.import_jar(instance, source) {
                        Ok(_) => count += 1,
                        Err(e) => {
                            log::error!("Import failed for {}: {e}", source.display());
                            let name = source.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                            failures.push(format!("{name}: {e}"));
                        }
                    }
                }
                Ok((count, failures))
            },
            |inner, (count, failures)| {
                inner.emit(UiEvent::Status(trf("library.import_result", &[&count, &failures.len()])));
                inner.report_failures(failures);
            },
        );
    }

    pub fn link_plugins(&self) {
        self.inner.mutate(
            |inner, instance| inner.ctx.plugins.link_unlinked(instance),
            |inner, report| {
                inner.emit(UiEvent::Status(trf("library.link_result", &[&report.linked, &report.failures.len()])));
                inner.report_failures(failures_text(&report.failures));
            },
        );
    }

    pub fn check_updates(&self) {
        let Some(instance) = self.inner.lock().instance() else { return };
        self.inner.run(
            move |inner| Ok((instance.id, inner.ctx.plugins.check_updates(&instance)?)),
            |inner, (id, report)| {
                {
                    let mut state = inner.lock();
                    if state.selected != Some(id) {
                        return;
                    }
                    state.updates = report.updates.iter().map(|u| (u.installed.file_name.clone(), u.clone())).collect();
                    let names: HashSet<_> = report.plugins.iter().map(|p| p.file_name.clone()).collect();
                    state.checked.retain(|n| names.contains(n));
                    state.plugins = report.plugins.clone();
                }
                inner.emit_library();
                inner.emit(UiEvent::Status(trf(
                    "library.update_result",
                    &[&report.checked, &report.updates.len(), &report.failures.len()],
                )));
                inner.report_failures(failures_text(&report.failures));
            },
        );
    }

    pub fn update_plugins(&self, all: bool) {
        let chosen: Vec<Update> = {
            let state = self.inner.lock();
            if all {
                state.updates.values().cloned().collect()
            } else {
                state.checked.iter().filter_map(|name| state.updates.get(name).cloned()).collect()
            }
        };
        if chosen.is_empty() {
            return self.inner.message(tr("library.no_updates"));
        }
        let count = chosen.len();
        self.inner.lock().pending = Some(Pending::Update(chosen));
        self.inner.emit(UiEvent::Confirm(trf("plan.update_confirm", &[&count])));
    }

    pub fn toggle_plugins(&self) {
        let chosen = self.inner.selection();
        if chosen.is_empty() {
            return self.inner.message(tr("library.select_first"));
        }
        self.inner.mutate(
            move |inner, instance| {
                for plugin in &chosen {
                    inner.ctx.files.toggle(instance, plugin)?;
                }
                Ok(())
            },
            |_, ()| {},
        );
    }

    pub fn remove_plugins(&self) {
        let chosen = self.inner.selection();
        if chosen.is_empty() {
            return self.inner.message(tr("library.select_first"));
        }
        let count = chosen.len();
        self.inner.lock().pending = Some(Pending::Remove(chosen));
        self.inner.emit(UiEvent::Confirm(trf("library.remove_confirm", &[&count])));
    }

    /// Suggested file name for an export of the selected instance.
    pub fn export_file_name(&self, script: bool) -> String {
        let name = self.inner.lock().instance().map(|i| i.name).unwrap_or_default();
        export_file_name(&name, script)
    }

    pub fn export(&self, destination: PathBuf, script: bool) {
        let Some(instance) = self.inner.lock().instance() else { return };
        self.inner.run(
            move |inner| {
                if script {
                    inner.ctx.exports.script(&instance, &destination)?;
                } else {
                    inner.ctx.exports.zip(&instance, &destination)?;
                }
                Ok(destination)
            },
            |inner, destination| inner.message(trf("library.export_done", &[&destination.display()])),
        );
    }

    /// Hiding the last visible column is refused.
    pub fn set_column_visible(&self, id: &str, visible: bool) {
        self.inner.change_columns(|columns| {
            let others_visible = columns.iter().any(|c| c.id != id && c.visible);
            if let Some(column) = columns.iter_mut().find(|c| c.id == id) {
                if visible || others_visible {
                    column.visible = visible;
                }
            }
        });
    }

    /// Persists a width once a drag finishes.
    pub fn set_column_width(&self, id: &str, width: f32) {
        self.inner.change_columns(|columns| {
            if let Some(column) = columns.iter_mut().find(|c| c.id == id) {
                column.width = columns::clamp_width(id, width);
            }
        });
    }

    pub fn reset_columns(&self) {
        self.inner.change_columns(|columns| *columns = columns::defaults());
    }
}
