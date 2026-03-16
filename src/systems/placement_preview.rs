use bevy::prelude::*;
use bevy_ecs_tilemap::prelude::*;

use crate::building::{Building, BuildingRegistry};
use crate::map_and_terrain::TerrainMap;
use crate::systems::placement::PlacementSelection;
use crate::tile::WalkabilityGrid;
use crate::types::GridPos;

/// Marker for the placement ghost sprite.
#[derive(Component)]
pub struct PlacementGhost;

/// Spawns the ghost entity once at startup.
pub fn setup_placement_ghost(mut commands: Commands) {
    commands.spawn((
        Sprite {
            color: Color::srgba(0.0, 1.0, 0.0, 0.0), // invisible until selection
            custom_size: Some(Vec2::new(48.0, 24.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 2.0),
        Visibility::Hidden,
        PlacementGhost,
    ));
}

/// Moves the ghost to the hovered tile and colors it green/red based on validity.
/// Includes a pulsing alpha animation for visual feedback.
pub fn update_placement_ghost(
    selection: Res<PlacementSelection>,
    time: Res<Time>,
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
    existing_buildings: Query<&Building>,
    terrain_map: Res<TerrainMap>,
    walkability: Res<WalkabilityGrid>,
    registry: Res<BuildingRegistry>,
    mut ghost_q: Query<
        (&mut Sprite, &mut Transform, &mut Visibility),
        (With<PlacementGhost>, Without<TileStorage>),
    >,
) {
    let Ok((mut sprite, mut ghost_transform, mut visibility)) = ghost_q.single_mut() else {
        return;
    };

    // Hide ghost if no building selected
    let Some(kind) = selection.kind else {
        *visibility = Visibility::Hidden;
        return;
    };

    let Ok(window): Result<&Window, _> = windows.single() else {
        return;
    };
    let Some(cursor_pos): Option<Vec2> = window.cursor_position() else {
        *visibility = Visibility::Hidden;
        return;
    };
    let Ok((camera, cam_transform)) = camera_q.single() else {
        return;
    };
    let Ok((grid_size, map_type, map_size, map_transform, tile_size, anchor)) =
        tilemap_q.single()
    else {
        return;
    };

    let Ok(world_pos): Result<Vec2, _> =
        camera.viewport_to_world_2d(cam_transform, cursor_pos)
    else {
        *visibility = Visibility::Hidden;
        return;
    };

    let tile_pos = TilePos::from_world_pos(
        &world_pos, map_size, grid_size, tile_size, map_type, anchor,
    );
    let Some(tile_pos) = tile_pos else {
        *visibility = Visibility::Hidden;
        return;
    };

    let gp = GridPos::new(tile_pos.x, tile_pos.y);

    // Position the ghost
    let center = tile_pos.center_in_world(map_size, grid_size, tile_size, map_type, anchor);
    let center3: Vec3 = map_transform.transform_point(center.extend(0.0));
    ghost_transform.translation = Vec3::new(center3.x, center3.y + 16.0, 2.0);
    *visibility = Visibility::Visible;

    // Determine validity
    let mut valid = true;

    // Out of bounds
    if gp.x >= crate::types::MAP_WIDTH || gp.y >= crate::types::MAP_HEIGHT {
        valid = false;
    }

    // Terrain requirement
    if valid {
        if let Some(required) = registry.required_terrain(kind) {
            if terrain_map.get(gp.x, gp.y) != required {
                valid = false;
            }
        }
    }

    // Overlap
    if valid {
        for b in existing_buildings.iter() {
            if b.pos == gp {
                valid = false;
                break;
            }
        }
    }

    // Walkability
    if valid && !walkability.is_walkable(gp) {
        valid = false;
    }

    // Woodcutter forest check
    if valid && kind == crate::building::BuildingKind::Woodcutter {
        let has_forest = crate::systems::placement::check_forest_adjacency_pub(&terrain_map, gp, 4);
        if !has_forest {
            valid = false;
        }
    }

    // Pulsing alpha animation (sine wave between 0.25 and 0.55)
    let t = time.elapsed_secs();
    let pulse = 0.40 + 0.15 * (t * 4.0).sin();

    // Scale-up on valid tiles for tactile feedback
    if valid {
        ghost_transform.scale = Vec3::splat(1.05 + 0.03 * (t * 3.0).sin());
    } else {
        ghost_transform.scale = Vec3::ONE;
    }

    sprite.color = if valid {
        Color::srgba(0.0, 0.9, 0.0, pulse)
    } else {
        Color::srgba(0.9, 0.0, 0.0, pulse * 0.8)
    };
}
