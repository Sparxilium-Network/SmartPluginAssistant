//! Application assembly: one locked data directory and the compile-time provider set.

use spa_api::PluginProvider;
use spa_core::db::Database;
use spa_core::download::DownloadService;
use spa_core::environment::EnvironmentService;
use spa_core::export::ExportService;
use spa_core::files::PluginFiles;
use spa_core::image_cache::{ImageCache, DEFAULT_LIMIT};
use spa_core::instance::InstanceStore;
use spa_core::inventory::InventoryStore;
use spa_core::lock::ApplicationLock;
use spa_core::manager::PluginManager;
use spa_core::registry::ProviderRegistry;
use spa_core::{paths, Result};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub struct AppContext {
    pub root: PathBuf,
    pub db: Arc<Database>,
    pub providers: ProviderRegistry,
    pub instances: InstanceStore,
    pub inventory: Arc<InventoryStore>,
    pub files: Arc<PluginFiles>,
    pub plugins: PluginManager,
    pub exports: ExportService,
    pub environments: EnvironmentService,
    pub images: ImageCache,
    _lock: ApplicationLock,
}

/// Bundled providers. Adding a provider means adding a crate and one line here.
pub fn builtin_providers() -> Vec<Arc<dyn PluginProvider>> {
    vec![Arc::new(spa_modrinth::ModrinthProvider::default()), Arc::new(spa_hangar::HangarProvider::default())]
}

/// `~/.config/smart-plugin-assistant` on every platform.
pub fn default_data_dir(home: &Path) -> PathBuf {
    home.join(".config").join("smart-plugin-assistant")
}

/// Where versions before the move to `~/.config` kept their data.
pub fn legacy_data_dir(home: &Path) -> PathBuf {
    home.join(".smartpluginassistant-rust")
}

/// The default data directory, and the directory it was moved from when that happened now.
#[derive(Debug, Clone, PartialEq)]
pub struct DataDir {
    pub root: PathBuf,
    /// Set when the legacy directory was renamed to `root` by this call.
    pub moved_from: Option<PathBuf>,
}

/// Picks the default data directory. Data left in the legacy location is moved over once, by a
/// single rename, when the new location does not exist yet; nothing is copied or deleted. If the
/// rename fails (for example another copy is running from it) the legacy directory stays in use.
pub fn adopt_default_data_dir(home: &Path) -> DataDir {
    let root = default_data_dir(home);
    let legacy = legacy_data_dir(home);
    if root.exists() || !legacy.is_dir() {
        return DataDir { root, moved_from: None };
    }
    let moved = root.parent().is_some_and(|parent| std::fs::create_dir_all(parent).is_ok())
        && std::fs::rename(&legacy, &root).is_ok();
    if moved {
        DataDir { root, moved_from: Some(legacy) }
    } else {
        DataDir { root: legacy, moved_from: None }
    }
}

impl AppContext {
    /// Takes the process lock, then opens (creating or migrating) the versioned database.
    /// The image cache starts with the default limit; the controller applies saved settings.
    pub fn open(root: &Path, providers: Vec<Arc<dyn PluginProvider>>) -> Result<Self> {
        let root = paths::directory(root)?;
        let lock = ApplicationLock::acquire(&root)?;
        let db = Arc::new(Database::open(&root)?);
        rebase_managed_servers(&db, &root)?;
        let providers = ProviderRegistry::new(providers)?;
        let inventory = Arc::new(InventoryStore::open(db.clone()));
        let files = Arc::new(PluginFiles::new(inventory.clone(), DownloadService::default()));
        Ok(Self {
            instances: InstanceStore::open(db.clone(), &root)?,
            plugins: PluginManager::new(providers.clone(), inventory.clone(), files.clone()),
            exports: ExportService::new(inventory.clone(), providers.clone()),
            environments: EnvironmentService::new(providers.clone(), db.clone()),
            images: ImageCache::new(&root, DEFAULT_LIMIT)?,
            db,
            root,
            providers,
            inventory,
            files,
            _lock: lock,
        })
    }
}

