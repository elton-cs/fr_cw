use bevy::{
    color::palettes::{css::BLACK, tailwind::*},
    prelude::*,
};

#[derive(Component)]
pub struct Tile;

pub fn spawn_tile(mut cmd: Commands) {
    let x = 400.;
    let y = x * 1.2;
    let border_w = x * 0.05;

    let tile_color = BLACK;
    let tile_size = Vec2::new(x, y);
    let tile_pos = Vec3::ZERO;

    let face_color = GREEN_500;
    let face_x = x - border_w;
    let face_y = y - border_w;
    let face_size = Vec2::new(face_x, face_y);
    let face_pos = Vec3::Z;

    let edge_color = GREEN_700;
    let edge_x = face_x;
    let edge_y = face_y * 0.2;
    let edge_size = Vec2::new(edge_x, edge_y);
    let edge_t_y = -(face_y - edge_y) / 2.;
    let edge_pos = Vec3::new(0., edge_t_y, 2.);

    let letter = "A";
    let text_color = BLACK;
    let text_size = x * 0.6;
    let text_t_y = edge_y / 2.;
    let text_pos = Vec3::new(0., text_t_y, 3.);

    let tile = (
        Tile,
        Transform::from_translation(tile_pos),
        Sprite::from_color(tile_color, tile_size),
    );

    let face = (
        Transform::from_translation(face_pos),
        Sprite::from_color(face_color, face_size),
    );

    let edge = (
        Transform::from_translation(edge_pos),
        Sprite::from_color(edge_color, edge_size),
    );

    let text = (
        Text2d::new(letter),
        Transform::from_translation(text_pos),
        TextFont {
            font_size: text_size,
            ..Default::default()
        },
        TextColor(text_color.into()),
    );

    cmd.spawn(tile).with_children(|c| {
        c.spawn(face);
        c.spawn(edge);
        c.spawn(text);
    });
}

pub fn move_tile(mut q: Query<&mut Transform, With<Tile>>) {
    for mut t in q.iter_mut() {
        t.translation.x += 2.;
    }
}
