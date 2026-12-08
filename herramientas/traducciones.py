#!/usr/bin/env python3
"""Mantiene las traducciones de la interfaz (catalán e inglés) al día con los textos de los .slint.

Saca cada @tr("…") de ui/**/*.slint (el castellano es el idioma original) y actualiza
ui/traducciones/<idioma>/LC_MESSAGES/pdf-epub-escritorio.po: conserva lo traducido, añade lo nuevo sin traducir y
quita lo que ya no se usa. Termina con error si falta alguna traducción (para la CI).

Uso: python3 herramientas/traducciones.py          (desde la raíz del repositorio)
"""
import pathlib, re, sys

RAIZ = pathlib.Path(__file__).resolve().parent.parent
UI = RAIZ / "ui"
IDIOMAS = {"ca": "Català", "en": "English"}
DOMINIO = "pdf-epub-escritorio"   # el nombre del paquete de Cargo: Slint busca <dominio>.po

CADENA = r'"((?:[^"\\]|\\.)*)"'
# @tr("texto"), @tr("singular" | "plural" % n) y @tr("contexto" => "texto")
TR = re.compile(r'@tr\(\s*(?:' + CADENA + r'\s*=>\s*)?' + CADENA + r'(?:\s*\|\s*' + CADENA + r'\s*%)?')


def extraer():
    vistos, orden = {}, []
    for archivo in sorted(UI.rglob("*.slint")):
        for m in TR.finditer(archivo.read_text(encoding="utf-8")):
            clave = (m.group(1), m.group(2), m.group(3))
            if clave not in vistos:
                vistos[clave] = archivo.relative_to(RAIZ).as_posix()
                orden.append(clave)
    return orden, vistos


def po_cadena(s):
    return '"' + s + '"'


def leer_po(ruta):
    """Devuelve {(msgctxt, msgid, msgid_plural): [msgstr…]}."""
    entradas, actual, campo = {}, {}, None
    if not ruta.exists():
        return entradas

    def cerrar():
        if "msgid" in actual and actual["msgid"] != "":
            strs = [actual[k] for k in sorted(k for k in actual if k.startswith("msgstr"))]
            entradas[(actual.get("msgctxt"), actual["msgid"], actual.get("msgid_plural"))] = strs
        actual.clear()

    for linea in ruta.read_text(encoding="utf-8").splitlines():
        linea = linea.strip()
        if not linea or linea.startswith("#"):
            if not linea:
                cerrar()
            continue
        m = re.match(r'(msgctxt|msgid_plural|msgid|msgstr(?:\[\d\])?)\s+"(.*)"$', linea)
        if m:
            if m.group(1) in ("msgid", "msgctxt") and "msgid" in actual:
                cerrar()
            campo = m.group(1)
            actual[campo] = m.group(2)
        elif linea.startswith('"') and campo:
            actual[campo] += linea[1:-1]
    cerrar()
    return entradas


def escribir_po(ruta, idioma, orden, origen, viejas):
    faltan = 0
    l = [
        f"# Traducción de «Conversor PDF a EPUB» al {IDIOMAS[idioma]}.",
        "# Generado y mantenido con herramientas/traducciones.py: se editan solo los msgstr.",
        'msgid ""',
        'msgstr ""',
        '"Content-Type: text/plain; charset=UTF-8\\n"',
        f'"Language: {idioma}\\n"',
        '"Plural-Forms: nplurals=2; plural=(n != 1);\\n"',
        "",
    ]
    for clave in orden:
        contexto, msgid, plural = clave
        strs = viejas.get(clave, [])
        l.append(f"#: {origen[clave]}")
        if contexto is not None:
            l.append("msgctxt " + po_cadena(contexto))
        l.append("msgid " + po_cadena(msgid))
        if plural is not None:
            l.append("msgid_plural " + po_cadena(plural))
            strs = (strs + ["", ""])[:2]
            for i, s in enumerate(strs):
                l.append(f"msgstr[{i}] " + po_cadena(s))
            faltan += sum(1 for s in strs if not s)
        else:
            s = strs[0] if strs else ""
            l.append("msgstr " + po_cadena(s))
            faltan += 0 if s else 1
        l.append("")
    ruta.parent.mkdir(parents=True, exist_ok=True)
    ruta.write_text("\n".join(l), encoding="utf-8")
    return faltan


def main():
    orden, origen = extraer()
    total_faltan = 0
    for idioma in IDIOMAS:
        ruta = UI / "traducciones" / idioma / "LC_MESSAGES" / f"{DOMINIO}.po"
        faltan = escribir_po(ruta, idioma, orden, origen, leer_po(ruta))
        print(f"{idioma}: {len(orden)} textos, {faltan} sin traducir")
        total_faltan += faltan
    sys.exit(1 if total_faltan else 0)


if __name__ == "__main__":
    main()
