// The video that plays in full screen in the film of the README: a short talk about the invented project Atlas, drawn here.
// Nothing in it comes from someone else. Compiled with assets/film.cs, whose encoder writes it.
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;

namespace Film {
    public static class Talk {
        const int W = 1920, H = 1080, Rate = 30;
        /// Seconds of each of its two parts. It starts again without a jump.
        const double Part = 6;
        static readonly Color Back = Color.FromArgb(0x12, 0x1a, 0x2b), Box = Color.FromArgb(0x1e, 0x2a, 0x44), Line = Color.FromArgb(0x3a, 0x4d, 0x74);
        static readonly Color Slow = Color.FromArgb(0xf0, 0x9a, 0x4a), Fast = Color.FromArgb(0x4f, 0xd6, 0xb4), Dim = Color.FromArgb(0xa9, 0xb6, 0xd0);
        static readonly double[] Months = { 0.42, 0.55, 0.48, 0.70, 0.81, 0.95 };

        public static void Write(string path) { Maker.Mp4(path, Frames(), W, H, Rate, 6000000); }

        static IEnumerable<Bitmap> Frames() {
            for (int i = 0; i < 2 * Part * Rate; i++) {
                var b = new Bitmap(W, H, PixelFormat.Format32bppRgb);
                using (var g = Graphics.FromImage(b)) {
                    g.SmoothingMode = SmoothingMode.AntiAlias;
                    g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
                    double t = (double)i / Rate;
                    Draw(g, t >= Part, t % Part);
                }
                yield return b;
            }
        }

        static double Ease(double t) { t = Math.Max(0, Math.Min(1, t)); return t * t * (3 - 2 * t); }

        static void Text(Graphics g, string text, float size, Color color, float x, float y, bool middle, bool strong) {
            using (var font = new Font(strong ? "Segoe UI Semibold" : "Segoe UI", size, GraphicsUnit.Pixel))
            using (var brush = new SolidBrush(color))
            using (var at = new StringFormat { Alignment = middle ? StringAlignment.Center : StringAlignment.Near })
                g.DrawString(text, font, brush, x, y, at);
        }

        static void Panel(Graphics g, RectangleF r, Color edge) {
            using (var p = new GraphicsPath()) {
                const float d = 36;
                p.AddArc(r.Left, r.Top, d, d, 180, 90); p.AddArc(r.Right - d, r.Top, d, d, 270, 90);
                p.AddArc(r.Right - d, r.Bottom - d, d, d, 0, 90); p.AddArc(r.Left, r.Bottom - d, d, d, 90, 90);
                p.CloseFigure();
                using (var fill = new SolidBrush(Box)) g.FillPath(fill, p);
                using (var pen = new Pen(edge, 4)) g.DrawPath(pen, p);
            }
        }

        /// A wire, and what travels on it, from 0 to 1.
        static void Wire(Graphics g, PointF a, PointF b, Color color, double at) {
            using (var pen = new Pen(Line, 5)) g.DrawLine(pen, a, b);
            if (at <= 0 || at >= 1) return;
            float x = a.X + (float)((b.X - a.X) * at), y = a.Y + (float)((b.Y - a.Y) * at);
            using (var glow = new SolidBrush(Color.FromArgb(70, color))) g.FillEllipse(glow, x - 26, y - 26, 52, 52);
            using (var fill = new SolidBrush(color)) g.FillEllipse(fill, x - 13, y - 13, 26, 26);
        }

        static void Draw(Graphics g, bool cached, double t) {
            g.Clear(Back);
            Color color = cached ? Fast : Slow;
            Text(g, "ATLAS 2.0  ·  UNDER THE HOOD", 30, Dim, 130, 84, false, true);
            Text(g, "Why the charts load twice as fast", 76, Color.White, 124, 122, false, true);
            Text(g, cached ? "After: the cache already knows the answer" : "Before: every chart asks every station", 42, color, 128, 232, false, false);

            // One answer lasts twice as long without the cache.
            double turn = cached ? 1.5 : 3, at = t % turn / turn;
            var cache = new RectangleF(720, 520, 330, 180);
            var chart = new RectangleF(1290, 370, 500, 480);
            for (int i = 0; i < 3; i++) {
                var s = new RectangleF(130, 370 + i * 170, 300, 130);
                var from = new PointF(s.Right, s.Top + 65);
                var via = cached ? new PointF(cache.Left, cache.Top + 90) : new PointF(chart.Left, chart.Top + 100 + i * 140);
                Wire(g, from, via, color, cached ? 0 : Ease(at * 1.5 - i * 0.14));
                Panel(g, s, Line);
                Text(g, "Station " + (i + 1), 38, Color.White, s.Left + 150, s.Top + 20, true, true);
                Text(g, new[] { "wind", "rain", "sun" }[i], 28, Dim, s.Left + 150, s.Top + 72, true, false);
            }
            if (cached) {
                Wire(g, new PointF(cache.Right, cache.Top + 90), new PointF(chart.Left, cache.Top + 90), color, Ease(at * 1.8));
                Panel(g, cache, color);
                Text(g, "Cache", 46, Color.White, cache.Left + 165, cache.Top + 32, true, true);
                Text(g, "ready", 30, color, cache.Left + 165, cache.Top + 96, true, false);
            }
            Panel(g, chart, Line);
            double full = t < turn ? Ease(at * 2 - 1) : 1;
            for (int i = 0; i < Months.Length; i++) {
                float high = (float)(330 * Months[i] * Math.Max(full, 0.04));
                using (var fill = new SolidBrush(i == Months.Length - 1 ? color : Color.FromArgb(0x5b, 0x7c, 0xc4)))
                    g.FillRectangle(fill, chart.Left + 46 + i * 70, chart.Bottom - 60 - high, 50, high);
            }
            using (var pen = new Pen(Dim, 3)) g.DrawLine(pen, chart.Left + 34, chart.Bottom - 58, chart.Right - 34, chart.Bottom - 58);

            double took = (cached ? 410 : 840) * Math.Min(1, t / turn);
            Text(g, string.Format("{0:0} ms", took), 84, color, 124, 905, false, true);
            using (var under = new SolidBrush(Box)) g.FillRectangle(under, 470, 950, 1320, 26);
            using (var fill = new SolidBrush(color)) g.FillRectangle(fill, 470, 950, (float)(1320 * took / 840), 26);
        }
    }
}
