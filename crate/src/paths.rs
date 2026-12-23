//! Standard per-OS folders for a game's config, saves and logs.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use bevy::{
    app::{App, Plugin},
    ecs::resource::Resource,
    log::warn,
};
use directories::ProjectDirs;

const ORGANISATION: &str = "Byrne Games";

/// The folders a game reads from and writes to.
///
/// This is a Bevy resource, but it also works without a running app.
/// Creating a value doesn't touch the disk; call [`create_all`](Self::create_all) for that.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    /// Settings files.
    pub config_dir: PathBuf,
    /// Saved games.
    pub saves_dir: PathBuf,
    /// Log files.
    pub logs_dir: PathBuf,
}

impl AppPaths {
    /// Finds the current OS's standard folders for the game called `application`.
    ///
    /// Returns `None` if there are none, such as on the web.
    ///
    /// Linux folder names use only the game's name, in lowercase without spaces, so two
    /// games with the same name share folders there.
    #[must_use]
    pub fn new(application: &str) -> Option<Self> {
        let dirs = ProjectDirs::from("", ORGANISATION, application)?;
        Some(Self {
            config_dir: dirs.config_dir().to_path_buf(),
            saves_dir: dirs.data_dir().join("saves"),
            logs_dir: dirs.data_local_dir().join("logs"),
        })
    }

    /// Puts the `config`, `saves` and `logs` folders under `base`.
    #[must_use]
    pub fn from_base(base: &Path) -> Self {
        Self {
            config_dir: base.join("config"),
            saves_dir: base.join("saves"),
            logs_dir: base.join("logs"),
        }
    }

    /// Creates all three folders, including any missing parents.
    ///
    /// Folders that already exist are left as they are.
    ///
    /// # Errors
    ///
    /// Returns the first error hit while creating a folder. Folders created before the
    /// error are not removed.
    pub fn create_all(&self) -> io::Result<()> {
        for dir in [&self.config_dir, &self.saves_dir, &self.logs_dir] {
            fs::create_dir_all(dir)?;
        }
        Ok(())
    }
}

/// Creates the game's folders and inserts [`AppPaths`] as a resource.
///
/// If there are no standard folders, or they can't be created, this logs a warning and
/// doesn't insert [`AppPaths`]. Systems that must run anyway should take
/// `Option<Res<AppPaths>>`.
///
/// Add it after Bevy's `DefaultPlugins`, which start logging, or the warning is lost.
pub struct PathsPlugin {
    /// The game's name, used in the folder names.
    pub application: &'static str,
}

impl Plugin for PathsPlugin {
    fn build(&self, app: &mut App) {
        let Some(paths) = AppPaths::new(self.application) else {
            warn!(
                "no standard folders for {} on this platform",
                self.application
            );
            return;
        };
        if let Err(error) = paths.create_all() {
            warn!("could not create folders for {}: {error}", self.application);
            return;
        }
        app.insert_resource(paths);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_base_puts_folders_under_base() {
        let base = Path::new("base");
        let paths = AppPaths::from_base(base);

        assert_eq!(paths.config_dir, base.join("config"));
        assert_eq!(paths.saves_dir, base.join("saves"));
        assert_eq!(paths.logs_dir, base.join("logs"));
    }

    #[test]
    fn create_all_creates_every_folder() -> io::Result<()> {
        let temp = tempfile::tempdir()?;
        // A missing parent checks that parents are created too.
        let paths = AppPaths::from_base(&temp.path().join("game"));

        paths.create_all()?;

        assert!(paths.config_dir.is_dir());
        assert!(paths.saves_dir.is_dir());
        assert!(paths.logs_dir.is_dir());

        // Games call this on every launch, so a second call must work too.
        paths.create_all()
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn new_finds_folders_on_linux() {
        assert!(AppPaths::new("My Game").is_some());
    }
}
