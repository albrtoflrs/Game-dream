//! Controles táctiles para móvil.
//!
//! - Mitad izquierda de la pantalla: joystick virtual (aparece donde pones el dedo).
//!   Llevarlo hasta el borde hace correr.
//! - Mitad derecha: arrastrar para mirar.
//! - Botones a la derecha: Atacar (el grande), Lente (mantener), Saltar,
//!   Agacharse (alternar), Ritual (mantener), Poder del reloj y Usar (solo cuando
//!   hay algo cerca). Arriba a la derecha: Arma, Hombro y Pausa.
//!
//! Admite varios dedos a la vez (moverse, mirar y mantener la Lente).

use std::collections::HashMap;

use bevy::{input::touch::Touches, prelude::*, window::PrimaryWindow};

/// Botones táctiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TouchButton {
    Attack,
    Weapon,
    Power,
    Use,
    Focus,
    Jump,
    Crouch,
    Ritual,
    Shoulder,
    Pause,
}

impl TouchButton {
    pub const ALL: [TouchButton; 10] = [
        TouchButton::Attack,
        TouchButton::Weapon,
        TouchButton::Power,
        TouchButton::Use,
        TouchButton::Focus,
        TouchButton::Jump,
        TouchButton::Crouch,
        TouchButton::Ritual,
        TouchButton::Shoulder,
        TouchButton::Pause,
    ];

    pub fn icon(self) -> crate::icons::Icon {
        use crate::icons::Icon;
        match self {
            // El icono de Atacar y de Arma cambia con el arma (lo decide la interfaz).
            TouchButton::Attack => Icon::Strike,
            TouchButton::Weapon => Icon::Hand,
            TouchButton::Power => Icon::StopTime,
            TouchButton::Use => Icon::Use,
            TouchButton::Focus => Icon::Eye,
            TouchButton::Jump => Icon::Jump,
            TouchButton::Crouch => Icon::Crouch,
            TouchButton::Ritual => Icon::Watch,
            TouchButton::Shoulder => Icon::Shoulder,
            TouchButton::Pause => Icon::Pause,
        }
    }

    /// Disposición en arco alrededor del pulgar derecho: (centro medido desde el
    /// borde derecho, centro medido desde el borde inferior o superior, diámetro,
    /// anclado arriba). En píxeles lógicos.
    pub fn layout(self) -> (f32, f32, f32, bool) {
        match self {
            TouchButton::Attack => (84.0, 92.0, 86.0, false),
            TouchButton::Jump => (190.0, 46.0, 52.0, false),
            TouchButton::Crouch => (200.0, 118.0, 46.0, false),
            TouchButton::Focus => (170.0, 186.0, 56.0, false),
            TouchButton::Ritual => (88.0, 212.0, 52.0, false),
            TouchButton::Power => (250.0, 168.0, 48.0, false),
            TouchButton::Use => (254.0, 70.0, 60.0, false),
            TouchButton::Weapon => (104.0, 36.0, 44.0, true),
            TouchButton::Shoulder => (44.0, 84.0, 40.0, true),
            TouchButton::Pause => (44.0, 36.0, 40.0, true),
        }
    }

    /// Rectángulo (mín, máx) en coordenadas de ventana (origen arriba a la izquierda).
    pub fn rect(self, window: Vec2) -> (Vec2, Vec2) {
        let (cx, cy, size, top) = self.layout();
        let center = Vec2::new(window.x - cx, if top { cy } else { window.y - cy });
        (center - size * 0.5, center + size * 0.5)
    }

    fn contains(self, window: Vec2, p: Vec2) -> bool {
        let (min, max) = self.rect(window);
        let pad = 8.0;
        p.x >= min.x - pad && p.x <= max.x + pad && p.y >= min.y - pad && p.y <= max.y + pad
    }
}

/// Qué hace cada dedo.
#[derive(Debug, Clone, Copy)]
enum Role {
    Stick { origin: Vec2 },
    Look,
    Button(TouchButton),
}

/// Estado de los controles táctiles (lo lee `input.rs`).
#[derive(Resource, Default, Debug)]
pub struct TouchState {
    /// Se ha usado la pantalla táctil al menos una vez: mostrar los controles.
    pub active: bool,
    pub movement: Vec2,
    pub run: bool,
    pub look_delta: Vec2,
    pub held: Vec<TouchButton>,
    pub pressed: Vec<TouchButton>,
    pub crouch_toggle: bool,
    /// Joystick visible: (origen, posición del mando).
    pub stick: Option<(Vec2, Vec2)>,
    /// El botón Usar solo existe cuando hay algo con lo que interactuar.
    pub use_enabled: bool,
    roles: HashMap<u64, Role>,
}

impl TouchState {
    pub fn held(&self, b: TouchButton) -> bool {
        self.held.contains(&b)
    }
    pub fn pressed(&self, b: TouchButton) -> bool {
        self.pressed.contains(&b)
    }
}

pub const STICK_RADIUS: f32 = 58.0;

pub struct TouchPlugin;

impl Plugin for TouchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TouchState>().add_systems(
            PreUpdate,
            read_touches
                .after(bevy::input::InputSystems)
                .before(crate::input::read_input),
        );
    }
}

fn read_touches(
    touches: Res<Touches>,
    mut state: ResMut<TouchState>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    let Ok(window) = windows.single() else { return };
    let size = Vec2::new(window.width(), window.height());

    state.pressed.clear();
    state.look_delta = Vec2::ZERO;

    for touch in touches.iter_just_pressed() {
        state.active = true;
        let p = touch.position();
        let use_enabled = state.use_enabled;
        let role = TouchButton::ALL
            .into_iter()
            .filter(|b| *b != TouchButton::Use || use_enabled)
            .find(|b| b.contains(size, p))
            .map(Role::Button)
            .unwrap_or(if p.x < size.x * 0.45 {
                Role::Stick { origin: p }
            } else {
                Role::Look
            });
        if let Role::Button(b) = role {
            state.pressed.push(b);
            if b == TouchButton::Crouch {
                state.crouch_toggle = !state.crouch_toggle;
            }
        }
        state.roles.insert(touch.id(), role);
    }
    for touch in touches.iter_just_released().chain(touches.iter_just_canceled()) {
        state.roles.remove(&touch.id());
    }

    let mut movement = Vec2::ZERO;
    let mut run = false;
    let mut stick = None;
    let mut held = Vec::new();
    for touch in touches.iter() {
        let Some(role) = state.roles.get(&touch.id()).copied() else { continue };
        match role {
            Role::Stick { origin } => {
                let offset = touch.position() - origin;
                let raw = offset / STICK_RADIUS;
                // En pantalla, "arriba" es y negativa; en el juego, adelante.
                movement = Vec2::new(raw.x, -raw.y).clamp_length_max(1.0);
                run = raw.length() > 1.3 && -raw.y > 0.5;
                stick = Some((origin, origin + offset.clamp_length_max(STICK_RADIUS)));
            }
            Role::Look => {
                state.look_delta += touch.delta();
            }
            Role::Button(b) => held.push(b),
        }
    }
    // Zona muerta pequeña para no caminar por accidente.
    if movement.length() < 0.12 {
        movement = Vec2::ZERO;
    }
    state.movement = movement;
    state.run = run;
    state.stick = stick;
    state.held = held;
}
