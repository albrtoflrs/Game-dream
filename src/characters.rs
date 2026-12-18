//! Personajes 3D (generados con `herramientas/personajes/construir_personajes.py`)
//! y su animación procedural.
//!
//! Los modelos se cargan aparte, desde `datos://` (ver `carga.rs`). No traen animaciones: se animan por código
//! moviendo los huesos (caminar, correr, agacharse, respirar, gestos con el reloj).
//! Cuando haya animaciones de captura de movimiento, se sustituye `pose_*`.

use std::{
    collections::HashMap,
    f32::consts::{PI, TAU},
};

use bevy::prelude::*;

use crate::{
    camera::CameraRig,
    combat::{Arsenal, LeftHand, Weapon},
    lucidity::Lucidity,
    player::{HALF_HEIGHT, Motor, Player, WatchLight},
};

/// Qué modelo cargar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    Adrian,
    Tenant,
    Resident,
    Elias,
}

impl Model {
    fn path(self) -> &'static str {
        match self {
            Model::Adrian => "datos://modelos/adrian.glb",
            Model::Tenant => "datos://modelos/inquilino.glb",
            Model::Resident => "datos://modelos/residente.glb",
            Model::Elias => "datos://modelos/elias.glb",
        }
    }
}

/// Cómo se anima un personaje.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Animator {
    /// Adrián: sigue el movimiento del jugador.
    Player,
    /// Residente: postura congelada y extraña; cambia con la semilla.
    Frozen { seed: u32 },
    /// El Inquilino: endereza un cuadro con una mano, la cabeza vuelta hacia ti.
    Tenant,
    /// Sentado y dormido (Elías en el sillón de hipnosis), respirando despacio.
    Seated,
    /// Invitado del jardín: anda rígido, levanta los brazos para golpear y se tambalea.
    /// Los valores los actualiza `residents.rs` cada fotograma.
    Hunter {
        seed: u32,
        phase: f32,
        moving: f32,
        lunge: f32,
        stagger: f32,
    },
}

/// Raíz de un personaje dentro de su entidad (el modelo cuelga de aquí).
#[derive(Component)]
pub struct Rig {
    pub animator: Animator,
    bones: Option<HashMap<&'static str, Bone>>,
    phase: f32,
    /// Rotación actual de cada hueso (se acerca suavemente a la de la pose).
    current: HashMap<&'static str, Quat>,
    lift: f32,
    /// Tiempo quieto (para el tic de tocarse el reloj).
    idle: f32,
}

impl Rig {
    pub fn new(animator: Animator) -> Self {
        Self {
            animator,
            bones: None,
            phase: 0.0,
            current: HashMap::new(),
            lift: 0.0,
            idle: 0.0,
        }
    }
}

#[derive(Clone, Copy)]
struct Bone {
    entity: Entity,
    /// Rotación local en la postura de reposo.
    local: Quat,
    /// Rotación respecto a la raíz del modelo en reposo.
    model: Quat,
    /// Dirección del hueso (de su inicio al de su primer hijo) en reposo.
    dir: Vec3,
}

const BONES: [&str; 24] = [
    "root", "spine05", "spine04", "spine03", "spine02", "spine01", "neck", "head",
    "clavicle.L", "upperarm.L", "lowerarm.L", "hand.L",
    "clavicle.R", "upperarm.R", "lowerarm.R", "hand.R",
    "pelvis.L", "upperleg.L", "lowerleg.L", "foot.L",
    "pelvis.R", "upperleg.R", "lowerleg.R", "foot.R",
];

/// Hijo que define la dirección de cada hueso.
fn child_of(bone: &str) -> Option<&'static str> {
    Some(match bone {
        "upperarm.L" => "lowerarm.L",
        "lowerarm.L" => "hand.L",
        "upperarm.R" => "lowerarm.R",
        "lowerarm.R" => "hand.R",
        "upperleg.L" => "lowerleg.L",
        "lowerleg.L" => "foot.L",
        "upperleg.R" => "lowerleg.R",
        "lowerleg.R" => "foot.R",
        "spine02" => "spine01",
        "neck" => "head",
        _ => return None,
    })
}

pub struct CharactersPlugin;

impl Plugin for CharactersPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (bind_rigs, animate_rigs)
                .chain()
                .after(crate::player::PlayerSystems::Move)
                .after(crate::corridor::CorridorSystems),
        );
    }
}

