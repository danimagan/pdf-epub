//! Herramienta de desarrollo: las líneas que lee el OCR en unas páginas (caja en píxeles, confianza, texto).
//! Uso: ocr_lineas <archivo.pdf> <pág,pág> [ancho_px]
use image::RgbImage;
use nucleo::{ocr, pdf};
use pdfium_render::prelude::*;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let ancho: i32 = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(1200);
    let pdfium = pdf::cargar_pdfium(None).expect("PDFium");
    let mut lector = ocr::Ocr::cargar(&ocr::carpeta(None).expect("carpeta ocr/"), 8).expect("OCR");
    let doc = pdfium.load_pdf_from_file(&a[0], None).expect("abrir");
    for p in a[1].split(',') {
        let pagina = doc.pages().get(p.parse::<i32>().unwrap() - 1).expect("página");
        let img = pagina.render_with_config(&PdfRenderConfig::new().set_target_width(ancho)).unwrap().as_image().unwrap().to_rgb8();
        let img = RgbImage::from_raw(img.width(), img.height(), img.into_raw()).unwrap();
        println!("== página {p} ({}×{})", img.width(), img.height());
        for l in lector.leer(&img).expect("leer") {
            println!("{:5.0} {:5.0} {:5.0} {:5.0}  {:.3}  g{:.3}  {}", l.x0, l.y0, l.x1, l.y1, l.confianza, l.grosor / (l.y1 - l.y0), l.texto);
        }
    }
}
