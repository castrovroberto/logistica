use bevy::prelude::*;
use bevy_ecs_tilemap::prelude::*;
use crate::terrain_textures::{generate_terrain_textures, index_from_terrain};
use crate::types::{GridPos, MAP_WIDTH, MAP_HEIGHT, TerrainType};
use crate::tile::{Tile, WalkabilityGrid};

/// Seed-based terrain map. Index: y * width + x.
#[derive(Resource)]
pub struct TerrainMap {
    pub width: u32,
    pub height: u32,
    pub tiles: Vec<TerrainType>,
}

impl TerrainMap {
    fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            tiles: vec![TerrainType::Grass; (width * height) as usize],
        }
    }

    pub fn get(&self, x: u32, y: u32) -> TerrainType {
        if x < self.width && y < self.height {
            self.tiles[(y * self.width + x) as usize]
        } else {
            TerrainType::Grass
        }
    }

    fn set(&mut self, x: u32, y: u32, t: TerrainType) {
        if x < self.width && y < self.height {
            self.tiles[(y * self.width + x) as usize] = t;
        }
    }

    fn is_in_starting_zone(&self, x: u32, y: u32) -> bool {
        let cx = self.width / 2;
        let cy = self.height / 2;
        x >= cx.saturating_sub(5)
            && x < cx + 5
            && y >= cy.saturating_sub(5)
            && y < cy + 5
    }
}

/// Simple LCG pseudo-random number generator (no external deps needed).
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x9e3779b97f4a7c15)
    }

    fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) ^ self.0) as u32
    }

    fn range(&mut self, lo: u32, hi: u32) -> u32 {
        lo + self.next_u32() % (hi - lo)
    }
}

/// Generate terrain from a seed integer.
pub fn generate_terrain(seed: u64) -> TerrainMap {
    let mut map = TerrainMap::new(MAP_WIDTH, MAP_HEIGHT);
    let mut rng = Rng::new(seed);

    // 1. Water rivers (1–2 rivers running edge-to-edge horizontally)
    let river_count = rng.range(1, 3);
    let mut water_tiles: Vec<(u32, u32)> = Vec::new();

    for _ in 0..river_count {
        let row = rng.range(5, MAP_HEIGHT - 10);
        let mut y = row;
        for x in 0..MAP_WIDTH {
            if !map.is_in_starting_zone(x, y) {
                map.set(x, y, TerrainType::Water);
                water_tiles.push((x, y));
            }
            // Meander slightly
            let r = rng.range(0, 4);
            if r == 0 && y > 1 {
                y -= 1;
            } else if r == 1 && y < MAP_HEIGHT - 2 {
                y += 1;
            }
        }
    }

    // 2. Wetland adjacent to water (2–4 patches)
    let wetland_count = rng.range(2, 5);
    for _ in 0..wetland_count {
        if water_tiles.is_empty() {
            break;
        }
        let idx = rng.range(0, water_tiles.len() as u32) as usize;
        let (wx, wy) = water_tiles[idx];
        let size = rng.range(3, 9);
        place_blob(&mut map, &mut rng, wx, wy, size, TerrainType::Wetland, true);
    }

    // 3. Fertile near water (2–4 patches, within 5 of water/wetland)
    let fertile_count = rng.range(2, 5);
    for _ in 0..fertile_count {
        if water_tiles.is_empty() {
            break;
        }
        let idx = rng.range(0, water_tiles.len() as u32) as usize;
        let (wx, wy) = water_tiles[idx];
        let ox = (rng.range(0, 11) as i32) - 5;
        let oy = (rng.range(0, 11) as i32) - 5;
        let fx = (wx as i32 + ox).clamp(0, MAP_WIDTH as i32 - 1) as u32;
        let fy = (wy as i32 + oy).clamp(0, MAP_HEIGHT as i32 - 1) as u32;
        let size = rng.range(4, 11);
        place_blob_on_grass(&mut map, &mut rng, fx, fy, size, TerrainType::Fertile);
    }

    // 4. Sandy patches (1–3), not adjacent to water
    let sandy_count = rng.range(1, 4);
    for _ in 0..sandy_count {
        let x = rng.range(5, MAP_WIDTH - 5);
        let y = rng.range(5, MAP_HEIGHT - 5);
        if !near_water(&map, x, y, 3) && !map.is_in_starting_zone(x, y) {
            let size = rng.range(4, 13);
            place_blob_on_grass(&mut map, &mut rng, x, y, size, TerrainType::Sandy);
        }
    }

    // 5. Clay patches (1–3), not adjacent to water
    let clay_count = rng.range(1, 4);
    for _ in 0..clay_count {
        let x = rng.range(5, MAP_WIDTH - 5);
        let y = rng.range(5, MAP_HEIGHT - 5);
        if !near_water(&map, x, y, 3) && !map.is_in_starting_zone(x, y) {
            let size = rng.range(4, 11);
            place_blob_on_grass(&mut map, &mut rng, x, y, size, TerrainType::Clay);
        }
    }

    // 6. Rocky boulders (2–6), scattered, avoid starting zone
    let rocky_count = rng.range(2, 7);
    for _ in 0..rocky_count {
        let x = rng.range(2, MAP_WIDTH - 2);
        let y = rng.range(2, MAP_HEIGHT - 2);
        if !map.is_in_starting_zone(x, y) {
            let size = rng.range(1, 5);
            place_blob_on_grass(&mut map, &mut rng, x, y, size, TerrainType::Rocky);
        }
    }

    // 7. Forest blobs (3–6), prefer edges
    let forest_count = rng.range(3, 7);
    for _ in 0..forest_count {
        // Bias toward edges: pick from outer 20% on at least one axis
        let x = {
            let v = rng.range(0, MAP_WIDTH);
            if v > MAP_WIDTH / 5 && v < 4 * MAP_WIDTH / 5 {
                // reroll toward an edge
                if rng.range(0, 2) == 0 { rng.range(0, MAP_WIDTH / 5) } else { rng.range(4 * MAP_WIDTH / 5, MAP_WIDTH) }
            } else {
                v
            }
        };
        let y = rng.range(0, MAP_HEIGHT);
        let size = rng.range(6, 21);
        place_blob_on_grass(&mut map, &mut rng, x, y, size, TerrainType::Forest);
    }

    // 8. Enforce starting zone: 10×10 center must be Grass
    let cx = MAP_WIDTH / 2;
    let cy = MAP_HEIGHT / 2;
    for dy in 0..10u32 {
        for dx in 0..10u32 {
            let x = cx.saturating_sub(5) + dx;
            let y = cy.saturating_sub(5) + dy;
            map.set(x, y, TerrainType::Grass);
        }
    }

    map
}

