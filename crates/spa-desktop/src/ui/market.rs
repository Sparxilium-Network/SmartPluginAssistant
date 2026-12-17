//! Discovery: project cards, the chosen project and its releases (`MarketState`).

use super::{image, new_model, open_external, set_rows, strings, vec_model};
use crate::{CardRow, DetailData, MainWindow, MarketState, ReleaseRow};
use slint::{ComponentHandle, Model, SharedString};
use spa_app::artwork::Rgba;
use spa_app::{CardVm, Controller, DetailVm, MarketStatusVm, ReleasesVm};

pub fn init(ui: &MainWindow) {
    let state = ui.global::<MarketState>();
    state.set_sources(new_model::<SharedString>());
    state.set_cards(new_model::<CardRow>());
    state.set_releases(new_model::<ReleaseRow>());
}

pub fn sources(ui: &MainWindow, names: Vec<String>, selected: i32) {
    let state = ui.global::<MarketState>();
    set_rows(state.get_sources(), strings(names));
    state.set_source_index(selected);
}

pub fn reset(ui: &MainWindow) {
    let state = ui.global::<MarketState>();
    set_rows(state.get_cards(), Vec::new());
    state.set_selected_card(-1);
}

pub fn append(ui: &MainWindow, cards: Vec<CardVm>) {
    let model = ui.global::<MarketState>().get_cards();
    let model = vec_model(&model);
    for card in cards {
        model.push(CardRow {
            key: card.key.into(),
            title: card.title.into(),
            author: card.author.into(),
            description: card.description.into(),
            provider: card.provider.into(),
            initial: card.initial.into(),
            icon_url: card.icon_url.unwrap_or_default().into(),
            loaded: card.artwork.is_some(),
            artwork: card.artwork.as_ref().map(image).unwrap_or_default(),
        });
    }
}

pub fn status(ui: &MainWindow, status: MarketStatusVm) {
    let state = ui.global::<MarketState>();
    state.set_status(status.text.into());
    state.set_loading(status.loading);
    state.set_failed(status.failed);
    state.set_can_load_more(status.can_load_more);
}

/// Fills in (or removes) the picture of every card and the detail that use `url`.
pub fn artwork(ui: &MainWindow, url: &str, picture: Option<&Rgba>) {
    let state = ui.global::<MarketState>();
    let cards = state.get_cards();
    for index in 0..cards.row_count() {
        let Some(mut row) = cards.row_data(index) else { continue };
        if row.icon_url == url {
            row.loaded = picture.is_some();
            row.artwork = picture.map(image).unwrap_or_default();
            cards.set_row_data(index, row);
        }
    }
    let mut detail = state.get_detail();
    if detail.visible && detail.icon_url == url {
        detail.loaded = picture.is_some();
        detail.artwork = picture.map(image).unwrap_or_default();
        state.set_detail(detail);
    }
}

pub fn detail(ui: &MainWindow, detail: Option<DetailVm>) {
    let state = ui.global::<MarketState>();
    let Some(d) = detail else {
        state.set_detail(DetailData::default());
        set_rows(state.get_releases(), Vec::new());
        state.set_releases_state(0);
        state.set_selected_release(-1);
        return;
    };
    let cards = state.get_cards();
    if let Some(index) = (0..cards.row_count()).find(|i| cards.row_data(*i).is_some_and(|c| c.key == d.key.as_str())) {
        state.set_selected_card(index as i32);
    }
    state.set_detail(DetailData {
        visible: true,
        title: d.title.into(),
        author: d.author.into(),
        provider: d.provider.into(),
        description: d.description.into(),
        initial: d.initial.into(),
        icon_url: d.icon_url.unwrap_or_default().into(),
        loaded: d.artwork.is_some(),
        artwork: d.artwork.as_ref().map(image).unwrap_or_default(),
        external: d.external,
    });
}

pub fn releases(ui: &MainWindow, releases: ReleasesVm) {
    let state = ui.global::<MarketState>();
    match releases {
        ReleasesVm::Loading => {
            set_rows(state.get_releases(), Vec::new());
            state.set_selected_release(-1);
            state.set_releases_state(1);
        }
        ReleasesVm::Ready(releases) => {
            let first = if releases.is_empty() { -1 } else { 0 };
            let rows = releases
                .into_iter()
                .map(|r| ReleaseRow {
                    label: r.label.into(),
                    detail: r.detail.into(),
                    notice: r.notice.into(),
                    verified: r.verified,
                    installable: r.installable,
                })
                .collect();
            set_rows(state.get_releases(), rows);
            state.set_selected_release(first);
            state.set_releases_state(2);
        }
        ReleasesVm::Failed(error) => {
            set_rows(state.get_releases(), Vec::new());
            state.set_releases_error(error.into());
            state.set_releases_state(3);
        }
    }
}

pub fn wire(ui: &MainWindow, c: &Controller) {
    on!(ui, c, MarketState, on_set_source, |index| c.set_source(index));
    on!(ui, c, MarketState, on_search, |query| c.search(&query));
    on!(ui, c, MarketState, on_load_more, || c.load_more());
    on!(ui, c, MarketState, on_retry, || c.retry_market());
    on!(ui, c, MarketState, on_select_card, |index| c.select_project(index));
    on!(ui, c, MarketState, on_retry_releases, || c.retry_releases());
    on!(ui, c, MarketState, on_review, |index, optional| c.review_install(index, optional));
    on!(ui, c, MarketState, on_open_page, || {
        if let Some(page) = c.project_page() {
            open_external(&ui, page);
        }
    });
}
