# Draws the MSIX logos (the mishkat mark) so the repo needs no binary art.
# The geometry matches native/src/logo.rs: an alfiz frame around a pointed horseshoe
# arch, with the light hanging in the head of the arch. Below ~24 px the frame is dropped.
# Usage: powershell -ExecutionPolicy Bypass -File make-assets.ps1 -Out <folder>
param([string]$Out = "$PSScriptRoot\Assets")
Add-Type -AssemblyName System.Drawing
New-Item -ItemType Directory -Force $Out | Out-Null

$saffron = [System.Drawing.Color]::FromArgb(255, 0xF2, 0xB6, 0x32)
$night   = [System.Drawing.Color]::FromArgb(255, 0x1B, 0x20, 0x48)
$paper   = [System.Drawing.Color]::FromArgb(255, 0xF6, 0xF1, 0xE7)

# The doorway on the 100-unit square, as an open polyline (see logo.rs for the construction).
function ArchPoints {
  $R = 24.0; $off = 4.0; $cy = 40.0; $bottom = 94.0
  $cl = 50.0 + $off
  $start = (180.0 - 25.0) * [Math]::PI / 180.0
  $top = 2 * [Math]::PI - [Math]::Acos(-$off / $R)
  $left = @()
  for ($i = 0; $i -le 32; $i++) {
    $a = $start + ($top - $start) * $i / 32
    $left += ,@(($cl + $R * [Math]::Cos($a)), ($cy + $R * [Math]::Sin($a)))
  }
  $pts = @(,@($left[0][0], $bottom)) + $left
  $right = @()
  for ($i = $pts.Count - 2; $i -ge 0; $i--) { $right += ,@((100.0 - $pts[$i][0]), $pts[$i][1]) }
  return $pts + $right
}
$arch = ArchPoints

# Draw the mark into a box of $size pixels at ($x, $y).
function Mark([System.Drawing.Graphics]$g, [float]$x, [float]$y, [float]$size, $color) {
  $k = $size / 100.0
  $framed = $size -gt 30
  $stroke = if ($framed) { 7.0 } else { 10.5 }
  $pen = New-Object System.Drawing.Pen $color, ([float]($stroke * $k)); $pen.LineJoin = 'Miter'
  $pf = New-Object 'System.Drawing.PointF[]' $arch.Count
  for ($i = 0; $i -lt $arch.Count; $i++) { $pf[$i] = New-Object System.Drawing.PointF ([float]($x + $arch[$i][0] * $k)), ([float]($y + $arch[$i][1] * $k)) }
  $g.DrawLines($pen, $pf)
  if ($framed) {
    $fp = New-Object System.Drawing.Pen $color, ([float](4.5 * $k))
    $g.DrawRectangle($fp, [float]($x + 14 * $k), [float]($y + 6 * $k), [float](72 * $k), [float](88 * $k))
  }
  $sr = if ($framed) { 9.0 } else { 11.25 }
  $g.FillEllipse((New-Object System.Drawing.SolidBrush $color), [float]($x + (50 - $sr) * $k), [float]($y + (47 - $sr) * $k), [float](2 * $sr * $k), [float](2 * $sr * $k))
}

function Canvas([int]$w, [int]$h) {
  $bmp = New-Object System.Drawing.Bitmap $w, $h, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.SmoothingMode = 'AntiAlias'; $g.TextRenderingHint = 'AntiAliasGridFit'; $g.Clear([System.Drawing.Color]::Transparent)
  return @($bmp, $g)
}

# Square tiles and the app list icon: the mark at a share of the tile (Windows plates it).
foreach ($spec in @(@('Square44x44Logo.png', 44, 0.78), @('Square44x44Logo.targetsize-44_altform-unplated.png', 44, 0.86),
                    @('Square150x150Logo.png', 150, 0.56), @('StoreLogo.png', 50, 0.84))) {
  $n = $spec[1]; $s = $n * $spec[2]
  $c = Canvas $n $n; Mark $c[1] (($n - $s) / 2) (($n - $s) / 2) $s $saffron
  $c[0].Save((Join-Path $Out $spec[0]), [System.Drawing.Imaging.ImageFormat]::Png); $c[1].Dispose(); $c[0].Dispose()
}

# Wide tile: mark and the wordmark.
$c = Canvas 310 150; Mark $c[1] 28 33 84 $saffron
$font = New-Object System.Drawing.Font 'Sitka Banner', 34, ([System.Drawing.FontStyle]::Bold), ([System.Drawing.GraphicsUnit]::Pixel)
$c[1].DrawString('3ibada', $font, (New-Object System.Drawing.SolidBrush $paper), 120, 52)
$c[0].Save((Join-Path $Out 'Wide310x150Logo.png'), [System.Drawing.Imaging.ImageFormat]::Png); $c[1].Dispose(); $c[0].Dispose()
Write-Output "Assets written to $Out"
