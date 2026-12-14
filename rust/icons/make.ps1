# Erzeugt die Symbole: Rohdaten (64x64 RGBA) für die Infoleiste, app.ico für die Verknüpfung, preview.png zur Ansicht.
Add-Type -AssemblyName System.Drawing
$dir = $PSScriptRoot

Add-Type -AssemblyName PresentationCore, WindowsBase

# Zeichnet die Pfade aus den Lucide-Dateien (ISC-Lizenz, lucide.dev) weiß auf den farbigen Grund.
function New-Art([string]$mode) {
    $top, $bottom, $name = if ($mode -eq 'bt') { '#2F9BFF', '#0A5BD3', 'bluetooth' } else { '#3DDC84', '#0E9A50', 'airplay' }
    [xml]$svg = Get-Content "$dir\lucide-$name.svg" -Raw
    $visual = New-Object Windows.Media.DrawingVisual
    $c = $visual.RenderOpen()
    $brush = [Windows.Media.LinearGradientBrush]::new([Windows.Media.ColorConverter]::ConvertFromString($top), [Windows.Media.ColorConverter]::ConvertFromString($bottom), 90)
    $c.DrawRoundedRectangle($brush, $null, [Windows.Rect]::new(4, 4, 248, 248), 60, 60)
    $pen = [Windows.Media.Pen]::new([Windows.Media.Brushes]::White, 2.3)
    $pen.StartLineCap = 'Round'; $pen.EndLineCap = 'Round'; $pen.LineJoin = 'Round'
    # Die 24er-Zeichenfläche mittig auf 256 vergrößern.
    $c.PushTransform([Windows.Media.MatrixTransform]::new(8, 0, 0, 8, 32, 32))
    foreach ($p in $svg.svg.path) { $c.DrawGeometry($null, $pen, [Windows.Media.Geometry]::Parse($p.d)) }
    $c.Close()
    $target = [Windows.Media.Imaging.RenderTargetBitmap]::new(256, 256, 96, 96, [Windows.Media.PixelFormats]::Pbgra32)
    $target.Render($visual)
    $encoder = [Windows.Media.Imaging.PngBitmapEncoder]::new()
    $encoder.Frames.Add([Windows.Media.Imaging.BitmapFrame]::Create($target))
    $stream = [IO.MemoryStream]::new(); $encoder.Save($stream); $stream.Position = 0
    return [Drawing.Bitmap]::new($stream)
}

function Resize($src, [int]$n) {
    $b = New-Object Drawing.Bitmap $n, $n
    $g = [Drawing.Graphics]::FromImage($b); $g.InterpolationMode = 'HighQualityBicubic'; $g.PixelOffsetMode = 'HighQuality'
    $g.DrawImage($src, 0, 0, $n, $n); $g.Dispose(); return $b
}

$art = @{ bt = New-Art 'bt'; air = New-Art 'air' }
foreach ($k in $art.Keys) {
    $s = Resize $art[$k] 64
    $bytes = [byte[]]::new(64 * 64 * 4); $i = 0
    foreach ($y in 0..63) { foreach ($x in 0..63) { $c = $s.GetPixel($x, $y); $bytes[$i++] = $c.R; $bytes[$i++] = $c.G; $bytes[$i++] = $c.B; $bytes[$i++] = $c.A } }
    [IO.File]::WriteAllBytes("$dir\$k.rgba", $bytes)
}
# Verknüpfungssymbol: ein PNG in einem ICO-Behälter.
$png = New-Object IO.MemoryStream; $art.air.Save($png, [Drawing.Imaging.ImageFormat]::Png)
$ico = New-Object IO.MemoryStream; $w = New-Object IO.BinaryWriter $ico
$w.Write([uint16]0); $w.Write([uint16]1); $w.Write([uint16]1); $w.Write([byte[]](0, 0, 0, 0)); $w.Write([uint16]1); $w.Write([uint16]32)
$w.Write([uint32]$png.Length); $w.Write([uint32]22); $w.Write($png.ToArray()); $w.Flush()
[IO.File]::WriteAllBytes("$dir\app.ico", $ico.ToArray())

$p = New-Object Drawing.Bitmap 720, 300; $g = [Drawing.Graphics]::FromImage($p); $g.Clear([Drawing.ColorTranslator]::FromHtml('#1C1C1C'))
$g.DrawImage($art.bt, 40, 20, 200, 200); $g.DrawImage($art.air, 280, 20, 200, 200)
$g.DrawImage((Resize $art.bt 32), 530, 100); $g.DrawImage((Resize $art.air 32), 590, 100)
$g.DrawImage((Resize $art.bt 24), 534, 160); $g.DrawImage((Resize $art.air 24), 594, 160)
$g.Dispose(); $p.Save("$dir\preview.png")
