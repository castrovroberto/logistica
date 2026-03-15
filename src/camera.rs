use bevy::{input::{ButtonInput, mouse::MouseWheel}, prelude::*};

const PAN_SPEED: f32 = 500.0;
const ZOOM_SPEED: f32 = 0.1;
const MIN_SCALE: f32 = 0.25;
const MAX_SCALE: f32 = 4.0;

pub fn camera_movement(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut scroll: MessageReader<MouseWheel>,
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
