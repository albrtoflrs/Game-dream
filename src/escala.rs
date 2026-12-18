//! Rendimiento en teléfonos (versión Android).
//!
//! - **Resolución interna reducida:** la escena 3D se dibuja en una imagen de
//!   [`RENDER_HEIGHT`] píxeles de alto y se estira a toda la pantalla. Un móvil
//!   tiene unos 2400×1080 píxeles físicos: dibujarlos todos con luces, niebla y
//!   posprocesado es lo que hacía ir lento el juego. La interfaz se sigue
//!   dibujando a resolución completa, nítida.
//! - **Límite de 60 FPS:** muchos teléfonos tienen pantallas de 90 o 120 Hz; dibujar
//!   a esa velocidad calienta el teléfono y acaba yendo a tirones.
//! - **FPS en pantalla** (pequeño, arriba): para comprobar el rendimiento.
//! - **Registro de cierres y modo seguro:** si el juego se cierra por un error,
//!   o no llega a arrancar del todo, la siguiente vez arranca en *modo seguro*
//!   (sin la resolución reducida, como las versiones que sí se abrían) y enseña
//!   en el menú qué pasó. El modo seguro dura hasta que se instala otro APK.
//!
//! En ordenador se puede probar con `GD_ESCALA=1` (y `GD_FPS=1` para el contador).

use std::sync::OnceLock;

use bevy::{
    camera::{ImageRenderTarget, RenderTarget},
    prelude::*,
    render::render_resource::TextureFormat,
    ui::IsDefaultUiCamera,
    window::PrimaryWindow,
};

use crate::{GameState, camera::MainCamera};

/// Altura de la imagen en la que se dibuja la escena 3D.
pub const RENDER_HEIGHT: u32 = 480;

/// Número de compilación del APK (lo pone GitHub Actions).
const BUILD: &str = match option_env!("GITHUB_RUN_NUMBER") {
    Some(n) => n,
    None => "local",
};

/// Arranque: si la vez anterior falló, modo seguro (y por qué).
struct Launch {
    safe: bool,
    message: Option<String>,
}

static STARTUP: OnceLock<Launch> = OnceLock::new();

fn startup() -> &'static Launch {
    STARTUP.get_or_init(|| {
        let Some(dir) = data_dir() else {
            return Launch {
                safe: std::env::var("GD_SEGURO").is_ok(),
                message: None,
            };
        };
        let crash = dir.join("ultimo-cierre.txt");
        let marker = dir.join("arrancando");
        let safe_file = dir.join("modo-seguro");
        let panic_text = std::fs::read_to_string(&crash).ok();
        let _ = std::fs::remove_file(&crash);
        let died_early = marker.exists();
        let already_safe = std::fs::read_to_string(&safe_file).is_ok_and(|b| b.trim() == BUILD);
        let message = match (&panic_text, died_early) {
            (Some(text), _) => Some(format!("La última vez el juego se cerró por un error:\n{text}")),
            (None, true) => Some("La última vez el juego se cerró al arrancar (sin mensaje de error).".to_string()),
            _ => None,
        };
        let safe = already_safe || message.is_some();
        if safe {
            let _ = std::fs::write(&safe_file, BUILD);
        }
        // Se borra cuando el juego lleva un rato funcionando.
        let _ = std::fs::write(&marker, BUILD);
        let message = match (message, safe) {
            (Some(m), _) => Some(format!("{m}\nModo seguro activado (versión {BUILD}).")),
            (None, true) => Some(format!("Modo seguro (versión {BUILD}).")),
            _ => None,
        };
        Launch { safe, message }
    })
}

/// ¿Dibujar la escena a resolución reducida?
pub fn reduced() -> bool {
    (cfg!(target_os = "android") || std::env::var("GD_ESCALA").is_ok()) && !startup().safe
}

fn show_fps() -> bool {
    cfg!(target_os = "android") || std::env::var("GD_FPS").is_ok()
}

/// La imagen en la que se dibuja la escena y su tamaño actual (cero = aún no).
#[derive(Resource, Default)]
struct ScaledView {
    size: UVec2,
}

/// Nodo de la interfaz que muestra la escena estirada a toda la pantalla.
#[derive(Component)]
struct SceneImage;

#[derive(Component)]
struct FpsText;

#[derive(Component)]
struct CrashText;

pub struct ScalePlugin;

impl Plugin for ScalePlugin {
    fn build(&self, app: &mut App) {
        // Lo antes posible: decidir el modo y empezar a guardar los errores.
        let _ = startup();
        install_crash_log();
        app.init_resource::<ScaledView>()
            .add_systems(Startup, spawn_overlays.after(crate::hud::HudSetup))
            .add_systems(Update, (update_fps, show_crash, clear_marker))
            .add_systems(Last, limit_frame_rate);
        if reduced() {
            app.add_systems(PostStartup, spawn_ui_camera)
                .add_systems(Update, fit_scene_image);
        }
    }
}

/// Tras 10 segundos funcionando, el arranque se da por bueno.
fn clear_marker(time: Res<Time>, mut done: Local<bool>) {
    if *done || time.elapsed_secs() < 10.0 {
        return;
    }
    *done = true;
    if let Some(dir) = data_dir() {
        let _ = std::fs::remove_file(dir.join("arrancando"));
    }
}

/// Cámara de la interfaz, desde el principio (para que toda la interfaz la use).
/// Mientras la escena se dibuja directamente en pantalla, no borra nada.
fn spawn_ui_camera(mut commands: Commands) {
    commands.spawn((
        UiCamera,
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        IsDefaultUiCamera,
    ));
}

