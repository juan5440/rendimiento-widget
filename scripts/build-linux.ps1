# Compila Rendimiento para Linux (x86_64, estático musl) y genera el paquete
# distribuible dist\Rendimiento-<version>-linux-x86_64.tar.gz y las huellas.
#
# Uso:
#   powershell -ExecutionPolicy Bypass -File scripts\build-linux.ps1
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

$version = Get-TextVersion "linux\Cargo.toml"
$rootVersion = Get-TextVersion "Cargo.toml"
if ($version -ne $rootVersion) {
    throw "La versión de linux\Cargo.toml ($version) y la de Cargo.toml ($rootVersion) no coinciden."
}

$cargo = Join-Path $Toolchain "bin\cargo.exe"
if (-not (Test-Path $cargo)) {
    throw "No se encontró cargo en $cargo. Pasa -Toolchain con la carpeta correcta."
}
$gnuBin = Join-Path $Toolchain "lib\rustlib\x86_64-pc-windows-gnu\bin"
$muslLib = Join-Path $Toolchain "lib\rustlib\x86_64-unknown-linux-musl\lib"
if (-not (Test-Path $muslLib)) {
    throw "Falta la biblioteca estándar musl en $muslLib. Con rustup: rustup target add x86_64-unknown-linux-musl"
}

$env:PATH = (Join-Path $Toolchain "bin") + ";" + (Join-Path $gnuBin "self-contained") + ";" + $gnuBin + ";" + $env:PATH
$env:CARGO_HOME = $CargoHome
$env:CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER = "rust-lld"
$env:RUSTFLAGS = "-C link-self-contained=yes"

Write-Host "Compilando widget para Linux $version (x86_64-unknown-linux-musl)..." -ForegroundColor Cyan
Invoke-Tool $cargo @(
    "build", "--release",
    "--manifest-path", (Join-Path $repo "linux\Cargo.toml"),
    "--target", "x86_64-unknown-linux-musl"
)
$built = Join-Path $repo "linux\target\x86_64-unknown-linux-musl\release\Rendimiento"
if (-not (Test-Path $built)) { throw "No se generó $built" }

# El paquete se monta en target\linux-package\<carpeta>\.
$folder = "Rendimiento-$version-linux-x86_64"
$stageRoot = Join-Path $repo "target\linux-package"
$pkgDir = Join-Path $stageRoot $folder
if (Test-Path $pkgDir) { Remove-Item $pkgDir -Recurse -Force }
$null = New-Item -ItemType Directory -Force -Path $pkgDir

Copy-Item $built (Join-Path $pkgDir "Rendimiento") -Force
$packaging = Join-Path $repo "linux\packaging"
foreach ($name in @("install.sh", "uninstall.sh", "rendimiento-widget.desktop.in", "rendimiento-widget.svg", "LEEME.txt")) {
    Copy-Item (Join-Path $packaging $name) (Join-Path $pkgDir $name) -Force
}
Copy-Item (Join-Path $repo "LICENSE") (Join-Path $pkgDir "LICENSE") -Force

$dist = Join-Path $repo "dist"
$null = New-Item -ItemType Directory -Force -Path $dist
$tarName = "$folder.tar.gz"
$tarPath = Join-Path $dist $tarName
if (Test-Path $tarPath) { Remove-Item $tarPath -Force }

