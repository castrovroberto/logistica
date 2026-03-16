use bevy::prelude::*;
use bevy_ecs_tilemap::prelude::*;

use crate::building::{Building, BuildingKind, BuildingState, ColonistHouse};
use crate::desirability::DesirabilityMap;
use crate::inventory::Inventory;
use crate::map_and_terrain::TerrainMap;
use crate::systems::toast::{ToastEvent, ToastKind};
use crate::tile::WalkabilityGrid;
use crate::types::GridPos;
use crate::building::BuildingRegistry;

/// Message emitted when a building is placed or removed, triggering path recomputation.
#[derive(Message, Debug, Clone)]
pub struct MapChangedEvent;

/// Resource holding the currently selected building kind for placement.
#[derive(Resource, Default)]
pub struct PlacementSelection {
    pub kind: Option<BuildingKind>,
}

/// Reads mouse clicks, validates placement, and spawns building entities.
pub fn building_placement_system(
    mut commands: Commands,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    tilemap_q: Query<(&TilemapGridSize, &TilemapType, &TilemapSize, &Transform, &TilemapTileSize), With<TileStorage>>,
    existing_buildings: Query<&Building>,
    terrain_map: Res<TerrainMap>,
    mut walkability: ResMut<WalkabilityGrid>,
    mut desirability: ResMut<DesirabilityMap>,
    registry: Res<BuildingRegistry>,
    selection: Res<PlacementSelection>,
    mut map_changed: MessageWriter<MapChangedEvent>,
    mut toast_writer: MessageWriter<ToastEvent>,
) {
    let Some(kind) = selection.kind else { return };

    // Number keys 1–9 are handled by selection system (not here).
    // Left-click to place.
    if !mouse_buttons.just_pressed(MouseButton::Left) {
        return;
    }
    // Shift-click or right-click cancelled — handled elsewhere.
    if keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight) {
        return;
    }

    let Ok(window): Result<&Window, _> = windows.single() else { return };
    let Some(cursor_pos): Option<Vec2> = window.cursor_position() else { return };
    let Ok((camera, cam_transform)) = camera_q.single() else { return };
    let Ok((grid_size, map_type, map_size, _map_transform, tile_size)) = tilemap_q.single() else {
        return;
    };

    // Convert cursor → world space
    let Ok(world_pos): Result<Vec2, _> = camera.viewport_to_world_2d(cam_transform, cursor_pos) else {
        return;
    };

    // Convert world → tile grid position
    let tile_pos = TilePos::from_world_pos(
        &world_pos,
        map_size,
        grid_size,
        tile_size,
        map_type,
        &TilemapAnchor::Center,
    );
    let Some(tile_pos) = tile_pos else { return };
    let gp = GridPos::new(tile_pos.x, tile_pos.y);

    // --- Validation ---

    // 1. In bounds
    if gp.x >= crate::types::MAP_WIDTH || gp.y >= crate::types::MAP_HEIGHT {
        toast_writer.write(ToastEvent {
            text: format!("Out of bounds ({}, {})", gp.x, gp.y),
            kind: ToastKind::Error,
        });
        return;
    }

    // 2. Terrain requirement
    if let Some(required) = registry.required_terrain(kind) {
        let actual = terrain_map.get(gp.x, gp.y);
        if actual != required {
            toast_writer.write(ToastEvent {
                text: format!("{:?} requires {:?} terrain, this tile is {:?}", kind, required, actual),
                kind: ToastKind::Error,
            });
            return;
        }
    }

    // 3. No overlap with existing building
    for b in existing_buildings.iter() {
        if b.pos == gp {
            toast_writer.write(ToastEvent {
                text: format!("Tile ({}, {}) is already occupied", gp.x, gp.y),
                kind: ToastKind::Error,
            });
            return;
        }
    }

    // 4. Tile must currently be walkable (not Water/Wetland base terrain)
    if !walkability.is_walkable(gp) {
        toast_writer.write(ToastEvent {
            text: "Cannot build on water or wetland".to_string(),
            kind: ToastKind::Error,
        });
        return;
    }

    // Special check for Woodcutter: must have at least one Forest tile within radius 4
    if kind == BuildingKind::Woodcutter {
        let has_forest = check_forest_adjacency(&terrain_map, gp, 4);
        if !has_forest {
            toast_writer.write(ToastEvent {
                text: "Woodcutter needs Forest within 4 tiles".to_string(),
                kind: ToastKind::Error,
            });
            return;
        }
    }

    // --- Spawn building entity ---

    let construction_ticks = registry.construction_ticks(kind);
    let caps = registry.inventory_caps(kind);

    let mut entity_commands = commands.spawn((
        Building {
            kind,
            pos: gp,
            state: BuildingState::UnderConstruction {
                progress: 0,
                required: construction_ticks,
            },
        },
        Inventory::new(caps),
        gp,
        // Visual placeholder — sprite will be added by a render system
    ));

    if kind == BuildingKind::ColonistHouse {
        entity_commands.insert(ColonistHouse::default());
    }

    // Mark tile as non-walkable (buildings block movement)
    walkability.set(gp, false);

    // Update desirability map
    desirability.recalculate(&existing_buildings.iter().collect::<Vec<_>>());

    map_changed.write(MapChangedEvent);

    toast_writer.write(ToastEvent {
        text: format!("Placed {:?} at ({}, {})", kind, gp.x, gp.y),
        kind: ToastKind::Success,
    });
}