#[derive(Component)]
struct UiCamera;

/// Cuando la pantalla está lista (en Android aparece un poco después de
/// arrancar), la cámara 3D pasa a dibujar en una imagen del tamaño adecuado y
/// una cámara 2D la muestra estirada, con la interfaz encima. Al girar el
/// teléfono, la imagen se rehace.
#[allow(clippy::too_many_arguments)]
fn fit_scene_image(
    mut commands: Commands,
    mut view: ResMut<ScaledView>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<(Entity, Option<&mut RenderTarget>), With<MainCamera>>,
    mut nodes: Query<&mut ImageNode, With<SceneImage>>,
    mut ui_cameras: Query<&mut Camera, (With<UiCamera>, Without<MainCamera>)>,
) {
    let Ok(window) = windows.single() else { return };
    let physical = UVec2::new(window.physical_width(), window.physical_height());
    if physical.x < 64 || physical.y < 64 {
        return;
    }
    let scale = (RENDER_HEIGHT as f32 / physical.y.min(physical.x) as f32).min(1.0);
    let wanted = (physical.as_vec2() * scale).round().as_uvec2().max(UVec2::ONE);
    if wanted == view.size {
        return;
    }
    let first = view.size == UVec2::ZERO;
    view.size = wanted;
    let image = images.add(Image::new_target_texture(wanted.x, wanted.y, TextureFormat::Rgba8UnormSrgb, None));
    for (entity, target) in &mut cameras {
        let new_target = RenderTarget::Image(ImageRenderTarget::from(image.clone()));
        match target {
            Some(mut t) => *t = new_target,
            None => {
                commands.entity(entity).insert(new_target);
            }
        }
    }
    if first {
        for mut camera in &mut ui_cameras {
            camera.clear_color = ClearColorConfig::Default;
        }
        commands.spawn((
            SceneImage,
            ImageNode::new(image),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            GlobalZIndex(-100),
        ));
    } else {
        for mut node in &mut nodes {
            node.image = image.clone();
        }
    }
    info!("Resolución interna: {}×{} (pantalla {}×{})", wanted.x, wanted.y, physical.x, physical.y);
}

fn spawn_overlays(mut commands: Commands) {
    if show_fps() {
        commands.spawn((
            FpsText,
            Text::new(""),
            TextFont {
                font_size: 11.0.into(),
                ..default()
            },
            TextColor(Color::srgba(0.93, 0.92, 0.89, 0.45)),
            Node {
                position_type: PositionType::Absolute,
                top: px(8),
                right: px(96),
                ..default()
            },
            GlobalZIndex(40),
        ));
    }
    if let Some(message) = &startup().message {
        let short: String = message.chars().take(320).collect();
        commands.spawn((
            CrashText,
            Text::new(short),
            TextFont {
                font_size: 11.0.into(),
                ..default()
            },
            TextColor(Color::srgba(0.95, 0.6, 0.5, 0.85)),
            Node {
                position_type: PositionType::Absolute,
                left: px(24),
                bottom: px(16),
                max_width: percent(60),
                ..default()
            },
            GlobalZIndex(40),
        ));
    }
}

/// Espera lo necesario para no pasar de 60 imágenes por segundo (Android, o `GD_FPS_MAX`).
fn limit_frame_rate(mut last: Local<Option<std::time::Instant>>, max: Local<MaxFps>) {
    let Some(fps) = max.0 else { return };
    let frame = std::time::Duration::from_secs_f32(1.0 / fps);
    let now = std::time::Instant::now();
    if let Some(prev) = *last {
        let elapsed = now - prev;
        if elapsed < frame {
            std::thread::sleep(frame - elapsed);
        }
    }
    *last = Some(std::time::Instant::now());
}

struct MaxFps(Option<f32>);

impl Default for MaxFps {
    fn default() -> Self {
        let from_env = std::env::var("GD_FPS_MAX").ok().and_then(|v| v.parse().ok());
        Self(from_env.or(cfg!(target_os = "android").then_some(60.0)))
    }
}

/// FPS medios del último medio segundo.
fn update_fps(
    time: Res<Time>,
    mut acc: Local<(f32, u32)>,
    mut texts: Query<&mut Text, With<FpsText>>,
) {
    acc.0 += time.delta_secs();
    acc.1 += 1;
    if acc.0 >= 0.5 {
        let fps = acc.1 as f32 / acc.0;
        *acc = (0.0, 0);
        for mut t in &mut texts {
            t.0 = format!("{fps:.0} FPS");
        }
    }
}

/// El aviso de cierre solo se ve en el menú principal.
fn show_crash(state: Res<State<GameState>>, mut texts: Query<&mut Visibility, With<CrashText>>) {
    for mut vis in &mut texts {
        vis.set_if_neq(if *state.get() == GameState::Start {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Carpeta privada de la aplicación (solo en Android).
fn data_dir() -> Option<std::path::PathBuf> {
    #[cfg(target_os = "android")]
    {
        bevy::android::ANDROID_APP.get().and_then(|app| app.internal_data_path())
    }
    #[cfg(not(target_os = "android"))]
    {
        None
    }
}

/// Guarda el mensaje de cualquier error que cierre el juego (se instala al
/// montar el juego, después de los plugins del motor, y conserva su gestor).
fn install_crash_log() {
    let Some(dir) = data_dir() else { return };
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let location = info.location().map(|l| format!(" ({}:{})", l.file(), l.line())).unwrap_or_default();
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "error desconocido".into());
        let _ = std::fs::write(dir.join("ultimo-cierre.txt"), format!("{message}{location}"));
        previous(info);
    }));
}
