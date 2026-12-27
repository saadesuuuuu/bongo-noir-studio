param(
    [string]$BongoDir = "C:\Users\assak\Downloads\Compressed\Bongo",
    [int]$Scale = 4 # 4x => 2448x1416 (2K QHD class, zero aspect distortion from 612x354)
)
$ErrorActionPreference = "Stop"

$imgDir = Join-Path $BongoDir "img"
$backupDir = Join-Path $BongoDir "img_original_backup"

Add-Type -TypeDefinition @"
using System;
using System.IO;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;

public static class Bongo2KClean {
    static byte Clamp(double v) {
        if (v < 0) return 0;
        if (v > 255) return 255;
        return (byte)Math.Round(v);
    }

    static double Clamp01(double v) {
        if (v < 0) return 0;
        if (v > 1) return 1;
        return v;
    }

    static double Smoothstep(double edge0, double edge1, double x) {
        double t = Clamp01((x - edge0) / (edge1 - edge0));
        return t * t * (3.0 - 2.0 * t);
    }

    static void LerpRgb(double t, double r0, double g0, double b0, double r1, double g1, double b1, out byte r, out byte g, out byte b) {
        t = Clamp01(t);
        r = Clamp(r0 + (r1 - r0) * t);
        g = Clamp(g0 + (g1 - g0) * t);
        b = Clamp(b0 + (b1 - b0) * t);
    }

    // Dilates opaque RGB into neighboring transparent pixels before bicubic upscaling
    // so zero white/black cut halos ever bleed onto silhouette edges!
    static void DilateTransparentRgb(byte[] buf, int w, int h, int stride, int passes) {
        byte[] tmp = new byte[buf.Length];
        for (int p = 0; p < passes; p++) {
            Buffer.BlockCopy(buf, 0, tmp, 0, buf.Length);
            for (int y = 0; y < h; y++) {
                int row = y * stride;
                for (int x = 0; x < w; x++) {
                    int idx = row + x * 4;
                    if (tmp[idx + 3] > 20) continue;

                    double sr = 0, sg = 0, sb = 0;
                    int cnt = 0;
                    for (int dy = -1; dy <= 1; dy++) {
                        int ny = y + dy;
                        if (ny < 0 || ny >= h) continue;
                        int nrow = ny * stride;
                        for (int dx = -1; dx <= 1; dx++) {
                            int nx = x + dx;
                            if (nx < 0 || nx >= w) continue;
                            int nidx = nrow + nx * 4;
                            if (tmp[nidx + 3] > 20) {
                                sb += tmp[nidx];
                                sg += tmp[nidx + 1];
                                sr += tmp[nidx + 2];
                                cnt++;
                            }
                        }
                    }
                    if (cnt > 0) {
                        buf[idx] = Clamp(sb / cnt);
                        buf[idx + 1] = Clamp(sg / cnt);
                        buf[idx + 2] = Clamp(sr / cnt);
                    }
                }
            }
        }
    }

    // Gentle 2-pass separable Gaussian blur strictly on alpha channel at 4x scale
    // to eliminate stair-stepping / cut-mark jaggies from the 1x source!
    static void SmoothAlpha(byte[] buf, int w, int h, int stride, int radius) {
        byte[] aIn = new byte[w * h];
        byte[] aTmp = new byte[w * h];
        byte[] aOut = new byte[w * h];

        for (int y = 0; y < h; y++) {
            int row = y * stride;
            int ar = y * w;
            for (int x = 0; x < w; x++) aIn[ar + x] = buf[row + x * 4 + 3];
        }

        // Box-blur twice approximates a very smooth Gaussian curve (removes 1x stair-steps)
        for (int pass = 0; pass < 2; pass++) {
            // Horizontal
            for (int y = 0; y < h; y++) {
                int ar = y * w;
                for (int x = 0; x < w; x++) {
                    int sum = 0, cnt = 0;
                    for (int k = -radius; k <= radius; k++) {
                        int nx = x + k;
                        if (nx >= 0 && nx < w) { sum += aIn[ar + nx]; cnt++; }
                    }
                    aTmp[ar + x] = (byte)(sum / cnt);
                }
            }
            // Vertical
            for (int y = 0; y < h; y++) {
                int ar = y * w;
                for (int x = 0; x < w; x++) {
                    int sum = 0, cnt = 0;
                    for (int k = -radius; k <= radius; k++) {
                        int ny = y + k;
                        if (ny >= 0 && ny < h) { sum += aTmp[ny * w + x]; cnt++; }
                    }
                    aOut[ar + x] = (byte)(sum / cnt);
                }
            }
            Buffer.BlockCopy(aOut, 0, aIn, 0, aOut.Length);
        }

        // Re-center transition cleanly (gentle feather, NEVER harsh binary snap!)
        for (int y = 0; y < h; y++) {
            int row = y * stride;
            int ar = y * w;
            for (int x = 0; x < w; x++) {
                double an = aOut[ar + x] / 255.0;
                double cleanA = Smoothstep(0.28, 0.72, an);
                buf[row + x * 4 + 3] = Clamp(cleanA * 255.0);
            }
        }
    }

