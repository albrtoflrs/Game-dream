//! Guion del prototipo: subtítulos, pistas y momentos clave.
//!
//! Cada frase tiene un identificador (`C1_ADRIAN_0001`…) que coincide con el
//! nombre del archivo de voz que se grabará (ver `docs/02-guia-de-recursos.md`).

use std::collections::{HashSet, VecDeque};

use bevy::prelude::*;

use crate::lucidity::Lucidity;

/// Momentos del guion que disparan los demás sistemas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Beat {
    Start,
    DoorSlam,
    EntranceLocked,
    FakeDoor,
    FrontDoor,
    Loop1,
    Loop2,
    Loop3,
    Loop6,
    FocusStart,
    TrueDoorRevealed,
    EnterRoom,
    InRefuge,
    ResidentSeen,
    ResidentClose,
    RitualDone,
    RitualBroken,
    Collapse,
    WakeUp,
    Television,
    LowLucidity,
    TenantSeen,
    TenantGone,
    SevenLocks,
    ScaleModel,
    KeyFound,
    StopMetronome,
    EnterMind,
    Books,
    Window,
    Patient,
    ConsultaDoor,
    EnterBedroom,
    EnterKitchen,
    Drawings,
    KitchenTable,
    Fridge,
    Stairs,
}

#[derive(Message, Debug, Clone, Copy)]
pub struct StoryEvent(pub Beat);

/// Una línea de subtítulo.
#[derive(Debug, Clone)]
pub struct Line {
    /// Identificador del archivo de voz (se usará al añadir las grabaciones).
    #[allow(dead_code)]
    pub id: &'static str,
    pub speaker: &'static str,
    pub text: &'static str,
    pub duration: f32,
}

const fn line(id: &'static str, speaker: &'static str, text: &'static str, duration: f32) -> Line {
    Line {
        id,
        speaker,
        text,
        duration,
    }
}

/// Estado visible de la narrativa (lo lee el HUD).
#[derive(Resource, Default)]
pub struct Narrative {
    queue: VecDeque<(f32, Line)>,
    pub current: Option<(Line, f32)>,
    pub hint: Option<(&'static str, f32)>,
    /// Rótulo grande: (título, subtítulo, tiempo restante).
    pub title: Option<(&'static str, &'static str, f32)>,
    done: HashSet<Beat>,
    cooldowns: Vec<(Beat, f32)>,
    fake_door_count: usize,
    tv_time: Option<f32>,
}

impl Narrative {
    fn say(&mut self, delay: f32, line: Line) {
        self.queue.push_back((delay, line));
    }

    fn hint(&mut self, text: &'static str) {
        self.hint = Some((text, 7.0));
    }

    /// Devuelve true solo la primera vez que se llama con ese momento.
    fn first(&mut self, beat: Beat) -> bool {
        self.done.insert(beat)
    }

    /// Devuelve true si no se ha disparado en los últimos `secs` segundos.
    fn cooled(&mut self, beat: Beat, secs: f32) -> bool {
        if self.cooldowns.iter().any(|(b, _)| *b == beat) {
            return false;
        }
        self.cooldowns.push((beat, secs));
        true
    }
}

/// Fundido a negro (0 = nada, 1 = negro total).
#[derive(Resource, Default)]
pub struct Fade {
    pub alpha: f32,
    pub target: f32,
}

/// Pantalla de la tele del salón.
#[derive(Component)]
pub struct TvScreen;

pub struct StoryPlugin;

impl Plugin for StoryPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<StoryEvent>()
            .init_resource::<Narrative>()
            .init_resource::<Fade>()
            .add_systems(OnEnter(crate::GameState::Playing), start_story)
            .add_systems(Update, (watch_lucidity, handle_beats, tick_narrative, tv_screen).chain());
    }
}

fn start_story(mut story: MessageWriter<StoryEvent>) {
    story.write(StoryEvent(Beat::Start));
}

fn watch_lucidity(lucidity: Res<Lucidity>, mut story: MessageWriter<StoryEvent>) {
    if lucidity.value < 25.0 {
        story.write(StoryEvent(Beat::LowLucidity));
    }
}

