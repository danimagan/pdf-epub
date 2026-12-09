//! Las actualizaciones en la ventana: el aviso de Inicio, la fila «Versión» de Configuración y la instalación según
//! el sistema. Lo de dentro (buscar, descargar y comprobar la firma) está en `actualizador.rs`.
//!
//! - **Al abrir**, si «Buscar actualizaciones al abrir» está activado y han pasado 24 horas desde la última vez, se
//!   busca a los 3 segundos (sin retrasar la ventana). Sin conexión no se dice nada: se intentará la próxima vez.
//! - **«Buscar ahora»** busca aunque esté desactivado y dice lo que ha encontrado.
//! - **«Actualizar»** descarga, comprueba la suma y la firma, y espera a que termine la conversión si hay una. Luego:
//!   en Windows, el instalador nuevo en silencio (la app se cierra y el instalador la vuelve a abrir); en Linux,
//!   el gestor de paquetes con `pkexec` o el AppImage nuevo en lugar del viejo, y la app se vuelve a abrir; en
//!   Android, el instalador del sistema (la primera vez hay que permitir «Instalar apps desconocidas»).
//! - Después de actualizarse, la app lo dice al abrirse: «Actualizada a la versión X».

use crate::actualizador::{self, Fallo, Instalacion, Origen, Paso, Publicacion, Recuerdo, Version};
use crate::*;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Default)]
struct Estado {
    instalacion: Option<Instalacion>,
    publicacion: Option<Publicacion>,
    /// El archivo ya descargado y comprobado de `publicacion`.
    descargado: Option<PathBuf>,
    cancelado: Arc<AtomicBool>,
    trabajo: Option<Rc<trabajo::Trabajo>>,
    /// Esperando a que termine la conversión (o, en Android, el permiso para instalar).
    espera: Option<slint::Timer>,
}

thread_local! {
    static ESTADO: RefCell<Estado> = RefCell::default();
}

/// El ejecutable de esta app, tomado al abrirla (después de instalar el paquete nuevo, el de ahora ya no existe).
static EJECUTABLE: OnceLock<PathBuf> = OnceLock::new();

/// Lo que se abre al salir para terminar la actualización (Linux: la app nueva). Se abre al final de todo, cuando
/// esta ya ha soltado la ventana principal.
#[cfg(not(target_os = "android"))]
static REABRIR: Mutex<Option<PathBuf>> = Mutex::new(None);

/// La app que hay que abrir al salir, si se acaba de actualizar.
#[cfg(not(target_os = "android"))]
pub fn reabrir() -> Option<PathBuf> {
    REABRIR.lock().ok()?.take()
}

fn poner(v: &Ventana, f: impl FnOnce(&mut Actualizacion)) {
    let mut a = v.get_actualizacion();
    f(&mut a);
    v.set_actualizacion(a);
}

fn instalacion() -> Instalacion {
    ESTADO.with_borrow(|e| e.instalacion.clone()).unwrap_or(Instalacion::Desconocida)
}

/// Busca, descarga o instala en este momento: no se empieza otra cosa.
fn en_marcha(f: FaseActualizacion) -> bool {
    use FaseActualizacion as F;
    matches!(f, F::Buscando | F::Descargando | F::Comprobando | F::Esperando | F::Instalando)
}

/// Conecta el aviso y los botones, y busca al abrir si toca.
pub fn conectar(v: &Ventana, trabajo: &Rc<trabajo::Trabajo>) {
    let _ = EJECUTABLE.set(std::env::current_exe().unwrap_or_default());
    ESTADO.with_borrow_mut(|e| {
        e.instalacion = Some(Instalacion::detectar());
        e.trabajo = Some(trabajo.clone());
    });
    v.set_con_actualizador(true);

    let d = v.as_weak();
    v.on_buscar_actualizaciones(move || {
        if let Some(v) = d.upgrade() {
            buscar(&v, true);
        }
    });
    let d = v.as_weak();
    v.on_actualizar(move || {
        if let Some(v) = d.upgrade() {
            actualizar(&v);
        }
    });
    v.on_novedades(|| {
        let pagina = ESTADO
            .with_borrow(|e| e.publicacion.as_ref().map(|p| p.pagina.clone()))
            .unwrap_or_else(|| format!("{}releases", Origen::actual().paginas));
        sistema::abrir(std::path::Path::new(&pagina));
    });
    v.on_cancelar_actualizacion(|| ESTADO.with_borrow(|e| e.cancelado.store(true, Ordering::Relaxed)));
    let d = v.as_weak();
    v.on_descartar_actualizacion(move || {
        if let Some(v) = d.upgrade() {
            poner(&v, |a| a.visible = false);
        }
    });

    al_abrir(v);
}

