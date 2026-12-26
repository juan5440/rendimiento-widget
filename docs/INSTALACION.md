# Guía de instalación · Rendimiento (Windows)

Cómo instalar, verificar, actualizar y desinstalar **Rendimiento** en Windows,
y cómo compilarlo desde el código fuente. Para Linux, consulta
[LINUX.md](LINUX.md).

- Si solo quieres aprender a usarlo: [USUARIO.md](USUARIO.md).
- Si quieres publicar el proyecto en GitHub y revisar la licencia:
  [PUBLICAR.md](PUBLICAR.md).
- Licencia del proyecto: **PolyForm Noncommercial 1.0.0** (ver
  [LICENSE](../LICENSE)).

## 1. Requisitos

| | Mínimo |
| --- | --- |
| Sistema operativo | Windows 10 o Windows 11 de 64 bits (probado en Windows 11 25H2) |
| Arquitectura | x64 (`x86_64`) |
| Permisos | Usuario normal (sin administrador) |
| Espacio en disco | ~1,2 MB instalado (widget + desinstalador) + ~1 KB de configuración |
| Memoria | ~8 MB privados (~20 MB de *working set* con GDI+ compartida) |
| Otros | Ninguno: no instala servicios, controladores ni redistribuibles |

## 2. Instalar con el instalador (recomendado)

### 2.1. Descargar

Abre la página de versiones publicada:
<https://github.com/juan5440/rendimiento-widget/releases/latest>

Descarga el instalador y, si quieres verificar la descarga, el archivo de
huellas:

- `Rendimiento-Setup-1.1.0.exe` (instalador; 748 544 bytes, ~731 KB)
- `SHA256SUMS.txt` (huellas SHA-256 del widget, del instalador y del paquete
  Linux)

En la misma *Release* están también `Rendimiento.exe` (versión portátil,
apartado 3) y `Rendimiento-1.1.0-linux-x86_64.tar.gz` (paquete para Linux,
ver [LINUX.md](LINUX.md)).

### 2.2. Verificar la descarga (recomendado)

Abre PowerShell en la carpeta donde hayas descargado los archivos:

```powershell
Get-Content .\SHA256SUMS.txt
Get-FileHash .\Rendimiento-Setup-1.1.0.exe -Algorithm SHA256 | ForEach-Object { $_.Hash.ToLower() }
```

La huella del instalador debe coincidir con su línea en `SHA256SUMS.txt`. Las
huellas de la versión 1.1.0 incluidas en `dist/SHA256SUMS.txt` son:

```text
a896b48886429ed3dd2e93d1fed7eba4c3d3a622a54ce99a9cfdab2b566450c0  Rendimiento.exe
8c09239d75a0f210c14f28652baab65e21f3da45eafc7ab967166fe42b7d969e  Rendimiento-Setup-1.1.0.exe
69495f77936b29f326f1fbbfcc5b862c5284001108ae0abbab1c211f3ac69588  Rendimiento-1.1.0-linux-x86_64.tar.gz
```

Si no coincide, no ejecutes el archivo y vuelve a descargarlo de la fuente
oficial. Puedes quitar la marca de Internet (bloqueo de zona) del archivo
descargado con:

```powershell
Unblock-File .\Rendimiento-Setup-1.1.0.exe
```

> **Aviso de SmartScreen.** Como ni el instalador ni el widget están firmados
> con un certificado de código (son de pago), Windows puede mostrar «Windows ha
> protegido su PC». Pulsa *Más información* → *Ejecutar de todas formas* una
> sola vez, **después** de comprobar el SHA-256. Si el archivo procede de la
> *Release* oficial y la huella coincide, es seguro. El código fuente es
> público y se puede compilar uno mismo (apartado 4).

### 2.3. Ejecutar el instalador

Haz doble clic en `Rendimiento-Setup-1.1.0.exe`. Se abre una ventana con el
icono de la aplicación y tres casillas (marcadas por defecto):

