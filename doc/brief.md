# Project Logistica — Vision & Brief

**Working Title:** *Project Logistica*

**High Concept:** A logistical colony sim where progress is driven by supply chain mastery and scientific discovery — not timers or microtransactions.

**The Scientist Fantasy:** The player is not just a mayor, but a Chief Engineer. You win by optimizing systems so your scientists have the resources and environment to innovate.

---

## Design Pillars

- **Logistics is Life:** Everything must be physically carried by agents. No global inventories.
- **Empirical Progress:** Discovery requires high-tier resource consumption and stable environments.
- **Ethical Design:** No pay-to-win, no artificial wait times, no gambling mechanics.

---

## Core Loop

1. **Extract** — Gather raw materials from terrain (Reed, Grain, Sand, Clay, Firewood).
2. **Process** — Refine into science-grade materials (Paper, Glass) and food (Bread).
3. **Research** — Feed materials to a Laboratory staffed by a Scientist. Produce Knowledge Points (KP).
4. **Discover** — Spend KP on a tech tree.
5. **Optimize** — Unlocked techs improve extraction and processing efficiency, feeding back into step 1.

---

## Key Decisions (Locked)

| Decision | Choice |
| :--- | :--- |
| Tech stack | Rust + Bevy (ECS) |
| Worker model | Physical agents — carriers walk from point A to point B |
| Monetization | None — premium, no dark patterns |
| Scope | Tier 1 prototype first (Tribe → Town) |

---

## Tier 1 Win Condition

**Goal:** Unlock the `Scholar Housing` tech (30 KP).

This requires the player to:
1. Build and sustain the full food chain (Farm → Bakery → Scientist House).
2. Build and sustain the full science input chains (Paper Mill + Glassworks).
3. Keep a Scientist alive and working in the Laboratory long enough to accumulate 30 KP.
4. Spend those KP on the tech tree, reaching `Scholar Housing` last.

Unlocking `Scholar Housing` transitions the game to Tier 2 — no failure state, no reset. The player continues with expanded options. **There is no lose condition in Tier 1.** Stalls and shortages are recoverable friction, not death states.

---

## Scientist Tier Progression (Preview)

| Tier | Needs (Logistics) | Environment Requirement | Output |
| :--- | :--- | :--- | :--- |
| **Novice** | Basic Food + Paper + Glass | Low Noise | Basic KP |
| **Scholar** | Quality Food + Glassware | High Desirability (Near Gardens) | Advanced KP |
| **Expert** | Exotic Goods + Chemicals | Stability | Breakthroughs |

---

## Documentation Index

| Doc | Contents |
| :--- | :--- |
| `tier1_building_chains.md` | All Tier 1 resource chains and dependency graph |
| `data_model.md` | Rust/Bevy components, resources, enums |
| `job_system.md` | Carrier job queue, execution order |
| `production_tick_system.md` | Production cycle, construction, dawn resolution |
| `map_and_terrain.md` | Tile types, placement rules, pathfinding boundary |
