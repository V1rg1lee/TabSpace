// The staging of the film: the recorded windows on a background made of the logo, with a title, the keys, and short transitions.
// The desktop of the recording has one colour. It becomes transparent, and what darkens it stays as a shadow.
// Nothing of the windows is drawn or accelerated here: they are the pictures of the screen, at their times.
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.Runtime.InteropServices;

namespace Film {
    /// What the camera looks at, at a time of the scene in milliseconds. It moves for `Slide` ms before getting there.
    public sealed class View {
        public int At, Slide = 600;
        public float X, Y, W, H;
    }

    public sealed class Shot {
        /// Without a file: the name of the program, with `Sub` below.
        public string File, Title, Sub;
        public string[] Keys = new string[0];
        /// Times when the keys go down.
        public int[] Press = new int[0];
        /// Part of the recording that may be shown.
        public Rectangle Take;
        /// Shown as whole screens, with a frame, instead of windows alone. A second one stands on the right.
        public bool Screen;
        public Rectangle Second;
        public string Left, Right;
        public View[] Views = new View[0];
        public int From, To;
    }

    public static class Montage {
        const int Wide = 1920, High = 1080, Enter = 550, Rest = 150;
        static readonly RectangleF Stage = new RectangleF(96, 238, 1728, 806);
        static readonly Color Mint = Color.FromArgb(0x4f, 0xd4, 0xb5), Indigo = Color.FromArgb(0x42, 0x57, 0xc9);

        /// How long the whole film is, in milliseconds.
        public static int Length(Shot[] shots) { int n = 0; foreach (var s in shots) n += Enter + s.To - s.From + Rest; return n; }

        public static IEnumerable<Bitmap> Frames(Shot[] shots, int wide, double rate) {
            int high = wide * High / Wide;
            double now = 0;
            Bitmap last = null, same = null;
            for (int i = 0; i < shots.Length; i++) {
                var s = shots[i];
                double all = Enter + s.To - s.From + Rest;
                using (var take = s.File == null ? null : new Cutout(s.File)) {
                    Bitmap layer = null;
                    string drawn = null;
                    for (; now < all; now += 1000 / rate) {
                        double at = s.From + Math.Max(0, Math.Min(s.To - s.From, now - Enter));
                        if (take != null) take.At((int)at);
                        // Nothing moved since the last picture: it is the same one.
                        string state = now < Math.Max(Enter, 700) ? null : take == null ? "" : take.Changes + " " + (s.Screen ? "" : Looking(s.Views, at).ToString()) + " " + Down(s, at);
                        if (state != null && state == drawn) { yield return (Bitmap)same.Clone(); continue; }
                        drawn = state;
                        if (layer != null) layer.Dispose();
                        layer = new Bitmap(wide, high, PixelFormat.Format32bppPArgb);
                        using (var g = Canvas(layer)) {
                            if (take == null) Name(g, s, Math.Min(1, now / 700));
                            else Scene(g, s, take, at, now);
                        }
                        var b = new Bitmap(wide, high, PixelFormat.Format32bppRgb);
                        using (var g = Canvas(b)) {
                            double enter = Ease(now / Enter);
                            Background(g, i == 0 ? 0 : i - 1 + enter);
                            g.ResetTransform();
                            if (last != null && now < Enter) Lay(g, last, 1 - Ease(now / (Enter * 0.45)), -enter * 0.05 * wide);
                            Lay(g, layer, last == null ? 1 : Ease((now - Enter * 0.4) / (Enter * 0.6)), last == null ? 0 : (1 - enter) * 0.06 * wide);
                        }
                        if (same != null) same.Dispose();
                        same = (Bitmap)b.Clone();
                        yield return b;
                    }
                    now -= all;
                    if (last != null) last.Dispose();
                    last = layer;
                }
            }
            if (last != null) last.Dispose();
            if (same != null) same.Dispose();
        }

