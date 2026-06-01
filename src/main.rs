use bevy::prelude::*;
use fr_cw::game_plugin;

fn main() {
    App::new().add_plugins(game_plugin).run();
}
