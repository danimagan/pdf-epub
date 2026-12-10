#!/usr/bin/env bash
# Prueba el actualizador de punta a punta con un servidor que imita a GitHub (servidor-actualizaciones.py): la app
# 0.9.0 encuentra la 0.9.1, la descarga, comprueba la suma SHA-256 y la firma minisign, la instala y se abre la nueva.
#
#   herramientas/probar-actualizacion.sh linux [--manipular]     AppImage (sustituye el archivo y vuelve a abrirlo)
#   herramientas/probar-actualizacion.sh android [--manipular]   APK en el emulador abierto (x86_64)
#   herramientas/probar-actualizacion.sh deb [--manipular]       .deb en un contenedor de Ubuntu 26.04 (podman)
#   herramientas/probar-actualizacion.sh rpm [--manipular]       .rpm en un contenedor de Fedora (podman)
#   herramientas/probar-actualizacion.sh windows [--manipular]   instalador de Inno Setup en el Windows de WSL: se
#                                                                instala en una carpeta temporal y se desinstala al
#                                                                acabar (el registro del usuario queda como estaba)
#
# Con --manipular, el servidor cambia un byte del archivo: la app tiene que rechazarlo y no instalar nada.
#
# La app se compila con la característica `pruebas-actualizacion` (nunca en las versiones publicadas), que solo
# cambia de dónde se descarga y con qué clave se comprueba, y pulsa «Actualizar» sola. La clave minisign es de usar y
# tirar: se crea en una carpeta temporal y se borra al terminar. La versión de Cargo.toml se cambia mientras se
# compila y se deja como estaba. Necesita minisign (MINISIGN=<ruta> si no está en el PATH).
set -euo pipefail

RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
cd "$RAIZ"
MODO=${1:-}
MANIPULAR=${2:-}
case "$MODO" in linux|android|deb|rpm|windows) ;; *) echo "Uso: $0 linux|android|deb|rpm|windows [--manipular]" >&2; exit 2 ;; esac
MINISIGN=${MINISIGN:-$(command -v minisign || true)}
[ -x "$MINISIGN" ] || { echo "Falta minisign (o MINISIGN=<ruta>)" >&2; exit 1; }
PUERTO=8765
VIEJA=0.9.0
NUEVA=0.9.1

TMP=$(mktemp -d)
cp Cargo.toml "$TMP/Cargo.toml.orig"
cp Cargo.lock "$TMP/Cargo.lock.orig"
SERVIDOR=
terminar() {
  cp "$TMP/Cargo.toml.orig" Cargo.toml
  cp "$TMP/Cargo.lock.orig" Cargo.lock
  [ -n "$SERVIDOR" ] && kill "$SERVIDOR" 2>/dev/null || true
  pkill -f "$TMP/app/" 2>/dev/null || true
  rm -rf "$TMP"
}
trap terminar EXIT
poner_version() { sed -i "0,/^version = \".*\"/s//version = \"$1\"/" Cargo.toml; }

# Clave de usar y tirar (sin contraseña)
"$MINISIGN" -G -W -p "$TMP/clave.pub" -s "$TMP/clave.key" >/dev/null
export PDF_EPUB_PRUEBAS_CLAVE=$(tail -1 "$TMP/clave.pub")
export PDF_EPUB_PRUEBAS_ACTUALIZAR=1
# Desde el contenedor (--network=host) y desde Windows (WSL reenvía su localhost), el servidor está en 127.0.0.1
export PDF_EPUB_PRUEBAS_URL=http://127.0.0.1:$PUERTO
case "$MODO" in
  linux) ARCHIVO_NUEVO=pdf-epub-$NUEVA-x86_64.AppImage ;;
  android) ARCHIVO_NUEVO=pdf-epub-$NUEVA-android-x86_64.apk
           export PDF_EPUB_PRUEBAS_URL=http://10.0.2.2:$PUERTO ;;   # el equipo, visto desde el emulador
  deb) ARCHIVO_NUEVO=pdf-epub_${NUEVA}_amd64.deb ;;
  rpm) ARCHIVO_NUEVO=pdf-epub-$NUEVA-1.x86_64.rpm ;;
  windows) ARCHIVO_NUEVO=pdf-epub-$NUEVA-windows-x64-instalador.exe ;;
esac

