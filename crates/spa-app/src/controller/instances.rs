//! Server instances and the create / edit dialog with its environment catalog.

use super::{Controller, Dialog, Inner, Pending};
use crate::choices;
use crate::i18n::{tr, trf};
use crate::vm::*;
use spa_api::TargetEnvironment;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use uuid::Uuid;

impl Inner {
    pub(super) fn emit_instances(&self) {
        let state = self.lock();
        let items = state
            .instances
            .iter()
            .map(|i| InstanceVm {
                id: i.id.to_string(),
                name: i.name.clone(),
                detail: trf("app.environment", &[&i.target.loader, &i.target.minecraft_version]),
            })
            .collect();
        let selected = state.selected.and_then(|id| state.instances.iter().position(|i| i.id == id));
        self.emit(UiEvent::Instances { items, selected: selected.map_or(-1, |i| i as i32) });
    }

    pub(super) fn reload_instances(self: &Arc<Self>, select: Option<Uuid>) {
        let changed = {
            let mut state = self.lock();
            state.instances = self.ctx.instances.all();
            let previous = state.selected;
            let wanted = select.or(previous).filter(|id| state.instances.iter().any(|i| i.id == *id));
            state.selected = wanted.or_else(|| state.instances.first().map(|i| i.id));
            state.selected != previous
        };
        self.emit_instances();
        self.instance_changed(changed);
    }

    /// Re-scans the library and resets discovery for a different target.
    pub(super) fn instance_changed(self: &Arc<Self>, reset: bool) {
        {
            let mut state = self.lock();
            state.plugins.clear();
            state.updates.clear();
            state.checked.clear();
            state.filter.clear();
        }
        self.emit_library();
        self.scan_library();
        if reset {
            self.reset_feed();
        }
    }

    pub(super) fn catalog_vm(&self, result: spa_core::Result<spa_core::environment::EnvironmentResult>) -> CatalogVm {
        let mut state = self.lock();
        let Some(dialog) = state.dialog.as_mut() else {
            return CatalogVm {
                status: String::new(),
                loading: false,
                failed: true,
                loaders: vec![],
                versions: vec![],
                loader_index: -1,
                version_index: -1,
                extras: vec![],
            };
        };
        match result {
            Ok(result) => {
                let saved = dialog.saved.clone();
                let loaders = choices::loaders(&result.catalog, saved.as_ref());
                let versions = choices::versions(&result.catalog, saved.as_ref());
                let loader =
                    saved.as_ref().map(|s| s.loader.clone()).unwrap_or_else(|| choices::preferred_loader(&loaders));
                let version =
                    saved.as_ref().map(|s| s.minecraft_version.clone()).unwrap_or_else(|| versions[0].clone());
                let checked = match &saved {
                    Some(saved) => saved.extra_loaders.clone(),
                    None => choices::defaults(&loader, &loaders),
                };
                let (l, v) = (result.catalog.loaders.len(), result.catalog.game_versions.len());
                let key = if result.stale {
                    "instance.catalog_stale"
                } else if result.cached {
                    "instance.catalog_cached"
                } else {
                    "instance.catalog_ready"
                };
                dialog.catalog = Some(result.catalog);
                CatalogVm {
                    status: trf(key, &[&l, &v]),
                    loading: false,
                    failed: false,
                    loader_index: loaders.iter().position(|x| *x == loader).map_or(0, |i| i as i32),
                    version_index: versions.iter().position(|x| *x == version).map_or(0, |i| i as i32),
                    extras: Self::extras(&loaders, &loader, &checked),
                    loaders,
                    versions,
                }
            }
            Err(e) => {
                log::warn!("Environment catalog unavailable: {e}");
                CatalogVm {
                    status: format!("{}\n{e}", tr("instance.catalog_failed")),
                    loading: false,
                    failed: true,
                    loaders: vec![],
                    versions: vec![],
                    loader_index: -1,
                    version_index: -1,
                    extras: vec![],
                }
            }
        }
    }

    pub(super) fn extras(loaders: &[String], loader: &str, checked: &[String]) -> Vec<Choice> {
        loaders
            .iter()
            .filter(|l| *l != loader)
            .map(|l| Choice { name: l.clone(), checked: checked.contains(l) })
            .collect()
    }

