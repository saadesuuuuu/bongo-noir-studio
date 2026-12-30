param(
    [string]$BongoDir = "C:\Users\assak\Downloads\Compressed\Bongo",
    [string]$SrcChar = "C:\Users\assak\.gemini\antigravity\brain\5843f7d3-8195-4d55-ad9c-ba56147ab886\.user_uploaded\media_1798648754693_5f8e5116.jpg"
)
$ErrorActionPreference = "Stop"

$outDir = Join-Path $BongoDir "img\characters\purple_cat"
$pawOutDir = Join-Path $outDir "paws"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
New-Item -ItemType Directory -Force -Path $pawOutDir | Out-Null

Add-Type -TypeDefinition @"
using System;
using System.IO;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;

public static class PurpleCatBuilder {
    static byte Clamp(double v) {
        if (v < 0) return 0; if (v > 255) return 255;
        return (byte)Math.Round(v);
    }
    static double Clamp01(double v) { return v < 0 ? 0 : (v > 1 ? 1 : v); }
    static double Smoothstep(double e0, double e1, double x) {
        double t = Clamp01((x - e0) / (e1 - e0));
        return t * t * (3.0 - 2.0 * t);
    }
    static bool IsNearWhite(byte[] buf, int stride, int x, int y, int thresh) {
        int i = y * stride + x * 4;
        byte b = buf[i], g = buf[i + 1], r = buf[i + 2];
        int maxC = Math.Max(r, Math.Max(g, b));
        int minC = Math.Min(r, Math.Min(g, b));
        return (r >= thresh && g >= thresh && b >= thresh && (maxC - minC) <= 24);
    }

    static void FloodFillRemoveWhite(byte[] buf, int w, int h, int stride, bool[] visited, int startX, int startY, int thresh) {
        if (startX < 0 || startX >= w || startY < 0 || startY >= h) return;
        int sIdx = startY * w + startX;
        if (visited[sIdx]) return;
        if (!IsNearWhite(buf, stride, startX, startY, thresh)) return;

        Queue<int> q = new Queue<int>(16384);
        visited[sIdx] = true;
        q.Enqueue(sIdx);
        while (q.Count > 0) {
            int cur = q.Dequeue();
            int cx = cur % w;
            int cy = cur / w;
            buf[cy * stride + cx * 4 + 3] = 0;

            if (cx > 0) {
                int n = cur - 1;
                if (!visited[n] && IsNearWhite(buf, stride, cx - 1, cy, thresh)) { visited[n] = true; q.Enqueue(n); }
            }
            if (cx + 1 < w) {
                int n = cur + 1;
                if (!visited[n] && IsNearWhite(buf, stride, cx + 1, cy, thresh)) { visited[n] = true; q.Enqueue(n); }
            }
            if (cy > 0) {
                int n = cur - w;
                if (!visited[n] && IsNearWhite(buf, stride, cx, cy - 1, thresh)) { visited[n] = true; q.Enqueue(n); }
            }
            if (cy + 1 < h) {
                int n = cur + w;
                if (!visited[n] && IsNearWhite(buf, stride, cx, cy + 1, thresh)) { visited[n] = true; q.Enqueue(n); }
            }
        }
    }

