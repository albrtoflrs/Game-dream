//! Construcción del escenario en "caja gris".
//!
//! Plano (vista desde arriba; -Z es el norte):
//!
//! ```text
//!            piscina y césped (exterior)
//!   ┌──────────── cristalera ────────────┐  z = -17
//!   │        SALÓN (doble altura)        │
//!   │   sofás · mesa · lámpara · tele    │
//!   └────────────[puerta real]───────────┘  z = -1.25
//!  ═══ PASILLO INFINITO (se repite cada 12 m) ═══  z ∈ [-1.25, 1.25]
//!            ┌──[entrada]──┐                z = 1.25
//!            │  RECIBIDOR  │
//!            └──[principal]┘                z = 9.25
//! ```
//!
//! Todo está pensado para sustituir las cajas por modelos glTF más adelante.

use std::f32::consts::{FRAC_PI_2, PI};

use avian3d::prelude::*;
use bevy::{
    asset::RenderAssetUsages,
    light::{FogVolume, NotShadowCaster, VolumetricLight},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::{
    surfaces::{self, Surface},
    Quality,
    corridor::{LoopLight, LoopPortrait, LoopSurpriseDoor},
    interaction::{Door, DoorKind, Interactable, InteractKind},
    lucidity::{Flicker, Refuge},
    story::Beat,
    combat::{Health, Model as WeaponModel, Weapon, WeaponAssets},
    residents::{GUEST_HEALTH, Kind, Resident, STATUE_HEALTH},
};

// ---------------------------------------------------------------------------
// Medidas del plano (metros)
// ---------------------------------------------------------------------------

/// Mitad del ancho del pasillo (eje Z).
pub const CORRIDOR_HALF_WIDTH: f32 = 1.25;
pub const CORRIDOR_HEIGHT: f32 = 2.8;
/// El pasillo se repite cada `CORRIDOR_PERIOD` metros.
pub const CORRIDOR_PERIOD: f32 = 12.0;
/// Longitud total construida a cada lado (cubre lo que alcanza a ver la cámara).
pub const CORRIDOR_EXTENT: f32 = 54.0;
/// Separación entre puertas.
pub const DOOR_SPACING: f32 = 4.0;
/// Posición X de la puerta de entrada (pared sur) y de la puerta real (pared norte).
pub const ENTRANCE_DOOR_X: f32 = 0.0;
pub const TRUE_DOOR_X: f32 = 4.0;

pub const HALL_MIN: Vec2 = Vec2::new(-4.0, CORRIDOR_HALF_WIDTH);
pub const HALL_MAX: Vec2 = Vec2::new(4.0, 9.25);
pub const HALL_HEIGHT: f32 = 3.2;

pub const ROOM_MIN: Vec2 = Vec2::new(-4.0, -17.0);
pub const ROOM_MAX: Vec2 = Vec2::new(12.0, -CORRIDOR_HALF_WIDTH);
pub const ROOM_HEIGHT: f32 = 6.5;

/// Dormitorio de Elías niño (al oeste del salón) y cocina (al este).
pub const BEDROOM_MIN: Vec2 = Vec2::new(-11.0, -10.5);
pub const BEDROOM_MAX: Vec2 = Vec2::new(-4.2, -2.5);
pub const KITCHEN_MIN: Vec2 = Vec2::new(12.2, -14.5);
pub const KITCHEN_MAX: Vec2 = Vec2::new(19.5, -7.0);
/// Huecos de paso (z mínima y máxima) en las paredes oeste y este del salón.
const BEDROOM_DOOR_Z: (f32, f32) = (-6.55, -5.45);
const KITCHEN_DOOR_Z: (f32, f32) = (-11.1, -10.0);
const ROOMS_HEIGHT: f32 = 2.8;

pub const DOOR_WIDTH: f32 = 0.9;
pub const DOOR_HEIGHT: f32 = 2.1;
const WALL: f32 = 0.2;

pub const PLAYER_SPAWN: Vec3 = Vec3::new(0.0, 0.0, 6.6);
/// La consulta de Adrián (prólogo, mundo real), lejos de la casa.
pub const CONSULTA_MIN: Vec2 = Vec2::new(96.0, 95.0);
pub const CONSULTA_MAX: Vec2 = Vec2::new(104.0, 101.0);
pub const CONSULTA_SPAWN: Vec3 = Vec3::new(101.6, 0.0, 100.0);
pub const ROOM_SPAWN: Vec3 = Vec3::new(TRUE_DOOR_X, 0.0, -3.0);

/// El jardín (entre la cristalera del salón y el seto del fondo).
pub const GARDEN_MIN: Vec2 = Vec2::new(-10.0, -44.0);
pub const GARDEN_MAX: Vec2 = Vec2::new(18.0, -17.1);
/// El vaso de la piscina.
pub const POOL_MIN: Vec2 = Vec2::new(-1.0, -32.0);
pub const POOL_MAX: Vec2 = Vec2::new(9.0, -21.0);
/// Hueco de la cristalera corredera (x).
const GARDEN_DOOR_X: (f32, f32) = (6.2, 7.8);

// ---------------------------------------------------------------------------

pub struct LevelPlugin;

impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, build_level);
    }
}

/// Materiales del escenario: paleta limpia de finales de los 90.
pub struct Palette {
    pub wall: Handle<StandardMaterial>,
    pub ceiling: Handle<StandardMaterial>,
    pub carpet: Handle<StandardMaterial>,
    dark_wood: Handle<StandardMaterial>,
    soft_blue: Handle<StandardMaterial>,
    pub oak: Handle<StandardMaterial>,
    pub concrete: Handle<StandardMaterial>,
    pub door: Handle<StandardMaterial>,
    pub trim: Handle<StandardMaterial>,
    pub chrome: Handle<StandardMaterial>,
    pub black_steel: Handle<StandardMaterial>,
    pub glass: Handle<StandardMaterial>,
    pub ceramic: Handle<StandardMaterial>,
    pub lamp_warm: Handle<StandardMaterial>,
    pub lamp_cold: Handle<StandardMaterial>,
    pub photo: Handle<StandardMaterial>,
    pub water: Handle<StandardMaterial>,
    pub pool_tile: Handle<StandardMaterial>,
    pub lawn: Handle<StandardMaterial>,
    pub hedge: Handle<StandardMaterial>,
}

impl Palette {
    fn new(materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) -> Self {
        let mut mat = |color: Color, roughness: f32| {
            materials.add(StandardMaterial {
                base_color: color,
                perceptual_roughness: roughness,
                ..default()
            })
        };
        let wall = mat(Color::srgb(0.87, 0.86, 0.82), 0.9);
        let ceiling = mat(Color::srgb(0.88, 0.88, 0.85), 0.95);
        let door = mat(Color::srgb(0.92, 0.91, 0.88), 0.5);
        let trim = mat(Color::srgb(0.90, 0.89, 0.86), 0.6);
        let ceramic = mat(Color::srgb(0.93, 0.93, 0.92), 0.25);
        let lawn = mat(Color::srgb(0.05, 0.08, 0.04), 1.0);
        let hedge = mat(Color::srgb(0.025, 0.05, 0.03), 0.95);

        let wood = Surface::Oak.texture(images);
        let weave = Surface::Carpet.texture(images);
        let oak = materials.add(surfaces::finish(Color::srgb(0.50, 0.40, 0.29), 0.45, &wood));
        let dark_wood = materials.add(surfaces::finish(Color::srgb(0.24, 0.17, 0.12), 0.4, &wood));
        let carpet = materials.add(surfaces::finish(Color::srgb(0.64, 0.6, 0.52), 1.0, &weave));
        let soft_blue = materials.add(surfaces::finish(Color::srgb(0.55, 0.62, 0.72), 1.0, &weave));
        let concrete = materials.add(surfaces::finish(
            Color::srgb(0.66, 0.64, 0.6), 0.28, &Surface::Concrete.texture(images),
        ));
        let pool_tile = materials.add(surfaces::finish(
            Color::srgb(0.88, 0.9, 0.9), 0.3, &Surface::Tile.texture(images),
        ));

        let chrome = materials.add(StandardMaterial {
            base_color: Color::srgb(0.85, 0.85, 0.86),
            metallic: 1.0,
            perceptual_roughness: 0.18,
            ..default()
        });
        let black_steel = materials.add(StandardMaterial {
            base_color: Color::srgb(0.05, 0.05, 0.055),
            metallic: 0.9,
            perceptual_roughness: 0.35,
            ..default()
        });
        let glass = materials.add(StandardMaterial {
            base_color: Color::srgba(0.04, 0.06, 0.07, 0.22),
            perceptual_roughness: 0.04,
            reflectance: 0.6,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
        let lamp_warm = materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.86, 0.66),
            emissive: LinearRgba::rgb(9.0, 5.6, 2.6),
            ..default()
        });
        let lamp_cold = materials.add(StandardMaterial {
            base_color: Color::srgb(0.9, 0.95, 1.0),
            emissive: LinearRgba::rgb(5.0, 5.6, 6.5),
            ..default()
        });
        let water = materials.add(StandardMaterial {
            base_color: Color::srgba(0.1, 0.6, 0.65, 0.6),
            emissive: LinearRgba::rgb(0.05, 0.9, 1.05),
            perceptual_roughness: 0.03,
            reflectance: 0.5,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
        let photo = materials.add(StandardMaterial {
            base_color_texture: Some(images.add(family_photo())),
            perceptual_roughness: 0.3,
            ..default()
        });

        Self {
            wall,
            ceiling,
            carpet,
            oak,
            dark_wood,
            soft_blue,
            concrete,
            door,
            trim,
            chrome,
            black_steel,
            glass,
            ceramic,
            lamp_warm,
            lamp_cold,
            photo,
            water,
            pool_tile,
            lawn,
            hedge,
        }
    }
}

/// Ayudante para crear piezas del escenario.
struct Builder<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    meshes: &'a mut Assets<Mesh>,
    assets: &'a AssetServer,
    weapons: &'a WeaponAssets,
    knob: Handle<Mesh>,
    disc: Handle<Mesh>,
    boxes: std::collections::HashMap<[u32; 3], Handle<Mesh>>,
}

