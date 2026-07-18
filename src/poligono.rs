
use image::{Rgb, RgbImage};
use crate::punto::Punto;
use crate::linea::dibujar_contorno;

pub struct Poligono {
    pub contornos: Vec<Vec<Punto>>,
    pub color_relleno: Rgb<u8>,
    pub color_linea: Rgb<u8>,
}

struct Arista {
    y1: f64,
    y2: f64,
    x_en_y1: f64,
    pendiente_inv: f64, // dx/dy
}

impl Poligono {
    pub fn new(contornos: Vec<Vec<Punto>>, color_relleno: Rgb<u8>, color_linea: Rgb<u8>) -> Self {
        Poligono {
            contornos,
            color_relleno,
            color_linea,
        }
    }

    fn construir_aristas(&self) -> Vec<Arista> {
        let mut aristas = Vec::new();
        for contorno in &self.contornos {
            let n = contorno.len();
            if n < 2 {
                continue;
            }
            for i in 0..n {
                let (x1, y1) = contorno[i];
                let (x2, y2) = contorno[(i + 1) % n];
                if (y1 - y2).abs() < f64::EPSILON {
                    continue; // arista horizontal: se ignora
                }
                aristas.push(Arista {
                    y1,
                    y2,
                    x_en_y1: x1,
                    pendiente_inv: (x2 - x1) / (y2 - y1),
                });
            }
        }
        aristas
    }

    pub fn rellenar(&self, img: &mut RgbImage) {
        let aristas = self.construir_aristas();
        if aristas.is_empty() {
            return;
        }

        let y_min = aristas
            .iter()
            .map(|a| a.y1.min(a.y2))
            .fold(f64::INFINITY, f64::min)
            .floor()
            .max(0.0) as i64;
        let y_max = aristas
            .iter()
            .map(|a| a.y1.max(a.y2))
            .fold(f64::NEG_INFINITY, f64::max)
            .ceil()
            .min(img.height() as f64 - 1.0) as i64;

        for y in y_min..=y_max {
            let y_centro = y as f64 + 0.5; // muestreo en el centro del píxel
            let mut xs: Vec<f64> = Vec::new();

            for a in &aristas {
                let (y_bajo, y_alto) = if a.y1 < a.y2 { (a.y1, a.y2) } else { (a.y2, a.y1) };
                if y_centro >= y_bajo && y_centro < y_alto {
                    let x = a.x_en_y1 + (y_centro - a.y1) * a.pendiente_inv;
                    xs.push(x);
                }
            }

            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());

            let mut i = 0;
            while i + 1 < xs.len() {
                let x_ini = xs[i].round().max(0.0) as i64;
                let x_fin = xs[i + 1].round().min(img.width() as f64) as i64;
                for px in x_ini..x_fin {
                    if px >= 0 && (px as u32) < img.width() {
                        img.put_pixel(px as u32, y as u32, self.color_relleno);
                    }
                }
                i += 2;
            }
        }
    }

    /// Dibuja el/los contorno(s) del polígono con su color de línea.
    pub fn dibujar_borde(&self, img: &mut RgbImage) {
        for contorno in &self.contornos {
            dibujar_contorno(img, contorno, self.color_linea);
        }
    }
}