compilar() {  # compilar <versión> <destino>
  poner_version "$1"
  # Cargo.lock con la versión nueva de la app (y nada más): el APK se compila con --locked. Al acabar, se restaura
  cargo update --workspace --offline -q
  case "$MODO" in
    linux)
      cargo build --release -q -p pdf-epub-app --features pruebas-actualizacion
      cp target/release/pdf-epub-app "$2" ;;
    android)
      PDF_EPUB_FEATURES=pruebas-actualizacion android/construir-apk.sh x86_64 >/dev/null 2>&1
      cp "android/build/pdf-epub-$1-github.apk" "$2" ;;
    deb|rpm)
      cargo build --release -q -p pdf-epub-app -p pdf-epub --features pdf-epub-app/pruebas-actualizacion
      PAQUETES=$MODO packaging/linux/empaquetar.sh >/dev/null
      cp dist/pdf-epub*"$1"*."$MODO" "$2" ;;
    windows)
      AR_x86_64_pc_windows_msvc=llvm-ar-21 cargo xwin build --release -q --target x86_64-pc-windows-msvc \
        -p pdf-epub-app -p pdf-epub --features pdf-epub-app/pruebas-actualizacion
      powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$(wslpath -w packaging/windows/empaquetar.ps1)" \
        -Bin 'target\x86_64-pc-windows-msvc\release' >/dev/null
      cp "dist/pdf-epub-$1-windows-x64-instalador.exe" "$2" ;;
  esac
  echo "Compilada la $1"
}

# La versión nueva, publicada con su firma y su suma, como en una Release
PUBLICADA="$TMP/servidor/v$NUEVA"
mkdir -p "$PUBLICADA" "$TMP/app"
compilar "$NUEVA" "$PUBLICADA/$ARCHIVO_NUEVO"
(cd "$PUBLICADA" && "$MINISIGN" -S -s "$TMP/clave.key" -m "$ARCHIVO_NUEVO" >/dev/null && sha256sum "$ARCHIVO_NUEVO" > SHA256SUMS.txt)
VIEJA_APP="$TMP/app/vieja"
case "$MODO" in android) VIEJA_APP="$TMP/app/vieja.apk" ;; deb|rpm) VIEJA_APP="$TMP/app/vieja.$MODO" ;;
  windows) VIEJA_APP="$TMP/app/vieja.exe" ;; esac
compilar "$VIEJA" "$VIEJA_APP"

python3 -I herramientas/servidor-actualizaciones.py "$TMP/servidor" "$PUERTO" $MANIPULAR &
SERVIDOR=$!
sleep 1

CAPTURAS="$RAIZ/privado/prueba-actualizacion-$MODO${MANIPULAR:+-manipulada}"
rm -rf "$CAPTURAS" && mkdir -p "$CAPTURAS"

if [ "$MODO" = linux ]; then
  APPIMAGE="$TMP/app/pdf-epub-$VIEJA-x86_64.AppImage"
  mv "$VIEJA_APP" "$APPIMAGE"
  CONFIG="$TMP/config"
  echo "Abriendo la $VIEJA como AppImage…"
  env XDG_CONFIG_HOME="$CONFIG" XDG_CACHE_HOME="$TMP/cache" APPIMAGE="$APPIMAGE" PDF_EPUB_AUTOPRUEBA="$CAPTURAS" \
    "$APPIMAGE" 2>"$CAPTURAS/salida.txt" &
  for _ in $(seq 60); do
    sleep 1
    grep -q "version = $NUEVA" "$CONFIG/pdf-epub/actualizaciones.txt" 2>/dev/null && break
  done
  sleep 4   # capturas de la nueva
  VERSION=$("$APPIMAGE" --version)
  echo "El AppImage es ahora: $VERSION"
  if [ -n "$MANIPULAR" ]; then
    [ "$VERSION" = "pdf-epub-app $VIEJA" ] || { echo "❌ Ha instalado un archivo manipulado"; exit 1; }
    grep -i "firma\|suma" "$CAPTURAS/salida.txt" || true
    echo "✅ Archivo manipulado rechazado: sigue la $VIEJA"
  else
    [ "$VERSION" = "pdf-epub-app $NUEVA" ] || { echo "❌ No se ha actualizado"; cat "$CAPTURAS/salida.txt"; exit 1; }
    grep -q "version = $NUEVA" "$CONFIG/pdf-epub/actualizaciones.txt" || { echo "❌ La nueva no se ha abierto"; exit 1; }
    echo "✅ Actualizada de la $VIEJA a la $NUEVA y abierta la nueva"
  fi
