//! Maquetación: de las líneas sueltas del PDF a un libro con párrafos, títulos, imágenes y capítulos.
//!
//! Todo son heurísticas sobre la posición y el estilo del texto:
//! - el tamaño de letra más usado es el del texto normal; los más grandes son títulos;
//! - las líneas que se repiten arriba o abajo de muchas páginas son cabeceras y pies;
//! - un párrafo nuevo empieza con sangría, tras un hueco, o cuando la línea anterior acaba corta y en punto.

use crate::Idioma;
use crate::idioma::{PALABRAS_DE_CAPITULO, textos};
use crate::libro::{Bloque, Capitulo, EnLinea, EntradaIndice, Imagen, Nota};
use crate::pdf::{Documento, Linea, Marcador, Tramo};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
pub struct OpcionesMaqueta {
    pub quitar_cabeceras: bool,
}

pub struct Resultado {
    pub capitulos: Vec<Capitulo>,
    pub indice: Vec<EntradaIndice>,
    pub imagenes: Vec<Imagen>,
    pub notas: Vec<Nota>,
    /// Muestra del texto normal, para detectar el idioma.
    pub muestra: String,
}

/// Medidas generales del libro.
struct Medidas {
    cuerpo: f32,
    interlineado: f32,
    /// Tamaños de título, de mayor a menor (nivel 1, 2, 3).
    titulos: Vec<f32>,
}

/// Márgenes de una página, deducidos de sus líneas de texto normal.
#[derive(Clone, Copy)]
struct Margenes {
    izq: f32,
    der: f32,
}

fn redondear(t: f32) -> i32 {
    (t * 2.0).round() as i32
}

fn medidas(doc: &Documento) -> Medidas {
    let mut por_tam: HashMap<i32, usize> = HashMap::new();
    for p in &doc.paginas {
        for l in &p.lineas {
            for t in &l.tramos {
                *por_tam.entry(redondear(t.tam)).or_default() += t.texto.chars().filter(|c| !c.is_whitespace()).count();
            }
        }
    }
    let cuerpo = por_tam.iter().max_by_key(|(_, n)| **n).map(|(t, _)| *t as f32 / 2.0).unwrap_or(11.0).max(4.0);

    let mut saltos: Vec<f32> = Vec::new();
    for p in &doc.paginas {
        for par in p.lineas.windows(2) {
            let (a, b) = (&par[0], &par[1]);
            let d = b.y - a.y;
            if (a.tam - cuerpo).abs() < 0.6 && (b.tam - cuerpo).abs() < 0.6 && d > cuerpo * 0.8 && d < cuerpo * 3.0 {
                saltos.push(d);
            }
        }
    }
    saltos.sort_by(f32::total_cmp);
    let interlineado = saltos.get(saltos.len() / 2).copied().unwrap_or(cuerpo * 1.3);

    // Tamaños de título: más grandes que el cuerpo, en líneas cortas y usados en pocas líneas
    let mut grandes: HashMap<i32, usize> = HashMap::new();
    for p in &doc.paginas {
        for l in &p.lineas {
            if l.tam >= cuerpo * 1.15 && l.texto().chars().count() <= 140 {
                *grandes.entry(redondear(l.tam)).or_default() += 1;
            }
        }
    }
    let mut titulos: Vec<f32> = grandes.keys().map(|t| *t as f32 / 2.0).collect();
    titulos.sort_by(|a, b| b.total_cmp(a));
    // Tamaños muy parecidos cuentan como el mismo nivel
    titulos.dedup_by(|b, a| (*a - *b).abs() < cuerpo * 0.08);
    titulos.truncate(3);
    Medidas { cuerpo, interlineado, titulos }
}

fn margenes_pagina(lineas: &[Linea], cuerpo: f32, ancho: f32) -> Option<Margenes> {
    let normales: Vec<&Linea> = lineas.iter().filter(|l| (l.tam - cuerpo).abs() < 0.6).collect();
    if normales.len() < 3 {
        return None;
    }
    let mut izq: HashMap<i32, usize> = HashMap::new();
    for l in &normales {
        *izq.entry(l.x0.round() as i32).or_default() += 1;
    }
    let izq = *izq.iter().max_by_key(|(_, n)| **n)?.0 as f32;
    let mut der: Vec<f32> = normales.iter().map(|l| l.x1).collect();
    der.sort_by(f32::total_cmp);
    let der = der[(der.len() * 9 / 10).min(der.len() - 1)].min(ancho);
    Some(Margenes { izq, der })
}

