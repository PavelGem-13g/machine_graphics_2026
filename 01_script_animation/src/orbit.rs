use std::f32::consts::TAU;

use bevy::prelude::*;

pub(super) struct OrbitPath {
    center: Vec3,
    radius: f32,
    vertical_amplitude: f32,
    period: f32,
}

impl Default for OrbitPath {
    fn default() -> Self {
        Self {
            center: Vec3::new(0.0, 1.15, 0.0),
            radius: 3.55,
            vertical_amplitude: 0.56,
            period: 8.0,
        }
    }
}

impl OrbitPath {
    pub(super) fn center(&self) -> Vec3 {
        self.center
    }

    pub(super) fn position(&self, phase: f32) -> Vec3 {
        let (sin, cos) = phase.sin_cos();
        self.center
            + Vec3::new(
                self.radius * cos,
                self.vertical_amplitude * sin,
                self.radius * sin,
            )
    }

    pub(super) fn pose(&self, phase: f32) -> Transform {
        let (sin, cos) = phase.sin_cos();

        let tangent = Vec3::new(
            -self.radius * sin,
            self.vertical_amplitude * cos,
            self.radius * cos,
        );
        let mut pose =
            Transform::from_translation(self.position(phase)).looking_to(tangent, Vec3::Y);
        pose.rotate_local_z(0.32 * (phase * 2.0).sin());
        pose
    }
}

#[derive(Component)]
pub(super) struct OrbitFlight {
    path: OrbitPath,
    phase: f32,
    paused: bool,
}

impl OrbitFlight {
    pub(super) fn new(path: OrbitPath) -> Self {
        Self {
            path,
            phase: 0.0,
            paused: false,
        }
    }

    pub(super) fn period(&self) -> f32 {
        self.path.period
    }

    pub(super) fn is_paused(&self) -> bool {
        self.paused
    }

    fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }

    fn restart(&mut self) {
        self.phase = 0.0;
    }

    fn advance(&mut self, seconds: f32) {
        if !self.paused {
            self.phase = (self.phase + TAU * seconds / self.period()).rem_euclid(TAU);
        }
    }

    fn pose(&self) -> Transform {
        self.path.pose(self.phase)
    }
}

pub(super) fn update_flight(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut satellite: Single<(&mut OrbitFlight, &mut Transform)>,
) {
    let (flight, transform) = &mut *satellite;
    if keyboard.just_pressed(KeyCode::Space) {
        flight.toggle_pause();
    }
    if keyboard.just_pressed(KeyCode::KeyR) {
        flight.restart();
    } else {
        flight.advance(time.delta_secs());
    }
    **transform = flight.pose();
}
