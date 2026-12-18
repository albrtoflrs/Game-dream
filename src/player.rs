//! Adrián, el mentalista: movimiento en tercera persona.
//!
//! El cuerpo es provisional (cápsulas con sus proporciones: 1,95 m, cuello
//! largo, guantes blancos). Cuando tengamos el modelo 3D con animaciones de
//! Mixamo, se sustituye `spawn_body` y el resto sigue funcionando.

use avian3d::prelude::*;
use bevy::{light::NotShadowCaster, prelude::*};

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

/// Raíz del cuerpo visible (se escala al agacharse).
#[derive(Component)]
pub struct Body;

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

fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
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

    let suit = materials.add(StandardMaterial {
        base_color: Color::srgb(0.11, 0.13, 0.22),
        perceptual_roughness: 0.6,
        ..default()
    });
    let shirt = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.92, 0.9),
        perceptual_roughness: 0.7,
        ..default()
    });
    let skin = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.78, 0.72),
        perceptual_roughness: 0.55,
        ..default()
    });
    let hair = materials.add(StandardMaterial {
        base_color: Color::srgb(0.02, 0.02, 0.02),
        perceptual_roughness: 0.35,
        ..default()
    });
    let glove = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.95, 0.94),
        perceptual_roughness: 0.8,
        ..default()
    });
    let silver = materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.9, 0.92),
        metallic: 1.0,
        perceptual_roughness: 0.1,
        emissive: LinearRgba::rgb(0.4, 0.45, 0.5),
        ..default()
    });

    let foot = -HALF_HEIGHT;
    let mut part = |mesh: Mesh, mat: &Handle<StandardMaterial>, t: Transform| {
        commands
            .spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(mat.clone()), t, NotShadowCaster))
            .id()
    };
    // Cuerpo alto y delgado (piernas + torso), cuello largo y cabeza.
    let legs = part(
        Capsule3d::new(0.12, 0.8).into(),
        &suit,
        Transform::from_xyz(0.0, foot + 0.52, 0.0).with_scale(Vec3::new(1.25, 1.0, 0.9)),
    );
    let torso = part(
        Capsule3d::new(0.19, 0.5).into(),
        &suit,
        Transform::from_xyz(0.0, foot + 1.3, 0.0).with_scale(Vec3::new(1.0, 1.0, 0.7)),
    );
    let collar = part(
        Cylinder::new(0.06, 0.06).into(),
        &shirt,
        Transform::from_xyz(0.0, foot + 1.66, 0.0),
    );
    let neck = part(
        Cylinder::new(0.045, 0.14).into(),
        &skin,
        Transform::from_xyz(0.0, foot + 1.74, 0.0),
    );
    let head = part(
        Sphere::new(0.105).into(),
        &skin,
        Transform::from_xyz(0.0, foot + 1.86, 0.0).with_scale(Vec3::new(0.9, 1.15, 1.0)),
    );
    let hair_cap = part(
        Sphere::new(0.108).into(),
        &hair,
        Transform::from_xyz(0.0, foot + 1.895, 0.012).with_scale(Vec3::new(0.92, 0.9, 1.0)),
    );
    let mut parts = vec![legs, torso, collar, neck, head, hair_cap];
    for side in [-1.0f32, 1.0] {
        parts.push(part(
            Capsule3d::new(0.05, 0.58).into(),
            &suit,
            Transform::from_xyz(side * 0.24, foot + 1.22, 0.0).with_rotation(Quat::from_rotation_z(side * 0.05)),
        ));
        parts.push(part(
            Sphere::new(0.05).into(),
            &glove,
            Transform::from_xyz(side * 0.255, foot + 0.86, 0.0),
        ));
    }
    // El reloj de bolsillo en la mano derecha, con su luz fría.
    let watch = part(
        Cylinder::new(0.03, 0.01).into(),
        &silver,
        Transform::from_xyz(0.25, foot + 0.86, -0.07).with_rotation(Quat::from_rotation_x(1.2)),
    );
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
            Transform::from_xyz(0.25, foot + 0.95, -0.2),
        ))
        .id();
    parts.push(watch);

    let body = commands.spawn((Body, Transform::default(), Visibility::default())).id();
    commands.entity(body).add_children(&parts);
    commands.entity(player).add_children(&[body, watch_light]);
}

fn move_player(
    time: Res<Time>,
    input: Res<PlayerInput>,
    rig: Res<CameraRig>,
    lucidity: Res<Lucidity>,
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
    motor.running = input.run && !crouching && !lucidity.focusing && input.movement.y > 0.1;
    let speed = if in_ritual {
        0.0
    } else if lucidity.focusing {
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
    let facing = if lucidity.focusing {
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
    time: Res<Time>,
    lucidity: Res<Lucidity>,
    players: Query<&Motor, With<Player>>,
    mut bodies: Query<&mut Transform, With<Body>>,
    mut watch: Query<&mut PointLight, With<WatchLight>>,
) {
    let Ok(motor) = players.single() else {
        return;
    };
    let t = time.elapsed_secs();
    let speed = Vec2::new(motor.velocity.x, motor.velocity.z).length();
    for mut body in &mut bodies {
        // Agacharse: el cuerpo se encoge. Caminar: un leve balanceo.
        let crouch_scale = 1.0 - 0.32 * motor.crouch;
        let bob = (t * speed * 3.2).sin().abs() * 0.025 * (speed / RUN_SPEED).min(1.0);
        body.scale = Vec3::new(1.0, crouch_scale, 1.0);
        body.translation.y = -HALF_HEIGHT * (1.0 - crouch_scale) + bob;
    }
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
