use bevy::{color::palettes::tailwind::*, prelude::*};

#[derive(Component)]
pub struct Tile(f32);
#[derive(Component)]
pub struct TileFace;
#[derive(Component)]
pub struct TileEdge;

pub fn spawn_tile_simple(mut cmd: Commands) {
    cmd.spawn((Tile(200.), Transform::default(), Visibility::default()));
    cmd.spawn((TileFace, Sprite::from_color(GREEN_400, Vec2::splat(300.))));
    cmd.spawn((
        TileEdge,
        Sprite::from_color(GREEN_600, Vec2::splat(300.)),
        Transform::from_translation(Vec3::new(0., 0., 1.)),
    ));
}

pub fn incr_tile_size(mut tile_s: Single<&mut Tile>) {
    tile_s.0 += 10.;
}

pub fn decr_tile_size(mut tile_s: Single<&mut Tile>) {
    tile_s.0 -= 10.;
}

pub fn move_tile_up(mut tile_s: Single<&mut Transform, With<Tile>>) {
    tile_s.translation.y += 10.;
}

pub fn move_tile_down(mut tile_s: Single<&mut Transform, With<Tile>>) {
    tile_s.translation.y -= 10.;
}

pub fn move_tile_left(mut tile_s: Single<&mut Transform, With<Tile>>) {
    tile_s.translation.x -= 10.;
}

pub fn move_tile_right(mut tile_s: Single<&mut Transform, With<Tile>>) {
    tile_s.translation.x += 10.;
}

pub fn sync_face_size(tile_s: Single<&Tile>, mut sprite_q: Query<&mut Sprite, With<TileFace>>) {
    for mut sprite in sprite_q.iter_mut() {
        sprite.custom_size = Some(Vec2::splat(tile_s.0));
    }
}

pub fn sync_edge_size(tile_s: Single<&Tile>, mut sprite_q: Query<&mut Sprite, With<TileEdge>>) {
    for mut sprite in sprite_q.iter_mut() {
        sprite.custom_size = Some(Vec2::new(tile_s.0, tile_s.0 * 0.2));
    }
}

pub fn sync_edge_transform(
    tile_s: Single<(&Tile, &Transform), Without<TileEdge>>,
    mut transform_q: Query<&mut Transform, With<TileEdge>>,
) {
    let (tile, tile_t) = *tile_s;
    for mut edge_t in transform_q.iter_mut() {
        edge_t.translation.y = tile_t.translation.y - tile.0 / 2. - 100.;
    }
}
