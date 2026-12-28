// Turns the scenes written by `bench film` into an animated GIF and an MP4. Used by make-film.ps1.
// The pictures and their times are those of the screen: nothing is accelerated, only the caption below them is added.
using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.IO;
using System.Runtime.InteropServices;

namespace Film {
    /// One scene, read from its start to its end.
    public sealed class Reel : IDisposable {
        const int Part = 32;
        readonly BinaryReader file;
        public readonly int W, H;
        public readonly byte[] Pixels;
        public int Next = -1;
        public Reel(string path) {
            file = new BinaryReader(new BufferedStream(File.OpenRead(path), 1 << 20));
            W = file.ReadInt32(); H = file.ReadInt32();
            Pixels = new byte[W * H * 4];
            Peek();
        }
        void Peek() { Next = file.BaseStream.Position + 8 <= file.BaseStream.Length ? file.ReadInt32() : -1; }
        void Step() {
            int across = (W + Part - 1) / Part;
            for (int n = file.ReadInt32(); n > 0; n--) {
                int p = file.ReadInt32(), x = p % across * Part, y = p / across * Part, wide = Math.Min(Part, W - x) * 4;
                for (int r = y; r < Math.Min(y + Part, H); r++) file.Read(Pixels, (r * W + x) * 4, wide);
            }
            Peek();
        }
        /// Goes to what the screen showed at this time.
        public void At(int ms) { while (Next >= 0 && Next <= ms) Step(); }
        public static int Length(string path) {
            using (var r = new Reel(path)) { int last = 0; while (r.Next >= 0) { last = r.Next; r.Step(); } return last; }
        }
        public void Dispose() { file.Dispose(); }
    }

    public sealed class Scene {
        public string Path, Text, Keys;
        /// Part of the pictures that is shown, and part of the time, in milliseconds.
        public int X, Y, W, H, From, To;
        /// A second part, on the right of the first one, for two screens; and what is written above each.
        public int X2, W2;
        public string Left, Right;
    }

    public static class Maker {
        public static IEnumerable<Bitmap> Frames(Scene[] scenes, int wide, int high, int band, double rate) {
            double now = 0;
            foreach (var s in scenes) using (var reel = new Reel(s.Path)) {
                var pin = GCHandle.Alloc(reel.Pixels, GCHandleType.Pinned);
                try {
                    using (var source = new Bitmap(reel.W, reel.H, reel.W * 4, PixelFormat.Format32bppRgb, pin.AddrOfPinnedObject()))
                    using (var label = Caption(s, wide, band))
                        for (; now < s.To - s.From; now += 1000 / rate) {
                            reel.At(s.From + (int)now);
                            var b = new Bitmap(wide, high + band, PixelFormat.Format32bppRgb);
                            using (var g = Graphics.FromImage(b)) {
                                g.Clear(Color.FromArgb(0x20, 0x24, 0x2b));
                                g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                                g.PixelOffsetMode = PixelOffsetMode.HighQuality;
                                int gap = s.W2 > 0 ? wide / 80 : 0;
                                double k = Math.Min((double)(wide - 3 * gap) / (s.W + s.W2), (double)high / s.H);
                                int w = (int)Math.Round(s.W * k), h = (int)Math.Round(s.H * k), w2 = (int)Math.Round(s.W2 * k);
                                int left = (wide - w - w2 - gap) / 2, top = (high - h) / 2;
                                g.DrawImage(source, new Rectangle(left, top, w, h), s.X, s.Y, s.W, s.H, GraphicsUnit.Pixel);
                                if (w2 > 0) {
                                    g.DrawImage(source, new Rectangle(left + w + gap, top, w2, h), s.X2, s.Y, s.W2, s.H, GraphicsUnit.Pixel);
                                    g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
                                    using (var font = new Font("Segoe UI Semibold", band * 0.36f, GraphicsUnit.Pixel)) {
                                        g.DrawString(s.Left, font, Brushes.White, left, top - band * 0.75f);
                                        g.DrawString(s.Right, font, Brushes.White, left + w + gap, top - band * 0.75f);
                                    }
                                }
                                g.DrawImageUnscaled(label, 0, high);
                            }
                            yield return b;
                        }
                    now -= s.To - s.From;
                } finally { pin.Free(); }
            }
        }

