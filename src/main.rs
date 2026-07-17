mod framebuffer;
mod line;
mod polygon;

use framebuffer::Framebuffer;
use line::{line_bresenham, line_dda, line_slope};
use polygon::{draw_polygon, fill_polygon};
use raylib::prelude::*;

fn hexagon() -> Vec<Vector2> {
    let center = Vector2::new(150.0, 155.0);
    let radius = 70.0;
    let sides = 6;

    (0..sides)
        .map(|i| {
            let angle = std::f32::consts::PI / 2.0 + (i as f32) * std::f32::consts::TAU / sides as f32;
            Vector2::new(center.x + radius * angle.cos(), center.y - radius * angle.sin())
        })
        .collect()
}

fn main() {
    let width = 300;
    let height = 300;
    let start = Vector2::new(40.0, 220.0);
    let end = Vector2::new(width as f32 - 40.0, 40.0);

    // Función de la pendiente (verde)
    let mut fb_slope = Framebuffer::new(width, 220);
    fb_slope.set_background_color(Color::new(26, 27, 46, 255));
    fb_slope.clear();
    fb_slope.set_current_color(Color::new(46, 139, 87, 255));
    line_slope(&mut fb_slope, start, end);
    fb_slope.render_to_file("out_slope.bmp");
    fb_slope.render_to_file("out_slope.png");

    // DDA (amarillo/oliva)
    let mut fb_dda = Framebuffer::new(width, 220);
    fb_dda.set_background_color(Color::new(26, 27, 46, 255));
    fb_dda.clear();
    fb_dda.set_current_color(Color::new(154, 140, 26, 255));
    line_dda(&mut fb_dda, start, end);
    fb_dda.render_to_file("out_dda.bmp");
    fb_dda.render_to_file("out_dda.png");

    // Bresenham (rojo/vino)
    let mut fb_bres = Framebuffer::new(width, 220);
    fb_bres.set_background_color(Color::new(26, 27, 46, 255));
    fb_bres.clear();
    fb_bres.set_current_color(Color::new(139, 0, 60, 255));
    line_bresenham(&mut fb_bres, start, end);
    fb_bres.render_to_file("out_bresenham.bmp");
    fb_bres.render_to_file("out_bresenham.png");

    let hex = hexagon();

    // Polígono cerrado con Bresenham (fondo durazno, contorno rojo)
    let mut fb_poly = Framebuffer::new(width, height);
    fb_poly.set_background_color(Color::new(250, 214, 165, 255));
    fb_poly.clear();
    fb_poly.set_current_color(Color::new(220, 20, 60, 255));
    draw_polygon(&mut fb_poly, &hex);
    fb_poly.render_to_file("out_polygon.bmp");
    fb_poly.render_to_file("out_polygon.png");

    // Polígono relleno (fondo durazno, relleno naranja, contorno rojo)
    let mut fb_fill = Framebuffer::new(width, height);
    fb_fill.set_background_color(Color::new(250, 214, 165, 255));
    fb_fill.clear();
    fb_fill.set_current_color(Color::new(250, 166, 74, 255));
    fill_polygon(&mut fb_fill, &hex);
    fb_fill.set_current_color(Color::new(220, 20, 60, 255));
    draw_polygon(&mut fb_fill, &hex);
    fb_fill.render_to_file("out_polygon_fill.bmp");
    fb_fill.render_to_file("out_polygon_fill.png");

    println!(
        "Listo: out_slope, out_dda, out_bresenham, out_polygon y out_polygon_fill (.bmp / .png)"
    );
}