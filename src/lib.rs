mod setup;
mod tile;

use crate::{setup::setup_system, tile::*};
use bevy::{input::common_conditions::input_pressed, prelude::*};

pub fn game_plugin(app: &mut App) {
    app.add_plugins(DefaultPlugins);
    app.add_systems(Startup, setup_system);

    app.add_systems(Startup, spawn_tile);
    app.add_systems(
        Update,
        (reset_tile, click_tile.run_if(input_pressed(KeyCode::Space))).chain(),
    );
}