# Crea un .tar.gz ustar con modos POSIX explícitos (0755 para el binario y los
# scripts, 0644 para el resto). Windows no guarda el bit de ejecución, así que
# no se puede usar tar.exe directamente: el paquete debe poder ejecutarse
# también sin instalar (`./Rendimiento`).
function New-UstarGz {
    param(
        [Parameter(Mandatory = $true)][string]$OutFile,
        [Parameter(Mandatory = $true)][string]$BaseDir,
        [Parameter(Mandatory = $true)][string]$FolderName,
        [Parameter(Mandatory = $true)][System.Collections.IEnumerable]$Entries
    )
    $ascii = [System.Text.Encoding]::ASCII
    $mtime = 1767225600L   # 2026-01-01T00:00:00Z, fecha fija para builds reproducibles

    function Set-Field([byte[]]$buf, [int]$offset, [int]$length, [string]$text) {
        $b = $ascii.GetBytes($text)
        [Array]::Copy($b, 0, $buf, $offset, [Math]::Min($b.Length, $length))
    }
    function New-Header([string]$name, [string]$mode, [long]$size, [byte]$type) {
        $h = New-Object byte[] 512
        Set-Field $h 0 100 $name
        Set-Field $h 100 8 $mode
        Set-Field $h 108 8 "0000000`0"
        Set-Field $h 116 8 "0000000`0"
        Set-Field $h 124 12 ([Convert]::ToString($size, 8).PadLeft(11, '0') + "`0")
        Set-Field $h 136 12 ([Convert]::ToString($mtime, 8).PadLeft(11, '0') + "`0")
        Set-Field $h 148 8 "        "
        $h[156] = $type
        Set-Field $h 257 6 "ustar`0"
        Set-Field $h 263 2 "00"
        Set-Field $h 265 32 "root"
        Set-Field $h 297 32 "root"
        Set-Field $h 329 8 "0000000`0"
        Set-Field $h 337 8 "0000000`0"
        [long]$sum = 0
        foreach ($x in $h) { $sum += [long]$x }
        Set-Field $h 148 8 (([Convert]::ToString($sum, 8)).PadLeft(6, '0') + "`0 ")
        return $h
    }

    Add-Type -AssemblyName System.IO.Compression
    $fs = [System.IO.File]::Create($OutFile)
    $gz = New-Object System.IO.Compression.GZipStream($fs, [System.IO.Compression.CompressionLevel]::Optimal)
    try {
        $zeroPad = New-Object byte[] 512

        $dirHeader = New-Header "$FolderName/" "0000755" 0 ([byte][char]'5')
        $gz.Write($dirHeader, 0, 512)

        foreach ($e in $Entries) {
            $src = Join-Path $BaseDir $e.Name
            $data = [System.IO.File]::ReadAllBytes($src)
            $header = New-Header "$FolderName/$($e.Name)" $e.Mode $data.Length ([byte][char]'0')
            $gz.Write($header, 0, 512)
            if ($data.Length -gt 0) { $gz.Write($data, 0, $data.Length) }
            $rem = $data.Length % 512
            if ($rem -ne 0) { $gz.Write($zeroPad, 0, 512 - $rem) }
        }

        $gz.Write($zeroPad, 0, 512)
        $gz.Write($zeroPad, 0, 512)
    } finally {
        $gz.Dispose()
        $fs.Dispose()
    }
}

$entries = @(
    @{ Name = "Rendimiento"; Mode = "0000755" },
    @{ Name = "install.sh"; Mode = "0000755" },
    @{ Name = "uninstall.sh"; Mode = "0000755" },
    @{ Name = "rendimiento-widget.desktop.in"; Mode = "0000644" },
    @{ Name = "rendimiento-widget.svg"; Mode = "0000644" },
    @{ Name = "LEEME.txt"; Mode = "0000644" },
    @{ Name = "LICENSE"; Mode = "0000644" }
)
New-UstarGz -OutFile $tarPath -BaseDir $pkgDir -FolderName $folder -Entries $entries

# Regenerar dist\SHA256SUMS.txt con los artefactos de Windows presentes y el .tar.gz.
$names = @()
$winSetup = "Rendimiento-Setup-$version.exe"
if (Test-Path (Join-Path $dist "Rendimiento.exe")) { $names += "Rendimiento.exe" }
if (Test-Path (Join-Path $dist $winSetup)) { $names += $winSetup }
$names += $tarName
$lines = foreach ($name in $names) {
    $h = (Get-FileHash (Join-Path $dist $name) -Algorithm SHA256).Hash.ToLowerInvariant()
    "{0}  {1}" -f $h, $name
}
[System.IO.File]::WriteAllText((Join-Path $dist "SHA256SUMS.txt"), (($lines -join "`n") + "`n"), (New-Object System.Text.UTF8Encoding($false)))

Write-Host ""
Write-Host "Listo. Paquete Linux en dist\:" -ForegroundColor Green
Get-ChildItem $dist | ForEach-Object {
    "{0,-42} {1,10:N0} bytes" -f $_.Name, $_.Length
}
Write-Host ""
Write-Host ($lines -join "`n")
