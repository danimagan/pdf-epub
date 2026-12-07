//! Prototipo de la fase 0: ¿qué saca PDFium de un PDF y cuánto tarda?
//!
//! Uso: prototipo-pdfium <carpeta con libpdfium> <archivo.pdf> [...]

use pdfium_render::prelude::*;
use std::collections::BTreeMap;
use std::time::Instant;

fn main() -> Result<(), PdfiumError> {
    let mut args = std::env::args().skip(1);
    let carpeta_lib = args.next().expect("falta la carpeta de libpdfium");
    let pdfium = Pdfium::new(Pdfium::bind_to_library(
        Pdfium::pdfium_platform_library_name_at_path(&carpeta_lib),
    )?);

    for ruta in args {
        println!("\n=== {ruta}");
        let t0 = Instant::now();
        let doc = pdfium.load_pdf_from_file(&ruta, None)?;
        println!("abrir: {:?}", t0.elapsed());

        let meta = doc.metadata();
        for (nombre, tag) in [
            ("título", PdfDocumentMetadataTagType::Title),
            ("autor", PdfDocumentMetadataTagType::Author),
        ] {
            if let Some(v) = meta.get(tag) {
                println!("{nombre}: {}", v.value());
            }
        }

        // Marcadores (índice), con su nivel y página
        let marcadores: Vec<_> = doc.bookmarks().iter().collect();
        println!("marcadores: {}", marcadores.len());
        for m in marcadores.iter().take(12) {
            let mut nivel = 0;
            let mut p = m.parent();
            while let Some(padre) = p {
                nivel += 1;
                p = padre.parent();
            }
            let pagina = m
                .destination()
                .and_then(|d| d.page_index().ok())
                .map(|i| (i + 1).to_string())
                .unwrap_or_else(|| "?".into());
            println!(
                "  {}{} → pág. {pagina}",
                "  ".repeat(nivel),
                m.title().unwrap_or_default()
            );
        }

        // Texto con estilo e imágenes, página a página
        let t1 = Instant::now();
        let paginas = doc.pages();
        let mut tamanos: BTreeMap<i32, usize> = BTreeMap::new();
        let (mut letras, mut cursivas, mut negritas, mut imagenes) = (0usize, 0usize, 0usize, 0usize);
        let mut sin_texto = 0;
        let mut muestra = String::new();
        for (i, pagina) in paginas.iter().enumerate() {
            let texto = pagina.text()?;
            let n = texto.chars().len();
            if n == 0 {
                sin_texto += 1;
            }
            for c in texto.chars().iter() {
                if c.unicode_char().is_some_and(|ch| ch.is_alphanumeric()) {
                    letras += 1;
                    *tamanos.entry(c.scaled_font_size().value.round() as i32).or_default() += 1;
                    if c.font_is_italic() {
                        cursivas += 1;
                    }
                    if c.font_weight().is_some_and(|w| matches!(w,
                        PdfFontWeight::Weight600 | PdfFontWeight::Weight700Bold |
                        PdfFontWeight::Weight800 | PdfFontWeight::Weight900)) || c.font_is_bold_reenforced()
                    {
                        negritas += 1;
                    }
                }
            }
            for objeto in pagina.objects().iter() {
                if let Some(img) = objeto.as_image_object() {
                    imagenes += 1;
                    if imagenes <= 3 {
                        println!(
                            "  imagen en pág. {}: {}×{} px",
                            i + 1,
                            img.width().unwrap_or(0),
                            img.height().unwrap_or(0)
                        );
                    }
                }
            }
            if i == 1 {
                muestra = texto.all().chars().take(400).collect();
            }
        }
        println!(
            "páginas: {} (sin texto: {sin_texto}) · letras: {letras} · cursivas: {cursivas} · negritas: {negritas} · imágenes: {imagenes}",
            paginas.len()
        );
        let mut top: Vec<_> = tamanos.into_iter().collect();
        top.sort_by(|a, b| b.1.cmp(&a.1));
        println!("tamaños de letra más usados (pt, letras): {:?}", &top[..top.len().min(6)]);
        println!("leer texto, estilos e imágenes: {:?}", t1.elapsed());

        // Portada: renderizar la página 1 a 1200 px de ancho
        let t2 = Instant::now();
        let primera = paginas.first()?;
        let portada = primera
            .render_with_config(&PdfRenderConfig::new().set_target_width(1200))?;
        println!(
            "portada renderizada {}×{} en {:?}",
            portada.width(),
            portada.height(),
            t2.elapsed()
        );
        println!("--- muestra de la página 2:\n{muestra}\n---");
    }
    Ok(())
}
