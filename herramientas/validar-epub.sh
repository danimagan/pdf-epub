#!/usr/bin/env bash
# Valida con EPUBCheck todos los .epub de una carpeta y resume los errores y avisos ("---" y nada más: todo bien).
# Sale con 1 si hay algún error o aviso (para la CI).
#
#   herramientas/validar-epub.sh <carpeta>
#
# Descarga EPUBCheck (w3c/epubcheck) la primera vez, con su SHA-256 fijada, en recursos/.descargas. Necesita Java.
set -euo pipefail

VERSION="5.4.0"
SUMA="33350c61038e71dfb3d45a76aed04bf5481e6d5500cb780f6e98db8bbd15a28c"
RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
CACHE="$RAIZ/recursos/.descargas"
ZIP="$CACHE/epubcheck-$VERSION.zip"
JAR="$CACHE/epubcheck-$VERSION/epubcheck.jar"
mkdir -p "$CACHE"

if [ ! -f "$JAR" ]; then
  if [ ! -f "$ZIP" ]; then
    echo "↓ epubcheck-$VERSION.zip"
    curl -sfL --retry 3 -o "$ZIP.part" "https://github.com/w3c/epubcheck/releases/download/v$VERSION/epubcheck-$VERSION.zip"
    mv "$ZIP.part" "$ZIP"
  fi
  if ! echo "$SUMA  $ZIP" | sha256sum -c --quiet -; then
    echo "❌ La suma SHA-256 de EPUBCheck no coincide: se borra" >&2; rm -f "$ZIP"; exit 1
  fi
  unzip -o -q "$ZIP" -d "$CACHE"
fi

INFORME="$(mktemp)"
trap 'rm -f "$INFORME"' EXIT
cd "$1"
for f in *.epub; do
  r=$(java -jar "$JAR" -q "$f" 2>&1 || true)
  echo "$r" >> "$INFORME"
  n=$(echo "$r" | grep -cE '^(ERROR|FATAL)' || true); w=$(echo "$r" | grep -c '^WARNING' || true)
  [ "$n$w" != 00 ] && echo "$n err / $w avisos — $f"
done
echo "---"
grep -E '^(ERROR|FATAL|WARNING)' "$INFORME" | sed -E 's/\(.*\.epub\/[^)]*\)//; s/[0-9]+//g' | sort | uniq -c | sort -rn | head -20 || true
if grep -qE '^(ERROR|FATAL|WARNING)' "$INFORME"; then exit 1; fi
