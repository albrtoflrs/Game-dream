//! Iconos de la interfaz, dibujados por código con trazos finos y suavizados.
//!
//! Cada icono es una lista de primitivas (segmentos, aros, arcos, discos) en
//! coordenadas de -1 a 1 (y hacia arriba). Se rasteriza una vez al arrancar a
//! una textura blanca con transparencia, que la interfaz tiñe del color que toque.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Icon {
    /// Lente de percepción: un ojo.
    Eye,
    /// Ritual: el reloj de bolsillo.
    Watch,
    /// Usar: un punto dentro de unos corchetes.
    Use,
    Jump,
    Crouch,
    Shoulder,
    Pause,
    /// Aro fino (joystick, esfera de la Lucidez).
    Ring,
    Dot,
    /// Golpe sin armas.
    Strike,
    /// Sin arma (manos).
    Hand,
    /// Palo de golf.
    Club,
    /// Revólver.
    Revolver,
    /// Punto de mira.
    Crosshair,
    /// Poder del reloj: detener el tiempo.
    StopTime,
}

impl Icon {
    pub const ALL: [Icon; 15] = [
        Icon::Strike,
        Icon::Hand,
        Icon::Club,
        Icon::Revolver,
        Icon::Crosshair,
        Icon::StopTime,
        Icon::Eye,
        Icon::Watch,
        Icon::Use,
        Icon::Jump,
        Icon::Crouch,
        Icon::Shoulder,
        Icon::Pause,
        Icon::Ring,
        Icon::Dot,
    ];
}

/// Texturas de todos los iconos.
#[derive(Resource)]
pub struct Icons(Vec<(Icon, Handle<Image>)>);

impl Icons {
    pub fn get(&self, icon: Icon) -> Handle<Image> {
        self.0.iter().find(|(i, _)| *i == icon).map(|(_, h)| h.clone()).unwrap_or_default()
    }
}

pub fn build(images: &mut Assets<Image>) -> Icons {
    Icons(Icon::ALL.into_iter().map(|i| (i, images.add(rasterize(i, 128)))).collect())
}

enum Prim {
    Seg(Vec2, Vec2),
    Ring(Vec2, f32),
    /// Arco: centro, radio, ángulo inicial y final (radianes, sentido antihorario).
    Arc(Vec2, f32, f32, f32),
    Disc(Vec2, f32),
}

