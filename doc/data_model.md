# Data Model — Rust / Bevy ECS

**Scope:** The authoritative definition of all Bevy components, resources, and enums for the Tier 1 prototype. This is the contract between design and code.

---

## Primitives

```rust
/// Identifies an item type. Cheap to copy, used everywhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Item {
    // Raw
    Reed,
    Clay,
    Grain,
    Stone,
    Sand,
    Firewood,   // Produced directly by Woodcutter from nearby Forest tiles (no Wood intermediate)
    // Refined
    Paper,
    Bread,
    ClayPot,
    Glass,
}

/// Grid position. All world objects snap to tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Component)]
pub struct GridPos {
    pub x: i32,
    pub y: i32,
}

/// Opaque job identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct JobId(pub u64);
```

---

## Tile

```rust
#[derive(Debug, Clone, Component)]
pub struct Tile {
    pub pos:       GridPos,
    pub terrain:   TerrainType,
    pub walkable:  bool,
    pub move_cost: f32,   // A* cost multiplier: road=0.75, normal=1.0, rough=2.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerrainType {
    Grass,
    Wetland,    // Required *adjacent to* Reed Bed (Reed Bed sits on Grass, not on Wetland)
    Sandy,      // Required by Sand Pit
    Clay,       // Required by Clay Pit
    Rocky,      // Required by Quarry (Tier 2)
    Road,       // Placed by player, reduces move_cost
    Fertile,    // Required by Farm
}
```

---

## Inventory

```rust
/// Attached to any entity that stores items (buildings, warehouses).
#[derive(Debug, Clone, Component)]
pub struct Inventory {
    /// Current stock per item type.
    pub stock:    HashMap<Item, u32>,
    /// Hard cap per item type (set by building definition).
    pub capacity: HashMap<Item, u32>,
    /// Reserved stock: claimed by a job but not yet picked up.
    /// available = stock[item] - reserved[item]
    pub reserved: HashMap<Item, u32>,
}

impl Inventory {
    pub fn available(&self, item: Item) -> u32 {
        let stock    = self.stock.get(&item).copied().unwrap_or(0);
        let reserved = self.reserved.get(&item).copied().unwrap_or(0);
        stock.saturating_sub(reserved)
    }

    pub fn is_full(&self, item: Item) -> bool {
        let stock = self.stock.get(&item).copied().unwrap_or(0);
        let cap   = self.capacity.get(&item).copied().unwrap_or(0);
        stock >= cap
    }
}
```

---

## Building

```rust
/// Attached to all production/storage buildings.
#[derive(Debug, Clone, Component)]
pub struct Building {
    pub kind:    BuildingKind,
    pub pos:     GridPos,
    pub state:   BuildingState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildingState {
    /// Producing normally.
    Active,
    /// Production paused — see StallReason for cause.
    Stalled { reason: StallReason },
    /// Under construction, not yet operational.
    /// progress counts up each tick until it reaches required.
    /// Tier 1: timer only — no builder unit or materials needed.
    /// Cancellation is not supported in Tier 1 (placement is permanent).
    UnderConstruction { progress: u32, required: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StallReason {
    /// A required input item is missing or below minimum quantity.
    MissingInput(Item),
    /// The output inventory slot is full — production would overflow.
    OutputFull(Item),
    /// Required unit (e.g. Scientist) is not present.
    UnitAbsent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuildingKind {
    // Extractors (no input required)
    Farm,
    ReedBed,
    SandPit,
    ClayPit,
    // Processors
    Bakery,
    PaperMill,
    Glassworks,
    Woodcutter,   // Produces Firewood directly from nearby Forest tiles (tile type, not a building)
    Potter,
    // Housing
    ColonistHouse,  // Consumes 1 Bread/day at dawn; unhappy state reduces nearest depot capacity
    ScientistHouse, // Consumes 1 Bread/day at dawn; spawns Scientist unit when fed
    // Science
    Laboratory,
    // Infrastructure
    Warehouse,
    CarrierDepot,
}
```

### Building Definitions (Static Data)

Not components — these are looked up from a global registry (`Res<BuildingRegistry>`).

