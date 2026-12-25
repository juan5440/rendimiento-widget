# Rendimiento · widget para Windows 11

Widget de escritorio **transparente y ligero** que muestra el rendimiento de tu
laptop en tiempo real: **CPU, memoria RAM, GPU, red y batería**.

Escrito en **Rust puro**, sin dependencias externas y sin frameworks gráficos
pesados: usa directamente la API de Windows (ventana por capas + GDI+) y
duerme entre muestras.

![vista](docs/preview.png)

## Documentación

- **[Guía de usuario](docs/USUARIO.md)**: qué muestra, cómo moverlo, opacidad,
  menú contextual, modo «clic a través», configuración y solución de problemas.
- **[Guía de instalación](docs/INSTALACION.md)**: instalar, verificar la
  descarga, actualizar, desinstalar y compilar desde el código fuente.
- **[Publicar en GitHub](docs/PUBLICAR.md)**: cómo obtener y aplicar una
  licencia libre, subir el repositorio, publicar versiones verificables y qué
  credenciales públicas dan confianza (sin subir nunca secretos).
- **[Política de seguridad](SECURITY.md)**: cómo notificar una vulnerabilidad y
  alcance del programa.

## Características

- **Transparencia real por píxel** (`WS_EX_LAYERED` + `UpdateLayeredWindow`):
  tarjeta de cristal oscuro con esquinas redondeadas, sombra suave y halos de
  color muy tenues. No es un rectángulo opaco.
- **Aspecto cuidado**: anillo de CPU con degradado de color según la carga
  (cian → ámbar → rojo), barras de Memoria y GPU, tráfico de red y estado de
  la batería (se oculta sola en equipos sin batería).
- **Consumo mínimo**:
  - 1 muestra por segundo (temporizador del sistema, sin bucle ocupado).
  - La capa estática (tarjeta, sombra, títulos, etiquetas, pistas) se dibuja
    una sola vez y se reutiliza con un `memcpy`; solo se repinta encima lo
    que cambia. Las medidas de cada texto se memorizan por fuente.
  - Solo se redibuja cuando algún dígito visible cambia, y la animación
    (~0,25 s, 6 fotogramas) usa un temporizador extra que **se apaga al
    terminar**.
  - Sin GPU: todo se pinta en CPU sobre un único mapa de bits de ~380 KB.
  - Un solo hilo de interfaz, sin DirectX, sin WebView, sin frameworks.
- **Interacción**:
  - Arrastra con el botón izquierdo para moverlo.
  - Rueda del ratón sobre el widget: opacidad ±5 % (con **Mayús**, ±1 %),
    de 35 % a 100 %. En el menú contextual se ve la opacidad actual, hay
    botones *Más opaco* / *Más transparente* (±5 %) y un submenú *Ajuste fino
    y valores* con pasos de ±1 % y valores predefinidos de 35 % a 100 %.
  - **Clic derecho: menú contextual, siempre**, incluso con el modo «clic a
    través» activo (en ese caso el clic derecho además recupera el widget y
    lo deja editable; solo los clics izquierdos atraviesan la ventana).
  - **Icono en la bandeja del sistema** (junto al reloj; en Windows 11 puede
    estar dentro de la flecha `^`). **Doble clic** en él quita el modo «clic a
    través» y trae el widget al frente; **clic derecho** abre el mismo menú
    contextual. Es otra vía de recuperación que no depende de ningún atajo.
  - `Ctrl + Alt + L`: activa/desactiva «clic a través» (el ratón atraviesa
    el widget). Si otro programa ya usa ese atajo, se usa automáticamente
    `Ctrl + Alt + Mayús + L` (el menú indica cuál está activo). Volver a abrir
    `Rendimiento.exe` con el widget ya en marcha también quita el modo «clic a
    través» y lo trae al frente.
- **Recuerda**: guarda posición, opacidad y «siempre encima» en
  `%APPDATA%\RendimientoWidget\config.ini`.
- **Inicio con Windows** opcional desde el menú (clave `Run` del usuario, sin
  permisos de administrador).
- **Escalado por DPI**: nítido al 100 %, 125 %, 150 %… y se adapta si mueves
  el widget a otro monitor.
- **Multi-monitor**: recuerda la posición y se recoloca si un monitor
  desaparece.

## Uso

```powershell
# Compilar (probado con Rust 1.96.0, x86_64-pc-windows-gnu)
cargo build --release

# El ejecutable queda en:
#   target\release\Rendimiento.exe
# (también se incluye una copia ya compilada en dist\Rendimiento.exe)

# Pruebas de layout de las estructuras Win32 copiadas a mano:
cargo test
```

