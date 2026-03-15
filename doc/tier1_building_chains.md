# Tier 1 Building Chains

**Scope:** The "Tribe to Town" transition. The player has a small settlement and must establish the logistics infrastructure to unlock the first Laboratory tier.

---

## Design Rules

- Every resource must be **physically carried** by a Carrier. No global inventory.
- Buildings have a **local inventory** with a cap (e.g., 20 units).
- A building that runs out of inputs **stops producing** (no magic fallbacks).
- All Tier 1 buildings require only **labor** to construct (no advanced materials).

---

## Resource Types

| Resource    | Category | Description                                      |
| :---------- | :------- | :----------------------------------------------- |
| `Reed`      | Raw      | Harvested from wetlands                          |
| `Clay`      | Raw      | Dug from clay pits                               |
| `Grain`     | Raw      | Grown on farms                                   |
| `Stone`     | Raw      | Quarried from rock outcrops (Tier 2)             |
| `Sand`      | Raw      | Collected from sandy terrain                     |
| `Firewood`  | Raw      | Cut directly by Woodcutter from Forest tiles     |
| `Paper`     | Refined  | Made from Reed                                   |
| `Bread`     | Refined  | Made from Grain + Firewood                       |
| `Clay Pot`  | Refined  | Made from Clay (Tier 2 forward-reference only)   |
| `Glass`     | Refined  | Made from Sand (science input)                   |

---

## Building Chains

### Chain 1: Food (Survival)

```
Farm ──[Grain]──► Bakery ──[Bread]──► Colonist House
                                    ► Scientist House (Novice)
```

| Building         | Input     | Output  | Notes                              |
| :--------------- | :-------- | :------ | :--------------------------------- |
| `Farm`           | —         | Grain   | Requires fertile tile              |
| `Bakery`         | Grain (4) | Bread   | 1 Bread per 4 Grain                |
| `Colonist House` | Bread (1) | —       | Consumes 1 Bread/day per resident  |

---

### Chain 2: Paper (Science Input)

```
Reed Bed ──[Reed]──► Paper Mill ──[Paper]──► Laboratory
```

| Building     | Input    | Output | Notes                      |
| :----------- | :------- | :----- | :------------------------- |
| `Reed Bed`   | —        | Reed   | Requires wetland tile      |
| `Paper Mill` | Reed (3) | Paper  | 1 Paper per 3 Reed         |

---

### Chain 3: Glass (Science Input)

```
Sand Pit ──[Sand]──► Glassworks ──[Glass]──► Laboratory
```

| Building     | Input    | Output | Notes                         |
| :----------- | :------- | :----- | :---------------------------- |
| `Sand Pit`   | —        | Sand   | Requires sandy terrain tile   |
| `Glassworks` | Sand (4) | Glass  | Requires `Fire` (see Chain 4) |

---

### Chain 4: Fire / Fuel (Enabler)

```
Forest tiles ──► Woodcutter ──[Firewood]──► Glassworks
                                          ► Bakery
```

| Building      | Input | Output    | Notes                                                    |
| :------------ | :---- | :-------- | :------------------------------------------------------- |
| `Woodcutter`  | —     | Firewood  | Produces Firewood directly; must be placed near Forest tiles (radius 4) |

> **Design note:** `Forest` is a **tile type**, not a building. There is no `Wood` intermediate resource — the Woodcutter converts proximity to Forest tiles directly into Firewood. Both Bakery and Glassworks require Firewood as a fuel input, creating a shared bottleneck that forces the player to manage wood supply centrally.

---

### Chain 5: Storage & Transport (Infrastructure)

```
Clay Pit ──[Clay]──► Potter ──[Clay Pot]──► (stockpile for Tier 2)
```

| Building    | Input    | Output    | Notes                                                       |
| :---------- | :------- | :-------- | :---------------------------------------------------------- |
| `Clay Pit`  | —        | Clay      | Requires clay terrain tile                                  |
| `Potter`    | Clay (2) | Clay Pot  | Low production priority — does not compete for carriers     |
| `Warehouse` | —        | —         | High-capacity buffer building; acts as source and destination for the Job System |

> **Design note:** `Clay Pot` has **no gameplay function in Tier 1**. Build the chain to stockpile pots for Tier 2, where Carriers will need them to transport liquids and fragile goods. The Potter has low job priority so it never starves critical chains of carrier capacity.

> **Warehouse clarification:** The Warehouse is a pure **buffer** — a building with large inventory caps that the Job System routes resources through. It does not provide an area-of-effect inventory bonus. Its value is decoupling producer rate from consumer rate (see `job_system.md`).

---

## The Laboratory (Tier 1 Science Sink)

```
Paper Mill ──[Paper]──►
                        Laboratory ──[Knowledge Points]──► Tech Tree
Glassworks ──[Glass]──►
Farm/Bakery ──[Bread]──► Scientist House ──[Scientist]──► Laboratory
```

| Building           | Input                   | Output           | Notes                                   |
| :----------------- | :---------------------- | :--------------- | :-------------------------------------- |
| `Scientist House`  | Bread (1/day at dawn)   | Scientist (unit) | Scientist walks to lab; goes Inactive (not despawn) if Bread missing at dawn |
| `Laboratory`       | Paper (1) + Glass (1)   | Knowledge Points | Scientist must be present to produce KP |

**Laboratory stall conditions** (production stops if any are true):
- No Paper in inventory
- No Glass in inventory
- No Scientist assigned (unit walked away or starved)
- Scientist House has no Bread

This makes the food chain a **hard dependency** for science, not just a comfort mechanic.

---

## Full Dependency Graph (Tier 1)

```
Forest tiles    Wetland         Sandy Terrain   Clay Terrain    Fertile Tile
  │               │                 │               │               │
Woodcutter     Reed Bed          Sand Pit        Clay Pit         Farm
  │               │                 │               │               │
Firewood        Reed              Sand            Clay            Grain
  │               │                 │               │               │
  ├──────────► Paper Mill       Glassworks ◄────────┘           Bakery ◄── Firewood
  │               │                 │                               │
  │             Paper             Glass                           Bread
  │               │                 │                               │
  │               └────────┬────────┘              ┌── Colonist House (implicit population)
  │                        │                       │
  │                   Laboratory           Scientist House
  │                        │  ◄────────────────── Scientist (unit)
  │                        │
  ├── Warehouse (Clay Pit → Potter → Clay Pot) [Tier 2 forward-reference]
  │
  └── Knowledge Points → Tech Tree
```

---

## Tier 1 Tech Tree Unlocks (Preview)

These are the research targets that motivate the player to build the above chains:

| Tech              | KP Cost | Effect                                           |
| :---------------- | :------ | :----------------------------------------------- |
| `Basic Irrigation`| 10 KP   | Farms produce +50% Grain                         |
| `Kiln Upgrade`    | 15 KP   | Glassworks produces Glass with 50% less Firewood |
| `Road Network`    | 20 KP   | Carriers move 25% faster on paved tiles          |
| `Scholar Housing` | 30 KP   | Unlocks Tier 2 Scientist (Scholar)               |
