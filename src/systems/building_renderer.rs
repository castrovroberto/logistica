use bevy::prelude::*;
use bevy_ecs_tilemap::prelude::*;

use crate::building::{Building, BuildingKind, BuildingState};

/// Marker component so we know which sprite belongs to which building.
#[derive(Component)]
pub struct BuildingSprite;

/// Marker component for the text label showing the building name.
#[derive(Component)]
pub struct BuildingLabel;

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