/// Crea el modelo de un personaje como hijo de `parent`, con los pies en `feet_offset`.
pub fn spawn_model(commands: &mut Commands, assets: &AssetServer, parent: Entity, model: Model, animator: Animator, feet_offset: f32) -> Entity {
    let handle = assets.load(GltfAssetLabel::Scene(0).from_asset(model.path()));
    let root = commands
        .spawn((
            Rig::new(animator),
            WorldAssetRoot(handle),
            // Los modelos miran hacia +Z; en el juego "adelante" es -Z.
            Transform::from_xyz(0.0, feet_offset, 0.0).with_rotation(Quat::from_rotation_y(PI)),
            Visibility::default(),
        ))
        .id();
    commands.entity(parent).add_child(root);
    root
}

/// Cuando el modelo ya está en escena, localiza sus huesos y guarda la postura de reposo.
fn bind_rigs(
    mut commands: Commands,
    mut rigs: Query<(Entity, &mut Rig)>,
    children: Query<&Children>,
    names: Query<(&Name, &Transform)>,
    parents: Query<&ChildOf>,
    transforms: Query<&Transform>,
    players: Query<&Children, With<Player>>,
    watch: Query<Entity, With<WatchLight>>,
    assets: Res<AssetServer>,
) {
    for (rig_entity, mut rig) in &mut rigs {
        if rig.bones.is_some() {
            continue;
        }
        let mut found: HashMap<&'static str, Entity> = HashMap::new();
        for e in children.iter_descendants(rig_entity) {
            if let Ok((name, _)) = names.get(e) {
                if let Some(b) = BONES.iter().find(|b| **b == name.as_str()) {
                    found.insert(b, e);
                }
            }
        }
        if found.len() < BONES.len() {
            continue; // aún cargando
        }
        // Rotación y posición de una entidad respecto a la raíz del personaje.
        let model_space = |mut e: Entity| -> (Quat, Vec3) {
            let mut chain = Vec::new();
            while e != rig_entity {
                if let Ok(t) = transforms.get(e) {
                    chain.push(*t);
                }
                match parents.get(e) {
                    Ok(p) => e = p.parent(),
                    Err(_) => break,
                }
            }
            let mut rot = Quat::IDENTITY;
            let mut pos = Vec3::ZERO;
            for t in chain.iter().rev() {
                pos += rot * (t.translation * Vec3::ONE);
                rot *= t.rotation;
            }
            (rot, pos)
        };
        let mut bones = HashMap::new();
        for b in BONES {
            let e = found[b];
            let (model, pos) = model_space(e);
            let dir = child_of(b)
                .map(|c| (model_space(found[c]).1 - pos).normalize_or_zero())
                .unwrap_or(model * Vec3::Y);
            let local = names.get(e).map(|(_, t)| t.rotation).unwrap_or_default();
            bones.insert(b, Bone { entity: e, local, model, dir });
        }
        // La luz del reloj pasa a la mano derecha de Adrián; las armas, a la izquierda.
        if rig.animator == Animator::Player {
            commands.entity(found["hand.L"]).insert(LeftHand);
            if let (Ok(light), true) = (watch.single(), players.iter().any(|c| c.contains(&rig_entity))) {
                commands.entity(found["hand.R"]).add_child(light);
                commands.entity(light).insert(Transform::from_xyz(0.0, 0.08, 0.06));
                // El reloj de bolsillo de plata, en la palma de la mano derecha.
                let watch_model = crate::props::spawn(
                    &mut commands,
                    &assets,
                    "reloj_bolsillo",
                    Transform::from_xyz(0.0, 0.07, 0.025)
                        .with_rotation(Quat::from_rotation_x(-1.2))
                        .with_scale(Vec3::splat(0.9)),
                    crate::props::Prop::default(),
                );
                commands.entity(found["hand.R"]).add_child(watch_model);
            }
        }
        rig.bones = Some(bones);
    }
}

/// Pose: rotaciones en el espacio del modelo para algunos huesos, y desplazamiento vertical.
#[derive(Default)]
struct Pose {
    rot: HashMap<&'static str, Quat>,
    lift: f32,
}

impl Pose {
    fn add(&mut self, bone: &'static str, q: Quat) {
        let e = self.rot.entry(bone).or_insert(Quat::IDENTITY);
        *e = q * *e;
    }
}