    pub(super) fn load_catalog(self: &Arc<Self>, force: bool) {
        let session = {
            let mut state = self.lock();
            state.catalog_session += 1;
            state.catalog_session
        };
        self.emit(UiEvent::Catalog(CatalogVm {
            status: tr("instance.catalog_loading"),
            loading: true,
            failed: false,
            loaders: vec![],
            versions: vec![],
            loader_index: -1,
            version_index: -1,
            extras: vec![],
        }));
        let inner = self.clone();
        std::thread::spawn(move || {
            let result = inner.ctx.environments.load(force);
            let current = {
                let state = inner.lock();
                state.catalog_session == session && state.dialog.is_some()
            };
            if current {
                let vm = inner.catalog_vm(result);
                inner.emit(UiEvent::Catalog(vm));
            }
        });
    }
}

impl Controller {
    pub fn select_instance(&self, index: i32) {
        let changed = {
            let mut state = self.inner.lock();
            let Some(id) = usize::try_from(index).ok().and_then(|i| state.instances.get(i)).map(|i| i.id) else {
                return;
            };
            let changed = state.selected != Some(id);
            state.selected = Some(id);
            changed
        };
        if changed {
            self.inner.emit_instances();
            self.inner.instance_changed(true);
        }
    }

    pub fn server_directory(&self) -> Option<PathBuf> {
        self.inner.lock().instance().map(|i| i.server_directory())
    }

    pub fn open_new_instance(&self) {
        self.inner.lock().dialog = Some(Dialog { editing: None, saved: None, catalog: None });
        self.inner.emit(UiEvent::InstanceDialog(InstanceDialogVm {
            editing: false,
            name: String::new(),
            directory: String::new(),
            prerelease: false,
        }));
        self.inner.load_catalog(false);
    }

    pub fn open_edit_instance(&self) {
        let Some(instance) = self.inner.lock().instance() else { return };
        self.inner.lock().dialog =
            Some(Dialog { editing: Some(instance.id), saved: Some(instance.target.clone()), catalog: None });
        self.inner.emit(UiEvent::InstanceDialog(InstanceDialogVm {
            editing: true,
            name: instance.name.clone(),
            directory: instance.directory.clone(),
            prerelease: instance.target.allow_prereleases,
        }));
        self.inner.load_catalog(false);
    }

    pub fn refresh_catalog(&self) {
        self.inner.load_catalog(true);
    }

    /// Compatible-loader checkboxes for a newly chosen server software.
    pub fn loader_changed(&self, loader: &str) {
        let state = self.inner.lock();
        let Some(catalog) = state.dialog.as_ref().and_then(|d| d.catalog.clone()) else { return };
        let saved = state.dialog.as_ref().and_then(|d| d.saved.clone());
        drop(state);
        let loaders = choices::loaders(&catalog, saved.as_ref());
        let defaults = choices::defaults(loader, &loaders);
        self.inner.emit(UiEvent::Extras(Inner::extras(&loaders, loader, &defaults)));
    }

    pub fn cancel_instance_dialog(&self) {
        let mut state = self.inner.lock();
        state.dialog = None;
        state.catalog_session += 1;
    }

    pub fn save_instance(&self, form: InstanceForm) {
        let editing = match self.inner.lock().dialog.as_ref() {
            Some(dialog) => dialog.editing,
            None => return,
        };
        if form.loader.is_empty() || form.version.is_empty() {
            return self.inner.message(tr("instance.catalog_required"));
        }
        let target = match TargetEnvironment::new(&form.loader, &form.version, form.extras.clone(), form.prerelease) {
            Ok(target) => target,
            Err(e) => return self.inner.fail(e),
        };
        self.inner.run(
            move |inner| match editing {
                Some(id) => {
                    let Some(mut instance) = inner.ctx.instances.get(id) else {
                        return spa_core::fail("Instance not found");
                    };
                    instance.name = spa_core::instance::validate_name(&form.name)?;
                    instance.target = target;
                    inner.ctx.instances.update(instance)?;
                    Ok(id)
                }
                None => {
                    let directory = form.directory.trim();
                    let custom = (!directory.is_empty()).then(|| Path::new(directory));
                    Ok(inner.ctx.instances.create(&form.name, custom, target)?.id)
                }
            },
            |inner, id| {
                inner.lock().dialog = None;
                inner.emit(UiEvent::CloseInstanceDialog);
                inner.emit(UiEvent::Status(tr("instance.saved")));
                // An edited target changes compatibility, so always rescan and reset discovery.
                inner.lock().selected = None;
                inner.reload_instances(Some(id));
            },
        );
    }

    pub fn unregister_instance(&self) {
        let Some(instance) = self.inner.lock().instance() else { return };
        self.inner.lock().pending = Some(Pending::Unregister(instance.id));
        self.inner.emit(UiEvent::Confirm(trf("instances.remove_confirm", &[&instance.name])));
    }
}
