//! Adrián, el mentalista: movimiento en tercera persona.
//!
//! El cuerpo es provisional (cápsulas con sus proporciones: 1,95 m, cuello
//! largo, guantes blancos). Cuando tengamos el modelo 3D con animaciones de
//! Mixamo, se sustituye `spawn_body` y el resto sigue funcionando.

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::{
    camera::CameraRig,
    gameplay_active,
    input::PlayerInput,
    level::PLAYER_SPAWN,
    lucidity::Lucidity,
    story::{Beat, StoryEvent},
};

pub const RADIUS: f32 = 0.25;
pub const HEIGHT: f32 = 1.95;
/// Distancia del centro de la cápsula a los pies.
pub const HALF_HEIGHT: f32 = HEIGHT * 0.5;

const WALK_SPEED: f32 = 2.1;
const RUN_SPEED: f32 = 4.4;
const CROUCH_SPEED: f32 = 1.1;
const FOCUS_SPEED: f32 = 1.3;
const JUMP_SPEED: f32 = 4.2;
const GRAVITY: f32 = 18.0;
const RITUAL_TICKS: u32 = 4;
const RITUAL_TICK_TIME: f32 = 0.55;
const RITUAL_COOLDOWN: f32 = 12.0;
const RITUAL_RESTORE: f32 = 22.0;

#[derive(Component)]
pub struct Player;

/// Estado del movimiento del jugador.
#[derive(Component, Default, Debug)]
pub struct Motor {
    pub velocity: Vec3,
    pub grounded: bool,
    pub crouch: f32,
    pub running: bool,
    /// Progreso del ritual (0 = no está haciendo el ritual).
    pub ritual_time: f32,
    pub ritual_cooldown: f32,
}

impl Motor {
    pub fn ritual_ticks(&self) -> u32 {
        ((self.ritual_time / RITUAL_TICK_TIME) as u32).min(RITUAL_TICKS)
    }
}

/// Luz fría del reloj de bolsillo.
#[derive(Component)]
pub struct WatchLight;

/// Punto de reaparición al perder toda la Lucidez.
#[derive(Resource)]
pub struct Checkpoint(pub Vec3);

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum PlayerSystems {
    Move,
}

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Checkpoint(PLAYER_SPAWN))
            .add_systems(Startup, spawn_player)
            .add_systems(
                Update,
                (move_player, ritual, animate_body)
                    .chain()
                    .in_set(PlayerSystems::Move)
                    .run_if(gameplay_active),
            );
    }
}

fn spawn_player(mut commands: Commands, assets: Res<AssetServer>) {
    let player = commands
        .spawn((
            Name::new("Adrián"),
            Player,
            Motor::default(),
            Transform::from_translation(PLAYER_SPAWN + Vec3::Y * (HALF_HEIGHT + 0.02)),
            Visibility::default(),
            RigidBody::Kinematic,
            Collider::capsule(RADIUS, HEIGHT - 2.0 * RADIUS),
            CustomPositionIntegration,
        ))
        .id();
    // Luz fría del reloj de bolsillo (pasa a la mano derecha cuando carga el modelo).
    let watch_light = commands
        .spawn((
            WatchLight,
            PointLight {
                color: Color::srgb(0.8, 0.88, 1.0),
                intensity: 25.0,
                range: 5.0,
                radius: 0.03,
                ..default()
            },
            Transform::from_xyz(0.25, -0.1, -0.2),
        ))
        .id();
    commands.entity(player).add_child(watch_light);
    // El modelo 3D de Adrián, con los pies en el suelo.
    crate::characters::spawn_model(
        &mut commands,
        &assets,
        player,
        crate::characters::Model::Adrian,
        crate::characters::Animator::Player,
        -HALF_HEIGHT,
    );
}

