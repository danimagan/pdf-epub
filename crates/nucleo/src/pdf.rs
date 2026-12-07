//! Lectura del PDF con PDFium: líneas de texto con su estilo y posición, imágenes, marcadores y metadatos.
//!
//! Las coordenadas se pasan a «desde arriba» (y = 0 arriba de la página), que es como se lee.

use crate::Error;
use crate::libro::Imagen;
use image::{DynamicImage, GenericImageView, ImageFormat};
use pdfium_render::prelude::*;
use std::io::Cursor;
use std::path::{Path, PathBuf};

/// Trozo de una línea con el mismo estilo.
#[derive(Debug, Clone)]
pub struct Tramo {
    pub texto: String,
    pub tam: f32,
    pub negrita: bool,
    pub cursiva: bool,
}

#[derive(Debug, Clone)]
pub struct Linea {
    pub tramos: Vec<Tramo>,
    pub x0: f32,
    pub x1: f32,
    /// Línea base, medida desde arriba de la página.
    pub y: f32,
    /// Tamaño de letra más usado en la línea.
    pub tam: f32,
    /// Mayor hueco entre dos letras seguidas (en puntos): grande en las filas de una tabla.
    pub hueco_max: f32,
}

impl Linea {
    pub fn texto(&self) -> String {
        self.tramos.iter().map(|t| t.texto.as_str()).collect()
    }
    pub fn toda_negrita(&self) -> bool {
        self.tramos.iter().filter(|t| !t.texto.trim().is_empty()).all(|t| t.negrita)
    }
}

#[derive(Debug, Clone)]
pub struct ImagenEnPagina {
    pub x: f32,
    /// Borde superior, desde arriba de la página.
    pub y: f32,
    pub alto: f32,
    pub ancho: f32,
    pub imagen: Imagen,
}

#[derive(Debug, Clone)]
pub struct Pagina {
    /// 1, 2, 3…
    pub numero: usize,
    pub ancho: f32,
    pub alto: f32,
    pub lineas: Vec<Linea>,
    pub imagenes: Vec<ImagenEnPagina>,
}

/// Zona de la página con dibujo vectorial (gráfico, esquema, tabla con bordes). Coordenadas desde arriba.
#[derive(Debug, Clone, Copy)]
pub struct Region {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    /// Trazados que contiene.
    pub trazados: usize,
}

impl Region {
    fn ancho(&self) -> f32 {
        self.x1 - self.x0
    }
    fn alto(&self) -> f32 {
        self.y1 - self.y0
    }
    fn contiene(&self, x: f32, y: f32) -> bool {
        x >= self.x0 && x <= self.x1 && y >= self.y0 && y <= self.y1
    }
    fn toca(&self, o: &Region, holgura: f32) -> bool {
        self.x0 - holgura <= o.x1 && o.x0 - holgura <= self.x1 && self.y0 - holgura <= o.y1 && o.y0 - holgura <= self.y1
    }
}

