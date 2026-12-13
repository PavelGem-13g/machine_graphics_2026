use avian3d::prelude::*;
use bevy::{camera::ScalingMode, prelude::*};

use crate::experiments::Station;

const FLOOR_WIDTH: f32 = 3.5;
const FLOOR_HEIGHT: f32 = 0.44;
const FLOOR_LENGTH: f32 = 8.6;

pub(super) fn spawn_camera_and_light(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 10.8,
            },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(0.0, 12.0, 14.0).looking_at(Vec3::new(0.0, 0.8, 0.0), Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 9_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-4.0, 8.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

pub(super) fn spawn_platforms(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let floor = meshes.add(Cuboid::new(FLOOR_WIDTH, FLOOR_HEIGHT, FLOOR_LENGTH));
    let floor_material = materials.add(Color::srgb(0.19, 0.27, 0.39));
    let stripe = meshes.add(Cuboid::new(FLOOR_WIDTH - 0.28, 0.012, 0.025));
    let stripe_material = materials.add(Color::srgb(0.26, 0.38, 0.51));

    for station in Station::ALL {
        let x = station.center_x();
        commands.spawn((
            Mesh3d(floor.clone()),
            MeshMaterial3d(floor_material.clone()),
            Transform::from_xyz(x, -FLOOR_HEIGHT / 2.0, 0.0),
            RigidBody::Static,
            Collider::cuboid(FLOOR_WIDTH, FLOOR_HEIGHT, FLOOR_LENGTH),
            Friction::new(0.40),
            Restitution::new(0.0),
        ));
        for z in -4..=4 {
            commands.spawn((
                Mesh3d(stripe.clone()),
                MeshMaterial3d(stripe_material.clone()),
                Transform::from_xyz(x, 0.006, z as f32 * 0.9),
            ));
        }
    }
}