/// Texto normalizado para comparar cabeceras y pies: sin números, en minúsculas.
fn huella(t: &str) -> String {
    t.chars()
        .filter(|c| !c.is_ascii_digit())
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn es_numero_de_pagina(t: &str) -> bool {
    let t = t.trim().trim_matches(|c: char| c == '-' || c == '—' || c == '–' || c == '·' || c.is_whitespace());
    !t.is_empty()
        && t.chars().count() <= 6
        && (t.chars().all(|c| c.is_ascii_digit())
            || t.chars().all(|c| "ivxlcdmIVXLCDM".contains(c)))
}

/// Marca qué líneas son cabeceras o pies de página (para quitarlas).
fn cabeceras_y_pies(doc: &Documento) -> Vec<Vec<bool>> {
    let mut cuenta: HashMap<String, usize> = HashMap::new();
    let en_zona = |l: &Linea, alto: f32| l.y < alto * 0.10 || l.y > alto * 0.90;
    let candidatas = |lineas: &[Linea], alto: f32| -> Vec<usize> {
        let n = lineas.len();
        let mut v: Vec<usize> = (0..n.min(2)).chain(n.saturating_sub(2)..n).collect();
        v.sort_unstable();
        v.dedup();
        v.into_iter().filter(|i| en_zona(&lineas[*i], alto)).collect()
    };
    for p in &doc.paginas {
        let mut vistas = std::collections::HashSet::new();
        for i in candidatas(&p.lineas, p.alto) {
            let h = huella(&p.lineas[i].texto());
            if !h.is_empty() && vistas.insert(h.clone()) {
                *cuenta.entry(h).or_default() += 1;
            }
        }
    }
    let umbral = (doc.paginas.len() / 5).max(3);
    doc.paginas
        .iter()
        .map(|p| {
            let mut quitar = vec![false; p.lineas.len()];
            for i in candidatas(&p.lineas, p.alto) {
                let t = p.lineas[i].texto();
                let h = huella(&t);
                if es_numero_de_pagina(&t) || (!h.is_empty() && cuenta.get(&h).copied().unwrap_or(0) >= umbral) {
                    quitar[i] = true;
                }
            }
            quitar
        })
        .collect()
}

fn es_separador(t: &str) -> bool {
    let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    !t.is_empty() && t.chars().count() <= 9 && t.chars().all(|c| "*·•~#§⁂-—–_=+o0".contains(c))
}

fn empieza_por_palabra_de_capitulo(t: &str) -> bool {
    let t = t.trim().to_lowercase().replace('\'', "’");
    PALABRAS_DE_CAPITULO.iter().any(|p| {
        t.starts_with(p) && t[p.len()..].chars().next().is_none_or(|c| !c.is_alphabetic())
    })
}

/// Número de capítulo suelto: «7», «VII», «7.», «— 7 —».
fn es_numero_suelto(t: &str) -> bool {
    let t = t.trim().trim_matches(|c: char| !c.is_alphanumeric());
    !t.is_empty()
        && t.chars().count() <= 6
        && (t.chars().all(|c| c.is_ascii_digit()) || t.chars().all(|c| "IVXLCDM".contains(c)))
}

/// Título de parte: «Parte primera», «Llibre II», «Book One» o con numeración romana («I - Enero de 1976»).
fn es_parte(t: &str) -> bool {
    let l = t.trim().to_lowercase();
    ["parte", "part", "libro", "llibre", "book"]
        .iter()
        .any(|p| l.starts_with(p) && l[p.len()..].chars().next().is_none_or(|c| !c.is_alphabetic()))
        || (es_encabezado_numerado(t) && t.trim().starts_with(['I', 'V', 'X', 'L', 'C']))
}

/// Título de capítulo: número suelto o «Capítulo…», «Capítol…», «Chapter…».
fn es_capitulo(t: &str) -> bool {
    let l = t.trim().to_lowercase();
    es_numero_suelto(t)
        || ["capítulo", "capitulo", "capítol", "capitol", "chapter"]
            .iter()
            .any(|p| l.starts_with(p) && l[p.len()..].chars().next().is_none_or(|c| !c.is_alphabetic()))
}

/// Encabezado con número delante: «I - Enero de 1976», «3. El viaje», «XII: La vuelta».
fn es_encabezado_numerado(t: &str) -> bool {
    let t = t.trim();
    if t.chars().count() > 60 || t.ends_with(['.', ',', ';', ':']) {
        return false;
    }
    let num: String = t.chars().take_while(|c| c.is_ascii_digit() || "IVXLC".contains(*c)).collect();
    if num.is_empty() || num.len() > 5 {
        return false;
    }
    let resto = &t[num.len()..];
    let sin_sep = resto.trim_start_matches([' ', '.', '-', '—', '–', ':', ')']);
    // Debe haber un separador de verdad y luego texto que empiece en mayúscula
    resto.len() > sin_sep.len()
        && resto.trim_start().starts_with(['.', '-', '—', '–', ':', ')'])
        && sin_sep.chars().next().is_some_and(char::is_uppercase)
}

const FIN_DE_FRASE: &[char] = &['.', '!', '?', ':', '»', '"', '”', '…', ')', ';'];

struct Constructor<'a> {
    bloques: Vec<(usize, Bloque)>, // (página, bloque)
    parrafo: Option<Vec<EnLinea>>,
    parrafo_centrado: bool,
    parrafo_pagina: usize,
    /// Bloques que esperan a que se cierre el párrafo abierto (imágenes, notas sin llamada).
    pendientes: Vec<Bloque>,
    marcas_pendientes: Vec<usize>,
    capitular: Option<String>,
    idioma_ca: bool,
    anclas: usize,
    notas: Vec<Nota>,
    _v: std::marker::PhantomData<&'a ()>,
}

