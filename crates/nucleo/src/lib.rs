//! Núcleo de «Conversor PDF a EPUB»: PDF → modelo de libro → EPUB.
//!
//! No sabe nada de la interfaz ni de la red: solo convierte y emite eventos de progreso.
//! Lo usan la línea de comandos, la app de escritorio y la de Android.

/// Versión del programa (la misma en todas las plataformas).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Idiomas que la app sabe tratar, tanto en la interfaz como en los libros.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Idioma {
    Castellano,
    Catalan,
    Ingles,
}

impl Idioma {
    /// Código BCP 47 para `dc:language` y `xml:lang`.
    pub fn codigo(self) -> &'static str {
        match self {
            Idioma::Castellano => "es",
            Idioma::Catalan => "ca",
            Idioma::Ingles => "en",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codigos_de_idioma() {
        assert_eq!(Idioma::Castellano.codigo(), "es");
        assert_eq!(Idioma::Catalan.codigo(), "ca");
        assert_eq!(Idioma::Ingles.codigo(), "en");
    }
}
