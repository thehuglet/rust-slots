use bevy::prelude::*;

#[derive(Resource)]
pub struct BigCardAtlas {
    pub handle: Handle<TextureAtlasLayout>,
}

pub fn spawn_card(
    commands: &mut Commands,
    texture: Handle<Image>,
    atlas_handle: Handle<TextureAtlasLayout>,
    index: usize,
    position: Vec3,
) {
    commands.spawn((
        Sprite {
            image: texture,
            texture_atlas: Some(TextureAtlas {
                layout: atlas_handle,
                index,
            }),
            ..default()
        },
        Transform::from_translation(position),
    ));
}
