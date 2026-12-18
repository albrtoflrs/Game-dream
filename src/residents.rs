//! Los Residentes: maniquíes de porcelana, limpios y huecos.
//!
//! Hay dos clases:
//! - **Estatuas** (salón): solo se mueven cuando no las miras. Si te alcanzan
//!   por la espalda, golpean. Mirarlas las detiene; golpearlas, también.
//! - **Invitados** (jardín): cinco figuras alineadas junto a la piscina. Cuando
//!   Adrián pisa el césped giran la cabeza a la vez y se acercan: despacio si
//!   los miras, deprisa si no. Avisan antes de golpear (levantan los brazos).
//!   No entran en la casa: nadie les ha invitado a pasar.
//!
//! Comprobamos si cada Residente está dentro del campo de visión de la cámara
//! y si no hay nada que lo tape (rayo desde la cámara).

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::{
    camera::{CameraRig, MainCamera},
    characters::{Animator, Rig},
    combat::Health,
    gameplay_active,
    level::{GARDEN_MAX, GARDEN_MIN, POOL_MAX, POOL_MIN, ROOM_MAX, ROOM_MIN},
    lucidity::Lucidity,
    player::{HALF_HEIGHT, Motor, Player},
    story::{Beat, StoryEvent},
};

const STATUE_SPEED: f32 = 3.2;
const STOP_DISTANCE: f32 = 1.1;
const NEAR_DRAIN_RADIUS: f32 = 5.0;
/// Vida: dos disparos o tres golpes de palo.
pub const STATUE_HEALTH: f32 = 95.0;
pub const GUEST_HEALTH: f32 = 90.0;
const GUEST_SPEED_SEEN: f32 = 1.15;
const GUEST_SPEED_UNSEEN: f32 = 3.3;
const GUEST_REACH: f32 = 1.55;
const GUEST_WINDUP: f32 = 0.6;
const GUEST_DAMAGE: f32 = 15.0;
const STATUE_DAMAGE: f32 = 12.0;
/// Altura del césped.
const LAWN: f32 = -0.15;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Statue,
    Guest,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Attack {
    /// Puede atacar cuando el contador llega a cero.
    Ready(f32),
    /// Brazos en alto: el golpe llega al terminar.
    Windup(f32),
}

#[derive(Component, Debug)]
pub struct Resident {
    pub kind: Kind,
    /// ¿Lo ve la cámara en este momento?
    pub seen: bool,
    /// Tiempo seguido sin ser visto.
    unseen_time: f32,
    /// Se ha movido desde la última vez que lo viste (cambiará de postura).
    moved: bool,
    attack: Attack,
    home: Transform,
    stride: f32,
}

impl Resident {
    pub fn new(kind: Kind, home: Transform) -> Self {
        Self {
            kind,
            seen: false,
            unseen_time: 0.0,
            moved: false,
            attack: Attack::Ready(0.0),
            home,
            stride: 0.0,
        }
    }
}

/// El jardín: si los invitados están despiertos y si ya no queda ninguno.
#[derive(Resource, Default)]
pub struct Garden {
    pub awake: bool,
    pub cleared: bool,
}

pub struct ResidentsPlugin;

impl Plugin for ResidentsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Garden>().add_systems(
            Update,
            (check_visibility, wake_garden, advance, reset_on_wake)
                .chain()
                .after(crate::player::PlayerSystems::Move)
                .run_if(gameplay_active),
        );
    }
}

fn in_rect(p: Vec3, min: Vec2, max: Vec2) -> bool {
    p.x > min.x && p.x < max.x && p.z > min.y && p.z < max.y
}

pub fn in_garden(p: Vec3) -> bool {
    in_rect(p, GARDEN_MIN, GARDEN_MAX)
}

