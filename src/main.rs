mod plotting;
mod mappings;

use macroquad::prelude::*;
use camera_macroquad::Camera;

#[allow(unused)]
use complex::Complex;

#[allow(unused)]
use plotting::{Mapping, App, draw_frame, process_input};

#[allow(unused)]
use mappings::*;

#[allow(unused)]
use complex_macro::complex;

#[allow(unused)]
use interp::*;

#[macroquad::main("Domain Coloring")]
async fn main() {
    let mut camera = Camera::new();

    let mappings = vec![
        //Mapping::new(|z, _| z, lerp),
        //Mapping::new(|z, p| z.pow(complex!(1.0 + 1.0{p})), ease_in_out),
        //Mapping::new(|z, p| z.pow(complex!(1.0 - 0.5{p})), ease_in_out),
        //Mapping::new(|z, p| transition(|w| w * (w * w * w - w * w + w * 4.0), z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|_w| complex!(0.0), z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| complex!(1.0) / (w - complex!(1.0)), z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| w * w - w * 2.0 + complex!(3.0), z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| Complex::sin(w) / w, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| complex!(1.0) / (complex!(1.0) + Complex::exp(-w)), z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| w / (complex!(1.0) + w), z, p), ease_in_out),
        //Mapping::new(|z, p| z / (complex!(1.0) - z * p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| w.pow(complex!(2.0)), z, p), ease_in_out),
        //Mapping::new(|z, p| transition(Complex::log, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(Complex::exp, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| Complex::sin(w).pow(complex!(5.0)) / w.pow(complex!(3.0)), z, p), ease_in_out),
        //Mapping::new(|z, p| Complex::exp(z * complex!({p})) * Complex::pow(z, complex!(1 - {p})), ease_in_out),
        //Mapping::new(|z, p| transition(Complex::sin, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(Complex::asin, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(Complex::atan, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(Complex::cos, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(Complex::tan, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(|w| Complex::exp(Complex::sin(w)), z, p), ease_in_out),
        //Mapping::new(|z, p| transition(mappings::zeta, z, p), ease_in_out),
        //Mapping::new(|z, p| transition(mappings::eta, z, p), ease_in_out),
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
