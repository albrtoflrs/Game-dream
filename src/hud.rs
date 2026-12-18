//! Interfaz: mínima, limpia y en silencio.
//!
//! Principios:
//! - Nada en pantalla que no haga falta en ese momento.
//! - Trazos finos (iconos dibujados a medida), blanco roto y un único acento cálido.
//! - La Lucidez es la esfera del reloj de Adrián: cuatro marcas que se apagan.
//! - En móvil, el botón Usar solo aparece cuando hay algo que usar.

use bevy::prelude::*;

use crate::{
    GameState,
    icons::{Icon, Icons},
    input::PlayerInput,
    interaction::Focused,
    lucidity::Lucidity,
    player::{Motor, Player},
    story::{Fade, Narrative},
    touch::{STICK_RADIUS, TouchButton, TouchState},
};

/// Blanco roto de la interfaz.
const INK: Color = Color::srgb(0.93, 0.92, 0.89);
/// Acento cálido (la luz de los refugios).
const WARM: Color = Color::srgb(0.95, 0.78, 0.55);

fn ink(a: f32) -> Color {
    INK.with_alpha(a)
}

#[derive(Component)]
struct DialTick(usize);
#[derive(Component)]
struct DialRing;
#[derive(Component)]
struct PromptRow;
#[derive(Component)]
struct PromptLabel;
#[derive(Component)]
struct SubtitleSpeaker;
#[derive(Component)]
struct SubtitleText;
#[derive(Component)]
struct HintText;
#[derive(Component)]
struct TitleKicker;
#[derive(Component)]
struct TitleMain;
#[derive(Component)]
struct TitleRule;
#[derive(Component)]
struct FadeOverlay;
#[derive(Component)]
struct FocusReticle;
#[derive(Component)]
struct HelpPanel;
#[derive(Component)]
struct MenuOverlay;
#[derive(Component)]
struct MenuKicker;
#[derive(Component)]
struct MenuTitle;
#[derive(Component)]
struct MenuAction;
#[derive(Component)]
struct MenuFoot;
#[derive(Component)]
struct TouchButtonUi(TouchButton);
#[derive(Component)]
struct TouchIcon(TouchButton);
#[derive(Component)]
struct UseLabel;
#[derive(Component)]
struct StickBase;
#[derive(Component)]
struct StickKnob;
#[derive(Component)]
struct RotateHint;

/// Tipografía de los rótulos (Cormorant Garamond). El resto usa Inter,
/// instalada como fuente por defecto.
#[derive(Resource)]
struct TitleFont(Handle<Font>);

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (load_assets, spawn_hud).chain()).add_systems(
            Update,
            (
                update_dial,
                update_prompt,
                update_texts,
                update_fade,
                update_menu,
                toggle_help,
                update_touch_ui,
            ),
        );
    }
}

/// Fuentes con tildes y eñes (licencia OFL) e iconos dibujados por código.
fn load_assets(mut commands: Commands, mut fonts: ResMut<Assets<Font>>, mut images: ResMut<Assets<Image>>) {
    let inter = Font::from_bytes(include_bytes!("../assets/fuentes/Inter.ttf").to_vec());
    // Sustituye la fuente por defecto de Bevy (que no tiene tildes).
    let _ = fonts.insert(&Handle::<Font>::default(), inter);
    let title = fonts.add(Font::from_bytes(
        include_bytes!("../assets/fuentes/CormorantGaramond.ttf").to_vec(),
    ));
    commands.insert_resource(TitleFont(title));
    commands.insert_resource(crate::icons::build(&mut images));
}

fn sans(size: f32) -> TextFont {
    TextFont {
        font_size: size.into(),
        ..default()
    }
}

fn serif(handle: &Handle<Font>, size: f32) -> TextFont {
    TextFont {
        font: FontSource::Handle(handle.clone()),
        font_size: size.into(),
        ..default()
    }
}

fn shadow() -> TextShadow {
    TextShadow {
        offset: Vec2::new(0.0, 1.5),
        color: Color::srgba(0.0, 0.0, 0.0, 0.65),
    }
}