fn check_visibility(
    cameras: Query<(&GlobalTransform, &Projection), With<MainCamera>>,
    players: Query<Entity, With<Player>>,
    mut residents: Query<(Entity, &Transform, &mut Resident)>,
    spatial: SpatialQuery,
) {
    let Ok((cam_tf, projection)) = cameras.single() else {
        return;
    };
    let fov = match projection {
        Projection::Perspective(p) => p.fov,
        _ => 1.0,
    };
    let cam_pos = cam_tf.translation();
    let forward = cam_tf.forward();
    // Margen generoso: si está cerca del borde de la pantalla, cuenta como visto.
    let cos_limit = (fov * 0.5 * 1.25 * 16.0 / 9.0).min(1.45).cos();
    let excluded: Vec<Entity> = players.iter().collect();

    for (entity, tf, mut resident) in &mut residents {
        let mut seen = false;
        // Comprobamos la cabeza y el pecho.
        for height in [1.7, 1.0] {
            let target = tf.translation + Vec3::Y * height;
            let to = target - cam_pos;
            let dist = to.length();
            let Ok(dir) = Dir3::new(to) else { continue };
            if forward.dot(*dir) < cos_limit {
                continue;
            }
            let filter = SpatialQueryFilter::from_excluded_entities(excluded.iter().copied());
            let visible = match spatial.cast_ray(cam_pos, dir, dist + 0.5, true, &filter) {
                Some(hit) => hit.entity == entity || hit.distance >= dist - 0.3,
                None => true,
            };
            if visible {
                seen = true;
                break;
            }
        }
        resident.seen = seen;
    }
}

/// Al pisar el césped por primera vez, los invitados despiertan.
fn wake_garden(
    mut garden: ResMut<Garden>,
    players: Query<&Transform, With<Player>>,
    guests: Query<&Resident>,
    mut story: MessageWriter<StoryEvent>,
) {
    let Ok(tf) = players.single() else { return };
    let remaining = guests.iter().filter(|r| r.kind == Kind::Guest).count();
    if !garden.awake && remaining > 0 && in_garden(tf.translation) {
        garden.awake = true;
        story.write(StoryEvent(Beat::GardenGuests));
    }
    if garden.awake && remaining == 0 && !garden.cleared {
        garden.cleared = true;
        story.write(StoryEvent(Beat::GardenClear));
    }
}

