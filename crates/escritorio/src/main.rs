//! «Conversor PDF a EPUB»: app de escritorio (Windows y Linux).
//!
//! Uso: `pdf-epub-app [archivo.pdf | carpeta]...`: abre la ventana y, si se le pasan archivos, empieza a
//! convertirlos. Si ya hay una ventana abierta, le pasa los archivos y se cierra.
//!
//! Para la maqueta: `--demo <pantalla>` muestra una pantalla con datos de ejemplo, y `--capturas <carpeta>` guarda
//! una imagen de cada pantalla en claro y en oscuro. El aspecto es el de cada sistema (Fluent en Windows y Linux,
//! Material en Android); para ver en el escritorio cómo queda en Android:
//! `PDF_EPUB_ESTILO=material cargo run -p pdf-epub-escritorio -- --capturas <carpeta>`.

// En Windows, sin ventana de consola detrás de la app (en la compilación de depuración se deja, para ver los avisos)
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

slint::include_modules!();

mod ajustes;
mod demo;
mod instancia;
mod sistema;
mod trabajo;

use slint::ComponentHandle;
use std::path::PathBuf;
use std::rc::Rc;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let primero = args.first().map(|a| a.to_string_lossy().into_owned());
    match primero.as_deref() {
        Some("--capturas") | Some("--demo") => return maqueta(&args),
        Some("-h") | Some("--help") => {
            println!("Uso: pdf-epub-app [archivo.pdf | carpeta]...");
            return Ok(());
        }
        Some("-V") | Some("--version") => {
            println!("pdf-epub-app {}", nucleo::VERSION);
            return Ok(());
        }
        _ => {}
    }
    let rutas: Vec<PathBuf> = args.iter().map(PathBuf::from).collect();

    // Una sola ventana: si ya hay una abierta, se le pasan los archivos y esta se cierra
    if instancia::pasar_a_la_abierta(&rutas) {
        return Ok(());
    }

    let ventana = Ventana::new()?;
    let a = ajustes::cargar();
    sistema::aplicar_idioma(a.idioma_app);
    ventana.set_ajustes(a);
    ventana.set_version(nucleo::VERSION.into());
    ventana.set_en_android(false);

    let trabajo = Rc::new(trabajo::Trabajo::nuevo(&ventana));
    conectar(&ventana, &trabajo);

    // Lo que manden otras ventanas que se abran después: a la cola, y esta ventana delante
    let debil = ventana.as_weak();
    instancia::escuchar(move |rutas| {
        let debil = debil.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(v) = debil.upgrade() {
                poner_delante(&v);
                v.invoke_soltar_rutas(rutas_a_modelo(&rutas));
            }
        });
    });

    if !rutas.is_empty() {
        trabajo.convertir(rutas, &ventana.get_ajustes());
    }
    if let Some(carpeta) = std::env::var_os("PDF_EPUB_AUTOPRUEBA") {
        autoprueba(&ventana, PathBuf::from(carpeta));
    }
    ventana.run()?;

    // Al salir: que no quede ningún EPUB a medias
    trabajo.esperar(std::time::Duration::from_secs(5));
    instancia::olvidar();
    Ok(())
}

fn rutas_a_modelo(rutas: &[PathBuf]) -> slint::ModelRc<slint::SharedString> {
    let v: Vec<slint::SharedString> = rutas.iter().map(|r| r.to_string_lossy().into_owned().into()).collect();
    slint::ModelRc::from(Rc::new(slint::VecModel::from(v)))
}

/// Pone la ventana delante (cuando otra ventana le pasa archivos).
fn poner_delante(v: &Ventana) {
    use slint::winit_030::WinitWindowAccessor;
    let _ = v.show();
    v.window().with_winit_window(|w| {
        w.set_minimized(false);
        w.focus_window();
    });
}