Requisitos para compilar:

- Rust estable instalado con [rustup](https://rustup.rs) (o un toolchain
  portátil). Sirve tanto `x86_64-pc-windows-msvc` (el de por defecto en
  Windows) como `x86_64-pc-windows-gnu`, que no necesita Visual Studio Build
  Tools. Este proyecto se compiló con el toolchain GNU de Rust 1.96.0.
- No hay dependencias de terceros: no hace falta descargar ningún crate.
- No hace falta ningún SDK ni librería de importación extra: `gdiplus.dll` y
  `pdh.dll` se cargan en tiempo de ejecución.

Para ejecutarlo basta con abrir `Rendimiento.exe` (doble clic). Para que se
inicie solo con Windows, activa **«Iniciar con Windows»** en el menú contextual.

### Menú contextual (clic derecho)

| Opción | Descripción |
| --- | --- |
| Siempre encima | Mantiene el widget por delante del resto de ventanas. |
| Permitir / Quitar «clic a través» | El ratón ignora el widget (solo el clic izquierdo; el clic derecho sigue abriendo este menú). Para recuperarlo: clic derecho sobre el widget, icono de la bandeja (doble clic o clic derecho), `Ctrl + Alt + L` / `Ctrl + Alt + Mayús + L`, o volver a abrir `Rendimiento.exe`. |
| Iniciar con Windows | Registra/desregistra el inicio automático. |
| Opacidad actual / Más opaco / Más transparente | Muestra la opacidad actual y la ajusta en pasos de ±5 % (como la rueda del ratón). |
| Ajuste fino y valores | Submenú con pasos de ±1 % (como Mayús + rueda) y valores predefinidos del 35 % al 100 %; el valor actual aparece marcado con ✓. |
| Restablecer posición | Lo devuelve a la esquina superior derecha. |
| Salir | Cierra el widget guardando la configuración. |

## Qué muestra

| Indicador | Origen en Windows | Notas |
| --- | --- | --- |
| **CPU** | `GetSystemTimes` | Porcentaje global de uso; el anillo cambia de color con la carga. |
| **Memoria** | `GlobalMemoryStatusEx` | Porcentaje y «usado de total» en GB. |
| **GPU** | Contador PDH `\GPU Engine(*)\Utilization Percentage` | Se agrupa por motor y se toma el más cargado, como el Administrador de tareas. Si el equipo no expone el contador, la fila se oculta. |
| **Red** | `GetIfTable2` | Velocidad de subida (`↑`) y bajada (`↓`) en B/s, KB/s o MB/s. |
| **Batería** | `GetSystemPowerStatus` | Porcentaje; en verde mientras carga, en rojo si queda ≤ 20 %. |

## Consumo medido

En la laptop de prueba (Intel Core i7-10510U, 8 hilos, Windows 11):

| Métrica | Valor medido |
| --- | --- |
| Memoria en reposo (working set) | ~19–23 MB (≈ 8 MB privados; el resto es la DLL de GDI+ compartida) |
| CPU en reposo | ~10–20 ms por segundo (≈ 0,1–0,2 % de un núcleo; menos del 0,03 % del total en 8 hilos) |
| Picos al arrancar | ~1 s de CPU la primera vez (inicializa PDH y GDI+) |
| Tamaño del ejecutable | 349 KB |
| Frecuencia de muestreo | 1 Hz + animación de 0,25 s (6 fotogramas) solo cuando cambia algo visible |

> Medido en la laptop de prueba (Intel Core i7-10510U, 8 hilos, Windows 11
> 25H2, pantalla al 125 %). Puedes comprobarlo con
> `Get-Process Rendimiento | Select-Object WorkingSet64, PrivateMemorySize64, CPU`.

## Configuración

`%APPDATA%\RendimientoWidget\config.ini`:

```ini
x=1487
y=18
opacity=0.800
topmost=1
```

La opacidad va de 0,35 a 1,00 (35 % – 100 %) y se ajusta con la rueda del ratón
(±5 %, o ±1 % con Mayús) o desde el menú contextual (botones ±5 %, pasos finos
de ±1 % y valores predefinidos).
Borra el archivo para volver a los valores por defecto.

## Estructura del proyecto

