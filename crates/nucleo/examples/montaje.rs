//! Herramienta de desarrollo: junta varias imágenes en una hoja de contactos (4 por fila, 360 px de alto).
//! Uso: montaje <salida.jpg> <imagen>...
use image::{GenericImage, RgbImage};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let alto = 360u32;
    let imgs: Vec<_> = a[2..]
        .iter()
        .filter_map(|r| image::open(r).ok())
        .map(|i| {
            let w = (i.width() as f32 * alto as f32 / i.height() as f32).round() as u32;
            i.resize_exact(w.max(1), alto, image::imageops::FilterType::Triangle).to_rgb8()
        })
        .collect();
    let filas: Vec<&[RgbImage]> = imgs.chunks(4).collect();
    let ancho = filas.iter().map(|f| f.iter().map(|i| i.width() + 10).sum::<u32>()).max().unwrap_or(1);
    let mut hoja = RgbImage::from_pixel(ancho, (alto + 10) * filas.len() as u32, image::Rgb([128, 128, 128]));
    for (k, fila) in filas.iter().enumerate() {
        let mut x = 0;
        for i in fila.iter() {
            hoja.copy_from(i, x, k as u32 * (alto + 10)).unwrap();
            x += i.width() + 10;
        }
    }
    hoja.save(&a[1]).unwrap();
}
