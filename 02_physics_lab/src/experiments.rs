use avian3d::prelude::*;
use bevy::prelude::*;

use crate::body::{BodyBlueprint, BodyShape, ContactMaterial, TrialBody};

const CYAN: Color = Color::srgb(0.27, 0.83, 0.92);
pub(super) const GOLD: Color = Color::srgb(1.0, 0.60, 0.22);

#[derive(Clone, Copy)]
pub(super) enum Station {
    Bounce,
    Sliding,
    Dominoes,
}

impl Station {
    pub(super) const ALL: [Self; 3] = [Self::Bounce, Self::Sliding, Self::Dominoes];

    pub(super) fn center_x(self) -> f32 {
        match self {
            Self::Bounce => -3.8,
            Self::Sliding => 0.0,
            Self::Dominoes => 3.8,
        }
    }

    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Bounce => "BOUNCE",
            Self::Sliding => "SLIDING",
            Self::Dominoes => "DOMINOES",
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct SurfaceCase {
    pub(super) color: Color,
    pub(super) surface: ContactMaterial,
}

pub(super) const BOUNCE_CASES: [SurfaceCase; 2] = [
    SurfaceCase {
        color: CYAN,
        surface: ContactMaterial::new(0.5, 0.84),
    },
    SurfaceCase {
        color: GOLD,
        surface: ContactMaterial::new(0.5, 0.08),
    },
];

pub(super) const SLIDING_CASES: [SurfaceCase; 2] = [
    SurfaceCase {
        color: CYAN,
        surface: ContactMaterial::new(0.35, 0.0),
    },
    SurfaceCase {
        color: GOLD,
        surface: ContactMaterial::new(0.95, 0.0),
    },
];

#[derive(Resource)]
pub(super) struct Experiments {
    bodies: Vec<BodyBlueprint>,
}

impl Experiments {
    fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let ball = BodyShape::sphere(meshes, 0.42);
        let slider = BodyShape::cuboid(meshes, Vec3::new(0.83, 0.34, 0.80));
        let domino = BodyShape::cuboid(meshes, Vec3::new(0.95, 1.26, 0.23));
        let mut bodies = Vec::new();

        for (offset, case) in [-0.84, 0.84].into_iter().zip(BOUNCE_CASES) {
            bodies.push(BodyBlueprint {
                shape: ball.clone(),
                appearance: materials.add(case.color),
                surface: case.surface,
                position: Vec3::new(Station::Bounce.center_x() + offset, 3.8, 0.85),
                velocity: Vec3::ZERO,
                density: 1.0,
            });
        }

        for (offset, case) in [-0.84, 0.84].into_iter().zip(SLIDING_CASES) {
            bodies.push(BodyBlueprint {
                shape: slider.clone(),
                appearance: materials.add(case.color),
                surface: case.surface,
                position: Vec3::new(Station::Sliding.center_x() + offset, 0.18, -3.0),
                velocity: Vec3::Z * 3.8,
                density: 1.0,
            });
        }

        let domino_x = Station::Dominoes.center_x();
        let tile = materials.add(Color::srgb(0.66, 0.52, 0.94));
        for index in 0..9 {
            bodies.push(BodyBlueprint {
                shape: domino.clone(),
                appearance: tile.clone(),
                surface: ContactMaterial::new(0.8, 0.05),
                position: Vec3::new(domino_x, 0.63, 2.0 - 0.63 * index as f32),
                velocity: Vec3::ZERO,
                density: 1.0,
            });
        }
        bodies.push(BodyBlueprint {
            shape: ball,
            appearance: materials.add(GOLD),
            surface: ContactMaterial::new(0.5, 0.1),
            position: Vec3::new(domino_x, 0.43, 3.6),
            velocity: Vec3::NEG_Z * 5.5,
            density: 3.0,
        });

        Self { bodies }
    }

    fn spawn(&self, commands: &mut Commands) {
        for body in &self.bodies {
            body.spawn(commands);
        }
    }
}

pub(super) fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut clock: ResMut<Time<Physics>>,
) {
    clock.pause();
    let experiments = Experiments::new(&mut meshes, &mut materials);
    experiments.spawn(&mut commands);
    commands.insert_resource(experiments);
}

pub(super) fn replay(
    mut commands: Commands,
    bodies: Query<Entity, With<TrialBody>>,
    experiments: Res<Experiments>,
    mut clock: ResMut<Time<Physics>>,
) {
    for entity in &bodies {
        commands.entity(entity).despawn();
    }
    experiments.spawn(&mut commands);
    clock.unpause();
}
