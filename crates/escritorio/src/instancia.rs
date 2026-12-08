//! Una sola ventana a la vez: si la app ya está abierta, la nueva le pasa sus archivos (los del menú contextual o
//! «Abrir con») y se cierra; la abierta los añade a la cola y se pone delante.
//!
//! La abierta escucha en 127.0.0.1, en un puerto libre, y apunta el puerto y una clave aleatoria en
//! `<carpeta de configuración>/instancia` (solo legible por el usuario). Un mensaje sin la clave se ignora: otro
//! usuario del mismo equipo no puede mandar archivos a esta ventana.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

const SEPARADOR: u8 = 0;
const MAXIMO: u64 = 4 << 20; // 4 MB de rutas como mucho

fn archivo() -> Option<PathBuf> {
    crate::ajustes::carpeta().map(|c| c.join("instancia"))
}

/// Clave aleatoria de 128 bits: `RandomState` se siembra con números aleatorios del sistema.
fn clave_nueva() -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut clave = String::new();
    for i in 0..2u64 {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u64(i);
        h.write_u32(std::process::id());
        h.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
        clave.push_str(&format!("{:016x}", h.finish()));
    }
    clave
}

#[cfg(unix)]
fn ruta_a_bytes(p: &Path) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    p.as_os_str().as_bytes().to_vec()
}

#[cfg(not(unix))]
fn ruta_a_bytes(p: &Path) -> Vec<u8> {
    p.to_string_lossy().as_bytes().to_vec()
}

#[cfg(unix)]
fn bytes_a_ruta(b: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(std::ffi::OsStr::from_bytes(b))
}

#[cfg(not(unix))]
fn bytes_a_ruta(b: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(b).into_owned())
}

/// Si ya hay una ventana abierta, le pasa las rutas y devuelve `true` (esta debe cerrarse).
pub fn pasar_a_la_abierta(rutas: &[PathBuf]) -> bool {
    let Some(texto) = archivo().and_then(|a| std::fs::read_to_string(a).ok()) else { return false };
    let mut partes = texto.split_whitespace();
    let (Some(puerto), Some(clave)) = (partes.next().and_then(|p| p.parse::<u16>().ok()), partes.next()) else {
        return false;
    };
    let direccion = SocketAddr::from((Ipv4Addr::LOCALHOST, puerto));
    let Ok(mut conexion) = TcpStream::connect_timeout(&direccion, Duration::from_millis(500)) else { return false };
    let _ = conexion.set_read_timeout(Some(Duration::from_secs(3)));
    let _ = conexion.set_write_timeout(Some(Duration::from_secs(3)));
    let mut mensaje = clave.as_bytes().to_vec();
    for r in rutas {
        // La otra ventana tiene otra carpeta de trabajo: las rutas van completas
        let completa = std::path::absolute(r).unwrap_or_else(|_| r.clone());
        mensaje.push(SEPARADOR);
        mensaje.extend(ruta_a_bytes(&completa));
    }
    if conexion.write_all(&mensaje).is_err() || conexion.shutdown(std::net::Shutdown::Write).is_err() {
        return false;
    }
    let mut respuesta = [0u8; 2];
    conexion.read_exact(&mut respuesta).is_ok() && &respuesta == b"ok"
}

/// Esta es la ventana abierta: escucha en segundo plano y llama a `al_recibir` con las rutas que lleguen (una
/// lista vacía si solo se ha vuelto a abrir la app, para ponerla delante).
pub fn escuchar(al_recibir: impl Fn(Vec<PathBuf>) + Send + 'static) {
    let Some(ruta) = archivo() else { return };
    let Ok(escucha) = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)) else { return };
    let Ok(direccion) = escucha.local_addr() else { return };
    let clave = clave_nueva();
    if guardar_privado(&ruta, &format!("{} {clave}\n", direccion.port())).is_err() {
        return;
    }
    let _ = PUERTO.set(direccion.port());
    std::thread::spawn(move || {
        for conexion in escucha.incoming().flatten() {
            if let Some(rutas) = leer_mensaje(conexion, &clave) {
                al_recibir(rutas);
            }
        }
    });
}

fn leer_mensaje(mut conexion: TcpStream, clave: &str) -> Option<Vec<PathBuf>> {
    conexion.set_read_timeout(Some(Duration::from_secs(3))).ok()?;
    let mut datos = Vec::new();
    (&mut conexion).take(MAXIMO).read_to_end(&mut datos).ok()?;
    let mut partes = datos.split(|b| *b == SEPARADOR);
    let recibida = partes.next()?;
    // Comparación sin atajos, para no dar pistas de la clave por el tiempo de respuesta
    let iguales = recibida.len() == clave.len()
        && recibida.iter().zip(clave.as_bytes()).fold(0u8, |d, (a, b)| d | (a ^ b)) == 0;
    if !iguales {
        return None;
    }
    let rutas = partes.filter(|p| !p.is_empty()).map(bytes_a_ruta).collect();
    let _ = conexion.write_all(b"ok");
    Some(rutas)
}

/// Escribe el archivo de la instancia legible solo por el usuario.
fn guardar_privado(ruta: &Path, texto: &str) -> std::io::Result<()> {
    if let Some(dir) = ruta.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut opciones = std::fs::OpenOptions::new();
    opciones.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opciones.mode(0o600);
    }
    let mut f = opciones.open(ruta)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        f.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    f.write_all(texto.as_bytes())
}

/// Puerto en el que escucha esta ventana.
static PUERTO: std::sync::OnceLock<u16> = std::sync::OnceLock::new();

/// Al cerrar la ventana: borra el archivo de la instancia si sigue siendo el suyo.
pub fn olvidar() {
    let (Some(a), Some(nuestro)) = (archivo(), PUERTO.get()) else { return };
    let puerto = std::fs::read_to_string(&a).ok().and_then(|t| t.split_whitespace().next()?.parse::<u16>().ok());
    if puerto == Some(*nuestro) {
        let _ = std::fs::remove_file(a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claves_distintas() {
        let (a, b) = (clave_nueva(), clave_nueva());
        assert_eq!(a.len(), 32);
        assert_ne!(a, b);
    }
}