        /// One picture of a scene, without a caption.
        public static void Still(string path, Scene s, int at, int wide, int high) {
            s.Text = ""; s.Keys = ""; s.From = at; s.To = at + 1;
            foreach (var b in Frames(new[] { s }, wide, high, 52, 1)) {
                using (var part = b.Clone(new Rectangle(0, 0, wide, high), PixelFormat.Format24bppRgb)) part.Save(path, ImageFormat.Png);
                b.Dispose();
            }
        }

        static Bitmap Caption(Scene s, int wide, int band) {
            var b = new Bitmap(wide, band, PixelFormat.Format32bppRgb);
            using (var g = Graphics.FromImage(b))
            using (var font = new Font("Segoe UI Semibold", band * 0.40f, GraphicsUnit.Pixel))
            using (var small = new Font("Segoe UI Semibold", band * 0.31f, GraphicsUnit.Pixel)) {
                g.Clear(Color.FromArgb(0x16, 0x1a, 0x20));
                g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
                g.SmoothingMode = SmoothingMode.AntiAlias;
                float x = band * 0.45f;
                var size = g.MeasureString(s.Text, font);
                g.DrawString(s.Text, font, Brushes.White, x, (band - size.Height) / 2);
                if (!string.IsNullOrEmpty(s.Keys)) {
                    var k = g.MeasureString(s.Keys, small);
                    float left = wide - k.Width - band * 0.75f, top = (band - k.Height) / 2 - 3;
                    using (var fill = new SolidBrush(Color.FromArgb(0x2f, 0x6f, 0x7e))) g.FillRectangle(fill, left, top, k.Width + 14, k.Height + 6);
                    g.DrawString(s.Keys, small, Brushes.White, left + 7, top + 3);
                }
            }
            return b;
        }

        static int[] Read(Bitmap b) {
            var d = b.LockBits(new Rectangle(0, 0, b.Width, b.Height), ImageLockMode.ReadOnly, PixelFormat.Format32bppRgb);
            var p = new int[b.Width * b.Height];
            Marshal.Copy(d.Scan0, p, 0, p.Length);
            b.UnlockBits(d);
            return p;
        }

        // ---- GIF: one palette for all, and in each picture only the rectangle that changed, transparent where it did not.

        static int Key(int c) { return (c >> 19 & 31) << 10 | (c >> 11 & 31) << 5 | (c >> 3 & 31); }

        static int[] Palette(long[] count, int size) {
            var boxes = new List<List<int>> { new List<int>() };
            for (int i = 0; i < count.Length; i++) if (count[i] > 0) boxes[0].Add(i);
            Func<int, int, int> part = (k, a) => k >> (10 - 5 * a) & 31;
            while (boxes.Count < size) {
                int best = -1, axis = 0; double most = 0;
                for (int i = 0; i < boxes.Count; i++) for (int a = 0; a < 3; a++) {
                    double n = 0, sum = 0, sq = 0;
                    foreach (int k in boxes[i]) { double v = part(k, a), c = Math.Pow(count[k], 0.6); n += c; sum += c * v; sq += c * v * v; }
                    double spread = n == 0 ? 0 : sq - sum * sum / n;
                    if (spread > most) { most = spread; best = i; axis = a; }
                }
                if (best < 0) break;
                double total = 0, half = 0;
                foreach (int k in boxes[best]) { double c = Math.Pow(count[k], 0.6); total += c; half += c * part(k, axis); }
                double middle = half / total;
                var up = boxes[best].FindAll(k => part(k, axis) > middle);
                boxes[best].RemoveAll(k => part(k, axis) > middle);
                boxes.Add(up);
            }
            var colors = new int[boxes.Count];
            for (int i = 0; i < boxes.Count; i++) {
                double n = 0, r = 0, g = 0, b = 0;
                foreach (int k in boxes[i]) { n += count[k]; r += count[k] * (double)part(k, 0); g += count[k] * (double)part(k, 1); b += count[k] * (double)part(k, 2); }
                Func<double, int> wideBack = v => Math.Min(255, (int)Math.Round(v / Math.Max(n, 1) * 255 / 31));
                colors[i] = wideBack(r) << 16 | wideBack(g) << 8 | wideBack(b);
            }
            return colors;
        }

