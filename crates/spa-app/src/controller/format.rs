//! Text formatting shared by the presenter modules.

use crate::i18n::tr;
use spa_api::Channel;
use spa_core::manager::Failure;

pub(super) fn failures_text(failures: &[Failure]) -> Vec<String> {
    failures.iter().map(|f| format!("{}: {}", f.item, f.detail)).collect()
}

pub(super) fn initial(title: &str) -> String {
    title
        .chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_else(|| tr("artwork.placeholder"))
}

/// The deploy script has a fixed name; the ZIP is named after the instance with characters
/// outside letters, digits, `-` and `_` replaced, falling back to `server`.
pub(super) fn export_file_name(instance: &str, script: bool) -> String {
    if script {
        return "deploy.sh".into();
    }
    let safe: String =
        instance.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).collect();
    let stem = if safe.trim_matches('-').is_empty() { "server" } else { &safe };
    format!("{stem}-plugins.zip")
}

pub(super) fn channel_name(channel: Channel) -> String {
    tr(match channel {
        Channel::Release => "channel.release",
        Channel::Beta => "channel.beta",
        Channel::Alpha => "channel.alpha",
        Channel::Unknown => "channel.unknown",
    })
}

pub(super) fn date(millis: i64) -> String {
    chrono::DateTime::from_timestamp_millis(millis)
        .map(|d| d.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

pub(super) fn date_time(millis: i64) -> String {
    if millis <= 0 {
        return tr("update.none");
    }
    chrono::DateTime::from_timestamp_millis(millis)
        .map(|d| d.with_timezone(&chrono::Local).format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| tr("update.none"))
}

pub(super) fn mib(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / 1024.0 / 1024.0)
}

#[cfg(test)]
mod tests {
    use super::export_file_name;

    #[test]
    fn export_names_are_safe_and_never_empty() {
        assert_eq!(export_file_name("Survival 1.21", false), "Survival-1-21-plugins.zip");
        assert_eq!(export_file_name("生存_服", false), "生存_服-plugins.zip");
        assert_eq!(export_file_name("../..", false), "server-plugins.zip");
        assert_eq!(export_file_name("", false), "server-plugins.zip");
        assert_eq!(export_file_name("anything", true), "deploy.sh");
    }
}
