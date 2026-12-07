//! Herramienta de desarrollo: precisión del OCR. Renderiza páginas de PDF que sí tienen texto, las lee con el
//! OCR y compara con el texto real (tasa de error por carácter, sin espacios).
//! Uso: ocr_cer <ancho_px> <archivo.pdf:pág,pág> [...]
use image::RgbImage;
use nucleo::{ocr, pdf};
use pdfium_render::prelude::*;
use std::time::Instant;

fn normalizar(s: &str) -> Vec<char> {
    s.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            '’' | '‘' | '´' => '\'',
            '“' | '”' | '«' | '»' => '"',
            '—' | '–' => '-',
            c => c,
        })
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

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let ancho: i32 = a[0].parse().expect("ancho");
    let pdfium = pdf::cargar_pdfium(None).expect("PDFium");
    let t = Instant::now();
    let mut lector = ocr::Ocr::cargar(&ocr::carpeta(None).expect("carpeta ocr/"), 8).expect("OCR");
    println!("OCR cargado en {:?}", t.elapsed());
    let (mut err_total, mut car_total, mut t_total, mut n) = (0usize, 0usize, 0f64, 0);
    for arg in &a[1..] {
        let (ruta, paginas) = arg.rsplit_once(':').expect("archivo.pdf:pág,pág");
        let doc = pdfium.load_pdf_from_file(ruta, None).expect("abrir");
        let nombre = std::path::Path::new(ruta).file_name().unwrap().to_string_lossy().to_string();
        for p in paginas.split(',') {
            let pagina = doc.pages().get(p.parse::<i32>().unwrap() - 1).expect("página");
            let real = pagina.text().unwrap().all();
            let img = pagina.render_with_config(&PdfRenderConfig::new().set_target_width(ancho)).unwrap().as_image().unwrap().to_rgb8();
            let img = RgbImage::from_raw(img.width(), img.height(), img.into_raw()).unwrap();
            let t = Instant::now();
            let lineas = lector.leer(&img).expect("leer");
            let seg = t.elapsed().as_secs_f64();
            let leido: String = lineas.iter().map(|l| l.texto.as_str()).collect::<Vec<_>>().join("\n");
            let (nr, nl) = (normalizar(&real), normalizar(&leido));
            let err = levenshtein(&nr, &nl);
            let conf = lineas.iter().map(|l| l.confianza).sum::<f32>() / lineas.len().max(1) as f32;
            println!(
                "{nombre:.40} p.{p:>4}: CER {:5.2} % ({err}/{}) · {seg:.2} s · {} líneas · confianza {conf:.3}",
                100.0 * err as f64 / nr.len().max(1) as f64,
                nr.len(),
                lineas.len()
            );
            if std::env::var_os("VER").is_some() {
                println!("{leido}\n----");
            }
            err_total += err;
            car_total += nr.len();
            t_total += seg;
            n += 1;
        }
    }
    println!("TOTAL: CER {:.2} % · {:.2} s/página ({n} páginas)", 100.0 * err_total as f64 / car_total.max(1) as f64, t_total / n.max(1) as f64);
}