/// Al abrir: «Actualizada a la versión X» si la última vez era otra, y buscar si toca.
fn al_abrir(v: &Ventana) {
    let actual = Version::actual();
    let mut recuerdo = Recuerdo::leer();
    if let Some(carpeta) = actualizador::carpeta_descargas() {
        actualizador::vaciar(&carpeta);
    }
    if recuerdo.version.is_some_and(|antes| antes < actual) {
        poner(v, |a| {
            a.fase = FaseActualizacion::Actualizada;
            a.version = actual.to_string().into();
            a.visible = true;
        });
    }
    if recuerdo.version != Some(actual) {
        recuerdo.version = Some(actual);
        recuerdo.guardar();
    }
    if v.get_ajustes().actualizaciones && actualizador::toca_buscar(recuerdo.ultima_busqueda, actualizador::ahora()) {
        let d = v.as_weak();
        slint::Timer::single_shot(Duration::from_secs(3), move || {
            if let Some(v) = d.upgrade() {
                buscar(&v, false);
            }
        });
    }
}

/// Busca la última versión en otro hilo. `manual`: desde «Buscar ahora» (se dice todo lo que pasa); si no, solo se
/// avisa si hay una versión nueva.
fn buscar(v: &Ventana, manual: bool) {
    if en_marcha(v.get_actualizacion().fase) {
        return;
    }
    if manual {
        poner(v, |a| {
            a.fase = FaseActualizacion::Buscando;
            a.visible = false;
        });
    }
    let instalacion = instalacion();
    let d = v.as_weak();
    std::thread::spawn(move || {
        let r = actualizador::buscar(&Origen::actual(), &instalacion);
        let _ = d.upgrade_in_event_loop(move |v| encontrado(&v, r, manual));
    });
}

fn encontrado(v: &Ventana, r: Result<Option<Publicacion>, Fallo>, manual: bool) {
    let fase = v.get_actualizacion().fase;
    match r {
        Ok(p) => {
            let mut recuerdo = Recuerdo::leer();
            recuerdo.ultima_busqueda = actualizador::ahora();
            recuerdo.guardar();
            match p.filter(|p| p.version > Version::actual()) {
                Some(p) => {
                    let solo_descargar = !instalacion().se_instala_sola() || !p.completa();
                    let version = p.version.to_string();
                    ESTADO.with_borrow_mut(|e| {
                        if e.publicacion.as_ref().map(|q| q.version) != Some(p.version) {
                            e.descargado = None;
                        }
                        e.publicacion = Some(p);
                    });
                    v.set_actualizacion(Actualizacion {
                        fase: FaseActualizacion::Disponible,
                        version: version.into(),
                        solo_descargar,
                        visible: true,
                        ..Default::default()
                    });
                    // Prueba automática (herramientas/probar-actualizacion.sh): se pulsa «Actualizar» sola
                    #[cfg(feature = "pruebas-actualizacion")]
                    if option_env!("PDF_EPUB_PRUEBAS_ACTUALIZAR").is_some() {
                        actualizar(v);
                    }
                }
                // Al día. Si se acaba de actualizar, el aviso se queda
                None if manual || fase == FaseActualizacion::Nada => poner(v, |a| {
                    a.fase = FaseActualizacion::AlDia;
                    a.visible = false;
                }),
                None => {}
            }
        }
        Err(e) if manual => poner(v, |a| {
            eprintln!("no se ha podido buscar actualizaciones: {e}");
            a.fase = FaseActualizacion::SinConexion;
            a.visible = false;
        }),
        Err(e) => eprintln!("no se ha podido buscar actualizaciones: {e}"),
    }
}

