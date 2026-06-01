mod setup;
mod tile;

use crate::{setup::setup_system, tile::*};
use bevy::prelude::*;

pub fn game_plugin(app: &mut App) {
    app.add_plugins(DefaultPlugins);
    app.add_systems(Startup, setup_system);

    app.add_systems(Startup, spawn_tile);
    // app.add_systems(Update, move_tile);
}
