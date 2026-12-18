//! Combate: el palo de golf, el revólver del padre y el poder del reloj.
//!
//! Estilo: pesado y táctico, de survival horror. Pocas balas, golpes con peso
//! y un poder caro. La "vida" de Adrián es su Lucidez: cada golpe que recibe la
//! gasta y, a cero, se desploma y despierta en el último punto de control.
//!
//! - **Manos**: un empujón débil para apartar a algo que se acerca demasiado.
//! - **Palo de golf** (hierro 7 del padre): golpes en cadena, a izquierda y derecha.
//! - **Revólver**: seis balas en el tambor; se recarga bala a bala. Con poca
//!   Lucidez a veces *miente*: el percutor cae sobre una recámara vacía.
//! - **Detener el tiempo** (el reloj): congela durante unos segundos todo lo que
//!   hay alrededor, y lo congelado recibe más daño. Gasta mucha Lucidez.
//!
//! Adrián nunca suelta el reloj (mano derecha): las armas van en la izquierda.
//! Los enemigos (ver `residents.rs`) llevan [`Health`] y reciben [`Hit`].

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::{
    camera::{CameraRig, MainCamera},
    gameplay_active,
    icons::Icon,
    input::PlayerInput,
    lucidity::Lucidity,
    player::{HALF_HEIGHT, Player, PlayerSystems, WatchLight},
    story::{Beat, StoryEvent},
    touch::TouchState,
};

/// Balas en el tambor.
pub const CYLINDER: u32 = 6;
const REVOLVER_DAMAGE: f32 = 50.0;
const REVOLVER_RANGE: f32 = 45.0;
const SHOT_INTERVAL: f32 = 0.42;
/// Tiempo para meter cada bala.
const RELOAD_PER_ROUND: f32 = 0.42;
const POWER_COST: f32 = 18.0;
const POWER_COOLDOWN: f32 = 14.0;
const POWER_RADIUS: f32 = 10.0;
const POWER_FREEZE: f32 = 5.0;
/// Lo congelado por el reloj recibe más daño.
const FROZEN_DAMAGE: f32 = 1.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Weapon {
    #[default]
    Hands,
    Club,
    Revolver,
}

impl Weapon {
    pub const ALL: [Weapon; 3] = [Weapon::Hands, Weapon::Club, Weapon::Revolver];

    pub fn name(self) -> &'static str {
        match self {
            Weapon::Hands => "Manos",
            Weapon::Club => "Palo de golf",
            Weapon::Revolver => "Revólver",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Weapon::Hands => Icon::Hand,
            Weapon::Club => Icon::Club,
            Weapon::Revolver => Icon::Revolver,
        }
    }

    fn index(self) -> usize {
        self as usize
    }

    /// (duración del golpe, momento del impacto, alcance, daño, empuje)
    fn melee(self) -> Option<(f32, f32, f32, f32, f32)> {
        match self {
            Weapon::Hands => Some((0.46, 0.17, 1.35, 8.0, 3.2)),
            Weapon::Club => Some((0.62, 0.25, 2.1, 34.0, 3.6)),
            Weapon::Revolver => None,
        }
    }
}

/// Un golpe cuerpo a cuerpo en curso.
#[derive(Debug, Clone, Copy)]
pub struct Swing {
    /// Tiempo desde el inicio.
    pub t: f32,
    /// 1 = de izquierda a derecha, -1 = de revés.
    pub side: f32,
    struck: bool,
    queued: bool,
}

impl Swing {
    fn new(side: f32) -> Self {
        Self {
            t: 0.0,
            side,
            struck: false,
            queued: false,
        }
    }
}

/// Las armas de Adrián y su estado.
#[derive(Resource, Debug)]
pub struct Arsenal {
    owned: [bool; 3],
    pub equipped: Weapon,
    /// Balas en el tambor y en el bolsillo.
    pub loaded: u32,
    pub reserve: u32,
    pub aiming: bool,
    /// Suavizado de 0 a 1 (cámara y brazo).
    pub aim_blend: f32,
    pub swing: Option<Swing>,
    /// Retroceso del último disparo (1 → 0).
    pub recoil: f32,
    pub reloading: bool,
    reload_timer: f32,
    shot_cooldown: f32,
    pub power_cooldown: f32,
    /// Marca de impacto en la mira (1 → 0).
    pub hit_marker: f32,
    /// Al cambiar de arma: 0 → 1.
    pub draw: f32,
    /// Modo de capturas: golpe congelado en este instante.
    pub forced_swing: Option<f32>,
}

