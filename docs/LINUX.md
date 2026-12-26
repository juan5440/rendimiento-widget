# Guía de Linux · Rendimiento (X11, x86_64)

Guía de la versión para **Linux** del widget **Rendimiento**: requisitos,
descarga y verificación, instalación por usuario, uso, configuración,
limitaciones, compilación desde el código fuente y desinstalación.

- Guía de usuario común (Windows y conceptos generales): [USUARIO.md](USUARIO.md).
- Guía de Windows: [INSTALACION.md](INSTALACION.md).
- Cómo se publica el proyecto y licencia: [PUBLICAR.md](PUBLICAR.md).

## Índice

1. [Qué es la versión Linux](#1-qué-es-la-versión-linux)
2. [Requisitos](#2-requisitos)
3. [Descargar y verificar](#3-descargar-y-verificar)
4. [Instalar con install.sh](#4-instalar-con-installsh)
5. [Ejecutar sin instalar](#5-ejecutar-sin-instalar)
6. [Uso](#6-uso)
7. [Menú contextual](#7-menú-contextual)
8. [Modo «clic a través» y cómo recuperarlo](#8-modo-clic-a-través-y-cómo-recuperarlo)
9. [Configuración](#9-configuración)
10. [Qué muestra y limitaciones](#10-qué-muestra-y-limitaciones)
11. [Inicio automático, instancia única y escalado](#11-inicio-automático-instancia-única-y-escalado)
12. [Privacidad y seguridad](#12-privacidad-y-seguridad)
13. [Desinstalar](#13-desinstalar)
14. [Compilar desde el código fuente](#14-compilar-desde-el-código-fuente)
15. [Contenido del paquete y rutas](#15-contenido-del-paquete-y-rutas)
16. [Verificación realizada y problemas frecuentes](#16-verificación-realizada-y-problemas-frecuentes)
17. [Licencia](#17-licencia)

## 1. Qué es la versión Linux

Es el mismo widget de escritorio que la versión de Windows, escrito en **Rust
puro** y sin frameworks gráficos pesados (ni GTK, ni Qt, ni Electron):

- tarjeta de cristal oscuro semitransparente con **transparencia real por
  píxel** (ventana X11 ARGB de 32 bits + compositor);
- **CPU** (anillo con degradado según la carga), **memoria RAM**, **GPU** (si el
  driver la expone), **red** y **batería** (se oculta si no hay);
- **icono propio** en el lanzador del menú de aplicaciones y en la bandeja del
  sistema (XEmbed);
- **sin atajos de teclado**: toda la interacción es con el ratón;
- **opacidad de 20 % a 100 %**;
- binario **estático** (musl) que no necesita bibliotecas adicionales en
  tiempo de ejecución;
- **instalador por usuario** (`install.sh`) sin `sudo`, y desinstalador.

Funciona en **X11 (Xorg)**. En una sesión Wayland solo puede ejecutarse a
través de XWayland y con las limitaciones de XWayland (ver
[limitaciones](#10-qué-muestra-y-limitaciones)).

## 2. Requisitos

| | Mínimo |
| --- | --- |
| Sistema operativo | Linux con sesión gráfica **X11 (Xorg)** |
| Arquitectura | `x86_64` |
| Escritorio / compositor | Compositor activo con ventanas ARGB: **Cinnamon**, MATE, Xfce, KDE Plasma X11… Probado en **Linux Mint 22.3 Cinnamon (X11)** |
| Bandeja del sistema | Panel con soporte de iconos **XEmbed** (el panel de Cinnamon lo soporta; en otros escritorios puede requerir una extensión de bandeja) |
| Permisos | Usuario normal (**sin** `sudo` ni administrador) |
| Dependencias en ejecución | Ninguna: el binario es estático (`x86_64-unknown-linux-musl`) |
| Fuentes | DejaVu Sans, Noto Sans o Liberation Sans (con sus variantes negrita); presentes de serie en la mayoría de escritorios |
| Espacio en disco | ~1,2 MB para el binario instalado + ~0,6 MB del paquete + ~1 KB de configuración |

> **Si no hay compositor o el servidor no ofrece un visual ARGB**, el widget
> sigue funcionando, pero la tarjeta se dibuja **opaca** sobre el fondo oscuro
> de la aplicación (sin transparencia real).

## 3. Descargar y verificar

Abre la página de versiones publicada:
<https://github.com/juan5440/rendimiento-widget/releases/latest>

Descarga:

- `Rendimiento-1.1.0-linux-x86_64.tar.gz` (paquete completo, 586 292 bytes)
- `SHA256SUMS.txt` (huellas SHA-256 de los tres archivos publicados)

En una terminal, en la carpeta donde los hayas descargado:

```bash
sha256sum Rendimiento-1.1.0-linux-x86_64.tar.gz
cat SHA256SUMS.txt
```

La huella debe coincidir exactamente con esta línea de `SHA256SUMS.txt`:

```text
69495f77936b29f326f1fbbfcc5b862c5284001108ae0abbab1c211f3ac69588  Rendimiento-1.1.0-linux-x86_64.tar.gz
```

Si no coincide, no lo ejecutes y vuelve a descargarlo de la fuente oficial.
También puedes comprobar todos los archivos presentes con
`sha256sum -c SHA256SUMS.txt` (ignorará los `.exe` de Windows que no tengas).

El paquete no está firmado con GPG; la garantía es el código fuente público y
la huella SHA-256 publicada en la *Release* y en `dist/SHA256SUMS.txt`.

## 4. Instalar con install.sh

```bash
tar -xzf Rendimiento-1.1.0-linux-x86_64.tar.gz
cd Rendimiento-1.1.0-linux-x86_64
bash install.sh
```

`install.sh` instala **solo para tu usuario**, sin `sudo`:

| Qué | Dónde |
| --- | --- |
| Binario | `~/.local/bin/Rendimiento` (o `$PREFIX/bin/Rendimiento`) |
| Lanzador del menú | `~/.local/share/applications/rendimiento-widget.desktop` |
| Icono | `~/.local/share/icons/hicolor/scalable/apps/rendimiento-widget.svg` |
| Licencia | `~/.local/share/doc/rendimiento-widget/LICENSE` |
| Configuración (se crea al usarlo) | `~/.config/rendimiento-widget/config.ini` |
| Inicio automático (opcional) | `~/.config/autostart/rendimiento-widget.desktop` |

`~/.local/share` y `~/.config` respetan `$XDG_DATA_HOME` y
`$XDG_CONFIG_HOME` si los tienes definidos.

Al terminar, el instalador abre el widget si hay sesión gráfica (`DISPLAY`).
Si prefieres abrirlo tú, usa `--no-run`.

### 4.1. Opciones

```text
sh install.sh [OPCIONES]

  --prefix DIR   Instala en DIR (por defecto ~/.local).
  --autostart    Añade el inicio automático de la sesión.
  --no-run       No abre el widget al terminar la instalación.
  -h, --help     Muestra la ayuda.
```

Ejemplos:

```bash
# Instalar en ~/.local sin iniciar automáticamente ni abrir el widget
bash install.sh --no-run

# Instalar para el usuario y activar el inicio de sesión
bash install.sh --autostart

# Instalar en otra carpeta del usuario
bash install.sh --prefix "$HOME/.local"
```

Notas:

- Si ya tenías una versión anterior en marcha, ciérrala antes (menú del icono
  de la bandeja → *Salir*) y vuelve a abrirla después de instalar.
- El instalador no modifica el `PATH`. Si `~/.local/bin` no está en tu `PATH`,
  añade `export PATH="$HOME/.local/bin:$PATH"` a `~/.profile` (el lanzador del
  menú usa la ruta absoluta y funciona igualmente).
- Tras instalar, el widget aparece en el menú de aplicaciones como
  **Rendimiento** (categorías *Utilidades* / *Monitor*).
- Si tu panel no recuerda el icono de la bandeja, arrástralo fuera de la zona
  de iconos ocultos o activa la bandeja en las preferencias del panel.

### 4.2. Primer arranque

```bash
Rendimiento &          # o ~/.local/bin/Rendimiento &
```

En unos instantes aparece la tarjeta en la esquina superior derecha del
escritorio y el icono propio de la aplicación en la bandeja del sistema. La
primera muestra puede tardar hasta un segundo en mostrar valores de CPU y red.

## 5. Ejecutar sin instalar

El paquete trae los permisos de ejecución correctos:

```bash
tar -xzf Rendimiento-1.1.0-linux-x86_64.tar.gz
cd Rendimiento-1.1.0-linux-x86_64
./Rendimiento &
```

También puedes consultar la ayuda o la versión:

```bash
./Rendimiento --help
./Rendimiento --version
```

En este modo no se copia nada: el widget solo escribe su `config.ini` y, si
activas *Iniciar con la sesión* desde el menú, el `.desktop` de inicio
automático apuntando a la ruta del ejecutable.

## 6. Uso

- **Mover**: mantén pulsado el botón izquierdo sobre el widget y arrástralo.
  La posición se guarda al soltar; no se puede sacar de la pantalla.
- **Opacidad / transparencia (de 20 % a 100 %)**:
  - **Rueda del ratón** sobre el widget: ±5 % por muesca.
  - **Mayús + rueda**: ±1 % (ajuste fino).
  - **Menú contextual** (clic derecho): muestra *Opacidad actual: NN %*,
    *Más opaco (+5 %)*, *Más transparente (-5 %)* y el submenú *Ajuste fino y
    valores (20 % a 100 %)* con pasos de ±1 % y 17 valores predefinidos
    (100 %, 95 %, 90 %… hasta 20 %). El valor activo aparece con ✓.
  - En el mínimo (20 %) las opciones de bajar opacidad se desactivan; en el
    máximo (100 %), las de subir.
- **Menú contextual**: clic derecho sobre el widget o clic (izquierdo o
  derecho) en el icono de la bandeja.
- **Bandeja del sistema**: el icono es propio (tarjeta oscura con anillo
  degradado y aguja); si el panel lo destruye, el widget lo vuelve a crear.
- **Salir**: menú contextual → *Salir* (guarda la configuración), o
  `pkill -x Rendimiento`.

No hay atajos de teclado en esta versión.

## 7. Menú contextual

| Opción | Qué hace |
| --- | --- |
| **Siempre encima** | Mantiene el widget por delante del resto de ventanas (✓ si está activo). También marca `_NET_WM_STATE_ABOVE` y lo vuelve a subir periódicamente. |
| **Permitir clic a través** / **Quitar «clic a través» (recuperar widget)** | Activa o desactiva el modo «clic a través» (✓ cuando está activo, con el texto cambiado). |
| **Iniciar con la sesión** | Crea o quita `~/.config/autostart/rendimiento-widget.desktop` (✓ si está activo). |
| **Opacidad actual: NN %** | Fila informativa (no se puede pulsar). |
| **Más opaco (+5 %) — rueda ↑** | Aumenta la opacidad un 5 % (desactivado al 100 %). |
| **Más transparente (-5 %) — rueda ↓** | Reduce la opacidad un 5 % (desactivado al 20 %). |
| **Ajuste fino y valores (20 % a 100 %) ›** | Abre a la derecha el submenú con *Más opaco (+1 %) — Mayús + rueda ↑*, *Más transparente (-1 %) — Mayús + rueda ↓* y los valores 100 %, 95 %, 90 %… 20 % (✓ en el actual). |
| **Restablecer posición** | Devuelve el widget a la esquina superior derecha. |
| **Salir** | Cierra el widget guardando la configuración. |

Los menús y el submenú son ventanas emergentes propias (no usan GTK ni Qt); se
cierran al pulsar fuera de ellos.

## 8. Modo «clic a través» y cómo recuperarlo

Al activar **Permitir clic a través**, el widget sigue visible pero **todos los
clics del ratón lo atraviesan**: puedes pulsar, seleccionar y arrastrar en las
ventanas que tenga debajo (se vacía la región de entrada de la ventana con la
extensión SHAPE de X11).

El modo **no se guarda** en la configuración: si cierras o reinicias el widget,
vuelve a estar operativo.

### Cómo recuperarlo

1. **Icono de la bandeja del sistema**: un clic (izquierdo o derecho) abre el
   menú contextual; elige *Quitar «clic a través» (recuperar widget)*.
2. **Volver a ejecutar `Rendimiento`** (por ejemplo `~/.local/bin/Rendimiento`
   o el lanzador del menú): no se crea una segunda instancia; la que está en
   marcha desactiva «clic a través», sube el widget al frente y abre el menú.
3. **Reiniciar el widget**: `pkill -x Rendimiento` y vuelve a abrirlo; el modo
   no persiste.

> A diferencia de Windows, en Linux **el clic derecho sobre el widget no
> funciona mientras «clic a través» está activo**: la ventana no recibe ningún
> evento de ratón. Usa el icono de la bandeja o vuelve a ejecutar `Rendimiento`.

## 9. Configuración

Archivo: `$XDG_CONFIG_HOME/rendimiento-widget/config.ini`, normalmente
`~/.config/rendimiento-widget/config.ini`.

```ini
x=944
y=14
opacity=0.800
topmost=1
```

| Clave | Significado |
| --- | --- |
| `x`, `y` | Posición de la ventana en píxeles. Si no existen (o la posición guardada queda fuera de la pantalla), el widget aparece arriba a la derecha. |
| `opacity` | Opacidad entre `0.20` (20 %) y `1.000` (100 %). Por defecto `0.800`. Los valores fuera de rango se ajustan a 20–100 %. |
| `topmost` | `1` = siempre encima; `0` = ventana normal. |

- La posición se guarda al terminar de arrastrar; la opacidad y «siempre
  encima», al cambiarlas; todo se vuelve a guardar al salir.
- Para restablecer los valores por defecto: sal del widget (*Salir*), borra
  `config.ini` y ábrelo de nuevo.
- Formato: líneas `clave=valor`; las líneas vacías o que empiezan por `#` se
  ignoran. Al guardar solo se escriben las claves conocidas.

### Escalado y fuentes

- Variable `RENDIMIENTO_SCALE` (punto o coma decimal; rango 0,6–4,0): escala
  de toda la interfaz. Ejemplos: `RENDIMIENTO_SCALE=1.25 Rendimiento`,
  `RENDIMIENTO_SCALE=2 Rendimiento`.
- Si no se define, se lee `Xft.dpi` del recurso raíz de X11 (`Xft.dpi: 120` →
  escala 1,25); si no está, escala 1,0.
- Fuentes: se prueban en este orden DejaVu Sans, Noto Sans y Liberation Sans
  (regular y negrita) en las rutas habituales de `/usr/share/fonts`. Si no se
  encuentra ninguna, el widget muestra los indicadores sin texto.

## 10. Qué muestra y limitaciones

| Indicador | Origen en Linux | Notas |
| --- | --- | --- |
| **CPU** | `/proc/stat` (línea global `cpu`) | Porcentaje de uso entre dos muestras (user + nice + system + idle + iowait + irq + softirq + steal). |
| **Memoria** | `/proc/meminfo` (`MemTotal`, `MemAvailable`) | Porcentaje y «usado de total» en GB, con la misma fórmula que `free`. |
| **GPU** | `/sys/class/drm/card*/device/gpu_busy_percent` | Solo existe con el driver **`amdgpu`**. Con Intel, NVIDIA propietario u otros drivers la fila **se oculta**. |
| **Red** | `/proc/net/dev` | Suma de bytes recibidos y enviados de todas las interfaces excepto `lo`, `veth*` y `docker*`, expresada en B/s, KB/s o MB/s. |
| **Batería** | `/sys/class/power_supply/*` (`type`, `capacity`, `status`) | Porcentaje; en verde mientras carga (o `Full`), en rojo con ≤ 20 %. Se oculta si no hay batería. |

Limitaciones conocidas:

- **Solo X11 (Xorg)**: usa el protocolo X11 directamente (`x11rb`). En Wayland
  solo funciona bajo **XWayland**, donde la posición, «siempre encima» y la
  bandeja pueden no comportarse igual según el compositor. Para la experiencia
  completa, inicia una sesión X11.
- **Compositor**: hace falta un compositor con visual ARGB (Cinnamon, MATE,
  Xfce con compositor, KDE Plasma X11…). Sin él, la tarjeta se ve opaca.
- **Bandeja XEmbed**: requiere un panel que soporte XEmbed (Cinnamon, MATE,
  Xfce, KDE…). Algunos paneles de Wayland no muestran iconos XEmbed.
- **GPU**: solo `amdgpu` expone `gpu_busy_percent` de forma estándar; no se usa
  `nvidia-smi`, `intel_gpu_top` ni contadores propietarios.
- **Pantalla**: toma el tamaño de la pantalla raíz y recoloca el widget si la
  posición guardada queda fuera; no hay gestión avanzada de varios monitores.
- **Rueda del ratón**: el widget no roba el foco; en X11 la rueda llega a la
  ventana bajo el puntero, así que funciona directamente sobre el widget.
- **La batería de una máquina virtual** depende de lo que exporte el
  hipervisor en `/sys/class/power_supply`; si aparece, es real.

## 11. Inicio automático, instancia única y escalado

- **Inicio con la sesión**: el menú crea o borra
  `$XDG_CONFIG_HOME/autostart/rendimiento-widget.desktop` (normalmente
  `~/.config/autostart/rendimiento-widget.desktop`) con:

  ```ini
  [Desktop Entry]
  Type=Application
  Version=1.0
  Name=Rendimiento
  Comment=Widget de rendimiento (CPU, memoria, GPU, red y batería)
  Exec="/ruta/al/Rendimiento"
  Terminal=false
  X-GNOME-Autostart-enabled=true
  ```

  La ruta `Exec=` es la del ejecutable que está en marcha en ese momento. Si
  mueves el binario, desactiva y vuelve a activar *Iniciar con la sesión*.
  `install.sh --autostart` crea el mismo archivo apuntando a la ruta instalada.
- **Instancia única**: se usa un socket Unix por usuario en
  `$XDG_RUNTIME_DIR/rendimiento-widget-<uid>.sock` (o
  `/tmp/rendimiento-widget-<uid>.sock` si `XDG_RUNTIME_DIR` no existe). Si
  ejecutas `Rendimiento` con otra instancia en marcha, la nueva termina sin
  hacer nada y avisa a la primera para que desactive «clic a través», suba el
  widget y abra el menú. Al salir se borra el socket.
- **Escalado**: `RENDIMIENTO_SCALE` o `Xft.dpi` (ver
  [Escalado y fuentes](#escalado-y-fuentes)).

## 12. Privacidad y seguridad

- **No hay código de red**: el programa no abre conexiones, no descarga nada,
  no envía telemetría ni busca actualizaciones. Las métricas se leen de `/proc`
  y `/sys` en el momento y no se guardan.
- **Sin `sudo` ni servicios**: no instala demonios, ni servicios, ni
  controladores, ni tareas programadas; todo vive en el directorio del usuario.
- **Dónde escribe**:
  - el widget: `$XDG_CONFIG_HOME/rendimiento-widget/config.ini` y, solo si
    activas *Iniciar con la sesión*, `$XDG_CONFIG_HOME/autostart/rendimiento-widget.desktop`;
  - `install.sh`: `~/.local/bin/Rendimiento`,
    `~/.local/share/applications/rendimiento-widget.desktop`,
    `~/.local/share/icons/hicolor/scalable/apps/rendimiento-widget.svg`,
    `~/.local/share/doc/rendimiento-widget/LICENSE` y, con `--autostart`, el
    `.desktop` de inicio automático;
  - `uninstall.sh`: borra lo anterior (y la configuración solo con `--purge`).
- **Interfaz con el sistema**: conexión X11 local, extensión SHAPE (para «clic
  a través») y XEmbed (para la bandeja). No usa D-Bus, ni `systemd`, ni
  `polkit`.
- El binario es estático: no carga bibliotecas externas de GTK/Qt/OpenSSL, solo
  la libc de musl enlazada estáticamente.

Para notificar una vulnerabilidad, consulta [SECURITY.md](../SECURITY.md).

## 13. Desinstalar

```bash
bash uninstall.sh             # quita el programa; conserva la configuración
bash uninstall.sh --purge     # quita el programa y borra la configuración
```

Si instalaste con `--prefix DIR`, pasa el mismo `--prefix DIR`.

El desinstalador cierra el widget si está en marcha (`pkill -x Rendimiento`),
borra `bin/Rendimiento`, el lanzador, el icono, la licencia, el inicio
automático y el socket de instancia única; además intenta refrescar las cachés
del escritorio. La carpeta `--prefix` en sí no se borra. Sin `--purge` conserva
`~/.config/rendimiento-widget/`; bórrala a mano si ya no la quieres.

## 14. Compilar desde el código fuente

El crate de Linux está en `linux/` y es independiente del de Windows:

- `linux/Cargo.toml` (nombre `rendimiento-widget-linux`, versión `1.1.0`,
  binario `Rendimiento`) con su propio `[workspace]`;
- dependencias (se descargan de crates.io la primera vez):
  - `x11rb` 0.13 (features `shape` y `resource_manager`),
  - `tiny-skia` 0.11,
  - `ab_glyph` 0.2,
  - `libc` 0.2;
- perfil `release`: `opt-level = "s"`, `lto = "fat"`, `codegen-units = 1`,
  `panic = "abort"`, `strip = true`.

### 14.1. Compilar en Linux (nativo)

Requisitos: Rust estable (este proyecto se compiló con Rust 1.96.0) y un
enlazador del sistema (`cc`/GNU ld o `lld`). No hacen falta librerías de
desarrollo de X11, GTK ni Qt: `x11rb` habla el protocolo X11 por el socket.

```bash
# Pruebas (4 pruebas: opacidad mínima 20 %, muestras de CPU/RAM, menú)
cargo test --manifest-path linux/Cargo.toml

# Compilación optimizada (enlazada dinámicamente con la libc del sistema)
cargo build --release --manifest-path linux/Cargo.toml
# -> linux/target/release/Rendimiento

# Binario estático (musl) igual que el publicado
rustup target add x86_64-unknown-linux-musl
cargo build --release --manifest-path linux/Cargo.toml --target x86_64-unknown-linux-musl
# -> linux/target/x86_64-unknown-linux-musl/release/Rendimiento
```

Para regenerar el paquete `.tar.gz` desde Linux, copia el binario estático a
una carpeta `Rendimiento-1.1.0-linux-x86_64/` junto con
`linux/packaging/{install.sh,uninstall.sh,rendimiento-widget.desktop.in,rendimiento-widget.svg,LEEME.txt}`
y `LICENSE`, con permisos 0755 para `Rendimiento`, `install.sh` y
`uninstall.sh`, y empaqueta con `tar -czf`. En Windows lo hace automáticamente
`scripts\build-linux.ps1` (ver abajo).

### 14.2. Compilar desde Windows (cruzado)

`scripts\build-linux.ps1` compila el crate para `x86_64-unknown-linux-musl`
con el toolchain portátil y el enlazador `rust-lld` incluido en Rust (no hace
falta WSL, ni Docker, ni una máquina Linux):

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-linux.ps1
```

- Toolchain por defecto: `%LOCALAPPDATA%\RustToolchain\toolchain` (se puede
  cambiar con `-Toolchain` y `-CargoHome`). Debe incluir la biblioteca estándar
  `x86_64-unknown-linux-musl` (`rustup target add x86_64-unknown-linux-musl`).
- El script configura `CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld`
  y `RUSTFLAGS=-C link-self-contained=yes`, y añade al `PATH` las carpetas
  `bin` y `lib\rustlib\x86_64-pc-windows-gnu\bin` (con `self-contained` y
  `rust-lld.exe`) del toolchain.
- Salida: `dist\Rendimiento-1.1.0-linux-x86_64.tar.gz` (con modos POSIX
  0755/0644 escritos explícitamente, porque `tar.exe` de Windows no conserva
  el bit de ejecución) y actualización de `dist\SHA256SUMS.txt` con las
  huellas de los tres artefactos.
- El archivo se escribe con el formato ustar y fecha fija (2026-01-01) para
  que el resultado sea reproducible.

Compilación cruzada manual equivalente (PowerShell):

```powershell
$tc = "$env:LOCALAPPDATA\RustToolchain\toolchain"
$env:PATH = "$tc\bin;$tc\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained;$tc\lib\rustlib\x86_64-pc-windows-gnu\bin;$env:PATH"
$env:CARGO_HOME = "$env:LOCALAPPDATA\RustToolchain\cargo-home"
$env:CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER = "rust-lld"
$env:RUSTFLAGS = "-C link-self-contained=yes"
cargo build --release --manifest-path linux\Cargo.toml --target x86_64-unknown-linux-musl
```

### 14.3. Verificación de la compilación

- `cargo test --manifest-path linux/Cargo.toml`: 4 pruebas (`config`: límite
  inferior 20 %; `metrics`: muestra con valores razonables; `menu`: 17 valores
  predefinidos de 100 % a 20 % y etiquetas sin atajos de teclado).
- `dist/Rendimiento-1.1.0-linux-x86_64.tar.gz`: 586 292 bytes; el binario
  dentro mide 1 207 616 bytes, es un ELF x86-64 estático (sin referencias a
  GLIBC) y las huellas coinciden con `dist/SHA256SUMS.txt`.
- Prueba funcional: ver [sección 16](#16-verificación-realizada-y-problemas-frecuentes).

## 15. Contenido del paquete y rutas

```text
Rendimiento-1.1.0-linux-x86_64/
├─ Rendimiento                       Binario estático x86_64 (1 207 616 bytes, 0755)
├─ install.sh                        Instalador por usuario (0755)
├─ uninstall.sh                      Desinstalador por usuario (0755)
├─ rendimiento-widget.desktop.in     Plantilla del lanzador (0644)
├─ rendimiento-widget.svg            Icono de la aplicación (0644)
├─ LEEME.txt                         Guía rápida (0644)
└─ LICENSE                           PolyForm Noncommercial 1.0.0 (0644)
```

Rutas tras instalar (por defecto):

| Elemento | Ruta |
| --- | --- |
| Binario | `~/.local/bin/Rendimiento` |
| Lanzador del menú | `~/.local/share/applications/rendimiento-widget.desktop` |
| Icono | `~/.local/share/icons/hicolor/scalable/apps/rendimiento-widget.svg` |
| Licencia instalada | `~/.local/share/doc/rendimiento-widget/LICENSE` |
| Configuración | `~/.config/rendimiento-widget/config.ini` |
| Inicio automático | `~/.config/autostart/rendimiento-widget.desktop` |
| Socket de instancia única | `$XDG_RUNTIME_DIR/rendimiento-widget-<uid>.sock` (o `/tmp/...`) |

Nada de esto toca rutas del sistema (`/usr`, `/etc`, `/opt`) ni requiere
`sudo`.

## 16. Verificación realizada y problemas frecuentes

La versión 1.1.0 se probó en una máquina virtual con **Linux Mint 22.3
Cinnamon (64 bits, X11, 1280×800, VirtualBox)**:

- arranque del binario estático, transparencia ARGB sobre el escritorio,
  métricas en vivo (CPU, RAM, red y batería), icono XEmbed en el panel y menús
  propios en español;
- arrastre con el botón izquierdo y guardado de posición;
- rueda ±5 %, Mayús + rueda ±1 % y límite inferior de opacidad en 20 %
  (0.200 en `config.ini`) con las opciones de bajar opacidad desactivadas;
- menú contextual y submenú con los 17 valores de 100 % a 20 % y ✓ en el
  actual; elegir un valor actualiza el widget, el menú y `config.ini`;
- *Iniciar con la sesión* crea y borra
  `~/.config/autostart/rendimiento-widget.desktop`;
- *Siempre encima* alterna `topmost=1/0`, *Restablecer posición* devuelve el
  widget a la esquina superior derecha y *Salir* termina el proceso, retira el
  icono y borra el socket;
- «clic a través» deja pasar los clics; volver a ejecutar `Rendimiento`
  desactiva el modo, sube el widget y abre el menú; un clic en el icono de la
  bandeja abre el menú;
- paquete `.tar.gz`: se extrae con permisos correctos, `--version`/`--help`
  funcionan, `install.sh` (con `--autostart`, `--prefix`, `--no-run`),
  `uninstall.sh` y `--purge` dejan o borran las rutas indicadas, y
  `gtk-launch rendimiento-widget` inicia el widget instalado.

Problemas frecuentes:

**No aparece la ventana.**
Comprueba que tienes sesión X11 y `DISPLAY` definidos (`echo $DISPLAY`). En
Wayland puro sin XWayland el programa no puede conectarse a X11. Ejecuta
`Rendimiento` desde una terminal para ver el mensaje de error.

**Se ve opaca, sin transparencia.**
No hay compositor activo o el servidor no ofrece un visual ARGB de 32 bits.
Activa el compositor de tu escritorio (en Cinnamon, MATE, Xfce o KDE viene
activado por defecto en una sesión X11).

**No veo el icono en la bandeja.**
Algunos paneles ocultan iconos en una zona expandible o usan solo
StatusNotifier (sin XEmbed). En Cinnamon el icono aparece junto al reloj; si no,
revisa las preferencias del panel o prueba el menú con clic derecho sobre el
widget.

**He activado «clic a través» y no puedo pulsar el widget.**
Pulsa en el icono de la bandeja y elige *Quitar «clic a través» (recuperar
widget)*, o vuelve a ejecutar `Rendimiento` (lo recupera y abre el menú), o
reinícialo con `pkill -x Rendimiento` y ábrelo de nuevo.

**No aparece la fila de GPU.**
Tu driver no expone `/sys/class/drm/card*/device/gpu_busy_percent` (solo
`amdgpu` lo hace). El resto de indicadores funcionan.

**No aparece la batería.**
No hay ninguna entrada `type=Battery` en `/sys/class/power_supply` (equipos de
escritorio) o el hipervisor no la exporta.

**La tarjeta se ve pequeña o grande.**
Ajusta `RENDIMIENTO_SCALE` (por ejemplo `RENDIMIENTO_SCALE=1.25`) o revisa
`Xft.dpi` (`xrdb -query | grep -i dpi`).

**Las letras no se ven.**
Instala fuentes DejaVu Sans, Noto Sans o Liberation Sans (por ejemplo
`sudo apt install fonts-dejavu-core` en Linux Mint/Ubuntu). Sin ninguna de
esas fuentes el widget dibuja los indicadores sin texto.

**«Permiso denegado» al ejecutar `./Rendimiento`.**
El archivo se copió sin permisos de ejecución (por ejemplo desde un sistema de
archivos FAT/NTFS). Ejecuta `chmod +x Rendimiento install.sh uninstall.sh` o
instala con `bash install.sh`.

**No se puede abrir el puerto/la conexión X11.**
Verifica que `DISPLAY` apunta a tu sesión (por ejemplo `:0`) y que ejecutas el
widget como el mismo usuario de la sesión gráfica.

## 17. Licencia

**PolyForm Noncommercial 1.0.0** © 2026 Juan Gabriel Soto
([@juan5440](https://github.com/juan5440)). Consulta
[LICENSE](../LICENSE).

- El código fuente es público, pero **no es software libre/código abierto**
  según la OSI: se permite usar, copiar, modificar y redistribuir el programa
  para fines **no comerciales** (uso personal, estudio, investigación,
  organizaciones sin ánimo de lucro, instituciones educativas y organismos
  públicos, entre otros), conservando la licencia y el aviso `Required Notice`.
- **Cualquier uso comercial requiere autorización previa y por escrito del
  autor** (licencia comercial): escribe a `juansoto1.4.94@gmail.com` indicando
  el uso previsto.
- La versión 1.0.0 se publicó bajo licencia MIT; a partir de la 1.1.0 se aplica
  PolyForm Noncommercial 1.0.0.
- Los iconos de terceros en `docs/icons/` mantienen sus propias licencias y
  marcas (ver [docs/icons/LEEME.md](icons/LEEME.md)); el icono propio de la
  aplicación (`linux/packaging/rendimiento-widget.svg`) forma parte del
  proyecto.
