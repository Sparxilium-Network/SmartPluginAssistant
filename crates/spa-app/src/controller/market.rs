//! Discovery: paged project feeds, artwork, project details and their releases.

use super::format::{channel_name, date, initial};
use super::{Controller, Inner};
use crate::artwork;
use crate::feed::ProjectFeed;
use crate::i18n::{tr, trf};
use crate::vm::*;
use spa_api::{Access, Confidence, PluginProvider, Project, Release};
use std::sync::Arc;

impl Inner {
    pub(super) fn provider(&self, index: usize) -> Option<Arc<dyn PluginProvider>> {
        self.ctx.providers.all().get(index).cloned()
    }

    pub(super) fn card(&self, project: &Project) -> CardVm {
        let artwork = project.icon.as_deref().filter(|_| self.images_enabled()).and_then(|u| self.memory.get(u));
        CardVm {
            key: format!("{}:{}", project.provider_id, project.id),
            title: project.title.clone(),
            author: project.author.clone(),
            description: project.description.split_whitespace().collect::<Vec<_>>().join(" "),
            provider: self.provider_name(&project.provider_id),
            initial: initial(&project.title),
            icon_url: project.icon.clone(),
            artwork,
        }
    }

    pub(super) fn request_artwork(self: &Arc<Self>, projects: &[Project]) {
        if !self.images_enabled() {
            return;
        }
        for url in projects.iter().filter_map(|p| p.icon.clone()) {
            if self.memory.get(&url).is_some() {
                continue;
            }
            let inner = self.clone();
            let key = url.clone();
            self.ctx.images.load(
                &url,
                Box::new(move |result| match result.map_err(|e| e.to_string()).and_then(|b| artwork::decode(&b)) {
                    Ok(image) if inner.images_enabled() => {
                        inner.memory.put(&key, image.clone());
                        inner.emit(UiEvent::Artwork { url: key, image: Some(image) });
                    }
                    Ok(_) => {}
                    Err(e) => log::debug!("Artwork unavailable for {key}: {e}"),
                }),
            );
        }
    }

    pub(super) fn market_status(&self) {
        let state = self.lock();
        let market = &state.market;
        let has_more = market.feed.as_ref().is_some_and(ProjectFeed::has_more);
        let count = market.projects.len();
        let text = if state.selected.is_none() {
            tr("app.choose_instance")
        } else if market.failed {
            tr("market.load_failed")
        } else if market.loading {
            tr("market.loading")
        } else if !has_more && count == 0 {
            tr("market.no_results")
        } else if !has_more {
            format!("{} · {}", trf("market.loaded", &[&count]), tr("market.end"))
        } else {
            format!("{} · {}", trf("market.loaded", &[&count]), tr("market.scroll_more"))
        };
        let vm = MarketStatusVm {
            text,
            loading: market.loading,
            failed: market.failed,
            can_load_more: has_more && !market.loading,
        };
        drop(state);
        self.emit(UiEvent::MarketStatus(vm));
    }

    /// New feed snapshot for the submitted query, source and target; stale work is fenced off.
    pub(super) fn reset_feed(self: &Arc<Self>) {
        {
            let mut state = self.lock();
            let target = state.instance().map(|i| i.target);
            let market = &mut state.market;
            market.session += 1;
            market.release_session += 1;
            market.loading = false;
            market.failed = false;
            market.projects.clear();
            market.selected = None;
            market.releases.clear();
            market.feed = match (market.active, target) {
                (true, Some(target)) => Some(ProjectFeed::new(&market.query, target)),
                _ => None,
            };
        }
        self.emit(UiEvent::MarketReset);
        self.emit(UiEvent::Detail(None));
        self.market_status();
        self.fetch_next();
    }