impl Default for Arsenal {
    fn default() -> Self {
        Self {
            owned: [true, false, false],
            equipped: Weapon::Hands,
            loaded: 0,
            reserve: 0,
            aiming: false,
            aim_blend: 0.0,
            swing: None,
            recoil: 0.0,
            reloading: false,
            reload_timer: 0.0,
            shot_cooldown: 0.0,
            power_cooldown: 0.0,
            hit_marker: 0.0,
            draw: 1.0,
            forced_swing: None,
        }
    }
}

impl Arsenal {
    pub fn has(&self, weapon: Weapon) -> bool {
        self.owned[weapon.index()]
    }

    /// Recoge un arma y la empuña.
    pub fn give(&mut self, weapon: Weapon) {
        self.owned[weapon.index()] = true;
        if weapon == Weapon::Revolver {
            self.loaded = CYLINDER;
        }
        self.equip(weapon);
    }

    pub fn equip(&mut self, weapon: Weapon) {
        if weapon == self.equipped || !self.has(weapon) {
            return;
        }
        self.equipped = weapon;
        self.swing = None;
        self.reloading = false;
        self.aiming = false;
        self.draw = 0.0;
    }

    /// Adrián se gira hacia donde mira la cámara (apuntando o golpeando).
    pub fn faces_camera(&self) -> bool {
        self.aiming || self.swing.is_some() || self.recoil > 0.3
    }

    /// Progreso del golpe en curso (0 a 1), si lo hay.
    pub fn swing_progress(&self) -> Option<(f32, f32)> {
        let swing = self.swing?;
        let (duration, ..) = self.equipped.melee()?;
        Some(((swing.t / duration).min(1.0), swing.side))
    }
}

/// Vida de un enemigo.
#[derive(Component, Debug)]
pub struct Health {
    pub hp: f32,
    pub max: f32,
    /// Tambaleo tras un golpe: no se mueve ni ataca.
    pub stagger: f32,
    /// Congelado por el reloj.
    pub frozen: f32,
    /// Empuje recibido (m/s), se va frenando.
    pub knock: Vec3,
}

impl Health {
    pub fn new(max: f32) -> Self {
        Self {
            hp: max,
            max,
            stagger: 0.0,
            frozen: 0.0,
            knock: Vec3::ZERO,
        }
    }

    /// No puede moverse ni atacar.
    pub fn stunned(&self) -> bool {
        self.stagger > 0.0 || self.frozen > 0.0
    }
}

/// Un golpe o un disparo que alcanza a un enemigo.
#[derive(Message, Debug, Clone, Copy)]
pub struct Hit {
    pub target: Entity,
    pub damage: f32,
    /// Empuje (m/s, horizontal).
    pub push: Vec3,
    /// Dónde salta la porcelana.
    pub point: Vec3,
}

/// Hueso de la mano izquierda de Adrián (lo marca `characters.rs`).
#[derive(Component)]
pub struct LeftHand;

/// Arma en la mano de Adrián.
#[derive(Component)]
struct HeldWeapon(Weapon);

/// Boca del cañón del revólver.
#[derive(Component)]
pub struct Muzzle;

/// Fragmento de porcelana (o de polvo) que salta con un impacto.
#[derive(Component)]
struct Shard {
    velocity: Vec3,
    spin: Vec3,
    life: f32,
    ground: f32,
}

/// Destello del disparo.
#[derive(Component)]
struct Flash(f32);

/// Onda del reloj al detener el tiempo.
#[derive(Component)]
struct Pulse(f32);

/// Mallas y materiales de las armas y los efectos.
#[derive(Resource)]
pub struct WeaponAssets {
    parts: Vec<(Handle<Mesh>, Handle<StandardMaterial>, Transform, Model)>,
    shard: Handle<Mesh>,
    porcelain: Handle<StandardMaterial>,
    dust: Handle<StandardMaterial>,
    flash_mesh: Handle<Mesh>,
    flash_mat: Handle<StandardMaterial>,
    pulse_mesh: Handle<Mesh>,
    pulse_mat: Handle<StandardMaterial>,
}

/// Modelos hechos con piezas simples.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    /// Origen en el centro de la empuñadura; la varilla sigue +Y.
    Club,
    /// Origen en la empuñadura; el cañón apunta a +Y y la mira a +Z.
    Revolver,
    /// Caja de balas: origen en la base.
    Ammo,
}

