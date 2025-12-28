mod card;

use bevy::prelude::*;
use bevy_framepace::FramepacePlugin;

use crate::card::{BigCardAtlas, spawn_card};

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, FramepacePlugin))
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut texture_atlases: ResMut<Assets<TextureAtlasLayout>>,
    asset_server: Res<AssetServer>,
) {
    // commands.insert_resource(FramepaceSettings {
    //     limiter: Limiter::from_framerate(144.0),
    //     ..default()
    // });

    let big_cards_texture: Handle<Image> = asset_server.load("cards_big.png");
    let big_cards_layout: TextureAtlasLayout =
        TextureAtlasLayout::from_grid(UVec2::new(57, 89), 13, 4, None, None);
    let big_cards_handle: Handle<TextureAtlasLayout> = texture_atlases.add(big_cards_layout);

    commands.insert_resource(BigCardAtlas {
        handle: big_cards_handle.clone(),
    });

    commands.spawn(Camera2d);

    spawn_card(
        &mut commands,
        big_cards_texture,
        big_cards_handle,
        0,
        Vec3::ZERO,
    );

    commands.spawn((
        Text::new(concat!("Boop")),
        Node {
            position_type: PositionType::Absolute,
            top: px(10),
            left: px(10),
            ..default()
        },
    ));
}
