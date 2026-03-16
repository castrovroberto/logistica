use bevy::prelude::*;

/// Toast lifetime in seconds.
const TOAST_DURATION: f32 = 3.0;
/// Fade-out starts this many seconds before expiry.
const FADE_START: f32 = 1.0;

// ---------------------------------------------------------------------------
// Event + Components
// ---------------------------------------------------------------------------

/// Send this message to display a toast on screen.
#[derive(Message, Debug, Clone)]
pub struct ToastEvent {
    pub text: String,
    pub kind: ToastKind,
}

#[derive(Debug, Clone, Copy)]
pub enum ToastKind {
    Success,
    Error,
    #[allow(dead_code)]
    Info,
}

impl ToastKind {
    fn color(self) -> Color {
        match self {
            ToastKind::Success => Color::srgb(0.30, 0.70, 0.35),
            ToastKind::Error => Color::srgb(0.80, 0.25, 0.20),
            ToastKind::Info => Color::srgb(0.45, 0.60, 0.80),
        }
    }
}

/// Marker for the toast container (vertical stack in top-right).
#[derive(Component)]
pub struct ToastContainer;

/// Component on each individual toast node.
#[derive(Component)]
pub struct ToastMessage {
    pub timer: f32,
}

// ---------------------------------------------------------------------------
// Systems
// ---------------------------------------------------------------------------

/// Spawns the container node once at startup.
pub fn setup_toast_container(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(16.0),
            right: Val::Px(16.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            align_items: AlignItems::FlexEnd,
            max_width: Val::Px(360.0),
            ..default()
        },
        ToastContainer,
    ));
}

/// Reads `ToastEvent` messages and spawns visible toast nodes.
pub fn spawn_toast_system(
    mut commands: Commands,
    mut events: MessageReader<ToastEvent>,
    container_q: Query<Entity, With<ToastContainer>>,
) {
    let Ok(container) = container_q.single() else {
        return;
    };

    for event in events.read() {
        let accent = event.kind.color();

        let toast_entity = commands
            .spawn((
                Node {
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    border: UiRect::left(Val::Px(4.0)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    max_width: Val::Px(350.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.12, 0.10, 0.08, 0.88)),
                BorderColor::all(accent),
                ToastMessage { timer: 0.0 },
            ))
            .id();

        let text_entity = commands
            .spawn((
                Text::new(event.text.clone()),
                TextFont {
                    font_size: 15.0,
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.90, 0.82)),
            ))
            .id();

        commands.entity(toast_entity).add_child(text_entity);
        commands.entity(container).add_child(toast_entity);
    }
}

/// Updates toast timers — fades out and despawns expired toasts.
pub fn update_toasts(
    mut commands: Commands,
    time: Res<Time>,
    mut toast_q: Query<(Entity, &mut ToastMessage, &mut BackgroundColor)>,
) {
    for (entity, mut toast, mut bg) in toast_q.iter_mut() {
        toast.timer += time.delta_secs();

        if toast.timer >= TOAST_DURATION {
            commands.entity(entity).despawn();
            continue;
        }

        // Fade out during the last FADE_START seconds
        let remaining = TOAST_DURATION - toast.timer;
        if remaining < FADE_START {
            let alpha = remaining / FADE_START;
            let c = bg.0.to_srgba();
            bg.0 = Color::srgba(c.red, c.green, c.blue, 0.88 * alpha);
        }
    }
}