impl Constructor<'_> {
    fn cerrar_parrafo(&mut self) {
        if let Some(c) = self.parrafo.take() {
            self.bloques.push((self.parrafo_pagina, Bloque::Parrafo { contenido: c, centrado: self.parrafo_centrado }));
        }
        for b in std::mem::take(&mut self.pendientes) {
            self.bloques.push((self.parrafo_pagina, b));
        }
    }

    /// Pone un bloque cuando se cierre el párrafo abierto (o ya, si no hay ninguno).
    fn bloque_tras_parrafo(&mut self, pagina: usize, b: Bloque) {
        if self.parrafo.is_some() {
            self.pendientes.push(b);
        } else {
            self.bloques.push((pagina, b));
        }
    }

    fn soltar_marcas(&mut self, pagina: usize) {
        for n in std::mem::take(&mut self.marcas_pendientes) {
            self.bloques.push((pagina, Bloque::MarcaPagina(n)));
        }
    }

    fn titulo(&mut self, pagina: usize, nivel: u8, texto: String, unir: bool) {
        self.cerrar_parrafo();
        let mut nivel = nivel;
        // Parte seguida de capítulo («I - Enero de 1976» + «1»): dos títulos, la parte un nivel por encima
        if unir
            && let Some((_, Bloque::Titulo { texto: t, nivel: n, .. })) = self.bloques.last_mut()
            && es_parte(t)
            && es_capitulo(&texto)
        {
            if *n > 1 {
                *n -= 1;
            }
            nivel = *n + 1;
            self.anclas += 1;
            let ancla = format!("t{}", self.anclas);
            self.bloques.push((pagina, Bloque::Titulo { nivel, texto, ancla }));
            return;
        }
        if unir
            && let Some((_, Bloque::Titulo { texto: t, nivel: n, .. })) = self.bloques.last_mut()
            && *n == nivel
        {
            let sep = if es_numero_suelto(t) || empieza_por_palabra_de_capitulo(t) && t.split_whitespace().count() <= 3 {
                ". "
            } else {
                " "
            };
            t.push_str(sep);
            t.push_str(&texto);
            return;
        }
        self.soltar_marcas(pagina);
        self.anclas += 1;
        let ancla = format!("t{}", self.anclas);
        self.bloques.push((pagina, Bloque::Titulo { nivel, texto, ancla }));
    }

    /// Añade una línea de texto normal al párrafo abierto (o abre uno). `llamada` dice si un tramo es la
    /// llamada a una nota al pie (y a cuál).
    fn linea(
        &mut self,
        pagina: usize,
        linea: &Linea,
        nuevo: bool,
        centrado: bool,
        llamada: &mut dyn FnMut(&Tramo, f32) -> Option<usize>,
    ) {
        if nuevo || self.parrafo.is_none() {
            self.cerrar_parrafo();
            self.parrafo = Some(Vec::new());
            self.parrafo_centrado = centrado;
            self.parrafo_pagina = pagina;
        }
        let ca = self.idioma_ca;
        let capitular = self.capitular.take();
        let contenido = self.parrafo.as_mut().expect("párrafo abierto");
        for n in std::mem::take(&mut self.marcas_pendientes) {
            contenido.push(EnLinea::Pagina(n));
        }
        unir(contenido, &linea.tramos, ca, capitular, &mut |t| llamada(t, linea.tam));
    }
}