/// Línea fina horizontal.
fn rule(width: f32, alpha: f32) -> impl Bundle {
    (
        Node {
            width: px(width),
            height: px(1),
            ..default()
        },
        BackgroundColor(ink(alpha)),
    )
}

fn spawn_hud(mut commands: Commands, title: Res<TitleFont>, icons: Res<Icons>) {
    // --- Lucidez: la esfera del reloj (arriba a la izquierda) -----------------
    const DIAL: f32 = 46.0;
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: px(28),
            top: px(24),
            column_gap: px(12),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn(Node {
                width: px(DIAL),
                height: px(DIAL),
                ..default()
            })
            .with_children(|dial| {
                dial.spawn((
                    DialRing,
                    ImageNode {
                        image: icons.get(Icon::Ring),
                        color: ink(0.35),
                        ..default()
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        width: percent(100),
                        height: percent(100),
                        ..default()
                    },
                ));
                // Cuatro marcas: 12, 3, 6 y 9.
                let mid = DIAL * 0.5;
                for i in 0..4 {
                    let (w, h) = if i % 2 == 0 { (2.0, 9.0) } else { (9.0, 2.0) };
                    let mut node = Node {
                        position_type: PositionType::Absolute,
                        width: px(w),
                        height: px(h),
                        ..default()
                    };
                    match i {
                        0 => (node.left, node.top) = (px(mid - 1.0), px(5)),
                        1 => (node.right, node.top) = (px(5), px(mid - 1.0)),
                        2 => (node.left, node.bottom) = (px(mid - 1.0), px(5)),
                        _ => (node.left, node.top) = (px(5), px(mid - 1.0)),
                    }
                    dial.spawn((DialTick(i), node, BackgroundColor(ink(0.9))));
                }
                dial.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(mid - 1.5),
                        top: px(mid - 1.5),
                        width: px(3),
                        height: px(3),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(ink(0.6)),
                ));
            });
            row.spawn((Text::new("Lucidez"), sans(12.0), TextColor(ink(0.55)), shadow()));
        });

    // --- Retícula de la Lente --------------------------------------------------
    commands.spawn((
        FocusReticle,
        ImageNode {
            image: icons.get(Icon::Ring),
            color: Color::NONE,
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            top: percent(50),
            width: px(22),
            height: px(22),
            margin: UiRect::all(px(-11)),
            ..default()
        },
    ));

    // --- Aviso de interacción (teclado): [E] Abrir -----------------------------
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            top: percent(58),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|c| {
            c.spawn((
                PromptRow,
                Node {
                    column_gap: px(10),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Visibility::Hidden,
            ))
            .with_children(|row| {
                row.spawn((
                    Node {
                        width: px(24),
                        height: px(24),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(4)),
                        ..default()
                    },
                    BorderColor::all(ink(0.6)),
                ))
                .with_children(|k| {
                    k.spawn((Text::new("E"), sans(12.0), TextColor(ink(0.9))));
                });
                row.spawn((PromptLabel, Text::new(""), sans(15.0), TextColor(ink(0.9)), shadow()));
            });
        });

    // --- Subtítulos ------------------------------------------------------------
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            bottom: px(36),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(6),
            padding: UiRect::horizontal(px(220)),
            ..default()
        })
        .with_children(|col| {
            col.spawn((SubtitleSpeaker, Text::new(""), sans(11.0), TextColor(WARM), shadow()));
            col.spawn((
                SubtitleText,
                Text::new(""),
                sans(19.0),
                TextColor(INK),
                TextLayout::justify(Justify::Center),
                shadow(),
            ));
        });

    // --- Pista (arriba, centrada) ----------------------------------------------
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            top: px(30),
            justify_content: JustifyContent::Center,
            padding: UiRect::horizontal(px(140)),
            ..default()
        })
        .with_children(|row| {
            row.spawn((
                HintText,
                Text::new(""),
                sans(13.0),
                TextColor(ink(0.0)),
                TextLayout::justify(Justify::Center),
                shadow(),
            ));
        });

    // --- Rótulo de capítulo ----------------------------------------------------
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            top: percent(36),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(14),
            ..default()
        })
        .with_children(|col| {
            col.spawn((TitleKicker, Text::new(""), sans(12.0), TextColor(ink(0.0))));
            col.spawn((TitleRule, rule(36.0, 0.0)));
            col.spawn((TitleMain, Text::new(""), serif(&title.0, 56.0), TextColor(ink(0.0)), shadow()));
        });

    // --- Controles táctiles ----------------------------------------------------
    for button in TouchButton::ALL {
        let (cx, cy, size, top) = button.layout();
        let mut node = Node {
            position_type: PositionType::Absolute,
            right: px(cx - size * 0.5),
            width: px(size),
            height: px(size),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::MAX,
            ..default()
        };
        if top {
            node.top = px(cy - size * 0.5);
        } else {
            node.bottom = px(cy - size * 0.5);
        }
        let ringless = button == TouchButton::Pause;
        let icon_size = size * if ringless { 0.7 } else { 0.5 };
        commands
            .spawn((
                TouchButtonUi(button),
                node,
                BackgroundColor(Color::NONE),
                BorderColor::all(if ringless { Color::NONE } else { ink(0.28) }),
                Visibility::Hidden,
                GlobalZIndex(5),
            ))
            .with_children(|b| {
                b.spawn((
                    TouchIcon(button),
                    ImageNode {
                        image: icons.get(button.icon()),
                        color: ink(0.85),
                        ..default()
                    },
                    Node {
                        width: px(icon_size),
                        height: px(icon_size),
                        ..default()
                    },
                ));
                if button == TouchButton::Use {
                    b.spawn((
                        UseLabel,
                        Text::new(""),
                        sans(12.0),
                        TextColor(ink(0.9)),
                        shadow(),
                        Node {
                            position_type: PositionType::Absolute,
                            right: px(size + 10.0),
                            ..default()
                        },
                    ));
                }
            });
    }
    let base = STICK_RADIUS * 2.0;
    commands.spawn((
        StickBase,
        ImageNode {
            image: icons.get(Icon::Ring),
            color: ink(0.3),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            width: px(base),
            height: px(base),
            ..default()
        },
        Visibility::Hidden,
        GlobalZIndex(5),
    ));
    commands.spawn((
        StickKnob,
        ImageNode {
            image: icons.get(Icon::Dot),
            color: ink(0.45),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            width: px(34),
            height: px(34),
            ..default()
        },
        Visibility::Hidden,
        GlobalZIndex(6),
    ));

    // --- Ayuda de controles (teclado) ------------------------------------------
    commands
        .spawn((
            HelpPanel,
            Node {
                position_type: PositionType::Absolute,
                right: px(28),
                top: px(24),
                padding: UiRect::all(px(18)),
                flex_direction: FlexDirection::Column,
                row_gap: px(10),
                border: UiRect::left(px(1)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45)),
            BorderColor::all(ink(0.4)),
            Visibility::Hidden,
        ))
        .with_children(|panel| {
            panel.spawn((Text::new("Controles"), serif(&title.0, 24.0), TextColor(INK)));
            for (key, action) in [
                ("WASD", "Moverse"),
                ("Ratón", "Mirar"),
                ("Mayús", "Correr"),
                ("Ctrl · C", "Agacharse"),
                ("Espacio", "Saltar"),
                ("Clic der.", "Lente de percepción"),
                ("R", "Ritual del reloj"),
                ("E", "Usar"),
                ("V", "Cambiar de hombro"),
                ("Esc", "Pausa"),
            ] {
                panel
                    .spawn(Node {
                        column_gap: px(14),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            Text::new(key),
                            sans(12.0),
                            TextColor(ink(0.55)),
                            Node {
                                width: px(70),
                                ..default()
                            },
                        ));
                        row.spawn((Text::new(action), sans(13.0), TextColor(ink(0.9))));
                    });
            }
        });

    // --- Aviso de girar el teléfono --------------------------------------------
    commands
        .spawn((
            RotateHint,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(14),
                ..default()
            },
            BackgroundColor(Color::srgb(0.01, 0.012, 0.02)),
            Visibility::Hidden,
            GlobalZIndex(30),
        ))
        .with_children(|c| {
            c.spawn((Text::new("Gira el teléfono"), serif(&title.0, 34.0), TextColor(INK)));
            c.spawn(rule(36.0, 0.4));
            c.spawn((Text::new("La casa se recorre en horizontal"), sans(13.0), TextColor(ink(0.6))));
        });

    // --- Fundido a negro -------------------------------------------------------
    commands.spawn((
        FadeOverlay,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        BackgroundColor(Color::NONE),
        GlobalZIndex(10),
    ));

    // --- Pantalla de inicio y pausa --------------------------------------------
    commands
        .spawn((
            MenuOverlay,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(16),
                ..default()
            },
            BackgroundColor(Color::srgba(0.01, 0.012, 0.02, 0.78)),
            GlobalZIndex(20),
            Visibility::Hidden,
        ))
        .with_children(|menu| {
            menu.spawn((MenuKicker, Text::new(""), sans(12.0), TextColor(ink(0.6))));
            menu.spawn(rule(36.0, 0.45));
            menu.spawn((MenuTitle, Text::new(""), serif(&title.0, 64.0), TextColor(INK)));
            menu.spawn(Node {
                height: px(26),
                ..default()
            });
            menu.spawn((MenuAction, Text::new(""), sans(14.0), TextColor(INK)));
            menu.spawn((
                MenuFoot,
                Text::new(""),
                sans(11.0),
                TextColor(ink(0.4)),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(26),
                    ..default()
                },
            ));
        });
}

