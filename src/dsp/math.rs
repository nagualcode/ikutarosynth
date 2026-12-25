//! The four functions every oscillator is made of, written so that the compiler can run them four or eight at a time:
//! no branches, no tables, no library calls.

/// 2^x, for |x| up to 120. Relative error below 3e-6.
#[inline(always)]
pub fn exp2(x: f32) -> f32 {
    const MAGIC: f32 = 12_582_912.0; // 1.5 * 2^23: adding it rounds to an integer that sits in the low bits
    let t = x + MAGIC;
    let f = x - (t - MAGIC);
    let scale = f32::from_bits(t.to_bits().wrapping_shl(23).wrapping_add(127 << 23));
    let p = 1.0 + f * (std::f32::consts::LN_2 + f * (0.240_226_5 + f * (0.055_504_1 + f * (0.009_618_13 + f * 0.001_333_36))));
    p * scale
}

/// The fractional part of a number that is not negative.
#[inline(always)]
pub fn fract(x: f32) -> f32 {
    x - (x as i32) as f32
}

/// sin(2 pi x). Error below 4e-6.
#[inline(always)]
pub fn sin_turn(x: f32) -> f32 {
    const MAGIC: f32 = 12_582_912.0;
    let x = x - ((x + MAGIC) - MAGIC); // -0.5 ..= 0.5
    let fold = 0.25 - (0.25 - x.abs()).abs(); // the quarter turn that carries the magnitude
    odd(fold).copysign(x)
}

/// cos(2 pi x).
#[inline(always)]
pub fn cos_turn(x: f32) -> f32 {
    sin_turn(x + 0.25)
}

/// sin(x pi / 2) for x between 0 and 1.
#[inline(always)]
pub fn sin_quarter(x: f32) -> f32 {
    odd(x * 0.25)
}

#[inline(always)]
fn odd(y: f32) -> f32 {
    let z = y * y;
    y * (std::f32::consts::TAU + z * (-41.341_7 + z * (81.605_2 + z * (-76.704_9 + z * 41.4))))
}

/// A level step is a sixteenth of an octave: 0.376 dB.
pub const STEPS_PER_OCTAVE: f32 = 16.0;

pub fn db(x: f32) -> f32 {
    10f32.powf(x * 0.05)
}

/// A curve through a handful of points, straight between them.
pub fn curve(points: &[(f32, f32)], x: f32) -> f32 {
    let mut last = points[0];
    if x <= last.0 {
        return last.1;
    }
    for &p in &points[1..] {
        if x <= p.0 {
            return last.1 + (p.1 - last.1) * (x - last.0) / (p.0 - last.0);
        }
        last = p;
    }
    last.1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fast_functions_are_accurate() {
        for i in -4000..4000 {
            let x = i as f32 * 0.0137;
            let e = exp2(x) / 2f64.powf(x as f64) as f32 - 1.0;
            assert!(e.abs() < 4e-6, "exp2({x}) off by {e}");
            let s = sin_turn(x) - (std::f64::consts::TAU * (x as f64)).sin() as f32;
            assert!(s.abs() < 3e-5, "sin({x}) off by {s}");
        }
        for i in 0..=100 {
            let x = i as f32 * 0.01;
            assert!((sin_quarter(x) - (x * std::f32::consts::FRAC_PI_2).sin()).abs() < 5e-6);
        }
    }
}
