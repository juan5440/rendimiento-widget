# Guía de instalación · Rendimiento

Cómo instalar, verificar, actualizar y desinstalar **Rendimiento**, y cómo
compilarlo desde el código fuente.

- Si solo quieres aprender a usarlo: [USUARIO.md](USUARIO.md).
- Si quieres publicar el proyecto en GitHub y elegir licencia: [PUBLICAR.md](PUBLICAR.md).

## 1. Requisitos

| | Mínimo |
| --- | --- |
| Sistema operativo | Windows 10 o Windows 11 de 64 bits (probado en Windows 11 25H2) |
| Arquitectura | x64 (`x86_64`) |
| Permisos | Usuario normal (sin administrador) |
| Espacio en disco | ~350 KB (el ejecutable) + ~1 KB de configuración |
| Memoria | ~8 MB privados (~20 MB de *working set* con GDI+ compartida) |
| Otros | Ninguno: no instala servicios, controladores ni redistribuibles |

## 2. Instalar el ejecutable (usuario final)

### 2.1. Descargar

Descarga estos dos archivos de la última *Release* de GitHub (o cópialos de la
carpeta `dist/` si tienes el proyecto en local):

- `Rendimiento.exe`
- `SHA256SUMS.txt`

### 2.2. Verificar la descarga (recomendado)

Abre PowerShell en la carpeta donde hayas descargado los archivos y compara
las huellas:

```powershell
(Get-FileHash .\Rendimiento.exe -Algorithm SHA256).Hash.ToLower()
Get-Content .\SHA256SUMS.txt
```

Deben coincidir exactamente. La huella del ejecutable incluido en este
repositorio es:

```text
62cc91110e7ff2d08da4b7a248779b49dbe2113bf34c174fc1fdf0bb1f9842c5  Rendimiento.exe
```

Si no coincide, no ejecutes el archivo y vuelve a descargarlo de la fuente
oficial.

### 2.3. Colocarlo en una carpeta

No hace falta instalador. Crea una carpeta, por ejemplo
`C:\Users\<usuario>\Apps\Rendimiento\` o `%LOCALAPPDATA%\Programs\Rendimiento\`,
y copia allí `Rendimiento.exe`. Evita ejecutarlo directamente desde la carpeta
de Descargas (Windows puede bloquear archivos descargados).

Si quieres, crea un acceso directo en el escritorio o ancla `Rendimiento.exe`
al menú Inicio. **No lo ancles a la barra de tareas**: el widget no aparece en
ella a propósito. Si lo prefieres, ancla la carpeta o usa el acceso directo.

> **Aviso de SmartScreen.** Como el ejecutable no está firmado con un
> certificado de código (son de pago), Windows puede mostrar «Windows ha
> protegido su PC». Pulsa *Más información* → *Ejecutar de todas formas* una
> sola vez. Si el archivo está verificado con el SHA-256 y procede de la
> *Release* oficial, es seguro. Puedes quitar la marca de Internet (bloqueo de
> zona) del archivo descargado con:
>
> ```powershell
> Unblock-File .\Rendimiento.exe
> ```

### 2.4. Primer arranque

Doble clic en `Rendimiento.exe`. Aparece la tarjeta arriba a la derecha del
escritorio y un icono en la bandeja del sistema (en Windows 11, dentro de la
flecha `^`; puedes arrastrarlo a la barra de tareas para tenerlo siempre
visible).

Configuración inicial:

- **Movimiento**: arrastra el widget con el botón izquierdo.
- **Opacidad**: rueda del ratón (±5 %), Mayús + rueda (±1 %) o menú
  contextual (clic derecho) → *Ajuste fino y valores*.
- **Inicio automático**: clic derecho → *Iniciar con Windows*. Se guarda en
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, valor
  `RendimientoWidget`.
- **Posición y opacidad**: se guardan en
  `%APPDATA%\RendimientoWidget\config.ini` al salir (o al cambiarlas).

Si mueves el ejecutable de carpeta después de activar *Iniciar con Windows*,
vuelve a activar la opción para que la ruta registrada apunte al nuevo lugar.

### 2.5. Actualizar

1. Sal del widget (clic derecho → *Salir*).
2. Sustituye `Rendimiento.exe` por la versión nueva (verifica su SHA-256).
3. Ábrelo de nuevo; la posición, opacidad y «siempre encima» se conservan.

La configuración es compatible entre versiones 1.x. Si una versión futura
cambiara el formato, se indicaría en las notas de la *Release*.

### 2.6. Desinstalar

1. Clic derecho en el widget o en el icono de la bandeja → *Salir*.
2. Si activaste *Iniciar con Windows*, desactívalo desde el menú (o borra el
   valor `RendimientoWidget` de
   `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`).
3. Borra `Rendimiento.exe` y el acceso directo si lo creaste.
4. Opcional: borra `%APPDATA%\RendimientoWidget\` para eliminar la
   configuración.

No quedan servicios, tareas programadas ni entradas en *Aplicaciones
instaladas*.

## 3. Compilar desde el código fuente

### 3.1. Requisitos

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

- **No hay dependencias externas**: `Cargo.toml` no declara ningún crate, así
  que no hace falta descargar nada de crates.io durante la compilación.
- Este proyecto se compiló y probó con **Rust 1.96.0**
  (`x86_64-pc-windows-gnu`). Versiones estables recientes de Rust también
  deberían funcionar (el código usa `offset_of!`, disponible desde Rust 1.77).

### 3.2. Compilar y probar

Desde la carpeta `rendimiento-widget/`:

```powershell
# Pruebas de las estructuras Win32/GDI+ copiadas a mano (layout de 64 bits)
cargo test