impl FromWorld for WeaponAssets {
    fn from_world(world: &mut World) -> Self {
        let mut mats = world.resource_mut::<Assets<StandardMaterial>>();
        let mut mat = |color: Color, metallic: f32, roughness: f32| {
            mats.add(StandardMaterial {
                base_color: color,
                metallic,
                perceptual_roughness: roughness,
                ..default()
            })
        };
        let chrome = mat(Color::srgb(0.86, 0.86, 0.88), 1.0, 0.16);
        let rubber = mat(Color::srgb(0.03, 0.03, 0.03), 0.0, 0.8);
        let blued = mat(Color::srgb(0.08, 0.085, 0.1), 0.9, 0.3);
        let walnut = mat(Color::srgb(0.26, 0.13, 0.07), 0.0, 0.45);
        let cardboard = mat(Color::srgb(0.52, 0.13, 0.08), 0.0, 0.85);
        let label = mat(Color::srgb(0.9, 0.87, 0.78), 0.0, 0.8);
        let porcelain = mat(Color::srgb(0.95, 0.94, 0.92), 0.0, 0.2);
        let dust = mat(Color::srgb(0.55, 0.54, 0.52), 0.0, 1.0);
        let flash_mat = mats.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.8, 0.5),
            emissive: LinearRgba::rgb(60.0, 32.0, 10.0),
            unlit: true,
            ..default()
        });
        let pulse_mat = mats.add(StandardMaterial {
            base_color: Color::srgba(0.75, 0.85, 1.0, 0.0),
            emissive: LinearRgba::rgb(0.6, 0.8, 1.2),
            unlit: true,
            alpha_mode: AlphaMode::Add,
            cull_mode: None,
            double_sided: true,
            ..default()
        });

        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let mut parts = Vec::new();
        let mut part = |mesh: Mesh, material: &Handle<StandardMaterial>, tf: Transform, model: Model| {
            parts.push((meshes.add(mesh), material.clone(), tf, model));
        };
        let at = |x: f32, y: f32, z: f32| Transform::from_xyz(x, y, z);

        // Palo de golf: hierro 7, cromado, empuñadura de goma negra.
        part(Cylinder::new(0.0165, 0.27).into(), &rubber, at(0.0, 0.06, 0.0), Model::Club);
        part(Cylinder::new(0.0075, 0.8).into(), &chrome, at(0.0, 0.595, 0.0), Model::Club);
        part(
            Cylinder::new(0.011, 0.07).into(),
            &chrome,
            at(0.0, 1.0, 0.0).with_rotation(Quat::from_rotation_z(0.25)),
            Model::Club,
        );
        part(
            Cuboid::new(0.085, 0.052, 0.02).into(),
            &chrome,
            at(-0.04, 1.045, 0.0).with_rotation(Quat::from_rotation_z(-0.12) * Quat::from_rotation_x(0.3)),
            Model::Club,
        );

        // Revólver de cañón corto, pavonado, con cachas de nogal.
        let tilt = Quat::from_rotation_x(-0.32);
        part(Cuboid::new(0.026, 0.034, 0.1).into(), &walnut, at(0.0, -0.012, -0.035).with_rotation(tilt), Model::Revolver);
        part(Cuboid::new(0.022, 0.08, 0.044).into(), &blued, at(0.0, 0.045, 0.028), Model::Revolver);
        part(Cylinder::new(0.022, 0.044).into(), &blued, at(0.0, 0.05, 0.03), Model::Revolver);
        part(Cylinder::new(0.0085, 0.12).into(), &blued, at(0.0, 0.14, 0.044), Model::Revolver);
        part(Cuboid::new(0.01, 0.1, 0.012).into(), &blued, at(0.0, 0.13, 0.03), Model::Revolver);
        part(Cuboid::new(0.008, 0.014, 0.018).into(), &blued, at(0.0, 0.0, 0.058), Model::Revolver);
        part(
            Torus::new(0.012, 0.016).into(),
            &blued,
            at(0.0, 0.03, -0.005).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
            Model::Revolver,
        );

        // Caja de balas de cartón, con su faja de papel.
        part(Cuboid::new(0.12, 0.065, 0.085).into(), &cardboard, at(0.0, 0.0325, 0.0), Model::Ammo);
        part(Cuboid::new(0.122, 0.028, 0.087).into(), &label, at(0.0, 0.034, 0.0), Model::Ammo);

        Self {
            parts,
            shard: meshes.add(Tetrahedron::default()),
            porcelain,
            dust,
            flash_mesh: meshes.add(Sphere::new(1.0).mesh().ico(1).unwrap()),
            flash_mat,
            pulse_mesh: meshes.add(Sphere::new(1.0).mesh().ico(4).unwrap()),
            pulse_mat,
        }
    }
}