fn update_dial(
    time: Res<Time>,
    lucidity: Res<Lucidity>,
    players: Query<&Motor, With<Player>>,
    mut ticks: Query<(&DialTick, &mut BackgroundColor)>,
    mut ring: Query<&mut ImageNode, (With<DialRing>, Without<FocusReticle>)>,
    mut reticle: Query<&mut ImageNode, (With<FocusReticle>, Without<DialRing>)>,
) {
    let f = lucidity.fraction();
    let t = time.elapsed_secs();
    let ritual_ticks = players
        .single()
        .map(|m| if m.ritual_time > 0.0 { m.ritual_ticks() as usize + 1 } else { 0 })
        .unwrap_or(0);

    for (tick, mut color) in &mut ticks {
        // Cada marca es un cuarto de la Lucidez; la que se está gastando tiembla.
        let fill = (f * 4.0 - tick.0 as f32).clamp(0.0, 1.0);
        let mut alpha = 0.1 + 0.85 * fill;
        if fill > 0.0 && fill < 1.0 && f < 0.5 {
            alpha *= 0.55 + 0.45 * (t * 7.0).sin().abs();
        }
        let base = if ritual_ticks > tick.0 || lucidity.in_refuge { WARM } else { INK };
        color.0 = base.with_alpha(alpha);
    }
    for mut image in &mut ring {
        image.color = if lucidity.in_refuge { WARM.with_alpha(0.45) } else { ink(0.3) };
    }
    for mut image in &mut reticle {
        let target = if lucidity.focusing { 0.55 } else { 0.0 };
        let a = image.color.alpha();
        image.color = WARM.with_alpha(a + (target - a) * 0.2);
    }
}