/// Agrupa los trazados vectoriales de la página en regiones (las que se tocan, juntas).
fn regiones_vectoriales(pagina: &PdfPage, ancho_pag: f32, alto_pag: f32) -> Vec<Region> {
    let mut cajas: Vec<Region> = Vec::new();
    let mut anadir = |objeto: &PdfPageObject| {
        if !matches!(objeto.object_type(), PdfPageObjectType::Path | PdfPageObjectType::Shading) {
            return;
        }
        // Trazados invisibles (sin trazo ni relleno, o en blanco sobre blanco): no dibujan nada
        if let Some(t) = objeto.as_path_object() {
            let casi_blanco = |c: PdfColor| c.alpha() < 10 || (c.red() > 245 && c.green() > 245 && c.blue() > 245);
            let traza = t.is_stroked().unwrap_or(true) && objeto.stroke_color().map(|c| !casi_blanco(c)).unwrap_or(true);
            let rellena = !matches!(t.fill_mode(), Ok(PdfPathFillMode::None))
                && objeto.fill_color().map(|c| !casi_blanco(c)).unwrap_or(true);
            if !traza && !rellena {
                return;
            }
        }
        let Ok(c) = objeto.bounds() else { return };
        let c = c.to_rect();
        let r = Region {
            x0: c.left().value,
            x1: c.right().value,
            y0: alto_pag - c.top().value,
            y1: alto_pag - c.bottom().value,
            trazados: 1,
        };
        // Puntos sueltos y fondos de página enteros: fuera
        if (r.ancho() < 1.0 && r.alto() < 1.0) || (r.ancho() > ancho_pag * 0.9 && r.alto() > alto_pag * 0.9) {
            return;
        }
        cajas.push(r);
    };
    for objeto in pagina.objects().iter() {
        if let Some(forma) = objeto.as_x_object_form_object() {
            for o in forma.iter() {
                anadir(&o);
            }
        } else {
            anadir(&objeto);
        }
    }
    if cajas.len() < 6 {
        return Vec::new();
    }
    // Unir las que se tocan (con 3 pt de holgura) hasta que no cambie nada
    let mut regiones: Vec<Region> = Vec::new();
    for c in cajas {
        let mut actual = c;
        while let Some(i) = regiones.iter().position(|r| r.toca(&actual, 3.0)) {
            let r = regiones.swap_remove(i);
            actual = Region {
                x0: actual.x0.min(r.x0),
                y0: actual.y0.min(r.y0),
                x1: actual.x1.max(r.x1),
                y1: actual.y1.max(r.y1),
                trazados: actual.trazados + r.trazados,
            };
        }
        regiones.push(actual);
    }
    let area_pag = ancho_pag * alto_pag;
    regiones.retain(|r| {
        let area = r.ancho() * r.alto();
        r.trazados >= 6 && r.ancho() >= 40.0 && r.alto() >= 25.0 && area >= area_pag * 0.015
    });
    regiones.sort_by(|a, b| a.y0.total_cmp(&b.y0));
    regiones
}

