use macroquad::prelude::*;

use complex::Complex;
use ::camera::{Camera, Keybinds};

use std::f64::consts;

#[allow(dead_code)]
pub fn hsl_to_rgb(hue: f64, saturation: f64, lightness: f64) -> (f64, f64, f64) {
    //let chroma = (1f64 - f64::abs(2f64 * lightness - 1f64)) * saturation;
    let chroma = 2f64 * lightness * (1f64 - lightness) * saturation;
    let h_prime = (3f64 * hue / consts::PI).rem_euclid(6f64);
    let x = chroma * (1f64 - f64::abs(h_prime.rem_euclid(2f64) - 1f64));
    let (r1, g1, b1) = if 0f64 <= h_prime && h_prime < 1f64 {
        (chroma, x, 0f64)
    } else if 1f64 <= h_prime && h_prime < 2f64 {
        (x, chroma, 0f64)
    } else if 2f64 <= h_prime && h_prime < 3f64 {
        (0f64, chroma, x)
    } else if 3f64 <= h_prime && h_prime < 4f64 {
        (0f64, x, chroma)
    } else if 4f64 <= h_prime && h_prime < 5f64 {
        (x, 0f64, chroma)
    } else if 5f64 <= h_prime && h_prime < 6f64 {
        (chroma, 0f64, x)
    } else {
        (0f64, 0f64, 0f64)
    };
    let m = lightness - chroma / 2f64;
    (r1 + m, g1 + m, b1 + m)
}

#[allow(dead_code)]
pub fn default_color(hue: f64, _saturation: f64, lightness: f64) -> (f64, f64, f64) {
    let r_hue = (1f64 + f64::cos(hue)) / 2f64;
    let g_hue = (1f64 + f64::cos(hue - consts::TAU / 3f64)) / 2f64;
    let b_hue = (1f64 + f64::cos(hue + consts::TAU / 3f64)) / 2f64;
    (r_hue * lightness, g_hue * lightness, b_hue * lightness)
}



pub struct Mapping {
    pub mapping: Box<dyn Fn(Complex, f64) -> Complex>,
    pub animation: Box<dyn Fn(f32) -> f32>,
}

impl Mapping {
    const X_DENSITY: f32 = 0.4;
    const Y_DENSITY: f32 = 0.4;
    const ANGLE_OFFSET: f64 = consts::TAU / 3f64;

    pub fn new(mapping: impl Fn(Complex, f64) -> Complex + 'static, animation: impl Fn(f32) -> f32 + 'static) -> Self {
        Self {
            mapping: Box::new(mapping),
            animation: Box::new(animation),
        }
    }

    pub fn complex_to_color(z: Complex, color_mode: &ColorMode) -> Color {
        let angle = z.arg() + Self::ANGLE_OFFSET;
        let scale = 2f64 * f64::atan(z.magnitude()) / consts::PI;
        let color = match color_mode {
            ColorMode::Default => default_color(angle, 1f64, scale),
            ColorMode::HSL => hsl_to_rgb(angle, 1f64, scale),
        };

        Color {
            r: color.0 as f32,
            g: color.1 as f32,
            b: color.2 as f32,
            a: 1f32,
        }
    }

    pub fn plot(&self, camera: &Camera, app: &App) {
        let bounds = ((screen_width() * Self::X_DENSITY) as usize, (screen_height() * Self::Y_DENSITY) as usize);
        let map = &self.mapping;
        let animate = &self.animation;

        for x_index in 0 .. bounds.0 {
            for y_index in 0 .. bounds.1 {
                let (x, y) = (x_index as f32 / Self::X_DENSITY, y_index as f32 / Self::Y_DENSITY);
                let z = Complex::from(camera.graph_coords(&Vec2::new(x, y)));
                let color = Self::complex_to_color(map(z, animate(app.t) as f64), &app.color_mode);
                draw_rectangle(x, y, 1f32 / Self::X_DENSITY, 1f32 / Self::Y_DENSITY, color);
            }
        }
    }
}

pub fn draw_frame(camera: &Camera, mapping: &Mapping, app: &App) {
    const BACKGROUND_COLOR: Color = BLACK;

    clear_background(BACKGROUND_COLOR);

    mapping.plot(camera, app);

    draw_fps();
    draw_text(format!("t: {:.3}", app.t), 2.0, 40.0, 30.0, WHITE);

}

pub fn process_input(camera: &mut Camera, app: &mut App) {
    if is_key_down(KeyCode::Left) {
        app.t = clamp(app.t - get_frame_time() / App::TRANSITION_TIME, 0f32, 1f32);
    }

    if is_key_down(KeyCode::Right) {
        app.t = clamp(app.t + get_frame_time() / App::TRANSITION_TIME, 0f32, 1f32);
    }

    if is_key_down(KeyCode::C) {
        match app.color_mode {
            ColorMode::Default => app.color_mode = ColorMode::HSL,
            ColorMode::HSL => app.color_mode = ColorMode::Default,
        }
    }

    let keybinds = Keybinds::new(MouseButton::Left, KeyCode::H);
    camera.process_input(&keybinds);
}

pub enum ColorMode {
    Default,
    HSL,
}

pub struct App {
    pub t: f32,
    pub color_mode: ColorMode,
}

impl App {
    const TRANSITION_TIME: f32 = 2.0; // Seconds

    pub fn new() -> Self {
        Self {
            t: 0f32,
            color_mode: ColorMode::HSL,
        }
    }
}
