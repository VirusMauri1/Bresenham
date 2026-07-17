use crate::framebuffer::Framebuffer;
use crate::line::line_bresenham;
use raylib::prelude::*;

/// Dibuja el contorno de un polígono cerrado, uniendo cada vértice con el
/// siguiente (y el último con el primero) usando el algoritmo de Bresenham.
pub fn draw_polygon(framebuffer: &mut Framebuffer, points: &[Vector2]) {
    let n = points.len();
    if n < 2 {
        return;
    }

    for i in 0..n {
        let start = points[i];
        let end = points[(i + 1) % n];
        line_bresenham(framebuffer, start, end);
    }
}

/// Rellena un polígono usando el algoritmo de "scanline fill": para cada
/// fila (y) calcula en qué puntos x los bordes del polígono la cruzan,
/// ordena esas intersecciones y pinta por pares (dentro/fuera).
pub fn fill_polygon(framebuffer: &mut Framebuffer, points: &[Vector2]) {
    let n = points.len();
    if n < 3 {
        return;
    }

    let min_y = points
        .iter()
        .map(|p| p.y.round() as i32)
        .min()
        .unwrap();
    let max_y = points
        .iter()
        .map(|p| p.y.round() as i32)
        .max()
        .unwrap();

    for y in min_y..=max_y {
        let y_f = y as f32;
        let mut intersections: Vec<f32> = Vec::new();

        for i in 0..n {
            let p1 = points[i];
            let p2 = points[(i + 1) % n];

            let (y1, y2) = (p1.y, p2.y);

            // Ignora aristas horizontales (no aportan una intersección útil)
            if y1 == y2 {
                continue;
            }

            let y_min = y1.min(y2);
            let y_max = y1.max(y2);

            if y_f >= y_min && y_f < y_max {
                let x = p1.x + (y_f - y1) * (p2.x - p1.x) / (y2 - y1);
                intersections.push(x);
            }
        }

        intersections.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let mut i = 0;
        while i + 1 < intersections.len() {
            let x_start = intersections[i].round() as i32;
            let x_end = intersections[i + 1].round() as i32;

            for x in x_start..=x_end {
                framebuffer.point(x, y);
            }

            i += 2;
        }
    }
}