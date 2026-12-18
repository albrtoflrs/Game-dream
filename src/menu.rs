//! Menú principal y de pausa, con estilo cinematográfico.
//!
//! - Título grande en mayúsculas, letra condensada y fina, alineado a la izquierda.
//! - Una línea de lema debajo.
//! - Opciones en vertical; la seleccionada en tono cálido y subrayada.
//! - Detrás, la escena real del juego: Adrián a contraluz junto a la cristalera.
//!
//! Se maneja tocando, con el ratón, con el teclado (flechas + Intro) o con mando.

use bevy::{
    input::touch::Touches,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, MonitorSelection, PrimaryWindow, WindowMode},
};

use crate::{
    GameState,
    carga::Loading,
    hud::UiFonts,
    input::LookSettings,
    player::{HALF_HEIGHT, Motor, Player},
    touch::TouchState,
};

const INK: Color = Color::srgb(0.93, 0.92, 0.89);
const WARM: Color = Color::srgb(0.95, 0.66, 0.38);

/// Dónde está Adrián en el plano del menú (salón, a contraluz de la luna).
pub const MENU_ACTOR: Vec3 = Vec3::new(6.7, 0.0, -13.1);
pub const MENU_CAMERA: Vec3 = Vec3::new(5.55, 1.6, -11.35);
pub const MENU_LOOK_AT: Vec3 = Vec3::new(6.05, 1.45, -13.3);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Screen {
    #[default]
    Main,
    Settings,
    Controls,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Start,
    Continue,
    Resume,
    Settings,
    Controls,
    Fullscreen,
    Sensitivity,
    InvertY,
    Back,
    Quit,
}

#[derive(Resource, Default)]
struct MenuState {
    screen: Screen,
    selected: usize,
    dirty: bool,
}

#[derive(Component)]
struct MenuRoot;
#[derive(Component)]
struct MenuTitle;
#[derive(Component)]
struct MenuTagline;
#[derive(Component)]
struct MenuList;
#[derive(Component)]
struct MenuItem {
    index: usize,
    action: Action,
    enabled: bool,
}
#[derive(Component)]
struct ItemText;
#[derive(Component)]
struct ItemLine;
/// Luz de contorno que solo existe en el plano del menú.
#[derive(Component)]
struct MenuRimLight;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(MenuState {
            dirty: true,
            ..default()
        })
        .add_systems(Startup, spawn_menu.after(crate::hud::HudSetup))
        .add_systems(
            Update,
            (
                stage_menu_actor.run_if(in_state(GameState::Start)),
                (follow_loading, rebuild_items, navigate, style_items, show_menu).chain(),
            )
                .run_if(not(resource_exists::<crate::capture::CaptureConfig>)),
        )
        .add_systems(OnEnter(GameState::Paused), mark_dirty)
        .add_systems(OnEnter(GameState::Start), mark_dirty)
        ;
    }
}

/// Rehace el menú mientras avanza la carga, y selecciona "Iniciar partida" al acabar.
fn follow_loading(mut menu: ResMut<MenuState>, loading: Res<Loading>, mut shown: Local<Option<u32>>) {
    if !loading.is_changed() {
        return;
    }
    let percent = if loading.ready() { 100 } else { loading.percent() };
    if *shown != Some(percent) {
        *shown = Some(percent);
        menu.dirty = true;
        if loading.ready() && menu.screen == Screen::Main {
            menu.selected = 0;
        }
    }
}

fn mark_dirty(mut menu: ResMut<MenuState>) {
    menu.screen = Screen::Main;
    menu.selected = 0;
    menu.dirty = true;
}

fn spawn_menu(mut commands: Commands, fonts: Res<UiFonts>) {
    // Contraluz frío por detrás de Adrián, como en un retrato de cine.
    commands.spawn((
        MenuRimLight,
        SpotLight {
            color: Color::srgb(0.75, 0.85, 1.0),
            intensity: 9000.0,
            range: 8.0,
            radius: 0.2,
            inner_angle: 0.2,
            outer_angle: 0.55,
            ..default()
        },
        Transform::from_xyz(7.9, 2.9, -15.2).looking_at(MENU_ACTOR + Vec3::Y * 1.55, Vec3::Y),
        Visibility::Hidden,
    ));
    commands
        .spawn((
            MenuRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                padding: UiRect::left(percent(7)),
                ..default()
            },
            // Oscurece la izquierda para leer el menú; la derecha deja ver la escena.
            BackgroundGradient(vec![
                LinearGradient::to_right(vec![
                    ColorStop::new(Color::srgba(0.01, 0.014, 0.02, 0.94), percent(0)),
                    ColorStop::new(Color::srgba(0.01, 0.016, 0.024, 0.78), percent(32)),
                    ColorStop::new(Color::srgba(0.01, 0.02, 0.03, 0.0), percent(70)),
                ])
                .into(),
            ]),
            GlobalZIndex(20),
            Visibility::Hidden,
        ))
        .with_children(|root| {
            root.spawn((
                MenuTitle,
                Text::new(""),
                TextFont {
                    font: FontSource::Handle(fonts.condensed_light.clone()),
                    font_size: 64.0.into(),
                    ..default()
                },
                TextColor(INK),
            ));
            root.spawn((
                MenuTagline,
                Text::new(""),
                TextFont {
                    font_size: 12.0.into(),
                    ..default()
                },
                TextColor(INK.with_alpha(0.5)),
                Node {
                    margin: UiRect::new(px(2), px(0), px(2), px(30)),
                    max_width: px(420),
                    ..default()
                },
            ));
            root.spawn((
                MenuList,
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(6),
                    ..default()
                },
            ));
        });
}