/// «Actualizar» (o «Descargar», o «Reintentar»).
fn actualizar(v: &Ventana) {
    let a = v.get_actualizacion();
    if en_marcha(a.fase) {
        return;
    }
    let Some(p) = ESTADO.with_borrow(|e| e.publicacion.clone()) else { return };
    if a.solo_descargar {
        sistema::abrir(std::path::Path::new(&p.pagina));
        return;
    }
    // Ya descargada y comprobada (p. ej., se cerró el instalador de Android sin instalar)
    if ESTADO.with_borrow(|e| e.descargado.as_ref().is_some_and(|d| d.is_file())) {
        instalar_cuando_se_pueda(v);
        return;
    }
    let Some(carpeta) = actualizador::carpeta_descargas() else {
        fallo(v, &Fallo::Escribir("no hay carpeta para la descarga".into()));
        return;
    };
    let cancelado = Arc::new(AtomicBool::new(false));
    ESTADO.with_borrow_mut(|e| e.cancelado = cancelado.clone());
    poner(v, |a| {
        a.fase = FaseActualizacion::Descargando;
        a.descargado = 0.0;
        a.total = p.archivo.as_ref().map_or(0.0, |r| r.tamano as f32);
        a.visible = true;
    });
    let d = v.as_weak();
    std::thread::spawn(move || {
        let mut ultimo: Option<Instant> = None;
        let mut aviso = |paso: Paso| match paso {
            Paso::Descargando(hecho, total) => {
                // Unas diez veces por segundo basta para la barra
                if ultimo.is_none_or(|u| u.elapsed() >= Duration::from_millis(100)) || hecho == total {
                    ultimo = Some(Instant::now());
                    let _ = d.upgrade_in_event_loop(move |v| {
                        poner(&v, |a| {
                            a.descargado = hecho as f32;
                            a.total = total as f32;
                        })
                    });
                }
            }
            Paso::Comprobando => {
                let _ = d.upgrade_in_event_loop(|v| poner(&v, |a| a.fase = FaseActualizacion::Comprobando));
            }
        };
        let r = actualizador::descargar(&Origen::actual(), &p, &carpeta, &cancelado, &mut aviso);
        let _ = d.upgrade_in_event_loop(move |v| match r {
            Ok(archivo) => {
                ESTADO.with_borrow_mut(|e| e.descargado = Some(archivo));
                instalar_cuando_se_pueda(&v);
            }
            Err(Fallo::Cancelado) => poner(&v, |a| a.fase = FaseActualizacion::Disponible),
            Err(e) => fallo(&v, &e),
        });
    });
}

fn fallo(v: &Ventana, e: &Fallo) {
    eprintln!("actualización: {e}");
    poner(v, |a| {
        a.fase = FaseActualizacion::Error;
        a.fallo = match e {
            Fallo::Red(_) => FalloActualizacion::Red,
            Fallo::Firma(_) => FalloActualizacion::Firma,
            Fallo::Escribir(_) => FalloActualizacion::Escribir,
            Fallo::Cancelado => FalloActualizacion::Cancelada,
        };
        a.visible = true;
    });
}

#[cfg(not(target_os = "android"))]
fn fallo_al_instalar(v: &Ventana, fallo: FalloActualizacion, detalle: String) {
    eprintln!("actualización: no se ha podido instalar: {detalle}");
    poner(v, |a| {
        a.fase = FaseActualizacion::Error;
        a.fallo = fallo;
        a.visible = true;
    });
}

/// Durante una conversión no se instala: se espera a que termine.
fn instalar_cuando_se_pueda(v: &Ventana) {
    let ocupado = || ESTADO.with_borrow(|e| e.trabajo.as_ref().is_some_and(|t| t.ocupado()));
    if !ocupado() {
        instalar(v);
        return;
    }
    poner(v, |a| a.fase = FaseActualizacion::Esperando);
    let temporizador = slint::Timer::default();
    let d = v.as_weak();
    temporizador.start(slint::TimerMode::Repeated, Duration::from_secs(1), move || {
        if !ocupado() {
            ESTADO.with_borrow_mut(|e| e.espera = None);
            if let Some(v) = d.upgrade() {
                instalar(&v);
            }
        }
    });
    ESTADO.with_borrow_mut(|e| e.espera = Some(temporizador));
}

