//! Modo en segundo plano: lo que llega del menú contextual o de «Abrir con» se convierte sin abrir la ventana, con
//! un icono junto al reloj que dice cómo va (y cuyo menú abre la ventana o cancela) y un aviso del sistema al
//! terminar. Si nadie abre la ventana, la app se cierra sola un rato después de terminar.

use crate::{Bandeja, Pantalla, Recuento, Textos, Ventana};
use slint::{ComponentHandle, Timer, TimerMode};
use std::cell::RefCell;
use std::time::Duration;

/// Cuánto sigue el icono junto al reloj después de terminar, por si se quiere ver el resumen.
const DESPUES_DE_TERMINAR: Duration = Duration::from_secs(30);

struct Estado {
    icono: Bandeja,
    _vigilante: Timer,
    /// Tandas terminadas cuando llegó el último trabajo: cuando haya más, ha terminado
    desde: u32,
    avisado: bool,
    cierre: Option<Timer>,
}

thread_local! {
    static ESTADO: RefCell<Option<Estado>> = const { RefCell::new(None) };
}

/// ¿Está la app en segundo plano (con el icono junto al reloj y sin ventana)?
pub fn activo() -> bool {
    ESTADO.with(|e| e.borrow().is_some())
}

/// Pone el icono junto al reloj (si no estaba) y lo va actualizando con el progreso de la ventana, que trabaja
/// igual aunque no se vea.
pub fn empezar(v: &Ventana) {
    if activo() {
        // Llega más trabajo: si ya había terminado, vuelve a vigilar y no se cierra
        ESTADO.with(|e| {
            if let Some(e) = e.borrow_mut().as_mut() {
                e.desde = crate::trabajo::tandas_terminadas();
                e.avisado = false;
                e.cierre = None;
                e.icono.set_terminado(false);
            }
        });
        return;
    }
    let Ok(icono) = Bandeja::new() else {
        // Sin icono junto al reloj (escritorio sin bandeja): se enseña la ventana
        mostrar_ventana(v);
        return;
    };
    let d = v.as_weak();
    icono.on_mostrar(move || {
        if let Some(v) = d.upgrade() {
            mostrar_ventana(&v);
        }
    });
    let d = v.as_weak();
    icono.on_cancelar(move || {
        if let Some(v) = d.upgrade() {
            v.invoke_cancelar();
        }
    });

    let vigilante = Timer::default();
    let d = v.as_weak();
    vigilante.start(TimerMode::Repeated, Duration::from_millis(300), move || {
        if let Some(v) = d.upgrade() {
            vigilar(&v);
        }
    });
    let desde = crate::trabajo::tandas_terminadas();
    ESTADO.with(|e| *e.borrow_mut() = Some(Estado { icono, _vigilante: vigilante, desde, avisado: false, cierre: None }));
    vigilar(v);
}

/// Se abre la ventana: el icono junto al reloj ya no hace falta.
pub fn terminar() {
    // Se saca primero del estado: al soltarlo se quita el icono, y eso no debe pasar con el estado prestado
    let estado = ESTADO.with(|e| e.borrow_mut().take());
    drop(estado);
}

fn mostrar_ventana(v: &Ventana) {
    crate::escritorio::poner_delante(v);
    // Se llama desde el menú del propio icono: se quita después, no mientras atiende el menú
    let _ = slint::invoke_from_event_loop(terminar);
}

fn vigilar(v: &Ventana) {
    let pantalla = v.get_pantalla();
    let mut aviso = None;
    ESTADO.with(|e| {
        let mut e = e.borrow_mut();
        let Some(e) = e.as_mut() else { return };
        e.icono.set_hechos(v.get_hechos());
        e.icono.set_total(v.get_total().max(1));
        if e.avisado || crate::trabajo::tandas_terminadas() <= e.desde {
            return;
        }
        e.avisado = true;
        let textos = v.global::<Textos>();
        // En el resumen, «5 PDF convertidos · 24 s»; si no, el mensaje de Inicio («No se ha encontrado ningún PDF…»)
        let resumen = if pantalla == Pantalla::Resumen {
            textos.invoke_cabecera_resumen(v.get_recuento(), v.get_total(), v.get_duracion()).to_string()
        } else {
            v.get_mensaje_inicio().to_string()
        };
        e.icono.set_resumen(resumen.clone().into());
        e.icono.set_terminado(true);
        let titulo = if pantalla == Pantalla::Resumen && !v.get_cancelado() {
            textos.get_conversion_terminada()
        } else if pantalla == Pantalla::Resumen || v.get_mensaje_inicio().is_empty() {
            textos.get_conversion_cancelada()
        } else {
            textos.get_conversion_terminada()
        };
        aviso = Some((titulo.to_string(), resumen, pantalla == Pantalla::Resumen && con_problemas(&v.get_recuento())));
        // Si nadie abre la ventana, la app se cierra sola
        let cierre = Timer::default();
        cierre.start(TimerMode::SingleShot, DESPUES_DE_TERMINAR, || {
            if activo() {
                let _ = slint::quit_event_loop();
            }
        });
        e.cierre = Some(cierre);
    });
    if let Some((titulo, texto, problemas)) = aviso {
        avisar(&titulo, &texto, problemas);
    }
}