        public static void Gif(string path, Shot[] shots, int wide, double rate) { Maker.Gif(path, () => Frames(shots, wide, rate), wide, wide * High / Wide, rate); }

        public static void Mp4(string path, Shot[] shots, int wide, int rate, int quality) { Maker.Mp4(path, Frames(shots, wide, rate), wide, wide * High / Wide, rate, quality); }

        /// Small pictures of the whole film, with their times, to check it.
        public static void Look(string path, Shot[] shots, double rate) {
            const int across = 8, w = 480, h = 270;
            int n = 0, all = (int)Math.Ceiling(Length(shots) * rate / 1000);
            using (var sheet = new Bitmap(across * w, (all + across - 1) / across * h, PixelFormat.Format24bppRgb)) {
                using (var g = Graphics.FromImage(sheet)) using (var font = new Font("Segoe UI", 18, GraphicsUnit.Pixel))
                    foreach (var b in Frames(shots, 960, rate)) {
                        int x = n % across * w, y = n / across * h;
                        g.DrawImage(b, x, y, w - 4, h - 4); b.Dispose();
                        g.DrawString((n++ / rate).ToString("0.0"), font, Brushes.Yellow, x + 4, y + h - 28);
                    }
                sheet.Save(path, ImageFormat.Png);
            }
        }

        // Without it, letters stand too far from each other once scaled.
        static readonly StringFormat Tight = new StringFormat(StringFormat.GenericTypographic) { FormatFlags = StringFormatFlags.NoWrap | StringFormatFlags.NoClip };

        static SizeF Size(Graphics g, string text, Font f) { return g.MeasureString(text, f, PointF.Empty, Tight); }

        static double Ease(double t) { t = Math.Max(0, Math.Min(1, t)); return t * t * (3 - 2 * t); }

        static Graphics Canvas(Bitmap b) {
            var g = Graphics.FromImage(b);
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
            g.PixelOffsetMode = PixelOffsetMode.HighQuality;
            g.TextRenderingHint = TextRenderingHint.AntiAlias;
            g.ScaleTransform((float)b.Width / Wide, (float)b.Width / Wide);
            return g;
        }

        static void Lay(Graphics g, Bitmap b, double alpha, double x) {
            if (alpha <= 0) return;
            if (alpha >= 1 && Math.Abs(x) < 0.5) { g.DrawImageUnscaled(b, 0, 0); return; }
            using (var a = new ImageAttributes()) {
                a.SetColorMatrix(new ColorMatrix { Matrix33 = (float)alpha });
                g.DrawImage(b, new Rectangle((int)Math.Round(x), 0, b.Width, b.Height), 0, 0, b.Width, b.Height, GraphicsUnit.Pixel, a);
            }
        }

        /// The two folders of the logo, large, that move a little from one scene to the next.
        static void Background(Graphics g, double scene) {
            using (var f = new LinearGradientBrush(new Rectangle(-4, -4, Wide + 8, High + 8), Color.FromArgb(0x1f, 0x27, 0x62), Color.FromArgb(0x2a, 0x39, 0x90), 28f)) g.FillRectangle(f, -4, -4, Wide + 8, High + 8);
            double a = scene * 1.1;
            using (var p = Front()) using (var f = new SolidBrush(Color.FromArgb(34, Mint))) Fill(g, p, f, 1130 + 130 * Math.Sin(a), -150 + 70 * Math.Cos(a), 10.4);
            using (var p = Front()) using (var f = new SolidBrush(Color.FromArgb(74, Indigo))) Fill(g, p, f, 880 - 150 * Math.Sin(a), 190 + 60 * Math.Sin(a), 12);
        }

        static void Fill(Graphics g, GraphicsPath p, Brush f, double x, double y, double scale) {
            var state = g.Save();
            g.TranslateTransform((float)x, (float)y); g.ScaleTransform((float)scale, (float)scale);
            g.FillPath(f, p);
            g.Restore(state);
        }