impl Builder<'_, '_, '_> {
    /// Arma o caja de balas que se recoge.
    fn pickup(&mut self, model: WeaponModel, kind: InteractKind, prompt: &'static str, transform: Transform, size: Vec3) -> Entity {
        let e = crate::combat::spawn_model(self.commands, self.weapons, model, transform);
        let collider = self
            .commands
            .spawn((Transform::from_translation(Vec3::Y * size.y * 0.5), Collider::cuboid(size.x, size.y, size.z)))
            .id();
        self.commands.entity(e).add_child(collider);
        self.commands.entity(e).insert((
            RigidBody::Static,
            Interactable { kind, prompt },
            crate::interaction::Pickup,
        ));
        e
    }

    /// Solo colisión (para muebles cuyo aspecto lo da un modelo 3D).
    fn collider(&mut self, min: Vec3, max: Vec3) -> Entity {
        let size = max - min;
        self.commands
            .spawn((
                Transform::from_translation((min + max) * 0.5),
                RigidBody::Static,
                Collider::cuboid(size.x, size.y, size.z),
            ))
            .id()
    }

    /// Modelo 3D de `assets/modelos/props`. `yaw`: hacia dónde mira (los modelos miran a -Z).
    fn model(&mut self, name: &str, pos: Vec3, yaw: f32, scale: f32) -> Entity {
        crate::props::spawn(
            self.commands,
            self.assets,
            name,
            Transform::from_translation(pos)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
            crate::props::Prop::default(),
        )
    }

    /// Caja sólida (visual + colisión) definida por sus esquinas mínima y máxima.
    fn solid(&mut self, min: Vec3, max: Vec3, material: &Handle<StandardMaterial>) -> Entity {
        let size = max - min;
        let center = (min + max) * 0.5;
        self.commands
            .spawn((
                Mesh3d(self.meshes.add(surfaces::block(center, size))),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(center),
                RigidBody::Static,
                Collider::cuboid(size.x, size.y, size.z),
            ))
            .id()
    }

    /// Caja solo visual (sin colisión).
    fn prop(&mut self, center: Vec3, size: Vec3, material: &Handle<StandardMaterial>) -> Entity {
        self.commands
            .spawn((
                Mesh3d(self.meshes.add(Cuboid::from_size(size))),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(center),
            ))
            .id()
    }

    // Una malla por tamaño, sin escalar el transform de los colisionadores.
    fn panel(&mut self, size: Vec3, mat: &Handle<StandardMaterial>, tf: Transform) -> Entity {
        let mesh = self.boxes.entry(size.to_array().map(f32::to_bits))
            .or_insert_with(|| self.meshes.add(Cuboid::from_size(size)));
        self.commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), tf)).id()
    }

    fn shared(&mut self, mesh: Handle<Mesh>, mat: &Handle<StandardMaterial>, tf: Transform) -> Entity {
        self.commands.spawn((Mesh3d(mesh), MeshMaterial3d(mat.clone()), tf)).id()
    }

    fn mesh(&mut self, mesh: impl Into<Mesh>, material: &Handle<StandardMaterial>, transform: Transform) -> Entity {
        self.commands
            .spawn((
                Mesh3d(self.meshes.add(mesh.into())),
                MeshMaterial3d(material.clone()),
                transform,
            ))
            .id()
    }
}

fn build_level(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    quality: Res<Quality>,
    assets: Res<AssetServer>,
    weapons: Res<WeaponAssets>,
) {
    let p = Palette::new(&mut materials, &mut images);
    let mut b = Builder {
        commands: &mut commands,
        knob: meshes.add(Sphere::new(0.035).mesh().ico(2).unwrap()),
        disc: meshes.add(Cylinder::new(0.11, 0.02)),
        boxes: default(),
        meshes: &mut meshes,
        assets: &assets,
        weapons: &weapons,
    };
    let shadows = *quality == Quality::High;

    build_hall(&mut b, &p, shadows);
    build_corridor(&mut b, &p, shadows);
    build_living_room(&mut b, &p, shadows);
    build_bedroom(&mut b, &p, &mut materials, &mut images, shadows);
    build_kitchen(&mut b, &p, &mut materials, &mut images, shadows);
    build_exterior(&mut b, &p);
    build_consulta(&mut b, &p, &mut materials, &mut images, shadows);

    // Volumen de niebla para los rayos de luz (solo en calidad alta).
    if *quality == Quality::High {
        b.commands.spawn((
            FogVolume {
                density_factor: 0.05,
                ..default()
            },
            Transform::from_xyz(4.0, 3.0, -9.0).with_scale(Vec3::new(24.0, 8.0, 22.0)),
        ));
    }
}

// ---------------------------------------------------------------------------
// Recibidor
// ---------------------------------------------------------------------------

fn build_hall(b: &mut Builder, p: &Palette, shadows: bool) {
    let (min, max, h) = (HALL_MIN, HALL_MAX, HALL_HEIGHT);

    // Suelo de roble y techo.
    b.solid(Vec3::new(min.x, -0.1, min.y), Vec3::new(max.x, 0.0, max.y), &p.oak);
    b.solid(Vec3::new(min.x, h, min.y), Vec3::new(max.x, h + 0.1, max.y), &p.ceiling);
    // Paredes este y oeste.
    b.solid(Vec3::new(min.x - WALL, 0.0, min.y), Vec3::new(min.x, h, max.y), &p.wall);
    b.solid(Vec3::new(max.x, 0.0, min.y), Vec3::new(max.x + WALL, h, max.y), &p.wall);
    // Pared sur con la puerta principal (cerrada).
    b.solid(Vec3::new(min.x, 0.0, max.y), Vec3::new(max.x, h, max.y + WALL), &p.wall);
    let front = door_visual(b, p, Vec3::new(0.0, 0.0, max.y - 0.02), PI, 1.1, 2.3);
    b.commands.entity(front).insert(Interactable {
        kind: InteractKind::FrontDoor,
        prompt: "Abrir",
    });

    // Franja de pared sobre el pasillo (el recibidor es más alto).
    b.solid(
        Vec3::new(min.x, CORRIDOR_HEIGHT, min.y),
        Vec3::new(max.x, h, min.y + WALL),
        &p.wall,
    );

    // Consola con tres objetos idénticos perfectamente alineados.
    b.solid(Vec3::new(min.x, 0.0, 3.6), Vec3::new(min.x + 0.4, 0.82, 6.4), &p.trim);
    for i in 0..3 {
        let z = 4.3 + i as f32 * 0.7;
        b.mesh(
            Cylinder::new(0.07, 0.28),
            &p.ceramic,
            Transform::from_xyz(min.x + 0.2, 0.96, z),
        );
    }
    // Lámpara de mesa cálida: refugio.
    lamp_with_shade(b, p, Vec3::new(min.x + 0.2, 0.82, 3.85), 0.45, 0.16, 1100.0, 2.4, shadows);

    // Una llave con etiqueta sobre la consola, colocada con precisión.
    let key = crate::props::spawn(
        b.commands,
        b.assets,
        "llave_etiqueta",
        Transform::from_xyz(min.x + 0.22, 0.825, 6.1)
            .with_rotation(Quat::from_rotation_y(FRAC_PI_2))
            .with_scale(Vec3::splat(1.6)),
        crate::props::Prop::default(),
    );
    b.commands.entity(key).insert((
        RigidBody::Static,
        Collider::cuboid(0.12, 0.08, 0.2),
        Interactable {
            kind: InteractKind::Key,
            prompt: "Coger",
        },
        crate::interaction::Pickup,
    ));

    // El palo de golf del padre, apoyado en la pared junto a la puerta, en vertical perfecto.
    b.pickup(
        WeaponModel::Club,
        InteractKind::Weapon(Weapon::Club),
        "Coger el palo de golf",
        Transform::from_xyz(max.x - 0.12, 1.07, 8.4).with_rotation(Quat::from_rotation_x(PI) * Quat::from_rotation_z(0.06)),
        Vec3::new(0.25, 0.25, 0.25),
    );
    // Retrato familiar grande en la pared este.
    portrait(b, p, Vec3::new(max.x - 0.03, 1.65, 5.2), -FRAC_PI_2, 1.4);

    // Lámpara de techo fría y tenue.
    downlight(b, p, Vec3::new(0.0, h, 6.0), 3200.0, shadows);
}

