//! The first nine outputs of SciPy's unnormalized 32-point DCT-II.
//!
//! Specialized from pocketfft (T_dcst23, radb2, radb4). See POCKETFFT-LICENSE.
//! A direct cosine sum rounds differently at the median. Reproduce the
//! inverse real FFT in radix order 2, 4, 4, including the intermediate sums.

use std::f64::consts::{FRAC_1_SQRT_2, SQRT_2};

// (cos, sin) for k*pi/16, k=1..7, from pocketfft's reduced angles.
// At pi/4 the sine and cosine differ by one ulp.
const ROOTS: [(f64, f64); 7] = [
    (0.9807852804032304, 0.19509032201612825),
    (0.9238795325112867, 0.3826834323650898),
    (0.8314696123025452, 0.5555702330196022),
    (FRAC_1_SQRT_2.next_down(), FRAC_1_SQRT_2),
    (0.5555702330196022, 0.8314696123025452),
    (0.3826834323650898, 0.9238795325112867),
    (0.19509032201612825, 0.9807852804032304),
];

// Paired cosines at k*pi/64 and (32-k)*pi/64. The second angle
// is composed with pi/4, not computed as sin(k*pi/64).
const ROTATIONS: [(f64, f64); 8] = [
    (0.9987954562051724, 0.04906767432741799),
    (0.9951847266721969, 0.09801714032956049),
    (0.989176509964781, 0.14673047445536164),
    ROOTS[0],
    (0.970031253194544, 0.24298017990326393),
    (0.9569403357322088, 0.2902846772544623),
    (0.9415440651830208, 0.33688985339221994),
    (ROOTS[1].0, 0.38268343236508967),
];

fn rotate((c, s): (f64, f64), re: f64, im: f64) -> [f64; 2] {
    [c * re - s * im, c * im + s * re]
}

// Inverse real FFT of 16 samples in half-complex form.
fn inverse16(v: &[f64; 16]) -> [f64; 16] {
    let x = v[0] + v[15];
    let y = v[0] - v[15];
    let u = v[3] - v[11];
    let w = v[12] + v[4];
    let a = v[1] + v[13];
    let b = v[1] - v[13];
    let c = v[2] + v[14];
    let d = v[2] - v[14];
    let e = v[9] + v[5];
    let f = v[9] - v[5];
    let g = v[10] + v[6];
    let h = v[10] - v[6];
    let pairs = [
        [a + e, d + h],
        rotate(ROOTS[1], b - g, c + f),
        rotate(ROOTS[3], a - e, d - h),
        rotate(ROOTS[5], b + g, c - f),
    ];
    let dc = [
        x + 2.0 * v[7],
        y - 2.0 * v[8],
        x - 2.0 * v[7],
        y + 2.0 * v[8],
    ];
    let nyquist = [
        2.0 * (v[3] + v[11]),
        SQRT_2 * (u - w),
        2.0 * (v[12] - v[4]),
        -SQRT_2 * (u + w),
    ];
    let mut out = [0.; 16];
    for k in 0..4 {
        let even = dc[k] + nyquist[k];
        let odd = dc[k] - nyquist[k];
        let [re, im] = pairs[k];
        out[k] = even + 2. * re;
        out[k + 4] = odd - 2. * im;
        out[k + 8] = even - 2. * re;
        out[k + 12] = odd + 2. * im;
    }
    out
}

pub(crate) fn low_dct(mut v: [f64; 32]) -> [f64; 9] {
    for pair in v[1..31].chunks_exact_mut(2) {
        let (a, b) = (pair[0], pair[1]);
        (pair[0], pair[1]) = (a + b, b - a);
    }
    let mut even = [0.; 16];
    let mut odd = [0.; 16];
    even[0] = 2. * (v[0] + v[31]);
    odd[0] = 2. * (v[0] - v[31]);
    even[15] = 2. * v[15];
    odd[15] = -2. * v[16];
    for (k, root) in ROOTS.into_iter().enumerate() {
        let i = 2 * k + 1;
        let j = 30 - i;
        even[i] = v[i] + v[j];
        even[i + 1] = v[i + 1] - v[j + 1];
        let [re, im] = rotate(root, v[i] - v[j], v[i + 1] + v[j + 1]);
        odd[i] = re;
        odd[i + 1] = im;
    }
    let parts = [inverse16(&even), inverse16(&odd)];
    let mut out = [0.; 9];
    out[0] = parts[0][0];
    for (i, (c, s)) in ROTATIONS.into_iter().enumerate() {
        let k = i + 1;
        let a = parts[k % 2][k / 2];
        let b = parts[k % 2][(32 - k) / 2];
        out[k] = 0.5 * ((c * b + s * a) + (c * a - s * b));
    }
    out
}
