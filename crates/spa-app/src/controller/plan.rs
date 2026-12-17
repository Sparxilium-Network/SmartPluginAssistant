//! Install plans: review before anything is written, then execute or cancel.

use super::{Controller, Inner};
use crate::i18n::{tr, trf};
use crate::vm::*;
use spa_core::manager::{InstallPlan, PlannedInstall};
use uuid::Uuid;

impl Inner {
    pub(super) fn plan_vm(&self, plan: &InstallPlan) -> PlanVm {
        let line = |i: &PlannedInstall| {
            format!(
                "{}  →  {}  ({})",
                i.release.file_name,
                i.release.version,
                tr(if i.dependency { "plan.dependency" } else { "plan.root" })
            )
        };
        let details: Vec<String> = plan.items.iter().map(line).collect();
        let manual: Vec<String> = plan
            .manual
            .iter()
            .map(|m| {
                let kind = tr(if m.required { "plan.manual_required" } else { "plan.manual_optional" });
                format!("{} ({kind}) {}", m.name, m.url.as_deref().unwrap_or_default()).trim_end().to_string()
            })
            .collect();
        PlanVm {
            summary: trf("plan.intro", &[&details.join("\n")]),
            manual: if manual.is_empty() { String::new() } else { trf("plan.manual", &[&manual.join("\n")]) },
            needs_confirmation: plan.needs_compatibility_confirmation(),
        }
    }

    pub(super) fn present_plan(&self, instance: Uuid, plan: InstallPlan) {
        if plan.items.is_empty() && plan.manual.is_empty() {
            return self.message(tr("plan.empty"));
        }
        let vm = self.plan_vm(&plan);
        self.lock().plan = Some((instance, plan));
        self.emit(UiEvent::Plan(vm));
    }
}

impl Controller {
    pub fn review_install(&self, release_index: i32, include_optional: bool) {
        let (instance, release) = {
            let state = self.inner.lock();
            let Some(instance) = state.instance() else { return };
            let Some(release) = usize::try_from(release_index).ok().and_then(|i| state.market.releases.get(i)).cloned()
            else {
                return;
            };
            (instance, release)
        };
        self.inner.run(
            move |inner| Ok((instance.id, inner.ctx.plugins.plan(&instance, release, include_optional)?)),
            |inner, (id, plan)| inner.present_plan(id, plan),
        );
    }

    pub fn execute_plan(&self) {
        let Some((id, plan)) = self.inner.lock().plan.take() else { return };
        if self.inner.lock().selected != Some(id) {
            return;
        }
        self.inner.mutate(move |inner, instance| inner.ctx.plugins.execute(instance, &plan), |_, ()| {});
    }

    pub fn cancel_plan(&self) {
        self.inner.lock().plan = None;
    }
}
