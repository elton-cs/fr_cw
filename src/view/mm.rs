use crate::{
    tile::{Active, TileText, build_tile},
    view::ty::LoginInput,
};
use bevy::{
    color::palettes::{css::BLACK, tailwind::*},
    input::{ButtonState, keyboard::KeyboardInput},
    prelude::*,
};

pub fn spawn_title(mut cmd: Commands) {
    let x_size = 100.;
    let y_size = x_size * 1.2;
    let border_w_percent = 5.;
    let title_text = "CROSSWORDLE";

    let tile_colors = [
        (YELLOW_400, YELLOW_600),
        (GREEN_400, GREEN_600),
        (BLUE_400, BLUE_600),
        (PURPLE_400, PURPLE_600),
        (SLATE_400, SLATE_600),
    ];

    let y_pos = 1.;
    for (i, (letter, x_pos)) in title_text
        .chars()
        .zip(title_text.len() as i32 / -2..=title_text.len() as i32 / 2)
        .enumerate()
    {
        let x_pos = x_pos as f32;
        let (face_color, edge_color) = tile_colors[i % tile_colors.len()];
        let (tile, face, edge, text) = build_tile(
            &letter.into(),
            Vec2::new(x_size, y_size),
            Vec3::new(x_pos, y_pos, 0.),
            border_w_percent,
            BLACK.into(),
            face_color.into(),
            edge_color.into(),
            BLACK.into(),
        );
        cmd.spawn((Active, tile)).with_children(|c| {
            c.spawn((Active, face));
            c.spawn((Active, edge));
            c.spawn((Active, text));
        });
    }
}

pub fn spawn_login_box(mut cmd: Commands) {
    let y_size = 100.;
    let x_size = y_size * 8.;
    let border_w_percent = 5.;
    let box_text = "ENTER NAME";
    let size = Vec2::new(x_size, y_size);
    let pos = Vec3::new(0., -1., 0.);

    let (tile, face, edge, text) = build_tile(
        &box_text.into(),
        size,
        pos,
        border_w_percent,
        BLACK.into(),
        SLATE_200.into(),
        SLATE_400.into(),
        BLACK.into(),
    );
    cmd.spawn((Active, LoginInput::new(box_text), tile))
        .with_children(|c| {
            c.spawn((Active, face));
            c.spawn((Active, edge));
            c.spawn((Active, text));
        });
}

pub fn read_login_input(
    mut keyboard_input: MessageReader<KeyboardInput>,
    mut text_box: Query<&mut LoginInput>,
) {
    let Ok(mut text_box) = text_box.single_mut() else {
        return;
    };

    for input in keyboard_input.read() {
        if input.state != ButtonState::Pressed {
            continue;
        }

        if input.key_code == KeyCode::Backspace {
            text_box.input.pop();
            continue;
        }

        if let Some(text) = &input.text {
            for character in text.chars().filter_map(|character| {
                if character.is_ascii_alphanumeric() {
                    Some(character.to_ascii_uppercase())
                } else {
                    None
                }
            }) {
                if text_box.input.len() >= LoginInput::MAX_INPUT_LENGTH {
                    break;
                }

                text_box.input.push(character);
            }
        }
    }
}

pub fn update_login_input(
    text_box: Query<(&LoginInput, &Children), Changed<LoginInput>>,
    mut text_query: Query<(&mut Text2d, &mut TextColor), With<TileText>>,
) {
    for (text_box, children) in &text_box {
        let display_text = if text_box.input.is_empty() {
            text_box.placeholder.as_str()
        } else {
            text_box.input.as_str()
        };
        let display_color = if text_box.input.is_empty() {
            SLATE_100.into()
        } else {
            BLACK.into()
        };

        for child in children {
            if let Ok((mut text, mut color)) = text_query.get_mut(*child) {
                **text = display_text.to_string();
                color.0 = display_color;
            }
        }
    }
}

pub fn spawn_mm_buttons(mut cmd: Commands) {
    let y_size = 75.;
    let x_size = y_size * 2.;
    let border_w_percent = 5.;
    let box_text = "PLAY";
    let size = Vec2::new(x_size, y_size);
    let pos = Vec3::new(-0.75, -3., 0.);

    let (tile, face, edge, text) = build_tile(
        &box_text.into(),
        size,
        pos,
        border_w_percent,
        BLACK.into(),
        SLATE_200.into(),
        SLATE_400.into(),
        BLACK.into(),
    );
    cmd.spawn((Active, tile)).with_children(|c| {
        c.spawn((Active, face));
        c.spawn((Active, edge));
        c.spawn((Active, text));
    });

    let box_text = "QUIT";
    let size = Vec2::new(x_size, y_size);
    let pos = Vec3::new(0.75, -3., 0.);

    let (tile, face, edge, text) = build_tile(
        &box_text.into(),
        size,
        pos,
        border_w_percent,
        BLACK.into(),
        SLATE_200.into(),
        SLATE_400.into(),
        BLACK.into(),
    );
    cmd.spawn((Active, tile)).with_children(|c| {
        c.spawn((Active, face));
        c.spawn((Active, edge));
        c.spawn((Active, text));
    });
}