#[allow(clippy::too_many_arguments)]
fn advance(
    time: Res<Time>,
    garden: Res<Garden>,
    capture: Option<Res<crate::capture::CaptureConfig>>,
    mut lucidity: ResMut<Lucidity>,
    mut rig: ResMut<CameraRig>,
    mut players: Query<(&Transform, &mut Motor), (With<Player>, Without<Resident>)>,
    mut residents: Query<(&mut Transform, &mut Resident, &mut Health, &Children)>,
    mut rigs: Query<&mut Rig>,
    mut story: MessageWriter<StoryEvent>,
) {
    let dt = time.delta_secs().min(0.05);
    let Ok((player_tf, mut motor)) = players.single_mut() else {
        return;
    };
    let feet = player_tf.translation - Vec3::Y * HALF_HEIGHT;
    let player_in_room = in_rect(feet, ROOM_MIN, ROOM_MAX);
    let player_in_garden = in_garden(feet);
    // En el modo de capturas se quedan quietos (los planos tienen que ser estables).
    let frozen_world = capture.is_some();

    // Posiciones de los invitados (para que no se amontonen).
    let others: Vec<Vec3> = residents
        .iter()
        .filter(|(_, r, _, _)| r.kind == Kind::Guest)
        .map(|(tf, ..)| tf.translation)
        .collect();

    for (mut tf, mut resident, mut health, children) in &mut residents {
        health.stagger = (health.stagger - dt).max(0.0);
        health.frozen = (health.frozen - dt).max(0.0);
        let to_player = Vec3::new(feet.x - tf.translation.x, 0.0, feet.z - tf.translation.z);
        let dist = to_player.length();
        let dir = to_player.normalize_or_zero();

        // Empuje de los golpes, con rozamiento.
        if health.knock.length_squared() > 1e-4 {
            tf.translation += health.knock * dt;
            let k = (-7.0 * dt).exp();
            health.knock *= k;
        }

        let mut lunge = 0.0;
        let mut speed = 0.0;
        let active = !frozen_world
            && !health.stunned()
            && match resident.kind {
                Kind::Statue => player_in_room,
                Kind::Guest => garden.awake,
            };

        if active {
            match resident.kind {
                Kind::Statue => {
                    if resident.seen {
                        resident.unseen_time = 0.0;
                        resident.moved = false;
                        if dist < 6.0 {
                            story.write(StoryEvent(Beat::ResidentSeen));
                        }
                    } else {
                        resident.unseen_time += dt;
                        // Un pequeño retraso: no se mueven en cuanto apartas la mirada.
                        if resident.unseen_time > 0.35 && dist > STOP_DISTANCE {
                            speed = STATUE_SPEED;
                            if !resident.moved {
                                resident.moved = true;
                                new_pose(children, &mut rigs);
                            }
                        }
                    }
                    // Golpean por la espalda, sin aviso: solo si no las miras.
                    let seen = resident.seen;
                    if let Attack::Ready(cooldown) = &mut resident.attack {
                        *cooldown -= dt;
                        if *cooldown <= 0.0 && dist < STOP_DISTANCE + 0.35 && !seen {
                            hurt(&mut lucidity, &mut rig, &mut motor, dir, STATUE_DAMAGE);
                            story.write(StoryEvent(Beat::ResidentClose));
                            story.write(StoryEvent(Beat::Hurt));
                            *cooldown = 1.8;
                        }
                    }
                }
                Kind::Guest => {
                    resident.unseen_time = if resident.seen { 0.0 } else { resident.unseen_time + dt };
                    match resident.attack {
                        Attack::Ready(cooldown) => {
                            let cooldown = cooldown - dt;
                            if cooldown <= 0.0 && dist < GUEST_REACH && player_in_garden {
                                resident.attack = Attack::Windup(0.0);
                            } else {
                                resident.attack = Attack::Ready(cooldown);
                                if dist > STOP_DISTANCE {
                                    speed = if resident.unseen_time > 0.25 {
                                        GUEST_SPEED_UNSEEN
                                    } else {
                                        GUEST_SPEED_SEEN
                                    };
                                }
                            }
                        }
                        Attack::Windup(t) => {
                            let t = t + dt;
                            lunge = (t / GUEST_WINDUP).min(1.0);
                            if t >= GUEST_WINDUP {
                                // Solo acierta si Adrián sigue al alcance.
                                if dist < GUEST_REACH + 0.35 {
                                    hurt(&mut lucidity, &mut rig, &mut motor, dir, GUEST_DAMAGE);
                                    story.write(StoryEvent(Beat::Hurt));
                                }
                                resident.attack = Attack::Ready(1.1);
                            } else {
                                resident.attack = Attack::Windup(t);
                            }
                        }
                    }
                    if !player_in_garden && dist < 9.0 {
                        story.write(StoryEvent(Beat::GuestsWait));
                    }
                }
            }
        } else if health.stunned() {
            // Un golpe interrumpe el ataque.
            if let Attack::Windup(_) = resident.attack {
                resident.attack = Attack::Ready(0.6);
            }
        }

        if speed > 0.0 && dist > STOP_DISTANCE {
            tf.translation += dir * (speed * dt).min(dist - STOP_DISTANCE);
        }
        // Siempre de cara a Adrián (salvo congelados por el reloj).
        if (active || resident.kind == Kind::Guest && garden.awake) && health.frozen <= 0.0 && dist > 0.01 {
            let target = Quat::from_rotation_y(f32::atan2(to_player.x, to_player.z));
            let base = tf.rotation.slerp(target, 1.0 - (-10.0 * dt).exp());
            tf.rotation = base;
        }

        // Límites: las estatuas no salen del salón; los invitados, del jardín ni de la piscina.
        match resident.kind {
            Kind::Statue => {
                tf.translation.x = tf.translation.x.clamp(ROOM_MIN.x + 0.4, ROOM_MAX.x - 0.4);
                tf.translation.z = tf.translation.z.clamp(ROOM_MIN.y + 0.4, ROOM_MAX.y - 0.4);
            }
            Kind::Guest => {
                for other in &others {
                    let away = (tf.translation - *other).with_y(0.0);
                    let d = away.length();
                    if d > 0.01 && d < 0.85 {
                        tf.translation += away / d * (0.85 - d) * 0.5;
                    }
                }
                tf.translation.x = tf.translation.x.clamp(GARDEN_MIN.x + 0.6, GARDEN_MAX.x - 0.6);
                tf.translation.z = tf.translation.z.clamp(GARDEN_MIN.y + 0.6, GARDEN_MAX.y - 0.9);
                push_out_of_pool(&mut tf.translation);
                tf.translation.y = LAWN;
            }
        }

        // Animación: zancada rígida, brazos en alto al atacar, tambaleo al recibir.
        resident.stride = if speed > 0.0 { resident.stride + speed * dt * 4.0 } else { resident.stride };
        let stagger = (health.stagger / 0.5).min(1.0);
        for child in children.iter() {
            if let Ok(mut r) = rigs.get_mut(child) {
                if let Animator::Hunter { phase, moving, lunge: l, stagger: s, .. } = &mut r.animator {
                    *phase = resident.stride;
                    *moving = if speed > 0.0 { (speed / GUEST_SPEED_UNSEEN).min(1.0) } else { 0.0 };
                    *l = lunge;
                    *s = stagger;
                }
            }
        }
        if resident.kind == Kind::Statue {
            // La estatua se inclina hacia atrás con el golpe.
            let yaw = tf.rotation.to_euler(EulerRot::YXZ).0;
            tf.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.2 * stagger);
        }

        // Cerca, la Lucidez cae despacio (su sola presencia pesa).
        if dist < NEAR_DRAIN_RADIUS && active {
            lucidity.drain(1.5 * dt);
        }
    }
}

