# Runbook — Logistica

## Prerequisites

- **Rust** (stable toolchain) — install via [rustup.rs](https://rustup.rs)
- **Bevy dependencies** — on macOS these come automatically via Cargo

## Commands

**Run (development mode):**
```bash
cargo run
```
The project uses `dynamic_linking` for Bevy and optimized dependency compilation (`opt-level = 3` for deps, `1` for your code), so incremental rebuilds are fast after the first compile.

**Build only:**
```bash
cargo build
```

**Release build (optimized, for distribution):**
```bash
cargo build --release
./target/release/logistica
```

**Check for compile errors without building:**
```bash
cargo check
```

**Run tests:**
```bash
cargo test
```

## First Build Note

The first `cargo build` will take several minutes — Bevy is a large dependency. Subsequent builds are much faster due to `dynamic_linking` and the incremental compiler.

---

## How to Play

### Camera Controls

| Action | Keys |
|:-------|:-----|
| Pan left | `A` or `←` |
| Pan right | `D` or `→` |
| Pan up | `W` or `↑` |
| Pan down | `S` or `↓` |
| Zoom in | Scroll wheel up |
| Zoom out | Scroll wheel down |

The camera starts centered on the map. Zoom range is 0.25× to 4×.

### Building Placement

#### 1. Select a building

Press a number key to select a building type. The terminal will log which building you selected.

| Key | Building | Category |
|:----|:---------|:---------|
| `1` | Farm | Extractor |
| `2` | Reed Bed | Extractor |
| `3` | Woodcutter | Extractor |
| `4` | Bakery | Processor |
| `5` | Paper Mill | Processor |
| `6` | Glassworks | Processor |
| `7` | Warehouse | Infrastructure |
| `8` | Carrier Depot | Infrastructure |
| `9` | Colonist House | Housing |
| `0` | Sand Pit | Extractor |
| `Esc` | Deselect (cancel) | — |

#### 2. Place the building

**Left-click** on a tile to place the selected building. Hold Shift to suppress placement (e.g. while panning).

#### 3. Watch it build

Buildings start as **pale blue rectangles** (blueprint color `#7EB8DA`). After enough ticks in `FixedUpdate`, they transition to their category color and become `Active`.

### Terrain Requirements

Not every building can go on any tile. Placement is rejected (with a log message) if the terrain doesn't match:

| Building | Required Terrain | Tile Color |
|:---------|:-----------------|:-----------|
| Farm | **Fertile** | Rich green `#8BB056` |
| Reed Bed | **Wetland** | Teal moss `#6A8B7A` |
| Sand Pit | **Sandy** | Warm tan |
| Clay Pit | **Clay** | Earthy tan |
| Woodcutter | Any walkable (must have **Forest** within 4 tiles) | — |
| All others | Any walkable tile (including Grass) | — |

> **Tip:** The center 10×10 area is always **Grass** (the starting zone). Farms cannot go there — you need to find Fertile patches near rivers. Pan around the map to find different terrain types.

### Terrain Color Guide

| Terrain | Color | Walkable? |
|:--------|:------|:----------|
| Grass | Sage green `#B8C98A` | ✅ |
| Fertile | Rich green `#8BB056` | ✅ |
| Forest | Deep olive `#5C7A3E` | ✅ |
| Sandy | Warm tan `#D4C8A0` | ✅ |
| Clay | Earthy tan `#C4A078` | ✅ |
| Rocky | Grey `#8A8A8A` | ✅ |
| Wetland | Teal moss `#6A8B7A` | ❌ |
| Water | Steel blue `#5B8FA8` | ❌ |

### Construction Times

Each building takes a set number of `FixedUpdate` ticks to complete construction:

| Building | Ticks |
|:---------|------:|
| Reed Bed, Sand Pit, Clay Pit, Woodcutter | 8 |
| Farm, Warehouse, Colonist House, Potter | 10 |
| Carrier Depot | 12 |
| Bakery, Paper Mill, Scientist House | 15 |
| Glassworks | 20 |
| Laboratory | 25 |

### Reading the Terminal

All feedback is logged to the terminal where you ran `cargo run`:

- `Selected building: Some(Farm)` — you pressed a number key
- `Placed Farm at GridPos { x: 35, y: 30 }` — successful placement
- `Placement rejected: Farm requires Fertile, tile is Grass` — wrong terrain
- `Placement rejected: tile ... already occupied` — overlap
- `Placement rejected: tile ... not walkable` — Water/Wetland tile
- `Placement rejected: Woodcutter requires Forest within radius 4` — no forest nearby

---

## Phase 2 Verification Checklist

Run the game with `cargo run` and verify each item by reading terminal logs and observing the window.

### ✅ Test 1: Terrain-restricted placement

1. Press `1` (Farm). Terminal logs: `Selected building: Some(Farm)`
2. Left-click a **Grass** tile (sage green, center area) → expect rejection log: `requires Fertile, tile is Grass`
3. Pan to find a **Fertile** patch (rich green, near rivers)
4. Left-click a Fertile tile → expect: `Placed Farm at ...` and a pale blue rectangle appears

### ✅ Test 2: Construction → Active transition

1. After placing a building, observe the pale blue (blueprint) rectangle
2. Wait ~10 ticks (Farm) — the rectangle changes to **rich green** `#8BB056`, indicating `Active` state
3. This happens automatically via the `FixedUpdate` schedule

### ✅ Test 3: Overlap rejection

1. Place a building on a tile
2. Try to place another building on the **same tile**
3. Terminal should log: `Placement rejected: tile ... already occupied`

### ✅ Test 4: Unwalkable tile rejection

1. Press any building key
2. Click on a **Water** tile (steel blue) or **Wetland** tile (teal moss)
3. Terminal should log: `Placement rejected: tile ... not walkable`

### ✅ Test 5: Woodcutter forest adjacency

1. Press `3` (Woodcutter)
2. Click a tile with no Forest within 4 tiles → rejection: `requires Forest within radius 4`
3. Click a tile near a Forest patch → placement succeeds

---

## Project Layout

```
src/
├── main.rs              # Entry point, Bevy App setup
├── building.rs          # Building components, registry, definitions
├── desirability.rs      # Desirability map
├── inventory.rs         # Inventory components
├── map_and_terrain.rs   # Tile map generation, terrain
├── camera.rs            # Camera pan/zoom system
├── tile.rs              # Tile types/components
├── types.rs             # Shared types (GridPos, Item, TerrainType)
└── systems/
    ├── mod.rs
    ├── placement.rs     # Building selection + placement system
    ├── construction.rs  # Construction tick countdown
    └── building_renderer.rs  # Sprite spawning + color updates
```
