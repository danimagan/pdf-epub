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

    if sistema == "windows" {
        icono_windows(&ui.join("icono").join("pdf-epub.ico"));
    }
}

/// Mete el icono en el ejecutable de Windows (el que muestran el Explorador, los accesos directos y la barra de
/// tareas). Se escribe a mano un archivo de recursos (.res) con el icono: el enlazador de Microsoft y el de LLVM
/// (`lld-link`, el de cargo-xwin) lo aceptan tal cual, así que no hace falta `rc.exe` ni ninguna dependencia más.
///
/// Formato: <https://learn.microsoft.com/windows/win32/menurc/resourceheader>. Cada imagen del .ico va como un
/// recurso RT_ICON (3) y la lista de todas como RT_GROUP_ICON (14) con el número 1, que es el que usa Windows.
fn icono_windows(ico: &std::path::Path) {
    println!("cargo:rerun-if-changed={}", ico.display());
    let datos = std::fs::read(ico).expect("no se puede leer el icono");
    let u16_en = |i: usize| u16::from_le_bytes([datos[i], datos[i + 1]]);
    let u32_en = |i: usize| u32::from_le_bytes([datos[i], datos[i + 1], datos[i + 2], datos[i + 3]]);
    assert!(u16_en(0) == 0 && u16_en(2) == 1, "pdf-epub.ico no es un icono");
    let cuantas = u16_en(4) as usize;

    let mut res = Vec::new();
    let mut recurso = |tipo: u16, numero: u16, opciones: u16, contenido: &[u8]| {
        res.extend((contenido.len() as u32).to_le_bytes()); // DataSize
        res.extend(32u32.to_le_bytes()); // HeaderSize
        res.extend([0xFF, 0xFF]);
        res.extend(tipo.to_le_bytes());
        res.extend([0xFF, 0xFF]);
        res.extend(numero.to_le_bytes());
        res.extend(0u32.to_le_bytes()); // DataVersion
        res.extend(opciones.to_le_bytes()); // MemoryFlags
        res.extend(0x0409u16.to_le_bytes()); // LanguageId
        res.extend(0u32.to_le_bytes()); // Version
        res.extend(0u32.to_le_bytes()); // Characteristics
        res.extend(contenido);
        while res.len() % 4 != 0 {
            res.push(0);
        }
    };
    recurso(0, 0, 0, &[]); // cabecera vacía con la que empieza todo archivo .res

    let mut grupo = Vec::new();
    grupo.extend(0u16.to_le_bytes());
    grupo.extend(1u16.to_le_bytes());
    grupo.extend((cuantas as u16).to_le_bytes());
    for i in 0..cuantas {
        let e = 6 + 16 * i;
        let (tamano, desde) = (u32_en(e + 8) as usize, u32_en(e + 12) as usize);
        let numero = (i + 1) as u16;
        recurso(3, numero, 0x1010, &datos[desde..desde + tamano]);
        grupo.extend(&datos[e..e + 8]); // ancho, alto, colores, reservado, planos y bits por píxel
        grupo.extend((tamano as u32).to_le_bytes());
        grupo.extend(numero.to_le_bytes());
    }
    recurso(14, 1, 0x1030, &grupo);

    let destino = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("icono.res");
    std::fs::write(&destino, res).expect("no se puede escribir icono.res");
    println!("cargo:rustc-link-arg-bins={}", destino.display());
}
