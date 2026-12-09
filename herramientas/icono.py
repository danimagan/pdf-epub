#!/usr/bin/env python3
"""Genera los PNG y el .ico del icono de la app a partir de sus SVG (ui/icono/).

  - ui/icono/pdf-epub.svg          el icono (48 px y más)
  - ui/icono/pdf-epub-pequeno.svg  versión simplificada para 16, 24 y 32 px (sin rayas de texto)
  - ui/icono/android/primer-plano.svg y fondo.svg   icono adaptativo de Android

Salida (se sube al repositorio, para compilar sin Chrome):
  - ui/icono/png/pdf-epub-<n>.png        16 a 512 px (ventana, Linux y tiendas)
  - ui/icono/pdf-epub.ico                16, 24, 32, 48, 64 y 256 px (ejecutable de Windows; build.rs lo incrusta)
  - ui/icono/android/res/mipmap-*/       ic_launcher, ic_launcher_round y las dos capas del adaptativo

Dibuja con Google Chrome sin ventana (el único programa de dibujo de SVG que hace falta).
Uso: python3 herramientas/icono.py   (desde la raíz del repositorio)
"""
import pathlib, shutil, struct, subprocess, sys, tempfile

RAIZ = pathlib.Path(__file__).resolve().parent.parent
ICONO = RAIZ / "ui" / "icono"
CHROME = shutil.which("google-chrome") or shutil.which("chromium") or shutil.which("chromium-browser")


def dibujar(html: str, lado: int, destino: pathlib.Path):
    """Dibuja una página HTML de `lado` × `lado` píxeles con fondo transparente."""
    destino.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        pagina = pathlib.Path(tmp) / "icono.html"
        pagina.write_text(f"<!DOCTYPE html><html><body style='margin:0'>{html}</body></html>", encoding="utf-8")
        subprocess.run(
            [CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--default-background-color=00000000",
             "--force-device-scale-factor=1", f"--window-size={lado},{lado}", f"--screenshot={destino}",
             f"--user-data-dir={tmp}/perfil", pagina.as_uri()],
            check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def svg(nombre: str, lado: int, redondo: bool = False) -> str:
    estilo = "border-radius:50%;overflow:hidden;" if redondo else ""
    return (f"<div style='width:{lado}px;height:{lado}px;{estilo}'>"
            f"<img src='{(ICONO / nombre).as_uri()}' style='width:{lado}px;height:{lado}px;display:block'></div>")


def adaptativo(lado: int, redondo: bool) -> str:
    """Las dos capas del icono adaptativo, como las junta Android (sin la parte que queda fuera de la máscara)."""
    escala = lado / 72 * 108          # la capa mide 108 dp y se ve la parte central de 72 dp
    margen = (escala - lado) / 2
    estilo = "border-radius:50%;" if redondo else f"border-radius:{lado * 0.22:.1f}px;"
    capas = "".join(f"<img src='{(ICONO / 'android' / c).as_uri()}' style='position:absolute;left:-{margen:.2f}px;"
                    f"top:-{margen:.2f}px;width:{escala:.2f}px;height:{escala:.2f}px'>" for c in ("fondo.svg", "primer-plano.svg"))
    return f"<div style='position:relative;width:{lado}px;height:{lado}px;overflow:hidden;{estilo}'>{capas}</div>"


def ico(pngs: list[pathlib.Path], destino: pathlib.Path):
    """Archivo .ico con las imágenes en PNG (Windows Vista y posteriores)."""
    datos = [p.read_bytes() for p in pngs]
    cabecera = struct.pack("<HHH", 0, 1, len(datos))
    desplazamiento = 6 + 16 * len(datos)
    entradas = b""
    for p, d in zip(pngs, datos):
        lado = int(p.stem.rsplit("-", 1)[1])
        entradas += struct.pack("<BBBBHHII", lado % 256, lado % 256, 0, 0, 1, 32, len(d), desplazamiento)
        desplazamiento += len(d)
    destino.write_bytes(cabecera + entradas + b"".join(datos))


def main():
    if not CHROME:
        sys.exit("Hace falta Google Chrome o Chromium para dibujar los SVG")
    png = ICONO / "png"
    for lado in (16, 24, 32, 48, 64, 128, 256, 512):
        fuente = "pdf-epub-pequeno.svg" if lado <= 32 else "pdf-epub.svg"
        dibujar(svg(fuente, lado), lado, png / f"pdf-epub-{lado}.png")
    ico([png / f"pdf-epub-{n}.png" for n in (16, 24, 32, 48, 64, 256)], ICONO / "pdf-epub.ico")

    res = ICONO / "android" / "res"
    for dpi, lado in (("mdpi", 48), ("hdpi", 72), ("xhdpi", 96), ("xxhdpi", 144), ("xxxhdpi", 192)):
        carpeta = res / f"mipmap-{dpi}"
        dibujar(adaptativo(lado, False), lado, carpeta / "ic_launcher.png")
        dibujar(adaptativo(lado, True), lado, carpeta / "ic_launcher_round.png")
        capa = lado * 108 // 48
        for nombre in ("primer-plano", "fondo"):
            dibujar(svg(f"android/{nombre}.svg", capa), capa,
                    carpeta / f"ic_launcher_{'foreground' if nombre == 'primer-plano' else 'background'}.png")
    xml = ('<?xml version="1.0" encoding="utf-8"?>\n'
           '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
           '    <background android:drawable="@mipmap/ic_launcher_background"/>\n'
           '    <foreground android:drawable="@mipmap/ic_launcher_foreground"/>\n'
           '</adaptive-icon>\n')
    v26 = res / "mipmap-anydpi-v26"
    v26.mkdir(parents=True, exist_ok=True)
    for nombre in ("ic_launcher.xml", "ic_launcher_round.xml"):
        (v26 / nombre).write_text(xml, encoding="utf-8")
    print("Icono generado en", ICONO.relative_to(RAIZ))


if __name__ == "__main__":
    main()
