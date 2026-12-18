//! Cámara en tercera persona, al hombro, y el "look" del juego (posprocesado).

use std::f32::consts::FRAC_PI_2;

use avian3d::prelude::*;
use bevy::{
    anti_alias::taa::TemporalAntiAliasing,
    camera::{Exposure, Hdr},
    core_pipeline::tonemapping::Tonemapping,
    light::VolumetricFog,
    pbr::{ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel},
    post_process::{
        bloom::Bloom,
        effect_stack::{ChromaticAberration, Vignette},
    },
    prelude::*,
};

use crate::{
    Quality, gameplay_active,
    input::PlayerInput,
    lucidity::Lucidity,
    player::{HALF_HEIGHT, Motor, Player, PlayerSystems},
};

/// Orientación y encuadre de la cámara.
#[derive(Resource, Debug)]
pub struct CameraRig {
    /// Giro horizontal (radianes). 0 = mirando hacia -Z (norte).
    pub yaw: f32,
    /// Giro vertical (radianes). Negativo = mirando hacia abajo.
    pub pitch: f32,
    /// Hombro: 1 = derecho, -1 = izquierdo.
    pub shoulder: f32,
    shoulder_smooth: f32,
    distance: f32,
    pivot: Option<Vec3>,
    /// Distancia fija de la cámara (planos de captura); `None` = la normal.
    pub zoom: Option<f32>,
    /// Sacudida (golpes, disparos); se calma sola.
    pub shake: f32,
}

impl Default for CameraRig {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: -0.12,
            shoulder: 1.0,
            shoulder_smooth: 1.0,
            distance: 2.6,
            pivot: None,
            zoom: None,
            shake: 0.0,
        }
    }
}

impl CameraRig {
    pub fn rotation(&self) -> Quat {
        Quat::from_euler(EulerRot::YXZ, self.yaw, self.pitch, 0.0)
    }

    /// Orienta la cámara hacia un punto (usado por el modo de capturas).
    pub fn look_at(&mut self, from: Vec3, target: Vec3) {
        let dir = (target - from).normalize_or_zero();
        self.yaw = f32::atan2(-dir.x, -dir.z);
        self.pitch = dir.y.asin();
        self.pivot = None;
    }
}

#[derive(Component)]
pub struct MainCamera;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraRig>()
            .add_systems(Startup, spawn_camera)
            .add_systems(
                Update,
                (
                    rotate_rig.run_if(gameplay_active).before(PlayerSystems::Move),
                    follow_player
                        .after(PlayerSystems::Move)
                        .after(crate::corridor::CorridorSystems),
                ),
            );
    }
}

fn spawn_camera(mut commands: Commands, quality: Res<Quality>) {
    let mut camera = commands.spawn((
        MainCamera,
        Camera3d::default(),
        Hdr,
        Projection::Perspective(PerspectiveProjection {
            fov: 62f32.to_radians(),
            near: 0.05,
            ..default()
        }),
        Transform::from_xyz(0.0, 2.0, 9.0),
        Tonemapping::AgX,
        Exposure { ev100: 6.2 },
        Bloom {
            intensity: 0.16,
            ..Bloom::NATURAL
        },
        DistanceFog {
            color: Color::srgb(0.006, 0.008, 0.014),
            falloff: FogFalloff::Exponential { density: 0.042 },
            ..default()
        },
        ChromaticAberration {
            intensity: 0.004,
            ..default()
        },
        Vignette {
            intensity: 0.35,
            ..default()
        },
    ));
    // Luz de relleno suave que acompaña a la cámara: separa a los personajes del
    // fondo oscuro (sobre todo en la pantalla pequeña del móvil).
    camera.with_child((
        PointLight {
            color: Color::srgb(0.75, 0.82, 1.0),
            intensity: 55.0,
            range: 7.0,
            radius: 0.5,
            ..default()
        },
        Transform::from_xyz(0.3, 0.4, 0.2),
    ));
    match *quality {
        Quality::High => {
            camera.insert((
                Msaa::Off,
                TemporalAntiAliasing::default(),
                ScreenSpaceAmbientOcclusion {
                    quality_level: ScreenSpaceAmbientOcclusionQualityLevel::High,
                    ..default()
                },
                VolumetricFog {
                    ambient_intensity: 0.0,
                    ..default()
                },
            ));
        }
        Quality::Low => {
            // En Android (resolución interna reducida) el MSAA 4x es caro: FXAA basta.
            if crate::escala::safe_mode() {
                // Sin otra cámara, textura intermedia, MSAA 4x ni efectos de pantalla.
                camera.insert((Msaa::Off, Tonemapping::None));
                camera.remove::<(Hdr, Bloom, ChromaticAberration, Vignette)>();
            } else if crate::escala::reduced() {
                camera.insert((Msaa::Off, bevy::anti_alias::fxaa::Fxaa::default()));
            } else {
                camera.insert(Msaa::Sample4);
            }
        }
    }
}

/// Altura de cámara cómoda al caminar (un poco por encima del hombro, mirando al frente).
const COMFORT_PITCH: f32 = -0.14;

