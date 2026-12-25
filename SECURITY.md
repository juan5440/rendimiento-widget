# Política de seguridad

Este documento explica cómo notificar un problema de seguridad en
**Rendimiento** y qué garantías ofrece el proyecto para que puedas confiar en
el ejecutable que descargas.

## Versiones soportadas

| Versión | ¿Recibe correcciones de seguridad? |
| --- | --- |
| 1.0.x (rama `main`) | Sí |
| Anteriores a 1.0 | No |

## Cómo notificar una vulnerabilidad

No publiques el detalle de una vulnerabilidad en un *issue* público. Usa una
de estas dos vías:

1. **GitHub Security Advisories** (preferida): en el repositorio, pestaña
   *Security* → *Report a vulnerability*. La conversación queda privada entre
   tú y el mantenedor.
2. **Correo**: `juansoto1.4.94@gmail.com` con el asunto
   `[Rendimiento] Seguridad`. Si puedes, cifra el mensaje con la clave GPG
   pública que se publique en las notas de la versión.

Incluye, si es posible:

- Versión de Rendimiento (aparece en el nombre del ejecutable o en las
  *Releases* de GitHub) y versión de Windows.
- Pasos para reproducir el problema.
- Impacto que crees que tiene.
- Cualquier prueba de concepto o captura (sin datos personales).

**Compromiso de respuesta** (mejor esfuerzo, proyecto mantenido por una sola
persona): acuse de recibo en 3 días laborables y una primera evaluación en
7 días. Si la vulnerabilidad se confirma, se publicará una versión corregida y
un aviso de seguridad en GitHub; se dará crédito a quien la reporte salvo que
prefiera permanecer en el anonimato. Este proyecto no ofrece recompensas
económicas (*bug bounty*).

## Alcance

Rendimiento es una aplicación **local** para Windows 10/11 de 64 bits:

- **No tiene código de red**: no abre conexiones, no descarga nada, no envía
  telemetría ni comprueba actualizaciones. Todo lo que muestra se lee de la API
  de Windows del propio equipo.
- **No solicita permisos de administrador** ni instala servicios o
  controladores. Todo se ejecuta con los privilegios del usuario actual.
- **Dónde escribe**:
  - `%APPDATA%\RendimientoWidget\config.ini` (posición, opacidad y «siempre
    encima»).
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, valor
    `RendimientoWidget`, solo si activas *Iniciar con Windows*.
- **Interfaz con el sistema**: ventana por capas, GDI+, PDH (contadores de
  rendimiento), IP Helper (tabla de interfaces), bandeja del sistema, un atajo
  global de teclado (`Ctrl+Alt+L` y `Ctrl+Alt+Mayús+L`) y un gancho de ratón de
  bajo nivel (`WH_MOUSE_LL`) que solo actúa con el «clic a través» activo para
  detectar el clic derecho sobre el widget.

Se consideran vulnerabilidades, entre otros: ejecución de código o escalada de
privilegios a través del ejecutable, carga de DLL desde directorios no
confiables, escritura fuera de las rutas indicadas, bloqueo o interceptación
indebida del ratón/teclado más allá de lo descrito, o que el programa envíe
información a la red.

Quedan fuera del alcance los problemas que dependan de un Windows ya
comprometido, de ejecutar el programa como administrador por decisión propia,
o de modificar manualmente el ejecutable o la configuración.

## Verificar que el ejecutable es auténtico

El código fuente es público y cualquiera puede compilarlo. Además, cada
versión publicada incluye el archivo `SHA256SUMS.txt` con la huella SHA-256
del ejecutable.

```powershell
# Compara la huella del archivo descargado con la publicada
(Get-FileHash .\Rendimiento.exe -Algorithm SHA256).Hash.ToLower()
Get-Content .\SHA256SUMS.txt
```

Las dos cadenas deben coincidir exactamente. Si no coinciden, **no ejecutes el
archivo** y repórtalo. En el repositorio, el archivo se encuentra en
`dist/SHA256SUMS.txt`.

También puedes comprobarlo tú mismo desde el código fuente:

```powershell
cargo test
cargo build --release
Get-FileHash .\target\release\Rendimiento.exe -Algorithm SHA256
```

La huella de una compilación propia puede variar ligeramente respecto a la
publicada (depende de la versión exacta de Rust y del enlazador). Lo
importante es que el ejecutable que uses salga de una compilación del código
publicado o de una *Release* cuyo `SHA256SUMS.txt` coincida.

## Prácticas del repositorio

- El repositorio **no contiene secretos**: ni claves privadas, ni tokens, ni
  contraseñas. Las credenciales públicas de confianza (huellas SHA-256, claves
  públicas SSH/GPG y su huella) se publican a propósito en la documentación o
  en las notas de versión; las claves privadas nunca se suben.
- Se recomienda (y se documenta en `docs/PUBLICAR.md`): autenticación en dos
  pasos en GitHub, commits y etiquetas firmadas, rama `main` protegida y
  publicación de *Releases* con el ejecutable y su `SHA256SUMS.txt`.
- No hay dependencias de terceros en `Cargo.toml`: el ejecutable solo enlaza
  bibliotecas del sistema operativo Windows.
- Los avisos de seguridad se publican en la pestaña *Security* → *Advisories*
  de GitHub.
