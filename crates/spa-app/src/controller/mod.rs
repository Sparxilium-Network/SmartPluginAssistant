//! Presenter owning application state. UI actions return immediately; work runs on background
//! threads and results arrive as `UiEvent`s. Workspace mutations are serialized by a busy flag;
//! discovery and release inspection use session tokens so stale completions are ignored.
//!
//! Each area of the application has its own module adding methods to [`Controller`]: instances,
//! the installed-plugin library, discovery, install plans and preferences.

mod format;
mod instances;
mod library;
mod market;
mod plan;
mod preferences;

use crate::artwork::MemoryCache;
use crate::context::AppContext;
use crate::feed::ProjectFeed;
use crate::i18n::{self, tr, trf};
use crate::settings::AppSettings;
use crate::vm::*;
use spa_api::{EnvironmentCatalog, Project, Release, TargetEnvironment};
use spa_core::instance::ServerInstance;
use spa_core::inventory::InstalledPlugin;
use spa_core::manager::{InstallPlan, Update};
use std::collections::{HashMap, HashSet};
use std::fmt::Display;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use uuid::Uuid;

#[derive(Default)]
struct Market {
    active: bool,
    source: usize,
    query: String,
    feed: Option<ProjectFeed>,
    session: u64,
    loading: bool,
    failed: bool,
    projects: Vec<Project>,
    selected: Option<Project>,
    releases: Vec<Release>,
    release_session: u64,
}

struct Dialog {
    editing: Option<Uuid>,
    saved: Option<TargetEnvironment>,
    catalog: Option<EnvironmentCatalog>,
}

enum Pending {
    Unregister(Uuid),
    Remove(Vec<InstalledPlugin>),
    Update(Vec<Update>),
}

#[derive(Default)]
struct State {
    instances: Vec<ServerInstance>,
    selected: Option<Uuid>,
    plugins: Vec<InstalledPlugin>,
    updates: HashMap<String, Update>,
    filter: String,
    checked: HashSet<String>,
    busy: bool,
    market: Market,
    plan: Option<(Uuid, InstallPlan)>,
    pending: Option<Pending>,
    dialog: Option<Dialog>,
    catalog_session: u64,
}

impl State {
    fn instance(&self) -> Option<ServerInstance> {
        self.selected.and_then(|id| self.instances.iter().find(|i| i.id == id).cloned())
    }
}

struct Inner {
    ctx: AppContext,
    sink: Sink,
    state: Mutex<State>,
    memory: MemoryCache,
    settings: Mutex<AppSettings>,
}

#[derive(Clone)]
pub struct Controller {
    inner: Arc<Inner>,
}

impl Inner {
    pub(super) fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(super) fn emit(&self, event: UiEvent) {
        (self.sink)(event);
    }

    pub(super) fn message(&self, text: String) {
        self.emit(UiEvent::Message { title: tr("app.title"), text, error: false });
    }

    pub(super) fn fail(&self, error: impl Display) {
        log::error!("Operation failed: {error}");
        self.emit(UiEvent::Status(tr("app.failed")));
        self.emit(UiEvent::Message { title: tr("app.failed"), text: trf("app.error_detail", &[&error]), error: true });
    }

    pub(super) fn report_failures(&self, failures: Vec<String>) {
        if !failures.is_empty() {
            self.emit(UiEvent::Message {
                title: tr("app.failed"),
                text: trf("library.failures", &[&failures.join("\n")]),
                error: true,
            });
        }
    }

    pub(super) fn provider_name(&self, id: &str) -> String {
        self.ctx.providers.require(id).map(|p| p.info().name).unwrap_or_else(|_| id.to_string())
    }

    pub(super) fn images_enabled(&self) -> bool {
        self.settings.lock().unwrap_or_else(|e| e.into_inner()).images_enabled
    }