/// Gira un hueso para que apunte en `target` (espacio del modelo).
fn aim(bones: &HashMap<&'static str, Bone>, bone: &str, target: Vec3) -> Quat {
    Quat::from_rotation_arc(bones[bone].dir, target.normalize())
}

fn rot_x(a: f32) -> Quat {
    Quat::from_rotation_x(a)
}

/// Brazos caídos a los lados (los modelos están en postura en A).
fn arms_down(p: &mut Pose, bones: &HashMap<&'static str, Bone>, spread: f32) {
    p.add("upperarm.L", aim(bones, "upperarm.L", Vec3::new(spread, -1.0, -0.02)));
    p.add("upperarm.R", aim(bones, "upperarm.R", Vec3::new(-spread, -1.0, -0.02)));
}

#[allow(clippy::too_many_arguments)]
fn pose_player(
    bones: &HashMap<&'static str, Bone>,
    motor: &Motor,
    lucidity: &Lucidity,
    arsenal: &Arsenal,
    pitch: f32,
    phase: f32,
    t: f32,
    idle: f32,
) -> Pose {
    let mut p = Pose::default();
    let speed = Vec2::new(motor.velocity.x, motor.velocity.z).length();
    let walk = (speed / 2.1).min(1.0);
    let run = ((speed - 2.1) / 2.3).clamp(0.0, 1.0);
    let c = motor.crouch;
    let air = if motor.grounded { 0.0 } else { 1.0 };
    let still = 1.0 - walk.max(c);

    // Primero se fija la postura de reposo (brazos abajo) y luego se suman los gestos.
    arms_down(&mut p, bones, 0.1);
    let down_l = aim(bones, "upperarm.L", Vec3::new(0.1, -1.0, -0.02));
    let down_r = aim(bones, "upperarm.R", Vec3::new(-0.1, -1.0, -0.02));

    // Piernas: zancada; en el aire, recogidas.
    let leg_amp = (0.42 * walk + 0.32 * run) * (1.0 - air);
    let knee_amp = (0.55 * walk + 0.65 * run) * (1.0 - air);
    for (side, ph) in [("L", phase), ("R", phase + PI)] {
        let swing = -leg_amp * ph.sin();
        let knee = knee_amp * ph.cos().max(0.0);
        // El pie acompaña: talón al apoyar, punta al despegar.
        let foot = 0.25 * walk * (ph + 0.6).sin() * (1.0 - air);
        let (thigh, shin, ankle) = match side {
            "L" => ("upperleg.L", "lowerleg.L", "foot.L"),
            _ => ("upperleg.R", "lowerleg.R", "foot.R"),
        };
        p.add(thigh, rot_x(swing - 0.9 * c - 0.35 * air));
        p.add(shin, rot_x(knee + 1.7 * c + 0.6 * air));
        p.add(ankle, rot_x(-0.8 * c + foot - 0.2 * air));
    }
    // Cadera y hombros giran en sentidos opuestos al andar; la cabeza se mantiene estable.
    let twist = 0.07 * walk * phase.sin() + 0.05 * run * phase.sin();
    p.add("spine05", Quat::from_rotation_y(twist) * Quat::from_rotation_z(0.03 * walk * phase.cos()));
    p.add("spine01", Quat::from_rotation_y(-1.6 * twist));
    p.add("head", Quat::from_rotation_y(0.6 * twist));
    // Reposo: un leve balanceo del peso, muy contenido.
    p.add("spine05", Quat::from_rotation_z(0.012 * still * (t * 0.35).sin()));

    // Brazos: balanceo contenido (Adrián camina rígido), algo retrasado respecto a las piernas.
    let arm_ph = phase - 0.35;
    let arm_amp = 0.16 * walk + 0.45 * run;
    let mut left_arm = rot_x(arm_amp * arm_ph.sin() - 0.3 * air) * Quat::from_rotation_z(0.25 * air);
    let mut left_fore = rot_x(-0.12 - 0.6 * run - 0.3 * air);
    let mut right_arm = rot_x(-arm_amp * arm_ph.sin() - 0.3 * air) * Quat::from_rotation_z(-0.25 * air);
    let mut right_fore = rot_x(-0.12 - 0.6 * run - 0.3 * air);

    // Tic obsesivo: quieto, cada nueve segundos se lleva la mano al reloj un momento.
    let tic = if motor.ritual_time <= 0.0 && !lucidity.focusing && idle > 3.0 {
        let k = (idle % 9.0) / 1.8;
        if k < 1.0 { (k * PI).sin().powf(0.6) } else { 0.0 }
    } else {
        0.0
    } * still;
    if tic > 0.0 {
        let to_watch = aim(bones, "upperarm.R", Vec3::new(0.05, -0.8, 0.45)) * down_r.inverse();
        right_arm = Quat::IDENTITY.slerp(to_watch, tic) * right_arm;
        right_fore = right_fore * rot_x(-1.2 * tic);
        p.add("head", rot_x(0.25 * tic));
    }
    // Lente: el reloj en alto, a la altura del pecho, mirando al frente.
    if lucidity.focusing {
        right_arm = aim(bones, "upperarm.R", Vec3::new(-0.25, -0.35, 1.0)) * down_r.inverse();
        right_fore = rot_x(-1.1);
    }
    // Ritual: el reloj junto al pecho y un pequeño golpe en cada toque.
    if motor.ritual_time > 0.0 {
        let tap = ((motor.ritual_time / 0.55).fract() * PI).sin();
        right_arm = aim(bones, "upperarm.R", Vec3::new(0.05, -0.75, 0.55)) * down_r.inverse();
        right_fore = rot_x(-1.5 + 0.15 * tap);
        left_arm = aim(bones, "upperarm.L", Vec3::new(-0.35, -0.6, 0.6)) * down_l.inverse();
        left_fore = rot_x(-1.2);
        p.add("head", rot_x(0.35));
    }
    // Armas, en la mano izquierda.
    if motor.ritual_time <= 0.0 {
        weapon_arms(&mut p, bones, arsenal, pitch, down_l, down_r, &mut left_arm, &mut left_fore, &mut right_arm, &mut right_fore);
    }
    p.add("upperarm.L", left_arm);
    p.add("lowerarm.L", left_fore);
    p.add("upperarm.R", right_arm);
    p.add("lowerarm.R", right_fore);

    // Torso: respiración, inclinación al correr y al agacharse.
    let breath = (t * 1.25).sin() * 0.012;
    p.add("spine02", rot_x(breath + 0.12 * run + 0.35 * c));
    p.add("neck", rot_x(-0.04 * run - 0.15 * c));
    // Sube y baja con cada paso; al agacharse, baja la cadera.
    p.lift = -0.025 * (walk + run) * (phase * 2.0).cos().abs() * (1.0 - air) - 0.42 * c;
    p
}