| Casilla | Qué hace |
| --- | --- |
| **Iniciar con Windows (recomendado)** | Escribe el valor `RendimientoWidget` en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` para que el widget arranque al iniciar sesión. |
| **Crear un acceso directo en el escritorio** | Crea `Rendimiento.lnk` en tu escritorio (con el icono de la aplicación). |
| **Abrir Rendimiento al terminar la instalación** | Inicia el widget al completar la instalación. |

Pulsa **Instalar**. El instalador no pide permisos de administrador y hace,
solo para tu usuario:

1. Si el widget está en marcha, lo cierra (primero con `WM_CLOSE`; si no
   responde, lo termina) para poder actualizar sus archivos.
2. Crea `%LOCALAPPDATA%\Programs\Rendimiento\` y copia allí `Rendimiento.exe`
   (el widget con su icono, manifiesto y versión) y una copia del propio
   instalador como `RendimientoSetup.exe` (el desinstalador).
3. Crea el acceso directo `Rendimiento.lnk` en el menú Inicio (y en el
   escritorio si la casilla está marcada), apuntando a
   `%LOCALAPPDATA%\Programs\Rendimiento\Rendimiento.exe`.
4. Registra la aplicación en **Configuración → Aplicaciones → Aplicaciones
   instaladas** (clave
   `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\RendimientoWidget`).
5. Activa o quita *Iniciar con Windows* según la casilla.
6. Si la casilla *Abrir Rendimiento al terminar* está marcada, inicia el
   widget. Si no, muestra un aviso de instalación completada y puedes cerrar
   el instalador.

Al abrirse, el instalador ya indica si Rendimiento está instalado; en ese caso
el botón principal pasa a ser **Reinstalar** y se activa **Desinstalar**.

### 2.4. Instalación desatendida y opciones de línea de comandos

| Opción | Efecto |
| --- | --- |
| `--silent` (también `-s` o `/s`) | Instala sin interfaz ni mensajes. Usa las casillas por defecto (inicio con Windows, acceso directo en el escritorio y abrir al terminar). |
| `--no-autostart` | No activa *Iniciar con Windows* (si estaba activo, lo quita). |
| `--no-desktop` | No crea el acceso directo del escritorio (si existía, lo quita). |
| `--no-run` | No abre el widget al terminar. |
| `--uninstall` | Desinstala. Muestra una confirmación con tres opciones: *Sí* (conservar configuración), *No* (borrar también la configuración) o *Cancelar*. |
| `--purge-config` | Con `--uninstall`, borra también `%APPDATA%\RendimientoWidget`. |
| `--uninstall --silent` | Desinstalación desatendida; conserva la configuración salvo que se añada `--purge-config`. |

Ejemplos:

```powershell
# Instalar sin interfaz, sin inicio automático y sin abrir el widget
.\Rendimiento-Setup-1.1.0.exe --silent --no-autostart --no-desktop --no-run

# Desinstalar sin interfaz conservando la configuración
& "$env:LOCALAPPDATA\Programs\Rendimiento\RendimientoSetup.exe" --uninstall --silent

