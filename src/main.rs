
mod punto;
mod linea;
mod poligono;

use image::{ImageBuffer, Rgb, RgbImage};
use punto::Punto;
use poligono::Poligono;

fn main() {
    // ---- Definición de los polígonos (coordenadas del enunciado) ----

    let poligono1: Vec<Punto> = vec![
        (165.0, 380.0),
        (185.0, 360.0),
        (180.0, 330.0),
        (207.0, 345.0),
        (233.0, 330.0),
        (230.0, 360.0),
        (250.0, 380.0),
        (220.0, 385.0),
        (205.0, 410.0),
        (193.0, 383.0),
    ];

    let poligono2: Vec<Punto> = vec![(321.0, 335.0), (288.0, 286.0), (339.0, 251.0), (374.0, 302.0)];

    let poligono3: Vec<Punto> = vec![(377.0, 249.0), (411.0, 197.0), (436.0, 249.0)];

    let poligono4: Vec<Punto> = vec![
        (413.0, 177.0),
        (448.0, 159.0),
        (502.0, 88.0),
        (553.0, 53.0),
        (535.0, 36.0),
        (676.0, 37.0),
        (660.0, 52.0),
        (750.0, 145.0),
        (761.0, 179.0),
        (672.0, 192.0),
        (659.0, 214.0),
        (615.0, 214.0),
        (632.0, 230.0),
        (580.0, 230.0),
        (597.0, 215.0),
        (552.0, 214.0),
        (517.0, 144.0),
        (466.0, 180.0),
    ];

    // Polígono 5: agujero dentro del Polígono 4, no debe pintarse.
    let poligono5: Vec<Punto> = vec![(682.0, 175.0), (708.0, 120.0), (735.0, 148.0), (739.0, 170.0)];


    let poligonos = vec![
        Poligono::new(
            vec![poligono1],
            Rgb([255, 99, 71]), 
            Rgb([139, 0, 0]),   
        ),
        Poligono::new(
            vec![poligono2],
            Rgb([100, 181, 246]), 
            Rgb([13, 71, 161]),   
        ),
        Poligono::new(
            vec![poligono3],
            Rgb([129, 199, 132]),
            Rgb([27, 94, 32]),    
        ),
        Poligono::new(
            vec![poligono4, poligono5.clone()],
            Rgb([255, 213, 79]),
            Rgb([230, 81, 0]),  
        ),
    ];
    let ancho: u32 = 800;
    let alto: u32 = 450;
    let mut img: RgbImage = ImageBuffer::from_pixel(ancho, alto, Rgb([255, 255, 255]));

    // ---- Relleno de los polígonos 1, 2, 3 y 4 (con agujero) ----
    for poligono in &poligonos {
        poligono.rellenar(&mut img);
    }

    // ---- Trazado de los contornos (líneas) ----
    for poligono in &poligonos {
        poligono.dibujar_borde(&mut img);
    }

    // El Polígono 5 (agujero) se dibuja con su propio contorno para
    // visualizar claramente el borde del hueco, pero nunca se rellena.
    linea::dibujar_contorno(&mut img, &poligono5, Rgb([230, 81, 0]));

    img.save("out.bmp").expect("No se pudo guardar out.bmp");
    println!("out.bmp generado correctamente ({}x{})", ancho, alto);
}