/// Interpola entre posturas clave del brazo: (instante, dirección del brazo, flexión del antebrazo).
fn keyframes(bones: &HashMap<&'static str, Bone>, bone: &str, keys: &[(f32, Vec3, f32)], k: f32) -> (Quat, f32) {
    let mut i = 0;
    while i + 2 < keys.len() && k > keys[i + 1].0 {
        i += 1;
    }
    let (t0, d0, f0) = keys[i];
    let (t1, d1, f1) = keys[i + 1];
    let u = ((k - t0) / (t1 - t0).max(1e-4)).clamp(0.0, 1.0);
    let u = u * u * (3.0 - 2.0 * u);
    let q = aim(bones, bone, d0).slerp(aim(bones, bone, d1), u);
    (q, f0 + (f1 - f0) * u)
}

/// Brazos con las armas: el palo al hombro o golpeando, el revólver abajo o
/// apuntando, o un empujón con las manos.
#[allow(clippy::too_many_arguments)]
fn weapon_arms(
    p: &mut Pose,
    bones: &HashMap<&'static str, Bone>,
    arsenal: &Arsenal,
    pitch: f32,
    down_l: Quat,
    down_r: Quat,
    left_arm: &mut Quat,
    left_fore: &mut Quat,
    right_arm: &mut Quat,
    right_fore: &mut Quat,
) {
    // Al cambiar de arma, el brazo sube desde abajo.
    let draw = arsenal.draw;
    let carry = |arm: &mut Quat, fore: &mut Quat, dir: Vec3, bend: f32| {
        let q = aim(bones, "upperarm.L", dir) * down_l.inverse();
        *arm = arm.slerp(q, draw);
        *fore = fore.slerp(rot_x(bend), draw);
    };
    match arsenal.equipped {
        Weapon::Hands => {
            if let Some((k, _)) = arsenal.swing_progress() {
                // Empujón con las dos manos.
                let keys = [
                    (0.0, Vec3::new(0.15, -1.0, 0.05), -0.2),
                    (0.3, Vec3::new(0.35, -0.55, -0.35), -1.7),
                    (0.42, Vec3::new(0.12, 0.05, 1.0), -0.05),
                    (0.7, Vec3::new(0.12, 0.0, 1.0), -0.1),
                    (1.0, Vec3::new(0.12, -1.0, 0.05), -0.15),
                ];
                let (ql, fl) = keyframes(bones, "upperarm.L", &keys, k);
                let mirrored: Vec<(f32, Vec3, f32)> = keys.iter().map(|(t, d, f)| (*t, Vec3::new(-d.x, d.y, d.z), *f)).collect();
                let (qr, fr) = keyframes(bones, "upperarm.R", &mirrored, k);
                *left_arm = ql * down_l.inverse();
                *left_fore = rot_x(fl);
                *right_arm = qr * down_r.inverse();
                *right_fore = rot_x(fr);
                p.add("spine02", rot_x(0.15 * (k * std::f32::consts::PI).sin()));
            }
        }
        Weapon::Club => {
            if let Some((k, side)) = arsenal.swing_progress() {
                // Golpe de izquierda a derecha (o de revés), con giro de tronco.
                let rest = (Vec3::new(0.35, -0.7, 0.45), -1.2);
                let keys: [(f32, Vec3, f32); 5] = if side > 0.0 {
                    [
                        (0.0, rest.0, rest.1),
                        (0.3, Vec3::new(0.8, 0.55, -0.2), -1.4),
                        (0.42, Vec3::new(-0.15, -0.1, 1.0), -0.15),
                        (0.7, Vec3::new(-0.85, -0.35, 0.3), -0.5),
                        (1.0, rest.0, rest.1),
                    ]
                } else {
                    [
                        (0.0, Vec3::new(-0.85, -0.35, 0.3), -0.5),
                        (0.3, Vec3::new(-0.75, 0.45, 0.35), -1.6),
                        (0.42, Vec3::new(0.4, -0.05, 1.0), -0.15),
                        (0.7, Vec3::new(0.95, -0.25, 0.1), -0.4),
                        (1.0, rest.0, rest.1),
                    ]
                };
                let (q, f) = keyframes(bones, "upperarm.L", &keys, k);
                *left_arm = q * down_l.inverse();
                *left_fore = rot_x(f);
                // El tronco acompaña: carga hacia un lado y descarga hacia el otro.
                let twist_keys = [(0.0, 0.0), (0.3, 0.55), (0.42, -0.25), (0.7, -0.55), (1.0, 0.0)];
                let mut twist = 0.0;
                for w in twist_keys.windows(2) {
                    if k >= w[0].0 && k <= w[1].0 {
                        let u = (k - w[0].0) / (w[1].0 - w[0].0);
                        twist = w[0].1 + (w[1].1 - w[0].1) * u * u * (3.0 - 2.0 * u);
                    }
                }
                p.add("spine01", Quat::from_rotation_y(twist * side));
                p.add("spine05", Quat::from_rotation_y(-0.3 * twist * side));
            } else {
                // En reposo: el palo al hombro.
                carry(left_arm, left_fore, Vec3::new(0.35, -0.7, 0.45), -1.2);
            }
        }
        Weapon::Revolver => {
            let aim_k = arsenal.aim_blend;
            if arsenal.reloading {
                // El revólver junto al pecho, abierto, metiendo balas.
                carry(left_arm, left_fore, Vec3::new(-0.1, -0.7, 0.6), -1.5);
                *right_arm = aim(bones, "upperarm.R", Vec3::new(0.15, -0.75, 0.55)) * down_r.inverse();
                *right_fore = rot_x(-1.45);
            } else {
                // Brazo hacia donde mira la cámara, con el retroceso del disparo.
                let dir = Vec3::new(-0.1, pitch.sin() + 0.04, pitch.cos()).normalize();
                let aimed = aim(bones, "upperarm.L", dir) * down_l.inverse();
                let low = aim(bones, "upperarm.L", Vec3::new(0.15, -0.95, 0.25)) * down_l.inverse();
                let raise = (aim_k).max(arsenal.recoil.min(1.0) * 0.9);
                let q = low.slerp(aimed, raise);
                *left_arm = left_arm.slerp(q, draw) ;
                *left_arm = rot_x(-0.3 * arsenal.recoil) * *left_arm;
                *left_fore = rot_x(-0.35 * (1.0 - raise) - 0.25 * arsenal.recoil);
                p.add("spine01", Quat::from_rotation_y(-0.3 * raise));
            }
        }
    }
}

