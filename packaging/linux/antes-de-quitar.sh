#!/bin/sh
# .deb y .rpm, antes de quitar los archivos: solo al desinstalar del todo, no al actualizar (rpm pasa 0 al
# desinstalar y 1 al actualizar; dpkg, «remove»/«purge» o «upgrade»).
#
# Para cada usuario del equipo, la app, con los permisos de ese usuario (setpriv o runuser, de util-linux), quita lo que puso
# en su carpeta: el menú contextual de Nautilus, Nemo y Dolphin («pdf-epub-app --quitar-integracion»). Si no, se
# quedarían entradas del menú que ya no abren nada. Nunca hace fallar la desinstalación.
case "$1" in
    0|remove|purge) ;;
    *) exit 0 ;;
esac
APP=/usr/lib/pdf-epub/pdf-epub-app
[ -x "$APP" ] || exit 0
command -v setpriv > /dev/null 2>&1 || command -v runuser > /dev/null 2>&1 || exit 0

uid_min=$(awk '$1 == "UID_MIN" { print $2 }' /etc/login.defs 2> /dev/null)
case "$uid_min" in ''|*[!0-9]*) uid_min=1000 ;; esac

getent passwd | while IFS=: read -r usuario _ uid gid _ casa _; do
    case "$uid" in ''|*[!0-9]*) continue ;; esac
    [ "$uid" -ge "$uid_min" ] && [ "$uid" -lt 60000 ] && [ -d "$casa" ] || continue
    if command -v setpriv > /dev/null 2>&1; then
        env -i PATH=/usr/bin:/bin HOME="$casa" USER="$usuario" \
            timeout 30 setpriv --reuid="$uid" --regid="$gid" --clear-groups "$APP" --quitar-integracion \
            > /dev/null 2>&1 < /dev/null || true
    else
        env -i PATH=/usr/bin:/bin HOME="$casa" USER="$usuario" \
            timeout 30 runuser -u "$usuario" -- "$APP" --quitar-integracion > /dev/null 2>&1 < /dev/null || true
    fi
done
exit 0