/// Returns true if any tile within `radius` of `center` is Forest.
fn check_forest_adjacency(terrain: &TerrainMap, center: GridPos, radius: u32) -> bool {
    let r = radius as i64;
    let cx = center.x as i64;
    let cy = center.y as i64;
    for dy in -r..=r {
        for dx in -r..=r {
            let x = cx + dx;
            let y = cy + dy;
            if x < 0 || y < 0 {
                continue;
            }
            if terrain.get(x as u32, y as u32) == crate::types::TerrainType::Forest {
                return true;
            }
        }
    }
    false
}

/// Public re-export for use by the placement preview system.
pub fn check_forest_adjacency_pub(terrain: &TerrainMap, center: GridPos, radius: u32) -> bool {
    check_forest_adjacency(terrain, center, radius)
}

/// System to cycle the selected building with number keys.
pub fn placement_selection_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut selection: ResMut<PlacementSelection>,
) {
    let new_kind = if keyboard.just_pressed(KeyCode::Digit1) {
        Some(BuildingKind::Farm)
    } else if keyboard.just_pressed(KeyCode::Digit2) {
        Some(BuildingKind::ReedBed)
    } else if keyboard.just_pressed(KeyCode::Digit3) {
        Some(BuildingKind::Woodcutter)
    } else if keyboard.just_pressed(KeyCode::Digit4) {
        Some(BuildingKind::Bakery)
    } else if keyboard.just_pressed(KeyCode::Digit5) {
        Some(BuildingKind::PaperMill)
    } else if keyboard.just_pressed(KeyCode::Digit6) {
        Some(BuildingKind::Glassworks)
    } else if keyboard.just_pressed(KeyCode::Digit7) {
        Some(BuildingKind::Warehouse)
    } else if keyboard.just_pressed(KeyCode::Digit8) {
        Some(BuildingKind::CarrierDepot)
    } else if keyboard.just_pressed(KeyCode::Digit9) {
        Some(BuildingKind::ColonistHouse)
    } else if keyboard.just_pressed(KeyCode::Digit0) {
        Some(BuildingKind::SandPit)
    } else if keyboard.just_pressed(KeyCode::Escape) {
        None
    } else {
        return;
    };

    selection.kind = new_kind;
    info!("Selected building: {:?}", new_kind);
}
