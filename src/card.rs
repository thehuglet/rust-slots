use bevy::prelude::*;

#[derive(Resource)]
pub struct BigCardAtlas {
    pub texture: Handle<Image>,
    pub handle: Handle<TextureAtlasLayout>,
}

pub enum Rank {
    Ace,
    King,
    Queen,
    Jack,
    Num10,
    Num9,
    Num8,
    Num7,
    Num6,
    Num5,
    Num4,
    Num3,
    Num2,
}

pub enum Suit {
    Spades,
    Hearts,
    Clubs,
    Diamonds,
}

pub struct Card {
    pub rank: Rank,
    pub suit: Suit,
}

#[derive(Message)]
pub struct SpawnCardMessage {
    pub card: Card,
    pub position: Vec3,
}

pub fn spawn_card_system(
    mut commands: Commands,
    atlas: Res<BigCardAtlas>,
    mut messages: MessageReader<SpawnCardMessage>,
) {
    for message in messages.read() {
        let sprite_col: usize = rank_to_atlas_col(&message.card.rank);
        let sprite_row: usize = suit_to_atlas_row(&message.card.suit);
        let sprite_index: usize = sprite_row * 13 + sprite_col;

        commands.spawn((
            Sprite {
                image: atlas.texture.clone(),
                texture_atlas: Some(TextureAtlas {
                    layout: atlas.handle.clone(),
                    index: sprite_index,
                }),
                ..default()
            },
            Transform::from_translation(message.position),
        ));
    }
}

fn rank_to_atlas_col(rank: &Rank) -> usize {
    match rank {
        Rank::Ace => 0,
        Rank::Num2 => 1,
        Rank::Num3 => 2,
        Rank::Num4 => 3,
        Rank::Num5 => 4,
        Rank::Num6 => 5,
        Rank::Num7 => 6,
        Rank::Num8 => 7,
        Rank::Num9 => 8,
        Rank::Num10 => 9,
        Rank::Jack => 10,
        Rank::Queen => 11,
        Rank::King => 12,
    }
}

fn suit_to_atlas_row(suit: &Suit) -> usize {
    match suit {
        Suit::Clubs => 0,
        Suit::Diamonds => 1,
        Suit::Spades => 2,
        Suit::Hearts => 3,
    }
}
