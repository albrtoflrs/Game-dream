//! Carga por partes.
//!
//! Los modelos 3D (personajes y objetos, unos 5 MB) ya no van dentro del
//! ejecutable: se leen del origen `datos://`, así el juego arranca antes y el
//! `.wasm` de la versión web queda lejos del límite de 32 MB por archivo.
//!
//! - En el ordenador, `datos://` es la carpeta `assets/`.
//! - En la web, cada modelo se descarga de `datos/<ruta>.json`: el servidor del
//!   artefacto no sirve archivos `.glb`, así que `herramientas/compilar_web.sh`
//!   guarda cada modelo como una cadena JSON con el binario en base64.
//!
//! [`Loading`] dice cuánto falta; el menú no deja empezar hasta que todo está.

use bevy::{
    asset::io::{AssetSourceBuilder, AssetSourceId},
    gltf::Gltf,
    prelude::*,
};

/// Todos los modelos que hay que tener antes de empezar a jugar.
pub const MODELS: [&str; 22] = [
    "modelos/adrian.glb",
    "modelos/inquilino.glb",
    "modelos/residente.glb",
    "modelos/elias.glb",
    "modelos/props/sofa_salon.glb",
    "modelos/props/mesa_centro_cristal.glb",
    "modelos/props/tele_crt_mueble.glb",
    "modelos/props/lampara_pie.glb",
    "modelos/props/maqueta_casa.glb",
    "modelos/props/tumbona_piscina.glb",
    "modelos/props/puerta_siete_cerraduras.glb",
    "modelos/props/retrato_familiar.glb",
    "modelos/props/llave_etiqueta.glb",
    "modelos/props/reloj_bolsillo.glb",
    "modelos/props/cama_nino.glb",
    "modelos/props/isla_cocina.glb",
    "modelos/props/escalera_flotante.glb",
    "modelos/props/farola.glb",
    "modelos/props/casa_exterior.glb",
    "modelos/props/sillon_hipnosis.glb",
    "modelos/props/escritorio_cristal.glb",
    "modelos/props/metronomo.glb",
];

/// Ruta completa de un archivo del origen `datos://`.
pub fn path(relative: &str) -> String {
    format!("datos://{relative}")
}

/// Progreso de la carga.
#[derive(Resource, Default)]
pub struct Loading {
    handles: Vec<Handle<Gltf>>,
    pub done: usize,
    pub total: usize,
}

impl Loading {
    pub fn ready(&self) -> bool {
        self.total > 0 && self.done >= self.total
    }

    /// De 0 a 100.
    pub fn percent(&self) -> u32 {
        if self.total == 0 {
            return 0;
        }
        (self.done * 100 / self.total) as u32
    }
}

/// Registra el origen `datos://`. Hay que llamarlo antes de `DefaultPlugins`.
pub fn register_source(app: &mut App) {
    app.register_asset_source(AssetSourceId::from("datos"), source());
}

#[cfg(not(target_arch = "wasm32"))]
fn source() -> AssetSourceBuilder {
    AssetSourceBuilder::platform_default("assets", None)
}

#[cfg(target_arch = "wasm32")]
fn source() -> AssetSourceBuilder {
    AssetSourceBuilder::new(|| Box::new(web::JsonReader::new("datos")))
}

pub struct LoadingPlugin;

impl Plugin for LoadingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Loading>()
            .add_systems(PreStartup, start_loading)
            .add_systems(Update, track_loading);
    }
}

fn start_loading(mut loading: ResMut<Loading>, assets: Res<AssetServer>) {
    loading.handles = MODELS.iter().map(|m| assets.load(path(m))).collect();
    loading.total = loading.handles.len();
}

fn track_loading(mut loading: ResMut<Loading>, assets: Res<AssetServer>) {
    if loading.ready() {
        return;
    }
    let done = loading
        .handles
        .iter()
        .filter(|h| {
            // Un modelo que no se pudo descargar no bloquea la partida.
            assets.get_load_states(h.id()).is_some_and(|(model, direct, deps)| {
                model.is_failed() || direct.is_failed() || deps.is_failed()
                    || (model.is_loaded() && direct.is_loaded() && deps.is_loaded())
            })
        })
        .count();
    if done != loading.done {
        loading.done = done;
        info!("Carga: {done}/{} modelos", loading.total);
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use std::path::{Path, PathBuf};

    use bevy::asset::io::{
        AssetReader, AssetReaderError, PathStream, Reader, VecReader, wasm::HttpWasmAssetReader,
    };

    /// Lee `<ruta>.json` (una cadena JSON con el archivo en base64) y devuelve el archivo.
    pub struct JsonReader {
        http: HttpWasmAssetReader,
    }

    impl JsonReader {
        pub fn new(root: &str) -> Self {
            Self {
                http: HttpWasmAssetReader::new(root),
            }
        }
    }

    impl AssetReader for JsonReader {
        async fn read<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
            let mut name = path.as_os_str().to_owned();
            name.push(".json");
            let json_path = PathBuf::from(name);
            let mut reader = self.http.read(&json_path).await?;
            let mut text = Vec::new();
            reader.read_to_end(&mut text).await?;
            let bytes = super::decode_base64(&text).ok_or_else(|| {
                AssetReaderError::Io(
                    std::io::Error::other(format!("{} no es base64 válido", json_path.display())).into(),
                )
            })?;
            Ok(VecReader::new(bytes))
        }

        async fn read_meta<'a>(&'a self, path: &'a Path) -> Result<VecReader, AssetReaderError> {
            // Los modelos no llevan archivo .meta: no se pide al servidor.
            Err(AssetReaderError::NotFound(path.to_owned()))
        }

        async fn read_directory<'a>(&'a self, path: &'a Path) -> Result<Box<PathStream>, AssetReaderError> {
            Err(AssetReaderError::NotFound(path.to_owned()))
        }

        async fn is_directory<'a>(&'a self, _path: &'a Path) -> Result<bool, AssetReaderError> {
            Ok(false)
        }
    }
}

/// Descodifica base64 estándar. Ignora comillas, espacios y saltos de línea.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
fn decode_base64(text: &[u8]) -> Option<Vec<u8>> {
    fn value(c: u8) -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        } as u32)
    }
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for &c in text {
        if matches!(c, b'"' | b'=' | b' ' | b'\n' | b'\r' | b'\t') {
            continue;
        }
        acc = (acc << 6) | value(c)?;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn models_exist_and_are_unique() {
        let mut seen = std::collections::HashSet::new();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        for path in super::MODELS {
            assert!(seen.insert(path), "Modelo duplicado: {path}");
            let glb = std::fs::read(root.join(path)).unwrap();
            assert_eq!(&glb[0..4], b"glTF", "{path}");
            assert_eq!(u32::from_le_bytes(glb[8..12].try_into().unwrap()) as usize, glb.len(), "{path}");
        }
    }

    #[test]
    fn base64() {
        assert_eq!(super::decode_base64(b"\"SG9sYQ==\"").unwrap(), b"Hola");
        assert_eq!(super::decode_base64(b"\"AAECAwQF\"").unwrap(), [0, 1, 2, 3, 4, 5]);
    }
}