// ---------------------------------------------------------------------------
// Pasillo infinito
// ---------------------------------------------------------------------------

fn build_corridor(b: &mut Builder, p: &Palette, shadows: bool) {
    let (w, h, e) = (CORRIDOR_HALF_WIDTH, CORRIDOR_HEIGHT, CORRIDOR_EXTENT);
    let half_door = DOOR_WIDTH * 0.5;

    // Suelo de moqueta y techo: piezas largas.
    b.solid(Vec3::new(-e, -0.1, -w), Vec3::new(e, 0.0, w), &p.carpet);
    b.solid(Vec3::new(-e, h, -w), Vec3::new(e, h + 0.1, w), &p.ceiling);

    // Pared sur, con el hueco de la entrada desde el recibidor.
    let gap = ENTRANCE_DOOR_X;
    b.solid(Vec3::new(-e, 0.0, w), Vec3::new(gap - half_door, h, w + WALL), &p.wall);
    b.solid(Vec3::new(gap + half_door, 0.0, w), Vec3::new(e, h, w + WALL), &p.wall);
    b.solid(Vec3::new(gap - half_door, DOOR_HEIGHT, w), Vec3::new(gap + half_door, h, w + WALL), &p.wall);

    // Pared norte, con el hueco de la puerta real hacia el salón.
    let gap = TRUE_DOOR_X;
    b.solid(Vec3::new(-e, 0.0, -w - WALL), Vec3::new(gap - half_door, h, -w), &p.wall);
    b.solid(Vec3::new(gap + half_door, 0.0, -w - WALL), Vec3::new(e, h, -w), &p.wall);
    b.solid(Vec3::new(gap - half_door, DOOR_HEIGHT, -w - WALL), Vec3::new(gap + half_door, h, -w), &p.wall);

    // Rodapiés: refuerzan las líneas de fuga.
    b.prop(Vec3::new(0.0, 0.05, w - 0.01), Vec3::new(2.0 * e, 0.1, 0.02), &p.trim);
    b.prop(Vec3::new(0.0, 0.05, -w + 0.01), Vec3::new(2.0 * e, 0.1, 0.02), &p.trim);

    // Elementos que se repiten: puertas cada 4 m en ambas paredes, retratos
    // entre puertas y una luz empotrada sobre cada retrato.
    let steps = (e / DOOR_SPACING) as i32;
    for i in -steps..=steps {
        let x = i as f32 * DOOR_SPACING;

        // Puerta sur.
        let south = Vec3::new(x, 0.0, w - 0.02);
        if (x - ENTRANCE_DOOR_X).abs() < 0.01 {
            let pivot = real_door(b, p, south, PI, DoorKind::Entrance, true);
            b.commands.entity(pivot).insert(Name::new("Puerta de entrada"));
        } else {
            let d = door_visual(b, p, south, PI, DOOR_WIDTH, DOOR_HEIGHT);
            b.commands.entity(d).insert(Interactable {
                kind: InteractKind::FakeDoor,
                prompt: "Abrir",
            });
        }

        // Puerta norte.
        let north = Vec3::new(x, 0.0, -w + 0.02);
        if (x - TRUE_DOOR_X).abs() < 0.01 {
            let pivot = real_door(b, p, north, 0.0, DoorKind::True, false);
            b.commands.entity(pivot).insert(Name::new("Puerta real"));
        } else {
            let d = door_visual(b, p, north, 0.0, DOOR_WIDTH, DOOR_HEIGHT);
            b.commands.entity(d).insert(Interactable {
                kind: InteractKind::FakeDoor,
                prompt: "Abrir",
            });
        }

        // Retratos entre puertas (en la pared sur algunos se convierten en
        // una puerta "que no estaba" a partir del tercer bucle).
        let px = x + DOOR_SPACING * 0.5;
        if px > e {
            continue;
        }
        let surprise = on_period(px, -2.0);
        let south_portrait = portrait(b, p, Vec3::new(px, 1.6, w - 0.03), PI, 0.55);
        b.commands.entity(south_portrait).insert(LoopPortrait { side: 1.0 });
        if surprise {
            b.commands.entity(south_portrait).insert(LoopSurpriseDoor { show: false });
            let extra = b
                .commands
                .spawn((
                    Transform::from_xyz(px, 0.0, w - 0.02).with_rotation(Quat::from_rotation_y(PI)),
                    LoopSurpriseDoor { show: true },
                    Visibility::Hidden,
                ))
                .id();
            let model = crate::props::spawn(
                b.commands,
                b.assets,
                "puerta_siete_cerraduras",
                Transform::from_rotation(Quat::from_rotation_y(PI)),
                crate::props::Prop::default(),
            );
            let panel = b
                .commands
                .spawn((
                    Transform::from_xyz(0.0, 1.05, 0.0),
                    RigidBody::Static,
                    Collider::cuboid(1.0, 2.1, 0.06),
                    Interactable {
                        kind: InteractKind::SevenLocks,
                        prompt: "Abrir",
                    },
                ))
                .id();
            b.commands.entity(extra).add_children(&[model, panel]);
        }
        let north_portrait = portrait(b, p, Vec3::new(px, 1.6, -w + 0.03), 0.0, 0.55);
        b.commands.entity(north_portrait).insert(LoopPortrait { side: -1.0 });

        // Luz empotrada. Sombras solo cerca del centro (rendimiento).
        let light = downlight(b, p, Vec3::new(px, h, 0.0), 4200.0, shadows && px.abs() <= 20.0);
        let goes_dark = on_period(px, 2.0);
        b.commands.entity(light).insert(LoopLight { goes_dark });
    }
}

// ---------------------------------------------------------------------------
// Salón de doble altura
// ---------------------------------------------------------------------------