/// Añade los tramos de una línea a un párrafo: une la palabra partida con guion (y la ela geminada catalana)
/// o pone un espacio, y convierte en llamada a nota los tramos que lo sean.
fn unir(
    contenido: &mut Vec<EnLinea>,
    tramos: &[Tramo],
    ca: bool,
    prefijo: Option<String>,
    llamada: &mut dyn FnMut(&Tramo) -> Option<usize>,
) {
    let mut primera = true;
    for t in tramos {
        if let Some(id) = llamada(t) {
            contenido.push(EnLinea::Nota(id));
            primera = false;
            continue;
        }
        let mut texto = t.texto.clone();
        if primera {
            if let Some(p) = &prefijo {
                texto = format!("{p}{texto}");
            }
            // ¿Con qué acaba lo anterior? (las marcas de página no cuentan)
            let ultimo = contenido.iter().rposition(|e| !matches!(e, EnLinea::Pagina(_)));
            match ultimo.map(|i| &mut contenido[i]) {
                Some(EnLinea::Texto { texto: prev, .. }) => {
                    let empieza_minuscula = texto.chars().next().is_some_and(char::is_lowercase);
                    let antes = prev.chars().rev().nth(1);
                    if prev.ends_with('-') && antes.is_some_and(char::is_alphabetic) && empieza_minuscula {
                        prev.pop();
                        // Catalán: «col-» + «lecció» es «col·lecció» (la ela geminada nunca se parte de otra forma)
                        if ca && prev.ends_with('l') && texto.starts_with('l') {
                            prev.push('·');
                        }
                    } else if !prev.ends_with(' ') && !texto.starts_with(' ') {
                        prev.push(' ');
                    }
                }
                Some(EnLinea::Nota(_)) if !texto.starts_with([' ', ',', '.', ';', ':', ')', '»', '”', '!', '?']) => {
                    texto.insert(0, ' ')
                }
                _ => {}
            }
            primera = false;
        }
        match contenido.last_mut() {
            Some(EnLinea::Texto { texto: p, cursiva, negrita }) if *cursiva == t.cursiva && *negrita == t.negrita => {
                p.push_str(&texto)
            }
            _ => contenido.push(EnLinea::Texto { texto, cursiva: t.cursiva, negrita: t.negrita }),
        }
    }
}

/// Marca de nota al pie: `3`, `12`, `*`, `**`, `†`.
fn es_marca(t: &str) -> bool {
    let t = t.trim();
    let n = t.chars().count();
    (1..=3).contains(&n) && (t.chars().all(|c| c.is_ascii_digit()) || t.chars().all(|c| "*†‡§".contains(c)))
}

/// Cómo empieza una línea de la zona de notas.
enum InicioNota {
    /// Línea con solo la marca, diminuta: la nota empieza en la línea siguiente.
    SoloMarca(String),
    /// Nota nueva: marca y el resto de la línea.
    Nueva(String, Vec<Tramo>),
    /// Sigue la nota anterior.
    Sigue,
}

fn inicio_nota(l: &Linea, cuerpo: f32) -> InicioNota {
    let texto = l.texto();
    if l.tam < cuerpo * 0.75 && es_marca(&texto) {
        return InicioNota::SoloMarca(texto.trim().to_string());
    }
    if let Some(primero) = l.tramos.first() {
        // Marca volada, más pequeña que el texto de la nota
        if l.tramos.len() > 1 && primero.tam < l.tam * 0.85 && es_marca(&primero.texto) {
            let mut tramos = l.tramos[1..].to_vec();
            tramos[0].texto = tramos[0].texto.trim_start_matches(['.', ')', ' ']).to_string();
            if tramos[0].texto.is_empty() {
                tramos.remove(0);
            }
            return InicioNota::Nueva(primero.texto.trim().to_string(), tramos);
        }
        // «3 Es decir…», «3. Es decir…», «* Nota…»
        let marca: String = primero.texto.chars().take_while(|c| c.is_ascii_digit() || "*†‡§".contains(*c)).collect();
        let resto = &primero.texto[marca.len()..];
        if es_marca(&marca) && (resto.starts_with([' ', '.', ')']) || resto.is_empty() && l.tramos.len() > 1) {
            let mut tramos = l.tramos.clone();
            tramos[0].texto = resto.trim_start_matches(['.', ')']).trim_start().to_string();
            if tramos[0].texto.is_empty() {
                tramos.remove(0);
            }
            return InicioNota::Nueva(marca, tramos);
        }
    }
    InicioNota::Sigue
}

/// Busca la zona de notas al pie al final de la página: líneas de letra más pequeña que el cuerpo, abajo, que
/// empiezan por una marca que también aparece volada en el texto (o que siguen una nota de la página anterior).
/// Devuelve dónde empieza (`lineas.len()` si no hay).
fn zona_notas(lineas: &[&Linea], m: &Medidas, alto: f32, hay_nota_previa: bool) -> usize {
    let n = lineas.len();
    let mut k = n;
    while k > 0 && lineas[k - 1].tam < m.cuerpo * 0.88 {
        k -= 1;
    }
    if k == n || k == 0 || lineas[k].y < alto * 0.45 {
        return n;
    }
    // Marcas voladas en el texto de la página
    let llamadas: Vec<String> = lineas[..k]
        .iter()
        .flat_map(|l| l.tramos.iter().filter(|t| t.tam < l.tam * 0.8 && es_marca(&t.texto)).map(|t| t.texto.trim().to_string()))
        .collect();
    let primera = (k..n).find(|&i| match inicio_nota(lineas[i], m.cuerpo) {
        InicioNota::SoloMarca(mk) | InicioNota::Nueva(mk, _) => llamadas.contains(&mk),
        InicioNota::Sigue => false,
    });
    let separada = lineas[k].y - lineas[k - 1].y > m.interlineado * 1.2;
    match primera {
        Some(i) if i == k => k,
        Some(i) => if hay_nota_previa && separada { k } else { i },
        None => if hay_nota_previa && separada && !llamadas.is_empty() { k } else { n },
    }
}

