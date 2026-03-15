mod camera;
mod map_and_terrain;
mod tile;
mod types;

use bevy::prelude::*;
use bevy_ecs_tilemap::prelude::*;

use map_and_terrain::{generate_terrain, spawn_tilemap};
use tile::WalkabilityGrid;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Logistica".into(),
                        resolution: (1280_u32, 720_u32).into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .add_plugins(TilemapPlugin)
        .insert_resource(ClearColor(Color::srgb_u8(0xF5, 0xE6, 0xC8)))
        .init_resource::<WalkabilityGrid>()
        .add_systems(Startup, setup)
        .add_systems(Update, camera::camera_movement)
        .run();
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut walkability: ResMut<WalkabilityGrid>,
) {
    commands.spawn(Camera2d);

    let terrain_map = generate_terrain(42);
    spawn_tilemap(&mut commands, &asset_server, &mut walkability, &terrain_map);
}
