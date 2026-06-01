mod setup;
mod tile;

use crate::{setup::setup_system, tile::*};
use bevy::{input::common_conditions::input_just_pressed, prelude::*};

pub fn game_plugin(app: &mut App) {
    app.add_plugins(DefaultPlugins);
    app.add_systems(Startup, setup_system);

    app.add_systems(Startup, spawn_tile);
    app.add_systems(Update, move_tile);
    app.add_systems(
        Update,
        ((press_tile, press_face, press_edge).run_if(input_just_pressed(KeyCode::Space)),),
    );
}
