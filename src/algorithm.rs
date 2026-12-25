//! ImageHash phash_simple uses a horizontal DCT on the first eight rows of a
//! 32×32 grayscale image. Frequencies 1 through 8 share one mean threshold.

use perceptual_core::math::low_dct;
use perceptual_core::pixels::{gray_lanczos, pack_hex};

pub fn hash(image: &crate::Rgb<'_>) -> Vec<String> {
    let gray = gray_lanczos(image, 32, 32);
    let mut coefficients = [0.0; 64];
    for (row, output) in gray.chunks_exact(32).zip(coefficients.chunks_exact_mut(8)) {
        let input: [f64; 32] = std::array::from_fn(|x| f64::from(row[x]));
        output.copy_from_slice(&low_dct(input)[1..]);
    }
    let mean = coefficients.iter().sum::<f64>() / 64.0;
    vec![pack_hex(coefficients.into_iter().map(|value| value > mean))]
}

#[test]
fn matches_imagehash_row_transform_and_global_mean() {
    let mut pixels = [0; 32 * 32 * 3];
    for (i, pixel) in pixels.chunks_exact_mut(3).enumerate() {
        let (x, y) = (i % 32, i / 32);
        pixel.fill(((17 * x + 23 * y + 3 * x * y) % 256) as u8);
    }
    let image = crate::Rgb {
        width: 32,
        height: 32,
        pixels: &pixels,
    };
    assert_eq!(hash(&image), ["082553a97cfeffef"]);
}
