//! Game-dream: prototipo jugable del Capítulo 1, *La casa que respira*.
//!
//! Escenario en "caja gris": formas simples con la iluminación y las mecánicas
//! reales, a la espera de los modelos y texturas definitivos.
//!
//! Módulos:
//! - `level`:       construcción del escenario (recibidor, pasillo, salón, exterior).
//! - `player`:      movimiento del mentalista en tercera persona.
//! - `camera`:      cámara al hombro y efectos de posprocesado.
//! - `corridor`:    el pasillo que se repite (bucle infinito) y sus anomalías.
//! - `lucidity`:    la Lucidez, la Lente y los refugios de luz cálida.
//! - `residents`:   los Residentes, que solo se mueven cuando no los miras.
//! - `combat`:      palo de golf, revólver y el poder del reloj (detener el tiempo).
//! - `escala`:      rendimiento en teléfonos (resolución interna reducida, FPS, registro de cierres).
//! - `interaction`: puertas y objetos con los que interactuar.
//! - `story`:       subtítulos, textos y momentos de guion.
//! - `hud`:         interfaz mínima.
//! - `touch`:       controles táctiles para móvil.
//! - `carga`:       carga por partes de los modelos 3D (origen `datos://`).
//! - `capture`:     modo de capturas automáticas para revisar el aspecto visual.

mod camera;
mod capture;
mod carga;
mod characters;
mod combat;
mod escala;
mod corridor;
mod hud;
mod icons;
mod input;
mod interaction;
mod level;
mod lucidity;
mod menu;
mod player;
mod prologue;
mod props;
mod residents;
mod story;
mod surfaces;
mod touch;

use avian3d::prelude::*;
use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PresentMode},
};

/// Estado general del juego.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    /// Esperando el primer clic para capturar el ratón.
    #[default]
    Start,
    Playing,
    Paused,
}

/// Calidad gráfica. En ordenador se elige con `GD_CALIDAD=baja|alta`.
/// En el navegador (móvil) siempre es `Low`: sin niebla volumétrica, SSAO ni TAA,
/// que WebGL2 no admite o son demasiado caros para un teléfono.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quality {
    Low,
    High,
}

impl Quality {
    fn from_env() -> Self {
        // En el navegador y en Android (teléfonos), siempre calidad baja.
        if cfg!(any(target_arch = "wasm32", target_os = "android")) {
            return Quality::Low;
        }
        match std::env::var("GD_CALIDAD").as_deref() {
            Ok("baja") | Ok("low") => Quality::Low,
            _ => Quality::High,
        }
    }
}

/// Arranca el juego (lo llaman `main.rs` en ordenador y web, y `android/` en Android).
pub fn run() {
    let capture = capture::CaptureConfig::from_env();
    let quality = Quality::from_env();

    let resolution = if capture.is_some() {
        (1280u32, 720u32)
    } else {
        (1600, 900)
    };

    let mut app = App::new();
    escala::install_crash_log(&mut app);
    app.insert_resource(ClearColor(Color::srgb(0.003, 0.004, 0.007)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.72, 0.76, 0.86),
            brightness: 9.0,
            ..default()
        })
        .insert_resource(quality);
    // El origen `datos://` (modelos que se cargan aparte) va antes que el motor.
    carga::register_source(&mut app);
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(window(resolution)),
                ..default()
            })
            .set(render_plugin()),
    )
        .add_plugins(PhysicsPlugins::default())
        .init_state::<GameState>()
        .add_plugins((
            input::InputPlugin,
            level::LevelPlugin,
            player::PlayerPlugin,
            camera::CameraPlugin,
            corridor::CorridorPlugin,
            lucidity::LucidityPlugin,
            residents::ResidentsPlugin,
            interaction::InteractionPlugin,
            story::StoryPlugin,
            hud::HudPlugin,
            touch::TouchPlugin,
            menu::MenuPlugin,
            characters::CharactersPlugin,
            props::PropsPlugin,
            prologue::ProloguePlugin,
        ))
        .add_plugins((carga::LoadingPlugin, combat::CombatPlugin, escala::ScalePlugin));

    if let Some(config) = capture {
        app.insert_resource(config).add_plugins(capture::CapturePlugin);
    } else {
        app.add_systems(Update, pause_on_escape);
    }

    app.run();
}

/// La compilación Android aplica la corrección de Mali de gfx-rs/wgpu#10264.
/// En recuperación se puede probar OpenGL ES desde fuera del motor.
fn render_plugin() -> bevy::render::RenderPlugin {
    use bevy::render::settings::{Backends, WgpuSettings};
    let mut settings = WgpuSettings::default();
    if cfg!(target_os = "android") {
        settings.backends = Some(if escala::use_gl() { Backends::GL } else { Backends::VULKAN });
    }
    bevy::render::RenderPlugin {
        render_creation: settings.into(),
        ..default()
    }
}

fn window(resolution: (u32, u32)) -> Window {
    let title = "Game-dream · Capítulo 1: La casa que respira (prototipo)".to_string();
    if cfg!(target_os = "android") {
        // En Android: pantalla completa, en horizontal (lo fija el manifiesto).
        // Fifo (vsync) es el único modo que OpenGL ES ofrece siempre.
        Window {
            title,
            present_mode: PresentMode::Fifo,
            ..default()
        }
    } else if cfg!(target_arch = "wasm32") {
        // En el navegador: ocupa toda la página y dibuja a 1 píxel por píxel CSS
        // (en un móvil con pantalla de alta densidad, eso multiplica el rendimiento).
        Window {
            title,
            canvas: Some("#juego".into()),
            fit_canvas_to_parent: true,
            prevent_default_event_handling: true,
            resolution: bevy::window::WindowResolution::default().with_scale_factor_override(1.0),
            present_mode: PresentMode::AutoVsync,
            ..default()
        }
    } else {
        Window {
            title,
            resolution: resolution.into(),
            present_mode: PresentMode::AutoVsync,
            ..default()
        }
    }
}

fn grab_cursor(cursor: &mut CursorOptions, grab: bool) {
    cursor.visible = !grab;
    cursor.grab_mode = if grab {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
}

fn pause_on_escape(
    state: Res<State<GameState>>,
    mut next: ResMut<NextState<GameState>>,
    keys: Res<ButtonInput<KeyCode>>,
    touch: Res<touch::TouchState>,
    mut cursor: Single<&mut CursorOptions>,
    mut exit: MessageWriter<AppExit>,
) {
    if keys.just_pressed(KeyCode::F10) {
        exit.write(AppExit::Success);
    }
    // En Android, el gesto o botón "atrás" también pausa (en vez de salir).
    let pause_pressed = keys.just_pressed(KeyCode::Escape)
        || keys.just_pressed(KeyCode::BrowserBack)
        || touch.pressed(touch::TouchButton::Pause);
    if *state.get() == GameState::Playing && pause_pressed {
        grab_cursor(&mut cursor, false);
        next.set(GameState::Paused);
    }
}

/// Condición: el jugador tiene el control (jugando, o en modo captura).
pub fn gameplay_active(state: Res<State<GameState>>, capture: Option<Res<capture::CaptureConfig>>) -> bool {
    capture.is_some() || *state.get() == GameState::Playing
}
