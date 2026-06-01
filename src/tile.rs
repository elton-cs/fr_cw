use bevy::{
    color::palettes::{css::BLACK, tailwind::*},
    prelude::*,
};

#[derive(Component)]
pub struct Tile;
#[derive(Component)]
pub struct TileFace;
#[derive(Component)]
pub struct TileEdge;
#[derive(Component)]
pub struct TileText;

#[derive(Component)]
pub struct ClickState {
    idle_size: Vec2,
    idle_pos: Vec3,

    held_size: Vec2,
    held_pos: Vec3,
}

#[derive(Component)]
pub struct Active;

pub fn build_tile(
    letter: &String,
    size: Vec2,
    pos: Vec3,
    border_w_percent: f32,
) -> (
    (Tile, Transform, Sprite, ClickState),
    (TileFace, Transform, Sprite, ClickState),
    (TileEdge, Transform, Sprite, ClickState),
    (TileText, Text2d, Transform, TextFont, TextColor),
) {
    let border_w = size.x * border_w_percent;
    let x = size.x;
    let y = size.y;
    let face_x = x - border_w;
    let face_y = y - border_w;
    let edge_x = face_x;
    let edge_y = face_y * 0.2;

    let edge_t_y = -(face_y - edge_y) / 2.;
    let text_t_y = edge_y / 2.;

    let y_diff = edge_y / 2.;

    let tile_color = BLACK;
    let face_color = GREEN_500;
    let edge_color = GREEN_700;
    let text_color = BLACK;

    let tile_idle_size = Vec2::new(x, y);
    let tile_idle_pos = Vec3::new(
        pos.x * (size.x + border_w / 2.),
        pos.y * (size.y + border_w / 2.),
        pos.z,
    );
    let tile_held_size = tile_idle_size.with_y(tile_idle_size.y - y_diff);
    let tile_held_pos = tile_idle_pos.with_y(tile_idle_pos.y - y_diff / 2.);

    let face_idle_size = Vec2::new(face_x, face_y);
    let face_idle_pos = Vec3::Z;
    let face_held_size = face_idle_size.with_y(face_idle_size.y - y_diff);
    let face_held_pos = face_idle_pos;

    let edge_idle_size = Vec2::new(edge_x, edge_y);
    let edge_idle_pos = Vec3::new(0., edge_t_y, 2.);
    let edge_held_size = edge_idle_size.with_y(edge_idle_size.y - y_diff);
    let edge_held_pos = edge_idle_pos;

    let text_size = x * 0.6;
    let text_pos = Vec3::new(0., text_t_y, 3.);

    let tile = (
        Tile,
        Transform::from_translation(tile_idle_pos),
        Sprite::from_color(tile_color, tile_idle_size),
        ClickState {
            idle_size: tile_idle_size,
            idle_pos: tile_idle_pos,
            held_size: tile_held_size,
            held_pos: tile_held_pos,
        },
    );

    let face = (
        TileFace,
        Transform::from_translation(face_idle_pos),
        Sprite::from_color(face_color, face_idle_size),
        ClickState {
            idle_size: face_idle_size,
            idle_pos: face_idle_pos,
            held_size: face_held_size,
            held_pos: face_held_pos,
        },
    );

    let edge = (
        TileEdge,
        Transform::from_translation(edge_idle_pos),
        Sprite::from_color(edge_color, edge_idle_size),
        ClickState {
            idle_size: edge_idle_size,
            idle_pos: edge_idle_pos,
            held_size: edge_held_size,
            held_pos: edge_held_pos,
        },
    );

    let text = (
        TileText,
        Text2d::new(letter),
        Transform::from_translation(text_pos),
        TextFont {
            font_size: text_size,
            ..Default::default()
        },
        TextColor(text_color.into()),
    );

    (tile, face, edge, text)
}

pub fn spawn_tile(mut cmd: Commands) {
    let x_size = 150.;
    let y_size = x_size * 1.2;
    let border_w_percent = 0.05;
    let letter = "A".to_string();

    let (tile, face, edge, text) = build_tile(
        &letter,
        Vec2::new(x_size, y_size),
        Vec3::new(0., 0., 0.),
        border_w_percent,
    );
    cmd.spawn((Active, tile)).with_children(|c| {
        c.spawn((Active, face));
        c.spawn((Active, edge));
        c.spawn((Active, text));
    });

    let (tile, face, edge, text) = build_tile(
        &letter,
        Vec2::new(x_size, y_size),
        Vec3::new(1., 0., 0.),
        border_w_percent,
    );
    cmd.spawn(tile).with_children(|c| {
        c.spawn(face);
        c.spawn(edge);
        c.spawn(text);
    });
}

pub fn reset_tile(mut q: Query<(&ClickState, &mut Transform, &mut Sprite), With<Active>>) {
    for (cs, mut t, mut s) in q.iter_mut() {
        t.translation = cs.idle_pos;
        if s.custom_size.is_some() {
            s.custom_size = Some(cs.idle_size);
        }
    }
}

pub fn click_tile(mut q: Query<(&ClickState, &mut Transform, &mut Sprite), With<Active>>) {
    for (cs, mut t, mut s) in q.iter_mut() {
        t.translation = cs.held_pos;
        if s.custom_size.is_some() {
            s.custom_size = Some(cs.held_size);
        }
    }
}
