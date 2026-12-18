//! Interacción: puertas y objetos.
//!
//! Se apunta con el centro de la cámara. Si hay algo interactuable a menos de
//! [`REACH`] metros de Adrián, aparece el aviso y se puede usar con `E`.

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::{
    camera::MainCamera,
    corridor::{LoopState, in_corridor},
    gameplay_active,
    input::PlayerInput,
    level::{ROOM_SPAWN, TRUE_DOOR_X},
    lucidity::Lucidity,
    player::{Checkpoint, HALF_HEIGHT, Player},
    story::{Beat, StoryEvent},
};

const REACH: f32 = 2.3;
const OPEN_ANGLE: f32 = 1.75;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InteractKind {
    /// Puerta del pasillo que nunca se abre.
    FakeDoor,
    /// Puerta que gira (entrada o puerta real).
    RealDoor,
    /// Puerta principal de la casa.
    FrontDoor,
    Television,
    /// La puerta de las siete cerraduras.
    SevenLocks,
    /// La maqueta de la casa.
    ScaleModel,
    /// La llave con etiqueta.
    Key,
    /// Examinar algo: dispara un momento del guion.
    Note(crate::story::Beat),
    /// El metrónomo de la consulta: detenerlo lleva a la mente de Elías.
    Metronome,
    /// Un arma: se recoge y se empuña.
    Weapon(crate::combat::Weapon),
    /// Una caja de balas.
    Ammo(u32),
    /// La cristalera corredera del salón al jardín (se abre con la llave).
    GardenDoor,
}

/// Lo que lleva Adrián en los bolsillos.
#[derive(Resource, Default, Debug)]
pub struct Inventory {
    /// La llave con la etiqueta «SALÓN».
    pub key: bool,
}

/// Hoja de cristal que se desliza al abrirse.
#[derive(Component)]
pub struct SlidingDoor {
    pub closed: Vec3,
    pub slide: Vec3,
    pub open: f32,
    pub target: f32,
}

/// Objeto que desaparece al cogerlo.
#[derive(Component)]
pub struct Pickup;

#[derive(Component)]
pub struct Interactable {
    pub kind: InteractKind,
    pub prompt: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DoorKind {
    /// Entrada al pasillo desde el recibidor: se cierra sola detrás de Adrián.
    Entrance,
    /// La única puerta verdadera del pasillo: lleva al salón.
    True,
}

/// Bisagra de una puerta real.
#[derive(Component)]
pub struct Door {
    pub kind: DoorKind,
    base_yaw: f32,
    pub angle: f32,
    pub target: f32,
    pub locked: bool,
    /// Velocidad de giro (rad/s). Un portazo es más rápido.
    speed: f32,
}

impl Door {
    pub fn new(kind: DoorKind, base_yaw: f32, start_open: bool) -> Self {
        Self {
            kind,
            base_yaw,
            // Empieza cerrada y, si debe estar abierta, se abre en el primer fotograma.
            angle: 0.0,
            target: if start_open { OPEN_ANGLE } else { 0.0 },
            locked: false,
            speed: 60.0,
        }
    }

    pub fn is_open(&self) -> bool {
        self.angle > 0.3
    }
}

/// Hoja de una puerta real: apunta a su bisagra.
#[derive(Component)]
pub struct DoorPanel(pub Entity);

/// Lo que se está apuntando ahora mismo (para el aviso en pantalla).
#[derive(Resource, Default)]
pub struct Focused {
    pub entity: Option<Entity>,
    pub prompt: Option<&'static str>,
}

pub struct InteractionPlugin;

impl Plugin for InteractionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Focused>().init_resource::<Inventory>().add_systems(
            Update,
            (
                (find_focus, interact, seal_entrance, reveal_true_door, enter_room, enter_side_rooms)
                    .chain()
                    .run_if(gameplay_active),
                animate_doors,
                animate_sliding_doors,
            )
                .after(crate::player::PlayerSystems::Move),
        );
    }
}

fn find_focus(
    mut focused: ResMut<Focused>,
    cameras: Query<&GlobalTransform, With<MainCamera>>,
    players: Query<(Entity, &Transform), With<Player>>,
    interactables: Query<(&Interactable, Option<&InheritedVisibility>)>,
    parents: Query<&ChildOf>,
    doors: Query<&Door>,
    panels: Query<&DoorPanel>,
    spatial: SpatialQuery,
) {
    *focused = Focused::default();
    let (Ok(cam), Ok((player, player_tf))) = (cameras.single(), players.single()) else {
        return;
    };
    let origin = cam.translation();
    let filter = SpatialQueryFilter::from_excluded_entities([player]);
    let Some(hit) = spatial.cast_ray(origin, cam.forward(), 8.0, true, &filter) else {
        return;
    };
    let point = origin + cam.forward() * hit.distance;
    let chest = player_tf.translation + Vec3::Y * (1.3 - HALF_HEIGHT);
    if point.distance(chest) > REACH {
        return;
    }
    // El interactuable puede estar en la pieza tocada o en su padre.
    let mut entity = hit.entity;
    for _ in 0..3 {
        if let Ok((interactable, visibility)) = interactables.get(entity) {
            if visibility.is_some_and(|v| !v.get()) {
                return;
            }
            let mut prompt = interactable.prompt;
            if let Ok(panel) = panels.get(entity) {
                if let Ok(door) = doors.get(panel.0) {
                    prompt = if door.is_open() { "Cerrar" } else { "Abrir" };
                }
            }
            focused.entity = Some(entity);
            focused.prompt = Some(prompt);
            return;
        }
        match parents.get(entity) {
            Ok(child_of) => entity = child_of.parent(),
            Err(_) => return,
        }
    }
}

