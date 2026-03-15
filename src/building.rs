use std::collections::HashMap;

use bevy::prelude::*;

use crate::types::{Item, TerrainType};

// ---------------------------------------------------------------------------
// BuildingKind
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Reflect)]
pub enum BuildingKind {
    // Extractors (no input required)
    Farm,
    ReedBed,
    SandPit,
    ClayPit,
    Woodcutter,
    // Processors
    Bakery,
    PaperMill,
    Glassworks,
    Potter,
    // Housing
    ColonistHouse,
    ScientistHouse,
    // Science
    Laboratory,
    // Infrastructure
    Warehouse,
    CarrierDepot,
}

impl BuildingKind {
    /// Placeholder color for debug rendering, per building category.
    pub fn debug_color(self) -> Color {
        match self {
            // Extractors — earthy greens/browns
            BuildingKind::Farm => Color::srgb_u8(0x8B, 0xB0, 0x56),
            BuildingKind::ReedBed => Color::srgb_u8(0x6A, 0x8B, 0x7A),
            BuildingKind::SandPit => Color::srgb_u8(0xE8, 0xD9, 0xA8),
            BuildingKind::ClayPit => Color::srgb_u8(0xC4, 0xA0, 0x78),
            BuildingKind::Woodcutter => Color::srgb_u8(0x5C, 0x7A, 0x3E),
            // Processors — warm amber/brick
            BuildingKind::Bakery => Color::srgb_u8(0xE8, 0x91, 0x3A),
            BuildingKind::PaperMill => Color::srgb_u8(0xD4, 0xC8, 0x9A),
            BuildingKind::Glassworks => Color::srgb_u8(0xE8, 0xB8, 0x50),
            BuildingKind::Potter => Color::srgb_u8(0xB8, 0x70, 0x50),
            // Housing — warm parchment
            BuildingKind::ColonistHouse => Color::srgb_u8(0xD4, 0xB8, 0x8A),
            BuildingKind::ScientistHouse => Color::srgb_u8(0xC8, 0xC0, 0xD8),
            // Science — teal glow
            BuildingKind::Laboratory => Color::srgb_u8(0x4E, 0xCD, 0xC4),
            // Infrastructure — grey-tan
            BuildingKind::Warehouse => Color::srgb_u8(0xA0, 0x90, 0x78),
            BuildingKind::CarrierDepot => Color::srgb_u8(0x88, 0x88, 0x99),
        }
    }

    /// Blueprint wireframe color (under construction).
    pub fn blueprint_color() -> Color {
        Color::srgb_u8(0x7E, 0xB8, 0xDA)
    }
}

// ---------------------------------------------------------------------------
// BuildingState / StallReason
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum StallReason {
    MissingInput(Item),
    OutputFull(Item),
    UnitAbsent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum BuildingState {
    /// Production running normally.
    Active,
    /// Production paused.
    Stalled { reason: StallReason },
    /// Timer-based construction (no builder unit in Tier 1).
    UnderConstruction { progress: u32, required: u32 },
}

// ---------------------------------------------------------------------------
// Building component
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Component, Reflect)]
pub struct Building {
    pub kind: BuildingKind,
    pub pos: crate::types::GridPos,
    pub state: BuildingState,
}

// ---------------------------------------------------------------------------
// ColonistHouse component
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Reflect)]
pub enum HousingState {
    Content,
    Unhappy,
}

#[derive(Debug, Clone, Component, Reflect)]
pub struct ColonistHouse {
    pub state: HousingState,
    pub residents: u32,
}

impl Default for ColonistHouse {
    fn default() -> Self {
        Self {
            state: HousingState::Content,
            residents: 4,
        }
    }
}

// ---------------------------------------------------------------------------
// Static building definitions
// ---------------------------------------------------------------------------

/// Static definition for a production building. Looked up from `BuildingRegistry`.
#[derive(Debug, Clone)]
pub struct BuildingDef {
    pub kind: BuildingKind,
    pub inputs: Vec<(Item, u32)>,
    pub output: Option<(Item, u32)>,
    pub inventory_caps: HashMap<Item, u32>,
    pub low_thresholds: HashMap<Item, u32>,
    pub production_ticks: u32,
    pub required_terrain: Option<TerrainType>,
    /// Construction time in ticks.
    pub construction_ticks: u32,
}

