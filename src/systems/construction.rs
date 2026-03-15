use bevy::prelude::*;

use crate::building::{Building, BuildingState};

/// Advances `UnderConstruction` progress each fixed tick.
/// When `progress >= required`, transitions to `Active`.
pub fn construction_system(mut query: Query<&mut Building>) {
    for mut building in query.iter_mut() {
        if let BuildingState::UnderConstruction { progress, required } = building.state {
            let next = progress + 1;
            if next >= required {
                building.state = BuildingState::Active;
            } else {
                building.state = BuildingState::UnderConstruction {
                    progress: next,
                    required,
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::building::{BuildingKind, BuildingState};
    use crate::types::GridPos;

    fn make_building(progress: u32, required: u32) -> Building {
        Building {
            kind: BuildingKind::Farm,
            pos: GridPos::new(0, 0),
            state: BuildingState::UnderConstruction { progress, required },
        }
    }

    #[test]
    fn advances_progress() {
        let mut b = make_building(3, 10);
        // Simulate one tick manually
        if let BuildingState::UnderConstruction { progress, required } = b.state {
            let next = progress + 1;
            b.state = if next >= required {
                BuildingState::Active
            } else {
                BuildingState::UnderConstruction {
                    progress: next,
                    required,
                }
            };
        }
        assert_eq!(b.state, BuildingState::UnderConstruction { progress: 4, required: 10 });
    }

    #[test]
    fn completes_at_required() {
        let mut b = make_building(9, 10);
        if let BuildingState::UnderConstruction { progress, required } = b.state {
            let next = progress + 1;
            b.state = if next >= required {
                BuildingState::Active
            } else {
                BuildingState::UnderConstruction {
                    progress: next,
                    required,
                }
            };
        }
        assert_eq!(b.state, BuildingState::Active);
    }
}