/// Managed server directories are stored as absolute paths. After the data directory moved, rows
/// still pointing into the legacy location are rewritten to the same folder under `root`, but only
/// when that folder exists there and the old one is gone, so running it again changes nothing.
fn rebase_managed_servers(db: &Database, root: &Path) -> Result<()> {
    let Some(home) = root.parent().and_then(Path::parent) else { return Ok(()) };
    if default_data_dir(home) != root {
        return Ok(());
    }
    let legacy = legacy_data_dir(home);
    db.write(|tx| {
        let rows: Vec<(String, String)> = tx
            .prepare("SELECT id, directory FROM instances")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<std::result::Result<_, _>>()?;
        for (id, directory) in rows {
            let old = Path::new(&directory);
            let Ok(rest) = old.strip_prefix(&legacy) else { continue };
            let new = root.join(rest);
            if new.is_dir() && !old.exists() {
                tx.execute("UPDATE instances SET directory = ?1 WHERE id = ?2", (new.to_string_lossy(), &id))?;
                log::info!("Instance {id} now points to {}", new.display());
            }
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Temporary directory with no symbolic links in its path (see `settings::tests`).
    fn temp_dir() -> tempfile::TempDir {
        let base = std::env::temp_dir();
        #[cfg(unix)]
        let base = base.canonicalize().unwrap();
        tempfile::tempdir_in(base).unwrap()
    }

    #[test]
    fn legacy_data_moves_once_and_managed_servers_follow() {
        let home = temp_dir();
        let legacy = legacy_data_dir(home.path());
        let target = spa_api::TargetEnvironment::new("paper", "1.21.1", vec![], false).unwrap();
        let (managed, custom) = {
            let ctx = AppContext::open(&legacy, vec![]).unwrap();
            let outside = home.path().join("elsewhere");
            let managed = ctx.instances.create("Managed", None, target.clone()).unwrap();
            let custom = ctx.instances.create("Custom", Some(&outside), target).unwrap();
            (managed, custom)
        };
        assert!(Path::new(&managed.directory).starts_with(&legacy));

        let adopted = adopt_default_data_dir(home.path());
        assert_eq!(adopted.root, default_data_dir(home.path()));
        assert_eq!(adopted.moved_from.as_deref(), Some(legacy.as_path()));
        assert!(!legacy.exists() && adopted.root.join("spa.db").is_file());

        let ctx = AppContext::open(&adopted.root, vec![]).unwrap();
        let moved = ctx.instances.get(managed.id).unwrap();
        assert!(Path::new(&moved.directory).starts_with(&adopted.root));
        assert!(moved.plugins_directory().is_dir());
        assert_eq!(ctx.instances.get(custom.id).unwrap().directory, custom.directory);
        drop(ctx);

        // Nothing left to move: the same directory is chosen and no row changes.
        assert_eq!(adopt_default_data_dir(home.path()), DataDir { root: adopted.root.clone(), moved_from: None });
        let ctx = AppContext::open(&adopted.root, vec![]).unwrap();
        assert_eq!(ctx.instances.get(managed.id).unwrap().directory, moved.directory);
    }

    #[test]
    fn existing_new_directory_is_never_replaced() {
        let home = temp_dir();
        std::fs::create_dir_all(default_data_dir(home.path())).unwrap();
        std::fs::create_dir_all(legacy_data_dir(home.path())).unwrap();
        let adopted = adopt_default_data_dir(home.path());
        assert_eq!(adopted, DataDir { root: default_data_dir(home.path()), moved_from: None });
        assert!(legacy_data_dir(home.path()).is_dir());
        let fresh = temp_dir();
        assert_eq!(adopt_default_data_dir(fresh.path()).root, default_data_dir(fresh.path()));
    }
}
