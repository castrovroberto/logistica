# Job System Design

**Scope:** How Carriers get assigned transport tasks. This is the core simulation engine for physical agent movement.

---

## Model: Pull-Based Job Queue

We use a **pull model**: buildings advertise needs, a central Job Queue generates tasks, and idle Carriers claim them. Carriers are never pushed a task — they always ask for work.

> **Why pull over push?**
> Push (dispatcher assigns to carrier) creates a central bottleneck and is harder to scale.
> Pull (carrier claims from queue) is naturally concurrent and maps cleanly to Bevy's ECS systems.

---

## Core Concepts

### Job

A `Job` represents a single transport task:

```
Job {
    id:          JobId,
    state:       JobState,
    item:        Item,
    quantity:    u32,
    source:      Entity,   // Building to pick up from
    destination: Entity,   // Building to deliver to
    priority:    u8,       // 0 = lowest, 255 = highest
}

JobState {
    Open,               // Unclaimed, available in queue
    Claimed(carrier),   // A Carrier has accepted it
    InProgress(carrier),// Carrier is moving/carrying
    Done,               // Delivered, ready to remove
    Cancelled,          // Source/destination no longer valid
}
```

### Job Queue

A global resource (Bevy `Resource`) holding all active jobs:

```
JobQueue {
    jobs: Vec<Job>,
}
```

Systems interact with the queue:
- **Job Generator System** — creates new jobs
- **Carrier System** — claims and executes jobs
- **Cleanup System** — removes `Done` and `Cancelled` jobs each tick

---

## Job Lifecycle

```
[Building needs input]
        │
        ▼
Job Generator System
  checks: source.inventory[item] >= quantity?
          destination.inventory[item] < destination.input_threshold[item]?
          no existing Open/Claimed job for this (source, destination, item)?
        │
        ▼ (all true)
   Job created → state: Open → pushed to JobQueue
        │
        ▼
Carrier System (idle Carrier polls queue)
  picks nearest Open job by:
    1. Priority (highest first)
    2. Distance to source (closest first)
        │
        ▼
   Job state → Claimed(carrier)
   Carrier state → MovingToPickup
        │
        ▼
Carrier arrives at source
  source.inventory[item] -= quantity
  carrier.carrying = Some((item, quantity))
  Job state → InProgress(carrier)
  Carrier state → MovingToDeliver
        │
        ▼
Carrier arrives at destination
  destination.inventory[item] += quantity
  carrier.carrying = None
  Job state → Done
  Carrier state → Idle
```

---

## Job Generator System

Runs every tick. For each building, checks its **input requirements** and emits jobs if supply is low.

### Trigger Condition

A job is generated when ALL of the following are true:

1. `destination.inventory[item] < destination.low_threshold[item]`
   — destination is running low on an input
2. A building exists that has `source.inventory[item] >= min_pickup_quantity`
   — a valid source has stock
3. No `Open` or `Claimed` job already exists for `(source, destination, item)`
   — prevent duplicate jobs

### Priority Rules

| Condition                                        | Priority |
| :----------------------------------------------- | :------- |
| Destination inventory at 0 (stalled)             | 200      |
| Destination inventory < 25% of threshold        | 150      |
| Destination inventory < 50% of threshold        | 100      |
| Destination inventory < 75% of threshold        | 50       |
| Preemptive restock (above threshold, warehouse)  | 10       |

---

## Carrier System

Each Carrier is a Bevy entity with the following components:

```
Carrier {
    state:    CarrierState,
    carrying: Option<(Item, u32)>,
    speed:    f32,
    capacity: u32,
    depot:    Entity,   // Home depot — carrier returns here when idle too long
}

CarrierState {
    Idle,
    MovingToPickup   { job_id: JobId, path: Path },
    MovingToDeliver  { job_id: JobId, path: Path },
    Waiting          { job_id: JobId, reason: WaitReason, ticks_waited: u32 },
    ReturningToDepot { path: Path },
}

WaitReason {
    SourceEmpty,        // Source ran out before arrival
    DestinationFull,    // Destination full, nowhere to deliver
    PathBlocked,        // No walkable path exists
}
```

**Depot return behavior:** A carrier in `Idle` state that finds no claimable job after **5 ticks** transitions to `ReturningToDepot`. This prevents idle carriers from clustering at delivery zones. Once back at the depot tile, the carrier returns to `Idle` and resumes polling the job queue normally. Carriers do not return to depot between every delivery — only when genuinely idle.

### Carrier Tick Behavior

