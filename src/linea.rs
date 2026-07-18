use image::{Rgb, RgbImage};
use crate::punto::Punto;

pub fn dibujar_linea(img: &mut RgbImage, p1: Punto, p2: Punto, color: Rgb<u8>) {
    let (x1, y1) = p1;
    let (x2, y2) = p2;

    let mut x1 = x1.round() as i64;
    let mut y1 = y1.round() as i64;
    let x2 = x2.round() as i64;
    let y2 = y2.round() as i64;

    let dx = (x2 - x1).abs();
    let dy = -(y2 - y1).abs();
    let sx = if x1 < x2 { 1 } else { -1 };
    let sy = if y1 < y2 { 1 } else { -1 };
    let mut err = dx + dy;

    loop {
        if x1 >= 0 && y1 >= 0 && (x1 as u32) < img.width() && (y1 as u32) < img.height() {
            img.put_pixel(x1 as u32, y1 as u32, color);
        }
        if x1 == x2 && y1 == y2 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x1 += sx;
        }
        if e2 <= dx {
            err += dx;
            y1 += sy;
        }
    }
}

pub fn dibujar_contorno(img: &mut RgbImage, puntos: &[Punto], color: Rgb<u8>) {
    let n = puntos.len();
    for i in 0..n {
        let p1 = puntos[i];
        let p2 = puntos[(i + 1) % n];
        dibujar_linea(img, p1, p2, color);
    }
}