fn handle_beats(mut events: MessageReader<StoryEvent>, mut n: ResMut<Narrative>) {
    for StoryEvent(beat) in events.read().copied() {
        match beat {
            Beat::Start => {
                if n.first(beat) {
                    n.title = Some(("PRÓLOGO", "La consulta", 5.0));
                    n.say(2.0, line("P0_ADRIAN_0001", "ADRIÁN", "Elías. Vas a oír el metrónomo. Cuenta conmigo, de cuatro en cuatro.", 4.5));
                    n.say(0.6, line("P0_ELIAS_0001", "ELÍAS (DORMIDO)", "…la casa… está ordenando la casa…", 3.5));
                    n.say(0.6, line("P0_ADRIAN_0002", "ADRIÁN", "Bien. Ya está dentro. Ahora me toca a mí.", 3.5));
                    n.hint("Explora la consulta. Cuando estés listo, detén el metrónomo del escritorio.");
                }
            }
            Beat::StopMetronome => {
                if n.first(beat) {
                    n.say(0.0, line("P0_ADRIAN_0003", "ADRIÁN", "Uno. Dos. Tres. Cuatro.", 2.2));
                }
            }
            Beat::EnterMind => {
                if n.first(beat) {
                    n.title = Some(("CAPÍTULO 1", "La casa que respira", 6.0));
                    n.say(2.5, line("C1_ADRIAN_0001", "ADRIÁN", "Cuatro respiraciones. Cuatro pasos. Ya estoy dentro.", 4.5));
                    n.say(0.5, line("C1_ADRIAN_0002", "ADRIÁN", "Elías, ¿me oyes? Voy a buscar la salida. Tú solo respira.", 4.5));
                    n.hint("WASD: moverse · Ratón: mirar · Mayús: correr · H: controles");
                }
            }
            Beat::Books => {
                if n.cooled(beat, 5.0) {
                    n.say(0.0, line("P0_ADRIAN_0010", "ADRIÁN", "Por colores. Del más claro al más oscuro. Así no hay que pensar dónde va cada uno.", 4.5));
                }
            }
            Beat::Window => {
                if n.cooled(beat, 5.0) {
                    n.say(0.0, line("P0_ADRIAN_0011", "ADRIÁN", "Sigue lloviendo. La ciudad no duerme. Él, sí.", 3.5));
                }
            }
            Beat::Patient => {
                if n.cooled(beat, 5.0) {
                    n.say(0.0, line("P0_ADRIAN_0012", "ADRIÁN", "Veintisiete años. Tres ingresos. Nadie ha conseguido entrar. Yo voy a salir.", 4.5));
                }
            }
            Beat::ConsultaDoor => {
                if n.cooled(beat, 4.0) {
                    n.say(0.0, line("P0_ADRIAN_0013", "ADRIÁN", "Todavía no. Primero, él.", 2.5));
                }
            }
            Beat::DoorSlam => {
                if n.first(beat) {
                    n.say(0.2, line("C1_SFX_PORTAZO", "", "[Un portazo a tu espalda]", 2.2));
                    n.say(0.3, line("C1_ADRIAN_0003", "ADRIÁN", "No te des la vuelta. No cuentes en voz alta. Camina.", 4.0));
                }
            }
            Beat::EntranceLocked => {
                if n.cooled(beat, 4.0) {
                    n.say(0.0, line("C1_ADRIAN_0004", "ADRIÁN", "Cerrada. Por este lado ni siquiera tiene pomo.", 3.5));
                }
            }
            Beat::FakeDoor => {
                if n.cooled(beat, 1.5) {
                    const LINES: [Line; 5] = [
                        line("C1_ADRIAN_0010", "ADRIÁN", "No se abre.", 2.0),
                        line("C1_ADRIAN_0011", "ADRIÁN", "Cerrada.", 2.0),
                        line("C1_ADRIAN_0012", "ADRIÁN", "Esta tampoco.", 2.0),
                        line("C1_ADRIAN_0013", "ADRIÁN", "Todas iguales. Todas cerradas.", 2.8),
                        line("C1_ADRIAN_0014", "ADRIÁN", "Ni un arañazo en la pintura. Nadie ha abierto nunca estas puertas.", 4.0),
                    ];
                    let i = n.fake_door_count % LINES.len();
                    n.fake_door_count += 1;
                    n.say(0.0, LINES[i].clone());
                }
            }
            Beat::FrontDoor => {
                if n.cooled(beat, 4.0) {
                    n.say(0.0, line("C1_ADRIAN_0005", "ADRIÁN", "Por ahí no se sale. Por ahí se entra.", 3.5));
                }
            }
            Beat::Loop1 => {
                if n.first(beat) {
                    n.say(0.4, line("C1_ADRIAN_0020", "ADRIÁN", "Las mismas puertas. Los mismos cuadros. Alguien ha copiado este pasillo.", 4.5));
                }
            }
            Beat::Loop2 => {
                if n.first(beat) {
                    n.say(0.4, line("C1_VOZ_0001", "VOZ (SUSURRO)", "Mira el reloj. Mira de verdad.", 3.5));
                    n.hint("Mantén clic derecho para usar la Lente de percepción.");
                }
            }
            Beat::Loop3 => {
                if n.first(beat) {
                    n.say(0.6, line("C1_ADRIAN_0021", "ADRIÁN", "Ese cuadro está torcido. Yo no lo he tocado.", 3.5));
                }
            }
            Beat::Loop6 => {
                if n.first(beat) {
                    n.say(0.3, line("C1_ADRIAN_0022", "ADRIÁN", "Doce metros. Siempre doce metros. Contar no ayuda.", 4.0));
                    n.hint("Usa la Lente mientras miras las puertas.");
                }
            }
            Beat::FocusStart => {
                if n.first(beat) {
                    n.hint("La Lente muestra lo que la mente esconde, pero gasta Lucidez.");
                }
            }
            Beat::TrueDoorRevealed => {
                if n.first(beat) {
                    n.say(0.0, line("C1_ADRIAN_0030", "ADRIÁN", "Esa puerta… estaba ahí. Siempre estuvo ahí.", 4.0));
                    n.hint("Pulsa E para abrir la puerta.");
                }
            }
            Beat::EnterRoom => {
                if n.first(beat) {
                    n.say(0.3, line("C1_ADRIAN_0040", "ADRIÁN", "El salón. Todo en su sitio. Demasiado en su sitio.", 4.0));
                }
            }
            Beat::InRefuge => {
                if n.first(beat) {
                    n.hint("Junto a una luz cálida recuperas Lucidez.");
                }
            }
            Beat::ResidentSeen => {
                if n.first(beat) {
                    n.say(0.5, line("C1_ADRIAN_0041", "ADRIÁN", "No se mueven. Mientras los miro, no se mueven.", 4.0));
                }
            }
            Beat::ResidentClose => {
                if n.cooled(beat, 25.0) {
                    n.say(0.0, line("C1_VOZ_0002", "VOZ (SUSURRO)", "No le des la espalda a la casa.", 3.0));
                }
            }
            Beat::RitualDone => {
                if n.cooled(beat, 10.0) {
                    n.say(0.0, line("C1_ADRIAN_0050", "ADRIÁN", "…tres, cuatro. Mejor.", 2.5));
                }
            }
            Beat::RitualBroken => {
                if n.first(beat) {
                    n.hint("El ritual se rompe si lo interrumpes: mantén R, sin moverte, hasta el cuarto toque.");
                }
            }
            Beat::LowLucidity => {
                if n.cooled(beat, 60.0) {
                    n.hint("Lucidez baja: busca una luz cálida o haz el ritual (mantén R).");
                }
            }
            Beat::TenantSeen => {
                if n.first(beat) {
                    n.say(0.2, line("C1_ADRIAN_0080", "ADRIÁN", "¿Hola? Usted… no debería estar aquí.", 3.5));
                }
            }
            Beat::TenantGone => {
                if n.first(beat) {
                    n.say(0.4, line("C1_VOZ_0003", "VOZ (SUSURRO)", "Todo en su sitio.", 2.8));
                }
            }
            Beat::SevenLocks => {
                if n.cooled(beat, 4.0) {
                    n.say(0.0, line("C1_ADRIAN_0090", "ADRIÁN", "Siete cerraduras. Todas cerradas. Todas por dentro.", 3.8));
                }
            }
            Beat::ScaleModel => {
                if n.cooled(beat, 5.0) {
                    n.say(0.0, line("C1_ADRIAN_0091", "ADRIÁN", "La casa. Una maqueta de la casa, hasta el último interruptor. Él la diseñó.", 4.5));
                }
            }
            Beat::KeyFound => {
                n.say(0.0, line("C1_ADRIAN_0092", "ADRIÁN", "Una llave. En la etiqueta, a mano: «SALÓN».", 3.8));
                n.hint("Las llaves con etiqueta abren lo que la casa guarda.");
            }
            Beat::EnterBedroom => {
                if n.first(beat) {
                    n.say(0.3, line("C1_ADRIAN_0100", "ADRIÁN", "Su habitación. Los juguetes, ordenados por tamaño. Ninguno está jugado.", 4.5));
                }
            }
            Beat::EnterKitchen => {
                if n.first(beat) {
                    n.say(0.3, line("C1_ADRIAN_0101", "ADRIÁN", "La mesa está puesta. Para tres. Siempre para tres.", 4.0));
                }
            }
            Beat::Drawings => {
                if n.cooled(beat, 5.0) {
                    n.say(0.0, line("C1_ADRIAN_0102", "ADRIÁN", "Todos los dibujos son el mismo hombre. Alto. Con traje beige. Sonriendo.", 4.5));
                }
            }
            Beat::KitchenTable => {
                if n.cooled(beat, 5.0) {
                    n.say(0.0, line("C1_ADRIAN_0103", "ADRIÁN", "Los cubiertos, a la misma distancia del plato. Medida con regla.", 4.0));
                }
            }
            Beat::Fridge => {
                if n.cooled(beat, 5.0) {
                    n.say(0.0, line("C1_ADRIAN_0104", "ADRIÁN", "Vacía. Completamente vacía. Y aun así la luz sigue encendida.", 4.0));
                }
            }
            Beat::Stairs => {
                if n.cooled(beat, 5.0) {
                    n.say(0.0, line("C1_ADRIAN_0105", "ADRIÁN", "Sube hasta el techo. Y ahí termina. Como si a alguien se le hubiera olvidado el resto.", 4.8));
                }
            }
            Beat::Collapse => {}
            Beat::WakeUp => {
                n.say(0.6, line("C1_ADRIAN_0060", "ADRIÁN", "Respira. Cuatro. Respira. Otra vez.", 3.5));
            }
            Beat::Television => {
                if n.first(beat) {
                    n.tv_time = Some(0.0);
                    n.say(0.8, line("C1_ELIAS_N_0001", "ELÍAS (NIÑO), EN LA TELE", "Él ordena la casa. No le gusta que toques nada.", 4.5));
                    n.say(0.4, line("C1_ELIAS_N_0002", "ELÍAS (NIÑO), EN LA TELE", "Si cuentas bien, a veces te deja salir.", 4.0));
                    n.say(0.6, line("C1_ADRIAN_0070", "ADRIÁN", "¿Quién, Elías? ¿Quién ordena la casa?", 3.5));
                } else if n.cooled(beat, 3.0) {
                    n.say(0.0, line("C1_SFX_ESTATICA", "", "[Solo estática]", 2.0));
                }
            }
        }
    }
}