        // The shapes of tabspace.svg, from their own corner.
        static GraphicsPath Front() {
            var p = new GraphicsPath();
            p.AddArc(0, 0, 26, 26, 180, 90); p.AddLine(40, 0, 50, 12); p.AddArc(57, 12, 26, 26, 270, 90);
            p.AddArc(57, 57, 26, 26, 0, 90); p.AddArc(0, 57, 26, 26, 90, 90); p.CloseFigure();
            return p;
        }

        static GraphicsPath Back() {
            var p = new GraphicsPath();
            p.AddArc(0, 0, 26, 26, 180, 90); p.AddLine(37, 0, 47, 12); p.AddArc(58, 12, 26, 26, 270, 90);
            p.AddArc(58, 71, 26, 26, 0, 90); p.AddLine(64, 97, 64, 46); p.AddArc(34, 31, 30, 30, 0, -90); p.AddLine(49, 31, 0, 31); p.CloseFigure();
            return p;
        }

        static void Name(Graphics g, Shot s, double t) {
            using (var title = new Font("Segoe UI Semibold", 150, GraphicsUnit.Pixel)) using (var small = new Font("Segoe UI", 46, GraphicsUnit.Pixel)) using (var soft = new SolidBrush(Color.FromArgb(0x9d, 0xea, 0xd6))) {
                float text = Math.Max(Size(g, s.Title, title).Width, Size(g, s.Sub, small).Width), left = (Wide - 300 - text) / 2;
                double open = Ease(t);
                using (var p = Back()) using (var f = new SolidBrush(Mint)) Fill(g, p, f, left + 21 * 2.4 * open, 424 + 21 * 2.4 * (1 - open), 2.4);
                using (var p = Front()) using (var f = new SolidBrush(Color.FromArgb(0x5b, 0x72, 0xea))) Fill(g, p, f, left, 424 + 21 * 2.4, 2.4);
                using (var p = Round(new RectangleF((float)(left + 13 * 2.4), (float)(424 + 48 * 2.4), 57 * 2.4f, 43 * 2.4f), 28)) using (var f = new SolidBrush(Color.FromArgb(0xf2, 0xf5, 0xff))) g.FillPath(f, p);
                g.DrawString(s.Title, title, Brushes.White, left + 300, 390, Tight);
                g.DrawString(s.Sub, small, soft, left + 306, 580, Tight);
            }
        }

        static GraphicsPath Round(RectangleF r, float k) {
            var p = new GraphicsPath();
            p.AddArc(r.X, r.Y, k, k, 180, 90); p.AddArc(r.Right - k, r.Y, k, k, 270, 90);
            p.AddArc(r.Right - k, r.Bottom - k, k, k, 0, 90); p.AddArc(r.X, r.Bottom - k, k, k, 90, 90); p.CloseFigure();
            return p;
        }

        static void Scene(Graphics g, Shot s, Cutout take, double at, double now) {
            if (s.Screen) {
                float gap = s.Second.Width > 0 ? 40 : 0, over = s.Left == null ? 0 : 50;
                float k = Math.Min((Stage.Width - gap) / (s.Take.Width + s.Second.Width), (Stage.Height - over) / s.Take.Height);
                float x = Stage.X + (Stage.Width - gap - k * (s.Take.Width + s.Second.Width)) / 2, y = Stage.Y + over + (Stage.Height - over - k * s.Take.Height) / 2;
                Panel(g, take, s.Take, new RectangleF(x, y, k * s.Take.Width, k * s.Take.Height), s.Left);
                if (gap > 0) Panel(g, take, s.Second, new RectangleF(x + gap + k * s.Take.Width, y, k * s.Second.Width, k * s.Second.Height), s.Right);
            } else {
                var v = Looking(s.Views, at);
                float k = Math.Min(Stage.Width / v.Width, Stage.Height / v.Height);
                float x = Stage.X + (Stage.Width - k * v.Width) / 2 - k * v.X, y = Stage.Y + (Stage.Height - k * v.Height) / 2 - k * v.Y;
                g.DrawImage(take.Picture, new RectangleF(x + k * s.Take.X, y + k * s.Take.Y, k * s.Take.Width, k * s.Take.Height), s.Take, GraphicsUnit.Pixel);
            }
            Words(g, s, at, now);
        }