/// Renderiza las regiones de dibujo de una página como imágenes y quita de la página el texto y las imágenes
/// que quedan dentro (ya salen en el dibujo; el texto pasa a ser el texto alternativo).
fn dibujos_como_imagen(
    pagina_pdf: &PdfPage,
    pagina: &mut Pagina,
    regiones: &[Region],
    op: OpcionesImagen,
    siguiente_id: &mut usize,
) {
    // Fuera las regiones que en realidad son texto corrido con adornos (recuadros, puntos guía, subrayados):
    // tienen varias líneas de prosa, anchas y llenas. Las filas de una tabla son anchas pero con huecos.
    let regiones: Vec<Region> = regiones
        .iter()
        .filter(|r| {
            let prosa = pagina
                .lineas
                .iter()
                .filter(|l| {
                    let ancho = l.x1 - l.x0;
                    let caracteres = l.texto().chars().count() as f32;
                    let lleno = caracteres / (ancho / (l.tam * 0.5)).max(1.0);
                    r.contiene((l.x0 + l.x1) / 2.0, l.y - l.tam * 0.3)
                        && ancho > r.ancho() * 0.6
                        && lleno > 0.75
                        && l.hueco_max < l.tam * 1.5
                })
                .count();
            if std::env::var_os("PDF_EPUB_DEPURAR").is_some() {
                eprintln!(
                    "pág. {} región ({:.0},{:.0})-({:.0},{:.0}) trazados {} líneas de prosa {}",
                    pagina.numero, r.x0, r.y0, r.x1, r.y1, r.trazados, prosa
                );
            }
            prosa < 4
        })
        .copied()
        .collect();
    if regiones.is_empty() {
        return;
    }
    let lado = if op.lado_max == 0 { 1600.0 } else { op.lado_max as f32 };
    let mayor = regiones.iter().map(|r| r.ancho().max(r.alto())).fold(1.0, f32::max);
    let escala = (lado / mayor).clamp(1.0, 4.0);
    let Ok(mapa) = pagina_pdf.render_with_config(&PdfRenderConfig::new().scale_page_by_factor(escala)) else { return };
    let Ok(lienzo) = mapa.as_image() else { return };
    let (w, h) = lienzo.dimensions();
    for r in &regiones {
        let margen = 4.0;
        let px = |v: f32, max: u32| ((v * escala).round().max(0.0) as u32).min(max);
        let (x0, y0) = (px(r.x0 - margen, w), px(r.y0 - margen, h));
        let (x1, y1) = (px(r.x1 + margen, w), px(r.y1 + margen, h));
        if x1 <= x0 + 8 || y1 <= y0 + 8 {
            continue;
        }
        let recorte = lienzo.crop_imm(x0, y0, x1 - x0, y1 - y0);
        // Texto de dentro: fuera del flujo, al texto alternativo
        let mut alt = String::new();
        pagina.lineas.retain(|l| {
            let dentro = r.contiene((l.x0 + l.x1) / 2.0, l.y - l.tam * 0.3);
            if dentro && alt.chars().count() < 300 {
                if !alt.is_empty() {
                    alt.push(' ');
                }
                alt.push_str(&l.texto());
            }
            !dentro
        });
        pagina.imagenes.retain(|i| !r.contiene(i.x + i.ancho / 2.0, i.y + i.alto / 2.0));
        let Some(mut imagen) = codificar(recorte, op, *siguiente_id, pagina.numero) else { continue };
        *siguiente_id += 1;
        imagen.alt = (!alt.is_empty()).then(|| alt.chars().take(300).collect());
        pagina.imagenes.push(ImagenEnPagina { x: r.x0, y: r.y0, alto: r.alto(), ancho: r.ancho(), imagen });
    }
    pagina.imagenes.sort_by(|a, b| a.y.total_cmp(&b.y));
}

#[derive(Debug, Clone)]
pub struct Marcador {
    pub titulo: String,
    /// 0 = primer nivel.
    pub nivel: u8,
    /// Índice de página (0, 1, 2…).
    pub pagina: usize,
}

#[derive(Debug)]
pub struct Documento {
    pub titulo: Option<String>,
    pub autor: Option<String>,
    pub paginas: Vec<Pagina>,
    pub marcadores: Vec<Marcador>,
    pub portada: Option<Imagen>,
}

/// Opciones de lectura que afectan a las imágenes.
#[derive(Debug, Clone, Copy)]
pub struct OpcionesImagen {
    pub incluir: bool,
    /// Lado mayor máximo en píxeles (0 = sin límite).
    pub lado_max: u32,
    pub calidad_jpeg: u8,
    pub portada: bool,
}

/// Carga PDFium buscando la biblioteca en este orden: la carpeta indicada, la variable `PDF_EPUB_PDFIUM`,
/// la carpeta del ejecutable (y su `lib/`), y por último la del sistema.
pub fn cargar_pdfium(carpeta: Option<&Path>) -> Result<Pdfium, Error> {
    let mut candidatas: Vec<PathBuf> = Vec::new();
    if let Some(c) = carpeta {
        candidatas.push(c.to_path_buf());
    }
    if let Some(c) = std::env::var_os("PDF_EPUB_PDFIUM") {
        candidatas.push(PathBuf::from(c));
    }
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)) {
        candidatas.push(dir.join("lib"));
        candidatas.push(dir);
    }
    for c in &candidatas {
        let ruta = Pdfium::pdfium_platform_library_name_at_path(c);
        if ruta.is_file()
            && let Ok(b) = Pdfium::bind_to_library(&ruta)
        {
            return Ok(Pdfium::new(b));
        }
    }
    Pdfium::bind_to_system_library()
        .map(Pdfium::new)
        .map_err(|_| Error::SinPdfium)
}