fn build_living_room(b: &mut Builder, p: &Palette, shadows: bool) {
    let (min, max, h) = (ROOM_MIN, ROOM_MAX, ROOM_HEIGHT);
    let cx = (min.x + max.x) * 0.5;

    // Suelo de hormigón pulido y techo.
    b.solid(Vec3::new(min.x, -0.1, min.y), Vec3::new(max.x, 0.0, max.y - WALL), &p.concrete);
    b.solid(Vec3::new(min.x, h, min.y), Vec3::new(max.x, h + 0.1, max.y - WALL), &p.ceiling);
    // Paredes oeste y este, con un paso al dormitorio (oeste) y otro a la cocina (este).
    wall_with_gap_z(b, p, min.x - WALL, min.x, min.y, max.y, BEDROOM_DOOR_Z, h);
    wall_with_gap_z(b, p, max.x, max.x + WALL, min.y, max.y, KITCHEN_DOOR_Z, h);
    // Pared sur por encima del pasillo (doble altura).
    b.solid(
        Vec3::new(min.x, CORRIDOR_HEIGHT, max.y - WALL),
        Vec3::new(max.x, h, max.y),
        &p.wall,
    );

    // Cristalera norte con montantes de acero negro y una hoja corredera al jardín.
    let (gx0, gx1) = GARDEN_DOOR_X;
    for (x0, x1) in [(min.x, gx0), (gx1, max.x)] {
        let glass = b.solid(Vec3::new(x0, 0.0, min.y - 0.04), Vec3::new(x1, h, min.y), &p.glass);
        b.commands.entity(glass).insert(NotShadowCaster);
    }
    b.solid(Vec3::new(gx0, 2.3, min.y - 0.04), Vec3::new(gx1, h, min.y), &p.glass);
    let closed = Vec3::new((gx0 + gx1) * 0.5, 1.15, min.y - 0.1);
    let slider = b.solid(Vec3::new(gx0, 0.0, min.y - 0.12), Vec3::new(gx1, 2.3, min.y - 0.08), &p.glass);
    b.commands.entity(slider).insert((
        NotShadowCaster,
        Interactable {
            kind: InteractKind::GardenDoor,
            prompt: "Abrir",
        },
        crate::interaction::SlidingDoor {
            closed,
            slide: Vec3::new(gx1 - gx0 - 0.1, 0.0, 0.0),
            open: 0.0,
            target: 0.0,
        },
    ));
    // Marco de la hoja y tirador.
    for x in [gx0, gx1] {
        b.prop(Vec3::new(x, 1.15, min.y - 0.1), Vec3::new(0.05, 2.3, 0.06), &p.black_steel);
    }
    b.prop(Vec3::new((gx0 + gx1) * 0.5, 2.3, min.y - 0.06), Vec3::new(gx1 - gx0, 0.05, 0.1), &p.black_steel);
    // Terraza: un escalón intermedio entre el salón y el césped.
    b.solid(Vec3::new(min.x, -0.15, min.y - 1.6), Vec3::new(max.x, -0.075, min.y - 0.04), &p.pool_tile);
    let mut x = min.x;
    while x <= max.x + 0.01 {
        b.prop(Vec3::new(x, h * 0.5, min.y + 0.03), Vec3::new(0.08, h, 0.1), &p.black_steel);
        x += 4.0;
    }
    b.prop(Vec3::new(cx, 0.04, min.y + 0.03), Vec3::new(max.x - min.x, 0.08, 0.1), &p.black_steel);

    // Altillo a lo largo de la pared sur, con barandilla.
    b.solid(Vec3::new(min.x, 3.1, max.y - 1.8), Vec3::new(max.x, 3.3, max.y - WALL), &p.wall);
    b.prop(Vec3::new(cx, 4.25, max.y - 1.82), Vec3::new(max.x - min.x, 0.04, 0.04), &p.black_steel);
    let mut x = min.x + 0.5;
    while x < max.x {
        b.prop(Vec3::new(x, 3.77, max.y - 1.82), Vec3::new(0.02, 0.95, 0.02), &p.black_steel);
        x += 0.5;
    }

    // Dos sofás de piel beige enfrentados y una mesa baja de cristal con tres jarrones.
    let sofa_x = TRUE_DOOR_X;
    for (z, yaw) in [(-6.6, 0.0f32), (-11.4, PI)] {
        b.model("sofa_salon", Vec3::new(sofa_x, 0.0, z), yaw, 1.0);
        b.collider(Vec3::new(sofa_x - 1.15, 0.0, z - 0.46), Vec3::new(sofa_x + 1.15, 0.75, z + 0.46));
    }
    b.model("mesa_centro_cristal", Vec3::new(sofa_x, 0.0, -9.0), 0.0, 1.0);
    // Una caja de balas sobre la mesa de cristal, en el centro exacto.
    b.pickup(
        WeaponModel::Ammo,
        InteractKind::Ammo(6),
        "Coger las balas",
        Transform::from_xyz(sofa_x, 0.46, -9.0).with_rotation(Quat::from_rotation_y(0.0)),
        Vec3::new(0.2, 0.12, 0.15),
    );
    b.collider(Vec3::new(sofa_x - 0.65, 0.0, -9.35), Vec3::new(sofa_x + 0.65, 0.45, -8.65));

    // Lámpara de pie cálida: el refugio del salón.
    let lamp_pos = Vec3::new(min.x + 1.0, 0.0, max.y - 2.6);
    b.model("lampara_pie", lamp_pos, 0.0, 1.0);
    lamp_light(b, lamp_pos + Vec3::Y * 1.45, 2200.0, 3.0, shadows);

    // Tele de tubo sobre su mueble, contra la pared este, mirando al salón.
    let tv = Vec3::new(max.x - 0.4, 0.0, -4.2);
    crate::props::spawn(
        b.commands,
        b.assets,
        "tele_crt_mueble",
        Transform::from_translation(tv).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
        crate::props::Prop {
            tv: true,
            ..default()
        },
    );
    let tv_body = b.collider(Vec3::new(max.x - 0.75, 0.0, -5.0), Vec3::new(max.x, 0.96, -3.4));
    b.commands.entity(tv_body).insert(Interactable {
        kind: InteractKind::Television,
        prompt: "Encender",
    });
    b.commands.spawn((
        PointLight {
            color: Color::srgb(0.6, 0.75, 1.0),
            intensity: 260.0,
            range: 6.0,
            radius: 0.2,
            ..default()
        },
        Transform::from_translation(tv + Vec3::new(-1.0, 0.75, 0.0)),
        Flicker::new(260.0, 0.25),
    ));

    // La maqueta de la casa sobre un pedestal blanco: la casa dentro de la casa.
    let plinth = Vec3::new(min.x + 1.6, 0.0, -9.0);
    let ped = b.solid(plinth + Vec3::new(-0.3, 0.0, -0.25), plinth + Vec3::new(0.3, 0.95, 0.25), &p.trim);
    b.commands.entity(ped).insert(Interactable {
        kind: InteractKind::ScaleModel,
        prompt: "Mirar",
    });
    b.model("maqueta_casa", plinth + Vec3::Y * 0.95, 0.4, 1.3);

    // Retratos alineados en la pared oeste.
    for i in 0..3 {
        portrait(b, p, Vec3::new(min.x + 0.03, 1.7, -12.0 + i as f32 * 2.0), FRAC_PI_2, 0.7);
    }

    // La escalera imposible: sube junto a la cristalera y termina en el aire.
    b.model("escalera_flotante", Vec3::new(-1.5, 0.0, -15.0), -FRAC_PI_2, 1.0);
    b.collider(Vec3::new(-1.8, 0.0, -15.8), Vec3::new(2.7, 3.5, -15.5));
    let steps = b.collider(Vec3::new(-1.6, 0.0, -15.5), Vec3::new(2.7, 1.0, -14.6));
    b.commands.entity(steps).insert(Interactable {
        kind: InteractKind::Note(Beat::Stairs),
        prompt: "Mirar",
    });

    // Luces empotradas del salón (muy tenues: domina la luz de luna).
    for z in [-5.0, -13.0] {
        downlight(b, p, Vec3::new(cx, h, z), 5200.0, shadows);
    }

    // Los Residentes: maniquíes que solo se mueven cuando no los miras.
    for (k, (pos, yaw)) in [
        (Vec3::new(0.2, 0.0, -13.0), 0.3),
        (Vec3::new(9.5, 0.0, -15.2), -0.4),
        (Vec3::new(10.6, 0.0, -9.0), -FRAC_PI_2),
    ]
    .into_iter()
    .enumerate()
    {
        let assets = b.assets;
        resident(b, assets, pos, yaw, 11 + k as u32 * 7, Kind::Statue);
    }

    // Luz de luna fría entrando por la cristalera.
    b.commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.62, 0.72, 1.0),
            illuminance: 160.0,
            shadow_maps_enabled: shadows,
            ..default()
        },
        Transform::from_xyz(0.0, 10.0, 0.0).looking_to(Vec3::new(0.35, -0.55, 1.0), Vec3::Y),
        VolumetricLight,
    ));
}

// ---------------------------------------------------------------------------
// Exterior: césped y piscina
// ---------------------------------------------------------------------------

fn build_exterior(b: &mut Builder, p: &Palette) {
    // Farolas de sodio en el césped.
    for x in [-7.0, 15.0] {
        b.model("farola", Vec3::new(x, -0.15, -25.0), 0.0, 1.0);
        b.commands.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.62, 0.28),
                intensity: 9000.0,
                range: 20.0,
                radius: 0.2,
                ..default()
            },
            Transform::from_xyz(x, 5.8, -26.25),
        ));
    }
    // Al fondo, la misma casa vista desde fuera, con todas las ventanas encendidas igual.
    b.model("casa_exterior", Vec3::new(4.0, -0.15, -54.0), PI, 1.0);

    // Dejar abierto el vaso. El césped continuo tapaba el agua situada 4 cm más abajo.
    let (pmin, pmax) = (POOL_MIN, POOL_MAX);
    for (x0, z0, x1, z1) in [
        (-60.0, -90.0, 60.0, pmin.y),
        (-60.0, pmax.y, 60.0, ROOM_MIN.y - 0.05),
        (-60.0, pmin.y, pmin.x, pmax.y),
        (pmax.x, pmin.y, 60.0, pmax.y),
    ] {
        b.solid(Vec3::new(x0, -0.25, z0), Vec3::new(x1, -0.15, z1), &p.lawn);
    }
    // Rematar las caras interiores bajo el bordillo.
    for (center, size) in [
        (Vec3::new(4.0, -0.85, pmin.y - 0.05), Vec3::new(10.0, 1.4, 0.1)),
        (Vec3::new(4.0, -0.85, pmax.y + 0.05), Vec3::new(10.0, 1.4, 0.1)),
        (Vec3::new(pmin.x - 0.05, -0.85, -26.5), Vec3::new(0.1, 1.4, 11.0)),
        (Vec3::new(pmax.x + 0.05, -0.85, -26.5), Vec3::new(0.1, 1.4, 11.0)),
    ] {
        b.mesh(surfaces::block(center, size), &p.pool_tile, Transform::from_translation(center));
    }
    // Bordillo de la piscina.
    b.solid(
        Vec3::new(pmin.x - 0.6, -0.15, pmin.y - 0.6),
        Vec3::new(pmax.x + 0.6, -0.05, pmin.y),
        &p.pool_tile,
    );
    b.solid(
        Vec3::new(pmin.x - 0.6, -0.15, pmax.y),
        Vec3::new(pmax.x + 0.6, -0.05, pmax.y + 0.6),
        &p.pool_tile,
    );
    b.solid(
        Vec3::new(pmin.x - 0.6, -0.15, pmin.y),
        Vec3::new(pmin.x, -0.05, pmax.y),
        &p.pool_tile,
    );
    b.solid(
        Vec3::new(pmax.x, -0.15, pmin.y),
        Vec3::new(pmax.x + 0.6, -0.05, pmax.y),
        &p.pool_tile,
    );
    // Vaso de la piscina y agua.
    let bottom = Vec3::new(4.0, -1.6, -26.5);
    b.mesh(
        surfaces::block(bottom, Vec3::new(10.0, 0.1, 11.0)),
        &p.pool_tile,
        Transform::from_translation(bottom),
    );
    let water = b.prop(
        Vec3::new((pmin.x + pmax.x) * 0.5, -0.2, (pmin.y + pmax.y) * 0.5),
        Vec3::new(pmax.x - pmin.x, 0.02, pmax.y - pmin.y),
        &p.water,
    );
    b.commands.entity(water).insert(NotShadowCaster);
    // Luces subacuáticas turquesa.
    for x in [1.5, 6.5] {
        b.commands.spawn((
            PointLight {
                color: Color::srgb(0.25, 0.95, 1.0),
                intensity: 14000.0,
                range: 16.0,
                radius: 0.3,
                ..default()
            },
            Transform::from_xyz(x, -0.9, -26.5),
        ));
    }
    // Tumbonas blancas, a distancias exactamente iguales.
    for i in 0..4 {
        let x = -0.5 + i as f32 * 3.0;
        b.model("tumbona_piscina", Vec3::new(x, -0.05, -19.2), PI, 1.0);
    }
    // No se puede caminar sobre el agua (colisión invisible sobre la piscina).
    b.collider(Vec3::new(pmin.x - 0.6, -0.15, pmin.y - 0.6), Vec3::new(pmax.x + 0.6, 1.2, pmax.y + 0.6));

    // Seto recortado al milímetro que cierra el jardín.
    let (gmin, gmax) = (GARDEN_MIN, GARDEN_MAX);
    let hedge_h = 1.35;
    b.solid(Vec3::new(gmin.x - 0.8, -0.15, gmin.y - 0.8), Vec3::new(gmin.x, hedge_h, gmax.y + 0.1), &p.hedge);
    b.solid(Vec3::new(gmax.x, -0.15, gmin.y - 0.8), Vec3::new(gmax.x + 0.8, hedge_h, gmax.y + 0.1), &p.hedge);
    b.solid(Vec3::new(gmin.x, -0.15, gmin.y - 0.8), Vec3::new(gmax.x, hedge_h, gmin.y), &p.hedge);
    // Entre el seto y la casa (fuera del salón), la fachada cierra el paso.
    b.collider(Vec3::new(gmin.x, -0.15, ROOM_MIN.y - 0.05), Vec3::new(ROOM_MIN.x, 3.0, ROOM_MIN.y + 0.3));
    b.collider(Vec3::new(ROOM_MAX.x, -0.15, ROOM_MIN.y - 0.05), Vec3::new(gmax.x, 3.0, ROOM_MIN.y + 0.3));

    // Una caja de balas sobre el bordillo, al pie de la última tumbona.
    b.pickup(
        WeaponModel::Ammo,
        InteractKind::Ammo(6),
        "Coger las balas",
        Transform::from_xyz(11.3, -0.15, -19.6),
        Vec3::new(0.2, 0.12, 0.15),
    );

    // Los invitados: cinco figuras en fila al otro lado de la piscina, mirando a la casa,
    // a la misma distancia unas de otras.
    for i in 0..5 {
        let pos = Vec3::new(-0.5 + i as f32 * 2.5, -0.15, -34.5);
        let assets = b.assets;
        resident(b, assets, pos, 0.0, 40 + i * 3, Kind::Guest);
    }
}

