use bevy::prelude::*;

pub const MAP_WIDTH: u32 = 64;
pub const MAP_HEIGHT: u32 = 64;

/// Logical grid position (column, row). (0,0) = top-left.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component, Reflect)]
pub struct GridPos {
    pub x: u32,
    pub y: u32,
}

impl GridPos {
    pub fn new(x: u32, y: u32) -> Self {
        Self { x, y }
    }
}

/// Opaque job identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component, Reflect)]
pub struct JobId(pub u64);

/// All resource types that can be produced, carried, and consumed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Reflect)]
pub enum Item {
    Grain,
    Bread,
    Reeds,
    Sand,
    Clay,
    Wood,
    Paper,
    Glass,
    Pots,
    Firewood,
}

/// Terrain types for map tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Reflect, Default)]
pub enum TerrainType {
    #[default]
    Grass,
    Fertile,
    Wetland,
    Sandy,
    Clay,
    Rocky,
    Road,
    Water,
    Forest,
}

impl TerrainType {
    pub fn is_walkable(self) -> bool {
        matches!(
            self,
            TerrainType::Grass
                | TerrainType::Fertile
                | TerrainType::Sandy
                | TerrainType::Clay
                | TerrainType::Rocky
                | TerrainType::Road
                | TerrainType::Forest
        )
    }

    /// Returns a placeholder color for debug rendering.
    pub fn color(self) -> Color {
        match self {
            TerrainType::Grass => Color::srgb_u8(0xB8, 0xC9, 0x8A),
            TerrainType::Fertile => Color::srgb_u8(0x8B, 0xB0, 0x56),
            TerrainType::Wetland => Color::srgb_u8(0x6A, 0x8B, 0x7A),
            TerrainType::Sandy => Color::srgb_u8(0xE8, 0xD9, 0xA8),
            TerrainType::Clay => Color::srgb_u8(0xC4, 0xA0, 0x78),
            TerrainType::Rocky => Color::srgb_u8(0x88, 0x88, 0x88),
            TerrainType::Road => Color::srgb_u8(0xA0, 0x8B, 0x6F),
            TerrainType::Water => Color::srgb_u8(0x5B, 0x8F, 0xA8),
            TerrainType::Forest => Color::srgb_u8(0x5C, 0x7A, 0x3E),
        }
    }
}
