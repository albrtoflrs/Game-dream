//! Modo de capturas automáticas.
//!
//! Con `GD_CAPTURA=<carpeta>` el juego coloca a Adrián y la cámara en una
//! serie de planos fijos, guarda una imagen de cada uno y se cierra. Sirve para
//! revisar el aspecto visual sin jugar (y en máquinas sin tarjeta gráfica).

use std::path::PathBuf;

use bevy::{
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};

use crate::{
    GameState,
    camera::CameraRig,
    corridor::LoopState,
    interaction::{Door, DoorKind},
    level::{PLAYER_SPAWN, ROOM_SPAWN},
    lucidity::Lucidity,
    player::{HALF_HEIGHT, Motor, Player},
    combat::{Arsenal, Weapon},
};

#[derive(Resource, Clone)]
pub struct CaptureConfig {
    pub dir: PathBuf,
    /// Fotogramas de espera antes de cada captura (estabiliza TAA y sombras).
    pub settle_frames: u32,
}

impl CaptureConfig {
    pub fn from_env() -> Option<Self> {
        let dir = std::env::var("GD_CAPTURA").ok()?;
        let settle_frames = std::env::var("GD_CAPTURA_ESPERA")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(24);
        Some(Self {
            dir: PathBuf::from(dir),
            settle_frames,
        })
    }
}

struct Shot {
    name: &'static str,
    /// Posición de los pies de Adrián.
    feet: Vec3,
    /// Punto al que mira la cámara.
    look_at: Vec3,
    loops: u32,
    lucidity: f32,
    focus: bool,
    true_door_open: bool,
    /// Adrián de cara a la cámara (para ver el personaje de frente).
    face_camera: bool,
    /// Distancia fija de la cámara.
    zoom: Option<f32>,
    /// Arma empuñada.
    weapon: Option<Weapon>,
    /// Golpe congelado en este instante (0 a 1); con el revólver, apuntando.
    swing: Option<f32>,
    /// Giro extra de Adrián (radianes), para verle de perfil.
    turn: f32,
}

fn shots() -> Vec<Shot> {
    let only = std::env::var("GD_CAPTURA_SOLO").ok();
    all_shots()
        .into_iter()
        .filter(|s| only.as_deref().is_none_or(|o| o.split(',').any(|p| s.name.starts_with(p))))
        .collect()
}

fn all_shots() -> Vec<Shot> {
    let base = Shot {
        name: "",
        feet: PLAYER_SPAWN,
        look_at: Vec3::ZERO,
        loops: 0,
        lucidity: 100.0,
        focus: false,
        true_door_open: false,
        face_camera: false,
        zoom: None,
        weapon: None,
        swing: None,
        turn: 0.0,
    };
    vec![
        Shot {
            name: "000-consulta",
            feet: Vec3::new(101.2, 0.0, 99.6),
            look_at: Vec3::new(97.6, 0.9, 97.0),
            ..base
        },
        Shot {
            name: "01-recibidor",
            feet: Vec3::new(0.6, 0.0, 7.4),
            look_at: Vec3::new(0.0, 1.3, 0.0),
            ..base
        },
        Shot {
            name: "02-pasillo",
            feet: Vec3::new(-3.0, 0.0, 0.2),
            look_at: Vec3::new(20.0, 1.2, 0.0),
            loops: 1,
            ..base
        },
        Shot {
            name: "03-pasillo-lente",
            feet: Vec3::new(0.8, 0.0, 0.3),
            look_at: Vec3::new(4.0, 1.1, -1.25),
            loops: 2,
            lucidity: 48.0,
            focus: true,
            ..base
        },
        Shot {
            name: "035-inquilino",
            feet: Vec3::new(-3.0, 0.0, 0.2),
            look_at: Vec3::new(12.0, 1.4, 0.4),
            loops: 3,
            ..base
        },
        Shot {
            name: "04-pasillo-anomalia",
            feet: Vec3::new(-4.5, 0.0, -0.2),
            look_at: Vec3::new(-20.0, 1.4, 0.0),
            loops: 5,
            lucidity: 22.0,
            ..base
        },
        Shot {
            name: "05-salon",
            feet: ROOM_SPAWN + Vec3::new(0.0, 0.0, -0.6),
            look_at: Vec3::new(4.0, 2.2, -17.0),
            loops: 2,
            true_door_open: true,
            ..base
        },
        Shot {
            name: "06-salon-lampara",
            feet: Vec3::new(9.5, 0.0, -13.0),
            look_at: Vec3::new(-3.0, 1.6, -3.5),
            loops: 2,
            true_door_open: true,
            ..base
        },
        Shot {
            name: "00-adrian-frente",
            feet: Vec3::new(0.0, 0.0, 5.0),
            look_at: Vec3::new(0.0, 1.3, 8.0),
            face_camera: true,
            ..base
        },
        Shot {
            name: "001-adrian-cara",
            feet: Vec3::new(0.0, 0.0, 5.0),
            look_at: Vec3::new(0.0, 1.75, 8.0),
            face_camera: true,
            zoom: Some(0.75),
            ..base
        },
        Shot {
            name: "08-dormitorio",
            feet: Vec3::new(-5.2, 0.0, -8.6),
            look_at: Vec3::new(-10.5, 0.9, -3.6),
            loops: 2,
            true_door_open: true,
            ..base
        },
        Shot {
            name: "09-cocina",
            feet: Vec3::new(13.4, 0.0, -13.6),
            look_at: Vec3::new(18.5, 1.0, -8.0),
            loops: 2,
            true_door_open: true,
            ..base
        },
        Shot {
            name: "10-escalera",
            feet: Vec3::new(5.5, 0.0, -10.5),
            look_at: Vec3::new(0.0, 2.0, -15.5),
            loops: 2,
            true_door_open: true,
            ..base
        },
        Shot {
            name: "11-casa-fuera",
            feet: Vec3::new(4.0, 0.0, -15.6),
            look_at: Vec3::new(4.0, 2.0, -50.0),
            loops: 2,
            true_door_open: true,
            ..base
        },
        Shot {
            name: "12-palo",
            feet: Vec3::new(0.0, 0.0, 5.0),
            look_at: Vec3::new(0.0, 1.2, 8.0),
            face_camera: true,
            weapon: Some(Weapon::Club),
            ..base
        },
        Shot {
            name: "18-palo-perfil",
            feet: Vec3::new(0.0, 0.0, 5.0),
            look_at: Vec3::new(0.0, 1.3, 2.0),
            weapon: Some(Weapon::Club),
            turn: std::f32::consts::FRAC_PI_2,
            zoom: Some(2.2),
            ..base
        },
        Shot {
            name: "13-palo-golpe",
            feet: Vec3::new(1.2, 0.0, -11.0),
            look_at: Vec3::new(0.2, 1.2, -13.0),
            loops: 2,
            true_door_open: true,
            weapon: Some(Weapon::Club),
            swing: Some(0.45),
            ..base
        },
        Shot {
            name: "14-revolver",
            feet: Vec3::new(0.0, 0.0, 5.0),
            look_at: Vec3::new(0.0, 1.2, 8.0),
            face_camera: true,
            weapon: Some(Weapon::Revolver),
            ..base
        },
        Shot {
            name: "15-jardin-apuntar",
            feet: Vec3::new(6.0, -0.15, -19.8),
            look_at: Vec3::new(4.5, 1.2, -34.5),
            loops: 2,
            true_door_open: true,
            weapon: Some(Weapon::Revolver),
            swing: Some(0.0),
            ..base
        },
        Shot {
            name: "07-piscina",
            feet: Vec3::new(4.5, 0.0, -15.5),
            look_at: Vec3::new(4.0, -0.5, -26.0),
            loops: 2,
            true_door_open: true,
            ..base
        },
    ]
}

