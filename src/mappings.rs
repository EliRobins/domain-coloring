use complex::Complex;
use complex_macro::complex;

#[allow(dead_code)]
pub fn transition(f: impl Fn(Complex) -> Complex, z: Complex, p: f64) -> Complex {
    z * (1.0 - p) + f(z) * p
}

#[allow(dead_code)]
pub fn zeta(z: Complex) -> Complex {
    eta(z) / (complex!(1) - complex!(2).pow(complex!(1) - z))
}

#[allow(dead_code)]
pub fn eta(z: Complex) -> Complex {
    if z.x <= 0.0 { return complex!(0) }

    const ITERATIONS: usize = 100;
    let mut sum = complex!(0.0);
    let mut sign = 1.0;

    for k in 1..=ITERATIONS {
        sum += Complex::pow(Complex::from(1.0 / k as f64), z) * sign;
        sign = -sign;
    }

    sum
}