        public static void Gif(string path, Scene[] scenes, int wide, int high, int band, double rate) {
            var count = new long[1 << 15];
            var exact = new Dictionary<int, long>();
            int seen = 0;
            foreach (var b in Frames(scenes, wide, high, band, rate)) {
                if (seen++ % 6 == 0) foreach (int c in Read(b)) { count[Key(c)]++; long n; exact.TryGetValue(c & 0xffffff, out n); exact[c & 0xffffff] = n + 1; }
                b.Dispose();
            }
            // The flat colors of the interface stay exact; the others share what is left.
            var top = new List<KeyValuePair<int, long>>(exact); top.Sort((a, b) => b.Value.CompareTo(a.Value));
            var palette = new List<int>();
            for (int i = 0; i < Math.Min(48, top.Count); i++) palette.Add(top[i].Key);
            palette.AddRange(Palette(count, 255 - palette.Count));
            while (palette.Count < 256) palette.Add(0);
            var near = new Dictionary<int, byte>();
            Func<int, byte> find = c => {
                c &= 0xffffff; byte at;
                if (near.TryGetValue(c, out at)) return at;
                int best = int.MaxValue;
                for (int i = 0; i < 255; i++) {
                    int r = (palette[i] >> 16) - (c >> 16), g = (palette[i] >> 8 & 255) - (c >> 8 & 255), b = (palette[i] & 255) - (c & 255);
                    int d = 3 * r * r + 5 * g * g + 2 * b * b;
                    if (d < best) { best = d; at = (byte)i; }
                }
                near[c] = at; return at;
            };
            int all = high + band, delay = (int)Math.Round(100 / rate);
            using (var o = new BinaryWriter(File.Create(path))) {
                o.Write("GIF89a".ToCharArray()); o.Write((ushort)wide); o.Write((ushort)all); o.Write(new byte[] { 0xf7, 0, 0 });
                foreach (int c in palette) { o.Write((byte)(c >> 16)); o.Write((byte)(c >> 8)); o.Write((byte)c); }
                o.Write(new byte[] { 0x21, 0xff, 11 }); o.Write("NETSCAPE2.0".ToCharArray()); o.Write(new byte[] { 3, 1, 0, 0, 0 });
                byte[] shown = null, hold = null; int hl = 0, ht = 0, hw = 0, hh = 0, wait = 0;
                Action put = () => {
                    if (hold == null) return;
                    o.Write(new byte[] { 0x21, 0xf9, 4, 5 }); o.Write((ushort)wait); o.Write((byte)255); o.Write((byte)0);
                    o.Write((byte)0x2c); o.Write((ushort)hl); o.Write((ushort)ht); o.Write((ushort)hw); o.Write((ushort)hh); o.Write((byte)0);
                    Lzw(o, hold);
                };
                foreach (var b in Frames(scenes, wide, high, band, rate)) {
                    var px = Read(b); b.Dispose();
                    var now = new byte[px.Length];
                    for (int i = 0; i < px.Length; i++) now[i] = find(px[i]);
                    int l = wide, t = all, r = -1, u = -1;
                    for (int y = 0, i = 0; y < all; y++) for (int x = 0; x < wide; x++, i++)
                        if (shown == null || shown[i] != now[i]) { if (x < l) l = x; if (x > r) r = x; if (y < t) t = y; u = y; }
                    if (r < 0) { wait += delay; continue; }
                    put();
                    hl = l; ht = t; hw = r - l + 1; hh = u - t + 1; wait = delay; hold = new byte[hw * hh];
                    for (int y = 0; y < hh; y++) for (int x = 0; x < hw; x++) {
                        int i = (t + y) * wide + l + x;
                        hold[y * hw + x] = shown != null && shown[i] == now[i] ? (byte)255 : now[i];
                    }
                    shown = now;
                }
                wait += 120; put(); o.Write((byte)0x3b);
            }
        }

