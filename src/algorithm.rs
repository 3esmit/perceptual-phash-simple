//! ImageHash phash_simple uses a horizontal DCT on the first eight rows of a
//! 32×32 grayscale image. Frequencies 1 through 8 share one mean threshold.

use crate::dct::low_dct;
use perceptual_core::pixels::{gray_lanczos, pack_hex};

pub fn hash(image: &crate::Rgb<'_>) -> Vec<String> {
    let gray = gray_lanczos(image, 32, 32);
    let mut coefficients = [0.0; 64];
    for (row, output) in gray.chunks_exact(32).zip(coefficients.chunks_exact_mut(8)) {
        let input: [f64; 32] = std::array::from_fn(|x| f64::from(row[x]));
        output.copy_from_slice(&low_dct(input)[1..]);
    }
    // NumPy sums a contiguous 64-value array in eight independent
    // accumulators before a pairwise reduction. Near zero, even the
    // sign of a sequential sum may differ.
    let mut sums = [0.; 8];
    for row in coefficients.chunks_exact(8) {
        for (sum, v) in sums.iter_mut().zip(row) {
            *sum += v;
        }
    }
    let [a, b, c, d, e, f, g, h] = sums;
    let mean = (((a + b) + (c + d)) + ((e + f) + (g + h))) / 64.;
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

#[test]
fn opposite_impulses_cancel_in_numpy_mean() {
    for (x, expected) in [
        (1, "ff00000000000000"),
        (13, "9867000000000000"),
        (17, "33cc000000000000"),
    ] {
        let mut pixels = [[127; 3]; 1024];
        pixels[x] = [254; 3];
        pixels[32 + x] = [0; 3];
        let image = crate::Rgb {
            width: 32,
            height: 32,
            pixels: pixels.as_flattened(),
        };
        assert_eq!(hash(&image), [expected]);
    }
}