    pub(super) fn fetch_next(self: &Arc<Self>) {
        let (request, session, provider) = {
            let mut state = self.lock();
            let source = state.market.source;
            let market = &mut state.market;
            if !market.active || market.loading || market.failed {
                return;
            }
            let Some(request) = market.feed.as_ref().and_then(ProjectFeed::request) else { return };
            let Some(provider) = self.provider(source) else { return };
            market.loading = true;
            (request, market.session, provider)
        };
        self.market_status();
        let inner = self.clone();
        std::thread::spawn(move || {
            let result = provider.search(&request);
            let added = {
                let mut state = inner.lock();
                let market = &mut state.market;
                if market.session != session {
                    return;
                }
                market.loading = false;
                match result {
                    Ok(page) => {
                        let added = market.feed.as_mut().map(|f| f.append(page)).unwrap_or_default();
                        market.projects.extend(added.iter().cloned());
                        Some(added)
                    }
                    Err(e) => {
                        log::warn!("Discovery request failed: {e}");
                        market.failed = true;
                        None
                    }
                }
            };
            if let Some(added) = added {
                let cards = added.iter().map(|p| inner.card(p)).collect();
                inner.emit(UiEvent::MarketAppend(cards));
                inner.request_artwork(&added);
            }
            inner.market_status();
        });
    }

    pub(super) fn detail(&self, project: &Project) -> DetailVm {
        let card = self.card(project);
        DetailVm {
            key: card.key,
            title: card.title,
            author: card.author,
            provider: card.provider,
            description: project.description.clone(),
            page: project.page.clone(),
            initial: card.initial,
            icon_url: card.icon_url,
            artwork: card.artwork,
            external: project.access != Access::Direct,
        }
    }

    pub(super) fn release_vm(&self, release: &Release) -> ReleaseVm {
        let verified = release.confidence == Confidence::Verified;
        let confidence = tr(match release.confidence {
            Confidence::Verified => "confidence.verified",
            Confidence::Declared => "confidence.declared",
            Confidence::Unknown => "confidence.unknown",
        });
        ReleaseVm {
            label: format!("{} · {}", release.version, channel_name(release.channel)),
            detail: format!("{} · {} · {}", date(release.published_at), confidence, release.file_name),
            notice: tr(if verified { "market.verified" } else { "market.compat_notice" }),
            verified,
            installable: release.download.is_some(),
        }
    }

    pub(super) fn emit_releases(&self) {
        let releases = self.lock().market.releases.clone();
        let vms = releases.iter().map(|r| self.release_vm(r)).collect();
        self.emit(UiEvent::Releases(ReleasesVm::Ready(vms)));
    }

    pub(super) fn load_releases(self: &Arc<Self>) {
        let (project, target, session) = {
            let mut state = self.lock();
            let target = state.instance().map(|i| i.target);
            let market = &mut state.market;
            market.release_session += 1;
            market.releases.clear();
            let (Some(project), Some(target)) = (market.selected.clone(), target) else { return };
            (project, target, market.release_session)
        };
        self.emit(UiEvent::Releases(ReleasesVm::Loading));
        let Ok(provider) = self.ctx.providers.require(&project.provider_id) else { return };
        let inner = self.clone();
        std::thread::spawn(move || {
            let result = provider.releases(&project.id, &target);
            let mut state = inner.lock();
            if state.market.release_session != session {
                return;
            }
            match result {
                Ok(releases) => {
                    state.market.releases = releases;
                    drop(state);
                    inner.emit_releases();
                }
                Err(e) => {
                    drop(state);
                    inner.emit(UiEvent::Releases(ReleasesVm::Failed(trf("market.release_failed", &[&e]))));
                }
            }
        });
    }

    pub(super) fn emit_sources(&self) {
        let names = self.ctx.providers.all().iter().map(|p| p.info().name).collect();
        let selected = self.lock().market.source as i32;
        self.emit(UiEvent::MarketSources { names, selected });
    }
}

