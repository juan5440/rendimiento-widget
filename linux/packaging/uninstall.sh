#!/bin/sh
# Desinstalador por usuario de Rendimiento para Linux (X11).
# Uso: sh uninstall.sh [--prefix DIR] [--purge]
set -eu

DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"
PREFIX="$HOME/.local"
PURGE=0

usage() {
    cat <<'EOF'
Uso: sh uninstall.sh [OPCIONES]

Quita Rendimiento instalado con install.sh para tu usuario:
  - <prefix>/bin/Rendimiento
  - $XDG_DATA_HOME/applications/rendimiento-widget.desktop
  - $XDG_DATA_HOME/icons/hicolor/scalable/apps/rendimiento-widget.svg
  - $XDG_DATA_HOME/doc/rendimiento-widget/LICENSE
  - $XDG_CONFIG_HOME/autostart/rendimiento-widget.desktop

Opciones:
  --prefix DIR   Carpeta usada al instalar (por defecto ~/.local).
  --purge        Borra también la configuración
                 ($XDG_CONFIG_HOME/rendimiento-widget/config.ini).
  -h, --help     Muestra esta ayuda.

La configuración se conserva salvo que indiques --purge.
EOF
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --prefix)
            [ "$#" -ge 2 ] || { echo "Falta el directorio para --prefix." >&2; exit 2; }
            PREFIX="$2"
            shift 2
            ;;
        --prefix=*)
            PREFIX="${1#--prefix=}"
            shift
            ;;
        --purge)
            PURGE=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "Opción no reconocida: $1" >&2
            usage >&2
            exit 2
            ;;
    esac
done

BIN_FILE="$PREFIX/bin/Rendimiento"
APPS_DIR="$DATA_HOME/applications"
DESKTOP_FILE="$APPS_DIR/rendimiento-widget.desktop"
ICON_DIR="$DATA_HOME/icons/hicolor/scalable/apps"
ICON_FILE="$ICON_DIR/rendimiento-widget.svg"
DOC_DIR="$DATA_HOME/doc/rendimiento-widget"
AUTOSTART_FILE="$CONFIG_HOME/autostart/rendimiento-widget.desktop"
CONFIG_DIR="$CONFIG_HOME/rendimiento-widget"

if [ "$PURGE" -eq 1 ]; then
    rm -rf "$CONFIG_DIR"
fi

# Cerrar el widget si está en marcha (solo la instancia de este usuario).
if command -v pkill >/dev/null 2>&1; then
    pkill -x Rendimiento >/dev/null 2>&1 || true
fi

rm -f "$BIN_FILE" "$DESKTOP_FILE" "$ICON_FILE" "$AUTOSTART_FILE"
if [ -d "$DOC_DIR" ]; then
    rm -f "$DOC_DIR/LICENSE"
    rmdir "$DOC_DIR" 2>/dev/null || true
fi
rmdir "$ICON_DIR" 2>/dev/null || true
rmdir "$APPS_DIR" 2>/dev/null || true
rmdir "$PREFIX/bin" 2>/dev/null || true

RUN_DIR="${XDG_RUNTIME_DIR:-/tmp}"
rm -f "$RUN_DIR/rendimiento-widget-$(id -u).sock"

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS_DIR" >/dev/null 2>&1 || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t "$DATA_HOME/icons/hicolor" >/dev/null 2>&1 || true

if [ "$PURGE" -eq 1 ]; then
    echo "Rendimiento desinstalado (incluida la configuración)."
else
    echo "Rendimiento desinstalado. Configuración conservada en $CONFIG_DIR"
    echo "Bórrala a mano o vuelve a ejecutar con --purge si ya no la quieres."
fi
