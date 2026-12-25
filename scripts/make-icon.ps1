# Genera el icono de la aplicacion (assets/rendimiento.ico) y la vista
# previa (docs/icon.png) con System.Drawing. No usa dependencias externas.
param(
    [string]$OutDir = (Join-Path $PSScriptRoot "..\assets")
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing
$OutDir = [System.IO.Path]::GetFullPath($OutDir)
$null = New-Item -ItemType Directory -Force -Path $OutDir

function New-RoundRectPath([single]$x, [single]$y, [single]$w, [single]$h, [single]$r) {
    $p = New-Object System.Drawing.Drawing2D.GraphicsPath
    $d = $r * 2
    $p.AddArc($x, $y, $d, $d, 180, 90)
    $p.AddArc($x + $w - $d, $y, $d, $d, 270, 90)
    $p.AddArc($x + $w - $d, $y + $h - $d, $d, $d, 0, 90)
    $p.AddArc($x, $y + $h - $d, $d, $d, 90, 90)
    $p.CloseFigure()
    return $p
}

function New-IconBitmap([int]$size) {
    $bmp = New-Object System.Drawing.Bitmap $size, $size, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
    $g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    $g.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::HighQuality
    $g.Clear([System.Drawing.Color]::Transparent)
    $s = $size / 256.0
    $g.ScaleTransform($s, $s)

    # Tarjeta de cristal oscuro con borde.
    $card = New-RoundRectPath 10 10 236 236 52
    $rect = New-Object System.Drawing.RectangleF 10, 10, 236, 236
    $bg = New-Object System.Drawing.Drawing2D.LinearGradientBrush $rect, ([System.Drawing.Color]::FromArgb(255, 36, 49, 74)), ([System.Drawing.Color]::FromArgb(255, 11, 17, 29)), 55.0
    $g.FillPath($bg, $card)
    $border = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb(255, 71, 85, 105)), 3.0
    $g.DrawPath($border, $card)

    # Halo suave tras el indicador.
    $glow = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(26, 34, 211, 238))
    $g.FillEllipse($glow, 36, 34, 184, 184)

    # Anillo del indicador: pista y arco degradado.
    $cx = 128.0; $cy = 126.0; $rad = 62.0
    $trackPen = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb(255, 44, 58, 82)), 20.0
    $trackPen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $trackPen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $g.DrawArc($trackPen, [single]($cx - $rad), [single]($cy - $rad), [single](2 * $rad), [single](2 * $rad), 135, 270)

    $arcRect = New-Object System.Drawing.RectangleF 48, 46, 160, 160
    $grad = New-Object System.Drawing.Drawing2D.LinearGradientBrush $arcRect, ([System.Drawing.Color]::FromArgb(255, 56, 189, 248)), ([System.Drawing.Color]::FromArgb(255, 251, 146, 60)), 45.0
    $cb = New-Object System.Drawing.Drawing2D.ColorBlend 4
    $cb.Colors = [System.Drawing.Color[]]@(
        [System.Drawing.Color]::FromArgb(255, 56, 189, 248),
        [System.Drawing.Color]::FromArgb(255, 52, 211, 153),
        [System.Drawing.Color]::FromArgb(255, 250, 204, 21),
        [System.Drawing.Color]::FromArgb(255, 251, 146, 60)
    )
    $cb.Positions = [single[]]@(0.0, 0.38, 0.72, 1.0)
    $grad.InterpolationColors = $cb
    $arcPen = New-Object System.Drawing.Pen $grad, 20.0
    $arcPen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $arcPen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $g.DrawArc($arcPen, [single]($cx - $rad), [single]($cy - $rad), [single](2 * $rad), [single](2 * $rad), 135, 270)

    # Aguja y eje central.
    $ang = -45.0 * [Math]::PI / 180.0
    $nx = $cx + [Math]::Cos($ang) * 46
    $ny = $cy + [Math]::Sin($ang) * 46
    $needlePen = New-Object System.Drawing.Pen ([System.Drawing.Color]::FromArgb(255, 248, 250, 252)), 11.0
    $needlePen.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
    $needlePen.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
    $g.DrawLine($needlePen, [single]$cx, [single]$cy, [single]$nx, [single]$ny)
    $hubBrush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 248, 250, 252))
    $g.FillEllipse($hubBrush, [single]($cx - 13), [single]($cy - 13), 26, 26)
    $hubInner = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 15, 23, 42))
    $g.FillEllipse($hubInner, [single]($cx - 5.5), [single]($cy - 5.5), 11, 11)

    $g.Dispose()
    return $bmp
}

$sizes = @(16, 24, 32, 48, 64, 128, 256)
$pngs = @()
foreach ($sz in $sizes) {
    $bmp = New-IconBitmap $sz
    $ms = New-Object System.IO.MemoryStream
    $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png)
    $pngs += , $ms.ToArray()
    $ms.Dispose()
    $bmp.Dispose()
}

# Vista previa grande para el README.
$preview = New-IconBitmap 256
$preview.Save((Join-Path $OutDir "..\docs\icon.png"), [System.Drawing.Imaging.ImageFormat]::Png)
$preview.Dispose()

# Archivo ICO con un fotograma PNG por tamano.
$icoPath = Join-Path $OutDir "rendimiento.ico"
$fs = [System.IO.File]::Create($icoPath)
$bw = New-Object System.IO.BinaryWriter $fs
$bw.Write([uint16]0)
$bw.Write([uint16]1)
$bw.Write([uint16]$sizes.Count)
$offset = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) {
    $sz = $sizes[$i]
    $png = $pngs[$i]
    $dim = if ($sz -ge 256) { 0 } else { $sz }
    $bw.Write([byte]$dim)
    $bw.Write([byte]$dim)
    $bw.Write([byte]0)
    $bw.Write([byte]0)
    $bw.Write([uint16]1)
    $bw.Write([uint16]32)
    $bw.Write([uint32]$png.Length)
    $bw.Write([uint32]$offset)
    $offset += $png.Length
}
foreach ($png in $pngs) { $bw.Write($png) }
$bw.Close()
$fs.Close()

Write-Output "Generado $icoPath ($((Get-Item $icoPath).Length) bytes) y docs\icon.png"
