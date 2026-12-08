//! Compila la interfaz con el estilo de cada sistema: Fluent (Windows 11) en Windows y Linux, Material en Android.
//!
//! En Linux se usa Fluent y no Qt: el estilo «qt» necesita las bibliotecas de Qt instaladas al ejecutar, y la app
//! tiene que funcionar igual en un AppImage, un .deb o la versión portable, en cualquier escritorio.
//!
//! `PDF_EPUB_ESTILO=material` (o `fluent`) fuerza otro estilo: sirve para sacar en el escritorio las capturas de
//! la maqueta de Android.

use std::collections::HashMap;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=PDF_EPUB_ESTILO");
    let sistema = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let estilo = std::env::var("PDF_EPUB_ESTILO")
        .unwrap_or_else(|_| if sistema == "android" { "material" } else { "fluent" }.to_string());
    assert!(estilo == "fluent" || estilo == "material", "PDF_EPUB_ESTILO debe ser fluent o material");

    let ui = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ui");
    let mut bibliotecas = HashMap::new();
    bibliotecas.insert("estilo".to_string(), ui.join("estilos").join(&estilo));
    // Traducciones al catalán y al inglés, dentro del ejecutable (ui/traducciones/<idioma>/LC_MESSAGES/*.po). Sin
    // contexto por componente: el mismo texto se traduce una sola vez (herramientas/traducciones.py los mantiene).
    let traducciones = ui.join("traducciones");
    println!("cargo:rerun-if-changed={}", traducciones.display());
    let config = slint_build::CompilerConfiguration::new()
        .with_style(estilo.clone())
        .with_library_paths(bibliotecas)
        .with_bundled_translations(traducciones)
        .with_default_translation_context(slint_build::DefaultTranslationContext::None);
    slint_build::compile_with_config(ui.join("app.slint"), config).expect("no se puede compilar la interfaz");
    println!("cargo:rustc-env=PDF_EPUB_ESTILO={estilo}");
}
