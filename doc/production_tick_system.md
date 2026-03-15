# Production Tick System

**Scope:** How buildings consume inputs, produce outputs, and interact with the simulation clock each tick.

---

## Simulation Clock

The game runs on a **fixed timestep** independent of frame rate.

```rust
/// Bevy Resource. Drives all simulation systems.
#[derive(Resource)]
pub struct SimClock {
    pub tick:           u64,    // Total ticks elapsed since game start
    pub speed:          u8,     // 1 = normal, 2 = fast, 4 = faster (UI controlled)
    pub paused:         bool,
}
```

- One **tick** = one simulation step. Wall-clock duration depends on `speed`.
- All production, movement, and job logic runs in `GameTickSet` (fixed timestep schedule).
- Rendering is decoupled — it interpolates between ticks for smooth visuals.

**Tick durations (suggested):**
| Speed | Ticks/second |
| :---- | :----------- |
| 1×    | 2            |
| 2×    | 4            |
| 4×    | 8            |

---

## Production Cycle

Each building has a `production_ticks` value from its `BuildingDef`. Production works like a **progress counter**:

```rust
#[derive(Debug, Clone, Component)]
pub struct ProductionProgress {
    pub ticks_elapsed: u32,
}
```

Each tick, `ProductionSystem` runs:

```
for each Active building with ProductionProgress:
    1. Check inputs available
    2. If inputs OK → increment ticks_elapsed
    3. If ticks_elapsed >= building_def.production_ticks:
           consume inputs
           produce output
           reset ticks_elapsed to 0
    4. If inputs NOT OK → set BuildingState::Stalled, do not increment
```

---

## ProductionSystem — Full Logic

```rust
fn production_system(
    mut buildings: Query<(&Building, &mut Inventory, &mut ProductionProgress, &mut BuildingState)>,
    registry:      Res<BuildingRegistry>,
    tech:          Res<TechTree>,
) {
    for (building, mut inventory, mut progress, mut state) in buildings.iter_mut() {
        let def = registry.get(building.kind);

        // Skip non-producing buildings (Warehouse, CarrierDepot, etc.)
        let Some((output_item, output_qty)) = def.output else { continue };

        // Check output inventory has space
        if inventory.is_full(output_item) {
            *state = BuildingState::Stalled { reason: StallReason::OutputFull(output_item) };
            continue;
        }

        // Check all inputs are available (not reserved)
        let inputs_ok = def.inputs.iter().all(|(item, qty)| {
            inventory.available(*item) >= *qty
        });

        if !inputs_ok {
            let missing = def.inputs.iter()
                .find(|(item, qty)| inventory.available(*item) < *qty)
                .map(|(item, _)| *item)
                .unwrap();
            *state = BuildingState::Stalled { reason: StallReason::MissingInput(missing) };
            continue;
        }

        // Advance progress
        *state = BuildingState::Active;
        progress.ticks_elapsed += 1;

        if progress.ticks_elapsed >= def.production_ticks {
            // Consume inputs
            for (item, qty) in &def.inputs {
                *inventory.stock.entry(*item).or_default() -= qty;
            }

            // Apply tech multipliers to output quantity
            let multiplied_qty = apply_output_multiplier(output_item, output_qty, &tech);

            // Produce output
            *inventory.stock.entry(output_item).or_default() += multiplied_qty;

            progress.ticks_elapsed = 0;
        }
    }
}
```

---

## Tech Multipliers on Production

Multipliers from the `TechTree` are applied at the moment of output, not to tick speed:

```rust
fn apply_output_multiplier(item: Item, base_qty: u32, tech: &TechTree) -> u32 {
    let key = match item {
        Item::Grain => Some(TechMultiplierKey::FarmOutput),
        _           => None,
    };

    let multiplier = key
        .and_then(|k| tech.multipliers.get(&k))
        .copied()
        .unwrap_or(1.0);

    (base_qty as f32 * multiplier).floor() as u32
}
```

Fuel cost reduction (e.g. `KilnUpgrade`) is handled by reducing the input quantity required:

