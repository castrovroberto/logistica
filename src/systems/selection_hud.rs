use bevy::prelude::*;

use crate::building::{BuildingKind, BuildingRegistry};
use crate::systems::placement::PlacementSelection;

/// Marker for the HUD text node.
#[derive(Component)]
pub struct SelectionHudText;

/// Spawns the HUD UI in the top-left corner.
pub fn setup_selection_hud(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(16.0),
                top: Val::Px(16.0),
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.75)),
        ))
        .with_child((
            Text::new("Press 1\u{2013}0 to select a building"),
            TextFont {
                font_size: 18.0,
                ..default()
            },
            TextColor(Color::srgb_u8(0xF5, 0xE6, 0xC8)),
            SelectionHudText,
        ));
}

use bevy_ecs_tilemap::prelude::*;
use crate::map_and_terrain::TerrainMap;

/// Updates the HUD text based on the current selection.
pub fn update_selection_hud(
    selection: Res<PlacementSelection>,
    registry: Res<BuildingRegistry>,
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    tilemap_q: Query<
        (
            &TilemapGridSize,
            &TilemapType,
            &TilemapSize,
            &Transform,
            &TilemapTileSize,
            &TilemapAnchor,
        ),
        With<TileStorage>,
    >,
    terrain_map: Res<TerrainMap>,
    mut text_q: Query<&mut Text, With<SelectionHudText>>,
) {
    let Ok(mut text) = text_q.single_mut() else {
        return;
    };

    // 1. Determine hovered terrain
    let mut hovered_terrain_str = "None".to_string();
    let window_res: Result<&Window, _> = windows.single();
    if let Ok(window) = window_res {
        let cursor_pos_opt: Option<Vec2> = window.cursor_position();
        if let Some(cursor_pos) = cursor_pos_opt {
            if let Ok((camera, cam_transform)) = camera_q.single() {
                if let Ok((grid_size, map_type, map_size, _map_transform, tile_size, anchor)) =
                    tilemap_q.single()
                {
                    let world_pos_res: Result<Vec2, _> = camera.viewport_to_world_2d(cam_transform, cursor_pos);
                    if let Ok(world_pos) = world_pos_res {
                        if let Some(tile_pos) = TilePos::from_world_pos(
                            &world_pos, map_size, grid_size, tile_size, map_type, anchor,
                        ) {
                            if tile_pos.x < crate::types::MAP_WIDTH && tile_pos.y < crate::types::MAP_HEIGHT {
                                let terrain = terrain_map.get(tile_pos.x, tile_pos.y);
                                hovered_terrain_str = format!("{:?}", terrain);
                            }
                        }
                    }
                }
            }
        }
    }

    let Some(kind) = selection.kind else {
        text.0 = format!("Hovered: {hovered_terrain_str}\n\nPress 1\u{2013}0 to select a building");
        return;
    };

    let name = format!("{:?}", kind);
    let terrain_line = match registry.required_terrain(kind) {
        Some(t) => format!("Requires: {:?}", t),
        None if kind == BuildingKind::Woodcutter => "Needs Forest within 4 tiles".into(),
        None => "Any walkable tile".into(),
    };
    let ticks = registry.construction_ticks(kind);
    let key_hint = kind_to_key(kind);

    text.0 = format!("Hovered: {hovered_terrain_str}\n\n{name}  [{key_hint}]\n{terrain_line}\nBuild: {ticks} ticks");
}

fn kind_to_key(kind: BuildingKind) -> &'static str {
    match kind {
        BuildingKind::Farm => "1",
        BuildingKind::ReedBed => "2",
        BuildingKind::Woodcutter => "3",
        BuildingKind::Bakery => "4",
        BuildingKind::PaperMill => "5",
        BuildingKind::Glassworks => "6",
        BuildingKind::Warehouse => "7",
        BuildingKind::CarrierDepot => "8",
        BuildingKind::ColonistHouse => "9",
        BuildingKind::SandPit => "0",
        _ => "?",
    }
}