```
match carrier.state {
    Idle => {
        if let Some(job) = queue.claim_nearest(carrier.position, carrier.capacity) {
            carrier.idle_ticks = 0;
            carrier.state = MovingToPickup { job_id, path: astar(carrier.pos, job.source) }
        } else {
            carrier.idle_ticks += 1;
            if carrier.idle_ticks >= 5 {
                carrier.idle_ticks = 0;
                carrier.state = ReturningToDepot { path: astar(carrier.pos, carrier.depot) }
            }
        }
    }

    MovingToPickup { job_id, path } => {
        // Recompute path if walkability grid changed since last tick
        if map_changed_event_received {
            path = astar(carrier.pos, job.source);  // re-path on map change event
        }
        advance_along_path(carrier, path);
        if arrived_at_source {
            if source.inventory[item] >= job.quantity {
                pickup(carrier, source, job);
                carrier.state = MovingToDeliver { path: astar(carrier.pos, job.destination) }
            } else {
                // Source ran dry before we arrived — job stale
                job.state = Cancelled;
                carrier.state = Idle;
            }
        }
    }

    MovingToDeliver { job_id, path } => {
        if map_changed_event_received {
            path = astar(carrier.pos, job.destination);  // re-path on map change event
        }
        advance_along_path(carrier, path);
        if arrived_at_destination {
            deliver(carrier, destination, job);
            job.state = Done;
            carrier.state = Idle;
        }
    }

    Waiting { job_id, reason, ticks_waited } => {
        // Re-evaluate each tick — conditions may have changed
        retry_or_cancel(carrier, job, reason, ticks_waited);
        // PathBlocked: retry A* on map_changed_event only, not every tick
    }

    ReturningToDepot { path } => {
        advance_along_path(carrier, path);
        if arrived_at_depot {
            carrier.state = Idle;
        }
    }
}
```

**Path cache invalidation:** Carriers do not re-run A* every tick (expensive). Paths are recomputed only when a `MapChangedEvent` is emitted (building placed/demolished). En-route carriers receive the event and immediately request a new path. `PathBlocked` wait state also only retries on `MapChangedEvent`, not on a timer.

---

## Edge Cases

| Scenario                                     | Handling                                                                 |
| :------------------------------------------- | :----------------------------------------------------------------------- |
| Source runs out before Carrier arrives       | Job → `Cancelled`, Carrier → `Idle`, re-evaluates next tick             |
| Destination full when Carrier arrives        | Carrier → `Waiting(DestinationFull)`, retries for N ticks then cancels  |
| Two Carriers claim the same job              | Solved by ECS system ordering — claim is atomic within a single system run |
| Building is demolished mid-delivery         | Entity despawn triggers job `Cancelled` via lifecycle hook              |
| No path exists (blocked terrain)            | A* returns `None` → Carrier → `Waiting(PathBlocked)`, retries on map change event |
| Carrier capacity < job quantity             | Job is split into multiple smaller jobs at generation time              |

---

## Warehouse as a Buffer

Warehouses sit between producers and consumers. The Job Generator treats them as both source and destination:

```
Reed Bed ──[job: Reed → Warehouse]──► Warehouse ──[job: Reed → Paper Mill]──► Paper Mill
```

This decouples production rate from consumption rate. Without a Warehouse, a slow Reed Bed directly starves the Paper Mill. With one, the Warehouse absorbs variance.

**Warehouse priority:** Restocking a downstream building from a Warehouse always gets higher priority than restocking the Warehouse itself from a producer. This ensures consumers don't stall while warehouses fill.

---

## Bevy Systems Execution Order

```
GameTickSet (fixed timestep):
  0. DawnSystem            — conditional (tick_of_day == 0 only): Bread consumption,
                             housing state update, Scientist activation/deactivation
  1. ConstructionSystem    — advance UnderConstruction timers; transition to Active
  2. ProductionSystem      — buildings consume inputs, produce outputs
  3. JobGeneratorSystem    — scans inventories, emits new jobs
  4. CarrierSystem         — carriers claim jobs, advance along paths
  5. ScientistSystem       — scientist movement and lab assignment
  6. PathfindingSystem     — resolves A* requests queued by CarrierSystem / ScientistSystem
  7. DeliverySystem        — handles arrivals, updates inventories
  8. JobCleanupSystem      — removes Done/Cancelled jobs
  9. StallDetectionSystem  — flags stalled buildings → StallReport (UI feedback)
```

Fixed timestep decouples simulation speed from frame rate — important for fast-forward later.

---

## Decisions

1. **Carrier spawning:** Carriers are a **finite resource** spawned from a `Carrier Depot` building. The depot has a cap; the player must build more depots to field more carriers.
2. **Multi-item jobs:** **Single item type per job, per trip.** Keeps job logic simple and makes carrier utilization a visible, tunable constraint.
3. **Job reservation:** Source inventory is **reserved on claim** (not on pickup). A reserved quantity is unavailable to other jobs, preventing two carriers racing to the same stack.
4. **Tile-aware pathfinding:** A* uses a **tile cost function** from day one. Base cost = 1 per tile. Road tile cost = 0.75 (faster). Rough terrain cost = 2 (slower). This supports the `Road Network` tech unlock without a refactor.
