use bevy::prelude::*;

use crate::experiments::{BOUNCE_CASES, GOLD, SLIDING_CASES, Station};

pub(super) fn spawn_hud(mut commands: Commands) {
    let title = Color::srgb(0.90, 0.95, 1.0);
    let muted = Color::srgb(0.66, 0.76, 0.87);
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: px(25),
            left: px(32),
            ..default()
        },
        Text::new("Contact Lab"),
        TextFont::from_font_size(38.0),
        TextColor(title),
    ));
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: px(40),
            right: px(32),
            ..default()
        },
        Text::new("R  Start / replay experiments"),
        TextFont::from_font_size(17.0),
        TextColor(muted),
    ));
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: percent(13),
            right: percent(13),
            bottom: px(25),
            ..default()
        })
        .with_children(|row| {
            for station in Station::ALL {
                let labels = match station {
                    Station::Bounce => BOUNCE_CASES.map(|case| {
                        (
                            format!("{:.2} restitution", case.surface.restitution),
                            case.color,
                        )
                    }),
                    Station::Sliding => SLIDING_CASES
                        .map(|case| (format!("{:.2} friction", case.surface.friction), case.color)),
                    Station::Dominoes => {
                        [("Heavy ball".into(), GOLD), ("Dynamic tiles".into(), muted)]
                    }
                };
                row.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(3),
                    ..default()
                })
                .with_children(|column| {
                    column.spawn((
                        Text::new(station.title()),
                        TextFont::from_font_size(19.0),
                        TextColor(title),
                    ));
                    for (label, color) in labels {
                        column.spawn((
                            Text::new(label),
                            TextFont::from_font_size(14.0),
                            TextColor(color),
                        ));
                    }
                });
            }
        });
}
