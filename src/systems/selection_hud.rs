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
                padding: UiRect::all(Val::Px(14.0)),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                min_width: Val::Px(200.0),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.23, 0.18, 0.18, 0.88)),
            BorderColor::all(Color::srgba(0.60, 0.52, 0.38, 0.50)),
        ))
        .with_child((
            Text::new("Press 1\u{2013}0 to select a building"),
            TextFont {
                font_size: 16.0,
                ..default()
            },
            TextColor(Color::srgb(0.96, 0.90, 0.78)),
            SelectionHudText,
        ));
}

use bevy_ecs_tilemap::prelude::*;
use crate::map_and_terrain::TerrainMap;
use crate::tile::WalkabilityGrid;
use crate::types::GridPos;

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
    walkability: Res<WalkabilityGrid>,
    mut text_q: Query<&mut Text, With<SelectionHudText>>,
) {
    let Ok(mut text) = text_q.single_mut() else {
        return;
    };

    // 1. Determine hovered tile info
    let mut hovered_terrain_str = String::new();
    let mut hovered_coords_str = String::new();
    let mut hovered_walkable_str = String::new();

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
                                hovered_coords_str = format!("({}, {})", tile_pos.x, tile_pos.y);
                                let gp = GridPos::new(tile_pos.x, tile_pos.y);
                                hovered_walkable_str = if walkability.is_walkable(gp) {
                                    "\u{2705} Walkable".to_string()
                                } else {
                                    "\u{274C} Blocked".to_string()
                                };
                            }
                        }
                    }
                }
            }
        }
    }

    // Build the tile info line
    let tile_line = if hovered_terrain_str.is_empty() {
        "Tile: ---".to_string()
    } else {
        format!("Tile: {} {} {}", hovered_terrain_str, hovered_coords_str, hovered_walkable_str)
    };

    let Some(kind) = selection.kind else {
        text.0 = format!("{tile_line}\n\nPress 1\u{2013}0 or click toolbar to select");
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

    // Build inputs/outputs line
    let io_line = build_io_line(kind, &registry);

    text.0 = format!(
        "{tile_line}\n\n\u{1F3D7}\u{FE0F} {name}  [{key_hint}]\n{terrain_line}\nBuild: {ticks} ticks\n{io_line}"
    );
}

/// Builds a string describing inputs → outputs for a building.
fn build_io_line(kind: BuildingKind, registry: &BuildingRegistry) -> String {
    let Some(def) = registry.defs.get(&kind) else {
        return String::new();
    };

    if def.inputs.is_empty() && def.output.is_none() {
        return String::new();
    }

    let mut parts = Vec::new();

    if def.inputs.is_empty() {
        parts.push("(no inputs)".to_string());
    } else {
        let input_str: Vec<String> = def.inputs.iter()
            .map(|(item, qty)| format!("{} {:?}", qty, item))
            .collect();
        parts.push(input_str.join(" + "));
    }

    if let Some((item, qty)) = &def.output {
        parts.push(format!("\u{2192} {} {:?}", qty, item));
    }

    parts.join(" ")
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