/// Qué opciones hay en cada pantalla.
fn items_for(
    state: GameState,
    screen: Screen,
    look: &LookSettings,
    fullscreen: bool,
    loading: &Loading,
) -> Vec<(String, Action, bool)> {
    let web = cfg!(target_arch = "wasm32");
    let full = if fullscreen { "Salir de pantalla completa" } else { "Pantalla completa" };
    let mut items: Vec<(String, Action, bool)> = match (state, screen) {
        (_, Screen::Settings) => vec![
            (format!("Sensibilidad · {}", sensitivity_name(look.mouse)), Action::Sensitivity, true),
            (
                format!("Invertir vertical · {}", if look.invert_y { "Sí" } else { "No" }),
                Action::InvertY,
                true,
            ),
            ("Volver".into(), Action::Back, true),
        ],
        (_, Screen::Controls) => vec![("Volver".into(), Action::Back, true)],
        (GameState::Paused, Screen::Main) => vec![
            ("Continuar".into(), Action::Resume, true),
            ("Ajustes".into(), Action::Settings, true),
            ("Controles".into(), Action::Controls, true),
            (full.into(), Action::Fullscreen, true),
        ],
        (_, Screen::Main) => vec![
            if loading.ready() {
                ("Iniciar partida".into(), Action::Start, true)
            } else {
                // Los modelos aún se están descargando (carga por partes).
                (format!("Cargando la casa… {} %", loading.percent()), Action::Start, false)
            },
            // Aún no hay partidas guardadas.
            ("Continuar".into(), Action::Continue, false),
            ("Ajustes".into(), Action::Settings, true),
            ("Controles".into(), Action::Controls, true),
            (full.into(), Action::Fullscreen, true),
        ],
    };
    if screen == Screen::Main && !web {
        items.push(("Salir".into(), Action::Quit, true));
    }
    items
}

fn sensitivity_name(mouse: f32) -> &'static str {
    if mouse < 0.0014 {
        "Baja"
    } else if mouse > 0.0021 {
        "Alta"
    } else {
        "Media"
    }
}

fn texts_for(state: GameState, screen: Screen, touch: bool) -> (&'static str, &'static str) {
    match (state, screen) {
        (_, Screen::Settings) => ("AJUSTES", "Ajusta la cámara a tu mano."),
        (_, Screen::Controls) if touch || cfg!(target_arch = "wasm32") => (
            "CONTROLES",
            "Mitad izquierda: moverte · Mitad derecha: mirar.\n\
             Botón grande: golpear o disparar · Arriba: cambiar de arma.\n\
             Ojo: Lente (mantener) · Reloj: ritual (mantener, quieto) · Reloj tachado: detener el tiempo.\n\
             Flechas: saltar y agacharte · Usar aparece cuando hay algo cerca.",
        ),
        (_, Screen::Controls) => (
            "CONTROLES",
            "WASD: moverte · Ratón: mirar · Mayús: correr · Ctrl: agacharte · Espacio: saltar.\n\
             Clic izquierdo: golpear o disparar · Clic derecho: apuntar · R: recargar · Tab o 1-3: arma.\n\
             X: detener el tiempo · Q (mantener): Lente · F (mantener): ritual del reloj.\n\
             E: usar · V: cambiar de hombro · Esc: pausa · H: ayuda en pantalla.",
        ),
        (GameState::Paused, _) => ("PAUSA", "La casa espera."),
        _ => ("LA CASA QUE RESPIRA", "Capítulo 1 · Todo en su sitio. Demasiado en su sitio."),
    }
}

