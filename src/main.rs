mod plotting;

use macroquad::prelude::*;

use plotting::{Mapping, App, draw_frame, process_input};

use complex::Complex;

use interp::*;
use camera_macroquad::Camera;

#[allow(dead_code)]
pub fn transition(f: impl Fn(Complex) -> Complex, z: Complex, p: f64) -> Complex {
    z * (1f64 - p) + f(z) * p
}

#[macroquad::main("Domain Coloring")]
async fn main() {
    let mut camera = Camera::new();

    let mappings = vec![
        //Mapping::new(|z, _| z, lerp),
        //Mapping::new(|z, p| Complex::pow(z, Complex::from(1f64 + 1f64 * p)), ease_in_out),
        //Mapping::new(|z, p| Complex::pow(z, Complex::from(1f64 - 0.5f64 * p)), ease_in_out),
        Mapping::new(|z, p| transition(|w| w * (w * w * w - w * w + w * 4f64), z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|_w| Complex::new_re(0f64), z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| Complex::new_re(1f64) / (w - Complex::new_im(1f64)), z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| w * w - w * 2f64 + Complex::new_re(3f64), z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| Complex::sin(w) / w, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| Complex::from(1f64) / (Complex::from(1f64) + Complex::exp(-w)), z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| w / (Complex::from(1f64) + w), z, p), ease_in_out),
        //Mapping::new(|z, p| z / (Complex::from(1.0) - z * p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| Complex::pow(w, Complex::from(2f64)), z, p), ease_in_out),
        //Mapping::new(|z, p| transition(Complex::log, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(Complex::exp, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| Complex::pow(Complex::sin(w), Complex::new_re(5f64)) / Complex::pow(w, Complex::new_re(3f64)), z, p), ease_in_out),
        //Mapping::new(|z, p| Complex::exp(z * Complex::from(p)) * Complex::pow(z, Complex::from(1f64 - p)), ease_in_out),
        //Mapping::new(|z, p| transition(Complex::sin, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(Complex::asin, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(Complex::atan, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(Complex::cos, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(Complex::tan, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| Complex::exp(Complex::sin(w)), z, p), ease_in_out),
        //Mapping::new(|z, p| transition(mappings::zeta, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| Complex::exp(Complex::new_im(w.arg())), z, p), ease_in_out),
    ];

    let mapping = &mappings[0];

    let mut app = App::new();

    draw_frame(&camera, mapping, &app);
    loop {
        if is_key_pressed(KeyCode::Q) { break; }
        process_input(&mut camera, &mut app);
        draw_frame(&camera, mapping, &app);
        next_frame().await;
    }
}
