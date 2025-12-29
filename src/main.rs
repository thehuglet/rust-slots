mod card;

use bevy::prelude::*;
use bevy_framepace::FramepacePlugin;

use crate::card::{BigCardAtlas, Card, Rank, SpawnCardMessage, Suit, spawn_card_system};

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, FramepacePlugin))
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .add_message::<SpawnCardMessage>()
        .add_systems(Startup, setup)
        .add_systems(FixedUpdate, spawn_card_system)
        .run();
}

fn setup(
    mut commands: Commands,
    mut texture_atlases: ResMut<Assets<TextureAtlasLayout>>,
    asset_server: Res<AssetServer>,
    mut message_writer: MessageWriter<SpawnCardMessage>,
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
        texture: big_cards_texture,
        handle: big_cards_handle,
    });

    commands.spawn(Camera2d);

    message_writer.write(SpawnCardMessage {
        card: Card {
            rank: Rank::King,
            suit: Suit::Hearts,
        },
        position: Vec3::new(100.0, 50.0, 1.0),
    });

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
