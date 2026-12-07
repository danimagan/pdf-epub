//! Prototipo de la fase 0: ¿qué tal lee el OCR páginas en castellano, catalán e inglés?
//!
//! Renderiza páginas de PDF que **sí tienen texto**, las pasa por el OCR como si fueran un escaneo
//! y compara el resultado con el texto real del PDF: tasa de error por carácter (CER) y tiempo.
//!
//! Uso: prototipo-ocr <libpdfium> <det.onnx> <rec.onnx> <dict.txt> <ancho_px> <archivo.pdf:pág,pág> [...]

use oar_ocr::oarocr::OAROCRBuilder;
use pdfium_render::prelude::*;
use std::time::Instant;

/// Texto comparable: sin espacios ni saltos (el OCR y el PDF los reparten distinto).
fn normalizar(s: &str) -> Vec<char> {
    s.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c { '’' | '‘' | '´' => '\'', '“' | '”' | '«' | '»' => '"', '—' | '–' => '-', c => c })
        .collect()
}

fn levenshtein(a: &[char], b: &[char]) -> usize {
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0; b.len() + 1];
    for (i, ca) in a.iter().enumerate() {
        cur[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            cur[j + 1] = (prev[j] + usize::from(ca != cb)).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(feature = "tract")]
    // SAFETY: se llama una sola vez, antes de usar `ort`.
    unsafe { ort::set_api(ort_tract::api()) };
    println!("motor: {}", if cfg!(feature = "tract") { "tract (Rust puro)" } else { "ONNX Runtime" });
    let pdfium = Pdfium::new(Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path(&a[0]))?);
    let t = Instant::now();
    let ocr = OAROCRBuilder::new(a[1].as_str(), a[2].as_str(), std::path::Path::new(&a[3])).build()?;
    println!("modelos cargados en {:?}", t.elapsed());
    let ancho: i32 = a[4].parse()?;

    let (mut err_total, mut car_total, mut t_total, mut n_pag) = (0usize, 0usize, 0f64, 0);
    for arg in &a[5..] {
        let (ruta, paginas) = arg.rsplit_once(':').expect("archivo.pdf:pág,pág");
        let doc = pdfium.load_pdf_from_file(ruta, None)?;
        let nombre = std::path::Path::new(ruta).file_name().unwrap().to_string_lossy().to_string();
        for p in paginas.split(',') {
            let indice: i32 = p.parse::<i32>()? - 1;
            let pagina = doc.pages().get(indice)?;
            let real = pagina.text()?.all();
            let mapa = pagina.render_with_config(&PdfRenderConfig::new().set_target_width(ancho))?;
            let img = mapa.as_image()?.to_rgb8();
            let img = image::RgbImage::from_raw(img.width(), img.height(), img.into_raw()).unwrap();

            let t = Instant::now();
            let res = ocr.predict(vec![img])?;
            let seg = t.elapsed().as_secs_f64();
            let mut regiones: Vec<_> = res[0].text_regions.iter()
                .map(|r| (r.bounding_box.y_min(), r.bounding_box.x_min(),
                          r.text.as_ref().map(|t| t.to_string()).unwrap_or_default()))
                .collect();
            // Orden de lectura sencillo: por líneas (misma altura ±8 px) y de izquierda a derecha.
            regiones.sort_by(|x, y| {
                ((x.0 / 12.0) as i32, x.1 as i32).cmp(&((y.0 / 12.0) as i32, y.1 as i32))
            });
            let leido: String = regiones.iter().map(|r| r.2.as_str()).collect::<Vec<_>>().join("\n");
            let (nr, nl) = (normalizar(&real), normalizar(&leido));
            let err = levenshtein(&nr, &nl);
            let cer = 100.0 * err as f64 / nr.len().max(1) as f64;
            println!("{nombre:.40} p.{p:>4}: CER {cer:5.2} % ({err}/{}) · {:.2} s · {} líneas", nr.len(), seg, regiones.len());
            if std::env::var("VER").is_ok() {
                // Diferencias carácter a carácter (las primeras 25)
                let (mut i, mut j, mut n) = (0, 0, 0);
                while i < nr.len() && j < nl.len() && n < 25 {
                    if nr[i] == nl[j] { i += 1; j += 1; continue; }
                    let ctx: String = nr[i.saturating_sub(8)..(i + 8).min(nr.len())].iter().collect();
                    println!("   PDF «{}» OCR «{}»  …{ctx}…", nr[i], nl[j], );
                    n += 1;
                    // re-sincronizar: buscar el siguiente tramo común de 6
                    let mut ok = false;
                    'b: for di in 0..6 { for dj in 0..6 {
                        if i + di + 6 <= nr.len() && j + dj + 6 <= nl.len() && nr[i+di..i+di+6] == nl[j+dj..j+dj+6] { i += di; j += dj; ok = true; break 'b; }
                    }}
                    if !ok { i += 1; j += 1; }
                }
            }
            err_total += err; car_total += nr.len(); t_total += seg; n_pag += 1;
        }
    }
    println!("TOTAL: CER {:.2} % · {:.2} s/página de media ({} páginas)",
        100.0 * err_total as f64 / car_total.max(1) as f64, t_total / n_pag.max(1) as f64, n_pag);
    Ok(())
}