// ---------------------------------------------------------------------------
// La consulta de Adrián (prólogo)
// ---------------------------------------------------------------------------

fn build_consulta(
    b: &mut Builder,
    p: &Palette,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    shadows: bool,
) {
    let (min, max, h) = (CONSULTA_MIN, CONSULTA_MAX, 3.0);
    // Suelo, techo y paredes (la norte es una cristalera).
    b.solid(Vec3::new(min.x, -0.1, min.y), Vec3::new(max.x, 0.0, max.y), &p.dark_wood);
    b.solid(Vec3::new(min.x, h, min.y), Vec3::new(max.x, h + 0.1, max.y), &p.ceiling);
    b.solid(Vec3::new(min.x - WALL, 0.0, min.y), Vec3::new(min.x, h, max.y), &p.wall);
    b.solid(Vec3::new(max.x, 0.0, min.y), Vec3::new(max.x + WALL, h, max.y), &p.wall);
    b.solid(Vec3::new(min.x - WALL, 0.0, max.y), Vec3::new(max.x + WALL, h, max.y + WALL), &p.wall);
    let glass = b.solid(Vec3::new(min.x, 0.0, min.y - 0.04), Vec3::new(max.x, h, min.y), &p.glass);
    b.commands.entity(glass).insert((
        NotShadowCaster,
        Interactable {
            kind: InteractKind::Note(Beat::Window),
            prompt: "Mirar",
        },
    ));
    let mut x = min.x;
    while x <= max.x + 0.01 {
        b.prop(Vec3::new(x, h * 0.5, min.y + 0.03), Vec3::new(0.06, h, 0.08), &p.black_steel);
        x += 2.0;
    }
    // La ciudad de noche, al otro lado del cristal.
    let city = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(city_night())),
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    b.mesh(
        Rectangle::new(34.0, 13.6),
        &city,
        Transform::from_xyz((min.x + max.x) * 0.5, 3.2, min.y - 9.0),
    );

    // El sillón de hipnosis, en el centro, mirando a la ventana. Elías duerme en él.
    let chair = Vec3::new(98.4, 0.0, 97.6);
    b.model("sillon_hipnosis", chair, 0.0, 1.0);
    let chair_col = b.collider(chair + Vec3::new(-0.5, 0.0, -0.84), chair + Vec3::new(0.5, 1.0, 0.56));
    b.commands.entity(chair_col).insert(Interactable {
        kind: InteractKind::Note(Beat::Patient),
        prompt: "Mirar",
    });
    let elias = b
        .commands
        .spawn((Transform::from_translation(chair + Vec3::new(0.0, 0.0, 0.06)), Visibility::default(), Name::new("Elías")))
        .id();
    let assets = b.assets;
    crate::characters::spawn_model(
        b.commands,
        assets,
        elias,
        crate::characters::Model::Elias,
        crate::characters::Animator::Seated,
        0.0,
    );

    // El escritorio de cristal con el flexo encendido y el metrónomo.
    let desk = Vec3::new(102.3, 0.0, 97.2);
    b.model("escritorio_cristal", desk, 0.0, 1.0);
    b.collider(desk + Vec3::new(-0.75, 0.0, -0.38), desk + Vec3::new(0.75, 0.76, 0.38));
    crate::props::spawn(
        b.commands,
        b.assets,
        "metronomo",
        Transform::from_translation(desk + Vec3::new(-0.6, 0.75, 0.08)).with_rotation(Quat::from_rotation_y(0.5)),
        crate::props::Prop {
            metronome: true,
            ..default()
        },
    );
    let met = b.collider(desk + Vec3::new(-0.72, 0.75, -0.04), desk + Vec3::new(-0.48, 1.0, 0.2));
    b.commands.entity(met).insert(Interactable {
        kind: InteractKind::Metronome,
        prompt: "Detener el metrónomo",
    });
    b.commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.78, 0.5),
            intensity: 900.0,
            range: 7.0,
            radius: 0.08,
            shadow_maps_enabled: shadows,
            ..default()
        },
        Transform::from_translation(desk + Vec3::new(0.55, 1.02, 0.12)),
        Refuge { radius: 2.5 },
        Flicker::new(900.0, 0.0),
    ));

    // Estanterías del suelo al techo: los libros, ordenados por color.
    b.solid(Vec3::new(min.x, 0.0, min.y + 1.0), Vec3::new(min.x + 0.42, 2.6, max.y - 0.6), &p.dark_wood);
    let shelf = b.collider(Vec3::new(min.x, 0.0, min.y + 1.0), Vec3::new(min.x + 0.5, 2.6, max.y - 0.6));
    b.commands.entity(shelf).insert(Interactable {
        kind: InteractKind::Note(Beat::Books),
        prompt: "Mirar",
    });
    let shades: Vec<Handle<StandardMaterial>> = (0..10)
        .map(|k| {
            let t = k as f32 / 9.0;
            materials.add(StandardMaterial {
                base_color: Color::srgb(0.85 - 0.72 * t, 0.8 - 0.68 * t, 0.72 - 0.6 * t),
                perceptual_roughness: 0.7,
                ..default()
            })
        })
        .collect();
    for (row, y) in [0.32f32, 0.92, 1.52, 2.12].into_iter().enumerate() {
        let mut z = min.y + 1.05;
        let mut k = 0usize;
        while z < max.y - 0.7 {
            let width = 0.045 + 0.015 * (((k * 7 + row * 3) % 5) as f32 / 4.0);
            let height = 0.24 + 0.06 * (((k * 3 + row) % 4) as f32 / 3.0);
            let shade = &shades[(((z - min.y - 1.05) / (max.y - min.y - 1.75)) * 9.99) as usize];
            b.prop(Vec3::new(min.x + 0.43 + 0.0, y + height * 0.5, z + width * 0.5), Vec3::new(0.24, height, width), shade);
            z += width + 0.004;
            k += 1;
        }
    }

    // Lámpara de pie de lectura junto a los libros.
    let reading = Vec3::new(min.x + 0.9, 0.0, max.y - 0.5);
    b.model("lampara_pie", reading, 0.0, 1.0);
    lamp_light(b, reading + Vec3::Y * 1.45, 1300.0, 2.2, shadows);

    // La puerta de la consulta.
    let door = door_visual(b, p, Vec3::new(max.x - 1.2, 0.0, max.y - 0.02), PI, DOOR_WIDTH, DOOR_HEIGHT);
    b.commands.entity(door).insert(Interactable {
        kind: InteractKind::Note(Beat::ConsultaDoor),
        prompt: "Abrir",
    });
    // Luz de techo fría y tenue.
    downlight(b, p, Vec3::new(100.0, h, 98.0), 1800.0, shadows);
}