```rust
pub struct BuildingDef {
    pub kind:             BuildingKind,
    /// Items consumed per production tick, with quantity.
    pub inputs:           Vec<(Item, u32)>,
    /// Item produced per production tick, with quantity.
    pub output:           Option<(Item, u32)>,
    /// Inventory caps per item.
    pub inventory_caps:   HashMap<Item, u32>,
    /// Inventory level below which a restock job is generated.
    pub low_thresholds:   HashMap<Item, u32>,
    /// Ticks per production cycle.
    pub production_ticks: u32,
    /// Terrain tile required beneath building, if any.
    pub required_terrain: Option<TerrainType>,
}
```

### Housing Definitions (Static Data)

`ColonistHouse` and `ScientistHouse` do **not** use `BuildingDef`. They do not participate in the `ProductionSystem`. Bread consumption is handled exclusively by `DawnSystem`.

They use a lighter `HouseDef` that only specifies inventory caps so the Job Generator knows to restock their Bread slot:

```rust
pub struct HouseDef {
    pub kind:           BuildingKind,
    /// Inventory caps — only Bread slot needed for Tier 1.
    pub inventory_caps: HashMap<Item, u32>,
    /// Restock threshold for the Job Generator.
    pub low_thresholds: HashMap<Item, u32>,
}

// ColonistHouse
HouseDef {
    kind:           BuildingKind::ColonistHouse,
    inventory_caps: map!{ Bread: 4 },   // 4 residents × 1 Bread/day buffer
    low_thresholds: map!{ Bread: 2 },
}

// ScientistHouse
HouseDef {
    kind:           BuildingKind::ScientistHouse,
    inventory_caps: map!{ Bread: 3 },   // Small buffer — 1 Scientist, 3-day reserve
    low_thresholds: map!{ Bread: 1 },
}
```

The `BuildingRegistry` holds both `BuildingDef` and `HouseDef` entries, looked up by `BuildingKind`.

---

### Building Production Definitions (Static Data)

Example definitions:

```rust
// Bakery
BuildingDef {
    kind:             BuildingKind::Bakery,
    inputs:           vec![(Item::Grain, 4), (Item::Firewood, 1)],
    output:           Some((Item::Bread, 1)),
    inventory_caps:   map!{ Grain: 20, Firewood: 10, Bread: 20 },
    low_thresholds:   map!{ Grain: 8,  Firewood: 4  },
    production_ticks: 10,
    required_terrain: None,
}

// Laboratory
BuildingDef {
    kind:             BuildingKind::Laboratory,
    inputs:           vec![(Item::Paper, 1), (Item::Glass, 1)],
    output:           None,   // Produces KnowledgePoints, not an Item
    inventory_caps:   map!{ Paper: 10, Glass: 10 },
    low_thresholds:   map!{ Paper: 3,  Glass: 3  },
    production_ticks: 20,
    required_terrain: None,
}

// Warehouse
BuildingDef {
    kind:             BuildingKind::Warehouse,
    inputs:           vec![],
    output:           None,
    inventory_caps:   map!{   // Accepts any Tier 1 item; large buffer caps
        Reed: 50, Clay: 50, Grain: 50, Sand: 50, Firewood: 50,
        Paper: 50, Bread: 50, ClayPot: 50, Glass: 50,
    },
    low_thresholds:   map!{}, // Job Generator does not auto-restock Warehouse inputs;
                              // downstream consumers pull from it directly
    production_ticks: 0,      // Not applicable — Warehouse never ticks
    required_terrain: None,
}
```

---

## Population & Housing

Colonists are **implicit** in Tier 1 — there are no Colonist unit entities. A `ColonistHouse` entity consumes Bread at dawn and emits a happiness state that affects the nearest `CarrierDepot`.

```rust
#[derive(Debug, Clone, Component)]
pub struct ColonistHouse {
    pub state:      HousingState,
    pub residents:  u32,   // Fixed at 4 for Tier 1
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HousingState {
    /// Bread was delivered at last dawn — depot capacity unaffected.
    Content,
    /// No Bread at dawn — nearest depot loses 1 carrier slot until fed.
    Unhappy,
}
```

