//! Herramienta de desarrollo: cajas de página, rotación y matrices de las imágenes.
//! Uso: cajas <archivo.pdf> <desde> <hasta>
use nucleo::pdf;
use pdfium_render::prelude::*;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let desde: usize = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(1);
    let hasta: usize = a.get(3).and_then(|v| v.parse().ok()).unwrap_or(desde);
    let pdfium = pdf::cargar_pdfium(None).expect("PDFium");
    let doc = pdfium.load_pdf_from_file(&a[1], None).expect("abrir");
    for (i, p) in doc.pages().iter().enumerate().filter(|(i, _)| i + 1 >= desde && *i < hasta) {
        let b = p.boundaries();
        println!(
            "pág. {} {:.0}×{:.0} rot {:?} media {:?} crop {:?}",
            i + 1,
            p.width().value,
            p.height().value,
            p.rotation(),
            b.media().map(|m| m.bounds),
            b.crop().map(|m| m.bounds)
        );
        for o in p.objects().iter() {
            if let Some(img) = o.as_image_object() {
                let m = img.matrix().unwrap();
                let c = o.bounds().unwrap().to_rect();
                println!(
                    "   imagen {}×{} px  matriz [{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}]  caja ({:.0},{:.0})-({:.0},{:.0})",
                    img.width().unwrap_or(0), img.height().unwrap_or(0),
                    m.a(), m.b(), m.c(), m.d(), m.e(), m.f(),
                    c.left().value, c.bottom().value, c.right().value, c.top().value
                );
            }
        }
    }
}