        static RectangleF Looking(View[] views, double at) {
            var r = new RectangleF(views[0].X, views[0].Y, views[0].W, views[0].H);
            for (int i = 1; i < views.Length; i++) {
                var v = views[i];
                float t = (float)Ease((at - v.At + v.Slide) / v.Slide);
                r = new RectangleF(r.X + t * (v.X - r.X), r.Y + t * (v.Y - r.Y), r.Width + t * (v.W - r.Width), r.Height + t * (v.H - r.Height));
            }
            return r;
        }

        static void Panel(Graphics g, Cutout take, Rectangle part, RectangleF to, string name) {
            for (int i = 6; i > 0; i--) using (var p = Round(new RectangleF(to.X - 3 * i, to.Y - 3 * i + 12, to.Width + 6 * i, to.Height + 6 * i), 28 + 6 * i)) using (var f = new SolidBrush(Color.FromArgb(14, 6, 9, 34))) g.FillPath(f, p);
            using (var p = Round(to, 28)) {
                // One color: a GIF has 256 of them, and a second gradient shows as stripes.
                using (var f = new SolidBrush(Color.FromArgb(0x4c, 0x63, 0xcb))) g.FillPath(f, p);
                var state = g.Save();
                g.SetClip(p);
                g.DrawImage(take.Picture, to, part, GraphicsUnit.Pixel);
                g.Restore(state);
                using (var line = new Pen(Color.FromArgb(0x8f, 0x9f, 0xf0), 4)) g.DrawPath(line, p);
            }
            if (name != null) using (var f = new Font("Segoe UI Semibold", 32, GraphicsUnit.Pixel)) g.DrawString(name, f, Brushes.White, to.X + 6, to.Y - 52, Tight);
        }

        static void Words(Graphics g, Shot s, double at, double now) {
            using (var title = new Font("Segoe UI Semibold", 66, GraphicsUnit.Pixel)) using (var small = new Font("Segoe UI", 36, GraphicsUnit.Pixel)) using (var soft = new SolidBrush(Color.FromArgb(0x9d, 0xea, 0xd6))) {
                float grow = (float)(134 * Ease(now / Enter));
                if (grow > 12) using (var p = Round(new RectangleF(96, 78, 12, grow), 12)) using (var f = new SolidBrush(Mint)) g.FillPath(f, p);
                g.DrawString(s.Title, title, Brushes.White, 136, 62, Tight);
                g.DrawString(s.Sub, small, soft, 139, 154, Tight);
            }
            if (s.Keys.Length == 0) return;
            double down = Down(s, at);
            using (var font = new Font("Segoe UI Semibold", 32, GraphicsUnit.Pixel)) {
                float x = Wide - 96;
                for (int i = s.Keys.Length - 1; i >= 0; i--) {
                    var size = Size(g, s.Keys[i], font);
                    float w = Math.Max(72, size.Width + 48), y = 104 + 8 * (float)down;
                    x -= w;
                    using (var p = Round(new RectangleF(x, 112, w, 72), 24)) using (var f = new SolidBrush(Color.FromArgb(0x2a, 0x37, 0x92))) g.FillPath(f, p);
                    var up = Color.FromArgb(0x5b, 0x72, 0xea);
                    using (var p = Round(new RectangleF(x, y, w, 72), 24)) using (var f = new SolidBrush(Color.FromArgb(Mix(up.R, 0x2f, down), Mix(up.G, 0xa8, down), Mix(up.B, 0x92, down)))) g.FillPath(f, p);
                    g.DrawString(s.Keys[i], font, Brushes.White, x + (w - size.Width) / 2, y + (72 - size.Height) / 2, Tight);
                    x -= 14;
                }
            }
        }