/// Crea un modelo (arma o caja de balas) con sus piezas como hijas.
pub fn spawn_model(commands: &mut Commands, assets: &WeaponAssets, model: Model, transform: Transform) -> Entity {
    let root = commands.spawn((transform, Visibility::default())).id();
    for (mesh, material, tf, m) in &assets.parts {
        if *m == model {
            let part = commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), *tf)).id();
            commands.entity(root).add_child(part);
        }
    }
    if model == Model::Revolver {
        let muzzle = commands.spawn((Muzzle, Transform::from_xyz(0.0, 0.205, 0.044))).id();
        commands.entity(root).add_child(muzzle);
    }
    root
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct CombatSystems;

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Arsenal>()
            .init_resource::<WeaponAssets>()
            .add_message::<Hit>()
            .add_systems(
                Update,
                (
                    (switch_weapon, melee, revolver, watch_power)
                        .chain()
                        .in_set(CombatSystems)
                        .after(PlayerSystems::Move)
                        .run_if(gameplay_active),
                    (apply_hits, attach_weapons, show_held_weapon, update_effects)
                        .chain()
                        .after(CombatSystems),
                ),
            );
    }
}

/// Número pseudoaleatorio entre 0 y 1.
fn noise(seed: f32) -> f32 {
    ((seed * 12.9898).sin() * 43_758.547).fract().abs()
}

fn switch_weapon(input: Res<PlayerInput>, mut arsenal: ResMut<Arsenal>, time: Res<Time>) {
    let dt = time.delta_secs();
    arsenal.draw = (arsenal.draw + dt * 3.0).min(1.0);
    arsenal.recoil = (arsenal.recoil - dt * 3.5).max(0.0);
    arsenal.hit_marker = (arsenal.hit_marker - dt * 3.0).max(0.0);
    arsenal.shot_cooldown = (arsenal.shot_cooldown - dt).max(0.0);
    arsenal.power_cooldown = (arsenal.power_cooldown - dt).max(0.0);

    if let Some(i) = input.select_weapon {
        arsenal.equip(Weapon::ALL[i as usize]);
    } else if input.next_weapon {
        let start = arsenal.equipped.index();
        for k in 1..=3 {
            let w = Weapon::ALL[(start + k) % 3];
            if arsenal.has(w) {
                arsenal.equip(w);
                break;
            }
        }
    }
    let aim = input.aim && arsenal.equipped == Weapon::Revolver && !arsenal.reloading;
    arsenal.aiming = aim || (arsenal.equipped == Weapon::Revolver && arsenal.forced_swing.is_some());
    let target = if arsenal.aiming { 1.0 } else { 0.0 };
    arsenal.aim_blend += (target - arsenal.aim_blend) * (1.0 - (-12.0 * dt).exp());
}

/// Dirección horizontal hacia la que mira la cámara.
fn camera_forward(rig: &CameraRig) -> Vec3 {
    Vec3::new(-rig.yaw.sin(), 0.0, -rig.yaw.cos())
}

#[allow(clippy::too_many_arguments)]
fn melee(
    time: Res<Time>,
    input: Res<PlayerInput>,
    mut arsenal: ResMut<Arsenal>,
    mut rig: ResMut<CameraRig>,
    players: Query<&Transform, With<Player>>,
    enemies: Query<(Entity, &Transform), (With<Health>, Without<Player>)>,
    mut hits: MessageWriter<Hit>,
    mut story: MessageWriter<StoryEvent>,
) {
    let Some((duration, strike, reach, damage, push)) = arsenal.equipped.melee() else {
        return;
    };
    if let Some(t) = arsenal.forced_swing {
        let mut swing = Swing::new(1.0);
        swing.t = t * duration;
        swing.struck = true;
        arsenal.swing = Some(swing);
        return;
    }
    if input.attack {
        match arsenal.swing.as_mut() {
            None => {
                arsenal.swing = Some(Swing::new(1.0));
                if arsenal.equipped == Weapon::Club {
                    story.write(StoryEvent(Beat::FirstSwing));
                }
            }
            // Pulsar de nuevo durante el golpe encadena un revés.
            Some(s) if s.t > strike * 0.6 => s.queued = true,
            _ => {}
        }
    }
    let Some(mut swing) = arsenal.swing else { return };
    swing.t += time.delta_secs();
    if !swing.struck && swing.t >= strike {
        swing.struck = true;
        let Ok(player) = players.single() else { return };
        let feet = player.translation - Vec3::Y * HALF_HEIGHT;
        let forward = camera_forward(&rig);
        let mut any = false;
        for (entity, tf) in &enemies {
            let to = (tf.translation - feet).with_y(0.0);
            let d = to.length();
            let dir = to.normalize_or(forward);
            if d < reach && (d < 0.6 || forward.dot(dir) > 0.3) {
                any = true;
                hits.write(Hit {
                    target: entity,
                    damage,
                    push: (dir + forward.cross(Vec3::Y) * 0.3 * -swing.side).normalize() * push,
                    point: tf.translation + Vec3::Y * 1.35 - dir * 0.22,
                });
            }
        }
        if any {
            rig.shake += if arsenal.equipped == Weapon::Club { 0.32 } else { 0.15 };
            arsenal.hit_marker = 1.0;
        }
    }
    arsenal.swing = if swing.t >= duration {
        swing.queued.then(|| Swing::new(-swing.side))
    } else {
        Some(swing)
    };
}