/// La ciudad de noche: edificios oscuros con ventanas encendidas y algún piloto rojo.
fn city_night() -> Image {
    const W: usize = 320;
    const H: usize = 128;
    let mut data = vec![0u8; W * H * 4];
    let hash = |a: usize, b: usize| -> f32 {
        let x = (a as u32).wrapping_mul(374_761_393) ^ (b as u32).wrapping_mul(668_265_263);
        let x = (x ^ (x >> 13)).wrapping_mul(1_274_126_177);
        (x >> 8) as f32 / 16_777_216.0
    };
    for y in 0..H {
        for x in 0..W {
            // Cielo nocturno con resplandor naranja de la ciudad cerca del horizonte.
            let t = y as f32 / H as f32;
            let mut c = [(6.0 + 20.0 * t) as u8, (8.0 + 12.0 * t) as u8, (16.0 + 14.0 * t) as u8];
            // Edificios: columnas de altura variable.
            let col = x / 14;
            let top = (H as f32 * (0.25 + 0.6 * hash(col, 1))) as usize;
            if y > H - top {
                c = [10, 11, 16];
                // Ventanas.
                if x % 14 > 2 && x % 14 < 12 && (x % 4) < 2 && (y % 5) < 2 {
                    let lit = hash(x / 4 + col * 7, y / 5) > 0.72;
                    if lit {
                        c = [210, 180, 120];
                    }
                }
                if y == H - top + 1 && x % 14 == 7 && hash(col, 9) > 0.6 {
                    c = [220, 40, 30];
                }
            }
            let i = ((H - 1 - y) * W + x) * 4;
            data[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    Image::new(
        Extent3d {
            width: W as u32,
            height: H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

// ---------------------------------------------------------------------------
// Dormitorio de Elías niño
// ---------------------------------------------------------------------------

fn build_bedroom(
    b: &mut Builder,
    p: &Palette,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    shadows: bool,
) {
    let (min, max, h) = (BEDROOM_MIN, BEDROOM_MAX, ROOMS_HEIGHT);
    shell(b, p, min, max, h, &p.soft_blue);

    // La cama con el walkie-talkie en la almohada (el cabecero contra la pared sur).
    let bed = Vec3::new(min.x + 1.4, 0.0, max.y - 1.1);
    b.model("cama_nino", bed, 0.0, 1.0);
    // Una caja de balas junto a la cama del niño, en el suelo.
    b.pickup(
        WeaponModel::Ammo,
        InteractKind::Ammo(6),
        "Coger las balas",
        Transform::from_translation(bed + Vec3::new(0.85, 0.0, 0.55)).with_rotation(Quat::from_rotation_y(0.0)),
        Vec3::new(0.2, 0.12, 0.15),
    );
    b.collider(bed + Vec3::new(-0.52, 0.0, -1.04), bed + Vec3::new(0.52, 0.6, 1.04));

    // Estantería con los juguetes ordenados por tamaño y por color.
    let shelf_z = min.y + 0.2;
    b.solid(Vec3::new(min.x + 2.2, 0.0, min.y), Vec3::new(min.x + 5.0, 1.7, min.y + 0.36), &p.trim);
    let toy_colors = [
        Color::srgb(0.75, 0.28, 0.25),
        Color::srgb(0.85, 0.65, 0.2),
        Color::srgb(0.3, 0.55, 0.35),
        Color::srgb(0.25, 0.42, 0.7),
        Color::srgb(0.5, 0.35, 0.6),
    ];
    for (row, y) in [0.45f32, 0.95, 1.45].into_iter().enumerate() {
        for (k, color) in toy_colors.iter().enumerate() {
            let size = 0.08 + 0.035 * (4 - k) as f32 + 0.01 * row as f32;
            let mat = materials.add(StandardMaterial {
                base_color: *color,
                perceptual_roughness: 0.5,
                ..default()
            });
            let x = min.x + 2.45 + k as f32 * 0.55;
            b.prop(Vec3::new(x, y + size * 0.5, shelf_z + 0.25), Vec3::splat(size), &mat);
        }
    }

    // Dibujos idénticos en la pared oeste: un hombre alto con traje beige.
    let drawing = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(child_drawing())),
        perceptual_roughness: 0.9,
        ..default()
    });
    for k in 0..5 {
        let z = min.y + 1.5 + k as f32 * 1.0;
        let d = b.mesh(
            Rectangle::new(0.42, 0.55),
            &drawing,
            Transform::from_xyz(min.x + 0.01, 1.5, z).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
        );
        if k == 2 {
            b.commands.entity(d).insert((
                RigidBody::Static,
                Collider::cuboid(0.42, 0.55, 0.02),
                Interactable {
                    kind: InteractKind::Note(Beat::Drawings),
                    prompt: "Mirar",
                },
            ));
        }
    }

    // Armario entreabierto: dentro, solo oscuridad.
    let closet = Vec3::new(max.x - 1.2, 0.0, min.y);
    b.solid(closet + Vec3::new(-0.6, 0.0, 0.0), closet + Vec3::new(0.6, 2.2, 0.55), &p.trim);
    b.prop(closet + Vec3::new(0.0, 1.1, 0.556), Vec3::new(1.1, 2.1, 0.005), &p.black_steel);
    let door = b.prop(closet + Vec3::new(-0.15, 1.1, 0.75), Vec3::new(0.56, 2.08, 0.03), &p.door);
    b.commands.entity(door).insert(Transform::from_translation(closet + Vec3::new(-0.2, 1.1, 0.78)).with_rotation(Quat::from_rotation_y(-0.5)));

    // Luz de noche azul junto al suelo y una luz de techo muy tenue.
    b.mesh(
        Sphere::new(0.05),
        &p.lamp_cold,
        Transform::from_xyz(max.x - 0.3, 0.3, max.y - 0.3),
    );
    b.commands.spawn((
        PointLight {
            color: Color::srgb(0.45, 0.6, 1.0),
            intensity: 650.0,
            range: 8.0,
            radius: 0.05,
            ..default()
        },
        Transform::from_xyz(max.x - 0.35, 0.35, max.y - 0.35),
        Flicker::new(650.0, 0.0),
    ));
    downlight(b, p, Vec3::new(min.x + 1.6, h, max.y - 1.6), 3200.0, shadows);
    downlight(b, p, Vec3::new(min.x + 3.6, h, min.y + 1.4), 2600.0, shadows);
}

// ---------------------------------------------------------------------------
// Cocina
// ---------------------------------------------------------------------------

fn build_kitchen(
    b: &mut Builder,
    p: &Palette,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    shadows: bool,
) {
    let (min, max, h) = (KITCHEN_MIN, KITCHEN_MAX, ROOMS_HEIGHT);
    shell(b, p, min, max, h, &p.pool_tile);
    let glossy = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.92, 0.9),
        perceptual_roughness: 0.15,
        reflectance: 0.6,
        ..default()
    });

    // La isla con la mesa puesta para tres.
    let island = Vec3::new((min.x + max.x) * 0.5 - 0.3, 0.0, -10.9);
    b.model("isla_cocina", island, 0.0, 1.0);
    let table = b.collider(island + Vec3::new(-1.52, 0.0, -0.47), island + Vec3::new(1.52, 1.04, 0.47));
    b.commands.entity(table).insert(Interactable {
        kind: InteractKind::Note(Beat::KitchenTable),
        prompt: "Mirar",
    });
    // En el sitio del padre, alineado con el plato como un cubierto más: el revólver.
    b.pickup(
        WeaponModel::Revolver,
        InteractKind::Weapon(Weapon::Revolver),
        "Coger el revólver",
        Transform::from_translation(island + Vec3::new(-1.2, 1.065, 0.18))
            .with_rotation(Quat::from_rotation_x(-FRAC_PI_2) * Quat::from_rotation_y(FRAC_PI_2)),
        Vec3::new(0.25, 0.08, 0.25),
    );

    // Muebles bajos y altos, blancos y sin tiradores, en la pared este.
    b.solid(Vec3::new(max.x - 0.62, 0.0, min.y + 0.6), Vec3::new(max.x, 0.9, max.y - 1.4), &glossy);
    b.solid(Vec3::new(max.x - 0.36, 1.55, min.y + 0.6), Vec3::new(max.x, 2.35, max.y - 1.4), &glossy);
    // Fluorescente bajo los muebles altos: luz fría y plana.
    b.prop(
        Vec3::new(max.x - 0.38, 1.53, (min.y + max.y) * 0.5 - 0.4),
        Vec3::new(0.05, 0.02, 4.8),
        &p.lamp_cold,
    );
    b.commands.spawn((
        SpotLight {
            color: Color::srgb(0.85, 0.95, 1.0),
            intensity: 2500.0,
            range: 5.0,
            radius: 0.05,
            inner_angle: 0.6,
            outer_angle: 1.2,
            shadow_maps_enabled: shadows,
            ..default()
        },
        Transform::from_xyz(max.x - 0.4, 1.5, (min.y + max.y) * 0.5 - 0.4).looking_to(Vec3::new(-0.3, -1.0, 0.0), Vec3::Z),
        Flicker::new(2500.0, 0.12),
    ));

    // La nevera, entreabierta, con su luz fría derramándose.
    let fridge = Vec3::new(max.x - 0.4, 0.0, max.y - 0.65);
    let body = b.solid(fridge + Vec3::new(-0.38, 0.0, -0.4), fridge + Vec3::new(0.38, 1.85, 0.4), &glossy);
    b.commands.entity(body).insert(Interactable {
        kind: InteractKind::Note(Beat::Fridge),
        prompt: "Mirar",
    });
    let door = b.prop(Vec3::ZERO, Vec3::new(0.04, 1.8, 0.78), &glossy);
    b.commands.entity(door).insert(
        Transform::from_translation(fridge + Vec3::new(-0.55, 0.92, 0.2)).with_rotation(Quat::from_rotation_y(0.45)),
    );
    b.commands.spawn((
        PointLight {
            color: Color::srgb(0.75, 0.9, 1.0),
            intensity: 420.0,
            range: 5.0,
            radius: 0.2,
            ..default()
        },
        Transform::from_translation(fridge + Vec3::new(-0.6, 1.0, 0.0)),
        Flicker::new(420.0, 0.0),
    ));

    downlight(b, p, Vec3::new((min.x + max.x) * 0.5 - 0.3, h, -10.9), 2400.0, shadows);

    // Calendario de 1999 con todos los días tachados.
    let calendar = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(calendar_1999())),
        perceptual_roughness: 0.9,
        ..default()
    });
    b.mesh(
        Rectangle::new(0.36, 0.52),
        &calendar,
        Transform::from_xyz(min.x + 2.0, 1.6, min.y + 0.01),
    );
}