pub fn maquetar(doc: &Documento, idioma: Idioma, op: OpcionesMaqueta) -> Resultado {
    let m = medidas(doc);
    let quitar = if op.quitar_cabeceras {
        cabeceras_y_pies(doc)
    } else {
        doc.paginas.iter().map(|p| vec![false; p.lineas.len()]).collect()
    };
    let nivel_de = |tam: f32| -> Option<u8> {
        if tam < m.cuerpo * 1.15 {
            return None;
        }
        let i = m.titulos.iter().position(|t| (tam - t).abs() < m.cuerpo * 0.08 || tam >= *t)?;
        Some(i as u8 + 1)
    };
    let nivel_minimo_de_titulo = if m.titulos.is_empty() { 1 } else { (m.titulos.len() as u8 + 1).min(3) };

    let mut c = Constructor {
        bloques: Vec::new(),
        parrafo: None,
        parrafo_centrado: false,
        parrafo_pagina: 1,
        pendientes: Vec::new(),
        marcas_pendientes: Vec::new(),
        capitular: None,
        idioma_ca: idioma == Idioma::Catalan,
        anclas: 0,
        notas: Vec::new(),
        _v: std::marker::PhantomData,
    };
    let mut imagenes = Vec::new();
    let mut muestra = String::new();
    let mut margenes_previos = Margenes { izq: 0.0, der: 0.0 };
    let mut prev: Option<(usize, f32, f32, String, bool)> = None; // (página, y, x1, texto, era_título)
    let mut tam_prev = m.cuerpo;
    let mut ultima_nota: Option<(usize, usize)> = None; // (página, id)

    for (ip, p) in doc.paginas.iter().enumerate() {
        let n = p.numero;
        // Marca de página: dentro del párrafo abierto o, si no hay, entre bloques
        c.marcas_pendientes.push(n);
        if c.parrafo.is_none() {
            c.soltar_marcas(n);
        }
        let mg = margenes_pagina(&p.lineas, m.cuerpo, p.ancho).unwrap_or(if margenes_previos.der > 0.0 {
            margenes_previos
        } else {
            Margenes { izq: p.ancho * 0.1, der: p.ancho * 0.9 }
        });
        margenes_previos = mg;

        let mut imagenes_pag = p.imagenes.iter().peekable();
        let lineas: Vec<&Linea> = p.lineas.iter().enumerate().filter(|(i, _)| !quitar[ip][*i]).map(|(_, l)| l).collect();

        // Notas al pie de esta página (y continuación de la de la página anterior)
        let sigue_previa = ultima_nota.is_some_and(|(pag, _)| pag + 1 == n);
        let inicio_notas = zona_notas(&lineas, &m, p.alto, sigue_previa);
        let mut de_pagina: Vec<(String, usize)> = Vec::new(); // (marca, id)
        let mut solo_marca: Option<String> = None;
        let ca = c.idioma_ca;
        for l in &lineas[inicio_notas..] {
            let nueva = match (solo_marca.take(), inicio_nota(l, m.cuerpo)) {
                (_, InicioNota::SoloMarca(mk)) => {
                    solo_marca = Some(mk);
                    continue;
                }
                (Some(mk), _) => Some((mk, l.tramos.clone())),
                (None, InicioNota::Nueva(mk, tramos)) => Some((mk, tramos)),
                (None, InicioNota::Sigue) => None,
            };
            match (nueva, ultima_nota) {
                (Some((marca, mut tramos)), _) => {
                    // Sin el punto o paréntesis que suele seguir a la marca («1. Texto», «1) Texto»)
                    if let Some(t) = tramos.first_mut() {
                        t.texto = t.texto.trim_start_matches(['.', ')', ' ']).to_string();
                    }
                    let id = c.notas.len();
                    let mut contenido = Vec::new();
                    unir(&mut contenido, &tramos, ca, None, &mut |_| None);
                    c.notas.push(Nota { marca: marca.clone(), contenido });
                    de_pagina.push((marca, id));
                    ultima_nota = Some((n, id));
                }
                (None, Some((_, id))) => {
                    unir(&mut c.notas[id].contenido, &l.tramos, ca, None, &mut |_| None);
                    ultima_nota = Some((n, id));
                }
                (None, None) => {}
            }
        }
        let lineas: Vec<&Linea> = lineas[..inicio_notas].to_vec();
        let mut usadas: Vec<usize> = Vec::new();
        for (il, l) in lineas.iter().enumerate() {
            // Imágenes que quedan por encima de esta línea
            while let Some(img) = imagenes_pag.next_if(|im| im.y < l.y - l.tam) {
                imagenes.push(img.imagen.clone());
                c.bloque_tras_parrafo(n, Bloque::Imagen { id: img.imagen.id });
            }
            let texto = l.texto();
            let largo = texto.chars().count();
            let hueco_antes = match &prev {
                Some((pp, py, ..)) if *pp == n => l.y - py,
                _ => f32::INFINITY,
            };
            let siguiente = lineas.get(il + 1);
            let hueco_despues = siguiente.map(|s| s.y - l.y).unwrap_or(f32::INFINITY);
            let ancho_texto = (mg.der - mg.izq).max(1.0);
            let sangria = l.x0 - mg.izq;
            let centrado = sangria > m.cuerpo * 2.5 && (sangria - (mg.der - l.x1)).abs() < m.cuerpo * 2.0;

            // Letra capitular: una o dos letras enormes al principio de un párrafo
            if largo <= 2 && l.tam > m.cuerpo * 1.8 && texto.chars().all(char::is_alphabetic) && siguiente.is_some() {
                c.capitular = Some(texto.trim().to_string());
                continue;
            }

            // ¿Título?
            let corto = largo <= 140 && (l.x1 - l.x0) < ancho_texto * 0.9 || largo <= 60;
            let aislado = hueco_antes > m.interlineado * 1.4 && hueco_despues > m.interlineado * 1.4;
            let nivel = nivel_de(l.tam).filter(|_| corto).or_else(|| {
                let palabra = empieza_por_palabra_de_capitulo(&texto) && largo <= 80;
                let numero = es_numero_suelto(&texto) || es_encabezado_numerado(&texto);
                let negrita_sola = l.toda_negrita() && largo <= 80 && aislado && !texto.ends_with(['.', ',', ';']);
                ((palabra && (aislado || centrado || l.toda_negrita())) || (numero && aislado) || negrita_sola)
                    .then_some(nivel_minimo_de_titulo)
            });
            if let Some(nivel) = nivel {
                let unir = matches!(&prev, Some((pp, py, _, _, true)) if *pp == n && l.y - py < l.tam * 3.0);
                c.titulo(n, nivel, texto.clone(), unir);
                prev = Some((n, l.y, l.x1, texto, true));
                continue;
            }

            if es_separador(&texto) && (centrado || largo <= 5) {
                c.cerrar_parrafo();
                c.soltar_marcas(n);
                c.bloques.push((n, Bloque::Separador));
                prev = Some((n, l.y, l.x1, texto, false));
                continue;
            }

            // Texto normal: ¿sigue el párrafo o empieza otro?
            let nuevo = match &prev {
                None => true,
                Some((_, _, _, _, true)) => true,
                Some((pp, _py, px1, ptexto, false)) => {
                    let misma = *pp == n;
                    let hueco = misma && hueco_antes > m.interlineado * 1.6;
                    let con_sangria = sangria > m.cuerpo * 0.8 && sangria < ancho_texto * 0.3 && !centrado;
                    let anterior_corta = *px1 < mg.der - m.cuerpo * 2.5 && ptexto.trim_end().ends_with(FIN_DE_FRASE);
                    // Un cambio de tamaño de letra (p. ej. notas al pie) también abre párrafo
                    let otro_tam = (l.tam - tam_prev).abs() > m.cuerpo * 0.12;
                    hueco || con_sangria || anterior_corta || otro_tam || centrado != c.parrafo_centrado
                }
            };
            if muestra.len() < 6000 && (l.tam - m.cuerpo).abs() < 0.6 && n > doc.paginas.len() / 10 {
                muestra.push_str(&texto);
                muestra.push(' ');
            }
            c.linea(n, l, nuevo, centrado, &mut |t, tam_linea| {
                if t.tam >= tam_linea * 0.8 || !es_marca(&t.texto) {
                    return None;
                }
                let id = de_pagina.iter().find(|(mk, _)| mk == t.texto.trim())?.1;
                usadas.push(id);
                Some(id)
            });
            tam_prev = l.tam;
            prev = Some((n, l.y, l.x1, texto, false));
        }
        // Notas sin llamada en el texto: como párrafo aparte, para no perder nada
        for (marca, id) in &de_pagina {
            if !usadas.contains(id) {
                let mut contenido = vec![EnLinea::Texto { texto: format!("{marca} "), cursiva: false, negrita: false }];
                contenido.extend(c.notas[*id].contenido.iter().cloned());
                c.bloque_tras_parrafo(n, Bloque::Parrafo { contenido, centrado: false });
            }
        }
        // Imágenes por debajo de la última línea
        for img in imagenes_pag {
            imagenes.push(img.imagen.clone());
            c.bloque_tras_parrafo(n, Bloque::Imagen { id: img.imagen.id });
        }
    }
    c.cerrar_parrafo();
    c.soltar_marcas(doc.paginas.len());

    let notas = std::mem::take(&mut c.notas);
    let (capitulos, indice) = capitulos(c.bloques, &doc.marcadores, idioma, doc.paginas.len());
    Resultado { capitulos, indice, imagenes, notas, muestra }
}