/// Cierra la app para terminar de instalar (el instalador de Windows o `REABRIR` la vuelven a abrir).
#[cfg(not(target_os = "android"))]
fn salir() {
    let _ = slint::quit_event_loop();
}

#[cfg(windows)]
fn instalar(v: &Ventana) {
    let Some(archivo) = ESTADO.with_borrow(|e| e.descargado.clone()) else { return };
    poner(v, |a| a.fase = FaseActualizacion::Instalando);
    // Inno Setup: sin preguntas, en el idioma de la app. /REABRIR=1 le pide que abra la app al terminar (lo hace el
    // instalador de la fase 8, que también espera a que esta se cierre antes de tocar sus archivos)
    let idioma = sistema::idioma_elegido(v.get_ajustes().idioma_app);
    let r = std::process::Command::new(&archivo)
        .args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/SP-", "/REABRIR=1"])
        .arg(format!("/LANG={idioma}"))
        .spawn();
    match r {
        Ok(_) => salir(),
        Err(e) => fallo_al_instalar(v, FalloActualizacion::Instalar, e.to_string()),
    }
}

#[cfg(all(unix, not(target_os = "android")))]
fn instalar(v: &Ventana) {
    let Some(archivo) = ESTADO.with_borrow(|e| e.descargado.clone()) else { return };
    poner(v, |a| a.fase = FaseActualizacion::Instalando);
    let instalacion = instalacion();
    let d = v.as_weak();
    // pkexec espera a que el usuario escriba su contraseña: en otro hilo
    std::thread::spawn(move || {
        let r = linux::instalar(&instalacion, &archivo);
        let _ = d.upgrade_in_event_loop(move |v| match r {
            Ok(app) => {
                if let Ok(mut r) = REABRIR.lock() {
                    *r = Some(app);
                }
                salir();
            }
            Err((fallo, detalle)) => fallo_al_instalar(&v, fallo, detalle),
        });
    });
}

#[cfg(all(unix, not(target_os = "android")))]
mod linux {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::process::{Command, Stdio};

    fn existe(p: &str) -> Option<&str> {
        Path::new(p).is_file().then_some(p)
    }

    /// Instala el paquete o el AppImage nuevo. Devuelve la app que hay que abrir después.
    pub fn instalar(instalacion: &Instalacion, archivo: &Path) -> Result<PathBuf, (FalloActualizacion, String)> {
        let no = |e: String| (FalloActualizacion::Instalar, e);
        match instalacion {
            Instalacion::Deb | Instalacion::Rpm => {
                // Como root (p. ej., en un contenedor) no hace falta pkexec. /proc/self es del usuario efectivo
                use std::os::unix::fs::MetadataExt;
                let root = std::fs::metadata("/proc/self").is_ok_and(|m| m.uid() == 0);
                let pkexec = if root {
                    None
                } else {
                    Some(
                        existe("/usr/bin/pkexec")
                            .or_else(|| existe("/bin/pkexec"))
                            .ok_or_else(|| no("falta pkexec (polkit) para instalar el paquete".into()))?,
                    )
                };
                // Rutas completas: pkexec no usa el PATH del usuario
                let (programa, argumentos): (&str, Vec<&std::ffi::OsStr>) = if *instalacion == Instalacion::Deb {
                    match existe("/usr/bin/apt-get") {
                        Some(apt) => (apt, vec!["install".as_ref(), "-y".as_ref(), archivo.as_os_str()]),
                        None => ("/usr/bin/dpkg", vec!["-i".as_ref(), archivo.as_os_str()]),
                    }
                } else if let Some(dnf) = existe("/usr/bin/dnf") {
                    (dnf, vec!["install".as_ref(), "-y".as_ref(), archivo.as_os_str()])
                } else if let Some(zypper) = existe("/usr/bin/zypper") {
                    let opciones = ["--non-interactive".as_ref(), "install".as_ref(), "--allow-unsigned-rpm".as_ref()];
                    (zypper, opciones.into_iter().chain(Some(archivo.as_os_str())).collect())
                } else {
                    // El paquete no lleva firma de rpm (el rpm de Fedora reciente lo rechazaría): su autenticidad ya
                    // está comprobada con la suma SHA-256 y la firma minisign
                    ("/usr/bin/rpm", vec!["-U".as_ref(), "--nosignature".as_ref(), archivo.as_os_str()])
                };
                let mut orden = match pkexec {
                    Some(pkexec) => {
                        let mut o = Command::new(pkexec);
                        o.arg(programa);
                        o
                    }
                    None => Command::new(programa),
                };
                let salida = orden
                    .args(argumentos)
                    .stdin(Stdio::null())
                    .output()
                    .map_err(|e| no(e.to_string()))?;
                match salida.status.code() {
                    Some(0) => Ok(EJECUTABLE.get().cloned().unwrap_or_default()),
                    // pkexec: 126, no se ha dado la contraseña (se ha cerrado la ventana)
                    Some(126) => Err((FalloActualizacion::Cancelada, String::new())),
                    _ => {
                        let error = String::from_utf8_lossy(&salida.stderr);
                        let ultima = error.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim();
                        Err(no(format!("{programa}: {} {ultima}", salida.status)))
                    }
                }
            }
            Instalacion::AppImage(destino) => {
                // Se copia junto al viejo y se cambia de nombre encima: o queda el viejo o el nuevo, nunca uno a medias
                let carpeta = destino.parent().ok_or_else(|| no("AppImage sin carpeta".into()))?;
                let temporal = carpeta.join(".pdf-epub-actualizacion.part");
                let r = (|| {
                    std::fs::copy(archivo, &temporal)?;
                    std::fs::set_permissions(&temporal, std::fs::Permissions::from_mode(0o755))?;
                    std::fs::rename(&temporal, destino)
                })();
                if let Err(e) = r {
                    let _ = std::fs::remove_file(&temporal);
                    return Err(no(format!("{}: {e}", carpeta.display())));
                }
                Ok(destino.clone())
            }
            _ => Err(no("esta instalación no se actualiza sola".into())),
        }
    }
}