    // Gentle luminance smoothing inside monochrome areas (cat fur/outline) at 4x scale
    static void SmoothLumBand(byte[] buf, int w, int h, int stride, int radius) {
        byte[] lSrc = new byte[w * h];
        byte[] lTmp = new byte[w * h];
        byte[] lOut = new byte[w * h];
        for (int y = 0; y < h; y++) {
            int row = y * stride;
            int ar = y * w;
            for (int x = 0; x < w; x++) {
                int i = row + x * 4;
                lSrc[ar + x] = Clamp(0.299 * buf[i + 2] + 0.587 * buf[i + 1] + 0.114 * buf[i]);
            }
        }
        for (int y = 0; y < h; y++) {
            int ar = y * w;
            for (int x = 0; x < w; x++) {
                int sum = 0, cnt = 0;
                for (int k = -radius; k <= radius; k++) {
                    int nx = x + k;
                    if (nx >= 0 && nx < w) { sum += lSrc[ar + nx]; cnt++; }
                }
                lTmp[ar + x] = (byte)(sum / cnt);
            }
        }
        for (int y = 0; y < h; y++) {
            int ar = y * w;
            for (int x = 0; x < w; x++) {
                int sum = 0, cnt = 0;
                for (int k = -radius; k <= radius; k++) {
                    int ny = y + k;
                    if (ny >= 0 && ny < h) { sum += lTmp[ny * w + x]; cnt++; }
                }
                lOut[ar + x] = (byte)(sum / cnt);
            }
        }
        for (int y = 0; y < h; y++) {
            int row = y * stride;
            int ar = y * w;
            for (int x = 0; x < w; x++) {
                int i = row + x * 4;
                buf[i] = lOut[ar + x];
                buf[i + 1] = lOut[ar + x];
                buf[i + 2] = lOut[ar + x];
            }
        }
    }

    static Bitmap UpscaleBicubic(Bitmap src, int scale) {
        int nw = src.Width * scale;
        int nh = src.Height * scale;
        Bitmap up = new Bitmap(nw, nh, PixelFormat.Format32bppArgb);
        up.SetResolution(96, 96);
        using (Graphics g = Graphics.FromImage(up)) {
            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
            g.SmoothingMode = SmoothingMode.HighQuality;
            g.PixelOffsetMode = PixelOffsetMode.Half;
            g.CompositingMode = CompositingMode.SourceCopy;
            g.Clear(Color.Transparent);
            g.DrawImage(src, new Rectangle(0, 0, nw, nh), new Rectangle(0, 0, src.Width, src.Height), GraphicsUnit.Pixel);
        }
        return up;
    }

