use bevy::prelude::*;

use crate::building::BuildingKind;
use crate::systems::placement::PlacementSelection;

/// Marker for an individual toolbar slot. Stores which building kind it represents.
#[derive(Component)]
pub struct ToolbarSlot {
    pub kind: BuildingKind,
}

/// Marker for the slot background (for highlighting).
#[derive(Component)]
pub struct ToolbarSlotBg {
    pub kind: BuildingKind,
}

/// All placeable buildings in toolbar order, with their hotkeys.
const TOOLBAR_BUILDINGS: [(BuildingKind, &str); 10] = [
    (BuildingKind::Farm, "1"),
    (BuildingKind::ReedBed, "2"),
    (BuildingKind::Woodcutter, "3"),
    (BuildingKind::Bakery, "4"),
    (BuildingKind::PaperMill, "5"),
    (BuildingKind::Glassworks, "6"),
    (BuildingKind::Warehouse, "7"),
    (BuildingKind::CarrierDepot, "8"),
    (BuildingKind::ColonistHouse, "9"),
    (BuildingKind::SandPit, "0"),
];

/// Colors
const TOOLBAR_BG: Color = Color::srgba(0.231, 0.184, 0.184, 0.90);
const SLOT_DEFAULT_BG: Color = Color::srgba(0.28, 0.24, 0.22, 0.80);
const SLOT_HOVER_BG: Color = Color::srgba(0.40, 0.35, 0.30, 0.90);
const SLOT_SELECTED_BG: Color = Color::srgba(0.85, 0.75, 0.45, 0.95);
const TEXT_DIM: Color = Color::srgb(0.70, 0.65, 0.58);
const HOTKEY_COLOR: Color = Color::srgb(0.90, 0.82, 0.60);

/// Spawns the toolbar at the bottom-center of the screen.
pub fn setup_toolbar(mut commands: Commands) {
    // Outer container: anchored to bottom center
    let outer = commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(12.0),
            left: Val::Px(0.0),
            right: Val::Px(0.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::FlexEnd,
            ..default()
        })
        .id();

    // Inner bar with background
    let bar = commands
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                column_gap: Val::Px(4.0),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(TOOLBAR_BG),
            BorderColor::all(Color::srgba(0.60, 0.52, 0.38, 0.70)),
        ))
        .id();

    commands.entity(outer).add_child(bar);

    for (kind, hotkey) in &TOOLBAR_BUILDINGS {
        let slot = spawn_toolbar_slot(&mut commands, *kind, hotkey);
        commands.entity(bar).add_child(slot);
    }
}

fn spawn_toolbar_slot(commands: &mut Commands, kind: BuildingKind, hotkey: &str) -> Entity {
    let building_color = kind.debug_color();

    let slot = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(Val::Px(6.0)),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                min_width: Val::Px(72.0),
                ..default()
            },
            BackgroundColor(SLOT_DEFAULT_BG),
            BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.0)),
            ToolbarSlot { kind },
            ToolbarSlotBg { kind },
            Interaction::default(),
        ))
        .id();

    // Hotkey label
    let hotkey_label = commands
        .spawn((
            Text::new(format!("[{}]", hotkey)),
            TextFont {
                font_size: 11.0,
                ..default()
            },
            TextColor(HOTKEY_COLOR),
        ))
        .id();

    // Color swatch (building category color)
    let swatch = commands
        .spawn((
            Node {
                width: Val::Px(36.0),
                height: Val::Px(18.0),
                margin: UiRect::vertical(Val::Px(4.0)),
                border: UiRect::all(Val::Px(1.0)),
                border_radius: BorderRadius::all(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(building_color),
            BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.50)),
        ))
        .id();

    // Building name
    let name_label = commands
        .spawn((
            Text::new(kind_short_name(kind)),
            TextFont {
                font_size: 11.0,
                ..default()
            },
            TextColor(TEXT_DIM),
        ))
        .id();

    commands.entity(slot).add_children(&[hotkey_label, swatch, name_label]);
    slot
}

/// Updates toolbar slot visuals based on selection and hover state.
pub fn update_toolbar(
    selection: Res<PlacementSelection>,
    mut slot_q: Query<(
        &ToolbarSlotBg,
        &Interaction,
        &mut BackgroundColor,
        &mut BorderColor,
    )>,
) {
    for (slot_bg, interaction, mut bg, mut border) in slot_q.iter_mut() {
        let is_selected = selection.kind == Some(slot_bg.kind);

        if is_selected {
            *bg = BackgroundColor(SLOT_SELECTED_BG);
            *border = BorderColor::all(Color::srgb(0.90, 0.78, 0.35));
        } else {
            match interaction {
                Interaction::Hovered => {
                    *bg = BackgroundColor(SLOT_HOVER_BG);
                    *border = BorderColor::all(Color::srgba(0.70, 0.62, 0.45, 0.60));
                }
                _ => {
                    *bg = BackgroundColor(SLOT_DEFAULT_BG);
                    *border = BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.0));
                }
            }
        }
    }
}

/// Handles mouse clicks on toolbar slots to select buildings.
pub fn toolbar_click_system(
    slot_q: Query<(&ToolbarSlot, &Interaction), Changed<Interaction>>,
    mut selection: ResMut<PlacementSelection>,
) {
    for (slot, interaction) in slot_q.iter() {
        if *interaction == Interaction::Pressed {
            if selection.kind == Some(slot.kind) {
                selection.kind = None;
            } else {
                selection.kind = Some(slot.kind);
            }
        }
    }
}

/// Short display name for toolbar (space is tight).
fn kind_short_name(kind: BuildingKind) -> &'static str {
    match kind {
        BuildingKind::Farm => "Farm",
        BuildingKind::ReedBed => "Reed Bed",
        BuildingKind::Woodcutter => "Woodcut.",
        BuildingKind::Bakery => "Bakery",
        BuildingKind::PaperMill => "Paper M.",
        BuildingKind::Glassworks => "Glass W.",
        BuildingKind::Warehouse => "Warehs.",
        BuildingKind::CarrierDepot => "Depot",
        BuildingKind::ColonistHouse => "House",
        BuildingKind::SandPit => "Sand Pit",
        _ => "???",
    }
}