/// Abre la app nueva (Linux, después de instalarla). Lo llama `escritorio.rs` al final, cuando esta ya ha soltado la
/// ventana principal.
#[cfg(not(target_os = "android"))]
pub fn abrir_la_nueva(app: &std::path::Path) {
    let mut orden = std::process::Command::new(app);
    // Las variables del AppImage viejo no le sirven al nuevo (las pone otra vez su propio arranque)
    for variable in ["APPIMAGE", "APPDIR", "ARGV0", "OWD"] {
        orden.env_remove(variable);
    }
    // Prueba automática: las capturas de la versión nueva, en otra carpeta
    #[cfg(feature = "pruebas-actualizacion")]
    if let Some(c) = std::env::var_os("PDF_EPUB_AUTOPRUEBA") {
        orden.env("PDF_EPUB_AUTOPRUEBA", std::path::Path::new(&c).join("nueva"));
    }
    if let Err(e) = orden.spawn() {
        eprintln!("no se puede abrir la versión nueva: {e}");
    }
}

#[cfg(target_os = "android")]
fn instalar(v: &Ventana) {
    let Some(archivo) = ESTADO.with_borrow(|e| e.descargado.clone()) else { return };
    if android::puede_instalar_apks() {
        ESTADO.with_borrow_mut(|e| e.espera = None);
        android::instalar_apk(&archivo);
        // Si se cierra el instalador sin instalar, «Actualizar» lo vuelve a abrir (sin descargar otra vez). Si se
        // instala, Android cierra esta app
        poner(v, |a| {
            a.fase = FaseActualizacion::Disponible;
            a.visible = true;
        });
        return;
    }
    // Falta «Instalar apps desconocidas»: se abren los ajustes y, al volver con el permiso, se sigue sola
    android::pedir_permiso_instalar();
    poner(v, |a| {
        a.fase = FaseActualizacion::Permiso;
        a.visible = true;
    });
    let d = v.as_weak();
    let temporizador = slint::Timer::default();
    temporizador.start(slint::TimerMode::Repeated, Duration::from_secs(1), move || {
        let Some(v) = d.upgrade() else { return };
        if v.get_actualizacion().fase != FaseActualizacion::Permiso {
            ESTADO.with_borrow_mut(|e| e.espera = None);
        } else if android::puede_instalar_apks() {
            instalar(&v);
        }
    });
    ESTADO.with_borrow_mut(|e| e.espera = Some(temporizador));
}
