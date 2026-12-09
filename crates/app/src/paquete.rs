//! Cómo está instalada la app. Lo dice el archivo `instalacion` que cada paquete deja junto al ejecutable (fase 8):
//! `instalador` (Inno Setup, Windows), `portable` (.zip de Windows), `deb`, `rpm` o `tar.gz`. Un AppImage se
//! reconoce por `$APPIMAGE`, que pone su arranque. Sin ese archivo (compilada a mano), `Desconocida`.

use std::path::PathBuf;

/// Cómo está instalada la app: decide qué archivo descarga el actualizador, qué hace «Actualizar» y si el menú
/// contextual viene activado.
#[derive(Debug, Clone, PartialEq)]
pub enum Instalacion {
    /// Windows, con el instalador: se ejecuta el instalador nuevo en silencio.
    Instalador,
    /// Windows, versión portable: solo se avisa.
    Portable,
    /// Linux, `.deb` o `.rpm`: el gestor de paquetes, con la contraseña en una ventana del sistema (`pkexec`).
    Deb,
    Rpm,
    /// Linux, AppImage (la ruta del archivo `.AppImage`): se sustituye.
    AppImage(PathBuf),
    /// Linux, `.tar.gz`: solo se avisa.
    TarGz,
    /// Android: se descarga el APK y se abre el instalador de Android.
    Apk,
    /// No se sabe (p. ej., compilada a mano): solo se avisa.
    Desconocida,
}

impl Instalacion {
    /// La de esta app. En Windows y Linux la dice el archivo `instalacion` junto al ejecutable, que escribe cada
    /// paquete (`instalador`, `portable`, `deb`, `rpm` o `tar.gz`); un AppImage se reconoce por `$APPIMAGE`.
    pub fn detectar() -> Instalacion {
        #[cfg(target_os = "android")]
        return Instalacion::Apk;
        #[cfg(not(target_os = "android"))]
        {
            #[cfg(unix)]
            if let Some(a) = std::env::var_os("APPIMAGE").map(PathBuf::from).filter(|p| p.is_absolute() && p.is_file()) {
                return Instalacion::AppImage(a);
            }
            let marca = std::env::current_exe()
                .ok()
                .and_then(|e| e.parent().map(|d| d.join("instalacion")))
                .and_then(|m| std::fs::read(m).ok())
                .map(|b| String::from_utf8_lossy(&b[..b.len().min(64)]).into_owned())
                .unwrap_or_default();
            Instalacion::de_marca(&marca)
        }
    }

    #[cfg(not(target_os = "android"))]
    fn de_marca(marca: &str) -> Instalacion {
        match marca.trim() {
            "instalador" if cfg!(windows) => Instalacion::Instalador,
            "portable" if cfg!(windows) => Instalacion::Portable,
            "deb" if cfg!(unix) => Instalacion::Deb,
            "rpm" if cfg!(unix) => Instalacion::Rpm,
            "tar.gz" if cfg!(unix) => Instalacion::TarGz,
            _ => Instalacion::Desconocida,
        }
    }

    /// «Mostrar "pdf->epub" en el menú contextual» viene activado en lo que se instala (instalador, .deb y .rpm) y
    /// desactivado en lo que se usa sin instalar (portable, AppImage, .tar.gz): esos no deben tocar el sistema
    /// sin que se pida.
    pub fn menu_contextual_por_defecto(&self) -> bool {
        matches!(self, Instalacion::Instalador | Instalacion::Deb | Instalacion::Rpm | Instalacion::Apk)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn marcas_de_instalacion() {
        assert_eq!(Instalacion::de_marca("algo raro"), Instalacion::Desconocida);
        assert_eq!(Instalacion::de_marca(""), Instalacion::Desconocida);
        #[cfg(all(unix, not(target_os = "android")))]
        {
            assert_eq!(Instalacion::de_marca("deb\n"), Instalacion::Deb);
            assert_eq!(Instalacion::de_marca("rpm"), Instalacion::Rpm);
            assert_eq!(Instalacion::de_marca("tar.gz"), Instalacion::TarGz);
            assert_eq!(Instalacion::de_marca("instalador"), Instalacion::Desconocida);
            assert!(Instalacion::Deb.menu_contextual_por_defecto());
            assert!(!Instalacion::TarGz.menu_contextual_por_defecto());
            assert!(!Instalacion::AppImage("/a".into()).menu_contextual_por_defecto());
        }
    }
}
