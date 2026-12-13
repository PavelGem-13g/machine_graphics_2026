use avian3d::prelude::*;
use bevy::prelude::*;

#[derive(Component)]
pub(super) struct TrialBody;

#[derive(Clone, Copy)]
pub(super) struct ContactMaterial {
    pub(super) friction: f32,
    pub(super) restitution: f32,
}

impl ContactMaterial {
    pub(super) const fn new(friction: f32, restitution: f32) -> Self {
        Self {
            friction,
            restitution,
        }
    }

    fn components(self) -> (Friction, Restitution) {
        (
            Friction::new(self.friction).with_combine_rule(CoefficientCombine::Multiply),
            Restitution::new(self.restitution).with_combine_rule(CoefficientCombine::Max),
        )
    }
}

#[derive(Clone)]
pub(super) struct BodyShape {
    mesh: Handle<Mesh>,
    collider: Collider,
}

impl BodyShape {
    pub(super) fn sphere(meshes: &mut Assets<Mesh>, radius: f32) -> Self {
        Self {
            mesh: meshes.add(Sphere::new(radius)),
            collider: Collider::sphere(radius),
        }
    }

    pub(super) fn cuboid(meshes: &mut Assets<Mesh>, size: Vec3) -> Self {
        Self {
            mesh: meshes.add(Cuboid::from_size(size)),
            collider: Collider::cuboid(size.x, size.y, size.z),
        }
    }
}

pub(super) struct BodyBlueprint {
    pub(super) shape: BodyShape,
    pub(super) appearance: Handle<StandardMaterial>,
    pub(super) surface: ContactMaterial,
    pub(super) position: Vec3,
    pub(super) velocity: Vec3,
    pub(super) density: f32,
}

impl BodyBlueprint {
    pub(super) fn spawn(&self, commands: &mut Commands) {
        let (friction, restitution) = self.surface.components();
        commands.spawn((
            TrialBody,
            Mesh3d(self.shape.mesh.clone()),
            MeshMaterial3d(self.appearance.clone()),
            Transform::from_translation(self.position),
            RigidBody::Dynamic,
            self.shape.collider.clone(),
            ColliderDensity(self.density),
            LinearVelocity(self.velocity),
            friction,
            restitution,
        ));
    }
}
