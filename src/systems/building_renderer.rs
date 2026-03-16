use bevy::prelude::*;
use bevy_ecs_tilemap::prelude::*;

use crate::building::{Building, BuildingKind, BuildingState};

/// Marker component so we know which sprite belongs to which building.
#[derive(Component)]
pub struct BuildingSprite;

/// Marker component for the text label showing the building name.
#[derive(Component)]
pub struct BuildingLabel;

/// Marker component for the progress bar background.
#[derive(Component)]
pub struct ProgressBarBg;

/// Marker component for the progress bar fill.
#[derive(Component)]
pub struct ProgressBarFill {
    pub building_entity: Entity,
}

/// Spawns a colored rectangle sprite for newly placed buildings (no sprite yet).
pub fn spawn_building_sprites(
    mut commands: Commands,
    new_buildings: Query<(Entity, &Building), Added<Building>>,
    tilemap_q: Query<(&TilemapGridSize, &TilemapType, &TilemapSize, &Transform, &TilemapTileSize, &TilemapAnchor), With<TileStorage>>,
) {
    let Ok((grid_size, map_type, map_size, map_transform, tile_size, anchor)) = tilemap_q.single() else {
        return;
    };

    for (entity, building) in new_buildings.iter() {
        let tile_pos = TilePos {
            x: building.pos.x,
            y: building.pos.y,
        };
        let world_pos = tile_pos.center_in_world(map_size, grid_size, tile_size, map_type, anchor);
        // Adjust by map transform (anchor offset)
        let world_pos: Vec3 = map_transform.transform_point(world_pos.extend(0.0));

        let color = match building.state {
            BuildingState::UnderConstruction { .. } => BuildingKind::blueprint_color(),
            _ => building.kind.debug_color(),
        };

        let sprite_entity = commands
            .spawn((
                Sprite {
                    color,
                    custom_size: Some(Vec2::new(48.0, 24.0)),
                    ..default()
                },
                Transform::from_xyz(world_pos.x, world_pos.y + 16.0, 1.0),
                BuildingSprite,
            ))
            .id();

        let text_string = match building.state {
            BuildingState::UnderConstruction { progress, required } => {
                format!("{:?} ({}/{})", building.kind, progress, required)
            }
            _ => format!("{:?}", building.kind),
        };

        let label_entity = commands
            .spawn((
                bevy::sprite::Text2d::new(text_string),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                Transform::from_xyz(0.0, 24.0, 2.0),
                BuildingLabel,
            ))
            .id();

        commands.entity(sprite_entity).add_child(label_entity);
        commands.entity(entity).add_child(sprite_entity);
    }
}

/// Updates sprite color when a building's state changes (construction → active).
pub fn update_building_sprites(
    building_q: Query<(&Building, &Children), Changed<Building>>,
    mut sprite_q: Query<&mut Sprite, With<BuildingSprite>>,
) {
    for (building, children) in building_q.iter() {
        let color = match building.state {
            BuildingState::UnderConstruction { .. } => BuildingKind::blueprint_color(),
            BuildingState::Active => building.kind.debug_color(),
            BuildingState::Stalled { .. } => Color::srgb_u8(0xC4, 0x45, 0x36), // vermillion stall
        };
        for child in children.iter() {
            if let Ok(mut sprite) = sprite_q.get_mut(child) {
                sprite.color = color;
            }
        }
    }
}

