//! La Lucidez de Adrián.
//!
//! - Baja al usar la **Lente de percepción** y cuando los Residentes están cerca.
//! - Se recupera junto a las **luces cálidas** (refugios) y con el **ritual**.
//! - Con poca Lucidez, la imagen se deforma (aberración cromática, viñeta) y
//!   las luces parpadean.
//! - A cero, Adrián se desploma y despierta en el último punto de control.

use bevy::{
    post_process::effect_stack::{ChromaticAberration, Vignette},
    prelude::*,
};

use crate::{
    camera::MainCamera,
    gameplay_active,
    input::PlayerInput,
    player::{Checkpoint, HALF_HEIGHT, Motor, Player},
    story::{Beat, Fade, StoryEvent},
};

const MAX: f32 = 100.0;
const FOCUS_DRAIN: f32 = 7.0;
const REFUGE_REGEN: f32 = 9.0;
/// Por debajo de este valor se recupera muy despacio sola, para no quedarse atascado.
const FLOOR_REGEN_LIMIT: f32 = 30.0;
const FLOOR_REGEN: f32 = 0.6;

#[derive(Resource, Debug)]
pub struct Lucidity {
    pub value: f32,
    pub focusing: bool,
    pub in_refuge: bool,
    /// Pérdida acumulada este fotograma (la añaden otros sistemas).
    pending_drain: f32,
    /// Forzar la Lente (modo de capturas).
    pub force_focus: bool,
    /// Último "susto": hace que la viñeta se cierre de golpe.
    pub shock: f32,
    collapsing: f32,
}

impl Default for Lucidity {
    fn default() -> Self {
        Self {
            value: MAX,
            focusing: false,
            in_refuge: false,
            pending_drain: 0.0,
            force_focus: false,
            shock: 0.0,
            collapsing: 0.0,
        }
    }
}

impl Lucidity {
    /// Fracción de 0 a 1.
    pub fn fraction(&self) -> f32 {
        self.value / MAX
    }

    pub fn drain(&mut self, amount: f32) {
        self.pending_drain += amount;
    }

    pub fn restore(&mut self, amount: f32) {
        self.value = (self.value + amount).min(MAX);
    }
}

/// Luz cálida que devuelve la Lucidez a quien está cerca.
#[derive(Component)]
pub struct Refuge {
    pub radius: f32,
}

/// Luz que parpadea según la Lucidez (y que se puede apagar del todo).
#[derive(Component)]
pub struct Flicker {
    pub base: f32,
    /// Parpadeo propio, aunque la Lucidez esté llena (0 = ninguno).
    pub chaos: f32,
    pub disabled: bool,
    seed: f32,
}

impl Flicker {
    pub fn new(base: f32, chaos: f32) -> Self {
        Self {
            base,
            chaos,
            disabled: false,
            seed: 0.0,
        }
    }
}

pub struct LucidityPlugin;

impl Plugin for LucidityPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Lucidity>()
            .add_systems(Startup, seed_flicker)
            .add_systems(
                Update,
                (
                    (update_lucidity, collapse).chain().run_if(gameplay_active),
                    (apply_post_effects, flicker_lights),
                ),
            );
    }
}

fn seed_flicker(mut q: Query<(Entity, &mut Flicker)>) {
    for (entity, mut flicker) in &mut q {
        flicker.seed = ((entity.to_bits() % 10_007) as f32 * 12.9898).sin().fract().abs() * 100.0;
    }
}

fn update_lucidity(
    time: Res<Time>,
    input: Res<PlayerInput>,
    mut lucidity: ResMut<Lucidity>,
    players: Query<(&Transform, &Motor), With<Player>>,
    refuges: Query<(&GlobalTransform, &Refuge, &Flicker)>,
    mut story: MessageWriter<StoryEvent>,
) {
    let dt = time.delta_secs();
    let Ok((player_tf, motor)) = players.single() else {
        return;
    };
    let pos = player_tf.translation;

    let wants_focus = input.focus || lucidity.force_focus;
    let was_focusing = lucidity.focusing;
    lucidity.focusing = wants_focus && lucidity.value > 2.0 && motor.ritual_time <= 0.0;
    if lucidity.focusing && !was_focusing {
        story.write(StoryEvent(Beat::FocusStart));
    }

    lucidity.in_refuge = refuges.iter().any(|(tf, refuge, flicker)| {
        let light = tf.translation();
        !flicker.disabled && Vec2::new(light.x - pos.x, light.z - pos.z).length() < refuge.radius
    });
    if lucidity.in_refuge && lucidity.value < MAX - 1.0 {
        story.write(StoryEvent(Beat::InRefuge));
    }

    let mut delta = -lucidity.pending_drain;
    lucidity.pending_drain = 0.0;
    if lucidity.focusing && !lucidity.force_focus {
        delta -= FOCUS_DRAIN * dt;
    }
    if lucidity.in_refuge {
        delta += REFUGE_REGEN * dt;
    } else if lucidity.value < FLOOR_REGEN_LIMIT {
        delta += FLOOR_REGEN * dt;
    }
    lucidity.value = (lucidity.value + delta).clamp(0.0, MAX);
    lucidity.shock = (lucidity.shock - dt * 1.5).max(0.0);
}