pub struct CapturePlugin;

impl Plugin for CapturePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, |mut next: ResMut<NextState<GameState>>| next.set(GameState::Playing))
            .add_systems(Update, drive.before(crate::player::PlayerSystems::Move));
    }
}

#[allow(clippy::too_many_arguments)]
fn drive(
    mut commands: Commands,
    config: Res<CaptureConfig>,
    mut step: Local<(usize, u32)>,
    mut players: Query<(&mut Transform, &mut Motor), With<Player>>,
    mut rig: ResMut<CameraRig>,
    mut loop_state: ResMut<LoopState>,
    mut lucidity: ResMut<Lucidity>,
    mut doors: Query<&mut Door>,
    mut exit: MessageWriter<AppExit>,
    mut arsenal: ResMut<Arsenal>,
) {
    let shots = shots();
    let (index, frame) = *step;
    if index >= shots.len() {
        if frame > 30 {
            exit.write(AppExit::Success);
        }
        step.1 += 1;
        return;
    }
    let shot = &shots[index];

    if frame == 0 {
        std::fs::create_dir_all(&config.dir).ok();
        if let Ok((mut tf, mut motor)) = players.single_mut() {
            tf.translation = shot.feet + Vec3::Y * (HALF_HEIGHT + 0.02);
            let dir = (shot.look_at - shot.feet).with_y(0.0).normalize_or_zero();
            tf.rotation = Quat::from_rotation_y(f32::atan2(-dir.x, -dir.z));
            if shot.face_camera {
                tf.rotation *= Quat::from_rotation_y(std::f32::consts::PI);
            }
            tf.rotation *= Quat::from_rotation_y(shot.turn);
            motor.velocity = Vec3::ZERO;
            let eye = shot.feet + Vec3::Y * 1.66;
            rig.look_at(eye, shot.look_at);
        }
        rig.zoom = shot.zoom;
        loop_state.loops = shot.loops;
        loop_state.sealed = shot.loops > 0;
        loop_state.escaped = shot.true_door_open;
        lucidity.value = shot.lucidity;
        lucidity.force_focus = shot.focus;
        *arsenal = Arsenal::default();
        if let Some(weapon) = shot.weapon {
            arsenal.give(weapon);
            arsenal.draw = 1.0;
            arsenal.forced_swing = shot.swing;
        }
        for mut door in &mut doors {
            match door.kind {
                DoorKind::Entrance => {
                    door.target = if shot.loops > 0 { 0.0 } else { 1.75 };
                }
                DoorKind::True => {
                    door.target = if shot.true_door_open { 1.75 } else { 0.0 };
                }
            }
        }
    }
    // Mantener la Lucidez fija durante el plano.
    lucidity.value = shot.lucidity;

    if frame == config.settle_frames {
        let path = config.dir.join(format!("{}.png", shot.name));
        info!("Captura: {}", path.display());
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    }
    if frame >= config.settle_frames + 6 {
        *step = (index + 1, 0);
    } else {
        step.1 += 1;
    }
}
