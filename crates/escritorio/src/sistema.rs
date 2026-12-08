//! Lo que se pide al sistema: abrir un archivo o una carpeta, copiar al portapapeles y saber su idioma.

use std::path::Path;
use std::process::Command;

/// Lanza un programa sin esperarlo (un hilo recoge su final para no dejar procesos zombis).
fn lanzar(mut orden: Command) {
    match orden.spawn() {
        Ok(mut hijo) => {
            std::thread::spawn(move || {
                let _ = hijo.wait();
            });
        }
        Err(e) => eprintln!("no se puede abrir: {e}"),
    }
}

/// Abre un archivo con su programa (el lector de EPUB) o una carpeta en el explorador de archivos.
pub fn abrir(ruta: &Path) {
    #[cfg(windows)]
    {
        let mut o = Command::new("explorer.exe");
        o.arg(ruta);
        lanzar(o);
    }
    #[cfg(not(windows))]
    {
        let mut o = Command::new("xdg-open");
        o.arg(ruta);
        lanzar(o);
    }
}

/// Abre la carpeta de un archivo; en Windows, con el archivo seleccionado.
pub fn mostrar_en_carpeta(archivo: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut o = Command::new("explorer.exe");
        // explorer necesita «/select,"ruta"» como un solo argumento, con las comillas tal cual
        o.raw_arg(format!("/select,\"{}\"", archivo.display()));
        lanzar(o);
    }
    #[cfg(not(windows))]
    if let Some(carpeta) = archivo.parent() {
        abrir(carpeta);
    }
}

thread_local! {
    // En Linux (X11), lo copiado solo está disponible mientras vive el portapapeles: se guarda para toda la sesión.
    static PORTAPAPELES: std::cell::RefCell<Option<arboard::Clipboard>> = const { std::cell::RefCell::new(None) };
}

/// Copia un texto al portapapeles.
pub fn copiar(texto: &str) {
    PORTAPAPELES.with(|p| {
        let mut p = p.borrow_mut();
        if p.is_none() {
            *p = arboard::Clipboard::new().ok();
        }
        match p.as_mut().map(|c| c.set_text(texto)) {
            Some(Ok(())) => {}
            Some(Err(e)) => eprintln!("no se puede copiar: {e}"),
            None => eprintln!("no hay portapapeles"),
        }
    });
}

/// Idioma de la interfaz según el sistema: «ca», «en» o «es». Si el sistema usa otro idioma, castellano.
pub fn idioma_sistema() -> &'static str {
    let locale = sys_locale::get_locale().unwrap_or_default().to_lowercase();
    if locale.starts_with("ca") {
        "ca"
    } else if locale.starts_with("en") {
        "en"
    } else {
        "es"
    }
}

/// Pone la interfaz en el idioma de la configuración (0: el del sistema; 1: español; 2: català; 3: English).
pub fn aplicar_idioma(idioma_app: i32) {
    let idioma = match idioma_app {
        1 => "es",
        2 => "ca",
        3 => "en",
        _ => idioma_sistema(),
    };
    // El castellano es el idioma original: su .po está vacío y solo sirve para la coma decimal
    if let Err(e) = slint::select_bundled_translation(idioma) {
        eprintln!("no se puede poner el idioma {idioma}: {e}");
    }
}