    public static void ProcessAll(string srcRoot, string dstRoot, int scale) {
        string[] files = Directory.GetFiles(srcRoot, "*.png", SearchOption.AllDirectories);
        foreach (string srcPath in files) {
            string rel = srcPath.Substring(srcRoot.Length).TrimStart('\\', '/');
            string relNorm = rel.Replace('\\', '/').ToLowerInvariant();
            string dstPath = Path.Combine(dstRoot, rel);
            Directory.CreateDirectory(Path.GetDirectoryName(dstPath));

            bool isBg = relNorm.EndsWith("bg.png");
            bool isManiaKey = (relNorm.StartsWith("mania/4k/") || relNorm.StartsWith("mania/7k/")) && !isBg;
            bool isDevice = relNorm == "osu/mouse.png" || relNorm == "osu/tablet.png";
            bool isSmoke = relNorm == "osu/smoke.png";
            bool isCatchPlate = relNorm == "catch/left.png" || relNorm == "catch/mid.png" || relNorm == "catch/right.png";

            using (Bitmap raw = new Bitmap(srcPath)) {
                int w1 = raw.Width;
                int h1 = raw.Height;

                // Step 1: Copy to clean 32bpp canvas & remove corner anchor pixels + dilate RGB outward
                using (Bitmap clean1x = new Bitmap(w1, h1, PixelFormat.Format32bppArgb)) {
                    clean1x.SetResolution(96, 96);
                    BitmapData sData = raw.LockBits(new Rectangle(0, 0, w1, h1), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
                    BitmapData cData = clean1x.LockBits(new Rectangle(0, 0, w1, h1), ImageLockMode.WriteOnly, PixelFormat.Format32bppArgb);
                    int stride1 = Math.Abs(sData.Stride);
                    byte[] b1 = new byte[stride1 * h1];
                    Marshal.Copy(sData.Scan0, b1, 0, b1.Length);
                    raw.UnlockBits(sData);

                    if (isBg) {
                        // Strip Photoshop corner export anchor pixels
                        for (int ax = 0; ax < w1; ax++) {
                            if (ax < 3 || ax >= w1 - 3) {
                                int i = ax * 4;
                                b1[i] = 0; b1[i+1] = 0; b1[i+2] = 0; b1[i+3] = 0;
                            }
                        }
                    }

                    // For monochrome/line-art sprites, clean white-matte halo before dilation
                    if (!isManiaKey) {
                        DilateTransparentRgb(b1, w1, h1, stride1, 3);
                    }

                    Marshal.Copy(b1, 0, cData.Scan0, b1.Length);
                    clean1x.UnlockBits(cData);

                    // Step 2: Upscale to 2K (4x => 2448x1416) BEFORE recoloring!
                    using (Bitmap up = UpscaleBicubic(clean1x, scale)) {
                        int w = up.Width;
                        int h = up.Height;
                        BitmapData d = up.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadWrite, PixelFormat.Format32bppArgb);
                        int stride = Math.Abs(d.Stride);
                        byte[] buf = new byte[stride * h];
                        Marshal.Copy(d.Scan0, buf, 0, buf.Length);

                        // Step 3: Smooth alpha silhouette to erase all 1x cut jaggies!
                        if (!isSmoke) {
                            SmoothAlpha(buf, w, h, stride, isManiaKey ? 2 : 2);
                        }

                        // Step 4: Smooth continuous floating-point recoloring at 2K resolution
                        if (!isManiaKey) {
                            // Build a smoothed grayscale copy ONLY for crisp cat outline/fur antialiasing
                            byte[] smoothBuf = null;
                            if (isBg || (!isDevice && !isSmoke && !isCatchPlate)) {
                                smoothBuf = new byte[buf.Length];
                                Buffer.BlockCopy(buf, 0, smoothBuf, 0, buf.Length);
                                SmoothLumBand(smoothBuf, w, h, stride, 2);
                            }

                            double invS = 1.0 / scale;
                            for (int y = 0; y < h; y++) {
                                double y1 = (y + 0.5) * invS;
                                int row = y * stride;
                                for (int x = 0; x < w; x++) {
                                    int idx = row + x * 4;
                                    byte a = buf[idx + 3];
                                    if (a == 0) continue;

                                    double x1 = (x + 0.5) * invS;
                                    byte b = buf[idx], g = buf[idx + 1], r = buf[idx + 2];
                                    byte maxC = Math.Max(r, Math.Max(g, b));
                                    byte minC = Math.Min(r, Math.Min(g, b));
                                    int sat = maxC - minC;
                                    double lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255.0;

                                    // Smooth luminance from 2K vector-like pass for crisp monochrome lines
                                    double sLum = lum;
                                    if (smoothBuf != null) {
                                        sLum = smoothBuf[idx] / 255.0;
                                    }

                                    if (isDevice) {
                                        // Pitch-black mouse & stylus pen with clean smooth silver rim highlight
                                        double hi = Smoothstep(0.58, 0.85, lum);
                                        byte nr, ng, nb;
                                        LerpRgb(hi, 6 + lum * 28, 6 + lum * 30, 9 + lum * 38, 195, 200, 214, out nr, out ng, out nb);
                                        buf[idx] = nb; buf[idx + 1] = ng; buf[idx + 2] = nr;
                                        continue;
                                    }

                                    if (isSmoke) {
                                        double t = Smoothstep(0.18, 0.82, lum);
                                        byte nr, ng, nb;
                                        LerpRgb(t, 205, 208, 224, 6, 6, 9, out nr, out ng, out nb);
                                        buf[idx] = nb; buf[idx + 1] = ng; buf[idx + 2] = nr;
                                        continue;
                                    }

                                    if (isBg) {
                                        double yDesk = 154.0 + 0.1775 * x1;
                                        double distDesk = y1 - yDesk;

                                        // Cat color above desk: pure pitch-black fur (#050507) + clean anti-aliased white outline (#F4F5FA)
                                        double lineT = Smoothstep(0.24, 0.72, sLum);
                                        byte catR, catG, catB;
                                        LerpRgb(lineT, 244, 245, 250, 5, 5, 7, out catR, out catG, out catB);

                                        // Smooth glowing golden eyes (no hard rectangle cut!)
                                        double dEyeL = Math.Sqrt(Math.Pow((x1 - 241.2) / 10.5, 2) + Math.Pow((y1 - 132.5) / 11.5, 2));
                                        double dEyeR = Math.Sqrt(Math.Pow((x1 - 358.5) / 11.5, 2) + Math.Pow((y1 - 168.0) / 12.0, 2));
                                        double eyeMask = Math.Max(1.0 - Smoothstep(0.85, 1.35, dEyeL), 1.0 - Smoothstep(0.85, 1.35, dEyeR));
                                        if (eyeMask > 0.001) {
                                            double irisT = Smoothstep(0.25, 0.75, 1.0 - sLum);
                                            byte eR, eG, eB;
                                            LerpRgb(irisT, 5, 5, 7, 255, 212, 68, out eR, out eG, out eB);
                                            // Crisp soft eye highlight specular dots
                                            double spL = Math.Sqrt(Math.Pow(x1 - 238.5, 2) + Math.Pow(y1 - 128.5, 2));
                                            double spR = Math.Sqrt(Math.Pow(x1 - 355.5, 2) + Math.Pow(y1 - 163.5, 2));
                                            double spMask = Math.Max(1.0 - Smoothstep(1.4, 2.3, spL), 1.0 - Smoothstep(1.4, 2.3, spR));
                                            if (spMask > 0.001) {
                                                LerpRgb(spMask, eR, eG, eB, 255, 255, 250, out eR, out eG, out eB);
                                            }
                                            LerpRgb(eyeMask, catR, catG, catB, eR, eG, eB, out catR, out catG, out catB);
                                        }

                                        // Outer silhouette: remove white edge halo on open left shoulder seam (x1 < 185, y1 108..180)
                                        // where the dynamic osu! arm connects, so there's zero white seam!
                                        double shoulderSeam = (1.0 - Smoothstep(177.0, 184.0, x1))
                                            * Smoothstep(106.0, 114.0, y1)
                                            * (1.0 - Smoothstep(172.0, 180.0, y1))
                                            * Smoothstep(0.65, 0.90, sLum);
                                        if (shoulderSeam > 0.001) {
                                            LerpRgb(shoulderSeam, catR, catG, catB, 5, 5, 7, out catR, out catG, out catB);
                                        }

                                        // Below desk color: ultra-clean studio white (#FAFBFE) + crisp pitch-black peripherals
                                        double deskWhiteT = Smoothstep(0.78, 0.93, lum);
                                        byte deskR, deskG, deskB;

                                        if (relNorm == "osu/mousebg.png" || relNorm == "osu/tabletbg.png") {
                                            // Uniform seamless recolor for mousepad, tablet, AND mechanical RGB keyboard on pure white desk!
                                            // ZERO hard x1 cutoffs -> zero fade seams on tablet tip or keyboard corner!
                                            double satT = Smoothstep(18.0, 38.0, sat);
                                            byte darkV = Clamp(5 + Clamp01(lum / 0.85) * 32);
                                            byte devR, devG, devB;
                                            LerpRgb(satT, darkV, darkV + 1, darkV + 4, r * 0.94, g * 0.92, b * 0.98, out devR, out devG, out devB);
                                            LerpRgb(deskWhiteT, devR, devG, devB, 250, 251, 254, out deskR, out deskG, out deskB);
                                        } else if (relNorm == "taiko/bg.png") {
                                            double satT = Smoothstep(14.0, 32.0, sat);
                                            byte monoV = Clamp(6 + sLum * 244);
                                            LerpRgb(satT, monoV, monoV, monoV, 8 + r * 0.14, 7 + g * 0.12, 11 + b * 0.16, out deskR, out deskG, out deskB);
                                        } else if (relNorm == "catch/bg.png") {
                                            double satT = Smoothstep(18.0, 36.0, sat);
                                            byte monoV = Clamp(6 + sLum * 244);
                                            LerpRgb(satT, monoV, monoV, monoV, 14, 12, 16, out deskR, out deskG, out deskB);
                                        } else {
                                            // Mania 4K/7K crisp pitch-black key borders on pure white desk
                                            byte monoV = Clamp(6 + Smoothstep(0.18, 0.80, sLum) * 244);
                                            deskR = monoV; deskG = monoV; deskB = monoV;
                                        }

                                        // Smoothly blend cat above desk line -> crisp dark desk border -> pure white desk below
                                        double deskSide = Smoothstep(-1.4, 1.4, distDesk);
                                        byte outR, outG, outB;
                                        LerpRgb(deskSide, catR, catG, catB, deskR, deskG, deskB, out outR, out outG, out outB);

                                        // Overlay the crisp anti-aliased dark desk border stroke centered at distDesk == 0
                                        double borderZone = 1.0 - Smoothstep(2.2, 4.6, Math.Abs(distDesk));
                                        double strokeDark = 1.0 - Smoothstep(0.25, 0.72, sLum);
                                        double borderMask = borderZone * strokeDark;
                                        if (borderMask > 0.001) {
                                            LerpRgb(borderMask, outR, outG, outB, 10, 11, 16, out outR, out outG, out outB);
                                        }

                                        buf[idx] = outB; buf[idx + 1] = outG; buf[idx + 2] = outR;
                                        continue;
                                    }

                                    // PAW & OVERLAY SPRITES (smooth floating-point ramps, ZERO jagged cut marks!)
                                    if (sat > 22) {
                                        double satBlend = Smoothstep(22.0, 42.0, sat);
                                        // Preserve pink toe beans, taiko red/blue, catch yellow smoothly
                                        if (r > 165 && g > 70 && b > 80) {
                                            byte pr = Clamp(r * 0.98);
                                            byte pg = Clamp(g * 0.78);
                                            byte pb = Clamp(b * 0.88);
                                            byte nr, ng, nb;
                                            LerpRgb(satBlend, 5, 5, 7, pr, pg, pb, out nr, out ng, out nb);
                                            buf[idx] = nb; buf[idx + 1] = ng; buf[idx + 2] = nr;
                                        }
                                        continue;
                                    }

                                    if (isCatchPlate && y1 > 195) {
                                        double plateBand = Smoothstep(195.0, 205.0, y1) * Smoothstep(0.24, 0.34, lum) * (1.0 - Smoothstep(0.76, 0.86, lum));
                                        byte pR, pG, pB;
                                        LerpRgb(Smoothstep(0.24, 0.72, sLum), 226, 228, 238, 5, 5, 7, out pR, out pG, out pB);
                                        byte fR, fG, fB;
                                        LerpRgb(plateBand, pR, pG, pB, 8 + lum * 20, 8 + lum * 20, 12 + lum * 24, out fR, out fG, out fB);
                                        buf[idx] = fB; buf[idx + 1] = fG; buf[idx + 2] = fR;
                                        continue;
                                    }

                                    // Smooth paw fill (pitch-black #050507) + clean silver-white contour (#E4E6F0)
                                    // Smooth outer fringe to dark alpha instead of blocky binary snap!
                                    double pawLineT = Smoothstep(0.24, 0.72, sLum);
                                    byte nr2, ng2, nb2;
                                    LerpRgb(pawLineT, 228, 230, 240, 5, 5, 7, out nr2, out ng2, out nb2);
                                    buf[idx] = nb2; buf[idx + 1] = ng2; buf[idx + 2] = nr2;
                                }
                            }
                        }

                        Marshal.Copy(buf, 0, d.Scan0, buf.Length);
                        up.UnlockBits(d);
                        up.Save(dstPath, ImageFormat.Png);
                    }
                }
            }
        }
    }
}
"@ -ReferencedAssemblies System.Drawing

Write-Host "Generating 2K (${Scale}x = $(612*$Scale)x$(354*$Scale)) clean anti-aliased Pitch-Black Cat + White Desk assets..."
[Bongo2KClean]::ProcessAll($backupDir, $imgDir, $Scale)
Write-Host "Done generating 2K clean-edge core sprites!"