fn place_blob(
    map: &mut TerrainMap,
    rng: &mut Rng,
    cx: u32,
    cy: u32,
    size: u32,
    terrain: TerrainType,
    on_grass_only: bool,
) {
    let mut x = cx as i32;
    let mut y = cy as i32;
    for _ in 0..size {
        if x >= 0 && y >= 0 && x < MAP_WIDTH as i32 && y < MAP_HEIGHT as i32 {
            let gx = x as u32;
            let gy = y as u32;
            if !map.is_in_starting_zone(gx, gy) {
                if !on_grass_only || map.get(gx, gy) == TerrainType::Grass {
                    map.set(gx, gy, terrain);
                }
            }
        }
        let dir = rng.range(0, 4);
        match dir {
            0 => x += 1,
            1 => x -= 1,
            2 => y += 1,
            _ => y -= 1,
        }
        x = x.clamp(0, MAP_WIDTH as i32 - 1);
        y = y.clamp(0, MAP_HEIGHT as i32 - 1);
    }
}

fn place_blob_on_grass(
    map: &mut TerrainMap,
    rng: &mut Rng,
    cx: u32,
    cy: u32,
    size: u32,
    terrain: TerrainType,
) {
    place_blob(map, rng, cx, cy, size, terrain, true);
}

fn near_water(map: &TerrainMap, cx: u32, cy: u32, radius: u32) -> bool {
    let x0 = cx.saturating_sub(radius);
    let y0 = cy.saturating_sub(radius);
    let x1 = (cx + radius).min(MAP_WIDTH - 1);
    let y1 = (cy + radius).min(MAP_HEIGHT - 1);
    for y in y0..=y1 {
        for x in x0..=x1 {
            if map.get(x, y) == TerrainType::Water {
                return true;
            }
        }
    }
    false
}

/// Spawns the tilemap entities using bevy_ecs_tilemap.
pub fn spawn_tilemap(
    commands: &mut Commands,
    images: &mut ResMut<Assets<Image>>,
    walkability: &mut WalkabilityGrid,
    terrain_map: &TerrainMap,
) {
    let texture_handle: Handle<Image> = images.add(generate_terrain_textures());

    let map_size = TilemapSize {
        x: MAP_WIDTH,
        y: MAP_HEIGHT,
    };

    let mut tile_storage = TileStorage::empty(map_size);
    let tilemap_entity = commands.spawn_empty().id();
    let tilemap_id = TilemapId(tilemap_entity);

    for y in 0..MAP_HEIGHT {
        for x in 0..MAP_WIDTH {
            let terrain = terrain_map.get(x, y);
            let pos = GridPos::new(x, y);
            let tile_pos = TilePos { x, y };

            let tile_entity = commands
                .spawn((
                    TileBundle {
                        position: tile_pos,
                        tilemap_id,
                        texture_index: TileTextureIndex(index_from_terrain(terrain)),
                        color: TileColor(Color::WHITE), // Base image already has color
                        ..Default::default()
                    },
                    Tile { pos, terrain },
                ))
                .id();

            tile_storage.set(&tile_pos, tile_entity);

            if !terrain.is_walkable() {
                walkability.set(pos, false);
            }
        }
    }

    // Isometric diamond tiles: 64×32 px
    let tile_size = TilemapTileSize { x: 64.0, y: 32.0 };
    let grid_size = TilemapGridSize { x: 64.0, y: 32.0 };
    let map_type = TilemapType::Isometric(IsoCoordSystem::Diamond);

    commands.entity(tilemap_entity).insert(TilemapBundle {
        grid_size,
        size: map_size,
        storage: tile_storage,
        texture: TilemapTexture::Single(texture_handle),
        tile_size,
        map_type,
        anchor: TilemapAnchor::Center,
        ..Default::default()
    });
}