/// Updates the text label when a building's state changes.
pub fn update_building_labels(
    building_q: Query<(&Building, &Children), Changed<Building>>,
    sprite_q: Query<&Children, With<BuildingSprite>>,
    mut text_q: Query<&mut bevy::sprite::Text2d, With<BuildingLabel>>,
) {
    for (building, children) in building_q.iter() {
        let text_string = match building.state {
            BuildingState::UnderConstruction { progress, required } => {
                format!("{:?} ({}/{})", building.kind, progress, required)
            }
            _ => format!("{:?}", building.kind),
        };
        for child in children.iter() {
            if let Ok(sprite_children) = sprite_q.get(child) {
                for sprite_child in sprite_children.iter() {
                    if let Ok(mut text) = text_q.get_mut(sprite_child) {
                        text.0 = text_string.clone();
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Construction Progress Bars
// ---------------------------------------------------------------------------

const BAR_WIDTH: f32 = 40.0;
const BAR_HEIGHT: f32 = 5.0;

/// Spawns progress bars below newly placed buildings that are under construction.
pub fn spawn_progress_bars(
    mut commands: Commands,
    new_buildings: Query<(Entity, &Building), Added<Building>>,
    tilemap_q: Query<
        (&TilemapGridSize, &TilemapType, &TilemapSize, &Transform, &TilemapTileSize, &TilemapAnchor),
        With<TileStorage>,
    >,
) {
    let Ok((grid_size, map_type, map_size, map_transform, tile_size, anchor)) = tilemap_q.single()
    else {
        return;
    };

    for (entity, building) in new_buildings.iter() {
        if !matches!(building.state, BuildingState::UnderConstruction { .. }) {
            continue;
        }

        let tile_pos = TilePos {
            x: building.pos.x,
            y: building.pos.y,
        };
        let world_pos = tile_pos.center_in_world(map_size, grid_size, tile_size, map_type, anchor);
        let world_pos: Vec3 = map_transform.transform_point(world_pos.extend(0.0));

        // Background bar (dark)
        let bg_entity = commands
            .spawn((
                Sprite {
                    color: Color::srgba(0.0, 0.0, 0.0, 0.60),
                    custom_size: Some(Vec2::new(BAR_WIDTH, BAR_HEIGHT)),
                    ..default()
                },
                Transform::from_xyz(world_pos.x, world_pos.y + 4.0, 1.5),
                ProgressBarBg,
            ))
            .id();

        // Fill bar (colored, starts at 0 width)
        let fill_entity = commands
            .spawn((
                Sprite {
                    color: Color::srgb_u8(0x7E, 0xB8, 0xDA), // blueprint blue
                    custom_size: Some(Vec2::new(0.0, BAR_HEIGHT - 2.0)),
                    ..default()
                },
                Transform::from_xyz(0.0, 0.0, 0.1),
                ProgressBarFill {
                    building_entity: entity,
                },
            ))
            .id();

        commands.entity(bg_entity).add_child(fill_entity);
        // Store the bg entity on the building so we can clean it up
        commands.entity(entity).add_child(bg_entity);
    }
}

/// Updates progress bar fill width and removes bars when construction completes.
pub fn update_progress_bars(
    mut commands: Commands,
    building_q: Query<(&Building, &Children)>,
    mut fill_q: Query<(&ProgressBarFill, &mut Sprite)>,
    bg_q: Query<Entity, With<ProgressBarBg>>,
) {
    // Update fill widths
    for (fill, mut sprite) in fill_q.iter_mut() {
        let Ok((building, _)) = building_q.get(fill.building_entity) else {
            continue;
        };

        match building.state {
            BuildingState::UnderConstruction { progress, required } => {
                let ratio = progress as f32 / required as f32;
                let fill_width = (BAR_WIDTH - 2.0) * ratio;
                sprite.custom_size = Some(Vec2::new(fill_width, BAR_HEIGHT - 2.0));

                // Transition color from pale blue to green as progress increases
                let r = (0x7E as f32 * (1.0 - ratio) + 0x4E as f32 * ratio) as u8;
                let g = (0xB8 as f32 * (1.0 - ratio) + 0xCD as f32 * ratio) as u8;
                let b = (0xDA as f32 * (1.0 - ratio) + 0x80 as f32 * ratio) as u8;
                sprite.color = Color::srgb_u8(r, g, b);
            }
            _ => {}
        }
    }

    // Despawn progress bars for completed buildings
    for (building, children) in building_q.iter() {
        if matches!(building.state, BuildingState::UnderConstruction { .. }) {
            continue;
        }
        for child in children.iter() {
            if bg_q.get(child).is_ok() {
                commands.entity(child).despawn();
            }
        }
    }
}
