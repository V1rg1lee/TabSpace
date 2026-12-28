# Draws the two pictures of the installer from assets/tabspace.svg, at three densities. WPF only, nothing to install.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName PresentationCore, WindowsBase
$root = ([xml](Get-Content "$PSScriptRoot\..\assets\tabspace.svg" -Raw)).svg
$box = [Windows.Rect]::Parse(($root.viewBox -replace ' ', ','))
$to = New-Item -ItemType Directory -Force "$PSScriptRoot\images"
function Get-Brush([string]$c) { [Windows.Media.BrushConverter]::new().ConvertFromInvariantString($c) }

function Write-Logo($context, [double]$x, [double]$y, [double]$size) {
    $scale = $size / $box.Width
    $context.PushTransform((New-Object Windows.Media.MatrixTransform $scale, 0, 0, $scale, ($x - $box.X * $scale), ($y - $box.Y * $scale)))
    foreach ($shape in $root.ChildNodes) {
        if ($shape.LocalName -eq 'path') { $context.DrawGeometry((Get-Brush $shape.fill), $null, [Windows.Media.Geometry]::Parse($shape.d)) }
        else { $context.DrawRoundedRectangle((Get-Brush $shape.fill), $null, (New-Object Windows.Rect $shape.x, $shape.y, $shape.width, $shape.height), $shape.rx, $shape.rx) }
    }
    $context.Pop()
}

function Save-Picture([string]$name, [int]$wide, [int]$high, [double]$scale, [scriptblock]$draw) {
    $visual = New-Object Windows.Media.DrawingVisual
    $context = $visual.RenderOpen()
    $context.PushTransform((New-Object Windows.Media.ScaleTransform $scale, $scale))
    & $draw $context
    $context.Close()
    $picture = New-Object Windows.Media.Imaging.RenderTargetBitmap ([int]($wide * $scale)), ([int]($high * $scale)), 96, 96, ([Windows.Media.PixelFormats]::Pbgra32)
    $picture.Render($visual)
    $png = New-Object Windows.Media.Imaging.PngBitmapEncoder
    $png.Frames.Add([Windows.Media.Imaging.BitmapFrame]::Create($picture))
    $file = [IO.File]::Create("$to\$name-$([int]($scale * 100)).png")
    $png.Save($file)
    $file.Close()
}

foreach ($scale in 1, 1.5, 2) {
    Save-Picture 'logo' 58 58 $scale { param($c) Write-Logo $c 3 3 52 }
    Save-Picture 'welcome' 164 314 $scale {
        param($c)
        $c.DrawRectangle((New-Object Windows.Media.LinearGradientBrush ([Windows.Media.Color]::FromRgb(0x1b, 0x20, 0x33)), ([Windows.Media.Color]::FromRgb(0x2b, 0x36, 0x63)), 90), $null, (New-Object Windows.Rect 0, 0, 164, 314))
        Write-Logo $c 41 108 82
    }
}