#[allow(clippy::too_many_arguments)]
fn revolver(
    mut commands: Commands,
    time: Res<Time>,
    input: Res<PlayerInput>,
    touch: Res<TouchState>,
    lucidity: Res<Lucidity>,
    mut arsenal: ResMut<Arsenal>,
    mut rig: ResMut<CameraRig>,
    (cameras, players, enemies, parents, healthy, muzzles): (
        Query<&GlobalTransform, With<MainCamera>>,
        Query<(Entity, &Transform), With<Player>>,
        Query<(Entity, &GlobalTransform), With<Health>>,
        Query<&ChildOf>,
        Query<(), With<Health>>,
        Query<&GlobalTransform, With<Muzzle>>,
    ),
    assets: Res<WeaponAssets>,
    spatial: SpatialQuery,
    mut hits: MessageWriter<Hit>,
    mut story: MessageWriter<StoryEvent>,
) {
    if arsenal.equipped != Weapon::Revolver {
        return;
    }
    let dt = time.delta_secs();

    // Recarga bala a bala; disparar la interrumpe si queda alguna en el tambor.
    if arsenal.reloading {
        if input.attack && arsenal.loaded > 0 {
            arsenal.reloading = false;
        } else {
            arsenal.reload_timer -= dt;
            if arsenal.reload_timer <= 0.0 {
                if arsenal.loaded < CYLINDER && arsenal.reserve > 0 {
                    arsenal.loaded += 1;
                    arsenal.reserve -= 1;
                    arsenal.reload_timer = RELOAD_PER_ROUND;
                }
                if arsenal.loaded >= CYLINDER || arsenal.reserve == 0 {
                    arsenal.reloading = false;
                }
            }
            return;
        }
    }
    if input.reload && arsenal.loaded < CYLINDER {
        if arsenal.reserve > 0 {
            arsenal.reloading = true;
            arsenal.reload_timer = RELOAD_PER_ROUND + 0.15;
        } else {
            story.write(StoryEvent(Beat::NoAmmo));
        }
        return;
    }
    if !input.attack || arsenal.shot_cooldown > 0.0 {
        return;
    }
    if arsenal.loaded == 0 {
        if arsenal.reserve > 0 {
            arsenal.reloading = true;
            arsenal.reload_timer = RELOAD_PER_ROUND + 0.15;
        } else {
            story.write(StoryEvent(Beat::NoAmmo));
        }
        return;
    }
    // Con poca Lucidez, el revólver miente: clic, y la bala sigue en el tambor.
    let t = time.elapsed_secs();
    if lucidity.fraction() < 0.25 && noise(t) < 0.3 {
        arsenal.shot_cooldown = 0.5;
        story.write(StoryEvent(Beat::Misfire));
        return;
    }
    arsenal.loaded -= 1;
    arsenal.shot_cooldown = SHOT_INTERVAL;
    arsenal.recoil = 1.0;
    rig.shake += 0.3;
    rig.pitch = (rig.pitch + 0.035).min(1.0);
    story.write(StoryEvent(Beat::FirstShot));

    let (Ok(cam), Ok((player, player_tf))) = (cameras.single(), players.single()) else {
        return;
    };
    let cam_pos = cam.translation();
    let forward = *cam.forward();
    // El rayo sale a la altura de Adrián (no desde detrás de él).
    let start = cam_pos + forward * (player_tf.translation - cam_pos).dot(forward).max(0.0);
    let filter = SpatialQueryFilter::from_excluded_entities([player]);

    // Ayuda para apuntar: mucha en pantalla táctil, poca con ratón.
    let assist = if touch.active {
        0.32
    } else if arsenal.aiming {
        0.05
    } else {
        0.1
    };
    let mut dir = forward;
    let mut best = assist;
    for (entity, tf) in &enemies {
        let chest = tf.translation() + Vec3::Y * 1.25;
        let to = chest - cam_pos;
        if to.length() > REVOLVER_RANGE {
            continue;
        }
        let angle = forward.angle_between(to);
        if angle < best {
            let Ok(ray) = Dir3::new(chest - start) else { continue };
            let visible = spatial
                .cast_ray(start, ray, REVOLVER_RANGE, true, &filter)
                .is_some_and(|hit| hit.entity == entity);
            if visible {
                best = angle;
                dir = (chest - start).normalize();
            }
        }
    }
    // Sin apuntar, las balas se abren un poco.
    if !arsenal.aiming && best >= assist {
        let spread = 0.035;
        let right = forward.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(forward);
        dir = (dir + right * (noise(t + 1.3) - 0.5) * 2.0 * spread + up * (noise(t + 2.7) - 0.5) * 2.0 * spread).normalize();
    }

    if let Ok(ray) = Dir3::new(dir) {
        if let Some(hit) = spatial.cast_ray(start, ray, REVOLVER_RANGE, true, &filter) {
            let point = start + dir * hit.distance;
            // La pieza alcanzada o alguno de sus padres puede ser el enemigo.
            let mut target = Some(hit.entity);
            for _ in 0..4 {
                match target {
                    Some(e) if healthy.contains(e) => break,
                    Some(e) => target = parents.get(e).ok().map(|p| p.parent()),
                    None => break,
                }
            }
            match target.filter(|e| healthy.contains(*e)) {
                Some(enemy) => {
                    arsenal.hit_marker = 1.0;
                    hits.write(Hit {
                        target: enemy,
                        damage: REVOLVER_DAMAGE,
                        push: dir.with_y(0.0).normalize_or_zero() * 3.0,
                        point,
                    });
                }
                None => {
                    // Impacto en la pared: un poco de polvo.
                    spawn_shards(&mut commands, &assets, point - dir * 0.05, -dir, 6, 2.0, false);
                }
            }
        }
    }

    // Destello en la boca del cañón.
    let muzzle = muzzles.iter().next().map(|m| m.translation()).unwrap_or(player_tf.translation + forward * 0.6);
    commands.spawn((
        Flash(0.07),
        PointLight {
            color: Color::srgb(1.0, 0.72, 0.4),
            intensity: 90_000.0,
            range: 9.0,
            radius: 0.05,
            ..default()
        },
        Mesh3d(assets.flash_mesh.clone()),
        MeshMaterial3d(assets.flash_mat.clone()),
        Transform::from_translation(muzzle).with_scale(Vec3::splat(0.045)),
    ));
}

