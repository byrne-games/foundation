//! Shared foundations for projects.

use bevy::app::{PluginGroup, PluginGroupBuilder};

/// All shared plugins. Add with `app.add_plugins(FoundationPlugins)`.
pub struct FoundationPlugins;

impl PluginGroup for FoundationPlugins {
    fn build(self) -> PluginGroupBuilder {
        PluginGroupBuilder::start::<Self>()
    }
}
