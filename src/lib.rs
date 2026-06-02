mod setup;
mod tile;
mod view;

use crate::{setup::setup_system, tile::*, view::mm::*};
use bevy::{input::common_conditions::input_pressed, prelude::*};

pub fn game_plugin(app: &mut App) {
    app.add_plugins(DefaultPlugins);
    app.add_systems(Startup, setup_system);

    app.add_systems(Startup, (spawn_title, spawn_login_box, spawn_mm_buttons));
    app.add_systems(
        Update,
        (
            read_login_input,
            update_login_input,
            idle_tile_transform,
            idle_tile_sprite,
            (held_tile_transform, held_tile_sprite).run_if(input_pressed(KeyCode::Space)),
        )
            .chain(),
    );
}
