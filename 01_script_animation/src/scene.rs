use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::orbit::{OrbitFlight, OrbitPath};

pub(super) fn spawn_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(7.5, 6.7, 9.5).looking_at(Vec3::new(0.0, 1.12, 0.0), Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 8_000.0,
            ..default()
        },
        Transform::from_xyz(4.0, 7.0, 2.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    let path = OrbitPath::default();
    spawn_environment(&mut commands, &mut meshes, &mut materials, &path);
    spawn_satellite(&mut commands, &mut meshes, &mut materials, path);
}

fn spawn_environment(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    path: &OrbitPath,
) {
    let planet = materials.add(StandardMaterial {
        base_color: Color::srgb(0.075, 0.47, 0.64),
        perceptual_roughness: 0.75,
        ..default()
    });
    let guide = materials.add(StandardMaterial {
        base_color: Color::srgb(0.26, 0.64, 0.78),
        unlit: true,
        ..default()
    });
    let stars = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.37, 0.57),
        unlit: true,
        ..default()
    });

    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(1.24))),
        MeshMaterial3d(planet),
        Transform::from_translation(path.center()),
    ));

    let marker_mesh = meshes.add(Sphere::new(0.029));
    for index in 0..96 {
        let phase = index as f32 * TAU / 96.0;
        commands.spawn((
            Mesh3d(marker_mesh.clone()),
            MeshMaterial3d(guide.clone()),
            Transform::from_translation(path.position(phase)),
        ));
    }
    for index in 0..180 {
        let angle = index as f32 * 2.399_963;
        let radius = 6.0 + (index * 47 % 113) as f32 * 0.115;
        let height = -1.0 - (index * 13 % 29) as f32 * 0.12;
        commands.spawn((
            Mesh3d(marker_mesh.clone()),
            MeshMaterial3d(stars.clone()),
            Transform::from_xyz(radius * angle.cos(), height, radius * angle.sin()),
        ));
    }
}

fn spawn_satellite(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    path: OrbitPath,
) {
    let shell = materials.add(Color::srgb(0.84, 0.94, 1.0));
    let panels = materials.add(Color::srgb(0.16, 0.35, 0.95));
    let gold = materials.add(Color::srgb(1.0, 0.57, 0.19));
    let body = meshes.add(Cuboid::new(0.44, 0.42, 0.64));
    let arm = meshes.add(Cuboid::new(1.55, 0.055, 0.075));
    let panel = meshes.add(Cuboid::new(0.56, 0.065, 0.46));
    let sensor = meshes.add(Sphere::new(0.14));

    commands
        .spawn((
            path.pose(0.0),
            Visibility::default(),
            OrbitFlight::new(path),
        ))
        .with_children(|satellite| {
            satellite.spawn((Mesh3d(body), MeshMaterial3d(shell.clone())));
            satellite.spawn((Mesh3d(arm), MeshMaterial3d(shell)));
            for side in [-1.0, 1.0] {
                satellite.spawn((
                    Mesh3d(panel.clone()),
                    MeshMaterial3d(panels.clone()),
                    Transform::from_xyz(side * 0.69, 0.0, 0.0),
                ));
            }
            satellite.spawn((
                Mesh3d(sensor),
                MeshMaterial3d(gold),
                Transform::from_xyz(0.0, 0.0, -0.32),
            ));
        });
}