**Dawn resolution logic:**
1. Check `inventory[Bread] >= 1`.
2. If yes: consume 1 Bread, set `Content`.
3. If no: set `Unhappy`. Nearest `CarrierDepot` effective capacity -= 1 (minimum 1).
4. State resets each dawn — recovers immediately once Bread is resupplied.

---

## Scientist

The `Scientist` is a physical unit entity that walks from its `ScientistHouse` to the `Laboratory`. It is not a Carrier — it does not transport goods.

```rust
#[derive(Debug, Clone, Component)]
pub struct Scientist {
    pub state:        ScientistState,
    pub tier:         ScientistTier,
    pub home:         Entity,          // ScientistHouse that spawned this unit
    pub assigned_lab: Option<Entity>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScientistState {
    /// Waiting at home for a lab assignment or for dawn food check.
    AtHome,
    /// Walking to assigned laboratory.
    MovingToLab { path: Path },
    /// Inside lab, contributing to research each tick.
    Working,
    /// Returning home after lab was demolished or unassigned.
    ReturningHome { path: Path },
    /// Home has no Bread — scientist stays home and does not work.
    Inactive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScientistTier {
    Novice,    // Tier 1 — unlocked by default
    Scholar,   // Tier 2 — unlocked by ScholarHousing tech
}
```

**Scientist lifecycle:**
1. `ScientistHouse` checks `inventory[Bread] >= 1` at dawn.
2. If yes: consume Bread, Scientist state → `MovingToLab` (or `Working` if already there).
3. If no: Scientist state → `Inactive`. If currently `Working`, transitions to `ReturningHome`.
4. Scientist does **not despawn** on starvation — it returns home and waits. Recovers next dawn when Bread is available.
5. Lab `assigned_scientist` becomes `None` when Scientist leaves → lab stalls with `StallReason::UnitAbsent`.

---

## Carrier

```rust
#[derive(Debug, Clone, Component)]
pub struct Carrier {
    pub state:      CarrierState,
    pub carrying:   Option<CargoSlot>,
    pub speed:      f32,         // Tiles per tick at move_cost=1.0
    pub capacity:   u32,         // Max units per trip (single item type)
    pub depot:      Entity,      // Home depot — returns here when idle too long
    pub idle_ticks: u32,         // Ticks spent Idle with no available job; triggers ReturningToDepot at 5
}

#[derive(Debug, Clone)]
pub struct CargoSlot {
    pub item:     Item,
    pub quantity: u32,
}

#[derive(Debug, Clone)]
pub enum CarrierState {
    Idle,
    MovingToPickup  { job_id: JobId, path: Path },
    MovingToDeliver { job_id: JobId, path: Path },
    Waiting         { job_id: JobId, reason: WaitReason, ticks_waited: u32 },
    ReturningToDepot { path: Path },
}

#[derive(Debug, Clone, Copy)]
pub enum WaitReason {
    SourceEmpty,
    DestinationFull,
    PathBlocked,
}
```

### Carrier Depot

```rust
#[derive(Debug, Clone, Component)]
pub struct CarrierDepot {
    pub capacity:        u32,          // Max carriers this depot supports
    pub carriers:        Vec<Entity>,  // Carrier entities registered here
}
```

---

## Pathfinding

```rust
/// A resolved A* path. Consumed step-by-step by the Carrier system.
#[derive(Debug, Clone, Component)]
pub struct Path {
    pub steps:        VecDeque<GridPos>,
    pub total_cost:   f32,
}

/// Queued pathfinding request, resolved by PathfindingSystem.
#[derive(Debug, Clone)]
pub struct PathRequest {
    pub requester: Entity,   // Carrier or Scientist entity
    pub from:      GridPos,
    pub to:        GridPos,
}

/// Emitted by BuildingPlacementSystem when a building is placed or demolished.
/// Triggers path recomputation for all en-route Carriers and Scientists.
#[derive(Debug, Clone)]
pub struct MapChangedEvent;
```

Tile cost function used in A*:

```rust
fn tile_move_cost(tile: &Tile) -> f32 {
    match tile.terrain {
        TerrainType::Road    => 0.75,
        TerrainType::Wetland => 1.5,
        TerrainType::Rocky   => 2.0,
        _                    => 1.0,
    }
}
```

---

## Job System