```rust
fn effective_inputs(def: &BuildingDef, tech: &TechTree) -> Vec<(Item, u32)> {
    def.inputs.iter().map(|(item, qty)| {
        let reduced_qty = match (def.kind, item) {
            (BuildingKind::Glassworks, Item::Firewood) => {
                if tech.unlocked.contains(&Tech::KilnUpgrade) {
                    (qty / 2).max(1)
                } else {
                    *qty
                }
            }
            _ => *qty,
        };
        (*item, reduced_qty)
    }).collect()
}
```

---

## Extractor Buildings (No Input)

Buildings like `Farm`, `ReedBed`, `SandPit` have no inputs. They always produce on cycle unless their output inventory is full:

```
Farm tick:
    if inventory[Grain] < capacity[Grain]:
        increment ticks_elapsed
        if ticks_elapsed >= production_ticks:
            inventory[Grain] += output_qty (× FarmOutput multiplier)
            reset ticks_elapsed
    else:
        state = Stalled { reason: StallReason::OutputFull(Grain) }  // output-stalled, not input-stalled
```

> **Design note:** Extractors stall when their *output* is full, not when inputs are missing. This means a Reed Bed will stop harvesting if the Paper Mill never collects its Reed. The Carrier system must keep outputs flowing — another logistics pressure point.

---

## Laboratory — Special Case

The Laboratory does not produce an `Item`. It produces `KnowledgePoints` on the `TechTree`. It also requires a `Scientist` unit to be physically present (not just assigned).

```rust
fn laboratory_system(
    mut labs:     Query<(&mut Laboratory, &mut Inventory, &mut BuildingState)>,
    scientists:   Query<(&Scientist, &GridPos)>,
    mut tech:     ResMut<TechTree>,
    registry:     Res<BuildingRegistry>,
) {
    for (mut lab, mut inventory, mut state) in labs.iter_mut() {
        let def = registry.get(BuildingKind::Laboratory);

        // Scientist must be inside the lab's footprint
        let scientist_present = lab.assigned_scientist
            .map(|e| scientist_is_at_lab(e, &scientists, &lab))
            .unwrap_or(false);

        let inputs_ok = def.inputs.iter().all(|(item, qty)| {
            inventory.available(*item) >= *qty
        });

        if !scientist_present {
            *state = BuildingState::Stalled { reason: StallReason::UnitAbsent };
            continue;
        }

        if !inputs_ok {
            let missing = def.inputs.iter()
                .find(|(item, qty)| inventory.available(*item) < *qty)
                .map(|(item, _)| *item)
                .unwrap();
            *state = BuildingState::Stalled { reason: StallReason::MissingInput(missing) };
            continue;
        }

        *state = BuildingState::Active;
        lab.progress += 1.0;

        if lab.progress >= def.production_ticks as f32 {
            // Consume inputs
            for (item, qty) in &def.inputs {
                *inventory.stock.entry(*item).or_default() -= qty;
            }
            lab.knowledge_points += 1.0;
            lab.progress = 0.0;
        }
    }
}
```

---

## Stall Detection System

Runs after `ProductionSystem`. Collects all stalled buildings and exposes them for UI feedback:

```rust
#[derive(Resource, Default)]
pub struct StallReport {
    pub stalled: Vec<(Entity, BuildingKind, StallReason)>,
}

fn stall_detection_system(
    buildings: Query<(Entity, &Building, &BuildingState)>,
    mut report: ResMut<StallReport>,
) {
    report.stalled.clear();
    for (entity, building, state) in buildings.iter() {
        if let BuildingState::Stalled { reason } = state {
            report.stalled.push((entity, building.kind, *reason));
        }
    }
}
```

The UI reads `StallReport` to show distinct warnings:
- `MissingInput(item)` → red icon + "Waiting for {item}"
- `OutputFull(item)` → orange icon + "{item} storage full — send a carrier"
- `UnitAbsent` → yellow icon + "No Scientist present"

---

## Construction System

`UnderConstruction` is a **timer-only** mechanic in Tier 1. No builder unit, no materials required.

```
each tick while UnderConstruction:
    progress += 1
    if progress >= required:
        state = Active
        ProductionProgress { ticks_elapsed: 0 } added to entity
```

**Construction times (Tier 1):**