/// Conecta los botones y avisos de la ventana con el trabajo de verdad.
fn conectar(v: &Ventana, trabajo: &Rc<trabajo::Trabajo>) {
    // Rutas que llegan por otra ventana (como texto, para pasar por Slint)
    let (t, d) = (trabajo.clone(), v.as_weak());
    v.on_soltar_rutas(move |rutas| {
        use slint::Model;
        let v = d.unwrap();
        let rutas: Vec<PathBuf> = rutas.iter().map(|r| PathBuf::from(r.as_str())).collect();
        t.convertir(rutas, &v.get_ajustes());
    });

    // Arrastrar y soltar
    let (t, d) = (trabajo.clone(), v.as_weak());
    v.on_soltados(move |datos| {
        let v = d.unwrap();
        if let Ok(rutas) = datos.file_paths() {
            t.convertir(rutas.map(PathBuf::from).collect(), &v.get_ajustes());
        }
    });

    // Elegir PDF… y Elegir carpeta… (diálogos del sistema, sin bloquear la ventana)
    let (t, d) = (trabajo.clone(), v.as_weak());
    v.on_elegir_pdf(move || {
        let (t, d) = (t.clone(), d.clone());
        let v = d.unwrap();
        let textos = v.global::<Textos>();
        let dialogo = rfd::AsyncFileDialog::new()
            .set_title(textos.get_elegir_pdf().as_str())
            .add_filter(textos.get_archivos_pdf().as_str(), &["pdf", "PDF"])
            .set_parent(&v.window().window_handle());
        let _ = slint::spawn_local(async move {
            if let Some(archivos) = dialogo.pick_files().await {
                let v = d.unwrap();
                t.convertir(archivos.iter().map(|a| a.path().to_path_buf()).collect(), &v.get_ajustes());
            }
        });
    });
    let (t, d) = (trabajo.clone(), v.as_weak());
    v.on_elegir_carpeta(move || {
        let (t, d) = (t.clone(), d.clone());
        let v = d.unwrap();
        let dialogo = rfd::AsyncFileDialog::new()
            .set_title(v.global::<Textos>().get_elegir_carpeta().as_str())
            .set_parent(&v.window().window_handle());
        let _ = slint::spawn_local(async move {
            if let Some(carpetas) = dialogo.pick_folders().await {
                let v = d.unwrap();
                t.convertir(carpetas.iter().map(|a| a.path().to_path_buf()).collect(), &v.get_ajustes());
            }
        });
    });

    let t = trabajo.clone();
    v.on_cancelar(move || t.cancelar());

    // Configuración: se guarda al momento y el idioma se aplica en el acto
    let d = v.as_weak();
    v.on_ajustes_cambiados(move || {
        let v = d.unwrap();
        let a = v.get_ajustes();
        sistema::aplicar_idioma(a.idioma_app);
        if let Err(e) = ajustes::guardar(&a) {
            eprintln!("no se puede guardar la configuración: {e}");
        }
    });

    // Resumen
    v.on_filtrar(trabajo::filtrar);
    v.on_abrir_epub(|i| {
        if let Some(epub) = trabajo::epub_mostrado(i as usize) {
            sistema::abrir(&epub);
        }
    });
    v.on_abrir_carpeta(|| {
        if let Some(a) = trabajo::archivo_para_carpeta() {
            sistema::mostrar_en_carpeta(&a);
        }
    });
    let d = v.as_weak();
    v.on_copiar_resumen(move || sistema::copiar(&trabajo::resumen_en_texto(&d.unwrap())));
    v.on_abrir_enlace(|enlace| {
        // Solo direcciones web: lo demás no se abre
        if enlace.starts_with("https://") {
            sistema::abrir(std::path::Path::new(enlace.as_str()));
        }
    });

    // Actualizaciones: llegan en la fase 7
    v.on_buscar_actualizaciones(|| {});
    v.on_actualizar(|| {});
    let d = v.as_weak();
    v.on_descartar_actualizacion(move || d.unwrap().set_version_nueva(Default::default()));

    // Cerrar la ventana durante una conversión: se cancela y se sale cuando no quede nada a medias
    let t = trabajo.clone();
    v.window().on_close_requested(move || {
        if t.ocupado() {
            t.cancelar_y_salir();
            slint::CloseRequestResponse::KeepWindowShown
        } else {
            slint::CloseRequestResponse::HideWindow
        }
    });
}

/// Autoprueba (`PDF_EPUB_AUTOPRUEBA=<carpeta>`, para la CI y para comprobar la app sin tocarla): cada medio
/// segundo guarda una captura de la ventana en `<carpeta>/<n>-<pantalla>.png` y, al llegar al Resumen, guarda el
/// resumen en `<carpeta>/resumen.txt` y se cierra.
fn autoprueba(ventana: &Ventana, carpeta: PathBuf) {
    let _ = std::fs::create_dir_all(&carpeta);
    let debil = ventana.as_weak();
    let n = std::cell::Cell::new(0u32);
    let temporizador = slint::Timer::default();
    temporizador.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(500), move || {
        let Some(v) = debil.upgrade() else { return };
        let pantalla = format!("{:?}", v.get_pantalla()).to_lowercase();
        if let Ok(img) = v.window().take_snapshot()
            && let Some(png) = image::RgbaImage::from_raw(img.width(), img.height(), img.as_bytes().to_vec())
        {
            let _ = png.save(carpeta.join(format!("{:03}-{pantalla}.png", n.get())));
        }
        n.set(n.get() + 1);
        if v.get_pantalla() == Pantalla::Resumen {
            let _ = std::fs::write(carpeta.join("resumen.txt"), trabajo::resumen_en_texto(&v));
            let _ = slint::quit_event_loop();
        }
    });
    std::mem::forget(temporizador);
}

/// `--demo` y `--capturas`: la maqueta con datos de ejemplo.
fn maqueta(args: &[std::ffi::OsString]) -> Result<(), Box<dyn std::error::Error>> {
    let arg = |i: usize| args.get(i).map(|a| a.to_string_lossy().into_owned());
    let ventana = Ventana::new()?;
    ventana.set_version(nucleo::VERSION.into());
    ventana.set_ajustes(ajustes::por_defecto());
    if let Some(idioma) = std::env::var("PDF_EPUB_IDIOMA").ok().filter(|i| ["es", "ca", "en"].contains(&i.as_str())) {
        sistema::aplicar_idioma(match idioma.as_str() { "ca" => 2, "en" => 3, _ => 1 });
    } else {
        sistema::aplicar_idioma(1);
    }
    // Con el estilo de Android, la maqueta muestra los textos de Android (sin arrastrar ni menú contextual)
    ventana.set_en_android(cfg!(target_os = "android") || demo::ESTILO == "material");
    if arg(0).as_deref() == Some("--capturas") {
        let carpeta = PathBuf::from(arg(1).unwrap_or_else(|| "capturas".into()));
        std::fs::create_dir_all(&carpeta)?;
        demo::capturas(&ventana, carpeta);
    } else {
        demo::preparar(&ventana, &arg(1).unwrap_or_else(|| "inicio".into()));
    }
    ventana.run()?;
    Ok(())
}