        static void Lzw(BinaryWriter o, byte[] data) {
            o.Write((byte)8);
            var block = new byte[255]; int used = 0, acc = 0, bits = 0, size = 9, next = 258;
            Action<int> emit = code => {
                acc |= code << bits; bits += size;
                while (bits >= 8) { block[used++] = (byte)acc; acc >>= 8; bits -= 8; if (used == 255) { o.Write((byte)255); o.Write(block); used = 0; } }
            };
            var table = new Dictionary<int, int>();
            emit(256);
            int prefix = data[0];
            for (int i = 1; i < data.Length; i++) {
                int key = prefix << 8 | data[i], code;
                if (table.TryGetValue(key, out code)) { prefix = code; continue; }
                emit(prefix);
                if (next < 4096) { table[key] = next++; if (next - 1 == 1 << size && size < 12) size++; }
                else { emit(256); table.Clear(); size = 9; next = 258; }
                prefix = data[i];
            }
            emit(prefix); emit(257);
            if (bits > 0) { block[used++] = (byte)acc; }
            if (used > 0) { o.Write((byte)used); o.Write(block, 0, used); }
            o.Write((byte)0);
        }

        // ---- MP4, with the encoder of Windows (Media Foundation).

        public static void Mp4(string path, Scene[] scenes, int wide, int high, int band, int rate, int bitsPerSecond) {
            Mp4(path, Frames(scenes, wide, high, band, rate), wide, high + band, rate, bitsPerSecond);
        }

        public static void Mp4(string path, IEnumerable<Bitmap> frames, int wide, int all, int rate, int bitsPerSecond) {
            Mf.Check(Mf.MFStartup(0x20070, 0));
            IMFSinkWriter w; Mf.Check(Mf.MFCreateSinkWriterFromURL(path, IntPtr.Zero, IntPtr.Zero, out w));
            IMFMediaType to = Mf.Video("34363248-0000-0010-8000-00AA00389B71", wide, all, rate), from = Mf.Video("00000016-0000-0010-8000-00AA00389B71", wide, all, rate);
            to.SetUINT32(new Guid("20332624-fb0d-4d9e-bd0d-cbf6786c102e"), bitsPerSecond);
            to.SetUINT32(new Guid("ad76a80b-2d5c-4e0b-b375-64e520137036"), 100);
            int stream; w.AddStream(to, out stream);
            from.SetUINT32(new Guid("644b4e48-1e02-4516-b0eb-c01ca9d49ac6"), wide * 4);
            w.SetInputMediaType(stream, from, IntPtr.Zero);
            w.BeginWriting();
            long n = 0;
            foreach (var b in frames) {
                var px = Read(b); b.Dispose();
                IMFMediaBuffer m; Mf.Check(Mf.MFCreateMemoryBuffer(px.Length * 4, out m));
                IntPtr p; int max, len; m.Lock(out p, out max, out len); Marshal.Copy(px, 0, p, px.Length); m.Unlock(); m.SetCurrentLength(px.Length * 4);
                IMFSample s; Mf.Check(Mf.MFCreateSample(out s));
                s.AddBuffer(m); s.SetSampleTime(n * 10000000 / rate); s.SetSampleDuration(10000000 / rate); n++;
                w.WriteSample(stream, s);
                Marshal.ReleaseComObject(s); Marshal.ReleaseComObject(m);
            }
            w.DoFinalize(); Marshal.ReleaseComObject(w); Mf.MFShutdown();
        }
    }