fn interact(
    input: Res<PlayerInput>,
    focused: Res<Focused>,
    interactables: Query<&Interactable>,
    panels: Query<&DoorPanel>,
    mut doors: Query<&mut Door>,
    loop_state: Res<LoopState>,
    mut story: MessageWriter<StoryEvent>,
    mut commands: Commands,
    prologue: Option<ResMut<crate::prologue::Prologue>>,
    mut inventory: ResMut<Inventory>,
    mut arsenal: ResMut<crate::combat::Arsenal>,
    mut sliding: Query<&mut SlidingDoor>,
) {
    if !input.interact {
        return;
    }
    let Some(entity) = focused.entity else {
        return;
    };
    let Ok(interactable) = interactables.get(entity) else {
        return;
    };
    match interactable.kind {
        InteractKind::FakeDoor => {
            story.write(StoryEvent(Beat::FakeDoor));
        }
        InteractKind::FrontDoor => {
            story.write(StoryEvent(Beat::FrontDoor));
        }
        InteractKind::Television => {
            story.write(StoryEvent(Beat::Television));
        }
        InteractKind::SevenLocks => {
            story.write(StoryEvent(Beat::SevenLocks));
        }
        InteractKind::ScaleModel => {
            story.write(StoryEvent(Beat::ScaleModel));
        }
        InteractKind::Note(beat) => {
            story.write(StoryEvent(beat));
        }
        InteractKind::Metronome => {
            if let Some(mut prologue) = prologue {
                if prologue.metronome_running() {
                    prologue.stop_metronome();
                    story.write(StoryEvent(Beat::StopMetronome));
                }
            }
        }
        InteractKind::Key => {
            inventory.key = true;
            story.write(StoryEvent(Beat::KeyFound));
            commands.entity(entity).despawn();
        }
        InteractKind::Weapon(weapon) => {
            arsenal.give(weapon);
            story.write(StoryEvent(match weapon {
                crate::combat::Weapon::Revolver => Beat::RevolverFound,
                _ => Beat::ClubFound,
            }));
            commands.entity(entity).despawn();
        }
        InteractKind::Ammo(rounds) => {
            arsenal.reserve += rounds;
            story.write(StoryEvent(Beat::AmmoFound));
            commands.entity(entity).despawn();
        }
        InteractKind::GardenDoor => {
            let Ok(mut door) = sliding.get_mut(entity) else { return };
            if !inventory.key {
                story.write(StoryEvent(Beat::GardenLocked));
            } else if door.target < 0.5 {
                door.target = 1.0;
                story.write(StoryEvent(Beat::GardenOpened));
            } else {
                door.target = 0.0;
            }
        }
        InteractKind::RealDoor => {
            let Ok(panel) = panels.get(entity) else { return };
            let Ok(mut door) = doors.get_mut(panel.0) else { return };
            match door.kind {
                DoorKind::Entrance if door.locked => {
                    story.write(StoryEvent(Beat::EntranceLocked));
                }
                // La puerta real parece una más hasta que la Lente la revela.
                DoorKind::True if !loop_state.escaped => {
                    story.write(StoryEvent(Beat::FakeDoor));
                }
                _ => {
                    door.target = if door.is_open() { 0.0 } else { OPEN_ANGLE };
                    door.speed = 1.6;
                }
            }
        }
    }
}

/// Al adentrarse en el pasillo, la puerta de entrada se cierra de golpe.
fn seal_entrance(
    players: Query<&Transform, With<Player>>,
    mut doors: Query<&mut Door>,
    mut loop_state: ResMut<LoopState>,
    mut story: MessageWriter<StoryEvent>,
) {
    if loop_state.sealed {
        return;
    }
    let Ok(tf) = players.single() else { return };
    let p = tf.translation;
    if in_corridor(p) && p.z < 0.4 && p.x.abs() > 1.6 {
        for mut door in &mut doors {
            if door.kind == DoorKind::Entrance {
                door.target = 0.0;
                door.speed = 9.0;
                door.locked = true;
            }
        }
        loop_state.sealed = true;
        story.write(StoryEvent(Beat::DoorSlam));
    }
}