fn pose_hunter(
    bones: &HashMap<&'static str, Bone>,
    seed: u32,
    phase: f32,
    moving: f32,
    lunge: f32,
    stagger: f32,
) -> Pose {
    let mut p = pose_frozen(bones, seed);
    // Andar rígido, de figura de escaparate: las rodillas apenas se doblan.
    for (thigh, shin, ph) in [("upperleg.L", "lowerleg.L", phase), ("upperleg.R", "lowerleg.R", phase + PI)] {
        p.add(thigh, rot_x(-0.32 * moving * ph.sin()));
        p.add(shin, rot_x(0.35 * moving * ph.cos().max(0.0)));
    }
    p.lift = -0.015 * moving * (phase * 2.0).cos().abs();
    // Antes de golpear: los dos brazos al frente, rectos, hacia la cara de Adrián.
    if lunge > 0.0 {
        let k = lunge.powf(0.6);
        for (upper, lower, x) in [("upperarm.L", "lowerarm.L", 0.16), ("upperarm.R", "lowerarm.R", -0.16)] {
            let reach = aim(bones, upper, Vec3::new(x, 0.3, 1.0));
            let cur = p.rot.get(upper).copied().unwrap_or(Quat::IDENTITY);
            p.rot.insert(upper, cur.slerp(reach, k));
            let fore = p.rot.get(lower).copied().unwrap_or(Quat::IDENTITY);
            p.rot.insert(lower, fore.slerp(Quat::IDENTITY, k));
        }
        p.add("spine02", rot_x(0.2 * k));
        p.add("head", rot_x(0.25 * k));
    }
    // Tambaleo hacia atrás tras un golpe.
    p.add("spine02", rot_x(-0.4 * stagger));
    p.add("head", rot_x(-0.35 * stagger) * Quat::from_rotation_z(0.3 * stagger));
    p
}