elif [ "$MODO" = deb ] || [ "$MODO" = rpm ]; then
  # La 0.9.0 instalada con el gestor de paquetes; la app, como root (sin pkexec) en una pantalla virtual
  IMAGEN=docker.io/library/ubuntu:26.04; [ "$MODO" = rpm ] && IMAGEN=registry.fedoraproject.org/fedora:latest
  echo "Probando en $IMAGEN…"
  podman run --rm --network=host -v "$RAIZ:/src:ro,Z" -v "$TMP/app:/app:Z" -v "$CAPTURAS:/capturas:Z" -w /src \
    -e NUEVA="$NUEVA" -e MANIPULAR="$MANIPULAR" "$IMAGEN" bash -c '
      packaging/linux/probar.sh preparar > /dev/null 2>&1
      if command -v apt-get > /dev/null; then
        apt-get install -y -q --no-install-recommends /app/vieja.deb > /dev/null 2>&1
        version() { dpkg-query -W -f="\${Version}" pdf-epub; }
      else
        dnf install -y -q /app/vieja.rpm > /dev/null
        version() { rpm -q --qf "%{VERSION}-%{RELEASE}" pdf-epub; }
      fi
      echo "Instalada: $(version)"
      Xvfb :99 -screen 0 1280x800x24 -nolisten tcp > /dev/null 2>&1 &
      export DISPLAY=:99 XDG_CONFIG_HOME=/tmp/config XDG_CACHE_HOME=/tmp/cache PDF_EPUB_AUTOPRUEBA=/capturas
      sleep 3
      pdf-epub-app 2> /capturas/salida.txt &
      for i in $(seq 120); do
        sleep 1
        grep -q "version = $NUEVA" /tmp/config/pdf-epub/actualizaciones.txt 2> /dev/null && break
        [ -n "$MANIPULAR" ] && [ "$i" -ge 30 ] && break
      done
      sleep 4
      version > /capturas/version.txt'
  VERSION=$(cat "$CAPTURAS/version.txt")
  echo "Paquete instalado ahora: $VERSION"
  if [ -n "$MANIPULAR" ]; then
    [ "$VERSION" = "$VIEJA-1" ] || { echo "❌ Ha instalado un archivo manipulado"; exit 1; }
    grep -i "firma\|suma" "$CAPTURAS/salida.txt" || true
    echo "✅ Archivo manipulado rechazado: sigue la $VIEJA"
  else
    [ "$VERSION" = "$NUEVA-1" ] || { echo "❌ No se ha actualizado"; cat "$CAPTURAS/salida.txt"; exit 1; }
    echo "✅ Actualizado el .$MODO de la $VIEJA a la $NUEVA (con el gestor de paquetes) y abierta la nueva"
  fi
elif [ "$MODO" = windows ]; then
  # En una carpeta de Windows (los instaladores no se ejecutan bien desde \\wsl.localhost)
  WIN="$(wslpath "$(cmd.exe /c echo %TEMP% 2> /dev/null | tr -d '\r')")/pdf-epub-actualizacion"
  rm -rf "$WIN" && mkdir -p "$WIN"
  cp "$VIEJA_APP" "$WIN/vieja.exe"
  # Lo que la app tenga ya en el registro del usuario (menú contextual y «Abrir con»), para dejarlo como estaba
  mkdir -p "$TMP/registro"
  for k in 'Applications\pdf-epub-app.exe' 'pdf-epub.pdf' 'SystemFileAssociations\.pdf\shell\pdf-epub' \
           'Directory\shell\pdf-epub' 'Directory\Background\shell\pdf-epub' 'Drive\shell\pdf-epub' '.pdf\OpenWithProgids'; do
    reg.exe export "HKCU\\Software\\Classes\\$k" "$(wslpath -w "$TMP/registro")\\$(echo "$k" | tr '\\.' '__').reg" /y \
      > /dev/null 2>&1 || true
  done
  cat > "$WIN/probar.ps1" << FIN
