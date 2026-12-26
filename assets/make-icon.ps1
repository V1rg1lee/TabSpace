# Draws tabspace.ico from tabspace.svg. Nothing to install: WPF, part of Windows, reads the shapes.
# It knows only what the logo uses: <path fill d> and <rect x y width height rx fill>.
param([string]$Svg = "$PSScriptRoot\tabspace.svg", [string]$Ico = "$PSScriptRoot\tabspace.ico")
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName PresentationCore, WindowsBase
$sizes = 16, 20, 24, 25, 30, 32, 40, 48, 64, 96, 128, 256 # 20, 25 and 30: near the clock at 100, 125 and 150 %.
$fine = 8 # Each pixel is the average of 8 x 8 points: cleaner small sizes than a direct drawing.

$root = ([xml](Get-Content $Svg -Raw)).svg
$box = [Windows.Rect]::Parse(($root.viewBox -replace ' ', ','))

function Get-Picture([int]$size) {
    $visual = New-Object Windows.Media.DrawingVisual
    $context = $visual.RenderOpen()
    $scale = $size * $fine / $box.Width
    $context.PushTransform((New-Object Windows.Media.MatrixTransform $scale, 0, 0, $scale, (-$box.X * $scale), (-$box.Y * $scale)))
    foreach ($shape in $root.ChildNodes) {
        $brush = [Windows.Media.BrushConverter]::new().ConvertFromInvariantString($shape.fill)
        switch ($shape.LocalName) {
            'path' { $context.DrawGeometry($brush, $null, [Windows.Media.Geometry]::Parse($shape.d)) }
            'rect' {
                $rect = New-Object Windows.Rect $shape.x, $shape.y, $shape.width, $shape.height
                $context.DrawRoundedRectangle($brush, $null, $rect, $shape.rx, $shape.rx)
            }
            default { throw "Shape not supported: $($shape.LocalName)" }
        }
    }
    $context.Close()
    $large = New-Object Windows.Media.Imaging.RenderTargetBitmap ($size * $fine), ($size * $fine), 96, 96, ([Windows.Media.PixelFormats]::Pbgra32)
    $large.Render($visual)
    $source = New-Object byte[] ($size * $fine * $size * $fine * 4)
    $large.CopyPixels($source, $size * $fine * 4, 0)
    $pixels = [TabSpaceIcon]::Average($source, $size, $fine)
    $small = [Windows.Media.Imaging.BitmapSource]::Create($size, $size, 96, 96, [Windows.Media.PixelFormats]::Bgra32, $null, $pixels, $size * 4)
    $png = New-Object Windows.Media.Imaging.PngBitmapEncoder
    $png.Frames.Add([Windows.Media.Imaging.BitmapFrame]::Create($small))
    $stream = New-Object IO.MemoryStream
    $png.Save($stream)
    , $stream.ToArray()
}

Add-Type @'
public static class TabSpaceIcon {
    // From premultiplied points to plain pixels.
    public static byte[] Average(byte[] source, int size, int fine) {
        var result = new byte[size * size * 4];
        for (int y = 0; y < size; y++) for (int x = 0; x < size; x++) {
            var sum = new int[4];
            for (int j = 0; j < fine; j++) for (int i = 0; i < fine; i++)
                for (int c = 0; c < 4; c++) sum[c] += source[((y * fine + j) * size * fine + x * fine + i) * 4 + c];
            int at = (y * size + x) * 4;
            if (sum[3] == 0) continue;
            for (int c = 0; c < 3; c++) result[at + c] = (byte)System.Math.Min(255, (sum[c] * 255 + sum[3] / 2) / sum[3]);
            result[at + 3] = (byte)((sum[3] + fine * fine / 2) / (fine * fine));
        }
        return result;
    }
}
'@

$pictures = foreach ($size in $sizes) { , (Get-Picture $size) }
$file = New-Object IO.MemoryStream
$writer = New-Object IO.BinaryWriter $file
foreach ($n in 0, 1, $sizes.Count) { $writer.Write([uint16]$n) }
$offset = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) {
    # 256 is written 0: the field is one byte.
    foreach ($n in ($sizes[$i] % 256), ($sizes[$i] % 256), 0, 0) { $writer.Write([byte]$n) }
    foreach ($n in 1, 32) { $writer.Write([uint16]$n) }
    foreach ($n in $pictures[$i].Length, $offset) { $writer.Write([uint32]$n) }
    $offset += $pictures[$i].Length
}
foreach ($picture in $pictures) { $writer.Write([byte[]]$picture) }
[IO.File]::WriteAllBytes($Ico, $file.ToArray())
"$Ico : $($sizes.Count) sizes, $($file.Length) bytes"
