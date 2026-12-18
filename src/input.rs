//! Entrada del jugador: teclado y ratón, o mando.
//!
//! Todo se traduce a [`PlayerInput`], así el resto del juego no depende del dispositivo.

use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
};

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
    /// Atacar o disparar (al pulsar).
    pub attack: bool,
    /// Apuntar con el revólver (mantener).
    pub aim: bool,
    pub reload: bool,
    /// Pasar a la siguiente arma.
    pub next_weapon: bool,
    /// Elegir arma directamente (0 = manos, 1 = palo, 2 = revólver).
    pub select_weapon: Option<u8>,
    /// Poder del reloj: detener el tiempo.
    pub power: bool,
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
            // Algo más baja que antes: la cámara se mueve con calma.
            mouse: 0.0017,
            gamepad: 2.1,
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
    scroll: Res<AccumulatedMouseScroll>,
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
    // Clic izquierdo: atacar · clic derecho: apuntar · Q: Lente · F: ritual · R: recargar.
    let mut focus = keys.pressed(KeyCode::KeyQ);
    let mut ritual = keys.pressed(KeyCode::KeyF);
    let mut interact = keys.just_pressed(KeyCode::KeyE);
    let mut swap_shoulder = keys.just_pressed(KeyCode::KeyV);
    let toggle_help = keys.just_pressed(KeyCode::F1) || keys.just_pressed(KeyCode::KeyH);
    let mut attack = mouse.just_pressed(MouseButton::Left);
    let mut aim = mouse.pressed(MouseButton::Right);
    let mut reload = keys.just_pressed(KeyCode::KeyR);
    let mut next_weapon = keys.just_pressed(KeyCode::Tab) || scroll.delta.y.abs() > 0.0;
    let mut power = keys.just_pressed(KeyCode::KeyX);
    let select_weapon = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3]
        .iter()
        .position(|k| keys.just_pressed(*k))
        .map(|i| i as u8);

    for pad in &gamepads {
        let stick = pad.left_stick();
        if stick.length() > 0.15 {
            movement += stick;
        }
        let right = pad.right_stick();
        if right.length() > 0.12 {
            look += Vec2::new(-right.x, right.y * invert) * settings.gamepad * time.delta_secs();
        }
        // L3 correr · LB Lente · LT apuntar · RT atacar · RB poder · Y ritual · X usar/recargar.
        run |= pad.pressed(GamepadButton::LeftThumb);
        crouch |= pad.pressed(GamepadButton::East);
        jump |= pad.just_pressed(GamepadButton::South);
        focus |= pad.pressed(GamepadButton::LeftTrigger);
        ritual |= pad.pressed(GamepadButton::North);
        interact |= pad.just_pressed(GamepadButton::West);
        reload |= pad.just_pressed(GamepadButton::West);
        swap_shoulder |= pad.just_pressed(GamepadButton::RightThumb);
        aim |= pad.pressed(GamepadButton::LeftTrigger2);
        attack |= pad.just_pressed(GamepadButton::RightTrigger2);
        power |= pad.just_pressed(GamepadButton::RightTrigger);
        next_weapon |= pad.just_pressed(GamepadButton::DPadRight) || pad.just_pressed(GamepadButton::DPadLeft);
    }

    // Controles táctiles.
    if touch.active {
        use crate::touch::TouchButton as B;
        movement += touch.movement;
        run |= touch.run;
        // En pantalla táctil, la misma escala que el ratón (con el ajuste de Sensibilidad).
        look += -touch.look_delta * 0.0042 * (settings.mouse / 0.0017) * Vec2::new(1.0, invert);
        crouch |= touch.crouch_toggle;
        jump |= touch.pressed(B::Jump);
        focus |= touch.held(B::Focus);
        ritual |= touch.held(B::Ritual);
        interact |= touch.pressed(B::Use);
        swap_shoulder |= touch.pressed(B::Shoulder);
        attack |= touch.pressed(B::Attack);
        next_weapon |= touch.pressed(B::Weapon);
        power |= touch.pressed(B::Power);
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
        attack,
        aim,
        reload,
        next_weapon,
        select_weapon,
        power,
    };
}