pub fn leer(
    pdfium: &Pdfium,
    ruta: &Path,
    img: OpcionesImagen,
    mut progreso: impl FnMut(usize, usize),
    cancelado: &dyn Fn() -> bool,
) -> Result<Documento, Error> {
    let doc = pdfium.load_pdf_from_file(ruta, None).map_err(|e| match e {
        PdfiumError::PdfiumLibraryInternalError(PdfiumInternalError::PasswordError) => Error::Protegido,
        _ => Error::PdfDanado(format!("{e:?}")),
    })?;

    let meta = doc.metadata();
    let valor = |t| meta.get(t).map(|v| v.value().trim().to_string()).filter(|v| !v.is_empty());
    let titulo = valor(PdfDocumentMetadataTagType::Title);
    let autor = valor(PdfDocumentMetadataTagType::Author);

    let marcadores = leer_marcadores(&doc);

    let paginas_pdf = doc.pages();
    let total = paginas_pdf.len() as usize;
    let mut paginas = Vec::with_capacity(total);
    let mut siguiente_id = 1;
    let mut regiones: Vec<Vec<Region>> = Vec::with_capacity(total);
    for (i, pagina) in paginas_pdf.iter().enumerate() {
        if cancelado() {
            return Err(Error::Cancelado);
        }
        progreso(i + 1, total);
        let ancho = pagina.width().value;
        let alto = pagina.height().value;
        let lineas = leer_lineas(&pagina, alto)?;
        let imagenes = if img.incluir {
            leer_imagenes(&doc, &pagina, i + 1, alto, img, &mut siguiente_id)
        } else {
            Vec::new()
        };
        regiones.push(if img.incluir { regiones_vectoriales(&pagina, ancho, alto) } else { Vec::new() });
        paginas.push(Pagina { numero: i + 1, ancho, alto, lineas, imagenes });
    }

    // Dibujos vectoriales como imagen, salvo los que se repiten en muchas páginas (marcos, adornos)
    let firma = |r: &Region| ((r.x0 / 8.0) as i32, (r.y0 / 8.0) as i32, (r.x1 / 8.0) as i32, (r.y1 / 8.0) as i32);
    let mut veces: std::collections::HashMap<(i32, i32, i32, i32), usize> = std::collections::HashMap::new();
    for rs in &regiones {
        for r in rs {
            *veces.entry(firma(r)).or_default() += 1;
        }
    }
    let repetida = (total / 5).max(3);
    for (i, rs) in regiones.iter().enumerate() {
        let mut rs: Vec<Region> = rs.iter().filter(|r| veces[&firma(r)] < repetida).copied().collect();
        // Región casi de página entera: si la página apenas tiene texto, es un dibujo a toda página (mapa,
        // esquema) y va la página entera como imagen; si tiene texto, es un fondo o un marco y no cuenta
        let pag = &paginas[i];
        let area_pag = pag.ancho * pag.alto;
        if rs.iter().any(|r| r.ancho() * r.alto() > area_pag * 0.75) {
            let caracteres: usize = pag.lineas.iter().map(|l| l.texto().chars().count()).sum();
            if caracteres < 300 {
                rs = vec![Region { x0: 0.0, y0: 0.0, x1: pag.ancho, y1: pag.alto, trazados: 0 }];
            } else {
                rs.retain(|r| r.ancho() * r.alto() <= area_pag * 0.75);
            }
        }
        if rs.is_empty() {
            continue;
        }
        if cancelado() {
            return Err(Error::Cancelado);
        }
        if let Ok(p) = paginas_pdf.get(i as i32) {
            dibujos_como_imagen(&p, &mut paginas[i], &rs, img, &mut siguiente_id);
        }
    }

    let portada = if img.portada && total > 0 {
        renderizar_portada(&paginas_pdf.first().map_err(|e| Error::PdfDanado(format!("{e:?}")))?, img.calidad_jpeg)
    } else {
        None
    };

    Ok(Documento { titulo, autor, paginas, marcadores, portada })
}