\$ErrorActionPreference = 'Stop'
\$env:APPDATA = "\$PSScriptRoot\\appdata"
\$dir = "\$PSScriptRoot\\instalado"
\$clave = 'HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\{86C9AB68-133B-4932-B189-5876181DE180}_is1'
Start-Process "\$PSScriptRoot\\vieja.exe" -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART','/CURRENTUSER',"/DIR=\`"\$dir\`"",'/LANG=es' -Wait
"Instalada: \$((Get-ItemProperty \$clave).DisplayVersion)"
\$env:PDF_EPUB_AUTOPRUEBA = "\$PSScriptRoot\\capturas"
Start-Process "\$dir\\pdf-epub-app.exe" -RedirectStandardError "\$PSScriptRoot\\salida.txt"
\$registro = "\$env:APPDATA\\pdf-epub\\actualizaciones.txt"
for (\$i = 0; \$i -lt 180; \$i++) {
  Start-Sleep 1
  if ((Test-Path \$registro) -and (Select-String -Path \$registro -Pattern 'version = $NUEVA' -Quiet)) { break }
  if ('$MANIPULAR' -and \$i -ge 40) { break }
}
Start-Sleep 5
(Get-ItemProperty \$clave).DisplayVersion | Set-Content "\$PSScriptRoot\\version.txt"
Get-Process pdf-epub-app -ErrorAction SilentlyContinue | Where-Object { \$_.Path -like "\$dir\\*" } | Stop-Process -Force
Start-Sleep 2
Start-Process "\$dir\\unins000.exe" -ArgumentList '/VERYSILENT','/SUPPRESSMSGBOXES','/NORESTART' -Wait
Start-Sleep 5
FIN
  powershell.exe -NoProfile -ExecutionPolicy Bypass -File "$(wslpath -w "$WIN/probar.ps1")" 2>&1 | tr -d '\r'
  for f in "$TMP"/registro/*.reg; do [ -f "$f" ] && reg.exe import "$(wslpath -w "$f")" > /dev/null 2>&1; done
  VERSION=$(tr -d '\r\n\357\273\277' < "$WIN/version.txt")
  cp -r "$WIN/capturas/." "$CAPTURAS/" 2> /dev/null || true
  cp "$WIN/salida.txt" "$CAPTURAS/" 2> /dev/null || true
  rm -rf "$WIN"
  echo "Versión instalada ahora: $VERSION"
  if [ -n "$MANIPULAR" ]; then
    [ "$VERSION" = "$VIEJA" ] || { echo "❌ Ha instalado un archivo manipulado"; exit 1; }
    echo "✅ Archivo manipulado rechazado: sigue la $VIEJA"
  else
    [ "$VERSION" = "$NUEVA" ] || { echo "❌ No se ha actualizado"; exit 1; }
    echo "✅ Actualizado con el instalador de la $VIEJA a la $NUEVA y abierta la nueva"
  fi
else
  PAQUETE=io.github.danimagan.pdfepub
  adb get-state >/dev/null || { echo "No hay emulador" >&2; exit 1; }
  adb uninstall "$PAQUETE" >/dev/null 2>&1 || true
  adb install "$VIEJA_APP" >/dev/null
  adb shell pm grant "$PAQUETE" android.permission.POST_NOTIFICATIONS 2>/dev/null || true
  adb shell appops set "$PAQUETE" MANAGE_EXTERNAL_STORAGE allow
  adb shell am start -n "$PAQUETE/.MainActivity" >/dev/null
  captura() { adb exec-out screencap -p > "$CAPTURAS/$1.png"; }
  version_instalada() { adb shell dumpsys package "$PAQUETE" | sed -n 's/.*versionName=//p' | head -1 | tr -d '\r'; }
  # Pulsa el botón con uno de estos textos (el instalador de Android y los ajustes)
  pulsar() {
    adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || return 1
    local xml; xml=$(adb shell cat /sdcard/ui.xml)
    python3 -I - "$xml" "$@" <<'PY' | { read -r x y && adb shell input tap "$x" "$y" && echo "  pulsado"; }
import re, sys
xml, textos = sys.argv[1], [t.lower() for t in sys.argv[2:]]
for nodo in re.findall(r'<node [^>]*>', xml):
    t = re.search(r' text="([^"]*)"', nodo)
    b = re.search(r'bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"', nodo)
    if t and b and t.group(1).strip().lower() in textos:
        x1, y1, x2, y2 = map(int, b.groups())
        print((x1 + x2) // 2, (y1 + y2) // 2)
        break
PY
  }
  sleep 12
  captura 1-tras-buscar
  if [ -n "$MANIPULAR" ]; then
    sleep 5
    captura 2-error
    [ "$(version_instalada)" = "$VIEJA" ] || { echo "❌ Ha instalado un archivo manipulado"; exit 1; }
    echo "✅ Archivo manipulado rechazado: sigue la $VIEJA"
    exit 0
  fi
  # La primera vez: «Instalar apps desconocidas» (los ajustes de Android se abren solos)
  echo "Dando permiso para instalar apps…"
  adb shell appops set "$PAQUETE" REQUEST_INSTALL_PACKAGES allow
  adb shell input keyevent KEYCODE_BACK
  sleep 4
  captura 2-instalador
  for _ in $(seq 10); do
    pulsar update actualizar install instalar && break
    sleep 2
  done
  for _ in $(seq 30); do
    sleep 2
    [ "$(version_instalada)" = "$NUEVA" ] && break
  done
  [ "$(version_instalada)" = "$NUEVA" ] || { captura 3-fallo; echo "❌ No se ha actualizado"; exit 1; }
  adb shell am start -n "$PAQUETE/.MainActivity" >/dev/null
  sleep 5
  captura 3-actualizada
  echo "✅ Actualizada de la $VIEJA a la $NUEVA en el emulador"
fi
echo "Capturas en $CAPTURAS"