fn update_prompt(
    focused: Res<Focused>,
    touch: Res<TouchState>,
    mut row: Query<&mut Visibility, With<PromptRow>>,
    mut label: Query<&mut Text, With<PromptLabel>>,
) {
    let visible = focused.prompt.is_some() && !touch.active;
    for mut vis in &mut row {
        vis.set_if_neq(if visible { Visibility::Inherited } else { Visibility::Hidden });
    }
    if let Some(prompt) = focused.prompt {
        for mut t in &mut label {
            set(&mut t, prompt);
        }
    }
}

#[allow(clippy::type_complexity)]
fn update_texts(
    time: Res<Time>,
    narrative: Res<Narrative>,
    mut fade_in: Local<f32>,
    mut last_line: Local<String>,
    mut texts: ParamSet<(
        Query<(&mut Text, &mut TextColor), With<SubtitleSpeaker>>,
        Query<(&mut Text, &mut TextColor), With<SubtitleText>>,
        Query<(&mut Text, &mut TextColor), With<HintText>>,
        Query<(&mut Text, &mut TextColor), With<TitleKicker>>,
        Query<(&mut Text, &mut TextColor), With<TitleMain>>,
        Query<&mut BackgroundColor, With<TitleRule>>,
    )>,
) {
    // Subtítulos con fundido suave de entrada y salida.
    let (speaker, line, remaining) = narrative
        .current
        .as_ref()
        .map(|(l, r)| (l.speaker, l.text, *r))
        .unwrap_or(("", "", 0.0));
    if *last_line != line {
        *last_line = line.to_string();
        *fade_in = 0.0;
    }
    *fade_in = (*fade_in + time.delta_secs() * 4.0).min(1.0);
    let alpha = fade_in.min((remaining * 3.0).clamp(0.0, 1.0));
    for (mut t, mut c) in &mut texts.p0() {
        set(&mut t, &speaker.to_uppercase());
        c.0 = WARM.with_alpha(0.85 * alpha);
    }
    for (mut t, mut c) in &mut texts.p1() {
        set(&mut t, line);
        c.0 = INK.with_alpha(alpha);
    }

    let (hint, hint_t) = narrative.hint.unwrap_or(("", 0.0));
    for (mut t, mut c) in &mut texts.p2() {
        set(&mut t, hint);
        c.0 = ink(0.7 * hint_t.min(1.0));
    }

    let (kicker, title, title_t) = narrative.title.unwrap_or(("", "", 0.0));
    let alpha = (title_t / 1.5).min(1.0);
    for (mut t, mut c) in &mut texts.p3() {
        set(&mut t, kicker);
        c.0 = ink(0.65 * alpha);
    }
    for (mut t, mut c) in &mut texts.p4() {
        set(&mut t, title);
        c.0 = ink(alpha);
    }
    for mut c in &mut texts.p5() {
        c.0 = ink(0.45 * alpha);
    }
}