fn tick_narrative(time: Res<Time>, mut n: ResMut<Narrative>) {
    let dt = time.delta_secs();
    for (_, t) in n.cooldowns.iter_mut() {
        *t -= dt;
    }
    n.cooldowns.retain(|(_, t)| *t > 0.0);

    if let Some((_, remaining)) = n.current.as_mut() {
        *remaining -= dt;
        if *remaining <= 0.0 {
            n.current = None;
        }
    }
    if n.current.is_none() {
        if let Some((delay, _)) = n.queue.front_mut() {
            *delay -= dt;
            if *delay <= 0.0 {
                let (_, line) = n.queue.pop_front().unwrap();
                let duration = line.duration;
                n.current = Some((line, duration));
            }
        }
    }
    if let Some((_, t)) = n.hint.as_mut() {
        *t -= dt;
        if *t <= 0.0 {
            n.hint = None;
        }
    }
    if let Some((_, _, t)) = n.title.as_mut() {
        *t -= dt;
        if *t <= 0.0 {
            n.title = None;
        }
    }
    if let Some(t) = n.tv_time.as_mut() {
        *t += dt;
        if *t > 15.0 {
            n.tv_time = None;
            n.title = Some(("FIN DEL PROTOTIPO", "Gracias por jugar · Puedes seguir explorando", 8.0));
        }
    }
}

/// La tele se enciende con fuerza mientras habla Elías.
fn tv_screen(
    time: Res<Time>,
    n: Res<Narrative>,
    screens: Query<&MeshMaterial3d<StandardMaterial>, With<TvScreen>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let t = time.elapsed_secs();
    let on = n.tv_time.is_some();
    for handle in &screens {
        if let Some(mut mat) = materials.get_mut(&handle.0) {
            let noise = ((t * 37.0).sin() * (t * 23.0).sin()).abs();
            let level = if on { 4.0 + noise * 3.0 } else { 0.7 + noise * 0.4 };
            mat.emissive = LinearRgba::rgb(0.75, 1.0, 1.4) * level;
        }
    }
}
