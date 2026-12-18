//! Los Residentes: maniquíes que solo se mueven cuando no los miras.
//!
//! Comprobamos si cada Residente está dentro del campo de visión de la cámara
//! y si no hay nada que lo tape (rayo desde la cámara). Mientras no se le ve,
//! avanza hacia Adrián. Cerca de él, la Lucidez cae deprisa.

use avian3d::prelude::*;
use bevy::prelude::*;

use crate::{
    camera::MainCamera,
    gameplay_active,
    level::{ROOM_MAX, ROOM_MIN},
    lucidity::Lucidity,
    player::{HALF_HEIGHT, Player},
    story::{Beat, StoryEvent},
};

const STEP_SPEED: f32 = 3.2;
const STOP_DISTANCE: f32 = 1.15;
const NEAR_DRAIN_RADIUS: f32 = 5.0;
const CLOSE_DRAIN_RADIUS: f32 = 1.8;

#[derive(Component, Default, Debug)]
pub struct Resident {
    /// ¿Lo ve la cámara en este momento?
    pub seen: bool,
    /// Tiempo seguido sin ser visto.
    unseen_time: f32,
    /// Se ha movido desde la última vez que lo viste (cambiará de postura).
    moved: bool,
}

pub struct ResidentsPlugin;

impl Plugin for ResidentsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (check_visibility, advance_unseen)
                .chain()
                .after(crate::player::PlayerSystems::Move)
                .run_if(gameplay_active),
        );
    }
}

fn in_room(p: Vec3) -> bool {
    p.x > ROOM_MIN.x && p.x < ROOM_MAX.x && p.z > ROOM_MIN.y && p.z < ROOM_MAX.y
}

fn check_visibility(
    cameras: Query<(&GlobalTransform, &Projection), With<MainCamera>>,
    players: Query<Entity, With<Player>>,
    mut residents: Query<(Entity, &Transform, &mut Resident)>,
    spatial: SpatialQuery,
) {
    let Ok((cam_tf, projection)) = cameras.single() else {
        return;
    };
    let fov = match projection {
        Projection::Perspective(p) => p.fov,
        _ => 1.0,
    };
    let cam_pos = cam_tf.translation();
    let forward = cam_tf.forward();
    // Margen generoso: si está cerca del borde de la pantalla, cuenta como visto.
    let cos_limit = (fov * 0.5 * 1.25 * 16.0 / 9.0).min(1.45).cos();
    let excluded: Vec<Entity> = players.iter().collect();

    for (entity, tf, mut resident) in &mut residents {
        let mut seen = false;
        // Comprobamos la cabeza y el pecho.
        for height in [1.7, 1.0] {
            let target = tf.translation + Vec3::Y * height;
            let to = target - cam_pos;
            let dist = to.length();
            let Ok(dir) = Dir3::new(to) else { continue };
            if forward.dot(*dir) < cos_limit {
                continue;
            }
            let filter = SpatialQueryFilter::from_excluded_entities(excluded.iter().copied());
            let visible = match spatial.cast_ray(cam_pos, dir, dist + 0.5, true, &filter) {
                Some(hit) => hit.entity == entity || hit.distance >= dist - 0.3,
                None => true,
            };
            if visible {
                seen = true;
                break;
            }
        }
        resident.seen = seen;
    }
}

fn advance_unseen(
    time: Res<Time>,
    mut lucidity: ResMut<Lucidity>,
    players: Query<&Transform, (With<Player>, Without<Resident>)>,
    mut residents: Query<(&mut Transform, &mut Resident, &Children)>,
    mut rigs: Query<&mut crate::characters::Rig>,
    mut story: MessageWriter<StoryEvent>,
) {
    let dt = time.delta_secs();
    let Ok(player_tf) = players.single() else {
        return;
    };
    let feet = player_tf.translation - Vec3::Y * HALF_HEIGHT;
    // Solo actúan con Adrián dentro del salón.
    if !in_room(feet) {
        return;
    }

    for (mut tf, mut resident, children) in &mut residents {
        let to_player = Vec3::new(feet.x - tf.translation.x, 0.0, feet.z - tf.translation.z);
        let dist = to_player.length();

        if resident.seen {
            resident.unseen_time = 0.0;
            // Al volver a mirarlo, ya está en otra postura.
            if resident.moved {
                resident.moved = false;
            }
            if dist < 6.0 {
                story.write(StoryEvent(Beat::ResidentSeen));
            }
        } else {
            resident.unseen_time += dt;
            // Un pequeño retraso: no se mueven en cuanto apartas la mirada.
            if resident.unseen_time > 0.35 && dist > STOP_DISTANCE {
                let step = to_player / dist * (STEP_SPEED * dt).min(dist - STOP_DISTANCE);
                tf.translation += step;
                tf.translation.x = tf.translation.x.clamp(ROOM_MIN.x + 0.4, ROOM_MAX.x - 0.4);
                tf.translation.z = tf.translation.z.clamp(ROOM_MIN.y + 0.4, ROOM_MAX.y - 0.4);
                // Siempre de cara a Adrián.
                tf.rotation = Quat::from_rotation_y(f32::atan2(to_player.x, to_player.z));
                if !resident.moved {
                    resident.moved = true;
                    for child in children.iter() {
                        if let Ok(mut rig) = rigs.get_mut(child) {
                            if let crate::characters::Animator::Frozen { seed } = &mut rig.animator {
                                *seed = seed.wrapping_add(1);
                            }
                        }
                    }
                }
            }
        }

        if dist < CLOSE_DRAIN_RADIUS {
            lucidity.drain(14.0 * dt);
            if !resident.seen {
                lucidity.shock = lucidity.shock.max(0.6);
            }
            story.write(StoryEvent(Beat::ResidentClose));
        } else if dist < NEAR_DRAIN_RADIUS {
            lucidity.drain(2.0 * dt);
        }
    }
}
