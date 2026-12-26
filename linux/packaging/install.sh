#!/bin/sh
# Instalador por usuario de Rendimiento para Linux (X11, x86_64).
# Uso: sh install.sh [--prefix DIR] [--autostart] [--no-run]
set -eu

DATA_HOME="${XDG_DATA_HOME:-$HOME/.local/share}"
CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"
PREFIX="$HOME/.local"
AUTOSTART=0
RUN=1

usage() {
    cat <<'EOF'
Uso: sh install.sh [OPCIONES]

Instala Rendimiento solo para tu usuario (sin sudo):
  - binario:   <prefix>/bin/Rendimiento
  - menú:      $XDG_DATA_HOME/applications/rendimiento-widget.desktop
  - icono:     $XDG_DATA_HOME/icons/hicolor/scalable/apps/rendimiento-widget.svg
  - licencia:  $XDG_DATA_HOME/doc/rendimiento-widget/LICENSE

Opciones:
  --prefix DIR   Instala en DIR (por defecto ~/.local).
  --autostart    Añade el inicio automático de la sesión
                 ($XDG_CONFIG_HOME/autostart/rendimiento-widget.desktop).
  --no-run       No abre el widget al terminar la instalación.
  -h, --help     Muestra esta ayuda.

La configuración se guarda en $XDG_CONFIG_HOME/rendimiento-widget/config.ini.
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
        --autostart)
            AUTOSTART=1
            shift
            ;;
        --no-run)
            RUN=0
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

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
BIN_DIR="$PREFIX/bin"
BIN_FILE="$BIN_DIR/Rendimiento"
APPS_DIR="$DATA_HOME/applications"
ICON_DIR="$DATA_HOME/icons/hicolor/scalable/apps"
DOC_DIR="$DATA_HOME/doc/rendimiento-widget"
DESKTOP_FILE="$APPS_DIR/rendimiento-widget.desktop"
ICON_FILE="$ICON_DIR/rendimiento-widget.svg"
AUTOSTART_FILE="$CONFIG_HOME/autostart/rendimiento-widget.desktop"

for f in Rendimiento rendimiento-widget.desktop.in rendimiento-widget.svg LICENSE; do
    if [ ! -f "$SCRIPT_DIR/$f" ]; then
        echo "Falta $SCRIPT_DIR/$f. Extrae el paquete completo antes de instalar." >&2
        exit 1
    fi
done

# Escapa una ruta para la clave Exec= de un archivo .desktop.
desktop_exec_arg() {
    printf '"%s"' "$(printf '%s' "$1" | sed 's/[\\"`$]/\\&/g; s/%/%%/g')"
}

DESKTOP_ENTRY="[Desktop Entry]
Type=Application
Version=1.0
Name=Rendimiento
GenericName=Monitor de rendimiento
Comment=Widget ligero de rendimiento (CPU, memoria, GPU, red y batería)
Exec=$(desktop_exec_arg "$BIN_FILE")
Icon=rendimiento-widget
Terminal=false
Categories=Utility;Monitor;
Keywords=rendimiento;cpu;ram;gpu;red;bateria;widget;
StartupNotify=false
SingleMainWindow=true
"

AUTOSTART_ENTRY="[Desktop Entry]
Type=Application
Version=1.0
Name=Rendimiento
Comment=Widget de rendimiento (CPU, memoria, GPU, red y batería)
Exec=$(desktop_exec_arg "$BIN_FILE")
Terminal=false
X-GNOME-Autostart-enabled=true
"

umask 022
mkdir -p "$BIN_DIR" "$APPS_DIR" "$ICON_DIR" "$DOC_DIR"
install -m 755 "$SCRIPT_DIR/Rendimiento" "$BIN_FILE"
install -m 644 "$SCRIPT_DIR/rendimiento-widget.svg" "$ICON_FILE"
install -m 644 "$SCRIPT_DIR/LICENSE" "$DOC_DIR/LICENSE"
printf '%s' "$DESKTOP_ENTRY" > "$DESKTOP_FILE"
chmod 644 "$DESKTOP_FILE"

if [ "$AUTOSTART" -eq 1 ]; then
    mkdir -p "$(dirname -- "$AUTOSTART_FILE")"
    printf '%s' "$AUTOSTART_ENTRY" > "$AUTOSTART_FILE"
    chmod 644 "$AUTOSTART_FILE"
fi

# Refrescar cachés del escritorio (opcional; se ignora si no están instaladas).
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS_DIR" >/dev/null 2>&1 || true
command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t "$DATA_HOME/icons/hicolor" >/dev/null 2>&1 || true

echo "Rendimiento instalado:"
echo "  $BIN_FILE"
echo "  $DESKTOP_FILE"
echo "  $ICON_FILE"
echo "  $DOC_DIR/LICENSE"

case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *)
        echo
        echo "Nota: $BIN_DIR no está en tu PATH. Añade esta línea a ~/.profile:"
        echo "  export PATH=\"$BIN_DIR:\$PATH\""
        ;;
esac

if [ "$RUN" -eq 1 ]; then
    if [ -n "${DISPLAY:-}" ]; then
        "$BIN_FILE" >/dev/null 2>&1 &
        echo "Widget iniciado. Icono en la bandeja; clic derecho en el widget abre el menú."
    else
        echo "No hay sesión gráfica (DISPLAY): ábrelo desde el menú cuando inicies sesión."
    fi
fi
echo "Para desinstalar: sh uninstall.sh${PREFIX:+ --prefix \"$PREFIX\"}"
