param(
    [string]$BongoDir = "C:\Users\assak\Downloads\Compressed\Bongo"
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

public static class BongoHdNoir {
    static byte Clamp(double v) {
        if (v < 0) return 0;
        if (v > 255) return 255;
        return (byte)Math.Round(v);
    }

    static void Lerp(double t, byte r0, byte g0, byte b0, byte r1, byte g1, byte b1, out byte r, out byte g, out byte b) {
        if (t < 0) t = 0; if (t > 1) t = 1;
        r = Clamp(r0 + (r1 - r0) * t);
        g = Clamp(g0 + (g1 - g0) * t);
        b = Clamp(b0 + (b1 - b0) * t);
    }

    // 2x Super-Resolution + Edge-Crisping Sharpen Pass
    static Bitmap Upscale2xCrisp(Bitmap src) {
        int w2 = src.Width * 2;
        int h2 = src.Height * 2;
        Bitmap up = new Bitmap(w2, h2, PixelFormat.Format32bppArgb);
        up.SetResolution(96, 96);
        using (Graphics g = Graphics.FromImage(up)) {
            g.InterpolationMode = InterpolationMode.HighQualityBicubic;
            g.SmoothingMode = SmoothingMode.HighQuality;
            g.PixelOffsetMode = PixelOffsetMode.Half;
            g.Clear(Color.Transparent);
            g.DrawImage(src, new Rectangle(0, 0, w2, h2), new Rectangle(0, 0, src.Width, src.Height), GraphicsUnit.Pixel);
        }

        // Crisp unsharp/alpha-edge refinement so 2x lines look razor-sharp, never blurry!
        BitmapData d = up.LockBits(new Rectangle(0, 0, w2, h2), ImageLockMode.ReadWrite, PixelFormat.Format32bppArgb);
        int stride = Math.Abs(d.Stride);
        byte[] srcBuf = new byte[stride * h2];
        byte[] dstBuf = new byte[stride * h2];
        Marshal.Copy(d.Scan0, srcBuf, 0, srcBuf.Length);
        Buffer.BlockCopy(srcBuf, 0, dstBuf, 0, srcBuf.Length);

        for (int y = 1; y < h2 - 1; y++) {
            int row = y * stride;
            for (int x = 1; x < w2 - 1; x++) {
                int i = row + x * 4;
                byte a = srcBuf[i + 3];
                if (a == 0) continue;

                // Steep S-curve on alpha edge for vector-like crispness at 2x
                if (a > 0 && a < 255) {
                    double an = a / 255.0;
                    double crispA = an < 0.5 ? 2.0 * an * an : 1.0 - Math.Pow(-2.0 * an + 2.0, 2) / 2.0;
                    dstBuf[i + 3] = Clamp(crispA * 255.0);
                }

                // Subtle 3x3 unsharp mask on RGB where opaque
                if (a > 180) {
                    for (int c = 0; c < 3; c++) {
                        int center = srcBuf[i + c];
                        int neighbors = srcBuf[i - 4 + c] + srcBuf[i + 4 + c] + srcBuf[i - stride + c] + srcBuf[i + stride + c];
                        double sharp = center + 0.32 * (center - neighbors * 0.25);
                        dstBuf[i + c] = Clamp(sharp);
                    }
                }
            }
        }
        Marshal.Copy(dstBuf, 0, d.Scan0, dstBuf.Length);
        up.UnlockBits(d);
        return up;
    }

    public static void ProcessAll(string srcRoot, string dstRoot) {
        string[] files = Directory.GetFiles(srcRoot, "*.png", SearchOption.AllDirectories);
        foreach (string srcPath in files) {
            string rel = srcPath.Substring(srcRoot.Length).TrimStart('\\', '/');
            string relNorm = rel.Replace('\\', '/').ToLowerInvariant();
            string dstPath = Path.Combine(dstRoot, rel);
            Directory.CreateDirectory(Path.GetDirectoryName(dstPath));

            using (Bitmap raw = new Bitmap(srcPath)) {
                int w = raw.Width;
                int h = raw.Height;
                using (Bitmap bmp1x = new Bitmap(w, h, PixelFormat.Format32bppArgb)) {
                    bmp1x.SetResolution(96, 96);
                    BitmapData sData = raw.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
                    BitmapData dData = bmp1x.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.WriteOnly, PixelFormat.Format32bppArgb);

                    int bytes = Math.Abs(sData.Stride) * h;
                    byte[] buf = new byte[bytes];
                    Marshal.Copy(sData.Scan0, buf, 0, bytes);
                    raw.UnlockBits(sData);

                    bool isBg = relNorm.EndsWith("bg.png");
                    bool isManiaKey = (relNorm.StartsWith("mania/4k/") || relNorm.StartsWith("mania/7k/")) && !isBg;
                    bool isDevice = relNorm == "osu/mouse.png" || relNorm == "osu/tablet.png";
                    bool isSmoke = relNorm == "osu/smoke.png";
                    bool isCatchPlate = relNorm == "catch/left.png" || relNorm == "catch/mid.png" || relNorm == "catch/right.png";

                    if (!isManiaKey) {
                        int stride = Math.Abs(dData.Stride);
                        for (int y = 0; y < h; y++) {
                            int row = y * stride;
                            for (int x = 0; x < w; x++) {
                                int idx = row + x * 4;
                                byte b = buf[idx], g = buf[idx + 1], r = buf[idx + 2], a = buf[idx + 3];
                                if (a == 0) continue;

                                if (isBg && y == 0 && (x == 0 || x == w - 1)) {
                                    buf[idx] = 0; buf[idx+1] = 0; buf[idx+2] = 0; buf[idx+3] = 0;
                                    continue;
                                }

                                byte maxC = Math.Max(r, Math.Max(g, b));
                                byte minC = Math.Min(r, Math.Min(g, b));
                                int sat = maxC - minC;
                                double lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255.0;

                                if (isDevice) {
                                    // PITCH BLACK MOUSE & TABLET PEN (#050508) with subtle specular edge so it pops sharply against white desk & black mousepad/tablet!
                                    double dLum = lum * 0.22;
                                    byte nr = Clamp(4 + dLum * 85);
                                    byte ng = Clamp(4 + dLum * 88);
                                    byte nb = Clamp(6 + dLum * 100);
                                    if (lum > 0.72) {
                                        // Crisp silver highlight line
                                        nr = 195; ng = 200; nb = 215;
                                    }
                                    buf[idx] = nb; buf[idx+1] = ng; buf[idx+2] = nr;
                                    continue;
                                }

                                if (isSmoke) {
                                    // Pure pitch-black ink smoke with crisp silver rim
                                    byte nr, ng, nb;
                                    Lerp(lum, 200, 205, 220, 6, 6, 9, out nr, out ng, out nb);
                                    buf[idx] = nb; buf[idx+1] = ng; buf[idx+2] = nr;
                                    continue;
                                }

                                if (isBg) {
                                    double yDesk = 154.0 + 0.1775 * x;
                                    bool inLeftEye = (x >= 232 && x <= 251 && y >= 122 && y <= 143);
                                    bool inRightEye = (x >= 348 && x <= 369 && y >= 157 && y <= 179);

                                    if (y < yDesk - 3.5) {
                                        // ABOVE DESK: PITCH-BLACK CAT (#050507)!
                                        if (inLeftEye || inRightEye) {
                                            byte nr, ng, nb;
                                            Lerp(1.0 - lum, 5, 5, 7, 255, 212, 68, out nr, out ng, out nb);
                                            double dx1 = x - 238.5, dy1 = y - 128.5;
                                            double dx2 = x - 355.5, dy2 = y - 163.5;
                                            if (dx1*dx1 + dy1*dy1 <= 4.2 || dx2*dx2 + dy2*dy2 <= 4.2) {
                                                nr = 255; ng = 255; nb = 250;
                                            }
                                            buf[idx] = nb; buf[idx+1] = ng; buf[idx+2] = nr;
                                        } else {
                                            if (a < 245) {
                                                if (x < 186 && y >= 108 && y <= 182 && lum > 0.85) {
                                                    buf[idx] = 7; buf[idx+1] = 5; buf[idx+2] = 5;
                                                } else {
                                                    buf[idx] = 248; buf[idx+1] = 244; buf[idx+2] = 242;
                                                }
                                            } else {
                                                // Pure pitch-black fur (5,5,7) + crisp white outline & :3 mouth (244,245,250)
                                                byte nr, ng, nb;
                                                Lerp(lum, 244, 245, 250, 5, 5, 7, out nr, out ng, out nb);
                                                buf[idx] = nb; buf[idx+1] = ng; buf[idx+2] = nr;
                                            }
                                        }
                                    } else if (y <= yDesk + 3.5) {
                                        // DESK BORDER LINE: crisp pure black border (#08090D) separating black cat above & pure white desk below!
                                        if (lum < 0.55) {
                                            buf[idx] = 14; buf[idx+1] = 11; buf[idx+2] = 10;
                                        } else if (y < yDesk) {
                                            buf[idx] = 7; buf[idx+1] = 5; buf[idx+2] = 5;
                                        } else {
                                            buf[idx] = 252; buf[idx+1] = 250; buf[idx+2] = 249;
                                        }
                                    } else {
                                        // BELOW DESK: CRISP WHITE DESK (#F9FAFD) + PITCH-BLACK / HIGH-CONTRAST PERIPHERALS!
                                        if (lum > 0.86 && sat <= 20) {
                                            // Pure clean studio white desk surface!
                                            byte nr, ng, nb;
                                            Lerp((lum - 0.86) / 0.14, 236, 239, 246, 250, 251, 254, out nr, out ng, out nb);
                                            buf[idx] = nb; buf[idx+1] = ng; buf[idx+2] = nr;
                                        } else if (relNorm == "osu/mousebg.png" && x < 325 && lum > 0.40 && lum <= 0.86 && sat <= 22) {
                                            // Original gray mousepad -> PITCH-BLACK Matte Gaming Mousepad (#090A0E) with crisp edge on white desk!
                                            byte nr, ng, nb;
                                            double edgeT = (lum - 0.45) / 0.41;
                                            if (lum > 0.80) {
                                                // Smooth anti-aliased transition to white desk
                                                Lerp((lum - 0.80) / 0.06, 22, 24, 32, 250, 251, 254, out nr, out ng, out nb);
                                            } else {
                                                nr = Clamp(7 + edgeT * 10);
                                                ng = Clamp(8 + edgeT * 11);
                                                nb = Clamp(11 + edgeT * 15);
                                            }
                                            buf[idx] = nb; buf[idx+1] = ng; buf[idx+2] = nr;
                                        } else if (relNorm == "osu/tabletbg.png" && x < 265 && sat <= 22) {
                                            // Tablet pad -> Pitch-black tablet (#07080C) contrasting sharply on white desk!
                                            if (lum > 0.78) {
                                                byte nr, ng, nb;
                                                Lerp((lum - 0.78) / 0.08, 18, 20, 26, 250, 251, 254, out nr, out ng, out nb);
                                                buf[idx] = nb; buf[idx+1] = ng; buf[idx+2] = nr;
                                            } else {
                                                byte v = Clamp(6 + lum * 28);
                                                buf[idx] = Clamp(v + 3); buf[idx+1] = v; buf[idx+2] = v;
                                            }
                                        } else if ((relNorm == "osu/mousebg.png" || relNorm == "osu/tabletbg.png")) {
                                            // Mechanical RGB Keyboard on White Desk:
                                            // Deepen chassis/keycaps to jet-black (#06070A) while keeping RGB underglow crisp!
                                            if (sat > 26) {
                                                buf[idx] = Clamp(b * 0.95);
                                                buf[idx+1] = Clamp(g * 0.90);
                                                buf[idx+2] = Clamp(r * 0.90);
                                            } else {
                                                byte v = Clamp(5 + lum * 36);
                                                buf[idx] = Clamp(v + 3); buf[idx+1] = v; buf[idx+2] = v;
                                            }
                                        } else if (relNorm == "taiko/bg.png") {
                                            // Pitch-black obsidian Taiko drum body with crisp white face/rim contrast on white desk!
                                            if (sat > 18) {
                                                byte nr = Clamp(8 + r * 0.12);
                                                byte ng = Clamp(7 + g * 0.10);
                                                byte nb = Clamp(11 + b * 0.14);
                                                buf[idx] = nb; buf[idx+1] = ng; buf[idx+2] = nr;
                                            } else {
                                                byte v = Clamp(6 + lum * 220);
                                                buf[idx] = v; buf[idx+1] = v; buf[idx+2] = v;
                                            }
                                        } else if (relNorm == "catch/bg.png") {
                                            if (sat > 25) {
                                                // Sleek monochrome pitch-black emblem on white desk
                                                buf[idx] = 15; buf[idx+1] = 12; buf[idx+2] = 14;
                                            } else {
                                                byte v = Clamp(6 + lum * 235);
                                                buf[idx] = v; buf[idx+1] = v; buf[idx+2] = v;
                                            }
                                        } else if (relNorm.StartsWith("mania/")) {
                                            // Mania board on white desk: crisp pitch-black key lanes/borders on studio white desk!
                                            byte v = Clamp(6 + lum * 244);
                                            buf[idx] = v; buf[idx+1] = v; buf[idx+2] = v;
                                        }
                                    }
                                    continue;
                                }

                                // PAW & OVERLAY SPRITES
                                if (sat > 28) {
                                    if (r > 180 && g > 80 && b > 90) {
                                        // Crisp rose-pink toe beans on pitch-black paws
                                        buf[idx] = Clamp(b * 0.88);
                                        buf[idx+1] = Clamp(g * 0.80);
                                        buf[idx+2] = Clamp(r * 0.98);
                                    }
                                    continue;
                                }

                                if (isCatchPlate && y > 195 && lum > 0.25 && lum < 0.82) {
                                    // Pitch-black catch plate contrasting against white desk
                                    byte v = Clamp(6 + lum * 22);
                                    buf[idx] = Clamp(v + 3); buf[idx+1] = v; buf[idx+2] = v;
                                    continue;
                                }

                                // Pitch-black cat paw fur (#050507) + crisp silver-white outline (#EAEBF2) so paw pops on BOTH dark bg AND dark peripherals, with dark outer shadow on white desk!
                                // Wait: on a WHITE desk, paws pressing down (osu/left.png, osu/right.png, mania/left*, taiko/*) sit over black keyboard/white desk!
                                // If outline is silver-white (#D8DCE8) with pitch-black fill (#050507), pitch-black fill contrasts hugely against white desk (21:1 contrast!), AND silver-white outline contrasts against black keyboard/tablet (15:1 contrast)!
                                {
                                    if (a < 245) {
                                        if (lum >= 0.78) {
                                            buf[idx] = 7; buf[idx+1] = 5; buf[idx+2] = 5;
                                        } else {
                                            buf[idx] = 228; buf[idx+1] = 220; buf[idx+2] = 218;
                                        }
                                    } else {
                                        byte nr, ng, nb;
                                        Lerp(lum, 224, 226, 236, 5, 5, 7, out nr, out ng, out nb);
                                        buf[idx] = nb; buf[idx+1] = ng; buf[idx+2] = nr;
                                    }
                                }
                            }
                        }
                    }

                    Marshal.Copy(buf, 0, dData.Scan0, bytes);
                    bmp1x.UnlockBits(dData);

                    // Upscale 2x with crisp unsharp & alpha-curve refinement! (1224x708 HD)
                    using (Bitmap hd = Upscale2xCrisp(bmp1x)) {
                        hd.Save(dstPath, ImageFormat.Png);
                    }
                }
            }
        }
    }
}
"@ -ReferencedAssemblies System.Drawing

Write-Host "Generating 2x HD (1224x708) Pitch-Black Cat + Crisp White Desk assets..."
[BongoHdNoir]::ProcessAll($backupDir, $imgDir)
Write-Host "Done generating 2x HD core sprites!"
