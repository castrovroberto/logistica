use bevy::prelude::*;

use crate::building::Building;
use crate::types::{GridPos, MAP_HEIGHT, MAP_WIDTH};

/// Simple desirability score per tile. Higher = more attractive for building.
/// Recalculated whenever buildings are placed or demolished.
#[derive(Debug, Resource)]
pub struct DesirabilityMap {
    pub width: u32,
    pub height: u32,
    pub scores: Vec<f32>,
}

impl Default for DesirabilityMap {
    fn default() -> Self {
        Self {
            width: MAP_WIDTH,
            height: MAP_HEIGHT,
            scores: vec![0.0; (MAP_WIDTH * MAP_HEIGHT) as usize],
        }
    }
}

impl DesirabilityMap {
    fn index(&self, pos: GridPos) -> Option<usize> {
        if pos.x < self.width && pos.y < self.height {
            Some((pos.y * self.width + pos.x) as usize)
        } else {
            None
        }
    }

    pub fn get(&self, pos: GridPos) -> f32 {
        self.index(pos).map(|i| self.scores[i]).unwrap_or(0.0)
    }

    /// Recalculate desirability based on current building positions.
    /// Simple implementation: every building adds +1 score to tiles within radius 5.
    pub fn recalculate(&mut self, buildings: &[&Building]) {
        self.scores.fill(0.0);
        let radius = 5i64;
        for building in buildings {
            let cx = building.pos.x as i64;
            let cy = building.pos.y as i64;
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    let x = cx + dx;
                    let y = cy + dy;
                    if x < 0 || y < 0 || x >= self.width as i64 || y >= self.height as i64 {
                        continue;
                    }
                    let pos = GridPos::new(x as u32, y as u32);
                    if let Some(i) = self.index(pos) {
                        let dist = ((dx * dx + dy * dy) as f32).sqrt();
                        self.scores[i] += (radius as f32 - dist).max(0.0);
                    }
                }
            }
        }
    }
}
