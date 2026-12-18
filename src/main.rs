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
//! - `interaction`: puertas y objetos con los que interactuar.
//! - `story`:       subtítulos, textos y momentos de guion.
//! - `hud`:         interfaz mínima.
//! - `touch`:       controles táctiles para móvil.
//! - `capture`:     modo de capturas automáticas para revisar el aspecto visual.

mod camera;
mod capture;
mod corridor;
mod hud;
mod icons;
mod input;
mod interaction;
mod level;
mod lucidity;
mod player;
mod residents;
mod story;
mod touch;

use avian3d::prelude::*;
use bevy::{
    input::touch::Touches,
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
        if cfg!(target_arch = "wasm32") {
            return Quality::Low;
        }
        match std::env::var("GD_CALIDAD").as_deref() {
            Ok("baja") | Ok("low") => Quality::Low,
            _ => Quality::High,
        }
    }
}

fn main() {
    let capture = capture::CaptureConfig::from_env();
    let quality = Quality::from_env();

    let resolution = if capture.is_some() {
        (1280u32, 720u32)
    } else {
        (1600, 900)
    };

    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.003, 0.004, 0.007)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.55, 0.62, 0.85),
            brightness: 24.0,
            ..default()
        })
        .insert_resource(quality)
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(window(resolution)),
            ..default()
        }))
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
        ));

    if let Some(config) = capture {
        app.insert_resource(config).add_plugins(capture::CapturePlugin);
    } else {
        app.add_systems(Update, (start_on_click, pause_on_escape, resume_on_click));
    }

    app.run();
}

fn window(resolution: (u32, u32)) -> Window {
    let title = "Game-dream · Capítulo 1: La casa que respira (prototipo)".to_string();
    if cfg!(target_arch = "wasm32") {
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

/// Primer clic: empieza la partida y captura el ratón.
fn start_on_click(
    state: Res<State<GameState>>,
    mut next: ResMut<NextState<GameState>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    touches: Res<Touches>,
    mut cursor: Single<&mut CursorOptions>,
) {
    if *state.get() != GameState::Start {
        return;
    }
    if touches.any_just_pressed() {
        next.set(GameState::Playing);
    } else if mouse.just_pressed(MouseButton::Left)
        || keys.just_pressed(KeyCode::Enter)
        || keys.just_pressed(KeyCode::Space)
    {
        grab_cursor(&mut cursor, true);
        next.set(GameState::Playing);
    }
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
    let pause_pressed = keys.just_pressed(KeyCode::Escape) || touch.pressed(touch::TouchButton::Pause);
    if *state.get() == GameState::Playing && pause_pressed {
        grab_cursor(&mut cursor, false);
        next.set(GameState::Paused);
    }
}

fn resume_on_click(
    state: Res<State<GameState>>,
    mut next: ResMut<NextState<GameState>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut cursor: Single<&mut CursorOptions>,
) {
    if *state.get() != GameState::Paused {
        return;
    }
    if touches.any_just_pressed() {
        next.set(GameState::Playing);
    } else if mouse.just_pressed(MouseButton::Left) {
        grab_cursor(&mut cursor, true);
        next.set(GameState::Playing);
    }
}

/// Condición: el jugador tiene el control (jugando, o en modo captura).
pub fn gameplay_active(state: Res<State<GameState>>, capture: Option<Res<capture::CaptureConfig>>) -> bool {
    capture.is_some() || *state.get() == GameState::Playing
}
