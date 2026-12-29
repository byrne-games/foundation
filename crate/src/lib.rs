//! Shared foundations for projects.

mod paths;

use bevy::app::{PluginGroup, PluginGroupBuilder};

pub use paths::{AppPaths, PathsPlugin};

mod name;

/// All shared plugins. Add them after Bevy's `DefaultPlugins`, so logging has started.
///
/// ```no_run
/// use bevy::app::App;
/// use foundation::FoundationPlugins;
///
/// App::new().add_plugins(FoundationPlugins::new("My Game"));
/// ```
pub struct FoundationPlugins {
    application: &'static str,
}

impl FoundationPlugins {
    /// Sets up the shared plugins for the game called `application`.
    ///
    /// `application` becomes a folder name, so it must be valid in a path. Changing it after
    /// release loses access to existing saves.
    #[must_use]
    pub fn new(application: &'static str) -> Self {
        Self { application }
    }
}

impl PluginGroup for FoundationPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>().add(PathsPlugin {
            application: self.application,
        })
    }
}