#[allow(clippy::too_many_arguments)]
fn watch_power(
    mut commands: Commands,
    input: Res<PlayerInput>,
    mut arsenal: ResMut<Arsenal>,
    mut lucidity: ResMut<Lucidity>,
    players: Query<&Transform, With<Player>>,
    mut enemies: Query<(&Transform, &mut Health), Without<Player>>,
    mut watch: Query<&mut PointLight, With<WatchLight>>,
    assets: Res<WeaponAssets>,
    mut story: MessageWriter<StoryEvent>,
) {
    if !input.power {
        return;
    }
    if arsenal.power_cooldown > 0.0 {
        story.write(StoryEvent(Beat::PowerNotReady));
        return;
    }
    if lucidity.value < POWER_COST + 4.0 {
        story.write(StoryEvent(Beat::PowerNoLucidity));
        return;
    }
    let Ok(player) = players.single() else { return };
    lucidity.drain(POWER_COST);
    lucidity.shock = lucidity.shock.max(0.45);
    arsenal.power_cooldown = POWER_COOLDOWN;
    for (tf, mut health) in &mut enemies {
        if tf.translation.distance(player.translation) < POWER_RADIUS {
            health.frozen = POWER_FREEZE;
            health.knock = Vec3::ZERO;
        }
    }
    for mut light in &mut watch {
        light.intensity = 6000.0;
    }
    commands.spawn((
        Pulse(0.0),
        Mesh3d(assets.pulse_mesh.clone()),
        MeshMaterial3d(assets.pulse_mat.clone()),
        Transform::from_translation(player.translation + Vec3::Y * 0.3).with_scale(Vec3::splat(0.1)),
        bevy::light::NotShadowCaster,
    ));
    story.write(StoryEvent(Beat::PowerUsed));
}

