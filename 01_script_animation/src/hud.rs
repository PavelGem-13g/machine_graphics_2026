use bevy::prelude::*;

use crate::orbit::OrbitFlight;

#[derive(Component)]
pub(super) struct OrbitStatus;

pub(super) fn spawn_hud(mut commands: Commands) {
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: px(28),
            left: px(32),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            ..default()
        })
        .with_children(|header| {
            header.spawn((
                Text::new("Orbital Survey"),
                TextFont::from_font_size(38.0),
                TextColor(Color::srgb(0.87, 0.97, 1.0)),
            ));
            header.spawn((
                OrbitStatus,
                Text::default(),
                TextFont::from_font_size(17.0),
                TextColor(Color::srgb(0.43, 0.78, 0.89)),
            ));
        });
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: px(26),
            left: px(32),
            ..default()
        },
        Text::new("SPACE  Pause / resume     R  Restart orbit"),
        TextFont::from_font_size(17.0),
        TextColor(Color::srgb(0.74, 0.84, 0.92)),
    ));
}

pub(super) fn refresh_status(
    flight: Single<&OrbitFlight>,
    mut label: Single<&mut Text, With<OrbitStatus>>,
    mut last_paused: Local<Option<bool>>,
) {
    let paused = flight.is_paused();
    if *last_paused != Some(paused) {
        let state = if paused { "Paused" } else { "In orbit" };
        label.0 = format!("{state}  /  Period {:.0} s", flight.period());
        *last_paused = Some(paused);
    }
}
