use std::f64::consts::FRAC_1_SQRT_2;

use glam::DVec2;

use crate::chunk::COLUMN_HEIGHT;

const OCTAVES: [(f64, f64); 4] = [(128.0, 40.0), (64.0, 18.0), (32.0, 8.0), (16.0, 3.0)];
const SEED_STEP: u64 = 0x9e37_79b9_7f4a_7c15;
const GRADIENTS: [DVec2; 8] = [
    DVec2::X,
    DVec2::NEG_X,
    DVec2::Y,
    DVec2::NEG_Y,
    DVec2::new(FRAC_1_SQRT_2, FRAC_1_SQRT_2),
    DVec2::new(-FRAC_1_SQRT_2, FRAC_1_SQRT_2),
    DVec2::new(FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
    DVec2::new(-FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
];

pub(super) fn height(world_xz: DVec2, seed: u64) -> i32 {
    let point = world_xz + DVec2::new(19.5, -37.5);
    let mut height = COLUMN_HEIGHT as f64 / 4.0;
    let mut layer_seed = seed;
    for (wavelength, amplitude) in OCTAVES {
        height += perlin(point / wavelength, layer_seed) * amplitude;
        layer_seed = layer_seed.wrapping_add(SEED_STEP);
    }
    (height.round() as i32).clamp(1, COLUMN_HEIGHT as i32)
}

fn perlin(point: DVec2, seed: u64) -> f64 {
    let cell = point.floor();
    let local = point - cell;
    let x = cell.x as i64;
    let z = cell.y as i64;

    let near_left = gradient(x, z, seed).dot(local);
    let near_right = gradient(x + 1, z, seed).dot(local - DVec2::X);
    let far_left = gradient(x, z + 1, seed).dot(local - DVec2::Y);
    let far_right = gradient(x + 1, z + 1, seed).dot(local - DVec2::ONE);

    let blend_x = fade(local.x);
    let near = near_left + (near_right - near_left) * blend_x;
    let far = far_left + (far_right - far_left) * blend_x;

    near + (far - near) * fade(local.y)
}

fn fade(t: f64) -> f64 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn gradient(x: i64, z: i64, seed: u64) -> DVec2 {
    let hash = seed
        ^ (x as u64).wrapping_mul(0x517c_c1b7_2722_0a95)
        ^ (z as u64).wrapping_mul(0x6eed_0e9d_a4d9_4a4f);

    let hash = (hash ^ (hash >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let hash = (hash ^ (hash >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    let hash = hash ^ (hash >> 31);

    GRADIENTS[(hash & 7) as usize]
}