    /// Runs one workspace mutation at a time; the busy flag disables mutating controls.
    pub(super) fn run<T: Send + 'static>(
        self: &Arc<Self>,
        work: impl FnOnce(&Inner) -> spa_core::Result<T> + Send + 'static,
        done: impl FnOnce(&Arc<Inner>, T) + Send + 'static,
    ) {
        {
            let mut state = self.lock();
            if state.busy {
                return;
            }
            state.busy = true;
        }
        self.emit(UiEvent::Busy(true));
        self.emit(UiEvent::Status(tr("app.working")));
        let inner = self.clone();
        std::thread::spawn(move || {
            let result = work(&inner);
            inner.lock().busy = false;
            inner.emit(UiEvent::Busy(false));
            match result {
                Ok(value) => {
                    inner.emit(UiEvent::Status(tr("app.done")));
                    done(&inner, value);
                }
                Err(e) => {
                    inner.fail(e);
                    inner.scan_library();
                }
            }
        });
    }

    /// A mutation on the selected instance followed by a rescan.
    pub(super) fn mutate<T: Send + 'static>(
        self: &Arc<Self>,
        work: impl FnOnce(&Inner, &ServerInstance) -> spa_core::Result<T> + Send + 'static,
        done: impl FnOnce(&Arc<Inner>, T) + Send + 'static,
    ) {
        let Some(instance) = self.lock().instance() else { return };
        self.run(
            move |inner| {
                let value = work(inner, &instance)?;
                Ok((value, inner.ctx.inventory.scan(&instance)?, instance.id))
            },
            |inner, (value, plugins, id)| {
                if inner.lock().selected == Some(id) {
                    inner.set_plugins(plugins, true);
                }
                done(inner, value);
            },
        );
    }
}

impl Controller {
    /// Applies settings and loads instances. `sink` receives events on background threads.
    pub fn new(ctx: AppContext, settings: AppSettings, sink: Sink) -> Self {
        i18n::set_language(&settings.language);
        if let Err(e) = ctx.images.configure(settings.images_enabled, settings.cache_bytes()) {
            log::warn!("Cannot configure image cache: {e}");
        }
        let inner = Arc::new(Inner {
            ctx,
            sink,
            state: Mutex::new(State::default()),
            memory: MemoryCache::default(),
            settings: Mutex::new(settings),
        });
        Self { inner }
    }

    pub fn start(&self) {
        let inner = &self.inner;
        inner.emit(UiEvent::Language(i18n::language().to_string()));
        inner.emit_appearance();
        inner.emit_sources();
        inner.emit_columns();
        inner.emit(UiEvent::Status(tr("app.ready")));
        inner.reload_instances(None);
    }

    pub fn data_dir(&self) -> PathBuf {
        self.inner.ctx.root.clone()
    }

    pub fn settings(&self) -> AppSettings {
        self.inner.settings.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn provider_ids(&self) -> Vec<String> {
        self.inner.ctx.providers.all().iter().map(|p| p.info().id).collect()
    }

    /// Answer to the last `UiEvent::Confirm`.
    pub fn confirm(&self, accepted: bool) {
        let Some(pending) = self.inner.lock().pending.take() else { return };
        if !accepted {
            return;
        }
        match pending {
            Pending::Unregister(id) => self.inner.run(
                move |inner| inner.ctx.instances.unregister(id),
                |inner, ()| {
                    inner.lock().selected = None;
                    inner.reload_instances(None);
                },
            ),
            Pending::Remove(chosen) => self.inner.mutate(
                move |inner, instance| {
                    for plugin in &chosen {
                        inner.ctx.files.remove(instance, plugin)?;
                    }
                    Ok(())
                },
                |_, ()| {},
            ),
            Pending::Update(chosen) => {
                let Some(instance) = self.inner.lock().instance() else { return };
                self.inner.run(
                    move |inner| {
                        let mut merged = InstallPlan::default();
                        let mut keys: HashMap<String, String> = HashMap::new();
                        for update in &chosen {
                            let plan = inner.ctx.plugins.plan(&instance, update.release.clone(), false)?;
                            for item in plan.items {
                                let key = format!("{}:{}", item.release.provider_id, item.release.project_id);
                                match keys.get(&key) {
                                    Some(id) if *id != item.release.id => {
                                        return spa_core::fail("Conflicting update dependency versions")
                                    }
                                    Some(_) => {}
                                    None => {
                                        keys.insert(key, item.release.id.clone());
                                        merged.items.push(item);
                                    }
                                }
                            }
                            for manual in plan.manual {
                                if !merged.manual.contains(&manual) {
                                    merged.manual.push(manual);
                                }
                            }
                        }
                        Ok((instance.id, merged))
                    },
                    |inner, (id, plan)| inner.present_plan(id, plan),
                );
            }
        }
    }

    pub fn is_busy(&self) -> bool {
        self.inner.lock().busy
    }

    /// Persists the window size; call once when the window closes.
    pub fn shutdown(&self, width: f64, height: f64) {
        let mut settings = self.settings();
        settings.width = width;
        settings.height = height;
        if let Ok(settings) = settings.validated() {
            if let Err(e) = settings.save(&self.inner.ctx.db) {
                log::error!("Cannot save window settings: {e}");
            }
        }
    }
}
