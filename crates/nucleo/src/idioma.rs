//! Idioma de cada libro: detección y textos que la app añade al EPUB (en el idioma del libro).

use crate::Idioma;

/// Palabras frecuentes que solo usa (o casi solo) cada idioma.
const CASTELLANO: &[&str] = &[
    "el", "los", "las", "y", "del", "con", "por", "pero", "muy", "también", "cuando", "hasta", "donde", "nada",
    "él", "esto", "eso", "está", "había", "fue", "hay", "yo", "lo", "le", "como", "porque", "sin", "todo",
    "cuál", "qué", "ese", "esa", "este", "esta", "estaba", "sus", "una", "mi", "nos", "ya", "dijo", "entonces",
];
const CATALAN: &[&str] = &[
    "i", "els", "amb", "per", "però", "molt", "també", "quan", "fins", "on", "res", "ell", "això", "aquest",
    "aquesta", "és", "va", "havia", "hi", "dels", "pel", "seu", "seva", "més", "com", "què", "l", "d", "n",
    "s", "m", "mateix", "tot", "perquè", "doncs", "sense", "jo", "ens", "aquell", "aquella", "ara", "nosaltres",
];
const INGLES: &[&str] = &[
    "the", "and", "of", "to", "is", "was", "that", "it", "he", "she", "with", "for", "his", "her", "but", "not",
    "you", "they", "be", "at", "this", "had", "have", "from", "by", "which", "or", "an", "were", "are", "would",
];

/// Detecta el idioma con una muestra del texto. Solo distingue castellano, catalán e inglés: cuenta palabras
/// propias de cada uno (sin modelos estadísticos, que pesarían varios megas).
pub fn detectar(muestra: &str) -> Option<Idioma> {
    let mut cuenta = [0usize; 3];
    let mut total = 0usize;
    // «l'home», «d’aquí»: el apóstrofo separa palabras
    for palabra in muestra.split(|c: char| !c.is_alphabetic()) {
        if palabra.is_empty() {
            continue;
        }
        total += 1;
        let p = palabra.to_lowercase();
        for (i, lista) in [CASTELLANO, CATALAN, INGLES].iter().enumerate() {
            if lista.contains(&p.as_str()) {
                cuenta[i] += 1;
            }
        }
    }
    if total < 20 {
        return None;
    }
    let (mejor, &n) = cuenta.iter().enumerate().max_by_key(|(_, n)| **n)?;
    // Hace falta una señal clara: un mínimo de aciertos y ventaja sobre el segundo
    let segundo = cuenta.iter().enumerate().filter(|(i, _)| *i != mejor).map(|(_, n)| *n).max().unwrap_or(0);
    if n < 4 || n * 10 < segundo * 13 {
        return None;
    }
    Some([Idioma::Castellano, Idioma::Catalan, Idioma::Ingles][mejor])
}

/// Textos que la app escribe dentro del EPUB.
pub struct Textos {
    pub indice: &'static str,
    pub portada: &'static str,
    pub inicio: &'static str,
    pub paginas: &'static str,
    pub pagina: &'static str,
    pub lista_paginas: &'static str,
    pub puntos_referencia: &'static str,
    pub imagen_de_pagina: &'static str,
    pub texto_principal: &'static str,
    /// Para los capítulos que en el PDF son solo un número («7» → «Capítulo 7»).
    pub capitulo: &'static str,
}

pub fn textos(idioma: Idioma) -> Textos {
    match idioma {
        Idioma::Castellano => Textos {
            indice: "Índice",
            portada: "Portada",
            inicio: "Inicio",
            paginas: "Páginas",
            pagina: "Página",
            lista_paginas: "Páginas del original",
            puntos_referencia: "Puntos de referencia",
            imagen_de_pagina: "Imagen de la página",
            texto_principal: "Texto principal",
            capitulo: "Capítulo",
        },
        Idioma::Catalan => Textos {
            indice: "Índex",
            portada: "Coberta",
            inicio: "Inici",
            paginas: "Pàgines",
            pagina: "Pàgina",
            lista_paginas: "Pàgines de l’original",
            puntos_referencia: "Punts de referència",
            imagen_de_pagina: "Imatge de la pàgina",
            texto_principal: "Text principal",
            capitulo: "Capítol",
        },
        Idioma::Ingles => Textos {
            indice: "Contents",
            portada: "Cover",
            inicio: "Start",
            paginas: "Pages",
            pagina: "Page",
            lista_paginas: "Print page list",
            puntos_referencia: "Landmarks",
            imagen_de_pagina: "Image from page",
            texto_principal: "Main text",
            capitulo: "Chapter",
        },
    }
}

/// Palabras que suelen encabezar un capítulo, en los tres idiomas.
pub const PALABRAS_DE_CAPITULO: &[&str] = &[
    "capítulo", "capitulo", "capítol", "capitol", "chapter", "parte", "part", "libro", "llibre", "book",
    "prólogo", "prologo", "pròleg", "proleg", "prologue", "epílogo", "epilogo", "epíleg", "epileg", "epilogue",
    "introducción", "introduccion", "introducció", "introduccio", "introduction", "prefacio", "prefaci", "preface",
    "apéndice", "apendice", "apèndix", "apendix", "appendix", "índice", "índex", "contents", "agradecimientos",
    "agraïments", "acknowledgements", "acknowledgments", "nota del autor", "nota de l’autor", "author’s note",
];
