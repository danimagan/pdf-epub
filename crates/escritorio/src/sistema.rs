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

/// Nombre del programa que abre los EPUB en este equipo («calibre», «Foliate»…), para decirlo en la ayuda de
/// «Abrir el EPUB». `None` si no hay ninguno asociado o no se sabe.
pub fn programa_epub() -> Option<String> {
    let nombre = programa_epub_sistema()?;
    let nombre = nombre.trim();
    (!nombre.is_empty()).then(|| nombre.to_string())
}

#[cfg(windows)]
fn programa_epub_sistema() -> Option<String> {
    use windows_sys::Win32::UI::Shell::{ASSOCF_NOTRUNCATE, ASSOCSTR_FRIENDLYAPPNAME, AssocQueryStringW};
    let extension: Vec<u16> = ".epub".encode_utf16().chain(Some(0)).collect();
    let mut texto = vec![0u16; 512];
    let mut largo = texto.len() as u32;
    // SAFETY: las cadenas acaban en 0 y `largo` dice cuánto cabe en `texto`
    let r = unsafe {
        AssocQueryStringW(
            ASSOCF_NOTRUNCATE,
            ASSOCSTR_FRIENDLYAPPNAME,
            extension.as_ptr(),
            std::ptr::null(),
            texto.as_mut_ptr(),
            &mut largo,
        )
    };
    if r != 0 {
        return None;
    }
    let fin = texto.iter().position(|&c| c == 0).unwrap_or(texto.len());
    Some(String::from_utf16_lossy(&texto[..fin]))
}

/// En Linux: el .desktop que da `xdg-mime` para los EPUB, y su `Name` (en el idioma del sistema si lo tiene).
#[cfg(all(unix, not(target_os = "android")))]
fn programa_epub_sistema() -> Option<String> {
    let salida = Command::new("xdg-mime").args(["query", "default", "application/epub+zip"]).output().ok()?;
    let escritorio = String::from_utf8(salida.stdout).ok()?.trim().to_string();
    if escritorio.is_empty() || escritorio.contains('/') {
        return None;
    }
    let mut carpetas = vec![std::env::var("XDG_DATA_HOME").map(std::path::PathBuf::from).unwrap_or_else(|_| {
        std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/share")
    })];
    let datos = std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    carpetas.extend(datos.split(':').filter(|c| !c.is_empty()).map(std::path::PathBuf::from));
    let contenido = carpetas.iter().find_map(|c| std::fs::read_to_string(c.join("applications").join(&escritorio)).ok())?;
    let idioma = idioma_sistema();
    let (mut nombre, mut localizado) = (None, None);
    for linea in contenido.lines().skip_while(|l| l.trim() != "[Desktop Entry]").skip(1) {
        let linea = linea.trim();
        if linea.starts_with('[') {
            break;
        }
        if let Some(v) = linea.strip_prefix("Name=") {
            nombre = Some(v.to_string());
        } else if let Some(v) = linea.strip_prefix(&format!("Name[{idioma}]=")) {
            localizado = Some(v.to_string());
        }
    }
    localizado.or(nombre)
}

#[cfg(target_os = "android")]
fn programa_epub_sistema() -> Option<String> {
    None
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

/// Idioma de la app según la configuración (0: el del sistema; 1: español; 2: català; 3: English).
pub fn idioma_elegido(idioma_app: i32) -> &'static str {
    match idioma_app {
        1 => "es",
        2 => "ca",
        3 => "en",
        _ => idioma_sistema(),
    }
}

/// Pone la interfaz en el idioma de la configuración.
pub fn aplicar_idioma(idioma_app: i32) {
    let idioma = idioma_elegido(idioma_app);
    // El castellano es el idioma original: su .po está vacío y solo sirve para la coma decimal
    if let Err(e) = slint::select_bundled_translation(idioma) {
        eprintln!("no se puede poner el idioma {idioma}: {e}");
    }
}