    static class Mf {
        [DllImport("mfplat")] public static extern int MFStartup(int version, int flags);
        [DllImport("mfplat")] public static extern int MFShutdown();
        [DllImport("mfplat")] public static extern int MFCreateMediaType(out IMFMediaType t);
        [DllImport("mfplat")] public static extern int MFCreateSample(out IMFSample s);
        [DllImport("mfplat")] public static extern int MFCreateMemoryBuffer(int size, out IMFMediaBuffer b);
        [DllImport("mfreadwrite", CharSet = CharSet.Unicode)] public static extern int MFCreateSinkWriterFromURL(string url, IntPtr stream, IntPtr options, out IMFSinkWriter w);
        public static void Check(int hr) { Marshal.ThrowExceptionForHR(hr); }
        public static IMFMediaType Video(string kind, int w, int h, int rate) {
            IMFMediaType t; Check(MFCreateMediaType(out t));
            t.SetGUID(new Guid("48eba18e-f8c9-4687-bf11-0a74c9f96a8f"), new Guid("73646976-0000-0010-8000-00AA00389B71"));
            t.SetGUID(new Guid("f7e34c9a-42e8-4714-b74b-cb29d72c35e5"), new Guid(kind));
            t.SetUINT64(new Guid("1652c33d-d6b2-4012-b834-72030849a37d"), (long)w << 32 | (uint)h);
            t.SetUINT64(new Guid("c459a2e8-3d2c-4e44-b132-fee5156c7bb0"), (long)rate << 32 | 1);
            t.SetUINT64(new Guid("c6376a1e-8d0a-4027-be45-6d9a0ad39bb6"), 1L << 32 | 1);
            t.SetUINT32(new Guid("e2724bb8-e676-4806-b4b2-a8d6efb44ccd"), 2);
            return t;
        }
    }

    [ComImport, Guid("44ae0fa8-ea31-4109-8d2e-4cae4997c555"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMFMediaType {
        void a1(); void a2(); void a3(); void a4(); void a5(); void a6(); void a7(); void a8(); void a9(); void a10(); void a11(); void a12(); void a13(); void a14(); void a15(); void a16(); void a17();
        void a18();
        void SetUINT32([MarshalAs(UnmanagedType.LPStruct)] Guid key, int v);
        void SetUINT64([MarshalAs(UnmanagedType.LPStruct)] Guid key, long v);
        void SetDouble([MarshalAs(UnmanagedType.LPStruct)] Guid key, double v);
        void SetGUID([MarshalAs(UnmanagedType.LPStruct)] Guid key, [MarshalAs(UnmanagedType.LPStruct)] Guid v);
    }
    [ComImport, Guid("c40a00f2-b93a-4d80-ae8c-5a1c634f58e4"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMFSample {
        void a1(); void a2(); void a3(); void a4(); void a5(); void a6(); void a7(); void a8(); void a9(); void a10(); void a11(); void a12(); void a13(); void a14(); void a15(); void a16(); void a17();
        void a18(); void a19(); void a20(); void a21(); void a22(); void a23(); void a24(); void a25(); void a26(); void a27(); void a28(); void a29(); void a30();
        void GetSampleFlags(out int f); void SetSampleFlags(int f); void GetSampleTime(out long t); void SetSampleTime(long t); void GetSampleDuration(out long d); void SetSampleDuration(long d);
        void GetBufferCount(out int n); void GetBufferByIndex(int i, out IMFMediaBuffer b); void ConvertToContiguousBuffer(out IMFMediaBuffer b); void AddBuffer(IMFMediaBuffer b);
    }
    [ComImport, Guid("045FA593-8799-42b8-BC8D-8968C6453507"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMFMediaBuffer { void Lock(out IntPtr p, out int max, out int len); void Unlock(); void GetCurrentLength(out int n); void SetCurrentLength(int n); void GetMaxLength(out int n); }
    [ComImport, Guid("3137f1cd-fe5e-4805-a5d8-fb477448cb3d"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMFSinkWriter {
        void AddStream(IMFMediaType t, out int stream); void SetInputMediaType(int stream, IMFMediaType t, IntPtr p); void BeginWriting(); void WriteSample(int stream, IMFSample s);
        void SendStreamTick(int stream, long t); void PlaceMarker(int stream, IntPtr c); void NotifyEndOfSegment(int stream); void Flush(int stream); void DoFinalize();
    }
}