/// Corta los bloques en capítulos y arma el índice: con los marcadores del PDF si los hay; si no, con los
/// títulos detectados; si tampoco, en tramos de páginas.
fn capitulos(
    bloques: Vec<(usize, Bloque)>,
    marcadores: &[Marcador],
    idioma: Idioma,
    total_paginas: usize,
) -> (Vec<Capitulo>, Vec<EntradaIndice>) {
    let tx = textos(idioma);
    // Bloque donde empieza cada página
    let mut inicio_pagina: HashMap<usize, usize> = HashMap::new();
    for (i, (p, _)) in bloques.iter().enumerate() {
        inicio_pagina.entry(*p).or_insert(i);
    }
    let bloque_de_pagina = |pag: usize| -> usize {
        (pag..=total_paginas).find_map(|p| inicio_pagina.get(&p).copied()).unwrap_or(bloques.len())
    };

    // (bloque donde empieza, título, nivel, ancla opcional)
    let mut cortes: Vec<(usize, String, u8)> = Vec::new();
    let mut entradas: Vec<(usize, String, u8, Option<String>)> = Vec::new();

    let marcadores: Vec<&Marcador> = marcadores.iter().filter(|m| m.pagina < total_paginas).collect();
    if marcadores.len() >= 2 {
        // Nivel por el que se corta: el más alto con al menos dos marcadores
        let sup = (0..=3u8).find(|n| marcadores.iter().filter(|m| m.nivel == *n).count() >= 2).unwrap_or(0);
        let niveles: Vec<u8> = marcadores.iter().map(|m| m.nivel).collect();
        let nivel_corte = nivel_de_corte(&niveles, sup, total_paginas);
        for mk in &marcadores {
            let pag = mk.pagina + 1;
            // Si en esa página hay un título que se parece, el enlace va a él
            let desde = bloque_de_pagina(pag);
            let titulo_en_pagina = bloques[desde..].iter().enumerate().take_while(|(_, (p, _))| *p == pag).find_map(
                |(i, (_, b))| match b {
                    Bloque::Titulo { texto, ancla, .. } if parecidos(texto, &mk.titulo) => Some((desde + i, ancla.clone())),
                    _ => None,
                },
            );
            let (bloque, ancla) = match titulo_en_pagina {
                Some((i, a)) => (i, Some(a)),
                None => (desde, Some(format!("pag{pag}"))),
            };
            if mk.nivel >= sup && mk.nivel <= nivel_corte {
                cortes.push((bloque, mk.titulo.clone(), mk.nivel));
            }
            if mk.nivel <= (nivel_corte + 1).max(sup + 2) {
                entradas.push((bloque, mk.titulo.clone(), mk.nivel.saturating_sub(sup) + 1, ancla));
            }
        }
    } else {
        let titulos: Vec<(usize, u8, String, String)> = bloques
            .iter()
            .enumerate()
            .filter_map(|(i, (_, b))| match b {
                Bloque::Titulo { nivel, texto, ancla } => Some((i, *nivel, texto.clone(), ancla.clone())),
                _ => None,
            })
            .collect();
        let nivel_sup = (1..=3u8).find(|n| titulos.iter().filter(|t| t.1 == *n).count() >= 2);
        let niveles: Vec<u8> = titulos.iter().map(|t| t.1).collect();
        let nivel_corte = nivel_sup.map(|sup| (sup, nivel_de_corte(&niveles, sup, total_paginas)));
        if let Some((sup, nc)) = nivel_corte {
            for (i, nivel, texto, ancla) in &titulos {
                if *nivel >= sup && *nivel <= nc {
                    cortes.push((*i, texto.clone(), *nivel));
                }
                if *nivel >= sup && *nivel <= nc + 1 {
                    entradas.push((*i, recortar(texto), nivel - sup + 1, Some(ancla.clone())));
                }
            }
        } else {
            // Sin estructura: tramos de 20 páginas
            let mut pag = 1;
            while pag <= total_paginas {
                let fin = (pag + 19).min(total_paginas);
                let t = format!("{} {pag}–{fin}", tx.paginas);
                let b = bloque_de_pagina(pag);
                cortes.push((b, t.clone(), 0));
                entradas.push((b, t, 1, None));
                pag += 20;
            }
        }
    }

    cortes.sort_by_key(|c| c.0);
    cortes.dedup_by_key(|c| c.0);
    let mut resto: Vec<Bloque> = bloques.into_iter().map(|(_, b)| b).collect();
    let mut capitulos: Vec<Capitulo> = Vec::new();
    // Lo que va antes del primer capítulo
    let primero = cortes.first().map(|c| c.0).unwrap_or(resto.len());
    if primero > 0 {
        let cola = resto.split_off(primero.min(resto.len()));
        capitulos.push(Capitulo { titulo: None, bloques: resto });
        resto = cola;
    }
    for (k, (inicio, titulo, _)) in cortes.iter().enumerate() {
        let largo = cortes.get(k + 1).map(|c| c.0 - inicio).unwrap_or(usize::MAX).min(resto.len());
        let cola = resto.split_off(largo);
        capitulos.push(Capitulo { titulo: Some(recortar(titulo)), bloques: resto });
        resto = cola;
    }
    if capitulos.is_empty() {
        capitulos.push(Capitulo { titulo: Some(tx.inicio.to_string()), bloques: resto });
    }
    // Un capítulo previo vacío (solo marcas de página) se une al siguiente
    if capitulos.len() > 1
        && capitulos[0].titulo.is_none()
        && capitulos[0].bloques.iter().all(|b| matches!(b, Bloque::MarcaPagina(_)))
    {
        let previo = capitulos.remove(0);
        let mut b = previo.bloques;
        b.append(&mut capitulos[0].bloques);
        capitulos[0].bloques = b;
    }

    // Entradas del índice: a qué capítulo cae cada bloque
    let base = if capitulos.first().is_some_and(|c| c.titulo.is_none()) { 1 } else { 0 };
    let cap_de_bloque = |b: usize| -> usize {
        let k = cortes.iter().rposition(|c| c.0 <= b);
        match k {
            Some(k) => (k + base).min(capitulos.len() - 1),
            None => 0,
        }
    };
    let mut indice: Vec<EntradaIndice> = entradas
        .into_iter()
        .map(|(b, titulo, nivel, ancla)| EntradaIndice { titulo: recortar(&titulo), nivel: nivel.clamp(1, 3), capitulo: cap_de_bloque(b), ancla })
        .collect();
    // El índice debe empezar en nivel 1 y no saltar niveles
    let mut anterior = 0u8;
    for e in &mut indice {
        e.nivel = e.nivel.min(anterior + 1).max(1);
        anterior = e.nivel;
    }
    (capitulos, indice)
}

