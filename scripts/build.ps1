# Compila el widget y el instalador, incrusta icono/manifiesto/versión con
# rcedit (versión y SHA-256 fijados) y deja los resultados en dist\.
#
# Uso:
#   powershell -ExecutionPolicy Bypass -File scripts\build.ps1
#
# Variables opcionales:
#   -Toolchain  carpeta del toolchain de Rust (por defecto el portátil local)
#   -CargoHome  carpeta CARGO_HOME
param(
    [string]$Toolchain = (Join-Path $env:LOCALAPPDATA "RustToolchain\toolchain"),
    [string]$CargoHome = (Join-Path $env:LOCALAPPDATA "RustToolchain\cargo-home")
)

$ErrorActionPreference = "Stop"
$repo = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot ".."))
Set-Location $repo

$rceditVersion = "2.0.0"
$rceditUrl = "https://github.com/electron/rcedit/releases/download/v$rceditVersion/rcedit-x64.exe"
$rceditSha256 = "3e7801db1a5edbec91b49a24a094aad776cb4515488ea5a4ca2289c400eade2a"

function Invoke-Tool {
    param(
        [Parameter(Mandatory = $true)][string]$Exe,
        [Parameter(Mandatory = $true)][string[]]$Arguments
    )
    $prev = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    & $Exe @Arguments 2>&1 | ForEach-Object { Write-Output ("  " + $_) }
    $code = $LASTEXITCODE
    $ErrorActionPreference = $prev
    if ($code -ne 0) {
        throw "Falló '$Exe' (código de salida $code)."
    }
}

function Get-TextVersion([string]$manifestRelativePath) {
    $text = [System.IO.File]::ReadAllText((Join-Path $repo $manifestRelativePath))
    if ($text -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
        throw "No se encontró la versión en $manifestRelativePath"
    }
    $v = $Matches[1]
    if ($v -notmatch '^\d+\.\d+\.\d+$') {
        throw "Versión inesperada en ${manifestRelativePath}: $v"
    }
    return $v
}

