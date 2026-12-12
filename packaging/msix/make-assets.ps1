# Draws the MSIX logos (the eight-pointed star) so the repo needs no binary art.
# Usage: powershell -ExecutionPolicy Bypass -File make-assets.ps1 -Out <folder>
param([string]$Out = "$PSScriptRoot\Assets")
Add-Type -AssemblyName System.Drawing
New-Item -ItemType Directory -Force $Out | Out-Null

$saffron = [System.Drawing.Color]::FromArgb(255, 0xD9, 0x9A, 0x00)
$blue    = [System.Drawing.Color]::FromArgb(255, 0x2B, 0x35, 0xB0)
$paper   = [System.Drawing.Color]::FromArgb(255, 0xF2, 0xEE, 0xE6)

function Star([System.Drawing.Graphics]$g, [float]$cx, [float]$cy, [float]$r, $color) {
  $pts = New-Object 'System.Drawing.PointF[]' 16
  for ($i = 0; $i -lt 16; $i++) {
    $a = $i * [Math]::PI / 8 - [Math]::PI / 2
    $rad = if ($i % 2 -eq 0) { $r } else { $r * 0.72 }
    $pts[$i] = New-Object System.Drawing.PointF ([float]($cx + $rad * [Math]::Cos($a))), ([float]($cy + $rad * [Math]::Sin($a)))
  }
  $g.FillPolygon((New-Object System.Drawing.SolidBrush $color), $pts)
  $g.FillEllipse((New-Object System.Drawing.SolidBrush $paper), $cx - $r * 0.22, $cy - $r * 0.22, $r * 0.44, $r * 0.44)
}

function Canvas([int]$w, [int]$h) {
  $bmp = New-Object System.Drawing.Bitmap $w, $h, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.SmoothingMode = 'AntiAlias'; $g.TextRenderingHint = 'AntiAliasGridFit'; $g.Clear([System.Drawing.Color]::Transparent)
  return @($bmp, $g)
}

# Square tiles and app list icon: star at about 60 % of the tile (Windows plates it).
foreach ($spec in @(@('Square44x44Logo.png', 44, 0.40), @('Square44x44Logo.targetsize-44_altform-unplated.png', 44, 0.46),
                    @('Square150x150Logo.png', 150, 0.30), @('StoreLogo.png', 50, 0.44))) {
  $c = Canvas $spec[1] $spec[1]; Star $c[1] ($spec[1] / 2) ($spec[1] / 2) ($spec[1] * $spec[2]) $saffron
  $c[0].Save((Join-Path $Out $spec[0]), [System.Drawing.Imaging.ImageFormat]::Png); $c[1].Dispose(); $c[0].Dispose()
}

# Wide tile: star and the wordmark.
$c = Canvas 310 150; Star $c[1] 70 75 34 $saffron
$font = New-Object System.Drawing.Font 'Bahnschrift', 30, ([System.Drawing.FontStyle]::Bold), ([System.Drawing.GraphicsUnit]::Pixel)
$c[1].DrawString('3ibada', $font, (New-Object System.Drawing.SolidBrush $paper), 118, 56)
$c[0].Save((Join-Path $Out 'Wide310x150Logo.png'), [System.Drawing.Imaging.ImageFormat]::Png); $c[1].Dispose(); $c[0].Dispose()
Write-Output "Assets written to $Out"
