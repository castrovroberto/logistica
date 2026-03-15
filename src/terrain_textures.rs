use bevy::prelude::*;
use bevy::asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::types::TerrainType;

pub const TERRAIN_TYPES_COUNT: u32 = 9;

/// Generates an atlas image containing 64x32 isometric diamond tiles for each terrain.
pub fn generate_terrain_textures() -> Image {
    let tile_width = 64;
    let tile_height = 32;
    let width = tile_width * TERRAIN_TYPES_COUNT;
    let height = tile_height;

    let mut data = vec![0u8; (width * height * 4) as usize];

    for i in 0..TERRAIN_TYPES_COUNT {
        let terrain = terrain_from_index(i);
        let base_color = terrain.color();
        let (br, bg, bb) = color_to_u8(base_color);

        for y in 0..tile_height {
            for x in 0..tile_width {
                // Determine if inside isometric diamond
                // Center is (31.5, 15.5)
                let dx = x as f32 - 31.5;
                let dy = y as f32 - 15.5;
                let is_inside = (dx.abs() / 32.0 + dy.abs() / 16.0) <= 1.0;

                let px = i * tile_width + x;
                let idx = ((y * width + px) * 4) as usize;

                if is_inside {
                    let mut r = br;
                    let mut g = bg;
                    let mut b = bb;

                    // Apply simple procedural patterns
                    match terrain {
                        TerrainType::Water => {
                            if y % 4 == 0 && x % 8 > 2 {
                                r = r.saturating_add(30);
                                g = g.saturating_add(30);
                                b = b.saturating_add(30);
                            }
                        }
                        TerrainType::Fertile => {
                            if (x * y) % 7 == 0 {
                                r = r.saturating_sub(20);
                                g = g.saturating_sub(20);
                                b = b.saturating_sub(20);
                            }
                        }
                        TerrainType::Forest => {
                            if (x + y * 3) % 11 == 0 {
                                r = r.saturating_sub(40);
                                g = g.saturating_sub(40);
                                b = b.saturating_sub(40);
                            }
                        }
                        TerrainType::Sandy => {
                            if (x + y) % 5 == 0 {
                                r = r.saturating_sub(15);
                                g = g.saturating_sub(15);
                                b = b.saturating_sub(15);
                            }
                        }
                        TerrainType::Clay => {
                            if y % 3 == 0 {
                                r = r.saturating_sub(20);
                                g = g.saturating_sub(20);
                                b = b.saturating_sub(20);
                            }
                        }
                        TerrainType::Rocky => {
                            if (x * y) % 13 < 2 {
                                r = r.saturating_sub(50);
                                g = g.saturating_sub(50);
                                b = b.saturating_sub(50);
                            }
                        }
                        TerrainType::Wetland => {
                            if (x + y * 2) % 9 == 0 {
                                r = 0x5B;
                                g = 0x8F;
                                b = 0xA8;
                            } // Water dots
                        }
                        _ => {}
                    }

                    data[idx] = r;
                    data[idx + 1] = g;
                    data[idx + 2] = b;
                    data[idx + 3] = 255;
                } else {
                    // Transparent exterior (needed for isometric overlapping)
                    data[idx] = 0;
                    data[idx + 1] = 0;
                    data[idx + 2] = 0;
                    data[idx + 3] = 0;
                }
            }
        }
    }

    Image::new_fill(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

pub fn terrain_from_index(i: u32) -> TerrainType {
    match i {
        0 => TerrainType::Grass,
        1 => TerrainType::Fertile,
        2 => TerrainType::Wetland,
        3 => TerrainType::Sandy,
        4 => TerrainType::Clay,
        5 => TerrainType::Rocky,
        6 => TerrainType::Road,
        7 => TerrainType::Water,
        8 => TerrainType::Forest,
        _ => TerrainType::Grass,
    }
}

pub fn index_from_terrain(t: TerrainType) -> u32 {
    match t {
        TerrainType::Grass => 0,
        TerrainType::Fertile => 1,
        TerrainType::Wetland => 2,
        TerrainType::Sandy => 3,
        TerrainType::Clay => 4,
        TerrainType::Rocky => 5,
        TerrainType::Road => 6,
        TerrainType::Water => 7,
        TerrainType::Forest => 8,
    }
}

fn color_to_u8(c: Color) -> (u8, u8, u8) {
    let srgb = c.to_srgba();
    (
        (srgb.red * 255.0) as u8,
        (srgb.green * 255.0) as u8,
        (srgb.blue * 255.0) as u8,
    )
}