    public static void BuildHeadCutout(string srcPath, string dstPath) {
        using (Bitmap raw = new Bitmap(srcPath)) {
            int w = raw.Width, h = raw.Height;
            using (Bitmap bmp = new Bitmap(w, h, PixelFormat.Format32bppArgb)) {
                bmp.SetResolution(96, 96);
                using (Graphics g = Graphics.FromImage(bmp)) {
                    g.DrawImage(raw, new Rectangle(0, 0, w, h));
                }

                BitmapData d = bmp.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadWrite, PixelFormat.Format32bppArgb);
                int stride = Math.Abs(d.Stride);
                byte[] buf = new byte[stride * h];
                Marshal.Copy(d.Scan0, buf, 0, buf.Length);

                bool[] visited = new bool[w * h];
                int thresh = 232;

                // 1. Flood fill from top, left, right borders (NOT bottom, so white body stays 100% opaque!)
                for (int x = 0; x < w; x++) FloodFillRemoveWhite(buf, w, h, stride, visited, x, 0, thresh);
                for (int y = 0; y < h; y++) {
                    FloodFillRemoveWhite(buf, w, h, stride, visited, 0, y, thresh);
                    FloodFillRemoveWhite(buf, w, h, stride, visited, w - 1, y, thresh);
                }

                // 2. Remove enclosed white gap INSIDE the black-and-cyan halo ring!
                // Halo loop center is around (x=0.68*w, y=0.14*h) and right side gap around (x=0.90*w, y=0.28*h)
                FloodFillRemoveWhite(buf, w, h, stride, visited, (int)(w * 0.68), (int)(h * 0.14), thresh);
                FloodFillRemoveWhite(buf, w, h, stride, visited, (int)(w * 0.56), (int)(h * 0.17), thresh);
                FloodFillRemoveWhite(buf, w, h, stride, visited, (int)(w * 0.89), (int)(h * 0.25), thresh);
                FloodFillRemoveWhite(buf, w, h, stride, visited, (int)(w * 0.91), (int)(h * 0.34), thresh);

                // 3. Softly feather & de-fringe pixels adjacent to transparent background (removes JPEG white fringe!)
                byte[] alphaOrig = new byte[w * h];
                for (int y = 0; y < h; y++) {
                    int row = y * stride;
                    int ar = y * w;
                    for (int x = 0; x < w; x++) alphaOrig[ar + x] = buf[row + x * 4 + 3];
                }

                for (int y = 1; y < h - 1; y++) {
                    int row = y * stride;
                    for (int x = 1; x < w - 1; x++) {
                        int i = row + x * 4;
                        if (alphaOrig[y * w + x] == 0) continue;

                        // Count transparent neighbors in 3x3 and 5x5 radius
                        int tr3 = 0;
                        for (int dy = -1; dy <= 1; dy++)
                            for (int dx = -1; dx <= 1; dx++)
                                if (alphaOrig[(y + dy) * w + (x + dx)] == 0) tr3++;

                        if (tr3 > 0) {
                            byte b = buf[i], g = buf[i + 1], r = buf[i + 2];
                            int lum = (int)(0.299 * r + 0.587 * g + 0.114 * b);
                            int sat = Math.Max(r, Math.Max(g, b)) - Math.Min(r, Math.Min(g, b));
                            if (lum > 180 && sat < 35) {
                                // White JPEG fringe right on silhouette border -> make semi-transparent / clear!
                                double fade = 1.0 - Smoothstep(160.0, 232.0, lum);
                                buf[i + 3] = Clamp(fade * 220.0);
                                // Darken remaining edge tint toward dark plum lineart (#2D273A) so zero white halo on dark bg!
                                buf[i] = Clamp(b * 0.4 + 58 * 0.6);
                                buf[i + 1] = Clamp(g * 0.4 + 39 * 0.6);
                                buf[i + 2] = Clamp(r * 0.4 + 45 * 0.6);
                            } else {
                                // Crisp subtle anti-aliased edge smoothing
                                double aSoft = 1.0 - (tr3 / 9.0) * 0.25;
                                buf[i + 3] = Clamp(aSoft * 255.0);
                            }
                        }
                    }
                }

                Marshal.Copy(buf, 0, d.Scan0, buf.Length);
                bmp.UnlockBits(d);

                // Tightly crop transparent margins and save at crisp 2K height (~1100px tall is razor sharp at 2448x1416!)
                int minX = w, minY = h, maxX = 0, maxY = 0;
                BitmapData d2 = bmp.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
                byte[] scan = new byte[Math.Abs(d2.Stride) * h];
                Marshal.Copy(d2.Scan0, scan, 0, scan.Length);
                int st2 = Math.Abs(d2.Stride);
                bmp.UnlockBits(d2);

                for (int y = 0; y < h; y++) {
                    for (int x = 0; x < w; x++) {
                        if (scan[y * st2 + x * 4 + 3] > 8) {
                            if (x < minX) minX = x;
                            if (y < minY) minY = y;
                            if (x > maxX) maxX = x;
                            if (y > maxY) maxY = y;
                        }
                    }
                }
                int cw = maxX - minX + 1;
                int ch = maxY - minY + 1;
                // Keep FULL native resolution (up to 1400px tall for 2K perfection)
                int outH = Math.Min(ch, 1300);
                int outW = (int)Math.Round(cw * (outH / (double)ch));
                using (Bitmap finalBmp = new Bitmap(outW, outH, PixelFormat.Format32bppArgb)) {
                    finalBmp.SetResolution(96, 96);
                    using (Graphics g = Graphics.FromImage(finalBmp)) {
                        g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                        g.SmoothingMode = SmoothingMode.HighQuality;
                        g.Clear(Color.Transparent);
                        g.DrawImage(bmp, new Rectangle(0, 0, outW, outH), new Rectangle(minX, minY, cw, ch), GraphicsUnit.Pixel);
                    }
                    finalBmp.Save(dstPath, ImageFormat.Png);
                }
            }
        }
    }

    // Extracts ONLY the clean white studio desk + peripherals below the diagonal desk line from existing 2K bg.png!
    public static void BuildDeskOverlay(string bgPath, string dstPath) {
        using (Bitmap src = new Bitmap(bgPath)) {
            int w = src.Width, h = src.Height;
            using (Bitmap dst = new Bitmap(w, h, PixelFormat.Format32bppArgb)) {
                dst.SetResolution(96, 96);
                using (Graphics g = Graphics.FromImage(dst)) {
                    g.DrawImage(src, new Rectangle(0, 0, w, h));
                }
                BitmapData d = dst.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadWrite, PixelFormat.Format32bppArgb);
                int stride = Math.Abs(d.Stride);
                byte[] buf = new byte[stride * h];
                Marshal.Copy(d.Scan0, buf, 0, buf.Length);

                double invScale = 612.0 / w;
                for (int y = 0; y < h; y++) {
                    double y1 = (y + 0.5) * invScale;
                    int row = y * stride;
                    for (int x = 0; x < w; x++) {
                        double x1 = (x + 0.5) * invScale;
                        double yDesk = 154.0 + 0.1775 * x1;
                        double dist = y1 - yDesk;
                        if (dist < -3.8) {
                            buf[row + x * 4 + 3] = 0;
                        } else if (dist < -1.0) {
                            // Crisp anti-aliased top border of the desk!
                            double t = Smoothstep(-3.8, -1.0, dist);
                            int i = row + x * 4;
                            buf[i] = 16; buf[i + 1] = 11; buf[i + 2] = 10;
                            buf[i + 3] = Clamp(t * 255.0);
                        }
                    }
                }
                Marshal.Copy(buf, 0, d.Scan0, buf.Length);
                dst.UnlockBits(d);
                dst.Save(dstPath, ImageFormat.Png);
            }
        }
    }

    // Recolors existing 2K black cat paws back to clean white fur + dark plum outline (#2D273A) to match Purple Halo Cat!
    public static void BuildMatchingPaw(string origPawPath, string dstPath) {
        using (Bitmap src = new Bitmap(origPawPath)) {
            int w = src.Width * 4, h = src.Height * 4;
            using (Bitmap up = new Bitmap(w, h, PixelFormat.Format32bppArgb)) {
                up.SetResolution(96, 96);
                using (Graphics g = Graphics.FromImage(up)) {
                    g.InterpolationMode = InterpolationMode.HighQualityBicubic;
                    g.SmoothingMode = SmoothingMode.HighQuality;
                    g.Clear(Color.Transparent);
                    g.DrawImage(src, new Rectangle(0, 0, w, h), new Rectangle(0, 0, src.Width, src.Height), GraphicsUnit.Pixel);
                }
                BitmapData d = up.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadWrite, PixelFormat.Format32bppArgb);
                int stride = Math.Abs(d.Stride);
                byte[] buf = new byte[stride * h];
                Marshal.Copy(d.Scan0, buf, 0, buf.Length);

                for (int y = 0; y < h; y++) {
                    int row = y * stride;
                    for (int x = 0; x < w; x++) {
                        int i = row + x * 4;
                        byte a = buf[i + 3];
                        if (a == 0) continue;
                        double an = a / 255.0;
                        buf[i + 3] = Clamp(Smoothstep(0.25, 0.72, an) * 255.0);

                        byte b = buf[i], g = buf[i + 1], r = buf[i + 2];
                        int sat = Math.Max(r, Math.Max(g, b)) - Math.Min(r, Math.Min(g, b));
                        double lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255.0;
                        if (sat > 24) continue; // Keep pink toe beans, taiko red/blue, catch yellow!

                        // Map original black stroke -> dark plum (#2D273A), white fur -> clean white (#FFFFFF)
                        double t = Smoothstep(0.22, 0.72, lum);
                        buf[i] = Clamp(58 + (255 - 58) * t);
                        buf[i + 1] = Clamp(39 + (255 - 39) * t);
                        buf[i + 2] = Clamp(45 + (255 - 45) * t);
                    }
                }
                Marshal.Copy(buf, 0, d.Scan0, buf.Length);
                up.UnlockBits(d);
                up.Save(dstPath, ImageFormat.Png);
            }
        }
    }
}
"@ -ReferencedAssemblies System.Drawing