/// Suelo, techo y paredes de una habitación rectangular (sin la pared que comparte con el salón).
fn shell(b: &mut Builder, p: &Palette, min: Vec2, max: Vec2, h: f32, floor: &Handle<StandardMaterial>) {
    b.solid(Vec3::new(min.x, -0.1, min.y), Vec3::new(max.x, 0.0, max.y), floor);
    b.solid(Vec3::new(min.x, h, min.y), Vec3::new(max.x, h + 0.1, max.y), &p.ceiling);
    b.solid(Vec3::new(min.x - WALL, 0.0, min.y - WALL), Vec3::new(max.x + WALL, h, min.y), &p.wall);
    b.solid(Vec3::new(min.x - WALL, 0.0, max.y), Vec3::new(max.x + WALL, h, max.y + WALL), &p.wall);
    // La pared que da al salón ya existe (es la del salón): solo se cierra el lado opuesto.
    if min.x < ROOM_MIN.x {
        b.solid(Vec3::new(min.x - WALL, 0.0, min.y), Vec3::new(min.x, h, max.y), &p.wall);
    } else {
        b.solid(Vec3::new(max.x, 0.0, min.y), Vec3::new(max.x + WALL, h, max.y), &p.wall);
    }
}

/// Pared a lo largo de Z con un hueco de paso (de suelo a 2,3 m).
fn wall_with_gap_z(b: &mut Builder, p: &Palette, x0: f32, x1: f32, z0: f32, z1: f32, gap: (f32, f32), h: f32) {
    b.solid(Vec3::new(x0, 0.0, z0), Vec3::new(x1, h, gap.0), &p.wall);
    b.solid(Vec3::new(x0, 0.0, gap.1), Vec3::new(x1, h, z1), &p.wall);
    b.solid(Vec3::new(x0, 2.3, gap.0), Vec3::new(x1, h, gap.1), &p.wall);
}

