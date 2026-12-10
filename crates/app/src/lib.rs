//! «Conversor PDF a EPUB»: la app con interfaz, la misma en Windows, Linux y Android.
//!
//! La interfaz (`ui/`), las traducciones, la configuración y el hilo de conversión son comunes. Lo propio de cada
//! sistema va aparte: `escritorio` (Windows y Linux: ventana, menú contextual, icono junto al reloj) y `android`
//! (la actividad, los permisos y las notificaciones, con la parte en Java de `android/`).

slint::include_modules!();

#[cfg(feature = "actualizador")]
mod actualizaciones;
#[cfg(feature = "actualizador")]
pub mod actualizador;
pub mod ajustes;
mod paquete;
mod comun;
mod sistema;
mod trabajo;

#[cfg(target_os = "android")]
mod android;
#[cfg(not(target_os = "android"))]
mod bandeja;
#[cfg(not(target_os = "android"))]
mod demo;
#[cfg(not(target_os = "android"))]
pub mod escritorio;
#[cfg(not(target_os = "android"))]
mod instancia;
#[cfg(not(target_os = "android"))]
mod integracion;
#[cfg(all(unix, not(target_os = "android")))]
mod soltar_wayland;
