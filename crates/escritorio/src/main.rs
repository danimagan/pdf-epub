//! «Conversor PDF a EPUB»: app de escritorio (Windows y Linux).
//!
//! Fase 4, primer paso: la maqueta. Con `--demo <pantalla>` muestra cada pantalla con datos de ejemplo, y con
//! `--capturas <carpeta>` guarda una imagen PNG de cada pantalla en claro y en oscuro.
//!
//! El aspecto es el de cada sistema (Fluent en Windows y Linux, Material en Android). Para ver en el escritorio
//! cómo queda en Android: `PDF_EPUB_ESTILO=material cargo run -p pdf-epub-escritorio -- --capturas <carpeta>`.

slint::include_modules!();

mod demo;

use slint::ComponentHandle;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let ventana = Ventana::new()?;
    ventana.set_version(nucleo::VERSION.into());
    ventana.set_ajustes(demo::ajustes_por_defecto());
    // Con el estilo de Android, la maqueta muestra los textos de Android (sin arrastrar ni menú contextual)
    ventana.set_en_android(cfg!(target_os = "android") || demo::ESTILO == "material");

    match args.first().map(String::as_str) {
        Some("--capturas") => {
            let carpeta = std::path::PathBuf::from(args.get(1).map(String::as_str).unwrap_or("capturas"));
            std::fs::create_dir_all(&carpeta)?;
            demo::capturas(&ventana, carpeta);
        }
        Some("--demo") => {
            let escena = args.get(1).map(String::as_str).unwrap_or("inicio");
            demo::preparar(&ventana, escena);
        }
        _ => {}
    }
    ventana.run()?;
    Ok(())
}
