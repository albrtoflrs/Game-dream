//! Objetos 3D del escenario (`assets/modelos/props/`).
//!
//! Modelados a partir de las imágenes de referencia de `generadas/tanda2`
//! (ver `subidas/investigacion/LEEME.md`). Van incrustados en el ejecutable,
//! como los personajes. Al cargarse se ajustan:
//! - El cristal por transmisión (que WebGL2 no admite) pasa a cristal translúcido.
//! - La foto de los retratos se sustituye por la foto familiar del juego.
//! - La pantalla de la tele se marca para que pueda encenderse.

use std::path::{Path, PathBuf};

use bevy::{asset::io::embedded::EmbeddedAssetRegistry, prelude::*};

/// Modelos disponibles.
const MODELS: [(&str, &[u8]); 18] = [
    ("sofa_salon", include_bytes!("../assets/modelos/props/sofa_salon.glb")),
    ("mesa_centro_cristal", include_bytes!("../assets/modelos/props/mesa_centro_cristal.glb")),
    ("tele_crt_mueble", include_bytes!("../assets/modelos/props/tele_crt_mueble.glb")),
    ("lampara_pie", include_bytes!("../assets/modelos/props/lampara_pie.glb")),
    ("maqueta_casa", include_bytes!("../assets/modelos/props/maqueta_casa.glb")),
    ("tumbona_piscina", include_bytes!("../assets/modelos/props/tumbona_piscina.glb")),
    ("puerta_siete_cerraduras", include_bytes!("../assets/modelos/props/puerta_siete_cerraduras.glb")),
    ("retrato_familiar", include_bytes!("../assets/modelos/props/retrato_familiar.glb")),
    ("llave_etiqueta", include_bytes!("../assets/modelos/props/llave_etiqueta.glb")),
    ("reloj_bolsillo", include_bytes!("../assets/modelos/props/reloj_bolsillo.glb")),
    ("cama_nino", include_bytes!("../assets/modelos/props/cama_nino.glb")),
    ("isla_cocina", include_bytes!("../assets/modelos/props/isla_cocina.glb")),
    ("escalera_flotante", include_bytes!("../assets/modelos/props/escalera_flotante.glb")),
    ("farola", include_bytes!("../assets/modelos/props/farola.glb")),
    ("casa_exterior", include_bytes!("../assets/modelos/props/casa_exterior.glb")),
    ("sillon_hipnosis", include_bytes!("../assets/modelos/props/sillon_hipnosis.glb")),
    ("escritorio_cristal", include_bytes!("../assets/modelos/props/escritorio_cristal.glb")),
    ("metronomo", include_bytes!("../assets/modelos/props/metronomo.glb")),
];

/// El péndulo del metrónomo (oscila mientras dura el prólogo).
#[derive(Component)]
pub struct Pendulum;

/// Un objeto 3D colocado en el escenario.
#[derive(Component, Default)]
pub struct Prop {
    pub prepared: bool,
    /// Material que sustituye a la foto (retratos).
    pub photo: Option<Handle<StandardMaterial>>,
    /// Es la tele del salón: su pantalla se enciende con la historia.
    pub tv: bool,
    /// Es el metrónomo: su péndulo oscila.
    pub metronome: bool,
}

pub struct PropsPlugin;

impl Plugin for PropsPlugin {
    fn build(&self, app: &mut App) {
        let registry = app.world_mut().resource_mut::<EmbeddedAssetRegistry>();
        for (name, bytes) in MODELS {
            let path = format!("modelos/props/{name}.glb");
            registry.insert_asset(PathBuf::from(&path), Path::new(&path), bytes);
        }
        app.add_systems(Update, (prepare_props, swing_pendulum));
    }
}

