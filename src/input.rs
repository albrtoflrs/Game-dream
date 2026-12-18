//! Entrada del jugador: teclado y ratón, o mando.
//!
//! Todo se traduce a [`PlayerInput`], así el resto del juego no depende del dispositivo.

use bevy::{input::mouse::AccumulatedMouseMotion, prelude::*};

use crate::gameplay_active;

/// Acciones del jugador en este fotograma.
#[derive(Resource, Default, Debug, Clone)]
pub struct PlayerInput {
    /// Movimiento deseado: x = derecha, y = adelante. Longitud máxima 1.
    pub movement: Vec2,
    /// Giro de cámara en radianes para este fotograma (x = guiñada, y = cabeceo).
    pub look: Vec2,
    pub run: bool,
    pub crouch: bool,
    pub jump: bool,
    /// Lente de percepción (mantener).
    pub focus: bool,
    /// Ritual de Adrián: tocar el reloj cuatro veces (mantener).
    pub ritual: bool,
    pub interact: bool,
    pub swap_shoulder: bool,
    pub toggle_help: bool,
}

/// Sensibilidad de la cámara.
#[derive(Resource)]
pub struct LookSettings {
    pub mouse: f32,
    pub gamepad: f32,
    pub invert_y: bool,
}

impl Default for LookSettings {
    fn default() -> Self {
        Self {
            mouse: 0.0022,
            gamepad: 2.6,
            invert_y: false,
        }
    }
}

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerInput>()
            .init_resource::<LookSettings>()
            .add_systems(PreUpdate, read_input.after(bevy::input::InputSystems));
    }
}

pub fn read_input(
    mut out: ResMut<PlayerInput>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    gamepads: Query<&Gamepad>,
    settings: Res<LookSettings>,
    time: Res<Time>,
    active: Option<Res<crate::capture::CaptureConfig>>,
    state: Res<State<crate::GameState>>,
    touch: Res<crate::touch::TouchState>,
) {
    // En modo captura el guion controla todo: no hay entrada.
    if !gameplay_active(state, active) {
        *out = PlayerInput::default();
        return;
    }

    let mut movement = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        movement.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        movement.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        movement.x += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        movement.x -= 1.0;
    }

    let invert = if settings.invert_y { -1.0 } else { 1.0 };
    let mut look = -motion.delta * settings.mouse;
    look.y *= invert;

    let mut run = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    let mut crouch = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::KeyC);
    let mut jump = keys.just_pressed(KeyCode::Space);
    let mut focus = mouse.pressed(MouseButton::Right);
    let mut ritual = keys.pressed(KeyCode::KeyR);
    let mut interact = keys.just_pressed(KeyCode::KeyE) || mouse.just_pressed(MouseButton::Left);
    let mut swap_shoulder = keys.just_pressed(KeyCode::KeyV);
    let toggle_help = keys.just_pressed(KeyCode::F1) || keys.just_pressed(KeyCode::KeyH);

    for pad in &gamepads {
        let stick = pad.left_stick();
        if stick.length() > 0.15 {
            movement += stick;
        }
        let right = pad.right_stick();
        if right.length() > 0.12 {
            look += Vec2::new(-right.x, right.y * invert) * settings.gamepad * time.delta_secs();
        }
        run |= pad.pressed(GamepadButton::LeftThumb) || pad.pressed(GamepadButton::LeftTrigger);
        crouch |= pad.pressed(GamepadButton::East);
        jump |= pad.just_pressed(GamepadButton::South);
        focus |= pad.pressed(GamepadButton::LeftTrigger2);
        ritual |= pad.pressed(GamepadButton::North);
        interact |= pad.just_pressed(GamepadButton::West);
        swap_shoulder |= pad.just_pressed(GamepadButton::RightThumb);
    }

    // Controles táctiles.
    if touch.active {
        use crate::touch::TouchButton as B;
        movement += touch.movement;
        run |= touch.run;
        look += -touch.look_delta * 0.0055 * Vec2::new(1.0, invert);
        crouch |= touch.crouch_toggle;
        jump |= touch.pressed(B::Jump);
        focus |= touch.held(B::Focus);
        ritual |= touch.held(B::Ritual);
        interact |= touch.pressed(B::Use);
        swap_shoulder |= touch.pressed(B::Shoulder);
    }

    *out = PlayerInput {
        movement: movement.clamp_length_max(1.0),
        look,
        run,
        crouch,
        jump,
        focus,
        ritual,
        interact,
        swap_shoulder,
        toggle_help,
    };
}
