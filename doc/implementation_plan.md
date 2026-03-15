# Phased Implementation Plan — Project Logistica (Tier 1)

## Goal

Implement the Tier 1 prototype in Rust/Bevy, from empty crate to playable "Tribe → Town" loop with a distinctive visual identity. Seven phases, each producing a runnable milestone.

---

## Art Direction: *"Brass & Parchment"*

Rather than a standard pixel-art-on-grass look, Logistica leans into the **Chief Engineer** fantasy with a visual identity inspired by **Renaissance scientific instruments** — think Leonardo da Vinci's workshop meets a living diorama.

### Visual Pillars

| Pillar | Description |
|:-------|:------------|
| **Parchment World** | The terrain isn't just "ground" — it looks like a hand-drawn map on aged parchment. Grid lines are subtle ink marks. Water is painted in ink-wash blue. Terrain patches use crosshatch shading instead of flat fills. |
| **Brass & Glass** | Buildings are rendered in warm pixel art — copper pipes, brass gears, blown-glass flasks. The Glassworks glows amber. The Laboratory pulses with teal light from bubbling beakers. Science buildings feel distinctly *different* from rustic extractors. |
| **Living Blueprint** | Buildings under construction appear as **blueprint wireframes** (light blue outlines on parchment) that fill in with color as they complete. This ties construction directly to the engineer fantasy. |
| **Miniature Diorama** | A slight tilt-shift bloom effect on distant tiles gives the world a tabletop-miniature feel. Buildings cast soft pixel shadows. The camera perspective is isometric diamond, locking into the classic city-builder feel. |
| **Ink & Quill UI** | UI elements use parchment textures, hand-drawn borders, and a serif pixel font. Stall warnings appear as red ink stamps. The tech tree is drawn as a branching ink diagram. |

### Color Palette

```
Background (parchment):    #F5E6C8  (warm cream)
Ink lines / text:          #3B2F2F  (dark brown)
Water (ink wash):          #5B8FA8  (steel blue)
Grass / terrain:           #B8C98A  (sage green)
Fertile:                   #8BB056  (rich green)
Wetland:                   #6A8B7A  (teal moss)
Road (cobble):             #A08B6F  (tan)
Forest:                    #5C7A3E  (deep olive)

Science accent:            #4ECDC4  (teal glow)
Fire / industry accent:    #E8913A  (amber)
Danger / stall:            #C44536  (vermillion)
Blueprint wireframe:       #7EB8DA  (pale blue)
```

### Building Style Progression

| Category | Visual Feel | Examples |
|:---------|:------------|:--------|
| Extractors | Rustic, weathered, hand-built | Thatched reed beds, wooden farm frames, rough stone pits |
| Processors | Industrial, warm, smoky | Brick bakeries with chimneys, copper-piped glassworks |
| Science | Refined, glowing, precise | Glass domes, brass instrument arrays, teal-lit labs |
| Infrastructure | Sturdy, functional | Wooden warehouses, timber-frame depots |

### Animation Philosophy

- **Subtle, not frantic.** Smoke drifts slowly. Water shimmers. Carriers walk, don't run.
- **State-driven.** Active buildings emit small particle effects (smoke, sparks, glow). Stalled buildings go dim. Under-construction buildings flicker between blueprint and solid.
- **Day/Night.** Night desaturates the palette and adds warm window-glow to processors that run overnight. Extractors go dark.

> Art assets don't need to exist for Phases 0–5. Colored rectangles and placeholder sprites are fine. Phase 6 is dedicated to art. The simulation should be fully playable with debug visuals before any real art is created.

---

## Phase 0: Project Bootstrap ✅

**Goal:** Empty Bevy app compiles and shows a window.

**Status: Complete** — Verified 2026-03-14.

### Deliverables
- [x] `cargo init` with workspace layout
- [x] `Cargo.toml` with Bevy 0.18 + `bevy_ecs_tilemap` 0.18
- [x] `main.rs` with `App::new()`, `DefaultPlugins`, `WindowPlugin` (1280×720, title "Logistica")
- [x] `ClearColor` set to `#F5E6C8` (parchment)
- [x] `Camera2d` spawned in startup system
- [x] Dev profile optimized (`opt-level = 1` crate, `opt-level = 3` deps)
- [x] `.gitignore` covers `/target/`, editor files, macOS, profiling