fn leer_marcadores(doc: &PdfDocument) -> Vec<Marcador> {
    let mut v = Vec::new();
    for m in doc.bookmarks().iter() {
        let Some(titulo) = m.title().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()) else {
            continue;
        };
        let pagina = m
            .destination()
            .and_then(|d| d.page_index().ok())
            .or_else(|| {
                let accion = m.action()?;
                let local = accion.as_local_destination_action()?;
                local.destination().ok()?.page_index().ok()
            });
        let Some(pagina) = pagina else { continue };
        let mut nivel = 0u8;
        let mut p = m.parent();
        while let Some(padre) = p {
            nivel = nivel.saturating_add(1);
            p = padre.parent();
        }
        v.push(Marcador { titulo, nivel, pagina: pagina as usize });
    }
    v
}

fn es_negrita(c: &PdfPageTextChar) -> bool {
    if c.font_is_bold_reenforced() {
        return true;
    }
    if let Some(w) = c.font_weight() {
        if matches!(
            w,
            PdfFontWeight::Weight600 | PdfFontWeight::Weight700Bold | PdfFontWeight::Weight800 | PdfFontWeight::Weight900
        ) {
            return true;
        }
        if let PdfFontWeight::Custom(n) = w
            && n >= 600
        {
            return true;
        }
    }
    let n = c.font_name().to_lowercase();
    n.contains("bold") || n.contains("black") || n.contains("heavy") || n.contains("semibold") || n.contains("demi")
}

fn es_cursiva(c: &PdfPageTextChar) -> bool {
    if c.font_is_italic() {
        return true;
    }
    let n = c.font_name().to_lowercase();
    n.contains("italic") || n.contains("oblique") || n.contains("kursiv")
}

/// Agrupa los caracteres de la página en líneas, y cada línea en tramos del mismo estilo.
fn leer_lineas(pagina: &PdfPage, alto: f32) -> Result<Vec<Linea>, Error> {
    let texto = pagina.text().map_err(|e| Error::PdfDanado(format!("{e:?}")))?;
    let mut lineas: Vec<Linea> = Vec::new();
    let mut actual: Option<Linea> = None;
    let mut tamanos: Vec<f32> = Vec::new();

    let cerrar = |actual: &mut Option<Linea>, tamanos: &mut Vec<f32>, lineas: &mut Vec<Linea>| {
        if let Some(mut l) = actual.take()
            && l.tramos.iter().any(|t| !t.texto.trim().is_empty()) {
                tamanos.sort_by(f32::total_cmp);
                l.tam = tamanos.get(tamanos.len() / 2).copied().unwrap_or(l.tam);
                // Sin espacios sobrantes al principio y al final
                if let Some(t) = l.tramos.first_mut() {
                    t.texto = t.texto.trim_start().to_string();
                }
                if let Some(t) = l.tramos.last_mut() {
                    t.texto = t.texto.trim_end().to_string();
                }
                l.tramos.retain(|t| !t.texto.is_empty());
                lineas.push(l);
            }
        tamanos.clear();
    };

    for c in texto.chars().iter() {
        let Some(ch) = c.unicode_char() else { continue };
        if ch == '\r' || ch == '\n' {
            cerrar(&mut actual, &mut tamanos, &mut lineas);
            continue;
        }
        // Guion de corte de PDFium (fin de línea): se marca como guion normal
        let ch = match ch {
            '\u{2}' | '\u{AD}' => '-',
            '\u{0}'..='\u{1F}' => continue,
            '\u{FFFE}' | '\u{FFFF}' => continue,
            c => c,
        };
        let tam = c.scaled_font_size().value;
        let (x, y) = match c.origin() {
            Ok((x, y)) => (x.value, alto - y.value),
            Err(_) => continue,
        };
        let ancho_c = c.loose_bounds().map(|r| r.width().value).unwrap_or(tam * 0.5);

        // Salto de línea implícito: la línea base cambia mucho o el texto vuelve muy atrás
        if let Some(l) = &actual
            && !ch.is_whitespace()
            && ((y - l.y).abs() > l.tam.max(tam) * 0.6 || x < l.x1 - l.tam.max(tam) * 4.0)
        {
            cerrar(&mut actual, &mut tamanos, &mut lineas);
        }

        let negrita = !ch.is_whitespace() && es_negrita(&c);
        let cursiva = !ch.is_whitespace() && es_cursiva(&c);
        let l = actual.get_or_insert_with(|| Linea { tramos: Vec::new(), x0: x, x1: x, y, tam, hueco_max: 0.0 });
        if ch.is_whitespace() {
            // Los espacios heredan el estilo del tramo anterior
            if let Some(t) = l.tramos.last_mut()
                && !t.texto.ends_with(' ')
            {
                t.texto.push(' ');
            }
            continue;
        }
        tamanos.push(tam);
        l.x0 = l.x0.min(x);
        if !l.tramos.is_empty() {
            l.hueco_max = l.hueco_max.max(x - l.x1);
        }
        l.x1 = l.x1.max(x + ancho_c);
        match l.tramos.last_mut() {
            Some(t) if t.negrita == negrita && t.cursiva == cursiva && (t.tam - tam).abs() < 0.6 => t.texto.push(ch),
            _ => l.tramos.push(Tramo { texto: ch.to_string(), tam, negrita, cursiva }),
        }
    }
    cerrar(&mut actual, &mut tamanos, &mut lineas);
    Ok(lineas)
}