Write-Host "1. Building clean 2K transparent cutout of Purple Halo Cat..."
[PurpleCatBuilder]::BuildHeadCutout($SrcChar, (Join-Path $outDir "head.png"))

Write-Host "2. Building 6 clean 2K desk-only overlays..."
[PurpleCatBuilder]::BuildDeskOverlay((Join-Path $BongoDir "img\osu\mousebg.png"), (Join-Path $outDir "desk_mouse.png"))
[PurpleCatBuilder]::BuildDeskOverlay((Join-Path $BongoDir "img\osu\tabletbg.png"), (Join-Path $outDir "desk_tablet.png"))
[PurpleCatBuilder]::BuildDeskOverlay((Join-Path $BongoDir "img\taiko\bg.png"), (Join-Path $outDir "desk_taiko.png"))
[PurpleCatBuilder]::BuildDeskOverlay((Join-Path $BongoDir "img\catch\bg.png"), (Join-Path $outDir "desk_catch.png"))
[PurpleCatBuilder]::BuildDeskOverlay((Join-Path $BongoDir "img\mania\4K\bg.png"), (Join-Path $outDir "desk_mania4k.png"))
[PurpleCatBuilder]::BuildDeskOverlay((Join-Path $BongoDir "img\mania\7K\bg.png"), (Join-Path $outDir "desk_mania7k.png"))

Write-Host "3. Building matching white-fur + plum-outline 2K paw sprites..."
$pawRelList = @(
    "osu\up.png", "osu\left.png", "osu\right.png", "osu\wave.png",
    "taiko\leftup.png", "taiko\leftrim.png", "taiko\leftcentre.png",
    "taiko\rightup.png", "taiko\rightrim.png", "taiko\rightcentre.png",
    "catch\mid.png", "catch\left.png", "catch\right.png", "catch\dash.png", "catch\up.png",
    "mania\leftup.png", "mania\rightup.png",
    "mania\left0.png", "mania\left1.png", "mania\left2.png",
    "mania\right0.png", "mania\right1.png", "mania\right2.png"
)
foreach ($rel in $pawRelList) {
    $src = Join-Path $BongoDir "img_original_backup\$rel"
    $dst = Join-Path $pawOutDir ($rel -replace '\\','_')
    [PurpleCatBuilder]::BuildMatchingPaw($src, $dst)
}

Write-Host "Done building Purple Halo Cat 2K pack!"