/// A cero: fundido a negro y despertar en el punto de control.
fn collapse(
    time: Res<Time>,
    mut lucidity: ResMut<Lucidity>,
    mut fade: ResMut<Fade>,
    checkpoint: Res<Checkpoint>,
    mut players: Query<(&mut Transform, &mut Motor), With<Player>>,
    mut story: MessageWriter<StoryEvent>,
) {
    if lucidity.collapsing <= 0.0 {
        if lucidity.value <= 0.0 {
            lucidity.collapsing = 0.01;
            fade.target = 1.0;
            story.write(StoryEvent(Beat::Collapse));
        }
        return;
    }
    lucidity.collapsing += time.delta_secs();
    if lucidity.collapsing > 1.6 {
        if let Ok((mut tf, mut motor)) = players.single_mut() {
            tf.translation = checkpoint.0 + Vec3::Y * (HALF_HEIGHT + 0.02);
            motor.velocity = Vec3::ZERO;
        }
        lucidity.value = 55.0;
        lucidity.collapsing = 0.0;
        fade.target = 0.0;
        story.write(StoryEvent(Beat::WakeUp));
    }
}

fn apply_post_effects(
    time: Res<Time>,
    lucidity: Res<Lucidity>,
    mut cameras: Query<(&mut ChromaticAberration, &mut Vignette), With<MainCamera>>,
) {
    let Ok((mut aberration, mut vignette)) = cameras.single_mut() else {
        return;
    };
    let lost = 1.0 - lucidity.fraction();
    let focus = if lucidity.focusing { 1.0 } else { 0.0 };
    // Pulso lento, como una respiración, cuando la Lucidez es baja.
    let breath = (time.elapsed_secs() * 1.4).sin() * 0.5 + 0.5;
    let target_aberration = 0.004 + lost * lost * 0.05 + focus * 0.012 + lucidity.shock * 0.04 + breath * lost * 0.01;
    let target_vignette = 0.32 + lost * 0.42 + focus * 0.22 + lucidity.shock * 0.35;
    let k = 1.0 - (-6.0 * time.delta_secs()).exp();
    aberration.intensity = aberration.intensity.lerp(target_aberration, k);
    vignette.intensity = vignette.intensity.lerp(target_vignette.min(1.0), k);
}

fn flicker_lights(
    time: Res<Time>,
    lucidity: Res<Lucidity>,
    mut spots: Query<(&mut SpotLight, &Flicker, &mut Visibility), Without<PointLight>>,
    mut points: Query<(&mut PointLight, &Flicker, &mut Visibility), Without<SpotLight>>,
) {
    let t = time.elapsed_secs();
    let lost = (1.0 - lucidity.fraction() - 0.55).max(0.0) / 0.45; // empieza por debajo del 45 %
    let factor = |f: &Flicker| -> f32 {
        if f.disabled {
            return 0.0;
        }
        let chaos = f.chaos.max(lost * 0.8);
        if chaos <= 0.0 {
            return 1.0;
        }
        // Ruido barato: suma de senos desfasados por luz.
        let n = (t * 13.0 + f.seed).sin() * (t * 7.3 + f.seed * 2.0).sin() * (t * 3.1 + f.seed).sin();
        if n > 1.0 - chaos * 0.9 {
            0.08
        } else {
            1.0 - chaos * 0.25 * (t * 31.0 + f.seed).sin().abs()
        }
    };
    for (mut light, flicker, mut vis) in &mut spots {
        let intensity = flicker.base * factor(flicker);
        if light.intensity != intensity {
            light.intensity = intensity;
        }
        let hidden = flicker.disabled;
        vis.set_if_neq(if hidden { Visibility::Hidden } else { Visibility::Inherited });
    }
    for (mut light, flicker, _) in &mut points {
        let intensity = flicker.base * factor(flicker);
        if light.intensity != intensity {
            light.intensity = intensity;
        }
    }
}