/// Un número pseudoaleatorio estable entre -1 y 1.
fn rnd(seed: u32, k: u32) -> f32 {
    let x = ((seed.wrapping_mul(747_796_405).wrapping_add(k.wrapping_mul(2_891_336_453))) >> 8) as f32 / 16_777_216.0;
    x * 2.0 - 1.0
}

fn pose_frozen(bones: &HashMap<&'static str, Bone>, seed: u32) -> Pose {
    let mut p = Pose::default();
    arms_down(&mut p, bones, 0.08);
    // Brazos: a veces uno levantado hacia delante, como señalando.
    p.add("upperarm.L", rot_x(-0.5 * rnd(seed, 1).max(0.0) * 2.0 + 0.1 * rnd(seed, 2)));
    p.add("upperarm.R", rot_x(-0.6 * rnd(seed, 3).max(0.0) * 2.0 + 0.1 * rnd(seed, 4)));
    p.add("lowerarm.L", rot_x(-0.3 * (rnd(seed, 5) + 1.0)));
    p.add("lowerarm.R", rot_x(-0.3 * (rnd(seed, 6) + 1.0)));
    // Cabeza ladeada en un ángulo que incomoda.
    p.add("head", Quat::from_rotation_z(0.35 * rnd(seed, 7)) * rot_x(0.2 * rnd(seed, 8)));
    p.add("neck", Quat::from_rotation_y(0.4 * rnd(seed, 9)));
    p.add("spine02", rot_x(0.08 * rnd(seed, 10)));
    p
}