/// Con la Lente, a partir de la 2.ª vuelta, la puerta real brilla y se puede abrir.
fn reveal_true_door(
    lucidity: Res<Lucidity>,
    mut loop_state: ResMut<LoopState>,
    doors: Query<(Entity, &Door)>,
    children: Query<&Children>,
    frames: Query<&MeshMaterial3d<StandardMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    cameras: Query<&GlobalTransform, With<MainCamera>>,
    mut glow: Local<f32>,
    mut material: Local<Option<Handle<StandardMaterial>>>,
    time: Res<Time>,
    mut story: MessageWriter<StoryEvent>,
    mut commands: Commands,
) {
    let Some((door_entity, _)) = doors.iter().find(|(_, d)| d.kind == DoorKind::True) else {
        return;
    };
    let Ok(cam) = cameras.single() else { return };
    let to_door = Vec3::new(TRUE_DOOR_X, 1.0, -1.25) - cam.translation();
    let looking = cam.forward().dot(to_door.normalize_or_zero()) > 0.75 && to_door.length() < 14.0;

    let revealing = lucidity.focusing && loop_state.loops >= 2;
    if revealing && looking && !loop_state.escaped {
        loop_state.escaped = true;
        story.write(StoryEvent(Beat::TrueDoorRevealed));
    }

    // Material propio para la hoja de la puerta real (las demás no cambian).
    if material.is_none() {
        let Ok(kids) = children.get(door_entity) else { return };
        let Some(panel) = kids.iter().next() else { return };
        let Ok(mat) = frames.get(panel) else { return };
        let Some(base) = materials.get(&mat.0).cloned() else { return };
        let handle = materials.add(base);
        commands.entity(panel).insert(MeshMaterial3d(handle.clone()));
        *material = Some(handle);
        return;
    }
    let target = if revealing { 1.0 } else if loop_state.escaped { 0.25 } else { 0.0 };
    *glow = glow.lerp(target, 1.0 - (-3.0 * time.delta_secs()).exp());
    if let Some(handle) = material.as_ref() {
        if let Some(mut mat) = materials.get_mut(handle) {
            mat.emissive = LinearRgba::rgb(1.1, 0.6, 0.22) * *glow;
        }
    }
}

/// Al entrar en el salón, el punto de control pasa a estar allí.
fn enter_room(
    players: Query<&Transform, With<Player>>,
    mut checkpoint: ResMut<Checkpoint>,
    mut done: Local<bool>,
    mut story: MessageWriter<StoryEvent>,
) {
    if *done {
        return;
    }
    let Ok(tf) = players.single() else { return };
    if tf.translation.z < -2.2 && tf.translation.x > -4.0 && tf.translation.x < 12.0 {
        *done = true;
        checkpoint.0 = ROOM_SPAWN;
        story.write(StoryEvent(Beat::EnterRoom));
    }
}

fn animate_doors(
    time: Res<Time>,
    mut doors: Query<(&mut Door, &mut Transform, &Children)>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    for (mut door, mut tf, kids) in &mut doors {
        if (door.angle - door.target).abs() < 1e-4 {
            continue;
        }
        let step = door.speed * dt;
        door.angle += (door.target - door.angle).clamp(-step, step);
        tf.rotation = Quat::from_rotation_y(door.base_yaw + door.angle);
        // Abierta: sin colisión. Cerrada: bloquea el paso.
        for kid in kids.iter() {
            if door.is_open() {
                commands.entity(kid).insert(ColliderDisabled);
            } else {
                commands.entity(kid).remove::<ColliderDisabled>();
            }
        }
    }
}

fn animate_sliding_doors(
    time: Res<Time>,
    mut doors: Query<(Entity, &mut SlidingDoor, &mut Transform, &mut Interactable)>,
    mut commands: Commands,
) {
    for (entity, mut door, mut tf, mut interactable) in &mut doors {
        if (door.open - door.target).abs() < 1e-4 {
            continue;
        }
        let step = 1.1 * time.delta_secs();
        door.open += (door.target - door.open).clamp(-step, step);
        let k = door.open * door.open * (3.0 - 2.0 * door.open);
        tf.translation = door.closed + door.slide * k;
        interactable.prompt = if door.target > 0.5 { "Cerrar" } else { "Abrir" };
        if door.open > 0.6 {
            commands.entity(entity).insert(ColliderDisabled);
        } else {
            commands.entity(entity).remove::<ColliderDisabled>();
        }
    }
}

/// Momentos del guion al entrar en el dormitorio y en la cocina.
fn enter_side_rooms(players: Query<&Transform, With<Player>>, mut story: MessageWriter<StoryEvent>) {
    let Ok(tf) = players.single() else { return };
    let p = Vec2::new(tf.translation.x, tf.translation.z);
    let inside = |min: Vec2, max: Vec2| p.x > min.x && p.x < max.x && p.y > min.y && p.y < max.y;
    if inside(crate::level::BEDROOM_MIN, crate::level::BEDROOM_MAX) {
        story.write(StoryEvent(Beat::EnterBedroom));
    }
    if inside(crate::level::KITCHEN_MIN, crate::level::KITCHEN_MAX) {
        story.write(StoryEvent(Beat::EnterKitchen));
    }
}
