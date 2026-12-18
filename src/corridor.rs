//! El pasillo que se repite.
//!
//! El pasillo está construido con elementos idénticos cada [`CORRIDOR_PERIOD`]
//! metros. Cuando el jugador se aleja más de medio periodo del centro, lo
//! devolvemos exactamente un periodo atrás: como todo es idéntico, no se nota
//! el salto y el pasillo parece infinito en las dos direcciones.
//!
//! Cada vuelta cambia algo, muy poco ("cambios sutiles"):
//! - 1.ª vuelta: nada visible, solo la sospecha.
//! - 2.ª vuelta: una de cada tres luces se apaga.
//! - 3.ª vuelta en adelante: los retratos se tuercen un poco más cada vez y
//!   aparece una puerta donde antes había un cuadro.
//!
//! La salida es la puerta real de la pared norte, que solo se revela con la
//! Lente de percepción a partir de la 2.ª vuelta.

use bevy::prelude::*;

use crate::{
    level::{CORRIDOR_HALF_WIDTH, CORRIDOR_PERIOD},
    lucidity::Flicker,
    player::Player,
    story::{Beat, StoryEvent},
};

/// Estado del bucle.
#[derive(Resource, Default, Debug)]
pub struct LoopState {
    /// Vueltas completadas (en cualquier dirección).
    pub loops: u32,
    /// El jugador ya ha entrado en el pasillo y la puerta de entrada se ha cerrado.
    pub sealed: bool,
    /// La puerta real se ha abierto: el bucle sigue, pero ya hay salida.
    pub escaped: bool,
}

/// Retrato del pasillo; `side` indica la pared (+1 sur, -1 norte).
#[derive(Component)]
pub struct LoopPortrait {
    pub side: f32,
}

/// Elemento que cambia en la 3.ª vuelta: `show` = true aparece, false desaparece.
#[derive(Component)]
pub struct LoopSurpriseDoor {
    pub show: bool,
}

/// Luz empotrada del pasillo; `goes_dark` = se apaga en la 2.ª vuelta.
#[derive(Component)]
pub struct LoopLight {
    pub goes_dark: bool,
}

pub struct CorridorPlugin;

/// Sistemas del bucle (la cámara se actualiza después).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct CorridorSystems;

impl Plugin for CorridorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LoopState>().add_systems(
            Update,
            (wrap_player, apply_loop_changes)
                .chain()
                .in_set(CorridorSystems)
                .after(crate::player::PlayerSystems::Move),
        );
    }
}

/// ¿Está el jugador dentro del pasillo?
pub fn in_corridor(pos: Vec3) -> bool {
    pos.z.abs() < CORRIDOR_HALF_WIDTH
}

fn wrap_player(
    mut player: Query<&mut Transform, With<Player>>,
    mut state: ResMut<LoopState>,
    mut story: MessageWriter<StoryEvent>,
) {
    let Ok(mut transform) = player.single_mut() else {
        return;
    };
    if !state.sealed || !in_corridor(transform.translation) {
        return;
    }
    let half = CORRIDOR_PERIOD * 0.5;
    let x = transform.translation.x;
    let shift = if x > half {
        -CORRIDOR_PERIOD
    } else if x < -half {
        CORRIDOR_PERIOD
    } else {
        return;
    };
    transform.translation.x += shift;
    state.loops += 1;
    let beat = match state.loops {
        1 => Some(Beat::Loop1),
        2 => Some(Beat::Loop2),
        3 => Some(Beat::Loop3),
        6 => Some(Beat::Loop6),
        _ => None,
    };
    if let Some(beat) = beat {
        story.write(StoryEvent(beat));
    }
}

fn apply_loop_changes(
    state: Res<LoopState>,
    mut portraits: Query<(&mut Transform, &LoopPortrait)>,
    mut surprises: Query<(&mut Visibility, &LoopSurpriseDoor)>,
    mut lights: Query<(&mut Flicker, &LoopLight)>,
    mut applied: Local<Option<u32>>,
) {
    if *applied == Some(state.loops) {
        return;
    }
    *applied = Some(state.loops);
    let loops = state.loops;

    // Retratos cada vez más torcidos, alternando el sentido según la pared.
    let tilt = if loops >= 3 { (loops - 2) as f32 * 0.035 } else { 0.0 };
    for (mut transform, portrait) in &mut portraits {
        let yaw = if portrait.side > 0.0 { std::f32::consts::PI } else { 0.0 };
        transform.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_z(tilt * portrait.side);
    }

    for (mut visibility, surprise) in &mut surprises {
        let visible = (loops >= 3) == surprise.show;
        *visibility = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }

    for (mut flicker, light) in &mut lights {
        flicker.disabled = light.goes_dark && loops >= 2;
    }
}