# Desinstalar sin interfaz y borrando también la configuración
& "$env:LOCALAPPDATA\Programs\Rendimiento\RendimientoSetup.exe" --uninstall --silent --purge-config
```

El proceso devuelve código `0` si todo fue bien y `1` si hubo algún error. La
desinstalación se hace en dos fases: el desinstalador se copia a
`%TEMP%\RendimientoUninstall-<pid>.exe`, se relanza desde ahí para poder borrar
también `RendimientoSetup.exe` de la carpeta de instalación y, al terminar,
programa una tarea oculta de `cmd.exe` que borra esa copia temporal.

### 2.5. Primer arranque

Al abrir el widget aparece la tarjeta arriba a la derecha del escritorio y un
icono propio en la bandeja del sistema (en Windows 11, dentro de la flecha `^`;
puedes arrastrarlo a la barra de tareas para tenerlo siempre visible).

Configuración inicial:

- **Movimiento**: arrastra el widget con el botón izquierdo.
- **Opacidad (20 % a 100 %)**: rueda del ratón (±5 %), Mayús + rueda (±1 %) o
  menú contextual (clic derecho) → *Ajuste fino y valores (20 % a 100 %)*.
- **Inicio automático**: clic derecho → *Iniciar con Windows*, o vuelve a
  ejecutar el instalador. Se guarda en
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, valor
  `RendimientoWidget`.
- **Posición y opacidad**: se guardan en
  `%APPDATA%\RendimientoWidget\config.ini` al salir (o al cambiarlas).
- **Sin atajos de teclado**: desde la 1.1.0 no hay atajos globales; todo se
  maneja con el ratón.

### 2.6. Actualizar

1. Descarga el instalador de la versión nueva y verifica su SHA-256.
2. Ejecútalo. Si el widget está en marcha, el instalador lo cierra solo,
   reemplaza `Rendimiento.exe` y `RendimientoSetup.exe`, conserva tus accesos
   directos, el inicio con Windows y la configuración, y vuelve a abrir el
   widget.
3. La configuración es compatible entre versiones 1.x. Si una versión futura
   cambiara el formato, se indicaría en las notas de la *Release*.

No hace falta desinstalar antes de actualizar. Al actualizar desde la 1.0.0,
`config.ini` se conserva tal cual: la 1.1.0 admite opacidades desde el 20 %
(la 1.0.0 tenía un mínimo del 35 %) y cualquier valor fuera del rango
20–100 % se ajusta al límite.

### 2.7. Desinstalar

Desde **Configuración → Aplicaciones → Aplicaciones instaladas → Rendimiento →
Desinstalar**, desde el botón **Desinstalar** del instalador, o con
`RendimientoSetup.exe --uninstall`. Se pide confirmación:

- **Sí**: desinstala y conserva la configuración (posición, opacidad y
  «siempre encima»).
- **No**: desinstala y borra también `%APPDATA%\RendimientoWidget\`.
- **Cancelar**: no hace nada.

La desinstalación cierra el widget, borra los accesos directos del menú Inicio
y del escritorio, elimina `Rendimiento.exe` y `RendimientoSetup.exe`, quita el
valor `RendimientoWidget` de la clave `Run` y borra la clave
`RendimientoWidget` de *Aplicaciones instaladas*. Si la carpeta
`%LOCALAPPDATA%\Programs\Rendimiento` queda vacía, también se elimina. Solo se
toca la configuración si eliges borrarla.

## 3. Ejecutar sin instalar (portátil)

1. Descarga `Rendimiento.exe` y `SHA256SUMS.txt` de la última *Release* (o
   cópialos de `dist/` si tienes el proyecto en local).
2. Verifica la huella:

   ```powershell
   (Get-FileHash .\Rendimiento.exe -Algorithm SHA256).Hash.ToLower()
   Get-Content .\SHA256SUMS.txt
   ```

   La huella del widget en la versión 1.1.0 es
   `a896b48886429ed3dd2e93d1fed7eba4c3d3a622a54ce99a9cfdab2b566450c0`.
3. Colócalo en una carpeta estable (por ejemplo `%LOCALAPPDATA%\Programs\Rendimiento\`)
   y ábrelo con doble clic. No lo dejes en Descargas si vas a activar *Iniciar
   con Windows*.

La versión portátil no crea accesos directos ni aparece en *Aplicaciones
instaladas*. Lo único que escribe es `config.ini` y, si activas *Iniciar con
Windows* desde el menú, el valor `RendimientoWidget` de la clave `Run`. Para
"desinstalarla": desactiva *Iniciar con Windows* en el menú, sal del widget,
borra el ejecutable y, si quieres, `%APPDATA%\RendimientoWidget\`.

> **Aviso de SmartScreen.** Igual que con el instalador: el ejecutable portátil
> no está firmado con un certificado de código. Verifica el SHA-256, usa
> `Unblock-File .\Rendimiento.exe` si hace falta y pulsa *Más información* →
> *Ejecutar de todas formas*.

## 4. Compilar desde el código fuente

La versión de Windows se compila con `scripts\build.ps1`. La de Linux tiene
sus propios pasos (`scripts\build-linux.ps1` o compilación nativa en Linux),
descritos en [LINUX.md](LINUX.md#14-compilar-desde-el-código-fuente).

### 4.1. Requisitos

- Windows 10/11 x64.
- Rust estable con Cargo. La forma más sencilla es instalar
  [rustup](https://rustup.rs) y aceptar el toolchain por defecto
  `x86_64-pc-windows-msvc` (necesita *Visual Studio Build Tools* con el
  componente *Desktop development with C++*) o añadir el toolchain
  `x86_64-pc-windows-gnu`, que no necesita Visual Studio:

  ```powershell
  rustup toolchain install stable-x86_64-pc-windows-gnu
  rustup run stable-x86_64-pc-windows-gnu cargo --version
  ```

- **El widget y el instalador de Windows no tienen dependencias externas de
  Rust**: no declaran crates en `Cargo.toml`; no hay que descargar nada de
  crates.io. El crate `linux/` sí usa crates de terceros fijados en
  `linux/Cargo.lock` (`x11rb`, `tiny-skia`, `ab_glyph`, `libc` y sus
  dependencias), que se descargan de crates.io al compilarlo.
- PowerShell 5.1 o superior para los scripts de `scripts/`.
- Para incrustar icono, manifiesto y versión, `scripts/build.ps1` descarga
  **rcedit v2.0.0** (un único ejecutable independiente) en `tools/` y
  comprueba su SHA-256:
  `3e7801db1a5edbec91b49a24a094aad776cb4515488ea5a4ca2289c400eade2a`.
- Este proyecto se compiló y probó con **Rust 1.96.0**
  (`x86_64-pc-windows-gnu`, y `x86_64-unknown-linux-musl` para Linux).
  Versiones estables recientes de Rust también deberían funcionar (el código
  Windows usa `offset_of!`, disponible desde Rust 1.77).

### 4.2. Compilación completa con `scripts\build.ps1` (recomendada)

Desde la carpeta `rendimiento-widget/`:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build.ps1
```