impl Controller {
    pub fn market_activated(&self, active: bool) {
        let start = {
            let mut state = self.inner.lock();
            let market = &mut state.market;
            market.active = active;
            if !active {
                market.session += 1;
                market.loading = false;
            }
            active && market.feed.is_none()
        };
        if start {
            self.inner.reset_feed();
        } else if active {
            self.inner.market_status();
            self.inner.fetch_next();
        }
    }

    pub fn set_source(&self, index: i32) {
        let Ok(index) = usize::try_from(index) else { return };
        if index >= self.inner.ctx.providers.all().len() || self.inner.lock().market.source == index {
            return;
        }
        self.inner.lock().market.source = index;
        self.inner.reset_feed();
    }

    /// Submits a query snapshot; an empty query browses defaults.
    pub fn search(&self, query: &str) {
        self.inner.lock().market.query = query.trim().to_string();
        self.inner.reset_feed();
    }

    /// Requested by the frontend when the viewport nears the end of the list.
    pub fn load_more(&self) {
        self.inner.fetch_next();
    }

    pub fn retry_market(&self) {
        self.inner.lock().market.failed = false;
        self.inner.fetch_next();
    }

    pub fn select_project(&self, index: i32) {
        let project = {
            let mut state = self.inner.lock();
            let Some(project) = usize::try_from(index).ok().and_then(|i| state.market.projects.get(i)).cloned() else {
                return;
            };
            if state.market.selected.as_ref() == Some(&project) {
                return;
            }
            state.market.selected = Some(project.clone());
            project
        };
        self.inner.emit(UiEvent::Detail(Some(self.inner.detail(&project))));
        self.inner.load_releases();
    }

    pub fn retry_releases(&self) {
        self.inner.load_releases();
    }

    pub fn project_page(&self) -> Option<String> {
        self.inner.lock().market.selected.as_ref().map(|p| p.page.clone())
    }

    pub fn add_by_url(&self, text: &str) {
        let Some(instance) = self.inner.lock().instance() else { return };
        let text = text.trim().to_string();
        let session = {
            let mut state = self.inner.lock();
            state.market.session += 1;
            state.market.release_session += 1;
            state.market.loading = true;
            state.market.session
        };
        self.inner.market_status();
        let inner = self.inner.clone();
        std::thread::spawn(move || {
            let result = inner.ctx.plugins.resolve(&text, &instance);
            {
                let mut state = inner.lock();
                if state.market.session != session {
                    return;
                }
                state.market.loading = false;
            }
            match result {
                Ok(resolved) => {
                    {
                        let mut state = inner.lock();
                        let market = &mut state.market;
                        market.feed = Some(ProjectFeed::exhausted(&resolved.project, instance.target.clone()));
                        market.failed = false;
                        market.projects = vec![resolved.project.clone()];
                        market.selected = Some(resolved.project.clone());
                        market.releases = resolved.releases;
                    }
                    inner.emit(UiEvent::MarketReset);
                    inner.emit(UiEvent::MarketAppend(vec![inner.card(&resolved.project)]));
                    inner.request_artwork(std::slice::from_ref(&resolved.project));
                    inner.emit(UiEvent::Detail(Some(inner.detail(&resolved.project))));
                    inner.emit_releases();
                    inner.market_status();
                }
                Err(e) => {
                    inner.market_status();
                    inner.fail(e);
                }
            }
        });
    }

    /// Re-emits the loaded discovery rows with current artwork and translations.
    pub(super) fn rerender_market(&self) {
        let (projects, selected, releases_loaded) = {
            let state = self.inner.lock();
            (state.market.projects.clone(), state.market.selected.clone(), !state.market.releases.is_empty())
        };
        self.inner.emit(UiEvent::MarketReset);
        self.inner.emit(UiEvent::MarketAppend(projects.iter().map(|p| self.inner.card(p)).collect()));
        self.inner.request_artwork(&projects);
        if let Some(project) = selected {
            self.inner.emit(UiEvent::Detail(Some(self.inner.detail(&project))));
            if releases_loaded {
                self.inner.emit_releases();
            }
        }
        self.inner.market_status();
    }
}