### Key Crates
| Crate | Version | Purpose |
|:------|:--------|:--------|
| `bevy` | 0.18 | Engine (with `dynamic_linking` for fast dev builds) |
| `bevy_ecs_tilemap` | 0.18 | Isometric tilemap rendering, chunked GPU batching |

### Verification Results
- ✅ `cargo build` — clean build, no errors
- ✅ `cargo run` — window opens, titled "Logistica", Metal backend (Apple M1)
- ✅ `ClearColor` renders as `#F5E6C8` parchment

---

## Phase 1: Grid World & Tiles ✅

**Goal:** Render a 64×64 isometric tilemap with terrain types. Camera pans with WASD/arrow keys.

**Status: Complete** — Verified 2026-03-14.

### Deliverables
- [x] `types.rs` — `Item`, `GridPos`, `JobId`, `TerrainType` enums + `is_walkable()` + palette `color()`
- [x] `tile.rs` — `Tile` component, `WalkabilityGrid` resource (with `set`/`is_walkable`), `tile_move_cost()`
- [x] `map_and_terrain.rs` — Seed-based terrain generation (rivers, wetland, fertile, sandy, clay, rocky, forest) with starting zone clearing
- [x] Isometric tilemap rendering via `bevy_ecs_tilemap` (diamond projection, 64×32 tile size)
- [x] `camera.rs` — Camera pan (WASD/arrows) + zoom (scroll wheel) with clamped scale
- [x] Each terrain type rendered with distinct placeholder color from Brass & Parchment palette
- [x] `WalkabilityGrid` initialized from terrain (Water/Wetland → unwalkable)
- [x] `white_pixel.png` texture asset for colored tile rendering

### Verification Results
- ✅ App renders 64×64 isometric diamond grid with visible terrain patches
- ✅ Camera pans (WASD/arrows) and zooms (scroll wheel) smoothly
- ✅ Terrain distribution matches `map_and_terrain.md` rules
- ✅ Starting zone (10×10 center) is clear Grass
- ⚠️ 3 dead code warnings (`Tile` fields, `is_walkable`, `tile_move_cost`) — expected, will resolve in Phase 2–4

---

## Phase 2: Buildings & Placement 🔲

**Goal:** Player can place buildings on valid tiles. Buildings show construction → active transition.

### Deliverables
- `building.rs` — `Building`, `BuildingKind`, `BuildingDef`, `BuildingRegistry`, `HouseDef`
- `inventory.rs` — `Inventory` component with `available()`, `is_full()`
- `systems/construction.rs` — `ConstructionSystem` (timer countdown per tick)
- Building placement via mouse click: footprint validation, terrain checks, overlap prevention
- `BuildingPlacementSystem` — updates `WalkabilityGrid`, emits `MapChangedEvent`
- `DesirabilityMap` resource, recalculated on place/demolish
- Placeholder building sprites (colored rectangles matching building category)

### Verification
- Can place a Farm on Fertile tiles, fails on Grass with clear feedback
- Buildings transition from `UnderConstruction` to `Active` after correct tick count
- Overlapping placement is rejected
- `WalkabilityGrid` updates correctly (carrier-accessible tiles change)

---

## Phase 3: Production System 🔲

**Goal:** Active buildings consume inputs and produce outputs. Stall detection works.

### Deliverables
- `systems/production.rs` — `ProductionSystem` (full logic from design doc)
- `science.rs` — `Laboratory`, `TechTree`, `Tech`, `TechMultiplierKey`
- `systems/stall_detection.rs` — `StallDetectionSystem`, `StallReport` resource
- `clock.rs` — `SimClock`, `DayCycle`
- Extractors produce output when not full (stop at night)
- Processors consume inputs and produce outputs (run at night)
- Tech multiplier application (`apply_output_multiplier`, `effective_inputs`)
- Basic UI overlay: building inventory counts, stall icons

### Verification
- Place a Farm on Fertile → it produces Grain every 15 ticks (manually verify via debug UI)
- Place a Bakery → manually insert Grain+Firewood → it produces Bread
- Bakery with no Grain → stalls with `MissingInput(Grain)` shown in StallReport
- Extractor with full inventory → stalls with `OutputFull`
- Night cycle stops extractors, not processors

---

## Phase 4: Job System & Carriers 🔲