El script:

1. Comprueba que la versión de `Cargo.toml` y la de `installer\Cargo.toml`
   coinciden (`1.1.0`) y cierra cualquier `Rendimiento.exe` que se ejecute
   desde este repositorio (si no, el enlazador no puede reemplazarlo).
2. Compila el widget con `cargo build --release`.
3. Aplica rcedit a `target\release\Rendimiento.exe`: icono
   `assets\rendimiento.ico`, manifiesto `assets\app.manifest` (DPI
   *PerMonitorV2*, Common Controls v6, `asInvoker`) y versión `1.1.0.0` con
   sus textos.
4. Copia el widget ya decorado a `installer\payload\Rendimiento.exe` (carga
   útil que el instalador incrusta con `include_bytes!`) y compila el
   instalador en `installer\`.
5. Aplica rcedit al instalador (mismo icono y manifiesto, versión y textos
   propios).
6. Copia los resultados a `dist\`:
   - `dist\Rendimiento.exe`
   - `dist\Rendimiento-Setup-1.1.0.exe`
7. Regenera `dist\SHA256SUMS.txt` con las huellas de los archivos de `dist\`
   (incluido `Rendimiento-1.1.0-linux-x86_64.tar.gz` si ya existe).

Por defecto usa el toolchain portátil
`%LOCALAPPDATA%\RustToolchain\toolchain` y `CARGO_HOME` en
`%LOCALAPPDATA%\RustToolchain\cargo-home` (antepone al `PATH` la carpeta
`self-contained` del enlazador GNU). Si tienes Rust instalado con rustup, pasa
tus rutas:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build.ps1 `
  -Toolchain "$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu" `
  -CargoHome "$env:USERPROFILE\.cargo"
```

Para regenerar solo el icono (por ejemplo si cambias el diseño de
`scripts\make-icon.ps1`):

```powershell
powershell -ExecutionPolicy Bypass -File scripts\make-icon.ps1
# crea assets\rendimiento.ico (fotogramas PNG de 16, 24, 32, 48, 64, 128 y 256 px)
# y docs\icon.png (vista previa de 256 px)
```

### 4.3. Pruebas y compilación manual

```powershell
# Pruebas de las estructuras Win32 copiadas a mano (layout de 64 bits)
cargo test                              # widget: 2 pruebas
cargo test --manifest-path installer\Cargo.toml   # instalador: 1 prueba

# Compilación optimizada del widget (sin icono ni manifiesto incrustados)
cargo build --release
# -> target\release\Rendimiento.exe

# Compilación optimizada del instalador (necesita antes installer\payload\Rendimiento.exe)
cargo build --release --manifest-path installer\Cargo.toml
# -> installer\target\release\RendimientoSetup.exe
```

`scripts\build.ps1` es la forma recomendada porque, además de compilar,
incrusta el icono, el manifiesto y la versión. Si compilas a mano y quieres
hacerlo tú mismo:

```powershell
$rcedit = ".\tools\rcedit-x64.exe"   # rcedit v2.0.0 ya verificado por build.ps1
& $rcedit .\target\release\Rendimiento.exe `
  --set-icon .\assets\rendimiento.ico `
  --application-manifest .\assets\app.manifest `
  --set-file-version 1.1.0.0 --set-product-version 1.1.0.0 `
  --set-version-string "ProductName" "Rendimiento" `
  --set-version-string "FileDescription" "Widget de rendimiento para Windows 11" `
  --set-version-string "CompanyName" "Juan Gabriel Soto" `
  --set-version-string "LegalCopyright" "Copyright (c) 2026 Juan Gabriel Soto" `
  --set-version-string "OriginalFilename" "Rendimiento.exe"
```

