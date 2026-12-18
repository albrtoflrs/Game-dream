//! Prólogo: la consulta de Adrián (el mundo real).
//!
//! La partida empieza aquí. Elías duerme en el sillón de hipnosis y el
//! metrónomo marca el ritmo. Al detener el metrónomo, fundido a negro y Adrián
//! despierta dentro de la mente de Elías, en el recibidor de la casa.

use bevy::prelude::*;

use crate::{
    GameState,
    camera::CameraRig,
    level::{CONSULTA_SPAWN, PLAYER_SPAWN},
    player::{Checkpoint, HALF_HEIGHT, Motor, Player},
    story::{Beat, Fade, StoryEvent},
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// En la consulta, con el metrónomo en marcha.
    Consulta,
    /// Se ha detenido el metrónomo: fundido a negro (segundos transcurridos).
    Entering(f32),
    /// Ya dentro de la mente.
    Mind,
}

#[derive(Resource, Debug)]
pub struct Prologue {
    pub phase: Phase,
}

impl Prologue {
    pub fn metronome_running(&self) -> bool {
        self.phase == Phase::Consulta
    }

    /// Detiene el metrónomo y empieza la entrada en la mente.
    pub fn stop_metronome(&mut self) {
        if self.phase == Phase::Consulta {
            self.phase = Phase::Entering(0.0);
        }
    }
}

pub struct ProloguePlugin;

impl Plugin for ProloguePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Prologue { phase: Phase::Consulta })
            .add_systems(OnExit(GameState::Start), place_in_consulta)
            .add_systems(Update, enter_mind.run_if(crate::gameplay_active));
    }
}

fn place_in_consulta(
    prologue: Res<Prologue>,
    mut players: Query<(&mut Transform, &mut Motor), With<Player>>,
    mut rig: ResMut<CameraRig>,
) {
    let spawn = if prologue.phase == Phase::Consulta { CONSULTA_SPAWN } else { PLAYER_SPAWN };
    for (mut tf, mut motor) in &mut players {
        tf.translation = spawn + Vec3::Y * (HALF_HEIGHT + 0.02);
        tf.rotation = Quat::IDENTITY;
        motor.velocity = Vec3::ZERO;
    }
    // En la consulta, mirando hacia el sillón y la ventana.
    rig.yaw = 0.35;
    rig.pitch = -0.12;
}

fn enter_mind(
    time: Res<Time>,
    mut prologue: ResMut<Prologue>,
    mut fade: ResMut<Fade>,
    mut checkpoint: ResMut<Checkpoint>,
    mut players: Query<(&mut Transform, &mut Motor), With<Player>>,
    mut rig: ResMut<CameraRig>,
    mut story: MessageWriter<StoryEvent>,
) {
    let Phase::Entering(t) = prologue.phase else { return };
    let t = t + time.delta_secs();
    fade.target = 1.0;
    if t < 2.2 {
        prologue.phase = Phase::Entering(t);
        return;
    }
    // Ya a oscuras: Adrián despierta en el recibidor de la casa.
    for (mut tf, mut motor) in &mut players {
        tf.translation = PLAYER_SPAWN + Vec3::Y * (HALF_HEIGHT + 0.02);
        tf.rotation = Quat::IDENTITY;
        motor.velocity = Vec3::ZERO;
    }
    rig.yaw = 0.0;
    rig.pitch = -0.12;
    checkpoint.0 = PLAYER_SPAWN;
    fade.target = 0.0;
    prologue.phase = Phase::Mind;
    story.write(StoryEvent(Beat::EnterMind));
}