fn leer_imagenes(
    doc: &PdfDocument,
    pagina: &PdfPage,
    numero: usize,
    alto_pag: f32,
    op: OpcionesImagen,
    siguiente_id: &mut usize,
) -> Vec<ImagenEnPagina> {
    let mut v = Vec::new();
    for objeto in pagina.objects().iter() {
        let Some(img) = objeto.as_image_object() else { continue };
        let Ok(caja) = objeto.bounds() else { continue };
        let caja = caja.to_rect();
        let (ancho, alto) = (caja.width().value, caja.height().value);
        // Adornos y viñetas diminutas: fuera
        if ancho < 30.0 || alto < 30.0 {
            continue;
        }
        let Ok(dinamica) = img.get_processed_image(doc).or_else(|_| img.get_raw_image()) else { continue };
        let Some(imagen) = codificar(dinamica, op, *siguiente_id, numero) else { continue };
        *siguiente_id += 1;
        v.push(ImagenEnPagina { x: caja.left().value, y: alto_pag - caja.top().value, alto, ancho, imagen });
    }
    v.sort_by(|a, b| a.y.total_cmp(&b.y));
    v
}

/// Reescala y codifica: JPEG si es una foto opaca; PNG si tiene transparencia o pocos colores.
fn codificar(img: DynamicImage, op: OpcionesImagen, id: usize, pagina: usize) -> Option<Imagen> {
    let (w, h) = img.dimensions();
    if w < 8 || h < 8 {
        return None;
    }
    let img = if op.lado_max > 0 && w.max(h) > op.lado_max {
        img.resize(op.lado_max, op.lado_max, image::imageops::FilterType::Lanczos3)
    } else {
        img
    };
    let (ancho, alto) = img.dimensions();
    let transparente = img.color().has_alpha() && img.to_rgba8().pixels().any(|p| p.0[3] < 250);
    let mut datos = Vec::new();
    let extension = if transparente || es_dibujo(&img) {
        img.write_to(&mut Cursor::new(&mut datos), ImageFormat::Png).ok()?;
        "png"
    } else {
        let rgb = DynamicImage::ImageRgb8(img.to_rgb8());
        let mut cod = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut datos, op.calidad_jpeg);
        cod.encode_image(&rgb).ok()?;
        "jpg"
    };
    Some(Imagen { id, datos, extension, ancho, alto, pagina, alt: None })
}