# Compilación optimizada (LTO, size, sin símbolos)
cargo build --release
```

El ejecutable queda en `target\release\Rendimiento.exe`. Para actualizar la
copia que se distribuye:

```powershell
Copy-Item .\target\release\Rendimiento.exe .\dist\Rendimiento.exe -Force
(Get-FileHash .\dist\Rendimiento.exe -Algorithm SHA256).Hash.ToLower() |
  ForEach-Object { "$_  Rendimiento.exe" } |
  Set-Content .\dist\SHA256SUMS.txt -Encoding ascii
```

> Si `Rendimiento.exe` está en ejecución, el enlazador no puede sobrescribirlo
> («Acceso denegado»). Cierra el widget antes de compilar.

### 3.3. Con el toolchain GNU (sin Visual Studio)

```powershell
$env:PATH += ";$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu\bin;$env:USERPROFILE\.rustup\toolchains\stable-x86_64-pc-windows-gnu\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained"
cargo build --release
```

En la máquina donde se desarrolló se usó un toolchain **portátil** de Rust
1.96.0 descargado del mirror de Aliyun (sin instalador global). La idea es la
misma: antepone `toolchain\bin` y la carpeta `self-contained` del enlazador al
`PATH`, define `CARGO_HOME` y ejecuta `cargo.exe build --release`. El
resultado es idéntico.

No hace falta ningún SDK ni librería de importación adicional: `gdiplus.dll`,
`pdh.dll` y `shell32.dll` se cargan dinámicamente con `LoadLibraryW` +
`GetProcAddress`; del sistema solo se enlazan `kernel32`, `user32`, `gdi32`,
`advapi32` e `iphlpapi`.

### 3.4. Estructura de la compilación

| Archivo | Función |
| --- | --- |
| `src/main.rs` | Ventana por capas, bucle de mensajes, animación, menú, bandeja, atajos y gancho de ratón. |
| `src/metrics.rs` | CPU (`GetSystemTimes`), RAM (`GlobalMemoryStatusEx`), GPU (PDH), red (`GetIfTable2`) y batería (`GetSystemPowerStatus`). |
| `src/render.rs` | Dibujo con GDI+ sobre un DIB premultiplicado, caché de la capa estática y animación. |
| `src/gdiplus.rs` | Declaraciones y carga dinámica de GDI+. |
| `src/ffi.rs` | Estructuras y funciones de Win32, PDH, IP Helper, Registro y bandeja. |
| `src/config.rs` | Lectura/escritura de `config.ini`. |
| `src/autostart.rs` | Clave `Run` del usuario para el inicio con Windows. |

El proyecto pasa `cargo test` con dos pruebas que verifican el tamaño y los
desplazamientos de las estructuras de Windows copiadas a mano
(`MIB_IF_ROW2`, `NOTIFYICONDATAW`, `MSLLHOOKSTRUCT`, `PDH_*`, etc.).

### 3.5. Verificación de la compilación

- `cargo test` debe terminar con `2 passed`.
- Ejecuta `target\release\Rendimiento.exe` y comprueba que aparece el widget,
  que la CPU/RAM/GPU/red/batería se actualizan, y que el menú contextual y la
  bandeja funcionan.
- El tamaño típico del ejecutable release es de ~349 KB.

## 4. Rutas y cambios en el sistema

| Elemento | Ruta / clave |
| --- | --- |
| Ejecutable | Donde lo coloques (portátil; no se instala nada) |
| Configuración | `%APPDATA%\RendimientoWidget\config.ini` |
| Inicio automático (opcional) | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` → valor `RendimientoWidget` |
| Registro de aplicación | Ninguno más |
| Servicios / drivers / tareas | Ninguno |

## 5. Problemas de instalación

**«No se puede abrir el archivo porque está en uso» al compilar.**
Cierra el widget (clic derecho → *Salir*) o termínalo desde el Administrador de
tareas y vuelve a ejecutar `cargo build --release`.

**El enlazador GNU falla buscando `gdiplus` o `pdh`.**
No debe ocurrir: esas DLL se cargan en tiempo de ejecución y el proyecto no
las enlaza. Si un toolchain antiguo intenta enlazarlas, actualiza Rust o usa
el toolchain MSVC.

**SmartScreen sigue bloqueando el archivo.**
Comprueba el SHA-256 y usa `Unblock-File` (ver arriba). Como alternativa,
compila el proyecto tú mismo. La firma Authenticode de código es opcional y se
explica en [PUBLICAR.md](PUBLICAR.md).

**Rustup no está en el `PATH`.**
Abre una terminal nueva después de instalarlo o ejecuta
`$env:Path += ";$env:USERPROFILE\.cargo\bin"`. En este equipo de desarrollo no
se instaló Rust globalmente: se usó un toolchain portátil en
`%LOCALAPPDATA%\RustToolchain\toolchain`.
