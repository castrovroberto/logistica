# 🏗️ Project Logistica

A logistical colony sim where progress is driven by **supply chain mastery** and **scientific discovery** — not timers or microtransactions.

> *The player is not just a mayor, but a Chief Engineer. You win by optimizing systems so your scientists have the resources and environment to innovate.*

---

## Design Pillars

- **Logistics is Life** — Every resource must be physically carried by agents. No global inventories, no teleportation.
- **Empirical Progress** — Scientific discovery requires high-tier resource consumption and stable environments.
- **Ethical Design** — No pay-to-win, no artificial wait times, no gambling mechanics. Pure logistics puzzle.

---

## Core Loop

```
┌──────────┐     ┌─────────┐     ┌──────────┐     ┌──────────┐     ┌──────────┐
│ Extract  │────►│ Process │────►│ Research │────►│ Discover │────►│ Optimize │
│          │     │         │     │          │     │          │     │          │
│ Raw mats │     │ Paper,  │     │ Lab +    │     │ Spend KP │     │ Better   │
│ from     │     │ Glass,  │     │ Scientist│     │ on tech  │     │ buildings│
│ terrain  │     │ Bread   │     │ → KP     │     │ tree     │     │ & tools  │──┐
└──────────┘     └─────────┘     └──────────┘     └──────────┘     └──────────┘  │
     ▲                                                                           │
     └───────────────────────────────────────────────────────────────────────────┘
```

---

## Tech Stack

| Component             | Choice                    | Rationale                                                                 |
| :-------------------- | :------------------------ | :------------------------------------------------------------------------ |
| **Language**          | Rust                      | Performance, safety, and data-oriented design                             |
| **Engine**            | Bevy (ECS)                | Data-driven architecture ideal for simulating many independent agents     |
| **Simulation Model**  | Fixed-timestep tick        | Decouples simulation speed from frame rate; enables fast-forward          |
| **Pathfinding**       | A* on tile grid            | Tile cost function supports terrain variety and road upgrades             |

---

## Architecture Overview

The simulation runs on a fixed-timestep ECS, with 10 systems executing in order each tick:

```
GameTickSet (per tick):
  0. DawnSystem            — Daily food consumption, housing state, scientist activation
  1. ConstructionSystem    — Advance building timers
  2. ProductionSystem      — Buildings consume inputs, produce outputs
  3. JobGeneratorSystem    — Scan inventories, emit transport jobs
  4. CarrierSystem         — Carriers claim jobs, advance along paths
  5. ScientistSystem       — Scientist movement and lab assignment
  6. PathfindingSystem     — Resolve A* requests
  7. DeliverySystem        — Handle arrivals, update inventories
  8. JobCleanupSystem      — Remove completed/cancelled jobs
  9. StallDetectionSystem  — Flag stalled buildings for UI feedback

Player-input driven (not per tick):
  BuildingPlacementSystem  — Place/demolish buildings, update walkability grid
```

### Entity Hierarchy

```
World
├── Tile entities              (GridPos, Tile)
├── Building entities          (GridPos, Building, Inventory)
│   ├── CarrierDepot           (+CarrierDepot)
│   ├── Laboratory             (+Laboratory)
│   ├── ColonistHouse          (+ColonistHouse)
│   └── ScientistHouse         → spawns Scientist entity
├── Carrier entities           (GridPos, Carrier, optional Path)
├── Scientist entities         (GridPos, Scientist, optional Path)
└── Resources
    ├── JobQueue, TechTree, BuildingRegistry
    ├── WalkabilityGrid, DesirabilityMap
    └── SimClock, DayCycle, StallReport
```

---

## Tier 1: Tribe → Town

The first playable tier focuses on establishing basic logistics infrastructure to power scientific research.

### Resource Chains

```
Forest tiles ──► Woodcutter ──[Firewood]──┬──► Bakery ──[Bread]──► Colonist House
                                          │                      ► Scientist House
                                          └──► Glassworks        
                                                                  
Wetland ──► Reed Bed ──[Reed]──► Paper Mill ──[Paper]──┐          
                                                       ├──► Laboratory ──► KP
Sandy ──► Sand Pit ──[Sand]──► Glassworks ──[Glass]────┘          
                                                                  
Fertile ──► Farm ──[Grain]──► Bakery                              
                                                                  
Clay ──► Clay Pit ──[Clay]──► Potter ──[Clay Pot]──► (Tier 2)    
```

### Win Condition

**Goal:** Accumulate 30 Knowledge Points and unlock `Scholar Housing`.

This requires sustaining the full food chain, both science input chains, and keeping a Scientist working in a Laboratory. There is **no lose condition** — stalls and shortages are recoverable friction, not death states.

### Tech Tree (Tier 1)

| Tech                | KP Cost | Effect                                    |
| :------------------ | :------ | :---------------------------------------- |
| `Basic Irrigation`  | 10      | Farms produce +50% Grain                  |
| `Kiln Upgrade`      | 15      | Glassworks uses 50% less Firewood         |
| `Road Network`      | 20      | Carriers move 25% faster on roads         |
| `Scholar Housing`   | 30      | Unlocks Tier 2 Scientist — game continues |

---

## Key Mechanics

### Pull-Based Job System
Buildings advertise needs → a central `JobQueue` generates transport tasks → idle Carriers claim them. No central dispatcher bottleneck.

### Day/Night Cycle
Replaces stamina/energy dark patterns. Extractors stop at night; processors run overnight with stored inputs. Players must plan stockpiles before nightfall.

### Desirability
Per-tile score affecting Scientist House and Laboratory placement. Industrial buildings (Glassworks, Pits) decrease it; water, roads, and gardens increase it.

### Failure Cascade (Recoverable)
```
Bakery stalls → No Bread → Scientist goes Inactive → Lab stalls (no KP)
                         → Colonists go Unhappy → Depot loses carrier capacity
                         → Fewer deliveries → More buildings stall
```
Fix the Bakery supply and the chain self-heals within 1–2 game days.

---

## Project Structure

```
logistica/
├── README.md
└── doc/
    ├── brief.md                  # Vision, pillars, win condition
    ├── data_model.md             # All Rust/Bevy components, resources, enums
    ├── job_system.md             # Carrier job queue, execution order, edge cases
    ├── production_tick_system.md  # Production cycle, construction, dawn resolution
    ├── tier1_building_chains.md  # Resource chains, dependency graph, tech tree
    └── map_and_terrain.md        # Tile types, placement rules, pathfinding
```

---

## Design Documentation

| Document | Contents |
| :------- | :------- |
| [`brief.md`](doc/brief.md) | Vision, design pillars, core loop, win condition |
| [`data_model.md`](doc/data_model.md) | All Rust/Bevy components, resources, enums, entity hierarchy |
| [`job_system.md`](doc/job_system.md) | Pull-based job queue, carrier behavior, system execution order |
| [`production_tick_system.md`](doc/production_tick_system.md) | Production cycle, construction, dawn resolution, day/night |
| [`tier1_building_chains.md`](doc/tier1_building_chains.md) | 5 resource chains, full dependency graph, tech tree preview |
| [`map_and_terrain.md`](doc/map_and_terrain.md) | Terrain types, placement rules, desirability, pathfinding |

---

## Status

📐 **Design phase complete** — all systems specified, cross-referenced, and internally consistent across ~1,600 lines of design documentation.

🚧 **Implementation** — Not yet started.

---

## License

TBD