/// Un golpe a Adrián: gasta Lucidez, sacude la cámara y le empuja.
fn hurt(lucidity: &mut Lucidity, rig: &mut CameraRig, motor: &mut Motor, dir: Vec3, damage: f32) {
    lucidity.drain(damage);
    lucidity.shock = 1.0;
    rig.shake += 0.6;
    motor.velocity += dir * 3.2 + Vec3::Y * 1.2;
}

fn new_pose(children: &Children, rigs: &mut Query<&mut Rig>) {
    for child in children.iter() {
        if let Ok(mut rig) = rigs.get_mut(child) {
            if let Animator::Frozen { seed } = &mut rig.animator {
                *seed = seed.wrapping_add(1);
            }
        }
    }
}

fn push_out_of_pool(p: &mut Vec3) {
    let (min, max) = (POOL_MIN - Vec2::splat(0.9), POOL_MAX + Vec2::splat(0.9));
    if p.x > min.x && p.x < max.x && p.z > min.y && p.z < max.y {
        let candidates = [
            (p.x - min.x, Vec3::new(min.x, p.y, p.z)),
            (max.x - p.x, Vec3::new(max.x, p.y, p.z)),
            (p.z - min.y, Vec3::new(p.x, p.y, min.y)),
            (max.y - p.z, Vec3::new(p.x, p.y, max.y)),
        ];
        if let Some((_, out)) = candidates.iter().min_by(|a, b| a.0.total_cmp(&b.0)) {
            *p = *out;
        }
    }
}

/// Al despertar tras desplomarse, los que siguen en pie vuelven a su sitio.
fn reset_on_wake(
    mut events: MessageReader<StoryEvent>,
    mut garden: ResMut<Garden>,
    mut residents: Query<(&mut Transform, &mut Resident, &mut Health)>,
) {
    if !events.read().any(|e| e.0 == Beat::WakeUp) {
        return;
    }
    if !garden.cleared {
        garden.awake = false;
    }
    for (mut tf, mut resident, mut health) in &mut residents {
        *tf = resident.home;
        resident.attack = Attack::Ready(1.0);
        health.hp = health.max;
        health.knock = Vec3::ZERO;
    }
}