function Get-Rcedit {
    $toolsDir = Join-Path $repo "tools"
    $rcedit = Join-Path $toolsDir "rcedit-x64.exe"
    $needDownload = $true
    if (Test-Path $rcedit) {
        $hash = (Get-FileHash $rcedit -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($hash -eq $rceditSha256) {
            $needDownload = $false
        } else {
            Write-Host "rcedit local con huella inesperada; se vuelve a descargar." -ForegroundColor Yellow
            Remove-Item $rcedit -Force
        }
    }
    if ($needDownload) {
        $null = New-Item -ItemType Directory -Force -Path $toolsDir
        Write-Host "Descargando rcedit v$rceditVersion..." -ForegroundColor Cyan
        [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
        Invoke-WebRequest -Uri $rceditUrl -OutFile $rcedit -UseBasicParsing
        $hash = (Get-FileHash $rcedit -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($hash -ne $rceditSha256) {
            Remove-Item $rcedit -Force
            throw "La huella SHA-256 de rcedit no coincide (obtenida $hash)."
        }
    }
    return $rcedit
}

$widgetVersion = Get-TextVersion "Cargo.toml"
$setupVersion = Get-TextVersion "installer\Cargo.toml"
if ($widgetVersion -ne $setupVersion) {
    throw "La versión del widget ($widgetVersion) y la del instalador ($setupVersion) no coinciden."
}
$version4 = "$widgetVersion.0"

$cargo = Join-Path $Toolchain "bin\cargo.exe"
if (-not (Test-Path $cargo)) {
    throw "No se encontró cargo en $cargo. Pasa -Toolchain con la carpeta correcta."
}
$env:PATH = (Join-Path $Toolchain "bin") + ";" + (Join-Path $Toolchain "lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained") + ";" + $env:PATH
$env:CARGO_HOME = $CargoHome

$rcedit = Get-Rcedit
$icon = Join-Path $repo "assets\rendimiento.ico"
$manifest = Join-Path $repo "assets\app.manifest"
if (-not (Test-Path $icon)) {
    & (Join-Path $PSScriptRoot "make-icon.ps1")
}

# Cerrar instancias del widget que se ejecuten desde este repositorio: si no,
# cargo no puede reemplazar el ejecutable ni se puede copiar a dist\.
Get-Process -Name "Rendimiento" -ErrorAction SilentlyContinue | ForEach-Object {
    try {
        if ($_.Path -and $_.Path.StartsWith($repo, [System.StringComparison]::OrdinalIgnoreCase)) {
            Write-Host "Cerrando widget en ejecución (PID $($_.Id))..." -ForegroundColor Yellow
            Stop-Process -Id $_.Id -Force
            Start-Sleep -Milliseconds 300
        }
    } catch {
        # Proceso ajeno o sin acceso al camino: se ignora.
    }
}

# 1. Widget.
Write-Host "Compilando widget $widgetVersion..." -ForegroundColor Cyan
Invoke-Tool $cargo @("build", "--release", "--manifest-path", (Join-Path $repo "Cargo.toml"))
$widgetBuilt = Join-Path $repo "target\release\Rendimiento.exe"
if (-not (Test-Path $widgetBuilt)) { throw "No se generó $widgetBuilt" }

Invoke-Tool $rcedit @(
    $widgetBuilt,
    "--set-icon", $icon,
    "--application-manifest", $manifest,
    "--set-file-version", $version4,
    "--set-product-version", $version4,
    "--set-version-string", "CompanyName", "Juan Gabriel Soto",
    "--set-version-string", "FileDescription", "Widget de rendimiento para Windows 11",
    "--set-version-string", "ProductName", "Rendimiento",
    "--set-version-string", "LegalCopyright", "Copyright (c) 2026 Juan Gabriel Soto",
    "--set-version-string", "OriginalFilename", "Rendimiento.exe",
    "--set-version-string", "InternalName", "Rendimiento"
)

# 2. Instalador (con el widget ya decorado incrustado como carga útil).
$payloadDir = Join-Path $repo "installer\payload"
$null = New-Item -ItemType Directory -Force -Path $payloadDir
$payload = Join-Path $payloadDir "Rendimiento.exe"
Copy-Item $widgetBuilt $payload -Force

Write-Host "Compilando instalador $setupVersion..." -ForegroundColor Cyan
Invoke-Tool $cargo @("build", "--release", "--manifest-path", (Join-Path $repo "installer\Cargo.toml"))
$setupBuilt = Join-Path $repo "installer\target\release\RendimientoSetup.exe"
if (-not (Test-Path $setupBuilt)) { throw "No se generó $setupBuilt" }

Invoke-Tool $rcedit @(
    $setupBuilt,
    "--set-icon", $icon,
    "--application-manifest", $manifest,
    "--set-file-version", $version4,
    "--set-product-version", $version4,
    "--set-version-string", "CompanyName", "Juan Gabriel Soto",
    "--set-version-string", "FileDescription", "Instalador de Rendimiento para Windows 11",
    "--set-version-string", "ProductName", "Rendimiento",
    "--set-version-string", "LegalCopyright", "Copyright (c) 2026 Juan Gabriel Soto",
    "--set-version-string", "OriginalFilename", "RendimientoSetup.exe",
    "--set-version-string", "InternalName", "RendimientoSetup"
)

# 3. Publicar en dist\ y generar huellas.
$dist = Join-Path $repo "dist"
$null = New-Item -ItemType Directory -Force -Path $dist
$distWidget = Join-Path $dist "Rendimiento.exe"
$distSetup = Join-Path $dist ("Rendimiento-Setup-{0}.exe" -f $widgetVersion)

foreach ($target in @($distWidget, $distSetup)) {
    try {
        if (Test-Path $target) { Remove-Item $target -Force }
    } catch {
        throw "No se puede reemplazar $target. ¿Está abierto o en ejecución? Detén el proceso y reintenta."
    }
}
Copy-Item $widgetBuilt $distWidget -Force
Copy-Item $setupBuilt $distSetup -Force

$files = @("Rendimiento.exe", ("Rendimiento-Setup-{0}.exe" -f $widgetVersion))
$linuxTar = "Rendimiento-{0}-linux-x86_64.tar.gz" -f $widgetVersion
if (Test-Path (Join-Path $dist $linuxTar)) { $files += $linuxTar }
$lines = foreach ($name in $files) {
    $h = (Get-FileHash (Join-Path $dist $name) -Algorithm SHA256).Hash.ToLowerInvariant()
    "{0}  {1}" -f $h, $name
}
$sumsPath = Join-Path $dist "SHA256SUMS.txt"
[System.IO.File]::WriteAllText($sumsPath, (($lines -join "`n") + "`n"), (New-Object System.Text.UTF8Encoding($false)))

Write-Host ""
Write-Host "Listo. Archivos en dist\:" -ForegroundColor Green
Get-ChildItem $dist | ForEach-Object {
    "{0,-34} {1,10:N0} bytes" -f $_.Name, $_.Length
}
Write-Host ""
Write-Host ($lines -join "`n")
