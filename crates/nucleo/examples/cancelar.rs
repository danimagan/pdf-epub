//! Herramienta de desarrollo: cancela una conversión a los N segundos y mide cuánto tarda en parar.
//! Uso: cancelar <archivo.pdf> <segundos>
use nucleo::{Estado, Opciones, SiExiste, convertir, pdf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let espera: f32 = a[1].parse().expect("segundos");
    let pdfium = pdf::cargar_pdfium(None).expect("PDFium");
    let ruta = std::path::Path::new(&a[0]);
    let op = Opciones { si_existe: SiExiste::Sustituir, ..Opciones::default() };
    let cancelado = AtomicBool::new(false);
    let mut pedido = None;
    std::thread::scope(|s| {
        s.spawn(|| {
            std::thread::sleep(Duration::from_secs_f32(espera));
            cancelado.store(true, Ordering::Relaxed);
        });
        let estado = convertir(&pdfium, ruta, &op, &mut |_| {
            if pedido.is_none() && cancelado.load(Ordering::Relaxed) {
                pedido = Some(Instant::now());
            }
        }, &cancelado);
        let tras = pedido.map(|p| p.elapsed());
        println!("{estado:?}\nparó {tras:?} después de verse la cancelación");
        assert!(matches!(estado, Estado::Fallo(nucleo::Error::Cancelado)));
    });
    let parcial = nucleo::ruta_epub(ruta).with_extension("epub.part");
    println!("¿queda .part? {}", parcial.exists());
}