fn v(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

fn shape(icon: Icon) -> (Vec<Prim>, f32) {
    use Prim::*;
    // (primitivas, grosor del trazo en unidades)
    match icon {
        Icon::Eye => (
            vec![
                Arc(v(0.0, -0.62), 1.02, 0.52, PI - 0.52),
                Arc(v(0.0, 0.62), 1.02, PI + 0.52, TAU - 0.52),
                Ring(v(0.0, 0.0), 0.27),
                Disc(v(0.0, 0.0), 0.09),
            ],
            0.06,
        ),
        Icon::Watch => {
            let c = v(0.0, -0.1);
            let mut p = vec![
                Ring(c, 0.58),
                Seg(v(0.0, 0.48), v(0.0, 0.62)),
                Ring(v(0.0, 0.73), 0.1),
                Seg(c, c + v(0.0, 0.34)),
                Seg(c, c + v(0.22, -0.1)),
                Disc(c, 0.045),
            ];
            for k in 0..4 {
                let a = k as f32 * FRAC_PI_2;
                let d = Vec2::from_angle(a);
                p.push(Seg(c + d * 0.44, c + d * 0.5));
            }
            (p, 0.06)
        }
        Icon::Use => {
            let (a, b) = (0.62, 0.3);
            let mut p = vec![Disc(v(0.0, 0.0), 0.13)];
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let corner = v(sx * a, sy * a);
                p.push(Seg(corner, v(sx * b, sy * a)));
                p.push(Seg(corner, v(sx * a, sy * b)));
            }
            (p, 0.06)
        }
        Icon::Jump => (
            vec![
                Seg(v(-0.42, 0.02), v(0.0, 0.44)),
                Seg(v(0.0, 0.44), v(0.42, 0.02)),
                Seg(v(-0.42, -0.42), v(0.42, -0.42)),
            ],
            0.07,
        ),
        Icon::Crouch => (
            vec![
                Seg(v(-0.42, 0.3), v(0.0, -0.12)),
                Seg(v(0.0, -0.12), v(0.42, 0.3)),
                Seg(v(-0.42, -0.46), v(0.42, -0.46)),
            ],
            0.07,
        ),
        Icon::Shoulder => (
            vec![
                Seg(v(-0.5, 0.2), v(0.5, 0.2)),
                Seg(v(0.5, 0.2), v(0.3, 0.4)),
                Seg(v(-0.5, -0.2), v(0.5, -0.2)),
                Seg(v(-0.5, -0.2), v(-0.3, -0.4)),
            ],
            0.06,
        ),
        Icon::Pause => (
            vec![Seg(v(-0.2, -0.38), v(-0.2, 0.38)), Seg(v(0.2, -0.38), v(0.2, 0.38))],
            0.08,
        ),
        Icon::Ring => (vec![Ring(v(0.0, 0.0), 0.95)], 0.025),
        Icon::Dot => (vec![Disc(v(0.0, 0.0), 0.9)], 0.0),
        Icon::Strike => (
            vec![
                Seg(v(-0.58, -0.12), v(0.02, 0.56)),
                Seg(v(-0.34, -0.4), v(0.3, 0.32)),
                Seg(v(-0.06, -0.62), v(0.56, 0.06)),
            ],
            0.07,
        ),
        Icon::Hand => (
            vec![
                // Palma y cuatro dedos rectos, juntos: la mano abierta de Adrián, con guante.
                Seg(v(-0.36, -0.62), v(0.3, -0.62)),
                Seg(v(-0.36, -0.62), v(-0.36, 0.1)),
                Seg(v(0.3, -0.62), v(0.3, 0.0)),
                Seg(v(-0.36, 0.1), v(-0.36, 0.5)),
                Seg(v(-0.14, -0.1), v(-0.14, 0.68)),
                Seg(v(0.08, -0.1), v(0.08, 0.62)),
                Seg(v(0.3, 0.0), v(0.3, 0.45)),
                Seg(v(0.3, -0.2), v(0.6, 0.1)),
            ],
            0.06,
        ),
        Icon::Club => (
            vec![
                // Varilla, empuñadura y cabeza de un hierro.
                Seg(v(0.58, 0.7), v(-0.36, -0.5)),
                Seg(v(0.58, 0.7), v(0.32, 0.36)),
                Seg(v(0.52, 0.7), v(0.27, 0.36)),
                Seg(v(-0.36, -0.5), v(-0.66, -0.52)),
                Seg(v(-0.66, -0.52), v(-0.62, -0.68)),
                Seg(v(-0.62, -0.68), v(-0.3, -0.62)),
            ],
            0.065,
        ),
        Icon::Revolver => (
            vec![
                Seg(v(-0.74, 0.26), v(0.42, 0.26)),
                Seg(v(-0.74, 0.1), v(-0.16, 0.1)),
                Seg(v(-0.74, 0.1), v(-0.74, 0.26)),
                Ring(v(0.04, 0.1), 0.17),
                Seg(v(0.42, 0.26), v(0.62, -0.52)),
                Seg(v(0.22, -0.04), v(0.36, -0.52)),
                Seg(v(0.36, -0.52), v(0.62, -0.52)),
                Arc(v(0.08, -0.12), 0.15, PI, TAU - 0.4),
            ],
            0.06,
        ),
        Icon::Crosshair => (
            vec![
                Ring(v(0.0, 0.0), 0.42),
                Seg(v(0.0, 0.6), v(0.0, 0.88)),
                Seg(v(0.0, -0.6), v(0.0, -0.88)),
                Seg(v(0.6, 0.0), v(0.88, 0.0)),
                Seg(v(-0.6, 0.0), v(-0.88, 0.0)),
                Disc(v(0.0, 0.0), 0.06),
            ],
            0.06,
        ),
        Icon::StopTime => {
            let c = v(0.0, -0.1);
            (
                vec![
                    Ring(c, 0.58),
                    Seg(v(0.0, 0.48), v(0.0, 0.62)),
                    Ring(v(0.0, 0.73), 0.1),
                    Seg(c + v(-0.15, -0.22), c + v(-0.15, 0.22)),
                    Seg(c + v(0.15, -0.22), c + v(0.15, 0.22)),
                ],
                0.06,
            )
        }
    }
}

/// Distancia con signo: negativa dentro de la figura.
fn distance(p: Vec2, prim: &Prim, half_width: f32) -> f32 {
    match *prim {
        Prim::Seg(a, b) => {
            let pa = p - a;
            let ba = b - a;
            let h = (pa.dot(ba) / ba.length_squared()).clamp(0.0, 1.0);
            (pa - ba * h).length() - half_width
        }
        Prim::Ring(c, r) => ((p - c).length() - r).abs() - half_width,
        Prim::Arc(c, r, a0, a1) => {
            let d = p - c;
            let mut ang = d.y.atan2(d.x);
            if ang < a0 {
                ang += TAU;
            }
            if ang <= a1 {
                (d.length() - r).abs() - half_width
            } else {
                let e0 = c + Vec2::from_angle(a0) * r;
                let e1 = c + Vec2::from_angle(a1) * r;
                (p - e0).length().min((p - e1).length()) - half_width
            }
        }
        Prim::Disc(c, r) => (p - c).length() - r,
    }
}

fn rasterize(icon: Icon, size: u32) -> Image {
    let (prims, width) = shape(icon);
    let half = width * 0.5;
    let pixel = 2.0 / size as f32;
    let mut data = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            // Centro del píxel en coordenadas -1..1 (y hacia arriba).
            let p = Vec2::new(
                (x as f32 + 0.5) * pixel - 1.0,
                1.0 - (y as f32 + 0.5) * pixel,
            );
            let d = prims
                .iter()
                .map(|prim| distance(p, prim, half))
                .fold(f32::MAX, f32::min);
            let coverage = (0.5 - d / pixel).clamp(0.0, 1.0);
            let i = ((y * size + x) * 4) as usize;
            data[i..i + 4].copy_from_slice(&[255, 255, 255, (coverage * 255.0) as u8]);
        }
    }
    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}
