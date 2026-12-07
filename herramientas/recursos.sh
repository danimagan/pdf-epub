#!/usr/bin/env bash
# Descarga las bibliotecas y los modelos que la app lleva dentro, de sus fuentes oficiales, y comprueba la
# SHA-256 de cada archivo. Nada de esto entra en el repositorio (ver .gitignore).
#
#   herramientas/recursos.sh [linux-x64|win-x64]   (por defecto: linux-x64)
#
# Deja en recursos/<plataforma>/: PDFium, ONNX Runtime y los modelos de OCR (carpeta ocr/), listos para ir
# junto al ejecutable. Con PDF_EPUB_COPIAR=1 también los copia a target/release/ (para desarrollar).
set -euo pipefail

PLATAFORMA="${1:-linux-x64}"
RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
DESTINO="$RAIZ/recursos/$PLATAFORMA"
CACHE="$RAIZ/recursos/.descargas"
mkdir -p "$DESTINO/ocr" "$CACHE"

# Versiones fijadas (revisadas el 07/12/2026)
PDFIUM_VERSION="chromium%2F8193"   # bblanchon/pdfium-binaries, atestación verificada
ORT_VERSION="1.32.0"               # Microsoft.ML.OnnxRuntime (NuGet oficial, firmado por Microsoft)
MODELOS="https://huggingface.co/PaddlePaddle"  # PP-OCRv6 tiny oficiales (Apache-2.0)

declare -A SUMA=(
  [pdfium-linux-x64.tgz]=36c4e0662cd8189e43a67632dc39ed895ff80d68d51213058f17cc2d186845d3
  [onnxruntime-$ORT_VERSION.nupkg]=a9150bc2992cbbb6722070da9910e1ffa989a8bfc67bdd5bb8e745ca755641db
  [det.onnx]=193bab7a04fca699a6c82e6abb5b81bdb28177f0abd4062552b04908dafb19f8
  [rec.onnx]=9ef676d6ed3c88256a2d92c640c44f25b0c40947e111b14b8be8f594091563e6
)

bajar() { # bajar <nombre> <url>
  local f="$CACHE/$1"
  if [ ! -f "$f" ]; then
    echo "↓ $1"
    curl -sfL --retry 3 -o "$f.part" "$2"
    mv "$f.part" "$f"
  fi
  local esperada="${SUMA[$1]:-}"
  if [ -z "$esperada" ]; then
    echo "❌ $1 no tiene suma SHA-256 fijada en este script" >&2; exit 1
  fi
  if ! echo "$esperada  $f" | sha256sum -c --quiet -; then
    echo "❌ La suma SHA-256 de $1 no coincide: se borra" >&2; rm -f "$f"; exit 1
  fi
}

case "$PLATAFORMA" in
  linux-x64)
    bajar pdfium-linux-x64.tgz "https://github.com/bblanchon/pdfium-binaries/releases/download/$PDFIUM_VERSION/pdfium-linux-x64.tgz"
    tar xzf "$CACHE/pdfium-linux-x64.tgz" -C "$CACHE" lib/libpdfium.so
    cp "$CACHE/lib/libpdfium.so" "$DESTINO/"
    ORT_LIB=libonnxruntime.so
    ;;
  *)
    echo "Plataforma aún no preparada: $PLATAFORMA (se añadirá en su fase)" >&2; exit 2 ;;
esac

bajar "onnxruntime-$ORT_VERSION.nupkg" "https://api.nuget.org/v3-flatcontainer/microsoft.ml.onnxruntime/$ORT_VERSION/microsoft.ml.onnxruntime.$ORT_VERSION.nupkg"
unzip -o -q -j "$CACHE/onnxruntime-$ORT_VERSION.nupkg" "runtimes/$PLATAFORMA/native/$ORT_LIB" -d "$DESTINO/ocr/"

bajar det.onnx "$MODELOS/PP-OCRv6_tiny_det_onnx/resolve/main/inference.onnx"
bajar rec.onnx "$MODELOS/PP-OCRv6_tiny_rec_onnx/resolve/main/inference.onnx"
cp "$CACHE/det.onnx" "$CACHE/rec.onnx" "$RAIZ/recursos/ocr/dict.txt" "$DESTINO/ocr/"

if [ "${PDF_EPUB_COPIAR:-0}" = 1 ]; then
  for d in "$RAIZ/target/release" "$RAIZ/target/release/examples"; do
    mkdir -p "$d"; cp "$DESTINO/libpdfium.so" "$d/"; mkdir -p "$d/ocr"; cp "$DESTINO"/ocr/* "$d/ocr/"
  done
fi
echo "✅ Recursos de $PLATAFORMA en $DESTINO"