| Building         | Construction Ticks | Notes                          |
| :--------------- | :----------------- | :----------------------------- |
| `Farm`           | 30                 |                                |
| `Reed Bed`       | 20                 |                                |
| `Sand Pit`       | 20                 |                                |
| `Clay Pit`       | 20                 |                                |
| `Woodcutter`     | 20                 |                                |
| `Bakery`         | 40                 |                                |
| `Paper Mill`     | 40                 |                                |
| `Glassworks`     | 50                 |                                |
| `Potter`         | 30                 |                                |
| `Warehouse`      | 40                 |                                |
| `Carrier Depot`  | 50                 |                                |
| `Colonist House` | 20                 |                                |
| `Scientist House`| 30                 |                                |
| `Laboratory`     | 80                 | Largest upfront investment     |

**Cancellation:** Not supported in Tier 1. Once placed, a building completes automatically. The player cannot reclaim the plot.

---

## Scientist House — Dawn Resolution & Failure Cascade

`ScientistHouse` and `ColonistHouse` both resolve food at **dawn** (tick 0 of each day cycle).

```
DawnSystem (runs once per day at tick_of_day == 0):

for each ScientistHouse:
    if inventory[Bread] >= 1:
        inventory[Bread] -= 1
        scientist.state = MovingToLab (or Working if already there)
    else:
        scientist.state = Inactive (or ReturningHome if currently Working)
        // Lab assigned_scientist remains set — scientist will return when fed

for each ColonistHouse:
    if inventory[Bread] >= 1:
        inventory[Bread] -= 1
        house.state = Content
    else:
        house.state = Unhappy
        // Nearest CarrierDepot effective_capacity -= 1 (min 1)
        // Recovers automatically next dawn when Bread is supplied
```

**Failure cascade (food chain collapses):**
```
Bakery stalls (no Grain or Firewood)
    → Bread stops being produced
    → ScientistHouse has no Bread at dawn
        → Scientist → Inactive / ReturningHome
            → Laboratory stalls (StallReason::UnitAbsent)
                → KP generation stops
    → ColonistHouse has no Bread at dawn
        → ColonistHouse → Unhappy
            → CarrierDepot loses capacity
                → Fewer carriers → deliveries slow → more buildings stall
```

The cascade is recoverable — fix the Bakery supply and the chain restores within 1–2 days.

---

## Day/Night Cycle (No Stamina Mechanic)

Instead of a stamina/energy timer, the game uses a **day/night cycle** as a natural rhythm:

```rust
#[derive(Resource)]
pub struct DayCycle {
    pub tick_of_day:   u32,   // 0..ticks_per_day
    pub ticks_per_day: u32,   // e.g. 480 ticks = 1 game day at 2 ticks/sec = 4 min/day
    pub is_night:      bool,
}
```

**Night effects (Tier 1):**
- Extractors (Farm, Reed Bed, etc.) stop producing — no workers in the field at night.
- Processors (Bakery, Glassworks) continue — they can run overnight with stored inputs.
- Carriers continue moving — delivery doesn't stop at night.
- Scientist House requires Bread consumed once per day (at dawn), not per tick.

This replaces the "stamina" dark pattern with a meaningful planning rhythm: players must stockpile inputs before nightfall to keep processors running.

---

## Production Reference Table

| Building         | Input                      | Output       | Ticks | Notes                               |
| :--------------- | :------------------------- | :----------- | :---- | :---------------------------------- |
| `Farm`           | —                          | Grain (2)    | 15    | Stops at night                      |
| `Reed Bed`       | —                          | Reed (2)     | 12    | Stops at night                      |
| `Sand Pit`       | —                          | Sand (2)     | 12    | Stops at night                      |
| `Clay Pit`       | —                          | Clay (2)     | 12    | Stops at night                      |
| `Woodcutter`     | —                          | Firewood (3) | 10    | Stops at night; needs Forest nearby |
| `Bakery`         | Grain (4) + Firewood (1)   | Bread (1)    | 10    | Runs at night                       |
| `Paper Mill`     | Reed (3)                   | Paper (1)    | 8     | Runs at night                       |
| `Glassworks`     | Sand (4) + Firewood (2)    | Glass (1)    | 14    | Runs at night                       |
| `Potter`         | Clay (2)                   | Clay Pot (1) | 8     | Runs at night                       |
| `Laboratory`     | Paper (1) + Glass (1)      | KP (+1.0)    | 20    | Requires Scientist present          |