fn con_problemas(r: &Recuento) -> bool {
    r.errores + r.protegidos > 0
}

/// Aviso del sistema. En Windows, el globo del icono junto al reloj (Windows 10 y 11 lo muestran como notificación).
#[cfg(windows)]
fn avisar(titulo: &str, texto: &str, problemas: bool) {
    use windows_sys::Win32::UI::Shell::{NIF_INFO, NIIF_LARGE_ICON, NIIF_USER, NIIF_WARNING, NIM_MODIFY, NOTIFYICONDATAW, Shell_NotifyIconW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowExW, GetWindowThreadProcessId};

    // El icono es el de Slint: su ventana oculta (clase «SlintSystemTrayWindow», número de icono 1) se busca entre
    // las de este proceso
    let clase: Vec<u16> = "SlintSystemTrayWindow".encode_utf16().chain(Some(0)).collect();
    let mut ventana = std::ptr::null_mut();
    loop {
        // SAFETY: la clase acaba en 0; `ventana` es nula o una ventana que ha devuelto la búsqueda anterior
        ventana = unsafe { FindWindowExW(std::ptr::null_mut(), ventana, clase.as_ptr(), std::ptr::null()) };
        if ventana.is_null() {
            return;
        }
        let mut proceso = 0u32;
        // SAFETY: `ventana` es válida y `proceso` es nuestro
        unsafe { GetWindowThreadProcessId(ventana, &mut proceso) };
        if proceso == std::process::id() {
            break;
        }
    }
    // SAFETY: NOTIFYICONDATAW es una estructura de C sin punteros que haya que inicializar
    let mut datos: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    datos.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    datos.hWnd = ventana;
    datos.uID = 1;
    datos.uFlags = NIF_INFO;
    datos.dwInfoFlags = if problemas { NIIF_WARNING } else { NIIF_USER | NIIF_LARGE_ICON };
    copiar(&mut datos.szInfoTitle, titulo);
    copiar(&mut datos.szInfo, if texto.is_empty() { "pdf->epub" } else { texto });
    // SAFETY: `datos` está completa y es del tamaño que dice `cbSize`
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &datos) };
}

#[cfg(windows)]
fn copiar(destino: &mut [u16], texto: &str) {
    let maximo = destino.len() - 1;
    for (d, c) in destino.iter_mut().zip(texto.encode_utf16().take(maximo)) {
        *d = c;
    }
}

/// En Linux, por D-Bus (org.freedesktop.Notifications), que entienden todos los escritorios.
#[cfg(all(unix, not(target_os = "android")))]
fn avisar(titulo: &str, texto: &str, problemas: bool) {
    let (titulo, texto) = (titulo.to_string(), texto.to_string());
    // En otro hilo: D-Bus puede tardar, y la ventana no debe esperar
    std::thread::spawn(move || {
        zbus::block_on(async move {
            let Ok(conexion) = zbus::Connection::session().await else { return };
            let mut pistas = std::collections::HashMap::<&str, zbus::zvariant::Value>::new();
            pistas.insert("desktop-entry", "pdf-epub".into());
            pistas.insert("urgency", zbus::zvariant::Value::U8(if problemas { 2 } else { 1 }));
            let _ = conexion
                .call_method(
                    Some("org.freedesktop.Notifications"),
                    "/org/freedesktop/Notifications",
                    Some("org.freedesktop.Notifications"),
                    "Notify",
                    &("pdf->epub", 0u32, "pdf-epub", titulo.as_str(), texto.as_str(), Vec::<&str>::new(), pistas, -1i32),
                )
                .await;
        });
    });
}

#[cfg(target_os = "android")]
fn avisar(_titulo: &str, _texto: &str, _problemas: bool) {}
