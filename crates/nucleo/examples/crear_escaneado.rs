//! Herramienta de desarrollo: crea un PDF «escaneado» (solo imágenes, sin texto) a partir de otro PDF,
//! para probar el modo automático y el OCR.
//! Uso: cargo run --release -p nucleo --example crear_escaneado -- <origen.pdf> <destino.pdf> [páginas]

use nucleo::pdf;
use pdfium_render::prelude::*;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let maximo: usize = a.get(3).and_then(|v| v.parse().ok()).unwrap_or(10);
    let pdfium = pdf::cargar_pdfium(None).expect("PDFium");
    let origen = pdfium.load_pdf_from_file(&a[1], None).expect("abrir origen");
    let mut nuevo = pdfium.create_new_pdf().expect("crear");
    for pagina in origen.pages().iter().take(maximo) {
        let (w, h) = (pagina.width(), pagina.height());
        // 200 ppp, como un escáner corriente
        let mapa = pagina
            .render_with_config(&PdfRenderConfig::new().set_target_width((w.value / 72.0 * 200.0) as i32))
            .expect("renderizar");
        let img = image::DynamicImage::ImageRgb8(mapa.as_image().expect("imagen").to_rgb8());
        let mut p = nuevo.pages_mut().create_page_at_end(PdfPagePaperSize::Custom(w, h)).expect("página");
        p.objects_mut().create_image_object(PdfPoints::ZERO, PdfPoints::ZERO, &img, Some(w), Some(h)).expect("imagen");
    }
    nuevo.save_to_file(&a[2]).expect("guardar");
    println!("creado {}", a[2]);
}
