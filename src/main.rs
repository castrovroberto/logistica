mod building;
mod camera;
mod desirability;
mod inventory;
mod map_and_terrain;
mod systems;
mod tile;
mod terrain_textures;
mod types;

use bevy::prelude::*;
use bevy_ecs_tilemap::prelude::*;

use building::BuildingRegistry;
use desirability::DesirabilityMap;
use map_and_terrain::{generate_terrain, spawn_tilemap};
use systems::building_renderer::{spawn_building_sprites, update_building_labels, update_building_sprites, spawn_progress_bars, update_progress_bars};
use systems::construction::construction_system;
use systems::placement::{
    building_placement_system, placement_selection_system, MapChangedEvent, PlacementSelection,
};
use systems::placement_preview::{setup_placement_ghost, update_placement_ghost};
use systems::selection_hud::{setup_selection_hud, update_selection_hud};
use systems::toast::{setup_toast_container, spawn_toast_system, update_toasts, ToastEvent};
use systems::toolbar::{setup_toolbar, update_toolbar, toolbar_click_system};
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
        .init_resource::<DesirabilityMap>()
        .init_resource::<BuildingRegistry>()
        .init_resource::<PlacementSelection>()
        .add_message::<MapChangedEvent>()
        .add_message::<ToastEvent>()
        .add_systems(Startup, (setup, setup_selection_hud, setup_placement_ghost, setup_toolbar, setup_toast_container))
        .add_systems(
            Update,
            (
                camera::camera_movement,
                (placement_selection_system, building_placement_system).chain(),
                spawn_building_sprites,
                update_building_sprites,
                update_building_labels,
                spawn_progress_bars,
                update_progress_bars,
                update_selection_hud,
                update_placement_ghost,
                update_toolbar,
                toolbar_click_system,
                spawn_toast_system,
                update_toasts,
            ),
        )
        .add_systems(
            FixedUpdate,
            construction_system,
        )
        .run();
}

fn setup(
    mut commands: Commands,
    _asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut walkability: ResMut<WalkabilityGrid>,
) {
    commands.spawn(Camera2d);

    let terrain_map = generate_terrain(42);
    spawn_tilemap(&mut commands, &mut images, &mut walkability, &terrain_map);
    commands.insert_resource(terrain_map);
}