/// Fragmentos que saltan: porcelana blanca (enemigos) o polvo gris (paredes).
fn spawn_shards(commands: &mut Commands, assets: &WeaponAssets, at: Vec3, dir: Vec3, count: u32, speed: f32, porcelain: bool) {
    let ground = if at.z < crate::level::ROOM_MIN.y - 0.2 { -0.15 } else { 0.0 };
    for i in 0..count {
        let k = i as f32 * 7.31 + at.x * 3.1 + at.z * 1.7 + at.y;
        let random = Vec3::new(noise(k) - 0.5, noise(k + 1.1), noise(k + 2.3) - 0.5) * 2.0;
        let velocity = (dir * 0.8 + random * 0.7) * speed * (0.5 + noise(k + 4.0));
        let size = if porcelain { 0.02 + 0.04 * noise(k + 5.0) } else { 0.012 + 0.015 * noise(k + 5.0) };
        let life = if porcelain { 2.5 + 2.0 * noise(k + 6.0) } else { 0.6 + 0.5 * noise(k + 6.0) };
        commands.spawn((
            Shard {
                velocity,
                spin: random * 9.0,
                life,
                ground,
            },
            Mesh3d(assets.shard.clone()),
            MeshMaterial3d(if porcelain { assets.porcelain.clone() } else { assets.dust.clone() }),
            Transform::from_translation(at + random * 0.05)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, k, k * 1.7, k * 0.3))
                .with_scale(Vec3::new(size, size * 0.5, size * 1.3)),
            bevy::light::NotShadowCaster,
        ));
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_hits(
    mut commands: Commands,
    mut hits: MessageReader<Hit>,
    mut enemies: Query<(&Transform, &mut Health)>,
    assets: Res<WeaponAssets>,
    mut story: MessageWriter<StoryEvent>,
) {
    for hit in hits.read() {
        let Ok((tf, mut health)) = enemies.get_mut(hit.target) else { continue };
        if health.hp <= 0.0 {
            continue;
        }
        let damage = hit.damage * if health.frozen > 0.0 { FROZEN_DAMAGE } else { 1.0 };
        health.hp -= damage;
        health.stagger = health.stagger.max((0.25 + damage / 70.0).min(0.85));
        // Congelado, absorbe el golpe sin moverse… hasta que el tiempo vuelve.
        if health.frozen <= 0.0 {
            health.knock += hit.push;
        }
        let dir = hit.push.normalize_or(Vec3::Y);
        spawn_shards(&mut commands, &assets, hit.point, dir, 9, 2.4, true);
        story.write(StoryEvent(Beat::FirstHit));

        if health.hp <= 0.0 {
            // Se rompe como una figura de porcelana.
            for k in 0..6 {
                let at = tf.translation + Vec3::Y * (0.25 + k as f32 * 0.3);
                spawn_shards(&mut commands, &assets, at, dir + Vec3::Y * 0.3, 8, 2.6, true);
            }
            commands.entity(hit.target).despawn();
            story.write(StoryEvent(Beat::EnemyDown));
        }
    }
}

/// Coloca las armas en la mano izquierda de Adrián cuando su modelo está listo.
fn attach_weapons(
    mut commands: Commands,
    hands: Query<Entity, Added<LeftHand>>,
    assets: Res<WeaponAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for hand in &hands {
        // El palo, empuñado: la varilla sale por debajo del puño.
        let club = spawn_model(
            &mut commands,
            &assets,
            Model::Club,
            Transform::from_xyz(0.0, 0.085, 0.0).with_rotation(Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2 + 0.55)),
        );
        let revolver = spawn_model(
            &mut commands,
            &assets,
            Model::Revolver,
            Transform::from_xyz(0.0, 0.075, 0.0).with_rotation(revolver_in_hand()),
        );
        commands.entity(club).insert((HeldWeapon(Weapon::Club), Visibility::Hidden));
        commands.entity(revolver).insert((HeldWeapon(Weapon::Revolver), Visibility::Hidden));
        commands.entity(hand).add_children(&[club, revolver]);
        // Depuración: ejes de la mano (rojo X, verde Y, azul Z).
        if std::env::var("GD_EJES").is_ok() {
            // X: una bola a 8 cm · Y: dos bolas (8 y 16 cm) · Z: tres bolas (8, 16 y 24 cm).
            for (n, axis) in [(1, Vec3::X), (2, Vec3::Y), (3, Vec3::Z)] {
              for k in 0..1 {
                let _ = k;
                let len = 0.1 * n as f32;
                let m = materials.add(StandardMaterial {
                    base_color: Color::srgb(axis.x, axis.y, axis.z),
                    unlit: true,
                    ..default()
                });
                let scale = Vec3::splat(0.006) + axis * len * 0.5;
                let e = commands.spawn((Mesh3d(assets.flash_mesh.clone()), MeshMaterial3d(m), Transform::from_translation(axis * len * 0.5).with_scale(scale))).id();
                commands.entity(hand).add_child(e);
              }
            }
        }
    }
}