/// Pocos colores distintos en una muestra: dibujo, esquema o texto (mejor PNG que JPEG).
fn es_dibujo(img: &DynamicImage) -> bool {
    let rgb = img.to_rgb8();
    let mut colores = std::collections::HashSet::new();
    for (i, p) in rgb.pixels().enumerate() {
        if i % 7 == 0 {
            colores.insert(p.0);
            if colores.len() > 64 {
                return false;
            }
        }
    }
    true
}

fn renderizar_portada(pagina: &PdfPage, calidad: u8) -> Option<Imagen> {
    let mapa = pagina.render_with_config(&PdfRenderConfig::new().set_target_width(1200)).ok()?;
    let img = DynamicImage::ImageRgb8(mapa.as_image().ok()?.to_rgb8());
    let (ancho, alto) = img.dimensions();
    let mut datos = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut datos, calidad.max(80)).encode_image(&img).ok()?;
    Some(Imagen { id: 0, datos, extension: "jpg", ancho, alto, pagina: 1, alt: None })
}

/// Renderiza cada página entera como imagen (maquetación fija). `lado` es el lado mayor en píxeles.
pub fn renderizar_paginas(
    pdfium: &Pdfium,
    ruta: &Path,
    lado: u32,
    calidad: u8,
    mut progreso: impl FnMut(usize, usize),
    cancelado: &dyn Fn() -> bool,
) -> Result<Vec<Imagen>, Error> {
    let doc = pdfium.load_pdf_from_file(ruta, None).map_err(|e| Error::PdfDanado(format!("{e:?}")))?;
    let paginas = doc.pages();
    let total = paginas.len() as usize;
    let mut v = Vec::with_capacity(total);
    for (i, pagina) in paginas.iter().enumerate() {
        if cancelado() {
            return Err(Error::Cancelado);
        }
        progreso(i + 1, total);
        // Lado mayor de la página = `lado` píxeles (vertical o apaisada)
        let config = if pagina.height().value >= pagina.width().value {
            PdfRenderConfig::new().set_target_height(lado as i32)
        } else {
            PdfRenderConfig::new().set_target_width(lado as i32)
        };
        let mapa = pagina.render_with_config(&config).map_err(|e| Error::PdfDanado(format!("{e:?}")))?;
        let img = mapa.as_image().map_err(|e| Error::PdfDanado(format!("{e:?}")))?;
        let op = OpcionesImagen { incluir: true, lado_max: 0, calidad_jpeg: calidad, portada: false };
        if let Some(im) = codificar(img, op, i + 1, i + 1) {
            v.push(im);
        }
    }
    Ok(v)
}

/// Caracteres de texto por página, de media, en una muestra de hasta 40 páginas repartidas por el documento.
/// Sirve para decidir si un PDF es de texto o de imágenes (cómic, escaneado) sin leerlo entero.
pub fn texto_por_pagina(pdfium: &Pdfium, ruta: &Path) -> Result<f32, Error> {
    let doc = pdfium.load_pdf_from_file(ruta, None).map_err(|e| match e {
        PdfiumError::PdfiumLibraryInternalError(PdfiumInternalError::PasswordError) => Error::Protegido,
        _ => Error::PdfDanado(format!("{e:?}")),
    })?;
    let paginas = doc.pages();
    let total = paginas.len() as usize;
    if total == 0 {
        return Ok(0.0);
    }
    let muestra = total.min(40);
    let mut caracteres = 0usize;
    for k in 0..muestra {
        let i = k * total / muestra;
        if let Ok(p) = paginas.get(i as i32)
            && let Ok(t) = p.text()
        {
            caracteres += t.all().chars().filter(|c| !c.is_whitespace()).count();
        }
    }
    Ok(caracteres as f32 / muestra as f32)
}
