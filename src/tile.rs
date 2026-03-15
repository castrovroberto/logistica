use bevy::prelude::*;
use crate::types::{GridPos, MAP_WIDTH, MAP_HEIGHT, TerrainType};

/// Component attached to each tile entity.
#[derive(Component, Debug, Clone)]
pub struct Tile {
    pub pos: GridPos,
    pub terrain: TerrainType,
}

/// Resource: flat boolean grid — true = carrier can walk here.
#[derive(Resource, Debug)]
pub struct WalkabilityGrid {
    pub width: u32,
    pub height: u32,
    pub cells: Vec<bool>,
}

impl WalkabilityGrid {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            cells: vec![true; (width * height) as usize],
        }
    }

    fn index(&self, pos: GridPos) -> Option<usize> {
        if pos.x < self.width && pos.y < self.height {
            Some((pos.y * self.width + pos.x) as usize)
        } else {
            None
        }
    }

    pub fn is_walkable(&self, pos: GridPos) -> bool {
        self.index(pos).map(|i| self.cells[i]).unwrap_or(false)
    }

    pub fn set(&mut self, pos: GridPos, walkable: bool) {
        if let Some(i) = self.index(pos) {
            self.cells[i] = walkable;
        }
    }
}

impl Default for WalkabilityGrid {
    fn default() -> Self {
        Self::new(MAP_WIDTH, MAP_HEIGHT)
    }
}

/// Returns the movement cost for a terrain type (used by A*).
pub fn tile_move_cost(terrain: TerrainType) -> f32 {
    match terrain {
        TerrainType::Road => 0.75,
        TerrainType::Grass | TerrainType::Fertile => 1.0,
        TerrainType::Sandy | TerrainType::Clay | TerrainType::Forest => 1.25,
        TerrainType::Rocky => 1.5,
        TerrainType::Water | TerrainType::Wetland => f32::INFINITY,
    }
}