/// El revólver en la mano: la culata atraviesa el puño y el cañón sigue al antebrazo.
fn revolver_in_hand() -> Quat {
    Quat::from_rotation_z(0.45) * Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)
}

/// El palo en la mano. `cock`: 0 = muñeca doblada (el palo atraviesa el puño),
/// π/2 = muñeca recta (el palo continúa el brazo, como en el impacto).
fn club_in_hand(cock: f32) -> Quat {
    Quat::from_rotation_z(-std::f32::consts::FRAC_PI_2 + cock)
}

fn show_held_weapon(arsenal: Res<Arsenal>, mut held: Query<(&HeldWeapon, &mut Visibility, &mut Transform)>) {
    // Muñeca durante el golpe: se dobla al cargar y se estira en el impacto.
    let cock = match arsenal.swing_progress() {
        Some((k, _)) if arsenal.equipped == Weapon::Club => {
            let keys = [(0.0, 0.3), (0.3, 0.0), (0.42, 2.0), (0.7, 1.7), (1.0, 0.3)];
            let mut c = 0.3;
            for w in keys.windows(2) {
                let ((t0, a0), (t1, a1)) = (w[0], w[1]);
                if k >= t0 && k <= t1 {
                    let u = (k - t0) / (t1 - t0);
                    c = a0 + (a1 - a0) * u * u * (3.0 - 2.0 * u);
                }
            }
            c
        }
        _ => 0.3,
    };
    for (weapon, mut vis, mut tf) in &mut held {
        let shown = arsenal.equipped == weapon.0;
        vis.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        if weapon.0 == Weapon::Club {
            tf.rotation = club_in_hand(cock);
        }
    }
}

#[allow(clippy::type_complexity)]
fn update_effects(
    mut commands: Commands,
    time: Res<Time>,
    mut shards: Query<(Entity, &mut Transform, &mut Shard), (Without<Flash>, Without<Pulse>)>,
    mut flashes: Query<(Entity, &mut Flash, &mut PointLight)>,
    mut pulses: Query<(Entity, &mut Transform, &mut Pulse), Without<Shard>>,
    assets: Res<WeaponAssets>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut tf, mut shard) in &mut shards {
        shard.velocity.y -= 9.8 * dt;
        tf.translation += shard.velocity * dt;
        let spin = shard.spin * dt;
        tf.rotate(Quat::from_euler(EulerRot::XYZ, spin.x, spin.y, spin.z));
        if tf.translation.y < shard.ground + 0.005 {
            tf.translation.y = shard.ground + 0.005;
            shard.velocity.y = -shard.velocity.y * 0.25;
            shard.velocity.x *= 0.55;
            shard.velocity.z *= 0.55;
            shard.spin *= 0.4;
        }
        shard.life -= dt;
        if shard.life <= 0.0 {
            commands.entity(entity).despawn();
        } else if shard.life < 0.6 {
            let k = shard.life / 0.6;
            tf.scale *= 1.0 - (1.0 - k) * dt * 6.0;
        }
    }
    for (entity, mut flash, mut light) in &mut flashes {
        flash.0 -= dt;
        light.intensity *= 0.6;
        if flash.0 <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
    for (entity, mut tf, mut pulse) in &mut pulses {
        pulse.0 += dt;
        let k = (pulse.0 / 0.8).min(1.0);
        let radius = POWER_RADIUS * (1.0 - (1.0 - k).powi(3));
        tf.scale = Vec3::splat(radius.max(0.1));
        if let Some(mut mat) = materials.get_mut(&assets.pulse_mat) {
            let a = 0.5 * (1.0 - k);
            mat.base_color = Color::srgba(0.75, 0.85, 1.0, a);
            mat.emissive = LinearRgba::rgb(0.5, 0.7, 1.1) * a;
        }
        if k >= 1.0 {
            commands.entity(entity).despawn();
        }
    }
}