/// Dibujo infantil: un hombre muy alto con traje beige y una sonrisa, y un niño pequeño.
fn child_drawing() -> Image {
    const W: usize = 84;
    const H: usize = 110;
    let mut data = vec![0u8; W * H * 4];
    for y in 0..H {
        for x in 0..W {
            let (fx, fy) = (x as f32, y as f32);
            // Papel blanco algo amarillento, con un poco de grano.
            let grain = (((x * 7 + y * 13) % 17) as f32 / 17.0) * 10.0;
            let mut c = [(236.0 - grain) as u8, (232.0 - grain) as u8, (218.0 - grain) as u8];
            let mut ink = |col: [u8; 3]| c = col;
            // El hombre alto (centro): cabeza, pelo, traje beige, piernas finas, brazos largos.
            if (fx - 38.0).powi(2) + (fy - 20.0).powi(2) < 49.0 {
                ink([226, 190, 160]);
            }
            if (fx - 38.0).powi(2) + (fy - 16.0).powi(2) < 52.0 && fy < 17.0 {
                ink([60, 45, 35]);
            }
            if (fy - 23.0).abs() < 0.8 && (fx - 38.0).abs() < 3.5 {
                ink([150, 40, 40]); // la sonrisa
            }
            if fy > 27.0 && fy < 66.0 && (fx - 38.0).abs() < 8.0 - (fy - 27.0) * 0.03 {
                ink([196, 168, 120]);
            }
            if fy >= 66.0 && fy < 98.0 && ((fx - 34.5).abs() < 1.6 || (fx - 41.5).abs() < 1.6) {
                ink([120, 100, 75]);
            }
            if fy > 29.0 && fy < 68.0 && ((fx - 27.0 + (fy - 29.0) * 0.08).abs() < 1.5 || (fx - 49.0 - (fy - 29.0) * 0.08).abs() < 1.5) {
                ink([196, 168, 120]);
            }
            // El niño (derecha), pequeño, con pijama azul.
            if (fx - 66.0).powi(2) + (fy - 74.0).powi(2) < 16.0 {
                ink([226, 190, 160]);
            }
            if fy > 78.0 && fy < 94.0 && (fx - 66.0).abs() < 4.0 {
                ink([90, 130, 190]);
            }
            // Suelo de cera.
            if fy > 98.0 && fy < 101.0 {
                ink([110, 150, 90]);
            }
            let i = (y * W + x) * 4;
            data[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    Image::new(
        Extent3d {
            width: W as u32,
            height: H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Calendario de 1999: cabecera roja y una cuadrícula de días, todos tachados con la misma línea.
fn calendar_1999() -> Image {
    const W: usize = 72;
    const H: usize = 104;
    let mut data = vec![0u8; W * H * 4];
    for y in 0..H {
        for x in 0..W {
            let mut c = [238u8, 236, 230];
            if y < 26 {
                c = [170, 50, 45];
                // "1999" en bloques claros.
                let digit_x = [10usize, 24, 38, 52];
                for (k, &dx) in digit_x.iter().enumerate() {
                    let lx = x as i32 - dx as i32;
                    let ly = y as i32 - 7;
                    let on = (0..10).contains(&lx) && (0..12).contains(&ly) && {
                        // un "9" para los tres últimos, un "1" para el primero
                        if k == 0 { (4..6).contains(&lx) } else { ly < 2 || (lx >= 8) || (ly < 6 && lx < 2) || (5..7).contains(&ly) }
                    };
                    if on {
                        c = [245, 240, 230];
                    }
                }
            } else {
                let gx = (x as i32 - 4).rem_euclid(9);
                let gy = (y as i32 - 30).rem_euclid(12);
                if gx == 0 || gy == 0 {
                    c = [190, 186, 178];
                }
                // Cada casilla tachada con una diagonal idéntica.
                if y > 30 && x > 4 && x < 67 && (gx as i32 - (gy as i32 * 8 / 12)).abs() <= 0 {
                    c = [40, 40, 45];
                }
            }
            let i = (y * W + x) * 4;
            data[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    Image::new(
        Extent3d {
            width: W as u32,
            height: H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

// ---------------------------------------------------------------------------
// Piezas reutilizables
// ---------------------------------------------------------------------------

/// ¿Cae `x` en `offset + k · periodo` para algún entero k?
fn on_period(x: f32, offset: f32) -> bool {
    let r = (x - offset).rem_euclid(CORRIDOR_PERIOD);
    r < 0.01 || r > CORRIDOR_PERIOD - 0.01
}

/// Puerta decorativa (sin hueco detrás): hoja, marco y pomo.
/// `pos` es el centro de la base de la hoja; `yaw` = 0 mira hacia +Z.
fn door_visual(b: &mut Builder, p: &Palette, pos: Vec3, yaw: f32, width: f32, height: f32) -> Entity {
    let rot = Quat::from_rotation_y(yaw);
    let root = b
        .commands
        .spawn((Transform::from_translation(pos).with_rotation(rot), Visibility::default()))
        .id();
    let panel = b.panel(
        Vec3::new(width, height, 0.04),
        &p.door,
        Transform::from_xyz(0.0, height * 0.5, 0.0),
    );
    let mut parts = vec![panel];
    parts.extend(door_frame(b, p, width, height, true));
    b.commands.entity(root).add_children(&parts);
    // Colisión fina para poder apuntarle con la interacción.
    b.commands.entity(panel).insert((RigidBody::Static, Collider::cuboid(width, height, 0.04)));
    root
}

fn door_frame(b: &mut Builder, p: &Palette, width: f32, height: f32, knob: bool) -> Vec<Entity> {
    let t = 0.06;
    let mut parts = vec![
        b.panel(
            Vec3::new(t, height + t, 0.07),
            &p.trim,
            Transform::from_xyz(-(width + t) * 0.5, (height + t) * 0.5, 0.0),
        ),
        b.panel(
            Vec3::new(t, height + t, 0.07),
            &p.trim,
            Transform::from_xyz((width + t) * 0.5, (height + t) * 0.5, 0.0),
        ),
        b.panel(
            Vec3::new(width + 2.0 * t, t, 0.07),
            &p.trim,
            Transform::from_xyz(0.0, height + t * 0.5, 0.0),
        ),
    ];
    if knob {
        parts.push(b.shared(
            b.knob.clone(),
            &p.chrome,
            Transform::from_xyz(width * 0.5 - 0.1, 1.0, 0.05),
        ));
    }
    parts
}

/// Puerta real: gira sobre una bisagra y bloquea el paso mientras está cerrada.
fn real_door(b: &mut Builder, p: &Palette, pos: Vec3, yaw: f32, kind: DoorKind, start_open: bool) -> Entity {
    let rot = Quat::from_rotation_y(yaw);
    // Marco fijo.
    let frame_root = b
        .commands
        .spawn((Transform::from_translation(pos).with_rotation(rot), Visibility::default()))
        .id();
    let frame = door_frame(b, p, DOOR_WIDTH, DOOR_HEIGHT, false);
    b.commands.entity(frame_root).add_children(&frame);

    // Bisagra en el borde izquierdo de la hoja (vista desde el lado +Z local).
    let hinge_local = Vec3::new(-DOOR_WIDTH * 0.5, 0.0, 0.0);
    let hinge_world = pos + rot * hinge_local;
    let pivot = b
        .commands
        .spawn((
            Transform::from_translation(hinge_world).with_rotation(rot),
            Visibility::default(),
            Door::new(kind, yaw, start_open),
        ))
        .id();
    let panel = b.panel(
        Vec3::new(DOOR_WIDTH, DOOR_HEIGHT, 0.04),
        &p.door,
        Transform::from_xyz(DOOR_WIDTH * 0.5, DOOR_HEIGHT * 0.5, 0.0),
    );
    let handle = b.shared(
        b.knob.clone(),
        &p.chrome,
        Transform::from_xyz(DOOR_WIDTH - 0.1, 1.0, 0.05),
    );
    b.commands.entity(panel).insert((
        RigidBody::Static,
        Collider::cuboid(DOOR_WIDTH, DOOR_HEIGHT, 0.04),
        Interactable {
            kind: InteractKind::RealDoor,
            prompt: "Abrir",
        },
        crate::interaction::DoorPanel(pivot),
    ));
    b.commands.entity(pivot).add_children(&[panel, handle]);
    pivot
}

/// Retrato familiar enmarcado (modelo 3D con la foto del juego). `yaw` = 0 mira hacia +Z.
fn portrait(b: &mut Builder, p: &Palette, center: Vec3, yaw: f32, height: f32) -> Entity {
    let root = b
        .commands
        .spawn((
            Transform::from_translation(center).with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::default(),
        ))
        .id();
    // El modelo mide 0,62 m de alto, con el origen abajo y mirando a -Z.
    let scale = height / 0.62;
    let model = crate::props::spawn(
        b.commands,
        b.assets,
        "retrato_familiar",
        Transform::from_xyz(0.0, -0.31 * scale, 0.0)
            .with_rotation(Quat::from_rotation_y(PI))
            .with_scale(Vec3::splat(scale)),
        crate::props::Prop {
            photo: Some(p.photo.clone()),
            ..default()
        },
    );
    b.commands.entity(root).add_child(model);
    root
}

/// Luz empotrada en el techo: un disco emisivo y un foco hacia abajo.
fn downlight(b: &mut Builder, p: &Palette, ceiling_pos: Vec3, lumens: f32, shadows: bool) -> Entity {
    let light_tf = Transform::from_translation(ceiling_pos - Vec3::Y * 0.03).looking_to(Vec3::NEG_Y, Vec3::Z);
    let inv = light_tf.rotation.inverse();
    let disc = b.shared(
        b.disc.clone(),
        &p.lamp_cold,
        Transform::from_translation(inv * (Vec3::Y * 0.025)).with_rotation(inv),
    );
    b.commands.entity(disc).insert(NotShadowCaster);
    let light = b
        .commands
        .spawn((
            SpotLight {
                color: Color::srgb(0.93, 0.95, 1.0),
                intensity: lumens,
                range: 9.0,
                radius: 0.08,
                inner_angle: 0.35,
                outer_angle: 1.0,
                shadow_maps_enabled: shadows,
                ..default()
            },
            light_tf,
            Flicker::new(lumens, 0.0),
        ))
        .id();
    b.commands.entity(light).add_child(disc);
    light
}

/// Luz cálida de una lámpara cuyo aspecto da un modelo 3D: también es refugio.
fn lamp_light(b: &mut Builder, pos: Vec3, lumens: f32, refuge_radius: f32, shadows: bool) {
    b.commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.72, 0.42),
            intensity: lumens,
            range: 10.0,
            radius: 0.12,
            shadow_maps_enabled: shadows,
            ..default()
        },
        Transform::from_translation(pos),
        Refuge { radius: refuge_radius },
        Flicker::new(lumens, 0.0),
    ));
}

/// Lámpara cálida con pantalla: es un refugio que devuelve la Lucidez.
fn lamp_with_shade(
    b: &mut Builder,
    p: &Palette,
    pos: Vec3,
    shade_height: f32,
    shade_radius: f32,
    lumens: f32,
    refuge_radius: f32,
    shadows: bool,
) {
    let shade = b.mesh(
        Cylinder::new(shade_radius, shade_height * 0.5),
        &p.lamp_warm,
        Transform::from_translation(pos + Vec3::Y * shade_height * 0.5),
    );
    b.commands.entity(shade).insert(NotShadowCaster);
    b.commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.72, 0.42),
            intensity: lumens,
            range: 10.0,
            radius: 0.12,
            shadow_maps_enabled: shadows,
            ..default()
        },
        Transform::from_translation(pos + Vec3::Y * (shade_height * 0.5)),
        Refuge {
            radius: refuge_radius,
        },
        Flicker::new(lumens, 0.0),
    ));
}

/// Un Residente: maniquí liso, sin rasgos, en una postura congelada.
fn resident(b: &mut Builder, assets: &AssetServer, pos: Vec3, yaw: f32, seed: u32, kind: Kind) {
    let home = Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(yaw));
    let (health, animator) = match kind {
        Kind::Statue => (STATUE_HEALTH, crate::characters::Animator::Frozen { seed }),
        Kind::Guest => (
            GUEST_HEALTH,
            crate::characters::Animator::Hunter {
                seed,
                phase: 0.0,
                moving: 0.0,
                lunge: 0.0,
                stagger: 0.0,
            },
        ),
    };
    let root = b
        .commands
        .spawn((
            home,
            Visibility::default(),
            Resident::new(kind, home),
            Health::new(health),
            RigidBody::Static,
            Collider::compound(vec![(
                Vec3::Y * 0.92,
                Quat::IDENTITY,
                Collider::capsule(0.24, 1.3),
            )]),
            Name::new("Residente"),
        ))
        .id();
    // El modelo mira hacia +Z; el Residente "mira" hacia donde indica `yaw`.
    let model = crate::characters::spawn_model(
        b.commands,
        assets,
        root,
        crate::characters::Model::Resident,
        animator,
        0.0,
    );
    b.commands.entity(model).insert(Transform::default());
}

/// Foto familiar de estudio generada por código (fondo azul de los 90 y
/// tres siluetas: padre, madre y niño). La sustituirá la imagen definitiva.
fn family_photo() -> Image {
    const W: usize = 96;
    const H: usize = 120;
    let mut data = vec![0u8; W * H * 4];
    let mut put = |x: usize, y: usize, c: [u8; 3]| {
        let i = (y * W + x) * 4;
        data[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
    };
    for y in 0..H {
        for x in 0..W {
            // Fondo azul de estudio con viñeta.
            let dx = (x as f32 / W as f32 - 0.5) * 2.0;
            let dy = (y as f32 / H as f32 - 0.45) * 2.0;
            let v = (1.0 - (dx * dx + dy * dy) * 0.35).clamp(0.4, 1.0);
            let mut c = [(70.0 * v) as u8, (98.0 * v) as u8, (140.0 * v) as u8];
            // Siluetas: (centro x, altura de la cabeza, radio de cabeza, ancho de hombros, tono).
            for (cx, head_y, r, shoulders, tone) in [
                (30.0, 34.0, 9.0, 17.0, [52u8, 44, 40]),
                (64.0, 40.0, 8.5, 15.0, [96, 78, 70]),
                (47.0, 62.0, 7.0, 11.0, [70, 60, 92]),
            ] {
                let (fx, fy) = (x as f32, y as f32);
                let head = (fx - cx).powi(2) + (fy - head_y).powi(2) < r * r;
                let body = fy > head_y + r * 0.8 && (fx - cx).abs() < shoulders - (fy - head_y - r) * 0.05;
                if head {
                    c = [214, 180, 160];
                } else if body {
                    c = tone;
                }
            }
            put(x, y, c);
        }
    }
    Image::new(
        Extent3d {
            width: W as u32,
            height: H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}
