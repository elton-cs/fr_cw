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
pub struct Pressable {
    y_diff: f32,
}

#[derive(Component)]
pub struct Active;

pub fn build_tile(
    letter: &String,
    size: Vec2,
    pos: Vec3,
    border_w_percent: f32,
) -> (
    (Tile, Transform, Sprite, Pressable),
    (TileFace, Transform, Sprite, Pressable),
    (TileEdge, Transform, Sprite, Pressable),
    (TileText, Text2d, Transform, TextFont, TextColor, Pressable),
) {
    let x = size.x;
    let y = size.y;
    let border_w = x * border_w_percent;

    let tile_color = BLACK;
    let tile_size = Vec2::new(x, y);
    let tile_pos = Vec3::new(
        pos.x * (size.x + border_w / 2.),
        pos.y * (size.y + border_w / 2.),
        pos.z,
    );

    let face_color = GREEN_500;
    let face_x = x - border_w;
    let face_y = y - border_w;
    let face_size = Vec2::new(face_x, face_y);
    let face_pos = Vec3::Z;

    let edge_color = GREEN_700;
    let edge_x = face_x;
    let edge_y = face_y * 0.2;
    let y_diff = edge_y * 0.5;
    let edge_size = Vec2::new(edge_x, edge_y);
    let edge_t_y = -(face_y - edge_y) / 2.;
    let edge_pos = Vec3::new(0., edge_t_y, 2.);

    let text_color = BLACK;
    let text_size = x * 0.6;
    let text_t_y = edge_y / 2.;
    let text_pos = Vec3::new(0., text_t_y, 3.);

    let tile = (
        Tile,
        Transform::from_translation(tile_pos),
        Sprite::from_color(tile_color, tile_size),
        Pressable { y_diff },
    );

    let face = (
        TileFace,
        Transform::from_translation(face_pos),
        Sprite::from_color(face_color, face_size),
        Pressable { y_diff },
    );

    let edge = (
        TileEdge,
        Transform::from_translation(edge_pos),
        Sprite::from_color(edge_color, edge_size),
        Pressable { y_diff },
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
        Pressable { y_diff },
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

pub fn move_tile(mut q: Query<&mut Transform, With<Tile>>) {
    for mut t in q.iter_mut() {
        t.translation.x += 2.;
    }
}

pub fn press_tile(
    mut q: Query<(&Pressable, &mut Transform, &mut Sprite), (With<Tile>, With<Active>)>,
) {
    for (p, mut t, mut s) in q.iter_mut() {
        t.translation.y -= p.y_diff / 2.;
        if let Some(size) = s.custom_size {
            let held_size = Vec2::new(size.x, size.y - p.y_diff);
            s.custom_size = Some(held_size);
        }
    }
}

pub fn press_face(mut q: Query<(&Pressable, &mut Sprite), (With<TileFace>, With<Active>)>) {
    for (p, mut s) in q.iter_mut() {
        if let Some(size) = s.custom_size {
            let held_size = Vec2::new(size.x, size.y - p.y_diff);
            s.custom_size = Some(held_size);
        }
    }
}

pub fn press_edge(mut q: Query<(&Pressable, &mut Sprite), (With<TileEdge>, With<Active>)>) {
    for (p, mut s) in q.iter_mut() {
        if let Some(size) = s.custom_size {
            let held_size = Vec2::new(size.x, size.y - p.y_diff);
            s.custom_size = Some(held_size);
        }
    }
}