fn move_player(
    time: Res<Time>,
    input: Res<PlayerInput>,
    rig: Res<CameraRig>,
    lucidity: Res<Lucidity>,
    arsenal: Res<crate::combat::Arsenal>,
    mut players: Query<(Entity, &mut Transform, &mut Motor, &Collider), With<Player>>,
    move_and_slide: MoveAndSlide,
) {
    let dt = time.delta_secs().min(1.0 / 20.0);
    let Ok((entity, mut transform, mut motor, collider)) = players.single_mut() else {
        return;
    };

    // Dirección relativa a la cámara (solo el giro horizontal).
    let forward = Vec3::new(-rig.yaw.sin(), 0.0, -rig.yaw.cos());
    let right = Vec3::new(rig.yaw.cos(), 0.0, -rig.yaw.sin());
    let wish = forward * input.movement.y + right * input.movement.x;

    let crouching = input.crouch;
    let in_ritual = motor.ritual_time > 0.0;
    motor.running = input.run && !crouching && !lucidity.focusing && !arsenal.aiming && input.movement.y > 0.1;
    let speed = if in_ritual {
        0.0
    } else if arsenal.swing.is_some() {
        WALK_SPEED * 0.45
    } else if lucidity.focusing || arsenal.aiming {
        FOCUS_SPEED
    } else if crouching {
        CROUCH_SPEED
    } else if motor.running {
        RUN_SPEED
    } else {
        WALK_SPEED
    };

    // Aceleración suave: arranca y frena con algo de peso.
    let accel = if motor.grounded { 11.0 } else { 2.5 };
    let target = wish * speed;
    let horizontal = Vec3::new(motor.velocity.x, 0.0, motor.velocity.z);
    let horizontal = horizontal.lerp(target, 1.0 - (-accel * dt).exp());
    let mut vertical = motor.velocity.y;

    if motor.grounded && input.jump && !crouching && !in_ritual {
        vertical = JUMP_SPEED;
        motor.grounded = false;
    } else {
        vertical -= GRAVITY * dt;
    }
    let velocity = horizontal + Vec3::Y * vertical;

    let mut grounded = false;
    let output = move_and_slide.move_and_slide(
        collider,
        transform.translation,
        transform.rotation,
        velocity,
        time.delta(),
        &MoveAndSlideConfig::default(),
        &SpatialQueryFilter::from_excluded_entities([entity]),
        |hit| {
            if hit.normal.y > 0.65 {
                grounded = true;
            }
            MoveAndSlideHitResponse::Accept
        },
    );
    transform.translation = output.position;
    motor.velocity = output.projected_velocity;
    if grounded && motor.velocity.y < 0.0 {
        motor.velocity.y = 0.0;
    }
    motor.grounded = grounded;
    motor.crouch = motor.crouch.lerp(if crouching { 1.0 } else { 0.0 }, 1.0 - (-10.0 * dt).exp());

    // Girar el cuerpo hacia donde camina; con la Lente, hacia donde mira la cámara.
    // En el modo de capturas, un golpe congelado no gira a Adrián (para verle de perfil).
    let facing = if lucidity.focusing || (arsenal.faces_camera() && arsenal.forced_swing.is_none()) {
        Some(forward)
    } else if horizontal.length() > 0.2 {
        Some(horizontal.normalize())
    } else {
        None
    };
    if let Some(dir) = facing {
        let target_rot = Quat::from_rotation_y(f32::atan2(-dir.x, -dir.z));
        transform.rotation = transform.rotation.slerp(target_rot, 1.0 - (-9.0 * dt).exp());
    }

    // Red de seguridad: si algo falla y cae al vacío, vuelve al punto de control.
    if transform.translation.y < -10.0 {
        transform.translation = PLAYER_SPAWN + Vec3::Y * (HALF_HEIGHT + 0.02);
        motor.velocity = Vec3::ZERO;
    }
}

/// El ritual de Adrián: tocar el reloj cuatro veces, quieto, para recuperar Lucidez.
fn ritual(
    time: Res<Time>,
    input: Res<PlayerInput>,
    mut lucidity: ResMut<Lucidity>,
    mut players: Query<&mut Motor, With<Player>>,
    mut story: MessageWriter<StoryEvent>,
) {
    let Ok(mut motor) = players.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    motor.ritual_cooldown = (motor.ritual_cooldown - dt).max(0.0);

    let can_start = motor.grounded && motor.ritual_cooldown <= 0.0 && input.movement == Vec2::ZERO;
    if input.ritual && (motor.ritual_time > 0.0 || can_start) && !lucidity.focusing {
        motor.ritual_time += dt;
        if motor.ritual_time >= RITUAL_TICK_TIME * RITUAL_TICKS as f32 {
            motor.ritual_time = 0.0;
            motor.ritual_cooldown = RITUAL_COOLDOWN;
            lucidity.restore(RITUAL_RESTORE);
            story.write(StoryEvent(Beat::RitualDone));
        }
    } else if motor.ritual_time > 0.0 {
        // Ritual interrumpido: no cuenta.
        motor.ritual_time = 0.0;
        if !input.ritual {
            story.write(StoryEvent(Beat::RitualBroken));
        }
    }
}

fn animate_body(
    lucidity: Res<Lucidity>,
    players: Query<&Motor, With<Player>>,
    mut watch: Query<&mut PointLight, With<WatchLight>>,
) {
    let Ok(motor) = players.single() else {
        return;
    };
    for mut light in &mut watch {
        let ritual_pulse = if motor.ritual_time > 0.0 {
            ((motor.ritual_time / RITUAL_TICK_TIME).fract() * std::f32::consts::PI).sin() * 160.0
        } else {
            0.0
        };
        let target = if lucidity.focusing { 260.0 } else { 25.0 } + ritual_pulse;
        light.intensity = light.intensity.lerp(target, 0.15);
    }
}
