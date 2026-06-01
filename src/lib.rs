mod setup;
mod tile;

use crate::{setup::setup_system, tile::spawn_tile};
use bevy::prelude::*;

pub fn game_plugin(app: &mut App) {
    app.add_plugins(DefaultPlugins);
    app.add_systems(Startup, setup_system);

    app.add_systems(Startup, spawn_tile);
}