fn rotate_rig(
    time: Res<Time>,
    mut rig: ResMut<CameraRig>,
    input: Res<PlayerInput>,
    lucidity: Res<Lucidity>,
    arsenal: Res<crate::combat::Arsenal>,
    players: Query<&Motor, With<Player>>,
    mut untouched: Local<f32>,
) {
    let dt = time.delta_secs().min(0.1);
    rig.yaw += input.look.x;
    const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.25;
    rig.pitch = (rig.pitch + input.look.y).clamp(-PITCH_LIMIT, 1.0);
    if input.swap_shoulder {
        rig.shoulder = -rig.shoulder;
    }

    // Al caminar sin tocar la cámara, se coloca sola detrás de Adrián, a una
    // altura cómoda. Si la mueves tú, espera un momento antes de volver.
    *untouched = if input.look.length() > 1e-4 { 0.0 } else { *untouched + dt };
    let Ok(motor) = players.single() else { return };
    let velocity = Vec2::new(motor.velocity.x, motor.velocity.z);
    let speed = velocity.length();
    let busy = arsenal.aiming || arsenal.swing.is_some() || lucidity.focusing || motor.ritual_time > 0.0;
    if *untouched > 0.8 && speed > 0.6 && !busy {
        let target = f32::atan2(-velocity.x, -velocity.y);
        let diff = (target - rig.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        // Andando hacia la cámara no gira (daría vueltas sin parar).
        if diff.abs() < 2.2 {
            let strength = (speed / 2.1).min(1.0) * (1.0 - diff.abs() / 2.2).max(0.25);
            rig.yaw += diff * (1.0 - (-1.8 * dt).exp()) * strength;
        }
        rig.pitch += (COMFORT_PITCH - rig.pitch) * (1.0 - (-1.4 * dt).exp());
    }
}

#[allow(clippy::too_many_arguments)]
fn follow_player(
    time: Res<Time>,
    state: Res<State<crate::GameState>>,
    capture: Option<Res<crate::capture::CaptureConfig>>,
    mut rig: ResMut<CameraRig>,
    lucidity: Res<Lucidity>,
    arsenal: Res<crate::combat::Arsenal>,
    players: Query<(Entity, &Transform, &Motor), With<Player>>,
    mut cameras: Query<(&mut Transform, &mut Projection), (With<MainCamera>, Without<Player>)>,
    spatial: SpatialQuery,
) {
    let Ok((player, player_tf, motor)) = players.single() else {
        return;
    };
    let Ok((mut cam_tf, mut projection)) = cameras.single_mut() else {
        return;
    };
    let dt = time.delta_secs().min(0.1);

    // Menú principal: plano fijo, Adrián a contraluz con una leve respiración de cámara.
    if *state.get() == crate::GameState::Start && capture.is_none() {
        let t = time.elapsed_secs();
        let drift = Vec3::new((t * 0.21).sin() * 0.04, (t * 0.33).sin() * 0.015, 0.0);
        *cam_tf = Transform::from_translation(crate::menu::MENU_CAMERA + drift)
            .looking_at(crate::menu::MENU_LOOK_AT, Vec3::Y);
        if let Projection::Perspective(p) = projection.as_mut() {
            p.fov = 38f32.to_radians();
        }
        rig.pivot = None;
        return;
    }

    // Punto de giro: a la altura de los ojos (más bajo al agacharse).
    let eye = 1.66 - 0.5 * motor.crouch;
    let target_pivot = player_tf.translation + Vec3::Y * (eye - HALF_HEIGHT);
    // Si el jugador ha saltado de golpe (bucle del pasillo), la cámara salta con él.
    let pivot = match rig.pivot {
        Some(prev) if prev.distance(target_pivot) < 2.0 => prev.lerp(target_pivot, 1.0 - (-18.0 * dt).exp()),
        _ => target_pivot,
    };
    rig.pivot = Some(pivot);

    let shoulder = rig.shoulder;
    rig.shoulder_smooth = rig.shoulder_smooth.lerp(shoulder, 1.0 - (-8.0 * dt).exp());

    // La Lente acerca la cámara; correr la aleja un poco.
    let aim = arsenal.aim_blend;
    let wanted_distance = if let Some(z) = rig.zoom {
        z
    } else if aim > 0.01 {
        2.55 + (1.35 - 2.55) * aim
    } else if lucidity.focusing {
        1.45
    } else if motor.running {
        2.9
    } else {
        2.55
    };
    let rot = rig.rotation();
    let offset = rot * Vec3::new((0.42 + 0.14 * aim) * rig.shoulder_smooth, 0.12, wanted_distance);
    let dir = Dir3::new(offset).unwrap_or(Dir3::Z);
    let max_len = offset.length();

    // Evitar que la cámara atraviese paredes.
    let filter = SpatialQueryFilter::from_excluded_entities([player]);
    let allowed = spatial
        .cast_ray(pivot, dir, max_len + 0.2, true, &filter)
        .map(|hit| (hit.distance - 0.2).max(0.15))
        .unwrap_or(max_len);
    let target_len = allowed.min(max_len);
    // Acercarse de golpe si hay pared; alejarse con suavidad.
    rig.distance = if target_len < rig.distance {
        target_len
    } else {
        rig.distance.lerp(target_len, 1.0 - (-4.0 * dt).exp())
    };

    cam_tf.translation = pivot + dir * rig.distance;
    cam_tf.rotation = rot;
    // Sacudida: temblor breve que se apaga deprisa.
    rig.shake = (rig.shake - dt * 2.5).clamp(0.0, 1.0);
    if rig.shake > 0.0 {
        let t = time.elapsed_secs() * 60.0;
        let s = rig.shake * rig.shake * 0.035;
        cam_tf.rotation *= Quat::from_euler(EulerRot::XYZ, (t * 1.3).sin() * s, (t * 0.9).cos() * s, (t * 1.7).sin() * s * 0.5);
    }

    // Campo de visión: más estrecho con la Lente, más abierto al correr.
    if let Projection::Perspective(p) = projection.as_mut() {
        let fov: f32 = if aim > 0.5 {
            50.0
        } else if lucidity.focusing {
            48.0
        } else if motor.running {
            68.0
        } else {
            62.0
        };
        p.fov = p.fov.lerp(fov.to_radians(), 1.0 - (-6.0 * dt).exp());
    }
}
