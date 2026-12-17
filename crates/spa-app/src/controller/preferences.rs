//! Preferences, the image cache and the read-only information shown on the settings pages.

use super::format::mib;
use super::{Controller, Inner};
use crate::i18n::{self, tr, trf};
use crate::settings::AppSettings;
use crate::vm::*;
use std::sync::Arc;

impl Inner {
    pub(super) fn emit_settings(&self) {
        let settings = self.settings.lock().unwrap_or_else(|e| e.into_inner()).clone();
        self.emit(UiEvent::Settings(SettingsVm {
            theme: settings.theme.clone(),
            accent: settings.accent.clone(),
            language: settings.language.clone(),
            images_enabled: settings.images_enabled,
            cache_mb: settings.image_cache_mb,
        }));
        let info = self.ctx.db.info();
        self.emit(UiEvent::Storage(trf("settings.storage", &[&info.schema_version, &info.path.display()])));
    }

    pub(super) fn emit_appearance(&self) {
        let settings = self.settings.lock().unwrap_or_else(|e| e.into_inner()).clone();
        self.emit(UiEvent::Appearance { theme: settings.theme, accent: settings.accent });
    }

    pub(super) fn cache_usage(self: &Arc<Self>) {
        self.emit(UiEvent::CacheUsage(tr("settings.cache_loading")));
        let inner = self.clone();
        std::thread::spawn(move || {
            let text = match inner.ctx.images.stats() {
                Ok(stats) => trf("settings.cache_usage", &[&mib(stats.bytes), &stats.files]),
                Err(e) => trf("settings.cache_failed", &[&e]),
            };
            inner.emit(UiEvent::CacheUsage(text));
        });
    }
}

impl Controller {
    pub fn open_settings(&self) {
        self.inner.emit_settings();
        self.inner.cache_usage();
    }

    pub fn save_settings(&self, vm: SettingsVm) {
        let current = self.settings();
        let next = AppSettings {
            theme: vm.theme,
            accent: vm.accent,
            language: vm.language,
            images_enabled: vm.images_enabled,
            image_cache_mb: vm.cache_mb,
            ..current.clone()
        };
        let next = match next.validated() {
            Ok(next) => next,
            Err(e) => return self.inner.fail(e),
        };
        if let Err(e) = next.save(&self.inner.ctx.db) {
            return self.inner.fail(e);
        }
        *self.inner.settings.lock().unwrap_or_else(|e| e.into_inner()) = next.clone();
        if let Err(e) = self.inner.ctx.images.configure(next.images_enabled, next.cache_bytes()) {
            self.inner.fail(e);
        }
        self.inner.emit_appearance();
        if next.language != current.language {
            i18n::set_language(&next.language);
            self.inner.emit(UiEvent::Language(next.language.clone()));
            self.inner.emit(UiEvent::Status(tr("app.ready")));
            // The settings pages stay open; refresh their host-formatted texts too.
            self.inner.emit_settings();
            self.inner.cache_usage();
            self.inner.emit_instances();
            self.inner.emit_columns();
            self.inner.emit_library();
            self.inner.market_status();
            self.rerender_market();
        }
        if next.images_enabled != current.images_enabled {
            self.rerender_market();
        }
    }

    pub fn clear_image_cache(&self) {
        let inner = self.inner.clone();
        std::thread::spawn(move || {
            inner.memory.clear();
            match inner.ctx.images.clear() {
                Ok(stats) => {
                    inner.emit(UiEvent::CacheUsage(trf("settings.cache_cleared", &[&mib(stats.bytes), &stats.files])))
                }
                Err(e) => inner.emit(UiEvent::CacheUsage(trf("settings.cache_failed", &[&e]))),
            }
        });
    }

    /// Built-in plugin sources, in registration order.
    pub fn providers(&self) -> Vec<ProviderVm> {
        self.inner
            .ctx
            .providers
            .all()
            .iter()
            .map(|p| {
                let info = p.info();
                ProviderVm { name: info.name, id: info.id, homepage: info.homepage }
            })
            .collect()
    }

    pub fn about() -> AboutVm {
        AboutVm {
            version: env!("CARGO_PKG_VERSION").into(),
            license: env!("CARGO_PKG_LICENSE").into(),
            repository: env!("CARGO_PKG_REPOSITORY").into(),
        }
    }
}