/// Nivel por el que se corta el libro en archivos (cada corte empieza en página nueva): el superior, o el
/// siguiente si lo subdivide en capítulos de verdad (partes → capítulos): al menos el doble de entradas y una
/// media de dos páginas o más por entrada.
fn nivel_de_corte(niveles: &[u8], sup: u8, total_paginas: usize) -> u8 {
    let cuenta = |n: u8| niveles.iter().filter(|v| **v == n).count();
    let (n_sup, n_sig) = (cuenta(sup), cuenta(sup + 1));
    if n_sig >= 2 * n_sup.max(1) && total_paginas as f32 / n_sig as f32 >= 2.0 { sup + 1 } else { sup }
}

fn recortar(t: &str) -> String {
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() > 120 { format!("{}…", t.chars().take(117).collect::<String>()) } else { t }
}

fn parecidos(a: &str, b: &str) -> bool {
    let norm = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    let (a, b) = (norm(a), norm(b));
    !a.is_empty() && !b.is_empty() && (a.contains(&b) || b.contains(&a))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeros_de_pagina() {
        assert!(es_numero_de_pagina("37"));
        assert!(es_numero_de_pagina("— 12 —"));
        assert!(es_numero_de_pagina("xiv"));
        assert!(!es_numero_de_pagina("Capítulo 1"));
    }

    #[test]
    fn palabras_de_capitulo() {
        assert!(empieza_por_palabra_de_capitulo("CAPÍTULO 3"));
        assert!(empieza_por_palabra_de_capitulo("Capítol primer"));
        assert!(empieza_por_palabra_de_capitulo("Chapter One"));
        assert!(!empieza_por_palabra_de_capitulo("Partidos de fútbol"));
    }

    #[test]
    fn encabezados_numerados() {
        assert!(es_encabezado_numerado("I - Enero de 1976"));
        assert!(es_encabezado_numerado("3. El viaje"));
        assert!(es_encabezado_numerado("XII: La vuelta"));
        assert!(!es_encabezado_numerado("1. Una toalla."));
        assert!(!es_encabezado_numerado("1976 fue un año"));
        assert!(!es_encabezado_numerado("Iba por la calle - dijo"));
    }

    #[test]
    fn partes_y_capitulos() {
        assert!(es_parte("I - Enero de 1976"));
        assert!(es_parte("PARTE SEGUNDA"));
        assert!(es_parte("Llibre II"));
        assert!(!es_parte("Partidos"));
        assert!(es_capitulo("1"));
        assert!(es_capitulo("Capítol 3"));
        assert!(!es_capitulo("Capitalismo"));
    }

    #[test]
    fn separadores() {
        assert!(es_separador("* * *"));
        assert!(es_separador("⁂"));
        assert!(!es_separador("Fin"));
    }
}
