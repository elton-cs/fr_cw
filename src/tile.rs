use bevy::{
    color::palettes::{css::BLACK, tailwind::*},
    prelude::*,
};

#[derive(Component)]
pub struct Tile;

pub fn spawn_tile(mut cmd: Commands) {
    let x = 400.;
    let y = x * 1.2;
    let border_w = 10.;

    let tile_color = BLACK;
    let tile_size = Vec2::new(x, y);

    let face_color = GREEN_500;
    let face_x = x - border_w;
    let face_y = y - border_w;
    let face_size = Vec2::new(face_x, face_y);

    let edge_color = GREEN_700;
    let edge_x = face_x;
    let edge_y = face_y * 0.2;
    let edge_size = Vec2::new(edge_x, edge_y);
    let edge_t_y = -(face_y - edge_y) / 2.;

    let tile = (
        Tile,
        Transform::default(),
        Sprite::from_color(tile_color, tile_size),
    );

    let face = (
        Transform::from_xyz(0., 0., 1.),
        Sprite::from_color(face_color, face_size),
    );

    let edge = (
        Transform::from_xyz(0., edge_t_y, 2.),
        Sprite::from_color(edge_color, edge_size),
    );

    cmd.spawn(tile).with_children(|c| {
        c.spawn(face);
        c.spawn(edge);
    });
}