        /// How far the keys are down: about a quarter of a second in all.
        static double Down(Shot s, double at) {
            double down = 0;
            foreach (int t in s.Press) down = Math.Max(down, 1 - Math.Abs(at - t) / 160);
            return Ease(down * 1.6);
        }

        static int Mix(int a, int b, double t) { return (int)Math.Round(a + (b - a) * t); }
    }

    /// The pictures of a recording without the desktop behind the windows.
    sealed class Cutout : IDisposable {
        // The colour of the desktop of `bench film`.
        const double Red = 62, Green = 74, Blue = 92;
        readonly Reel reel;
        readonly byte[] pixels;
        readonly bool[] seen;
        readonly int[] stack;
        readonly GCHandle pin;
        int next = int.MinValue;
        public readonly Bitmap Picture;
        /// How many times the picture changed.
        public int Changes;

        public Cutout(string path) {
            reel = new Reel(path);
            pixels = new byte[reel.Pixels.Length]; seen = new bool[reel.W * reel.H]; stack = new int[reel.W * reel.H];
            pin = GCHandle.Alloc(pixels, GCHandleType.Pinned);
            Picture = new Bitmap(reel.W, reel.H, reel.W * 4, PixelFormat.Format32bppArgb, pin.AddrOfPinnedObject());
        }

        public void At(int ms) {
            reel.At(ms);
            if (reel.Next == next) return;
            next = reel.Next;
            Changes++;
            Cut();
        }

        /// How dark the desktop is at this place, or -1 where something else is.
        double Dark(int i) {
            double b = reel.Pixels[4 * i] / Blue, g = reel.Pixels[4 * i + 1] / Green, r = reel.Pixels[4 * i + 2] / Red, m = (b + g + r) / 3;
            return m > 1.03 || m < 0.42 || Math.Abs(b - m) > 0.05 || Math.Abs(g - m) > 0.05 || Math.Abs(r - m) > 0.05 ? -1 : m;
        }

        void Cut() {
            int w = reel.W, h = reel.H, n = 0;
            Buffer.BlockCopy(reel.Pixels, 0, pixels, 0, pixels.Length);
            for (int i = 0; i < seen.Length; i++) { pixels[4 * i + 3] = 255; seen[i] = false; }
            // From every row of eight pixels of the plain desktop, to all that touches it.
            for (int y = 0; y < h; y++) for (int x = 0, run = 0; x < w; x++) {
                int i = y * w + x;
                run = reel.Pixels[4 * i] == Blue && reel.Pixels[4 * i + 1] == Green && reel.Pixels[4 * i + 2] == Red ? run + 1 : 0;
                if (run >= 8 && !seen[i]) { seen[i] = true; stack[n++] = i; }
                while (n > 0) {
                    int p = stack[--n], px = p % w;
                    double m = Dark(p);
                    int a = (int)Math.Round(255 * Math.Max(0, 1 - m));
                    pixels[4 * p] = 30; pixels[4 * p + 1] = 12; pixels[4 * p + 2] = 10; pixels[4 * p + 3] = (byte)(a < 4 ? 0 : a);
                    if (px > 0) n = Try(p - 1, n);
                    if (px < w - 1) n = Try(p + 1, n);
                    if (p >= w) n = Try(p - w, n);
                    if (p < seen.Length - w) n = Try(p + w, n);
                }
            }
        }

        int Try(int i, int n) {
            if (seen[i] || Dark(i) < 0) return n;
            seen[i] = true; stack[n++] = i;
            return n;
        }

        public void Dispose() { Picture.Dispose(); pin.Free(); reel.Dispose(); }
    }
}