**Goal:** Carriers autonomously transport resources between buildings.

### Deliverables
- `job.rs` — `Job`, `JobState`, `JobQueue`
- `carrier.rs` — `Carrier`, `CarrierDepot`, `CarrierState`, `CargoSlot`
- `pathfinding.rs` — `Path`, `PathRequest`, A* implementation using `WalkabilityGrid`
- `systems/job_generator.rs` — scans inventories, emits jobs with priority
- `systems/carrier.rs` — claim, pickup, deliver, wait, return-to-depot
- `systems/delivery.rs` — arrival handling, inventory updates
- `systems/pathfinding.rs` — resolve queued A* requests
- `systems/job_cleanup.rs` — remove `Done`/`Cancelled` jobs
- Path re-computation on `MapChangedEvent`
- Visible carrier entities walking tile-by-tile along paths

### Verification
- Place: Carrier Depot + Farm + Bakery with road between them
- Carrier spawns from depot, picks up Grain from Farm, delivers to Bakery
- Bakery starts producing Bread autonomously
- Block path by placing a building → carrier re-paths around it
- Remove the source building → job cancels, carrier returns to idle

---

## Phase 5: Science, Population & Win Condition 🔲

**Goal:** Full gameplay loop from settlement to Scholar Housing unlock.

### Deliverables
- `scientist.rs` — `Scientist`, `ScientistState`, `ScientistTier`
- `systems/scientist.rs` — movement, lab assignment, state machine
- `systems/dawn.rs` — bread consumption, housing state, scientist activation
- `ColonistHouse` component, `HousingState`, depot capacity penalty
- Laboratory system — KP generation with scientist present
- Tech tree UI — spend KP, apply multipliers
- Win condition check — `ScholarHousing` unlocked triggers Tier 1 completion screen

### Verification
- Build full chain: Farm → Bakery → Scientist House + Lab + Paper Mill + Glassworks + Carrier Depot
- Scientist spawns, walks to lab, lab produces KP
- Remove Bread supply → Scientist goes Inactive, lab stalls
- Restore Bread → Scientist recovers next dawn
- Accumulate 30 KP → unlock Scholar Housing → win screen shows
- Colonist House without Bread → depot capacity decreases (fewer carriers)

---

## Phase 6: Art, Audio & Polish 🔲

**Goal:** Replace all placeholders with the "Brass & Parchment" visual identity.

### Deliverables
- Isometric pixel art tileset (terrain types: parchment-style crosshatch)
- Building sprite sheets (3 frames: blueprint wireframe → construction → active)
- Carrier and Scientist walk cycle sprites (4 directions × 4 frames)
- Particle effects: smoke (bakery, glassworks), teal glow (lab), sparks (potter)
- Day/night palette shift (desaturate + warm window glow)
- Stall icons: red ink stamp style
- Tech tree UI: branching ink diagram on parchment
- Sound design: ambient (wind, water, birds), building-specific (hammer, fire, bubbling), UI clicks
- Title screen with parchment-style logo

### Verification
- Visual inspection: all buildings, terrain, and units have final art
- Day/night transition is smooth and readable
- Stall indicators are clearly visible without pausing
- Audio does not clip, loops seamlessly

---

## Phase Dependencies

```
Phase 0 ✅ ──► Phase 1 ✅ ──► Phase 2 ──┬──► Phase 3 ──┬──► Phase 5 ──► Phase 6
                                         └──► Phase 4 ──┘
```

Phases 3 and 4 can be developed in parallel since production and carrier systems have independent data flows. They converge in Phase 5, which requires both.

---

## Verification Plan

### Automated Tests (per phase)
- **Unit tests** for pure logic: `Inventory::available()`, `Inventory::is_full()`, `tile_move_cost()`, `apply_output_multiplier()`, `effective_inputs()`, A* pathfinding on known grids
- **ECS integration tests** for system behavior: run a mini-world for N ticks and assert state (e.g., "Farm with empty inventory produces 2 Grain after 15 ticks")
- Run with: `cargo test`

### Manual Play-Testing (Phase 5+)
- Full playthrough: Can a player reach 30 KP and unlock Scholar Housing within ~20 game-days?
- Stress test: Place maximum buildings, verify carriers don't deadlock
- Edge case: Block all paths with buildings, verify carriers enter `Waiting(PathBlocked)` and recover when path opens