fn set(text: &mut Text, value: &str) {
    if text.0 != value {
        text.0 = value.to_string();
    }
}

fn update_fade(time: Res<Time>, mut fade: ResMut<Fade>, mut overlay: Query<&mut BackgroundColor, With<FadeOverlay>>) {
    let step = time.delta_secs() * 1.2;
    fade.alpha += (fade.target - fade.alpha).clamp(-step, step);
    for mut color in &mut overlay {
        color.0 = Color::srgba(0.0, 0.0, 0.0, fade.alpha);
    }
}

#[allow(clippy::type_complexity)]
fn update_menu(
    time: Res<Time>,
    state: Res<State<GameState>>,
    touch: Res<TouchState>,
    capture: Option<Res<crate::capture::CaptureConfig>>,
    mut overlay: Query<&mut Visibility, With<MenuOverlay>>,
    mut texts: ParamSet<(
        Query<&mut Text, With<MenuKicker>>,
        Query<&mut Text, With<MenuTitle>>,
        Query<(&mut Text, &mut TextColor), With<MenuAction>>,
        Query<&mut Text, With<MenuFoot>>,
    )>,
) {
    let web = cfg!(target_arch = "wasm32");
    let content = match (state.get(), capture.is_some()) {
        (_, true) | (GameState::Playing, _) => None,
        (GameState::Start, _) => Some((
            "CAPÍTULO 1",
            "La casa que respira",
            if web { "Toca la pantalla para entrar" } else { "Haz clic para entrar" },
            if web {
                "Prototipo · Juega en horizontal · Mejor con auriculares"
            } else {
                "Prototipo · Mejor con auriculares · H muestra los controles"
            },
        )),
        (GameState::Paused, _) => Some((
            "PAUSA",
            "La casa espera",
            if touch.active || web { "Toca para continuar" } else { "Haz clic para continuar" },
            if web { "" } else { "F10 para salir" },
        )),
    };
    for mut vis in &mut overlay {
        vis.set_if_neq(if content.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    }
    let Some((kicker, title, action, foot)) = content else { return };
    for mut t in &mut texts.p0() {
        set(&mut t, kicker);
    }
    for mut t in &mut texts.p1() {
        set(&mut t, title);
    }
    // La llamada a la acción "respira" despacio.
    let pulse = 0.45 + 0.45 * (time.elapsed_secs() * 1.6).sin().abs();
    for (mut t, mut c) in &mut texts.p2() {
        set(&mut t, action);
        c.0 = ink(pulse);
    }
    for mut t in &mut texts.p3() {
        set(&mut t, foot);
    }
}

fn toggle_help(input: Res<PlayerInput>, mut panel: Query<&mut Visibility, With<HelpPanel>>) {
    if input.toggle_help {
        for mut vis in &mut panel {
            *vis = if *vis == Visibility::Hidden {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
    }
}

#[allow(clippy::type_complexity)]
fn update_touch_ui(
    mut touch: ResMut<TouchState>,
    focused: Res<Focused>,
    state: Res<State<GameState>>,
    lucidity: Res<Lucidity>,
    windows: Query<&Window>,
    mut buttons: Query<(&TouchButtonUi, &mut Visibility, &mut BackgroundColor, &mut BorderColor)>,
    mut icons: Query<(&TouchIcon, &mut ImageNode), (Without<StickBase>, Without<StickKnob>)>,
    mut use_label: Query<&mut Text, With<UseLabel>>,
    mut stick_parts: ParamSet<(
        Query<(&mut Node, &mut Visibility), (With<StickBase>, Without<TouchButtonUi>)>,
        Query<(&mut Node, &mut Visibility), (With<StickKnob>, Without<TouchButtonUi>)>,
        Query<&mut Visibility, (With<RotateHint>, Without<TouchButtonUi>)>,
    )>,
) {
    touch.use_enabled = focused.prompt.is_some();
    let show = touch.active && *state.get() == GameState::Playing;

    for (button, mut vis, mut bg, mut border) in &mut buttons {
        let b = button.0;
        let visible = show && (b != TouchButton::Use || touch.use_enabled);
        vis.set_if_neq(if visible { Visibility::Inherited } else { Visibility::Hidden });
        if b == TouchButton::Pause {
            continue;
        }
        let on = touch.held(b)
            || (b == TouchButton::Crouch && touch.crouch_toggle)
            || (b == TouchButton::Focus && lucidity.focusing);
        bg.0 = if on {
            WARM.with_alpha(0.18)
        } else {
            Color::srgba(0.0, 0.0, 0.0, 0.16)
        };
        *border = BorderColor::all(if on {
            WARM.with_alpha(0.8)
        } else if b == TouchButton::Use {
            ink(0.6)
        } else {
            ink(0.28)
        });
    }
    for (icon, mut image) in &mut icons {
        let on = touch.held(icon.0) || (icon.0 == TouchButton::Focus && lucidity.focusing);
        image.color = if on { WARM } else { ink(0.85) };
    }
    if let Some(prompt) = focused.prompt {
        for mut t in &mut use_label {
            set(&mut t, prompt);
        }
    }

    let stick = touch.stick.filter(|_| show);
    for (mut node, mut vis) in &mut stick_parts.p0() {
        if let Some((origin, _)) = stick {
            node.left = px(origin.x - STICK_RADIUS);
            node.top = px(origin.y - STICK_RADIUS);
        }
        vis.set_if_neq(if stick.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    }
    for (mut node, mut vis) in &mut stick_parts.p1() {
        if let Some((_, pos)) = stick {
            node.left = px(pos.x - 17.0);
            node.top = px(pos.y - 17.0);
        }
        vis.set_if_neq(if stick.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    }
    // En vertical no caben los controles: pedir girar el teléfono.
    let portrait = windows.iter().next().is_some_and(|w| w.height() > w.width() * 1.05);
    for mut vis in &mut stick_parts.p2() {
        vis.set_if_neq(if touch.active && portrait { Visibility::Inherited } else { Visibility::Hidden });
    }
}