/// Crea un objeto 3D. Los modelos miran hacia -Z y tienen el origen a ras de suelo.
pub fn spawn(commands: &mut Commands, assets: &AssetServer, name: &str, transform: Transform, prop: Prop) -> Entity {
    let handle = assets.load(GltfAssetLabel::Scene(0).from_asset(format!("embedded://modelos/props/{name}.glb")));
    commands
        .spawn((prop, WorldAssetRoot(handle), transform, Visibility::default()))
        .id()
}

#[allow(clippy::too_many_arguments)]
fn prepare_props(
    mut commands: Commands,
    mut props: Query<(Entity, &mut Prop)>,
    children: Query<&Children>,
    meshes: Query<&MeshMaterial3d<StandardMaterial>>,
    names: Query<&Name>,
    parents: Query<&ChildOf>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (root, mut prop) in &mut props {
        if prop.prepared {
            continue;
        }
        let mesh_entities: Vec<Entity> = children.iter_descendants(root).filter(|e| meshes.contains(*e)).collect();
        if mesh_entities.is_empty() {
            continue; // todavía cargando
        }
        // Nombre del nodo del glTF (la malla puede colgar de un hijo sin nombre propio).
        let node_name = |mut e: Entity| -> String {
            for _ in 0..3 {
                if let Ok(n) = names.get(e) {
                    let s = n.as_str();
                    if !s.contains("Mesh") && !s.contains('.') {
                        return s.to_string();
                    }
                }
                match parents.get(e) {
                    Ok(p) => e = p.parent(),
                    Err(_) => break,
                }
            }
            String::new()
        };
        // El péndulo del metrónomo: el nodo "pendulo" del glTF.
        if prop.metronome {
            for e in children.iter_descendants(root) {
                if names.get(e).is_ok_and(|n| n.as_str() == "pendulo") {
                    commands.entity(e).insert(Pendulum);
                }
            }
        }
        for e in mesh_entities {
            let Ok(handle) = meshes.get(e) else { continue };
            let name = node_name(e);
            if name == "foto" {
                if let Some(photo) = &prop.photo {
                    commands.entity(e).insert(MeshMaterial3d(photo.clone()));
                    continue;
                }
            }
            if prop.tv && name == "pantalla" {
                if let Some(mat) = materials.get(&handle.0).cloned() {
                    let own = materials.add(mat);
                    commands.entity(e).insert((MeshMaterial3d(own), crate::story::TvScreen));
                }
                continue;
            }
            // Cristal: de transmisión (no disponible en WebGL2) a translúcido.
            let glassy = materials.get(&handle.0).is_some_and(|m| m.specular_transmission > 0.0);
            if glassy {
                if let Some(mut mat) = materials.get(&handle.0).cloned() {
                    mat.specular_transmission = 0.0;
                    mat.diffuse_transmission = 0.0;
                    mat.alpha_mode = AlphaMode::Blend;
                    mat.base_color = mat.base_color.with_alpha(0.18);
                    mat.perceptual_roughness = 0.04;
                    mat.reflectance = 0.6;
                    let own = materials.add(mat);
                    commands.entity(e).insert(MeshMaterial3d(own));
                }
            }
        }
        prop.prepared = true;
    }
}

/// El péndulo oscila a 60 golpes por minuto mientras el metrónomo está en marcha.
fn swing_pendulum(
    time: Res<Time>,
    prologue: Option<Res<crate::prologue::Prologue>>,
    mut pendulums: Query<&mut Transform, With<Pendulum>>,
    mut angle: Local<f32>,
) {
    let running = prologue.is_some_and(|p| p.metronome_running());
    let target = if running { 0.42 * (time.elapsed_secs() * std::f32::consts::PI).sin() } else { 0.0 };
    *angle += (target - *angle) * (1.0 - (-10.0 * time.delta_secs()).exp());
    for mut tf in &mut pendulums {
        // Leve inclinación hacia atrás del modelo + el vaivén.
        tf.rotation = Quat::from_rotation_x(0.12) * Quat::from_rotation_z(*angle);
    }
}
