mod body;
mod experiments;
mod hud;
mod scene;

use avian3d::prelude::PhysicsPlugins;
use bevy::{input::common_conditions::input_just_pressed, prelude::*};

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.025, 0.038, 0.068)))
        .insert_resource(GlobalAmbientLight {
            brightness: 350.0,
            ..default()
        })
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "02 / Contact Lab".into(),
                resolution: (1200, 800).into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(PhysicsPlugins::default())
        .add_systems(
            Startup,
            (
                scene::spawn_camera_and_light,
                scene::spawn_platforms,
                experiments::prepare,
                hud::spawn_hud,
            ),
        )
        .add_systems(
            Update,
            experiments::replay.run_if(input_just_pressed(KeyCode::KeyR)),
        )
        .run();
}
