//! The four functions every oscillator is made of, written so that the compiler can run them four or eight at a time:
//! no branches, no tables, no library calls.

/// a * b + c, in one instruction where the processor has one.
#[inline(always)]
pub fn mla(a: f32, b: f32, c: f32) -> f32 {
    if cfg!(any(target_arch = "aarch64", target_feature = "fma")) { a.mul_add(b, c) } else { a * b + c }
}

/// The smaller of two numbers that are numbers, in one instruction everywhere.
#[inline(always)]
pub fn least(a: f32, b: f32) -> f32 {
    if cfg!(target_arch = "aarch64") {
        a.min(b)
    } else if a < b {
        a
    } else {
        b
    }
}

/// The larger one.
#[inline(always)]
pub fn most(a: f32, b: f32) -> f32 {
    if cfg!(target_arch = "aarch64") {
        a.max(b)
    } else if a > b {
        a
    } else {
        b
    }
}

/// Towards zero. Only for numbers an `i32` can hold, which is all there is in here: a plain cast would check.
#[inline(always)]
pub fn int(x: f32) -> i32 {
    debug_assert!(x.is_finite() && x.abs() < 2e9);
    // the bound above
    unsafe { x.to_int_unchecked() }
}

/// Splits off the whole part of an exponent: what is left, -0.5 to 0.5, and 2 to the whole part.
#[inline(always)]
fn split(x: f32) -> (f32, f32) {
    const MAGIC: f32 = 12_582_912.0; // 1.5 * 2^23: adding it rounds to an integer that sits in the low bits
    let t = x + MAGIC;
    (x - (t - MAGIC), f32::from_bits(t.to_bits().wrapping_shl(23).wrapping_add(127 << 23)))
}

/// 2^x, for |x| up to 120. Relative error below 3e-6.
#[inline(always)]
pub fn exp2(x: f32) -> f32 {
    let (f, whole) = split(x);
    mla(f, mla(f, mla(f, mla(f, 0.009_570_104, 0.055_917_862), 0.240_247_45), 0.693_121_8), 0.999_999_3) * whole
}

/// The same to 0.0007 dB.
#[inline(always)]
pub fn exp2_rough(x: f32) -> f32 {
    let (f, whole) = split(x);
    mla(f, mla(f, mla(f, 0.055_171_687, 0.242_611_14), 0.693_261), 0.999_928_1) * whole
}

/// The fractional part of a number that is not negative.
#[inline(always)]
pub fn fract(x: f32) -> f32 {
    x - int(x) as f32
}

/// sin(2 pi x).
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

/// sin(x pi / 2) for x between -1 and 1. Error below 6e-7.
#[inline(always)]
pub fn sin_quarter(x: f32) -> f32 {
    let z = x * x;
    x * mla(z, mla(z, mla(z, -0.004_333_095, 0.079_434_34), -0.645_892_85), 1.570_791)
}

/// sin(2 pi x) for x between -1/4 and 1/4.
#[inline(always)]
pub fn odd(x: f32) -> f32 {
    sin_quarter(4.0 * x)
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
