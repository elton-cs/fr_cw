mod setup;
mod tile;

use crate::{setup::setup_system, tile::*};
use bevy::{input::common_conditions::input_pressed, prelude::*};

pub fn game_plugin(app: &mut App) {
    app.add_plugins(DefaultPlugins);
    app.add_systems(Startup, (setup_system, spawn_tile_simple));
    app.add_systems(
        Update,
        (
            sync_face_size,
            sync_edge_size,
            sync_edge_transform,
            incr_tile_size.run_if(input_pressed(KeyCode::ArrowRight)),
            decr_tile_size.run_if(input_pressed(KeyCode::ArrowLeft)),
            move_tile_up.run_if(input_pressed(KeyCode::KeyW)),
            move_tile_left.run_if(input_pressed(KeyCode::KeyA)),
            move_tile_down.run_if(input_pressed(KeyCode::KeyS)),
            move_tile_right.run_if(input_pressed(KeyCode::KeyD)),
        )
            .chain(),
    );
}