/// Lighter definition for housing buildings that don't participate in `ProductionSystem`.
#[derive(Debug, Clone)]
pub struct HouseDef {
    pub kind: BuildingKind,
    pub inventory_caps: HashMap<Item, u32>,
    pub low_thresholds: HashMap<Item, u32>,
    pub construction_ticks: u32,
}

// ---------------------------------------------------------------------------
// BuildingRegistry resource
// ---------------------------------------------------------------------------

#[derive(Debug, Resource)]
pub struct BuildingRegistry {
    pub defs: HashMap<BuildingKind, BuildingDef>,
    pub house_defs: HashMap<BuildingKind, HouseDef>,
}

impl BuildingRegistry {
    pub fn new() -> Self {
        let mut defs = HashMap::new();
        let mut house_defs = HashMap::new();

        // --- Extractors ---

        defs.insert(
            BuildingKind::Farm,
            BuildingDef {
                kind: BuildingKind::Farm,
                inputs: vec![],
                output: Some((Item::Grain, 1)),
                inventory_caps: HashMap::from([(Item::Grain, 20)]),
                low_thresholds: HashMap::new(),
                production_ticks: 15,
                required_terrain: Some(TerrainType::Fertile),
                construction_ticks: 10,
            },
        );

        defs.insert(
            BuildingKind::ReedBed,
            BuildingDef {
                kind: BuildingKind::ReedBed,
                inputs: vec![],
                output: Some((Item::Reeds, 1)),
                inventory_caps: HashMap::from([(Item::Reeds, 20)]),
                low_thresholds: HashMap::new(),
                production_ticks: 15,
                required_terrain: Some(TerrainType::Wetland),
                construction_ticks: 8,
            },
        );

        defs.insert(
            BuildingKind::SandPit,
            BuildingDef {
                kind: BuildingKind::SandPit,
                inputs: vec![],
                output: Some((Item::Sand, 1)),
                inventory_caps: HashMap::from([(Item::Sand, 20)]),
                low_thresholds: HashMap::new(),
                production_ticks: 12,
                required_terrain: Some(TerrainType::Sandy),
                construction_ticks: 8,
            },
        );

        defs.insert(
            BuildingKind::ClayPit,
            BuildingDef {
                kind: BuildingKind::ClayPit,
                inputs: vec![],
                output: Some((Item::Clay, 1)),
                inventory_caps: HashMap::from([(Item::Clay, 20)]),
                low_thresholds: HashMap::new(),
                production_ticks: 12,
                required_terrain: Some(TerrainType::Clay),
                construction_ticks: 8,
            },
        );

        defs.insert(
            BuildingKind::Woodcutter,
            BuildingDef {
                kind: BuildingKind::Woodcutter,
                inputs: vec![],
                output: Some((Item::Firewood, 1)),
                inventory_caps: HashMap::from([(Item::Firewood, 20)]),
                low_thresholds: HashMap::new(),
                production_ticks: 10,
                required_terrain: None, // Forest adjacency checked at placement
                construction_ticks: 8,
            },
        );

        // --- Processors ---

        defs.insert(
            BuildingKind::Bakery,
            BuildingDef {
                kind: BuildingKind::Bakery,
                inputs: vec![(Item::Grain, 4), (Item::Firewood, 1)],
                output: Some((Item::Bread, 1)),
                inventory_caps: HashMap::from([
                    (Item::Grain, 20),
                    (Item::Firewood, 10),
                    (Item::Bread, 20),
                ]),
                low_thresholds: HashMap::from([(Item::Grain, 8), (Item::Firewood, 4)]),
                production_ticks: 10,
                required_terrain: None,
                construction_ticks: 15,
            },
        );

        defs.insert(
            BuildingKind::PaperMill,
            BuildingDef {
                kind: BuildingKind::PaperMill,
                inputs: vec![(Item::Reeds, 3)],
                output: Some((Item::Paper, 1)),
                inventory_caps: HashMap::from([(Item::Reeds, 20), (Item::Paper, 20)]),
                low_thresholds: HashMap::from([(Item::Reeds, 6)]),
                production_ticks: 12,
                required_terrain: None,
                construction_ticks: 15,
            },
        );

        defs.insert(
            BuildingKind::Glassworks,
            BuildingDef {
                kind: BuildingKind::Glassworks,
                inputs: vec![(Item::Sand, 4), (Item::Firewood, 1)],
                output: Some((Item::Glass, 1)),
                inventory_caps: HashMap::from([
                    (Item::Sand, 20),
                    (Item::Firewood, 10),
                    (Item::Glass, 20),
                ]),
                low_thresholds: HashMap::from([(Item::Sand, 8), (Item::Firewood, 4)]),
                production_ticks: 15,
                required_terrain: None,
                construction_ticks: 20,
            },
        );

        defs.insert(
            BuildingKind::Potter,
            BuildingDef {
                kind: BuildingKind::Potter,
                inputs: vec![(Item::Clay, 2)],
                output: Some((Item::Pots, 1)),
                inventory_caps: HashMap::from([(Item::Clay, 20), (Item::Pots, 20)]),
                low_thresholds: HashMap::from([(Item::Clay, 4)]),
                production_ticks: 10,
                required_terrain: None,
                construction_ticks: 10,
            },
        );

        // --- Science ---

        defs.insert(
            BuildingKind::Laboratory,
            BuildingDef {
                kind: BuildingKind::Laboratory,
                inputs: vec![(Item::Paper, 1), (Item::Glass, 1)],
                output: None, // Produces KnowledgePoints, not an Item
                inventory_caps: HashMap::from([(Item::Paper, 10), (Item::Glass, 10)]),
                low_thresholds: HashMap::from([(Item::Paper, 3), (Item::Glass, 3)]),
                production_ticks: 20,
                required_terrain: None,
                construction_ticks: 25,
            },
        );

        // --- Infrastructure ---

        defs.insert(
            BuildingKind::Warehouse,
            BuildingDef {
                kind: BuildingKind::Warehouse,
                inputs: vec![],
                output: None,
                inventory_caps: HashMap::from([
                    (Item::Reeds, 50),
                    (Item::Clay, 50),
                    (Item::Grain, 50),
                    (Item::Sand, 50),
                    (Item::Firewood, 50),
                    (Item::Paper, 50),
                    (Item::Bread, 50),
                    (Item::Pots, 50),
                    (Item::Glass, 50),
                ]),
                low_thresholds: HashMap::new(),
                production_ticks: 0,
                required_terrain: None,
                construction_ticks: 10,
            },
        );

        defs.insert(
            BuildingKind::CarrierDepot,
            BuildingDef {
                kind: BuildingKind::CarrierDepot,
                inputs: vec![],
                output: None,
                inventory_caps: HashMap::new(),
                low_thresholds: HashMap::new(),
                production_ticks: 0,
                required_terrain: None,
                construction_ticks: 12,
            },
        );

        // --- Housing ---

        house_defs.insert(
            BuildingKind::ColonistHouse,
            HouseDef {
                kind: BuildingKind::ColonistHouse,
                inventory_caps: HashMap::from([(Item::Bread, 4)]),
                low_thresholds: HashMap::from([(Item::Bread, 2)]),
                construction_ticks: 10,
            },
        );

        house_defs.insert(
            BuildingKind::ScientistHouse,
            HouseDef {
                kind: BuildingKind::ScientistHouse,
                inventory_caps: HashMap::from([(Item::Bread, 3)]),
                low_thresholds: HashMap::from([(Item::Bread, 1)]),
                construction_ticks: 15,
            },
        );

        Self { defs, house_defs }
    }

    pub fn construction_ticks(&self, kind: BuildingKind) -> u32 {
        if let Some(def) = self.defs.get(&kind) {
            return def.construction_ticks;
        }
        if let Some(def) = self.house_defs.get(&kind) {
            return def.construction_ticks;
        }
        10 // fallback
    }

    pub fn inventory_caps(&self, kind: BuildingKind) -> HashMap<Item, u32> {
        if let Some(def) = self.defs.get(&kind) {
            return def.inventory_caps.clone();
        }
        if let Some(def) = self.house_defs.get(&kind) {
            return def.inventory_caps.clone();
        }
        HashMap::new()
    }

    pub fn required_terrain(&self, kind: BuildingKind) -> Option<TerrainType> {
        self.defs.get(&kind)?.required_terrain
    }
}

impl Default for BuildingRegistry {
    fn default() -> Self {
        Self::new()
    }
}