```
rendimiento-widget/
├─ Cargo.toml
├─ LICENSE                 Licencia MIT
├─ README.md
├─ SECURITY.md             Política de seguridad
├─ src/
│  ├─ main.rs        Ventana por capas, bucle de mensajes, animación y menú
│  ├─ metrics.rs     CPU, RAM, GPU (PDH), red y batería
│  ├─ render.rs      Dibujo vectorial con GDI+ sobre DIB premultiplicado
│  ├─ gdiplus.rs     Declaraciones de la API plana de GDI+
│  ├─ ffi.rs         Declaraciones mínimas de Win32 / PDH / IP Helper / Registro
│  ├─ config.rs      Configuración persistente
│  └─ autostart.rs   Inicio automático con Windows
├─ docs/
│  ├─ preview.png    Captura de ejemplo
│  ├─ USUARIO.md     Guía de usuario
│  ├─ INSTALACION.md Guía de instalación y compilación
│  └─ PUBLICAR.md    Cómo publicar en GitHub, licencias y credenciales
└─ dist/
   ├─ Rendimiento.exe
   └─ SHA256SUMS.txt Huella SHA-256 del ejecutable
```

## Cómo funciona (resumen técnico)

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

## Notas

- La GPU se lee del contador de rendimiento de Windows; funciona con drivers
  WDDM 2.0 o superiores (cualquier Windows 10/11 actual). Si tu equipo no lo
  expone, verás el widget con CPU, memoria, red y batería.
- Si activas «Permitir clic a través» y luego quieres volver atrás, tienes
  varias vías:
  1. **Clic derecho sobre el propio widget**: siempre abre el menú de
     configuración; si el «clic a través» estaba activo, además lo desactiva
     de inmediato para que puedas volver a moverlo y editarlo.
  2. Pulsa `Ctrl + Alt + L` (o `Ctrl + Alt + Mayús + L` si el primero está
     ocupado).
  3. **Clic derecho en el icono de la bandeja del sistema** (junto al reloj;
     en Windows 11 puede estar dentro de la flecha `^`; puedes arrastrarlo a
     la barra para tenerlo siempre a la vista) y elige *Quitar «clic a
     través» (recuperar widget)*, o haz **doble clic** en el icono.
  4. Abre otra vez `Rendimiento.exe`: la copia nueva no se duplica, solo le
     pide a la que está en marcha que salga del modo «clic a través» y vuelva
     al frente.
  5. Reinicia el widget: el estado «clic a través» nunca se guarda.
  Al activar el modo, el icono de la bandeja muestra además un aviso
  recordando cómo recuperarlo (si Windows tiene las notificaciones activas).
- La opacidad también se puede cambiar con la rueda del ratón (en algunos
  equipos Windows solo envía la rueda a la ventana activa; en ese caso usa el
  menú contextual, que siempre está disponible con clic derecho).

## Verificar la descarga y confiar en el ejecutable

El código fuente es público y cualquiera puede compilarlo. Cada versión
publicada incluye `SHA256SUMS.txt` con la huella del ejecutable:

```powershell
(Get-FileHash .\Rendimiento.exe -Algorithm SHA256).Hash.ToLower()
Get-Content .\SHA256SUMS.txt
```

Las dos cadenas deben coincidir. Si no coinciden, no ejecutes el archivo. La
huella incluida en `dist/SHA256SUMS.txt` es:

```text
62cc91110e7ff2d08da4b7a248779b49dbe2113bf34c174fc1fdf0bb1f9842c5  Rendimiento.exe
```

- **Sin secretos**: el repositorio no contiene claves privadas, tokens ni
  contraseñas. Las credenciales de confianza que se publican son públicas: la
  huella SHA-256 del ejecutable, la licencia, la identidad del autor y, cuando
  las generes, las claves **públicas** SSH/GPG y sus huellas (ver
  [docs/PUBLICAR.md](docs/PUBLICAR.md)).
- **Firma de código**: el ejecutable no está firmado con Authenticode (los
  certificados son de pago), por lo que SmartScreen puede avisar la primera
  vez. Verifica el SHA-256 o compílalo tú mismo.
- **Privacidad**: el programa no tiene código de red, no envía telemetría y no
  pide permisos de administrador. Solo escribe `config.ini` en tu perfil y,
  si lo activas, la entrada `RendimientoWidget` en la clave `Run` del usuario.

## Licencia

**MIT** © 2026 Juan Gabriel Soto ([@juan5440](https://github.com/juan5440)).
Consulta [LICENSE](LICENSE). En resumen: puedes usar, copiar, modificar y
redistribuir el programa, también con fines comerciales, conservando el aviso
de copyright y de licencia. Para vulnerabilidades, consulta
[SECURITY.md](SECURITY.md).
