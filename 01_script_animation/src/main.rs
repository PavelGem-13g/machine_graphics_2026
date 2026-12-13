mod hud;
mod orbit;
mod scene;

use bevy::prelude::*;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.018, 0.027, 0.066)))
        .insert_resource(GlobalAmbientLight {
            brightness: 350.0,
            ..default()
        })
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "01 / Orbital Survey".into(),
                resolution: (1100, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, (scene::spawn_scene, hud::spawn_hud))
        .add_systems(Update, (orbit::update_flight, hud::refresh_status).chain())
        .run();
}
