<img width="748" height="562" alt="Captura de pantalla 2026-12-27 085738" src="https://github.com/user-attachments/assets/4e95f6fb-633f-416a-9c82-97a1e0ed8600" />
# Rendimiento · widget de rendimiento para Windows 11 y Linux

<img src="docs/icon.png" width="96" align="right" alt="Icono de Rendimiento">

[![Última versión](https://img.shields.io/github/v/release/juan5440/rendimiento-widget?style=flat-square&label=versi%C3%B3n&color=0ea5e9)](https://github.com/juan5440/rendimiento-widget/releases/latest)
[![Descargas](https://img.shields.io/github/downloads/juan5440/rendimiento-widget/total?style=flat-square&label=descargas&color=22c55e)](https://github.com/juan5440/rendimiento-widget/releases)
[![Licencia PolyForm Noncommercial 1.0.0](https://img.shields.io/badge/licencia-PolyForm%20Noncommercial%201.0.0-f59e0b?style=flat-square)](LICENSE)
[![Windows 11 x64](https://img.shields.io/badge/Windows%2011-x64-0078D4?style=flat-square&logo=windows11&logoColor=white)](#requisitos)
[![Linux x86_64](https://img.shields.io/badge/Linux-x86__64-FCC624?style=flat-square&logo=linux&logoColor=black)](#requisitos)
[![Rust 1.96](https://img.shields.io/badge/Rust-1.96-DEA584?style=flat-square&logo=rust&logoColor=white)](#tecnologías-y-herramientas)

Widget de escritorio **transparente y ligero** que muestra el rendimiento de tu
equipo en tiempo real: **CPU, memoria RAM, GPU, red y batería**.

Hay dos versiones con la misma interfaz y las mismas opciones:

- **Windows 10/11 x64**: Rust puro sobre la API de Windows (ventana por capas +
  GDI+), instalador por usuario y ejecutable portátil.
- **Linux x86_64 (X11)**: Rust puro con `x11rb` y `tiny-skia`, sin GTK, Qt ni
  Electron; binario estático (musl) empaquetado con un instalador por usuario.

<img width="748" height="562" alt="Captura de pantalla 2026-12-27 085738" src="https://github.com/user-attachments/assets/688ef832-adc4-41df-a51b-8029c70c3e7a" />


## Requisitos

| | Windows | Linux |
| --- | --- | --- |
| Sistema | Windows 10 u 11 de 64 bits (`x64`), probado en Windows 11 25H2 | Linux `x86_64` con sesión gráfica **X11** (Xorg) y compositor con ventanas ARGB (Cinnamon, MATE, Xfce, KDE Plasma X11…), probado en Linux Mint 22.3 Cinnamon (X11) |
| Permisos | Usuario normal (**sin** administrador) | Usuario normal (**sin** `sudo`) |
| Dependencias | Ninguna: solo bibliotecas del sistema Windows | Ninguna en ejecución: binario estático musl; fuentes DejaVu Sans, Noto Sans o Liberation Sans (habituales) |
| Wayland | — | Solo a través de XWayland, con las limitaciones de XWayland (posición, «siempre encima» y bandeja pueden variar) |
| Disco | ~1,1 MB instalado (widget + desinstalador); widget portátil ~385 KB | Binario ~1,15 MiB; instalado en `~/.local` |

## Descargar

[![Descargar instalador](https://img.shields.io/badge/Descargar_instalador-Rendimiento_1.1.0-0ea5e9?style=for-the-badge&logo=windows11&logoColor=white)](https://github.com/juan5440/rendimiento-widget/releases/latest/download/Rendimiento-Setup-1.1.0.exe)
[![Descargar portable](https://img.shields.io/badge/Descargar_portable-Rendimiento.exe-334155?style=for-the-badge&logo=github&logoColor=white)](https://github.com/juan5440/rendimiento-widget/releases/latest/download/Rendimiento.exe)
[![Descargar para Linux](https://img.shields.io/badge/Descargar_Linux-x86__64-FCC624?style=for-the-badge&logo=linux&logoColor=black)](https://github.com/juan5440/rendimiento-widget/releases/latest/download/Rendimiento-1.1.0-linux-x86_64.tar.gz)
[![Todas las versiones](https://img.shields.io/badge/Releases-Todas_las_versiones-22c55e?style=for-the-badge&logo=github&logoColor=white)](https://github.com/juan5440/rendimiento-widget/releases)

| Archivo | Plataforma | Qué es | Tamaño |
| --- | --- | --- | --- |
| `Rendimiento-Setup-1.1.0.exe` | Windows | **Instalador recomendado** (un solo archivo, sin administrador) | 731 KB (748 544 bytes) |
| `Rendimiento.exe` | Windows | Versión portátil (no instala nada) | 385 KB (393 728 bytes) |
| `Rendimiento-1.1.0-linux-x86_64.tar.gz` | Linux | Paquete con binario estático, `install.sh`, `uninstall.sh`, lanzador, icono y licencia | 573 KB (586 292 bytes) |
| `SHA256SUMS.txt` | — | Huellas SHA-256 de los tres archivos anteriores | 280 bytes |

Los enlaces llevan a la última *Release* publicada en
[github.com/juan5440/rendimiento-widget/releases](https://github.com/juan5440/rendimiento-widget/releases).

### Windows

El instalador:

- se instala **solo para tu usuario** en `%LOCALAPPDATA%\Programs\Rendimiento`,
  sin pedir permisos de administrador ni tocar `Program Files`;
- crea el acceso directo del menú Inicio y (opcional) el del escritorio, ambos
  con el **icono propio de la aplicación**;
- lo registra en **Configuración → Aplicaciones → Aplicaciones instaladas**,
  con su icono, versión, tamaño estimado y desinstalador;
- activa el **inicio con Windows** y abre el widget al terminar (puedes
  desmarcar cualquiera de las dos casillas);
- se puede actualizar ejecutando el instalador nuevo: cierra el widget en
  marcha, conserva tu configuración y lo vuelve a abrir.

> **Aviso de SmartScreen.** Ni el instalador ni el widget están firmados con un
> certificado de código (son de pago), así que Windows puede mostrar «Windows ha
> protegido su PC» la primera vez. Pulsa *Más información* → *Ejecutar de todas
> formas* solo después de comprobar el SHA-256 (ver
> [Verificar la descarga](#verificar-la-descarga-y-confiar-en-el-ejecutable)) y
> leer la [guía de instalación](docs/INSTALACION.md).

Instalación desatendida y opciones (`--silent`, `--no-autostart`,
`--no-desktop`, `--no-run`, `--uninstall`, `--purge-config`):
[Guía de instalación](docs/INSTALACION.md).

### Linux

```bash
tar -xzf Rendimiento-1.1.0-linux-x86_64.tar.gz
cd Rendimiento-1.1.0-linux-x86_64
sh install.sh                # instala en ~/.local y abre el widget
sh install.sh --autostart    # además lo inicia con la sesión
```

El paquete incluye `install.sh --help`, `uninstall.sh` (con `--purge` para
borrar también la configuración) y `LEEME.txt`. Instalación, opciones,
requisitos, compilación y limitaciones: [**Guía de Linux**](docs/LINUX.md).

[**Guía de instalación para Windows →**](docs/INSTALACION.md) ·
[**Guía para Linux →**](docs/LINUX.md)

## Tecnologías y herramientas

<table>
  <tr>
    <td align="center" width="124"><img src="docs/icons/rust.svg" width="56" alt="Rust"><br><b>Rust</b><br><sub>Lenguaje y Cargo</sub></td>
    <td align="center" width="124"><img src="docs/icons/windows11.svg" width="56" alt="Windows 11"><br><b>Windows 11</b><br><sub>Sistema objetivo x64</sub></td>
    <td align="center" width="124"><img src="docs/icons/win32.svg" width="56" alt="Win32 API"><br><b>Win32 API</b><br><sub>Ventana, bandeja, menú</sub></td>
    <td align="center" width="124"><img src="docs/icons/gdiplus.svg" width="56" alt="GDI+"><br><b>GDI+</b><br><sub>Dibujo vectorial con antialias</sub></td>
    <td align="center" width="124"><img src="docs/icons/pdh.svg" width="56" alt="PDH"><br><b>PDH</b><br><sub>Contadores de rendimiento (GPU)</sub></td>
    <td align="center" width="124"><img src="docs/icons/iphlpapi.svg" width="56" alt="IP Helper"><br><b>IP Helper</b><br><sub>Tráfico de red</sub></td>
  </tr>
  <tr>
    <td align="center" width="124"><img src="docs/icons/linux.svg" width="56" alt="Linux"><br><b>Linux</b><br><sub>Versión X11 x86_64</sub></td>
    <td align="center" width="124"><img src="docs/icons/powershell.svg" width="56" alt="PowerShell"><br><b>PowerShell</b><br><sub>Scripts de icono y compilación</sub></td>
    <td align="center" width="124"><img src="docs/icons/git.svg" width="56" alt="Git"><br><b>Git</b><br><sub>Control de versiones</sub></td>
    <td align="center" width="124"><img src="docs/icons/github.svg" width="56" alt="GitHub"><br><b>GitHub</b><br><sub>Código, Releases y guías</sub></td>
    <td align="center" width="124"><img src="docs/icons/rcedit.svg" width="56" alt="rcedit"><br><b>rcedit</b><br><sub>Icono, manifiesto y versión en los .exe</sub></td>
    <td align="center" width="124"><img src="docs/icons/markdown.svg" width="56" alt="Markdown"><br><b>Markdown</b><br><sub>Documentación y guías</sub></td>
  </tr>
  <tr>
    <td align="center" width="124"><img src="docs/icon.png" width="56" alt="Icono de la aplicación"><br><b>Icono propio</b><br><sub>Widget, bandeja, accesos e instalador</sub></td>
  </tr>
</table>

- **Rust + Cargo** (toolchain 1.96.0):
  - **Windows** (`x86_64-pc-windows-gnu`, sin crates de terceros): widget e
    instalador. Usa **Win32 API** (`WS_EX_LAYERED` + `UpdateLayeredWindow`,
    bandeja con `Shell_NotifyIconW`, menús, gancho `WH_MOUSE_LL` e instalación
    por usuario con Registro `HKCU` e `IShellLinkW`), **GDI+** y **PDH** (se
    cargan dinámicamente con `LoadLibraryW`) e **IP Helper**
    (`iphlpapi`/`GetIfTable2`).
  - **Linux** (crate independiente en `linux/`, sin GTK, Qt ni D-Bus):
    [`x11rb`](https://github.com/psychon/x11rb) (protocolo X11: SHAPE, XEmbed,
    XRM), [`tiny-skia`](https://github.com/linebender/tiny-skia) (dibujo por
    software con antialias), [`ab_glyph`](https://github.com/alexheretic/ab-glyph)
    (fuentes TTF) y `libc` (UID del usuario).
- **rcedit v2.0.0** (fijado por versión y SHA-256 en `scripts/build.ps1`):
  incrusta `assets/rendimiento.ico`, `assets/app.manifest` y la información de
  versión en `Rendimiento.exe` y `RendimientoSetup.exe`.
- **Iconos**: el icono de la aplicación (`docs/icon.png`,
  `assets/rendimiento.ico` y `linux/packaging/rendimiento-widget.svg`) es
  propio. Los iconos de tecnologías en `docs/icons/` proceden de
  [Simple Icons](https://simpleicons.org/) y
  [Devicon](https://devicon.dev/) (Rust, Windows 11, Linux, PowerShell, Git,
  GitHub y Markdown); los de Win32, GDI+, PDH, IP Helper, rcedit y los
  indicadores son propios. Detalles y licencias en
  [docs/icons/LEEME.md](docs/icons/LEEME.md). Son marcas de sus respectivos
  proyectos y se usan solo para identificarlos.

## Documentación

- **[Guía de usuario](docs/USUARIO.md)**: qué muestra, cómo moverlo, opacidad,
  menú contextual, modo «clic a través», configuración y solución de problemas.
- **[Guía de instalación (Windows)](docs/INSTALACION.md)**: instalar con el
  instalador o en modo portátil, verificar la descarga, opciones de línea de
  comandos, actualizar, desinstalar y compilar desde el código fuente.
- **[Guía de Linux](docs/LINUX.md)**: requisitos, instalación con `install.sh`,
  uso, configuración XDG, límites de X11/XWayland, métricas en `/proc` y
  `/sys`, compilación nativa o cruzada y empaquetado.
- **[Publicar en GitHub](docs/PUBLICAR.md)**: cómo se publica el proyecto con
  su licencia PolyForm Noncommercial, credenciales verificables y *Releases*.
- **[Política de seguridad](SECURITY.md)**: cómo notificar una vulnerabilidad y
  alcance del programa en Windows y Linux.

## Características

- **Transparencia real por píxel**: tarjeta de cristal oscuro con esquinas
  redondeadas, sombra suave y halos de color muy tenues. En Windows con
  `WS_EX_LAYERED` + `UpdateLayeredWindow`; en Linux con una ventana X11 ARGB de
  32 bits (requiere compositor activo; sin él se dibuja la tarjeta opaca).
- **Aspecto cuidado**: anillo de CPU con degradado de color según la carga
  (cian → ámbar → rojo), barras de Memoria y GPU, tráfico de red y estado de
  la batería (se oculta sola en equipos sin batería).
- **Icono propio**: en el ejecutable, la ventana, la bandeja del sistema, los
  accesos directos, *Aplicaciones instaladas* y el instalador (Windows), y en
  el lanzador, el icono XEmbed de la bandeja y el SVG del paquete (Linux).
- **Consumo mínimo**:
  - 1 muestra por segundo (temporizador del sistema; sin bucle ocupado).
  - En Windows la capa estática se dibuja una sola vez y se reutiliza; solo se
    repinta lo que cambia y solo cuando algún dígito visible cambia. La
    animación (~0,25 s) se apaga al terminar.
  - Todo se pinta en CPU: sin DirectX, sin WebGL, sin WebView, sin Electron,
    sin GTK/Qt. En Linux se dibuja por software con `tiny-skia` y se redibuja
    una vez por segundo.
- **Interacción (sin atajos de teclado)**:
  - Arrastra con el botón izquierdo para moverlo.
  - Rueda del ratón sobre el widget: opacidad ±5 % (con **Mayús**, ±1 %),
    **de 20 % a 100 %**. El menú contextual muestra la opacidad actual, tiene
    *Más opaco* / *Más transparente* (±5 %) y el submenú *Ajuste fino y
    valores (20 % a 100 %)* con pasos de ±1 % y 17 valores predefinidos
    (100 %, 95 %, 90 %… hasta 20 %).
  - **Clic derecho: menú contextual**. En Windows funciona siempre, incluso
    con «clic a través» activo (y en ese caso recupera el widget); en Linux
    abre el menú del widget y, con «clic a través», el del icono de la bandeja.
  - **Icono en la bandeja del sistema**:
    - Windows: doble clic quita «clic a través» y trae el widget al frente; clic
      derecho abre el menú.
    - Linux: clic izquierdo o derecho abre el menú (también en modo «clic a
      través»).
  - **Volver a abrir el programa** con el widget ya en marcha no crea una
    segunda instancia: le pide a la existente que salga de «clic a través», lo
    traiga al frente y abra el menú.
  - **Sin atajos de teclado**: desde la versión 1.1.0 se eliminaron los atajos
    globales (`Ctrl+Alt+L` y `Ctrl+Alt+Mayús+L`) para evitar conflictos con
    otros programas. Toda la interacción es con el ratón.
- **Instalador por usuario**:
  - Windows: un solo `.exe` (sin administrador) que instala, crea accesos
    directos, registra la aplicación en *Aplicaciones instaladas* y desinstala
    limpiamente; admite instalación desatendida.
  - Linux: `install.sh` (sin `sudo`) copia el binario, el lanzador y el icono
    en `~/.local`, con desinstalador y opción de inicio automático.
- **Recuerda**: posición, opacidad y «siempre encima» en
  `%APPDATA%\RendimientoWidget\config.ini` (Windows) o
  `$XDG_CONFIG_HOME/rendimiento-widget/config.ini` (Linux, normalmente
  `~/.config/rendimiento-widget/config.ini`).
- **Inicio automático** opcional:
  - Windows: clave `Run` del usuario (`RendimientoWidget`), sin permisos de
    administrador.
  - Linux: archivo XDG `~/.config/autostart/rendimiento-widget.desktop`
    (también se puede activar desde el menú).
- **Escalado**:
  - Windows: nítido al 100 %, 125 %, 150 %… y se adapta si mueves el widget a
    otro monitor; el instalador también es *per-monitor DPI aware*.
  - Linux: escala de interfaz con la variable `RENDIMIENTO_SCALE` (por ejemplo
    `1.25` o `2`); si no se indica, se usa `Xft.dpi` (o 1).
- **Multi-monitor en Windows**: recuerda la posición y se recoloca si un
  monitor desaparece. En Linux se recoloca si la posición guardada queda fuera
  de la pantalla.

## Uso

### Windows: instalar (recomendado)

1. Descarga `Rendimiento-Setup-1.1.0.exe` de la sección [Descargar](#descargar)
   y comprueba su SHA-256 (ver más abajo).
2. Ejecútalo con doble clic. No pide administrador.
3. Deja marcadas las opciones que quieras (*Iniciar con Windows*, acceso
   directo en el escritorio, abrir al terminar) y pulsa **Instalar**.
4. Para desinstalar: **Configuración → Aplicaciones → Aplicaciones instaladas →
   Rendimiento → Desinstalar**, o ejecuta `RendimientoSetup.exe --uninstall`.
   Te preguntará si quieres conservar la configuración.

### Windows: ejecutar sin instalar (portátil)

Descarga `Rendimiento.exe` y ábrelo con doble clic. No escribe en el Registro
salvo que actives *Iniciar con Windows* desde el menú contextual.

### Linux

```bash
tar -xzf Rendimiento-1.1.0-linux-x86_64.tar.gz
cd Rendimiento-1.1.0-linux-x86_64
sh install.sh                 # instala en ~/.local y abre el widget
sh install.sh --autostart     # además lo inicia con la sesión
sh install.sh --prefix "$HOME/.local" --no-run   # opciones disponibles
```

Sin instalar: `./Rendimiento &` desde la carpeta extraída. Para desinstalar:
`sh uninstall.sh` (o `sh uninstall.sh --purge` para borrar también la
configuración). Detalles en [docs/LINUX.md](docs/LINUX.md).

### Compilar desde el código fuente

```powershell
# 1) (Opcional) regenerar el icono assets\rendimiento.ico y docs\icon.png
powershell -ExecutionPolicy Bypass -File scripts\make-icon.ps1

# 2) Windows: compilar widget + instalador, incrustar icono/manifiesto/versión,
#    actualizar dist\ y regenerar dist\SHA256SUMS.txt
powershell -ExecutionPolicy Bypass -File scripts\build.ps1

# 3) Linux: compilar el binario estático musl y crear
#    dist\Rendimiento-1.1.0-linux-x86_64.tar.gz (actualiza SHA256SUMS.txt)
powershell -ExecutionPolicy Bypass -File scripts\build-linux.ps1

# 4) Pruebas de layout de las estructuras Win32 copiadas a mano
cargo test
cargo test --manifest-path installer\Cargo.toml
```

`scripts\build.ps1` usa por defecto el toolchain portátil
`%LOCALAPPDATA%\RustToolchain\toolchain` (se puede cambiar con `-Toolchain` y
`-CargoHome`), descarga **rcedit v2.0.0** en `tools\` comprobando su SHA-256 y
deja en `dist\`:

- `Rendimiento.exe` (widget con icono, manifiesto y versión),
- `Rendimiento-Setup-1.1.0.exe` (instalador con el widget incrustado),
- `SHA256SUMS.txt` (huellas de los archivos de `dist\`, incluido el paquete
  Linux si ya existe).

El script cierra antes cualquier instancia de `Rendimiento.exe` que se ejecute
desde este repositorio (si no, el enlazador no puede reemplazar el ejecutable).

`scripts\build-linux.ps1` compila `linux/` para `x86_64-unknown-linux-musl`
con el enlazador `rust-lld` y el mismo toolchain, y monta el `.tar.gz` con modos
POSIX (0755 para el binario y los scripts). Necesita la biblioteca estándar
`x86_64-unknown-linux-musl` en el toolchain (`rustup target add
x86_64-unknown-linux-musl` con rustup). En Linux también puedes compilar
nativamente con `cargo build --release --manifest-path linux/Cargo.toml`
(ver [docs/LINUX.md](docs/LINUX.md)).

Si solo quieres el widget Windows sin icono incrustado:

```powershell
cargo build --release
# queda en target\release\Rendimiento.exe
```

Requisitos para compilar en Windows:

- Rust estable instalado con [rustup](https://rustup.rs) (o un toolchain
  portátil). Sirve tanto `x86_64-pc-windows-msvc` (el de por defecto en
  Windows) como `x86_64-pc-windows-gnu`, que no necesita Visual Studio Build
  Tools. Este proyecto se compiló con el toolchain GNU de Rust 1.96.0.
- El widget y el instalador no tienen dependencias de terceros; el crate
  `linux/` sí usa los crates citados en [Tecnologías](#tecnologías-y-herramientas)
  (se descargan de crates.io al compilarlo).
- No hace falta ningún SDK ni librería de importación extra: `gdiplus.dll` y
  `pdh.dll` se cargan en tiempo de ejecución.

### Menú contextual (clic derecho)

| Opción | Descripción |
| --- | --- |
| Siempre encima | Mantiene el widget por delante del resto de ventanas. |
| Permitir / Quitar «clic a través» | El ratón ignora el widget. En Windows, el clic derecho sobre el widget sigue abriendo este menú y recupera el widget; en Linux, el widget no recibe clics mientras está activo: usa el icono de la bandeja o vuelve a abrir `Rendimiento`. |
| Iniciar con Windows / Iniciar con la sesión | Registra/desregistra el inicio automático (clave `Run` en Windows; `.desktop` XDG en Linux). |
| Opacidad actual / Más opaco / Más transparente | Muestra la opacidad actual y la ajusta en pasos de ±5 % (como la rueda del ratón). |
| Ajuste fino y valores (20 % a 100 %) | Submenú con pasos de ±1 % (como Mayús + rueda) y 17 valores predefinidos del 100 % al 20 % en pasos de 5 %; el valor actual aparece marcado con ✓. |
| Restablecer posición | Lo devuelve a la esquina superior derecha. |
| Salir | Cierra el widget guardando la configuración. |

## Qué muestra

| Indicador | Origen en Windows | Origen en Linux | Notas |
| --- | --- | --- | --- |
| <img src="docs/icons/cpu.svg" width="22" alt="CPU"> **CPU** | `GetSystemTimes` | `/proc/stat` (línea `cpu`) | Porcentaje global de uso; el anillo cambia de color con la carga (cian < 65 %, ámbar 65–85 %, rojo > 85 %). |
| <img src="docs/icons/ram.svg" width="22" alt="Memoria"> **Memoria** | `GlobalMemoryStatusEx` | `/proc/meminfo` (`MemTotal` y `MemAvailable`) | Porcentaje y «usado de total» en GB. |
| <img src="docs/icons/gpu.svg" width="22" alt="GPU"> **GPU** | Contador PDH `\GPU Engine(*)\Utilization Percentage` | `/sys/class/drm/card*/device/gpu_busy_percent` (driver `amdgpu`) | Windows: se agrupa por motor y se toma el más cargado, como el Administrador de tareas. Linux: solo está disponible con `amdgpu`; en otros drivers la fila se oculta. |
| <img src="docs/icons/red.svg" width="22" alt="Red"> **Red** | `GetIfTable2` | `/proc/net/dev` (excluye `lo`, `veth*` y `docker*`) | Velocidad de subida (`↑`) y bajada (`↓`) en B/s, KB/s o MB/s; suma de interfaces activas. |
| <img src="docs/icons/bateria.svg" width="22" alt="Batería"> **Batería** | `GetSystemPowerStatus` | `/sys/class/power_supply/*` (`type`, `capacity`, `status`) | Porcentaje; en verde mientras carga, en rojo si queda ≤ 20 %. Se oculta si no hay batería. |

## Consumo medido

En la laptop de prueba con Windows (Intel Core i7-10510U, 8 hilos, Windows 11):

| Métrica | Valor medido |
| --- | --- |
| Memoria en reposo (working set) | ~19–23 MB (≈ 8 MB privados; el resto es la DLL de GDI+ compartida) |
| CPU en reposo | ~10–20 ms por segundo (≈ 0,1–0,2 % de un núcleo; menos del 0,03 % del total en 8 hilos) |
| Picos al arrancar | ~1 s de CPU la primera vez (inicializa PDH y GDI+) |
| Tamaño del widget | 385 KB (393 728 bytes, con icono y manifiesto) |
| Tamaño del instalador | 731 KB (748 544 bytes, con el widget incrustado) |
| Frecuencia de muestreo | 1 Hz + animación de 0,25 s (6 fotogramas) solo cuando cambia algo visible |

> Medido en la laptop de prueba (Intel Core i7-10510U, 8 hilos, Windows 11
> 25H2, pantalla al 125 %). Puedes comprobarlo con
> `Get-Process Rendimiento | Select-Object WorkingSet64, PrivateMemorySize64, CPU`.

En Linux, el binario estático ocupa 1 207 616 bytes (1,15 MiB) y el paquete
completo 586 292 bytes (573 KB); se comprobó su funcionamiento en Linux Mint
22.3 Cinnamon (X11) en una máquina virtual, sin medición formal de consumo.

## Configuración

Windows: `%APPDATA%\RendimientoWidget\config.ini`  
Linux: `$XDG_CONFIG_HOME/rendimiento-widget/config.ini` (normalmente
`~/.config/rendimiento-widget/config.ini`)

```ini
x=1487
y=18
opacity=0.800
topmost=1
```

La opacidad va de **0,20 a 1,00 (20 % – 100 %)**; cualquier valor fuera de ese
rango se ajusta al límite. Se cambia con la rueda del ratón (±5 %, o ±1 % con
Mayús) o desde el menú contextual (botones ±5 %, pasos finos de ±1 % y valores
predefinidos de 100 % a 20 % en pasos de 5 %). Borra el archivo para volver a
los valores por defecto. En Windows, el instalador y el desinstalador conservan
este archivo salvo que pidas borrarlo (`--purge-config` o respondiendo *No* en
la confirmación del desinstalador); en Linux, `uninstall.sh --purge`.

## Estructura del proyecto

```
rendimiento-widget/
├─ Cargo.toml                  Widget para Windows (crate principal)
├─ LICENSE                     PolyForm Noncommercial 1.0.0
├─ README.md
├─ SECURITY.md                 Política de seguridad
├─ src/                        Widget Windows (sin dependencias)
│  ├─ main.rs                  Ventana por capas, bucle de mensajes, animación, menú y bandeja
│  ├─ metrics.rs               CPU, RAM, GPU (PDH), red y batería
│  ├─ render.rs                Dibujo GDI+ sobre DIB premultiplicado
│  ├─ gdiplus.rs               Declaraciones de GDI+
│  ├─ ffi.rs                   Declaraciones Win32 / PDH / IP Helper / Registro
│  ├─ config.rs                Configuración persistente
│  └─ autostart.rs             Inicio automático con Windows
├─ installer/                  Instalador y desinstalador Windows (crate independiente)
│  ├─ Cargo.toml
│  └─ src/{main.rs, ffi.rs}
├─ linux/                      Widget para Linux (crate independiente, X11)
│  ├─ Cargo.toml
│  ├─ src/
│  │  ├─ main.rs               Ventana X11 ARGB, arrastre, rueda, menú, instancia única
│  │  ├─ menu.rs               Menú contextual propio y submenú de opacidad (100→20 %)
│  │  ├─ render.rs             Dibujo por software con tiny-skia y ab_glyph
│  │  ├─ tray.rs               Icono de bandeja XEmbed
│  │  ├─ metrics.rs            /proc y /sys (CPU, RAM, GPU amdgpu, red, batería)
│  │  ├─ config.rs             config.ini y rutas XDG
│  │  └─ autostart.rs          Inicio automático XDG (.desktop)
│  └─ packaging/               install.sh, uninstall.sh, .desktop.in, icono SVG, LEEME.txt
├─ assets/
│  ├─ rendimiento.ico          Icono multi-resolución (16–256 px)
│  └─ app.manifest             DPI PerMonitorV2, Common Controls v6, asInvoker
├─ scripts/
│  ├─ make-icon.ps1            Genera el icono de Windows con System.Drawing
│  ├─ build.ps1                Compila Windows, aplica rcedit y actualiza dist\
│  └─ build-linux.ps1          Compila Linux (musl) y crea el .tar.gz
├─ docs/
│  ├─ icon.png, preview.png    Icono y captura de ejemplo
│  ├─ icons/                   Iconos SVG de tecnologías, herramientas e indicadores
│  ├─ USUARIO.md               Guía de usuario
│  ├─ INSTALACION.md           Instalación y compilación en Windows
│  ├─ LINUX.md                 Guía de Linux
│  └─ PUBLICAR.md              Publicación en GitHub, licencia y credenciales
└─ dist/
   ├─ Rendimiento.exe                              Widget listo para usar (Windows)
   ├─ Rendimiento-Setup-1.1.0.exe                  Instalador (Windows)
   ├─ Rendimiento-1.1.0-linux-x86_64.tar.gz        Paquete para Linux
   └─ SHA256SUMS.txt                               Huellas SHA-256 de los tres archivos
```

## Cómo funciona (resumen técnico)

### Windows

1. Se crea una ventana `WS_POPUP` con `WS_EX_LAYERED | WS_EX_TOOLWINDOW |
   WS_EX_NOACTIVATE` (no aparece en la barra de tareas ni roba el foco).
2. La capa estática se pinta una vez en un DIB de 32 bits con alfa
   premultiplicado usando GDI+ en modo *antialias* (formas, degradados,
   sombra por capas y texto) y se guarda en memoria. Cada fotograma empieza
   copiándola y dibuja encima solo el arco de CPU, los rellenos de las
   barras, la batería y las cifras; se presenta con `UpdateLayeredWindow`,
   lo que da transparencia real por píxel.
3. Un temporizador de 1 segundo toma la muestra; si algún valor visible
   cambia, se lanza una animación *ease-out* de 0,25 s con un temporizador de
   45 ms que se destruye al acabar. Si lo único que cambia son las cifras de
   red, se repinta una sola vez sin animación. Si nada visible cambia, no se
   redibuja.
4. `gdiplus.dll` y `pdh.dll` se cargan dinámicamente (`LoadLibraryW` +
   `GetProcAddress`), así que el enlazado solo necesita las import libs
   básicas de Windows y funciona igual con el toolchain GNU que con MSVC.
5. El icono (`assets/rendimiento.ico`) se incrusta como recurso del ejecutable
   con rcedit y se carga en tiempo de ejecución con `LoadImageW`; el mismo
   recurso usan las ventanas, la bandeja del sistema, los accesos directos y
   el instalador.
6. El instalador es un ejecutable independiente que lleva el widget
   incrustado (`include_bytes!`). Copia los archivos a
   `%LOCALAPPDATA%\Programs\Rendimiento`, crea los accesos directos con
   `IShellLinkW`/`IPersistFile`, escribe la entrada de *Aplicaciones
   instaladas* en `HKCU` y, al desinstalar, se copia a `%TEMP%` para poder
   borrarse a sí mismo y a la carpeta de instalación.
7. **Instancia única**: un socket Unix por usuario
   (`$XDG_RUNTIME_DIR/rendimiento-widget-<uid>.sock`, o `/tmp`) recibe el aviso
   de una segunda instancia, que la primera atiende desactivando «clic a
   través», subiendo el widget y abriendo el menú.

### Linux

1. Se conecta al servidor X11 con `x11rb` y crea una ventana *override-redirect*
   de 32 bits con visual ARGB (si el servidor no ofrece visual ARGB, usa el
   visual raíz y pinta la tarjeta sobre fondo oscuro). Marca
   `_NET_WM_STATE_ABOVE`, `_SKIP_TASKBAR` y `_SKIP_PAGER`, y la sube
   periódicamente si «Siempre encima» está activo.
2. `tiny-skia` dibuja la tarjeta, el anillo, las barras, los textos (con
   `ab_glyph` y fuentes DejaVu/Noto/Liberation) y los menús en un búfer ARGB
   que se envía con `PutImage`.
3. El menú contextual y el submenú son ventanas emergentes propias con
   `grab_pointer`; el icono de la bandeja es una ventana XEmbed que se vuelve a
   acoplar si el panel la destruye.
4. «Clic a través» vacía la región de entrada con la extensión SHAPE
   (`ShapeInput`); el estado no se guarda en la configuración.
5. Las métricas se leen de `/proc` y `/sys` una vez por segundo. El inicio
   automático escribe `$XDG_CONFIG_HOME/autostart/rendimiento-widget.desktop`
   con la ruta absoluta del ejecutable actual.
6. El bucle de eventos sondea X11 cada 8 ms y duerme el resto; no hay hilos
   adicionales, ni GTK/Qt, ni D-Bus, ni código de red.

## Notas

- **GPU**: en Windows se lee del contador de rendimiento de Windows (WDDM 2.0
  o superior); si el equipo no lo expone, verás CPU, memoria, red y batería.
  En Linux solo se lee `gpu_busy_percent` del driver `amdgpu`; con otros
  drivers la fila de GPU se oculta.
- **«Clic a través» en Windows** (sin atajos de teclado): tienes varias vías:
  1. **Clic derecho sobre el propio widget**: siempre abre el menú contextual;
     si el «clic a través» estaba activo, además lo desactiva de inmediato
     para que puedas volver a moverlo y editarlo.
  2. **Icono de la bandeja del sistema**: clic derecho → *Quitar «clic a
     través» (recuperar widget)*, o **doble clic** en el icono.
  3. **Abrir otra vez `Rendimiento.exe`**: la copia nueva no se duplica, solo
     le pide a la que está en marcha que salga del modo «clic a través» y
     vuelva al frente.
  4. **Reiniciar el widget**: el estado «clic a través» nunca se guarda.
  Al activar el modo, el icono de la bandeja muestra además un aviso
  recordando cómo recuperarlo (si Windows tiene las notificaciones activas).
- **«Clic a través» en Linux**: mientras está activo, todos los clics
  atraviesan el widget. Para recuperarlo: pulsa en el icono de la bandeja
  (abre el menú; elige *Quitar «clic a través» (recuperar widget)*), vuelve a
  ejecutar `Rendimiento` (lo recupera, lo trae al frente y abre el menú) o
  reinicia el widget (el modo no se guarda).
- **Rueda del ratón (Windows)**: en algunos equipos Windows solo envía la
  rueda a la ventana activa; en ese caso usa el menú contextual, que siempre
  está disponible con clic derecho.
- **Wayland (Linux)**: la versión Linux usa X11 directamente. En Wayland
  puede ejecutarse a través de XWayland, pero la posición, «siempre encima» y
  la bandeja XEmbed dependen del compositor; para la experiencia completa usa
  una sesión X11 (Xorg).

## Verificar la descarga y confiar en el ejecutable

El código fuente es público y cualquiera puede compilarlo. Cada versión
publicada incluye `SHA256SUMS.txt` con las huellas del instalador, del widget
portátil y del paquete Linux. Guárdalo junto a los archivos descargados y
compruébalos.

En Windows (PowerShell):

```powershell
Get-Content .\SHA256SUMS.txt
Get-ChildItem .\Rendimiento.exe, .\Rendimiento-Setup-1.1.0.exe |
  ForEach-Object { "$((Get-FileHash $_ -Algorithm SHA256).Hash.ToLower())  $($_.Name)" }
```

En Linux:

```bash
sha256sum -c SHA256SUMS.txt   # para los archivos presentes en la carpeta
sha256sum Rendimiento-1.1.0-linux-x86_64.tar.gz
```

Las huellas deben coincidir exactamente con `SHA256SUMS.txt`. Si alguna no
coincide, no ejecutes el archivo. Huellas de la versión 1.1.0 incluidas en
`dist/SHA256SUMS.txt`:

```text
a896b48886429ed3dd2e93d1fed7eba4c3d3a622a54ce99a9cfdab2b566450c0  Rendimiento.exe
8c09239d75a0f210c14f28652baab65e21f3da45eafc7ab967166fe42b7d969e  Rendimiento-Setup-1.1.0.exe
69495f77936b29f326f1fbbfcc5b862c5284001108ae0abbab1c211f3ac69588  Rendimiento-1.1.0-linux-x86_64.tar.gz
```

Si compilas tú mismo los ejecutables, las huellas pueden variar ligeramente
(versión exacta de Rust, enlazador y recursos incrustados). Lo importante es
que el archivo que uses salga de una compilación del código publicado o de una
*Release* cuyo `SHA256SUMS.txt` coincida.

- **Sin secretos**: el repositorio no contiene claves privadas, tokens ni
  contraseñas. Las credenciales de confianza que se publican son públicas: la
  huella SHA-256 de los archivos, la licencia, la identidad del autor y,
  cuando las generes, las claves **públicas** SSH/GPG y sus huellas (ver
  [docs/PUBLICAR.md](docs/PUBLICAR.md)).
- **Firma de código**: ni el widget ni el instalador de Windows están firmados
  con Authenticode (los certificados son de pago), por lo que SmartScreen puede
  avisar la primera vez. Verifica el SHA-256 o compílalos tú mismo. El binario
  Linux no está firmado con GPG; verifica su SHA-256.
- **Privacidad**: el programa no tiene código de red, no envía telemetría y no
  pide permisos de administrador ni `sudo`. En Windows solo escribe
  `config.ini` en tu perfil y, si lo activas, la entrada `RendimientoWidget`
  de la clave `Run` del usuario; el instalador añade —solo para tu usuario— la
  carpeta `%LOCALAPPDATA%\Programs\Rendimiento`, los accesos directos del menú
  Inicio (y del escritorio si lo eliges) y la entrada `RendimientoWidget` en
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall`. En Linux el
  widget escribe `~/.config/rendimiento-widget/config.ini` y, si lo activas,
  `~/.config/autostart/rendimiento-widget.desktop`; `install.sh` copia el
  binario, el lanzador, el icono y la licencia en `~/.local`. Todo se deshace
  al desinstalar.

## Licencia

**PolyForm Noncommercial 1.0.0** © 2026 Juan Gabriel Soto
([@juan5440](https://github.com/juan5440)). Consulta [LICENSE](LICENSE).

- El código fuente es público (*source-available*), pero **no es software
  libre ni código abierto** según la OSI: la licencia PolyForm Noncommercial
  1.0.0 permite usar, copiar, modificar y redistribuir el programa para
  **cualquier fin no comercial** (uso personal, investigación, estudio,
  organizaciones sin ánimo de lucro, instituciones educativas y organismos
  públicos, entre otros), conservando la licencia y el aviso `Required Notice`.
- **Uso comercial con autorización**: cualquier uso con fines comerciales
  (integrarlo en un producto o servicio que se vende, revenderlo, prestar
  servicios comerciales basados en él, etc.) **requiere autorización previa y
  por escrito del autor**. Para pedir una licencia comercial escribe a
  `juansoto1.4.94@gmail.com` indicando el uso previsto.
- La versión **1.0.0**, ya publicada, se distribuyó bajo licencia MIT; quien
  la haya obtenido puede seguir usando esa copia según MIT. A partir de la
  versión **1.1.0** se aplica PolyForm Noncommercial 1.0.0.
- Los iconos de terceros en `docs/icons/` tienen sus propias licencias y marcas
  (ver [docs/icons/LEEME.md](docs/icons/LEEME.md)); los iconos propios de la
  aplicación y de los indicadores forman parte del proyecto.

Para vulnerabilidades, consulta [SECURITY.md](SECURITY.md).