#[allow(clippy::too_many_arguments)]
fn rebuild_items(
    mut commands: Commands,
    mut menu: ResMut<MenuState>,
    state: Res<State<GameState>>,
    look: Res<LookSettings>,
    touch: Res<TouchState>,
    fonts: Res<UiFonts>,
    loading: Res<Loading>,
    windows: Query<&Window, With<PrimaryWindow>>,
    lists: Query<(Entity, Option<&Children>), With<MenuList>>,
    mut title: Query<&mut Text, (With<MenuTitle>, Without<MenuTagline>)>,
    mut tagline: Query<&mut Text, (With<MenuTagline>, Without<MenuTitle>)>,
) {
    if !menu.dirty {
        return;
    }
    menu.dirty = false;
    let state = *state.get();
    let fullscreen = windows.single().is_ok_and(|w| !matches!(w.mode, WindowMode::Windowed));
    let items = items_for(state, menu.screen, &look, fullscreen, &loading);
    menu.selected = menu.selected.min(items.len().saturating_sub(1));

    let (t, tag) = texts_for(state, menu.screen, touch.active);
    for mut text in &mut title {
        text.0 = t.to_string();
    }
    for mut text in &mut tagline {
        text.0 = tag.to_string();
    }

    for (list, children) in &lists {
        if let Some(children) = children {
            for child in children.iter() {
                commands.entity(child).despawn();
            }
        }
        commands.entity(list).with_children(|l| {
            for (index, (label, action, enabled)) in items.iter().cloned().enumerate() {
                l.spawn((
                    MenuItem { index, action, enabled },
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_self: AlignSelf::FlexStart,
                        padding: UiRect::vertical(px(4)),
                        row_gap: px(3),
                        ..default()
                    },
                ))
                .with_children(|item| {
                    item.spawn((
                        ItemText,
                        Text::new(label),
                        TextFont {
                            font: FontSource::Handle(fonts.condensed.clone()),
                            font_size: 18.0.into(),
                            ..default()
                        },
                        TextColor(INK),
                    ));
                    item.spawn((
                        ItemLine,
                        Node {
                            width: percent(100),
                            height: px(1),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                    ));
                });
            }
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn navigate(
    mut menu: ResMut<MenuState>,
    mut next: ResMut<NextState<GameState>>,
    state: Res<State<GameState>>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    gamepads: Query<&Gamepad>,
    items: Query<(&MenuItem, &ComputedNode, &UiGlobalTransform)>,
    mut windows: Query<(&mut Window, &mut CursorOptions), With<PrimaryWindow>>,
    mut look: ResMut<LookSettings>,
    mut touch_state: ResMut<TouchState>,
    mut exit: MessageWriter<AppExit>,
    mut last_cursor: Local<Option<Vec2>>,
) {
    let state_now = *state.get();
    if state_now == GameState::Playing {
        return;
    }
    let Ok((mut window, mut cursor)) = windows.single_mut() else { return };
    let scale = window.scale_factor();
    let count = items.iter().count();
    if count == 0 {
        return;
    }

    // Elemento bajo un punto de la pantalla (coordenadas lógicas).
    let hit = |p: Vec2| -> Option<(usize, Action, bool)> {
        let p = p * scale;
        items.iter().find_map(|(item, node, tf)| {
            let half = node.size() * 0.5 + Vec2::new(14.0, 6.0) * scale;
            let c = tf.translation;
            ((p - c).abs().cmple(half).all()).then_some((item.index, item.action, item.enabled))
        })
    };

    let mut activate: Option<(Action, bool)> = None; // (acción, desde táctil)

    // Ratón: pasar por encima selecciona; clic activa.
    if let Some(pos) = window.cursor_position() {
        if *last_cursor != Some(pos) {
            *last_cursor = Some(pos);
            if let Some((i, _, true)) = hit(pos) {
                menu.selected = i;
            }
        }
        if mouse.just_pressed(MouseButton::Left) {
            if let Some((i, action, true)) = hit(pos) {
                menu.selected = i;
                activate = Some((action, false));
            }
        }
    }
    // Táctil: tocar activa.
    for t in touches.iter_just_pressed() {
        touch_state.active = true;
        if let Some((i, action, true)) = hit(t.position()) {
            menu.selected = i;
            activate = Some((action, true));
        }
    }
    // Teclado y mando.
    let mut step = 0i32;
    let mut confirm = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space);
    let mut back = keys.just_pressed(KeyCode::Escape);
    if keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::KeyS) {
        step = 1;
    }
    if keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::KeyW) {
        step = -1;
    }
    for pad in &gamepads {
        if pad.just_pressed(GamepadButton::DPadDown) {
            step = 1;
        }
        if pad.just_pressed(GamepadButton::DPadUp) {
            step = -1;
        }
        confirm |= pad.just_pressed(GamepadButton::South);
        back |= pad.just_pressed(GamepadButton::East) || pad.just_pressed(GamepadButton::Start);
    }
    if step != 0 {
        // Saltar las opciones desactivadas.
        let enabled: Vec<usize> = {
            let mut v: Vec<(usize, bool)> = items.iter().map(|(i, _, _)| (i.index, i.enabled)).collect();
            v.sort();
            v.into_iter().filter(|(_, e)| *e).map(|(i, _)| i).collect()
        };
        if let Some(pos) = enabled.iter().position(|i| *i == menu.selected) {
            let n = enabled.len() as i32;
            menu.selected = enabled[((pos as i32 + step).rem_euclid(n)) as usize];
        } else if let Some(first) = enabled.first() {
            menu.selected = *first;
        }
    }
    if confirm && activate.is_none() {
        if let Some((item, _, _)) = items.iter().find(|(i, _, _)| i.index == menu.selected && i.enabled) {
            activate = Some((item.action, false));
        }
    }
    if back && activate.is_none() {
        activate = Some(match (state_now, menu.screen) {
            (_, Screen::Settings | Screen::Controls) => (Action::Back, false),
            (GameState::Paused, Screen::Main) => (Action::Resume, false),
            _ => return,
        });
    }

    let Some((action, from_touch)) = activate else { return };
    match action {
        Action::Start | Action::Resume => {
            // Con ratón, capturarlo para mirar; en táctil no hace falta.
            if !from_touch {
                cursor.visible = false;
                cursor.grab_mode = CursorGrabMode::Locked;
            }
            next.set(GameState::Playing);
        }
        Action::Continue => {}
        Action::Settings => {
            menu.screen = Screen::Settings;
            menu.selected = 0;
            menu.dirty = true;
        }
        Action::Controls => {
            menu.screen = Screen::Controls;
            menu.selected = 0;
            menu.dirty = true;
        }
        Action::Back => {
            menu.selected = if menu.screen == Screen::Settings { 2 } else { 3 };
            menu.screen = Screen::Main;
            menu.dirty = true;
        }
        Action::Fullscreen => {
            window.mode = if matches!(window.mode, WindowMode::Windowed) {
                WindowMode::BorderlessFullscreen(MonitorSelection::Current)
            } else {
                WindowMode::Windowed
            };
            menu.dirty = true;
        }
        Action::Sensitivity => {
            let (mouse, pad) = match sensitivity_name(look.mouse) {
                "Baja" => (0.0017, 2.1),
                "Media" => (0.0025, 2.9),
                _ => (0.0012, 1.6),
            };
            look.mouse = mouse;
            look.gamepad = pad;
            menu.dirty = true;
        }
        Action::InvertY => {
            look.invert_y = !look.invert_y;
            menu.dirty = true;
        }
        Action::Quit => {
            exit.write(AppExit::Success);
        }
    }
}

fn style_items(
    time: Res<Time>,
    menu: Res<MenuState>,
    items: Query<(&MenuItem, &Children)>,
    mut texts: Query<&mut TextColor, With<ItemText>>,
    mut lines: Query<&mut BackgroundColor, With<ItemLine>>,
) {
    let breath = 0.85 + 0.15 * (time.elapsed_secs() * 2.0).sin();
    for (item, children) in &items {
        let selected = item.index == menu.selected && item.enabled;
        for child in children.iter() {
            if let Ok(mut color) = texts.get_mut(child) {
                color.0 = if !item.enabled {
                    INK.with_alpha(0.28)
                } else if selected {
                    WARM
                } else {
                    INK.with_alpha(0.82)
                };
            }
            if let Ok(mut bg) = lines.get_mut(child) {
                bg.0 = if selected { WARM.with_alpha(0.8 * breath) } else { Color::NONE };
            }
        }
    }
}

fn show_menu(
    state: Res<State<GameState>>,
    mut roots: Query<&mut Visibility, (With<MenuRoot>, Without<MenuRimLight>)>,
    mut rim: Query<&mut Visibility, (With<MenuRimLight>, Without<MenuRoot>)>,
) {
    let visible = *state.get() != GameState::Playing;
    for mut vis in &mut roots {
        vis.set_if_neq(if visible { Visibility::Inherited } else { Visibility::Hidden });
    }
    let on_title = *state.get() == GameState::Start;
    for mut vis in &mut rim {
        vis.set_if_neq(if on_title { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// En el menú, Adrián posa junto a la cristalera, mirando a cámara.
fn stage_menu_actor(mut players: Query<(&mut Transform, &mut Motor), With<Player>>) {
    for (mut tf, mut motor) in &mut players {
        tf.translation = MENU_ACTOR + Vec3::Y * (HALF_HEIGHT + 0.02);
        let to_cam = (MENU_CAMERA - MENU_ACTOR).with_y(0.0).normalize_or_zero();
        tf.rotation = Quat::from_rotation_y(f32::atan2(-to_cam.x, -to_cam.z) + 0.35);
        motor.velocity = Vec3::ZERO;
        // En el menú no hay física: que la animación sepa que está de pie en el suelo.
        motor.grounded = true;
    }
}

