//! Shared foundations for projects.

mod name;
mod paths;

use bevy::app::{PluginGroup, PluginGroupBuilder};

pub use name::AppName;
pub use paths::{AppPaths, PathsPlugin};

/// All shared plugins. Add them after Bevy's `DefaultPlugins`, so logging has started.
///
/// ```no_run
/// use bevy::app::App;
/// use foundation::{AppName, FoundationPlugins};
///
/// App::new().add_plugins(FoundationPlugins::new(AppName::new("My Game")));
/// ```
pub struct FoundationPlugins {
    application: AppName,
}

impl FoundationPlugins {
    /// Sets up the shared plugins for the game called `application`.
    #[must_use]
    pub fn new(application: AppName) -> Self {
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