```rust
#[derive(Debug, Clone)]
pub struct Job {
    pub id:          JobId,
    pub state:       JobState,
    pub item:        Item,
    pub quantity:    u32,
    pub source:      Entity,
    pub destination: Entity,
    pub priority:    u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobState {
    Open,
    Claimed  { carrier: Entity },
    InProgress { carrier: Entity },
    Done,
    Cancelled,
}

/// Global job queue. Bevy Resource.
#[derive(Debug, Default, Resource)]
pub struct JobQueue {
    pub jobs:    Vec<Job>,
    next_id:     u64,
}

impl JobQueue {
    pub fn push(&mut self, job: Job) { ... }

    /// Claims the highest-priority open job reachable by this carrier.
    /// Returns None if no suitable job exists.
    pub fn claim_nearest(
        &mut self,
        carrier:   Entity,
        pos:       GridPos,
        capacity:  u32,
    ) -> Option<&mut Job> { ... }
}
```

---

## Science

```rust
/// Attached to the Laboratory entity.
#[derive(Debug, Clone, Component)]
pub struct Laboratory {
    pub knowledge_points: f32,
    pub progress:         f32,   // Accumulates toward next KP
    pub assigned_scientist: Option<Entity>,
}

/// Global tech state. Bevy Resource.
#[derive(Debug, Default, Resource)]
pub struct TechTree {
    pub unlocked: HashSet<Tech>,
    pub multipliers: HashMap<TechMultiplierKey, f32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tech {
    BasicIrrigation,   // Farm +50% output
    KilnUpgrade,       // Glassworks -50% Firewood
    RoadNetwork,       // Road tile cost → 0.75 (already default; upgrade goes to 0.5)
    ScholarHousing,    // Unlocks Tier 2 Scientist
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TechMultiplierKey {
    FarmOutput,
    GlassworksFuelCost,
    RoadMoveCost,
}
```

---

## Bevy Entity Hierarchy

```
World
├── Tile entities              (GridPos, Tile)
├── Building entities          (GridPos, Building, Inventory)
│   ├── CarrierDepot           (GridPos, Building, Inventory, CarrierDepot)
│   ├── Laboratory             (GridPos, Building, Inventory, Laboratory)
│   ├── ColonistHouse          (GridPos, Building, Inventory, ColonistHouse)
│   └── ScientistHouse         (GridPos, Building, Inventory)
│       └── spawns → Scientist entity
├── Carrier entities           (GridPos, Carrier)
│   └── optionally             (Path)          ← added when moving
├── Scientist entities         (GridPos, Scientist)
│   └── optionally             (Path)          ← added when moving
└── Resources
    ├── JobQueue
    ├── TechTree
    ├── BuildingRegistry
    ├── WalkabilityGrid
    ├── DesirabilityMap
    ├── SimClock
    ├── DayCycle
    └── StallReport
```

---

## Module Structure (Suggested)

```
src/
├── main.rs
├── types.rs          // Item, GridPos, JobId, TerrainType, StallReason
├── tile.rs           // Tile component, WalkabilityGrid, tile_move_cost
├── inventory.rs      // Inventory component + methods
├── building.rs       // Building, BuildingKind, BuildingDef, BuildingRegistry
│                     // ColonistHouse, HousingState
├── carrier.rs        // Carrier, CarrierDepot, CarrierState, CargoSlot
├── scientist.rs      // Scientist, ScientistState, ScientistTier
├── job.rs            // Job, JobState, JobQueue
├── pathfinding.rs    // Path, PathRequest, A* implementation
├── science.rs        // Laboratory, TechTree, Tech
├── clock.rs          // SimClock, DayCycle
└── systems/
    ├── production.rs      // ProductionSystem
    ├── construction.rs    // ConstructionSystem (timer countdown)
    ├── dawn.rs            // DawnSystem (food consumption, scientist state)
    ├── job_generator.rs   // JobGeneratorSystem
    ├── carrier.rs         // CarrierSystem
    ├── scientist.rs       // ScientistSystem (movement, lab assignment)
    ├── pathfinding.rs     // PathfindingSystem
    ├── delivery.rs        // DeliverySystem
    ├── job_cleanup.rs     // JobCleanupSystem
    └── stall_detection.rs // StallDetectionSystem → StallReport
```
