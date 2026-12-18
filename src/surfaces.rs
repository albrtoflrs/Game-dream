//! Acabados limpios del capítulo 1. Una muestra ocupa dos metros, incluso en
//! piezas de distinta longitud y a ambos lados del salto de cámara del pasillo.

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    mesh::VertexAttributeValues,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const METRES: f32 = 2.0;

#[derive(Clone, Copy)]
pub enum Surface {
    Oak,
    Carpet,
    Concrete,
    Tile,
}

// Ruido determinista para que no cambie el suelo al repetir una partida.
fn grain(x: usize, y: usize) -> f32 {
    let mut n = (y * 65536 + x) as u32;
    n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    n = (n ^ (n >> 15)).wrapping_mul(0x846ca68b);
    (n >> 16) as f32 / 32768.0 - 1.0
}

// Interpolación periódica. Los extremos de la imagen comparten los mismos nodos.
fn noise(u: f32, v: f32, nx: usize, ny: usize) -> f32 {
    let (x, y) = (u * nx as f32, v * ny as f32);
    let (i, j) = (x.floor() as usize, y.floor() as usize);
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let row = |k| grain(i % nx, k).lerp(grain((i + 1) % nx, k), smooth(x.fract()));
    row(j % ny).lerp(row((j + 1) % ny), smooth(y.fract()))
}

impl Surface {
    fn sample(self, x: usize, y: usize, side: usize) -> u8 {
        let u = (x as f32 + 0.5) / side as f32;
        let v = (y as f32 + 0.5) / side as f32;
        let fine = grain(x, y);
        let brightness = match self {
            Self::Oak => {
                // Lamas de 20 cm con juntas a tresbolillo y veta longitudinal.
                let plank = (u * 10.0) as usize;
                let offset = 0.5 + 0.37 * grain(plank, 9);
                let joint = (v - offset).abs() < 0.002;
                let edge = (u * 10.0).fract() < 0.04;
                let bend = 0.007 * noise(u, v, 12, 3);
                let rings = noise(u + 1.0 + bend, v, 112, 5);
                let board = grain(plank, usize::from(v > offset));
                if joint || edge {
                    143.0
                } else {
                    224.0 + 18.0 * board + 26.0 * rings + 7.0 * fine
                }
            }
            Self::Carpet => {
                let weave = if (x + y / 2) % 2 == 0 { 8.0 } else { -8.0 };
                221.0 + weave + 25.0 * fine + 13.0 * noise(u, v, 36, 42)
            }
            Self::Concrete => {
                222.0 + 12.0 * noise(u, v, 4, 4) + 9.0 * noise(u, v, 17, 17) + 8.0 * fine
            }
            Self::Tile => {
                let cell = side / 4;
                let (i, j) = (x % cell, y % cell);
                if i == 0 || j == 0 {
                    134.0
                } else if i == 1 || j == 1 {
                    246.0
                } else {
                    223.0 + 6.0 * grain(x / cell, y / cell) + 3.0 * fine
                }
            }
        };
        brightness.round() as u8
    }

    fn image(self) -> Image {
        let side = if matches!(self, Self::Oak) { 256 } else { 128 };
        // Factor de luminosidad lineal. Promediar bloques de 2x2 evita el
        // parpadeo de las fibras y de las juntas vistas en perspectiva.
        let mut data = Vec::with_capacity(side * side * 4 * 4 / 3);
        for y in 0..side {
            for x in 0..side {
                let l = self.sample(x, y, side);
                data.extend_from_slice(&[l, l, l, 255]);
            }
        }
        let mut width = side;
        let mut start = 0;
        while width > 1 {
            let next = data.len();
            for y in (0..width).step_by(2) {
                for x in (0..width).step_by(2) {
                    let a = start + 4 * (y * width + x);
                    let b = a + 4 * width;
                    let sum =
                        data[a] as u16 + data[a + 4] as u16 + data[b] as u16 + data[b + 4] as u16;
                    let l = ((sum + 2) / 4) as u8;
                    data.extend_from_slice(&[l, l, l, 255]);
                }
            }
            start = next;
            width /= 2;
        }
        let mut image = Image::new_uninit(
            Extent3d {
                width: side as u32,
                height: side as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::RENDER_WORLD,
        );
        image.texture_descriptor.mip_level_count = side.ilog2() + 1;
        image.data = Some(data);
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            ..ImageSamplerDescriptor::linear()
        });
        image
    }

    pub fn texture(self, images: &mut Assets<Image>) -> Option<Handle<Image>> {
        (!crate::escala::safe_mode()).then(|| images.add(self.image()))
    }
}

pub fn finish(color: Color, roughness: f32, map: &Option<Handle<Image>>) -> StandardMaterial {
    // Compensar el brillo medio del mapa sin alterar el tono de la paleta.
    let base_color = if map.is_some() {
        let c = color.to_linear();
        let gain = 255.0 / 221.0;
        Color::linear_rgb(c.red * gain, c.green * gain, c.blue * gain)
    } else {
        color
    };
    StandardMaterial {
        base_color,
        base_color_texture: map.clone(),
        perceptual_roughness: roughness,
        ..default()
    }
}

/// Proyección según la normal de cada cara. Solo para piezas fijas del edificio.
pub fn block(center: Vec3, size: Vec3) -> Mesh {
    let mut mesh = Mesh::from(Cuboid::from_size(size));
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        unreachable!()
    };
    let Some(VertexAttributeValues::Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL)
    else {
        unreachable!()
    };
    let uv: Vec<[f32; 2]> = positions
        .iter()
        .zip(normals)
        .map(|(p, n)| {
            let pos = center + Vec3::from_array(*p);
            let plane = if n[1] != 0.0 {
                pos.xz()
            } else if n[0] != 0.0 {
                pos.zy()
            } else {
                pos.xy()
            };
            (plane / METRES).to_array()
        })
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn complete_mips_and_opaque_pixels() {
        let mut bytes = 0;
        for surface in [
            Surface::Oak,
            Surface::Carpet,
            Surface::Concrete,
            Surface::Tile,
        ] {
            let image = surface.image();
            let pixels = image.data.unwrap();
            let total: usize = (0..image.texture_descriptor.mip_level_count)
                .map(|i| (image.texture_descriptor.size.width as usize >> i).pow(2) * 4)
                .sum();
            assert_eq!(pixels.len(), total);
            assert!(pixels.chunks_exact(4).all(|p| p[3] == 255));
            assert!((210..=230).contains(&pixels[total - 4]));
            bytes += total;
        }
        assert_eq!(bytes, 611664);
    }

    #[test]
    fn corridor_wrap_preserves_floor_pattern() {
        let offset = crate::level::CORRIDOR_PERIOD / METRES;
        assert_eq!(offset.fract(), 0.0);
        let size = Vec3::new(108.0, 0.1, 2.5);
        let mesh = block(Vec3::ZERO, size);
        let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!()
        };
        assert!(uv.contains(&[27.0, 0.625]));
        assert!(uv.contains(&[-27.0, -0.625]));
    }
}