/// Sentado en un sillón reclinado, dormido: brazos en los reposabrazos, cabeza caída.
fn pose_seated(bones: &HashMap<&'static str, Bone>, t: f32) -> Pose {
    let mut p = Pose::default();
    arms_down(&mut p, bones, 0.18);
    // Muslos hacia delante y rodillas dobladas (pies sobre el reposapiés).
    p.add("upperleg.L", rot_x(-1.35));
    p.add("upperleg.R", rot_x(-1.35));
    p.add("lowerleg.L", rot_x(0.75));
    p.add("lowerleg.R", rot_x(0.75));
    // Antebrazos apoyados hacia delante.
    p.add("upperarm.L", rot_x(-0.45));
    p.add("upperarm.R", rot_x(-0.45));
    p.add("lowerarm.L", rot_x(-0.8));
    p.add("lowerarm.R", rot_x(-0.8));
    // Recostado en el respaldo, respiración lenta y la cabeza ladeada.
    let breath = (t * 0.8).sin() * 0.02;
    p.add("spine05", rot_x(-0.32));
    p.add("spine02", rot_x(breath));
    p.add("neck", rot_x(-0.1));
    p.add("head", Quat::from_rotation_z(0.22) * rot_x(0.12));
    p.lift = -0.43;
    p
}

fn pose_tenant(bones: &HashMap<&'static str, Bone>, t: f32) -> Pose {
    let mut p = Pose::default();
    arms_down(&mut p, bones, 0.06);
    // Mano derecha en alto, enderezando un cuadro; la izquierda pegada al cuerpo.
    p.add("upperarm.R", aim(bones, "upperarm.R", Vec3::new(-0.9, 0.35, 0.25)) * aim(bones, "upperarm.R", Vec3::new(-0.06, -1.0, -0.02)).inverse());
    p.add("lowerarm.R", Quat::from_rotation_y(0.4 + 0.12 * (t * 2.6).sin()) * rot_x(-0.5 + 0.1 * (t * 2.6).cos()));
    // Postura impecable; la cabeza, vuelta hacia ti.
    p.add("neck", Quat::from_rotation_y(-0.5));
    p.add("head", Quat::from_rotation_y(-0.35) * Quat::from_rotation_z(0.05));
    p
}

fn animate_rigs(
    time: Res<Time>,
    lucidity: Res<Lucidity>,
    arsenal: Res<Arsenal>,
    camera: Res<CameraRig>,
    players: Query<&Motor, With<Player>>,
    mut rigs: Query<(&mut Rig, &mut Transform)>,
    mut bone_tf: Query<&mut Transform, Without<Rig>>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    for (mut rig, mut root_tf) in &mut rigs {
        let Some(bones) = rig.bones.clone() else { continue };
        let pose = match rig.animator {
            Animator::Player => {
                let Ok(motor) = players.single() else { continue };
                let speed = Vec2::new(motor.velocity.x, motor.velocity.z).length();
                // La fase avanza con la distancia recorrida (zancada de ~1,5 m).
                rig.phase = (rig.phase + speed * dt * TAU / 1.5).rem_euclid(TAU);
                rig.idle = if speed < 0.15 && motor.grounded { rig.idle + dt } else { 0.0 };
                let pose = pose_player(&bones, motor, &lucidity, &arsenal, camera.pitch, rig.phase, t, rig.idle);
                rig.lift += (pose.lift - rig.lift) * (1.0 - (-12.0 * dt).exp());
                root_tf.translation.y = -HALF_HEIGHT + rig.lift;
                pose
            }
            // La semilla del Residente cambia cada vez que se mueve sin ser visto.
            Animator::Frozen { seed } => pose_frozen(&bones, seed),
            Animator::Tenant => pose_tenant(&bones, t),
            Animator::Hunter {
                seed,
                phase,
                moving,
                lunge,
                stagger,
            } => {
                let pose = pose_hunter(&bones, seed, phase, moving, lunge, stagger);
                root_tf.translation.y = pose.lift;
                pose
            }
            Animator::Seated => {
                let pose = pose_seated(&bones, t);
                root_tf.translation.y = pose.lift;
                pose
            }
        };
        // Transiciones suaves: cada hueso se acerca a su rotación objetivo.
        let k = 1.0 - (-14.0 * dt).exp();
        for b in BONES {
            let bone = bones[b];
            let target = pose.rot.get(b).copied().unwrap_or(Quat::IDENTITY);
            let q = match rig.current.get(b) {
                Some(cur) => cur.slerp(target, k),
                None => target,
            };
            rig.current.insert(b, q);
            // Rotación aplicada en el espacio del modelo, convertida al espacio local del hueso.
            let local = bone.local * (bone.model.inverse() * q * bone.model);
            if let Ok(mut tf) = bone_tf.get_mut(bone.entity) {
                tf.rotation = local;
            }
        }
    }
}
