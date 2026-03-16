use bevy::{input::{ButtonInput, mouse::MouseWheel}, prelude::*};

const PAN_SPEED: f32 = 500.0;
const ZOOM_SPEED: f32 = 0.1;
const MIN_SCALE: f32 = 0.25;
const MAX_SCALE: f32 = 4.0;
/// Distance from screen edge that triggers pan (pixels).
const EDGE_PAN_MARGIN: f32 = 20.0;
const EDGE_PAN_SPEED: f32 = 350.0;

pub fn camera_movement(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut scroll: MessageReader<MouseWheel>,
    windows: Query<&Window>,
    mut query: Query<(&mut Transform, &mut Projection), With<Camera>>,
) {
    let scroll_delta: f32 = scroll.read().map(|ev| ev.y).sum();

    let mut dir = Vec3::ZERO;
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        dir.x -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        dir.x += 1.0;
    }
    if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) {
        dir.y += 1.0;
    }
    if keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS) {
        dir.y -= 1.0;
    }

    // Edge-of-screen panning
    if let Ok(window) = windows.single() {
        if let Some(cursor_pos) = window.cursor_position() {
            let w = window.width();
            let h = window.height();

            if cursor_pos.x < EDGE_PAN_MARGIN {
                dir.x -= EDGE_PAN_SPEED / PAN_SPEED;
            } else if cursor_pos.x > w - EDGE_PAN_MARGIN {
                dir.x += EDGE_PAN_SPEED / PAN_SPEED;
            }

            if cursor_pos.y < EDGE_PAN_MARGIN {
                dir.y += EDGE_PAN_SPEED / PAN_SPEED; // Screen Y is flipped
            } else if cursor_pos.y > h - EDGE_PAN_MARGIN {
                dir.y -= EDGE_PAN_SPEED / PAN_SPEED;
            }
        }
    }

    for (mut transform, mut projection) in query.iter_mut() {
        let z = transform.translation.z;
        transform.translation += dir * PAN_SPEED * time.delta_secs();
        transform.translation.z = z;

        let Projection::Orthographic(ortho) = &mut *projection else {
            continue;
        };
        if scroll_delta != 0.0 {
            ortho.scale -= scroll_delta * ZOOM_SPEED;
            ortho.scale = ortho.scale.clamp(MIN_SCALE, MAX_SCALE);
        }
    }
}