> Si `Rendimiento.exe` está en ejecución, el enlazador no puede sobrescribirlo
> («Acceso denegado»). Cierra el widget antes de compilar.

### 4.4. Estructura de la compilación

El repositorio contiene tres crates independientes: el crate raíz
(`Cargo.toml`) para el widget `Rendimiento.exe`, `installer/` para el
instalador `RendimientoSetup.exe` y `linux/` para el widget de Linux
(`Rendimiento` para X11):

- `installer/` tiene su propio `[workspace]` y `Cargo.toml`. El widget va
  incrustado como bytes en `installer/payload/Rendimiento.exe` (generado por
  `scripts/build.ps1` y no versionado).
- `linux/` tiene su propio `[workspace]`, `Cargo.toml` y `Cargo.lock`; se
  explica en [LINUX.md](LINUX.md).

| Archivo | Función |
| --- | --- |
| `src/main.rs` | Ventana por capas, bucle de mensajes, animación, menú, bandeja, carga del icono y gancho de ratón. |
| `src/metrics.rs` | CPU (`GetSystemTimes`), RAM (`GlobalMemoryStatusEx`), GPU (PDH), red (`GetIfTable2`) y batería (`GetSystemPowerStatus`). |
| `src/render.rs` | Dibujo con GDI+ sobre un DIB premultiplicado, caché de la capa estática y animación. |
| `src/gdiplus.rs` | Declaraciones y carga dinámica de GDI+. |
| `src/ffi.rs` | Estructuras y funciones de Win32, PDH, IP Helper, Registro y bandeja. |
| `src/config.rs` | Lectura/escritura de `config.ini`. |
| `src/autostart.rs` | Clave `Run` del usuario para el inicio con Windows. |
| `installer/src/main.rs` | Instalador/desinstalador: interfaz Win32, copia de archivos, accesos directos COM (`IShellLinkW`), Registro, cierre del widget en marcha, desinstalación diferida y modo silencioso. |
| `installer/src/ffi.rs` | Declaraciones mínimas de Win32, COM, GDI y Registro para el instalador. |
| `assets/rendimiento.ico` | Icono multi-resolución (16, 24, 32, 48, 64, 128 y 256 px, fotogramas PNG). |
| `assets/app.manifest` | Manifiesto común: DPI *PerMonitorV2*, Common Controls v6, `asInvoker`, compatibilidad Windows 10/11. |
| `scripts/make-icon.ps1` | Dibuja el icono con `System.Drawing` y genera el `.ico` y `docs/icon.png`. |
| `scripts/build.ps1` | Compila el widget y el instalador de Windows, aplica rcedit y actualiza `dist\` y `dist\SHA256SUMS.txt`. |
| `scripts/build-linux.ps1` | Compila el crate `linux/` para `x86_64-unknown-linux-musl` y crea `dist\Rendimiento-1.1.0-linux-x86_64.tar.gz`. |
| `linux/` | Crate independiente del widget para Linux (X11): ver [LINUX.md](LINUX.md). |
| `docs/icons/` | Iconos SVG de tecnologías, herramientas e indicadores del README (ver `docs/icons/LEEME.md`). |

### 4.5. Verificación de la compilación

- `cargo test` debe terminar con `2 passed` y
  `cargo test --manifest-path installer\Cargo.toml` con `1 passed`.
- `cargo test --manifest-path linux/Cargo.toml` debe terminar con `4 passed`
  (requiere el código de `linux/`, ver [LINUX.md](LINUX.md)).
- Ejecuta `dist\Rendimiento.exe` y comprueba que aparece el widget con su icono
  en la bandeja, que CPU/RAM/GPU/red/batería se actualizan, y que el menú
  contextual (sin atajos de teclado), la bandeja y el modo «clic a través»
  funcionan, con opacidad de 20 % a 100 %.
- Ejecuta `dist\Rendimiento-Setup-1.1.0.exe`, instala, comprueba los accesos
  directos, la entrada en *Aplicaciones instaladas* (versión `1.1.0`) y el
  icono; después desinstala y comprueba que no quedan archivos ni claves.
- El tamaño típico es 393 728 bytes (~385 KB) para el widget y 748 544 bytes
  (~731 KB) para el instalador.
- Las huellas de una recompilación propia pueden no ser idénticas a las de
  `dist/SHA256SUMS.txt` (dependen de la versión exacta de Rust y del enlazador).
  Lo que importa es que el archivo publicado coincida con su huella y que la
  compilación propia salga del mismo código fuente.

## 5. Rutas y cambios en el sistema

| Elemento | Instalador (por usuario) | Portátil |
| --- | --- | --- |
| Programa | `%LOCALAPPDATA%\Programs\Rendimiento\Rendimiento.exe` | Donde lo coloques |
| Desinstalador | `%LOCALAPPDATA%\Programs\Rendimiento\RendimientoSetup.exe` | No hay |
| Acceso directo del menú Inicio | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Rendimiento.lnk` | No se crea |
| Acceso directo del escritorio (opcional) | `<Escritorio del usuario>\Rendimiento.lnk` | No se crea |
| Configuración | `%APPDATA%\RendimientoWidget\config.ini` | Igual |
| Inicio automático (opcional) | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` → valor `RendimientoWidget` | Igual |
| *Aplicaciones instaladas* | `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\RendimientoWidget` | Ninguna |
| Carpeta temporal al desinstalar | `%TEMP%\RendimientoUninstall-<pid>.exe` (se borra sola) | Ninguna |
| Servicios / drivers / tareas programadas | Ninguno | Ninguno |
| Otros | Nada más | Nada más |

Valores de la clave de desinstalación: `DisplayName` (`Rendimiento`),
`DisplayVersion` (`1.1.0`), `Publisher` (`Juan Gabriel Soto`), `DisplayIcon`
(ruta del widget, índice 0), `InstallLocation`, `UninstallString`
(`"...\RendimientoSetup.exe" --uninstall`), `QuietUninstallString`
(`"...\RendimientoSetup.exe" --uninstall --silent`), `HelpLink`,
`URLInfoAbout`, `NoModify` = 1, `NoRepair` = 1 y `EstimatedSize` (KB).

En Linux, las rutas son `~/.local/bin/Rendimiento`,
`~/.local/share/applications/rendimiento-widget.desktop`,
`~/.local/share/icons/hicolor/scalable/apps/rendimiento-widget.svg`,
`~/.local/share/doc/rendimiento-widget/LICENSE` y
`~/.config/rendimiento-widget/config.ini`; ver
[LINUX.md](LINUX.md#15-contenido-del-paquete-y-rutas).

## 6. Problemas de instalación y desinstalación

**SmartScreen bloquea el instalador o el widget.**
Comprueba el SHA-256 y usa `Unblock-File` (ver arriba). Como alternativa,
compila el proyecto tú mismo. La firma Authenticode de código es opcional y se
explica en [PUBLICAR.md](PUBLICAR.md).

**«No se puede abrir el archivo porque está en uso» al compilar.**
Cierra el widget (clic derecho → *Salir*) o termínalo desde el Administrador de
tareas y vuelve a ejecutar `scripts\build.ps1` o `cargo build --release`. El
script de compilación ya cierra las instancias que se ejecuten desde el
repositorio.

**El instalador no puede reemplazar el widget.**
Ocurre si un `Rendimiento.exe` de otra carpeta (por ejemplo el portátil)
bloquea el archivo o si el antivirus lo está analizando. El instalador espera
hasta ~3,75 s reintentando la escritura; si aun así falla, cierra el widget
manualmente y vuelve a pulsar **Reinstalar**.

**He desinstalado y queda `%APPDATA%\RendimientoWidget\config.ini`.**
Es lo esperado si elegiste conservar la configuración (o usaste
`--uninstall --silent` sin `--purge-config`). Bórrala a mano si ya no la
quieres.

**Queda un archivo `RendimientoUninstall-<pid>.exe` en `%TEMP%`.**
Es la copia temporal del desinstalador. Se borra sola al terminar (unos
segundos después, mediante una tarea oculta de `cmd.exe`). Si el equipo se
reinició a mitad de la desinstalación, puedes borrarla a mano.

**El enlazador GNU falla buscando `gdiplus` o `pdh`.**
No debe ocurrir: esas DLL se cargan en tiempo de ejecución y el proyecto no
las enlaza. Si un toolchain antiguo intenta enlazarlas, actualiza Rust o usa
el toolchain MSVC.

**Rustup no está en el `PATH`.**
Abre una terminal nueva después de instalarlo o ejecuta
`$env:Path += ";$env:USERPROFILE\.cargo\bin"`. En este equipo de desarrollo no
se instaló Rust globalmente: se usó un toolchain portátil en
`%LOCALAPPDATA%\RustToolchain\toolchain`, que es el que `scripts\build.ps1`
busca por defecto.
