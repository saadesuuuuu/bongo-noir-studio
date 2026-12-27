param(
    [string]$BongoDir = "C:\Users\assak\Downloads\Compressed\Bongo"
)
$ErrorActionPreference = "Stop"

$accDir = Join-Path $BongoDir "img\accessories"
New-Item -ItemType Directory -Force -Path $accDir | Out-Null

Add-Type -TypeDefinition @"
using System;
using System.IO;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;

public static class AccessoryGenerator {
    static Bitmap NewCanvas() {
        Bitmap bmp = new Bitmap(2448, 1416, PixelFormat.Format32bppArgb);
        bmp.SetResolution(96, 96);
        return bmp;
    }

    static Graphics InitG(Bitmap bmp) {
        Graphics g = Graphics.FromImage(bmp);
        g.SmoothingMode = SmoothingMode.HighQuality;
        g.PixelOffsetMode = PixelOffsetMode.HighQuality;
        g.CompositingQuality = CompositingQuality.HighQuality;
        g.Clear(Color.Transparent);
        g.ScaleTransform(4.0f, 4.0f);
        return g;
    }

    static void Save(Bitmap bmp, string dir, string name) {
        bmp.Save(Path.Combine(dir, name + ".png"), ImageFormat.Png);
    }

    static GraphicsPath RoundedRect(float x, float y, float w, float h, float r) {
        GraphicsPath p = new GraphicsPath();
        float d = r * 2;
        if (d > w) d = w;
        if (d > h) d = h;
        p.AddArc(x, y, d, d, 180, 90);
        p.AddArc(x + w - d, y, d, d, 270, 90);
        p.AddArc(x + w - d, y + h - d, d, d, 0, 90);
        p.AddArc(x, y + h - d, d, d, 90, 90);
        p.CloseFigure();
        return p;
    }

    public static void GenerateAll(string dir) {
        // Landmarks on 612x354 canvas (head tilt = +17.1 deg):
        // Left Ear Tip: (295, 19), Base: (262,50)-(319,52)
        // Right Ear Tip: (478, 86), Base: (445,104)-(488,114)
        // Crown Midpoint: (382, 70), angle +17.1 deg
        // Left Eye Center: (241, 132), Right Eye Center: (358, 168), Bridge: (300, 150)
        // Mouth Center: (285, 150)
        // Left Cheek: (205, 136), Right Cheek: (396, 184)
        // Neck/Collar Center: (325, 198), angle +10.1 deg (desk slope)

        // ==================== HATS (8) ====================
        // 1. hat_crown (Royal Gold Crown)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(382, 68);
            g.RotateTransform(17.1f);
            PointF[] pts = new PointF[] {
                new PointF(-52, 8), new PointF(-60, -34), new PointF(-28, -12),
                new PointF(0, -44), new PointF(28, -12), new PointF(60, -34), new PointF(52, 8)
            };
            using (LinearGradientBrush br = new LinearGradientBrush(new PointF(0, -46), new PointF(0, 12), Color.FromArgb(255, 255, 225, 85), Color.FromArgb(255, 218, 150, 20)))
            using (Pen pen = new Pen(Color.FromArgb(255, 45, 30, 10), 3.5f) { LineJoin = LineJoin.Round }) {
                g.FillPolygon(br, pts);
                g.DrawPolygon(pen, pts);
                g.FillRectangle(new SolidBrush(Color.FromArgb(255, 180, 30, 55)), -50, 0, 100, 9);
                g.DrawRectangle(pen, -50, 0, 100, 9);
            }
            // Jewels
            Brush ruby = new SolidBrush(Color.FromArgb(255, 255, 50, 90));
            Brush cyan = new SolidBrush(Color.FromArgb(255, 70, 225, 255));
            g.FillEllipse(ruby, -6, -24, 12, 12);
            g.FillEllipse(cyan, -36, -16, 9, 9);
            g.FillEllipse(cyan, 27, -16, 9, 9);
            Brush pearl = new SolidBrush(Color.FromArgb(255, 255, 250, 220));
            g.FillEllipse(pearl, -65, -39, 9, 9);
            g.FillEllipse(pearl, -5, -49, 10, 10);
            g.FillEllipse(pearl, 56, -39, 9, 9);
            Save(b, dir, "hat_crown");
        }

        // 2. hat_witch (Midnight Witch Hat)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(382, 69);
            g.RotateTransform(17.1f);
            using (Brush darkBr = new SolidBrush(Color.FromArgb(255, 30, 22, 48)))
            using (Brush bandBr = new SolidBrush(Color.FromArgb(255, 155, 65, 255)))
            using (Pen pen = new Pen(Color.FromArgb(255, 225, 215, 250), 3.0f) { LineJoin = LineJoin.Round }) {
                PointF[] cone = new PointF[] {
                    new PointF(-54, 4), new PointF(-12, -62), new PointF(24, -74), new PointF(14, -44), new PointF(54, 4)
                };
                g.FillPolygon(darkBr, cone);
                g.DrawPolygon(pen, cone);
                PointF[] band = new PointF[] {
                    new PointF(-50, -4), new PointF(50, -4), new PointF(54, 6), new PointF(-54, 6)
                };
                g.FillPolygon(bandBr, band);
                // Gold buckle
                using (Pen gold = new Pen(Color.FromArgb(255, 255, 215, 70), 3f)) {
                    g.DrawRectangle(gold, -10, -6, 20, 13);
                }
                // Brim
                g.FillEllipse(darkBr, -86, -4, 172, 24);
                g.DrawEllipse(pen, -86, -4, 172, 24);
            }
            Save(b, dir, "hat_witch");
        }

        // 3. hat_tophat (Noir Gentleman Top Hat)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(382, 68);
            g.RotateTransform(17.1f);
            using (Brush body = new SolidBrush(Color.FromArgb(255, 22, 22, 30)))
            using (Brush ribbon = new SolidBrush(Color.FromArgb(255, 210, 38, 68)))
            using (Pen pen = new Pen(Color.FromArgb(255, 225, 228, 240), 2.8f)) {
                using (GraphicsPath top = RoundedRect(-44, -56, 88, 62, 8)) {
                    g.FillPath(body, top);
                    g.DrawPath(pen, top);
                }
                g.FillRectangle(ribbon, -43, -10, 86, 12);
                g.FillEllipse(body, -72, -3, 144, 20);
                g.DrawEllipse(pen, -72, -3, 144, 20);
            }
            Save(b, dir, "hat_tophat");
        }

        // 4. hat_halo (Glowing Angel Halo)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(388, 30);
            g.RotateTransform(17.1f);
            using (Pen glow1 = new Pen(Color.FromArgb(65, 255, 230, 90), 16f))
            using (Pen glow2 = new Pen(Color.FromArgb(130, 255, 235, 110), 10f))
            using (Pen core = new Pen(Color.FromArgb(255, 255, 248, 175), 5f)) {
                g.DrawEllipse(glow1, -62, -14, 124, 28);
                g.DrawEllipse(glow2, -62, -14, 124, 28);
                g.DrawEllipse(core, -62, -14, 124, 28);
            }
            Save(b, dir, "hat_halo");
        }

        // 5. hat_horns (Crimson Devil Horns)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(382, 70);
            g.RotateTransform(17.1f);
            using (LinearGradientBrush br = new LinearGradientBrush(new PointF(0, -52), new PointF(0, 12), Color.FromArgb(255, 255, 50, 80), Color.FromArgb(255, 120, 10, 30)))
            using (Pen pen = new Pen(Color.FromArgb(255, 30, 8, 15), 3f) { LineJoin = LineJoin.Round }) {
                PointF[] leftH = new PointF[] { new PointF(-52, 2), new PointF(-70, -34), new PointF(-44, -48), new PointF(-36, -18), new PointF(-26, 2) };
                PointF[] rightH = new PointF[] { new PointF(52, 2), new PointF(70, -34), new PointF(44, -48), new PointF(36, -18), new PointF(26, 2) };
                g.FillPolygon(br, leftH); g.DrawPolygon(pen, leftH);
                g.FillPolygon(br, rightH); g.DrawPolygon(pen, rightH);
            }
            Save(b, dir, "hat_horns");
        }

        // 6. hat_headphones (RGB Neon Gaming Headphones)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(375, 86);
            g.RotateTransform(17.1f);
            using (Pen archOuter = new Pen(Color.FromArgb(255, 28, 30, 42), 14f) { StartCap = LineCap.Round, EndCap = LineCap.Round })
            using (Pen archNeon = new Pen(Color.FromArgb(255, 0, 230, 255), 4f) { StartCap = LineCap.Round, EndCap = LineCap.Round })
            using (Pen outline = new Pen(Color.FromArgb(255, 220, 225, 240), 2.5f)) {
                g.DrawArc(archOuter, -130, -78, 260, 130, 195, 150);
                g.DrawArc(archNeon, -130, -78, 260, 130, 200, 140);
                // Earcups sitting outside cheeks
                using (Brush cup = new SolidBrush(Color.FromArgb(255, 26, 28, 38)))
                using (Pen rgbRing = new Pen(Color.FromArgb(255, 255, 65, 200), 3.5f)) {
                    g.FillEllipse(cup, -144, -10, 32, 54);
                    g.DrawEllipse(outline, -144, -10, 32, 54);
                    g.DrawEllipse(rgbRing, -139, -3, 22, 40);

                    g.FillEllipse(cup, 112, -10, 32, 54);
                    g.DrawEllipse(outline, 112, -10, 32, 54);
                    g.DrawEllipse(rgbRing, 117, -3, 22, 40);
                }
            }
            Save(b, dir, "hat_headphones");
        }

        // 7. hat_bow (Crimson Satin Ribbon Bow on Left Ear)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(316, 48);
            g.RotateTransform(12f);
            using (Brush ribbon = new SolidBrush(Color.FromArgb(255, 240, 48, 92)))
            using (Brush darkRib = new SolidBrush(Color.FromArgb(255, 185, 24, 62)))
            using (Pen pen = new Pen(Color.FromArgb(255, 255, 225, 235), 2.4f) { LineJoin = LineJoin.Round }) {
                PointF[] leftWing = new PointF[] { new PointF(0, 0), new PointF(-36, -20), new PointF(-32, 18) };
                PointF[] rightWing = new PointF[] { new PointF(0, 0), new PointF(36, -20), new PointF(32, 18) };
                PointF[] tail1 = new PointF[] { new PointF(-4, 6), new PointF(-20, 32), new PointF(-8, 34), new PointF(2, 10) };
                PointF[] tail2 = new PointF[] { new PointF(4, 6), new PointF(20, 32), new PointF(8, 34), new PointF(-2, 10) };
                g.FillPolygon(darkRib, tail1); g.DrawPolygon(pen, tail1);
                g.FillPolygon(darkRib, tail2); g.DrawPolygon(pen, tail2);
                g.FillPolygon(ribbon, leftWing); g.DrawPolygon(pen, leftWing);
                g.FillPolygon(ribbon, rightWing); g.DrawPolygon(pen, rightWing);
                g.FillEllipse(ribbon, -10, -10, 20, 20);
                g.DrawEllipse(pen, -10, -10, 20, 20);
            }
            Save(b, dir, "hat_bow");
        }

        // 8. hat_santa (Festive Red Santa Hat)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(382, 68);
            g.RotateTransform(17.1f);
            using (Brush red = new SolidBrush(Color.FromArgb(255, 225, 35, 55)))
            using (Brush fur = new SolidBrush(Color.FromArgb(255, 248, 248, 255)))
            using (Pen pen = new Pen(Color.FromArgb(255, 40, 20, 28), 2.8f) { LineJoin = LineJoin.Round }) {
                PointF[] cap = new PointF[] {
                    new PointF(-58, 4), new PointF(-24, -44), new PointF(36, -52), new PointF(76, -18), new PointF(54, 4)
                };
                g.FillPolygon(red, cap);
                g.DrawPolygon(pen, cap);
                // Pom-pom
                g.FillEllipse(fur, 64, -28, 26, 26);
                g.DrawEllipse(pen, 64, -28, 26, 26);
                // Fluffy white trim
                using (GraphicsPath trim = RoundedRect(-64, -8, 128, 22, 11)) {
                    g.FillPath(fur, trim);
                    g.DrawPath(pen, trim);
                }
            }
            Save(b, dir, "hat_santa");
        }

        // 9. hat_sprout (Cute Leaf Sprout)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(382, 66);
            g.RotateTransform(17.1f);
            using (Pen stem = new Pen(Color.FromArgb(255, 85, 210, 95), 4.5f) { StartCap = LineCap.Round, EndCap = LineCap.Round })
            using (Brush leaf = new SolidBrush(Color.FromArgb(255, 105, 235, 115)))
            using (Pen outline = new Pen(Color.FromArgb(255, 25, 75, 35), 2.2f)) {
                g.DrawBezier(stem, 0, 4, 0, -18, 4, -30, 2, -40);
                g.FillClosedCurve(leaf, new PointF[] { new PointF(2, -38), new PointF(-22, -52), new PointF(-32, -38), new PointF(-12, -30) });
                g.DrawClosedCurve(outline, new PointF[] { new PointF(2, -38), new PointF(-22, -52), new PointF(-32, -38), new PointF(-12, -30) });
                g.FillClosedCurve(leaf, new PointF[] { new PointF(2, -38), new PointF(24, -52), new PointF(34, -38), new PointF(14, -30) });
                g.DrawClosedCurve(outline, new PointF[] { new PointF(2, -38), new PointF(24, -52), new PointF(34, -38), new PointF(14, -30) });
            }
            Save(b, dir, "hat_sprout");
        }

        // 10. hat_party (Neon Confetti Party Cone)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(382, 67);
            g.RotateTransform(17.1f);
            using (LinearGradientBrush coneBr = new LinearGradientBrush(new PointF(0, -64), new PointF(0, 10), Color.FromArgb(255, 70, 200, 255), Color.FromArgb(255, 150, 70, 255)))
            using (Pen pen = new Pen(Color.FromArgb(255, 240, 245, 255), 2.8f) { LineJoin = LineJoin.Round }) {
                PointF[] cone = new PointF[] { new PointF(-40, 6), new PointF(0, -62), new PointF(40, 6) };
                g.FillPolygon(coneBr, cone);
                g.DrawPolygon(pen, cone);
                Brush dotY = new SolidBrush(Color.FromArgb(255, 255, 230, 80));
                Brush dotP = new SolidBrush(Color.FromArgb(255, 255, 90, 180));
                g.FillEllipse(dotY, -14, -18, 10, 10);
                g.FillEllipse(dotP, 6, -28, 9, 9);
                g.FillEllipse(dotY, -4, -44, 8, 8);
                g.FillEllipse(dotP, -8, -72, 16, 16);
            }
            Save(b, dir, "hat_party");
        }

        // ==================== GLASSES / EYEWEAR (7) ====================
        // Eyes: Left (-61, 0), Right (+61, 0) relative to bridge (300, 150) rotated by +17.1 deg!
        // Wait: check exact vector from (241, 132) to (358, 168):
        // dx = 117, dy = 36 -> length = sqrt(117^2 + 36^2) = 122.41! Half-distance = 61.2 px, angle = atan2(36, 117) = 17.103 deg!
        // Perfect! In local frame at (299.5, 150) rotated +17.1 deg:
        // Left eye is at (-61.2, 0), Right eye is at (+61.2, 0), Mouth is at (-14, +4)!

        // 1. glasses_sunglasses (Cool Noir Aviator / Wayfarer Shades)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(299.5f, 150f);
            g.RotateTransform(17.1f);
            using (Brush lens = new SolidBrush(Color.FromArgb(235, 12, 14, 22)))
            using (Pen frame = new Pen(Color.FromArgb(255, 235, 238, 250), 3.4f))
            using (Pen shine = new Pen(Color.FromArgb(160, 255, 255, 255), 3.0f) { StartCap = LineCap.Round, EndCap = LineCap.Round }) {
                using (GraphicsPath l1 = RoundedRect(-90, -19, 58, 36, 9))
                using (GraphicsPath l2 = RoundedRect(32, -19, 58, 36, 9)) {
                    g.FillPath(lens, l1); g.DrawPath(frame, l1);
                    g.FillPath(lens, l2); g.DrawPath(frame, l2);
                }
                // Bridge (arching above :3 mouth!)
                g.DrawArc(frame, -32, -14, 64, 16, 180, 180);
                // Shine slashes
                g.DrawLine(shine, -78, -10, -64, 8);
                g.DrawLine(shine, 44, -10, 58, 8);
            }
            Save(b, dir, "glasses_sunglasses");
        }

        // 2. glasses_thuglife (8-Bit Pixel Deal-With-It Shades)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(299.5f, 150f);
            g.RotateTransform(17.1f);
            using (Brush blk = new SolidBrush(Color.FromArgb(255, 10, 10, 14)))
            using (Brush wht = new SolidBrush(Color.FromArgb(255, 248, 248, 255)))
            using (Pen rim = new Pen(Color.FromArgb(255, 230, 232, 245), 2.0f)) {
                g.FillRectangle(blk, -96, -15, 192, 7);
                g.FillRectangle(blk, -88, -8, 56, 22);
                g.FillRectangle(blk, 32, -8, 56, 22);
                g.DrawRectangle(rim, -88, -15, 56, 29);
                g.DrawRectangle(rim, 32, -15, 56, 29);
                // Pixel glints
                g.FillRectangle(wht, -78, -5, 6, 6);
                g.FillRectangle(wht, -72, 1, 6, 6);
                g.FillRectangle(wht, 42, -5, 6, 6);
                g.FillRectangle(wht, 48, 1, 6, 6);
            }
            Save(b, dir, "glasses_thuglife");
        }

        // 3. glasses_round (Gold Scholar Round Glasses)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(299.5f, 150f);
            g.RotateTransform(17.1f);
            using (Brush tint = new SolidBrush(Color.FromArgb(55, 160, 225, 255)))
            using (Pen gold = new Pen(Color.FromArgb(255, 255, 215, 95), 3.4f)) {
                g.FillEllipse(tint, -85, -24, 48, 48);
                g.DrawEllipse(gold, -85, -24, 48, 48);
                g.FillEllipse(tint, 37, -24, 48, 48);
                g.DrawEllipse(gold, 37, -24, 48, 48);
                g.DrawArc(gold, -37, -14, 74, 18, 180, 180);
            }
            Save(b, dir, "glasses_round");
        }

        // 4. glasses_cyber (Cyberpunk Neon Visor)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(299.5f, 150f);
            g.RotateTransform(17.1f);
            PointF[] visor = new PointF[] {
                new PointF(-98, -16), new PointF(98, -16), new PointF(88, 18),
                new PointF(24, 18), new PointF(0, 2), new PointF(-24, 18), new PointF(-88, 18)
            };
            using (LinearGradientBrush br = new LinearGradientBrush(new PointF(-98, 0), new PointF(98, 0), Color.FromArgb(215, 0, 240, 255), Color.FromArgb(215, 255, 40, 190)))
            using (Pen neon = new Pen(Color.FromArgb(255, 235, 252, 255), 3.0f) { LineJoin = LineJoin.Round }) {
                g.FillPolygon(br, visor);
                g.DrawPolygon(neon, visor);
            }
            Save(b, dir, "glasses_cyber");
        }

        // 5. glasses_monocle (Aristocrat Gold Monocle on Right Eye + Chain)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(299.5f, 150f);
            g.RotateTransform(17.1f);
            using (Brush tint = new SolidBrush(Color.FromArgb(55, 255, 245, 190)))
            using (Pen gold = new Pen(Color.FromArgb(255, 255, 212, 80), 3.5f))
            using (Pen chain = new Pen(Color.FromArgb(220, 245, 200, 75), 2.2f) { DashStyle = DashStyle.Dot }) {
                g.FillEllipse(tint, 37, -24, 48, 48);
                g.DrawEllipse(gold, 37, -24, 48, 48);
                g.DrawBezier(chain, 85, 6, 92, 28, 82, 48, 68, 60);
            }
            Save(b, dir, "glasses_monocle");
        }

        // 6. glasses_hearts (Pink Heart Shades)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(299.5f, 150f);
            g.RotateTransform(17.1f);
            using (Brush pink = new SolidBrush(Color.FromArgb(215, 255, 70, 145)))
            using (Pen rim = new Pen(Color.FromArgb(255, 255, 225, 240), 3.2f) { LineJoin = LineJoin.Round }) {
                float[] cxArr = new float[] { -61f, 61f };
                foreach (float cx in cxArr) {
                    using (GraphicsPath hp = new GraphicsPath()) {
                        hp.AddArc(cx - 24, -20, 24, 24, 180, 180);
                        hp.AddArc(cx, -20, 24, 24, 180, 180);
                        hp.AddLines(new PointF[] { new PointF(cx + 24, -6), new PointF(cx, 20), new PointF(cx - 24, -6) });
                        hp.CloseFigure();
                        g.FillPath(pink, hp);
                        g.DrawPath(rim, hp);
                    }
                }
                g.DrawArc(rim, -37, -12, 74, 14, 180, 180);
            }
            Save(b, dir, "glasses_hearts");
        }

        // 7. glasses_eyepatch (Pirate Noir Eyepatch)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(299.5f, 150f);
            g.RotateTransform(17.1f);
            using (Pen strap = new Pen(Color.FromArgb(255, 215, 218, 232), 3.2f))
            using (Brush patch = new SolidBrush(Color.FromArgb(255, 26, 26, 36)))
            using (Pen rim = new Pen(Color.FromArgb(255, 230, 232, 245), 2.8f)) {
                g.DrawLine(strap, -118, -22, 118, -10);
                g.FillEllipse(patch, 38, -21, 46, 42);
                g.DrawEllipse(rim, 38, -21, 46, 42);
            }
            Save(b, dir, "glasses_eyepatch");
        }

        // ==================== FACE / CHEEKS (5) ====================
        // 1. face_blush (Kawaii Rosy Blush + Triple Slash)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(299.5f, 150f);
            g.RotateTransform(17.1f);
            using (Brush glow = new SolidBrush(Color.FromArgb(135, 255, 95, 145)))
            using (Pen slash = new Pen(Color.FromArgb(210, 255, 155, 185), 2.4f) { StartCap = LineCap.Round, EndCap = LineCap.Round }) {
                g.FillEllipse(glow, -108, 4, 36, 20);
                g.FillEllipse(glow, 72, 4, 36, 20);
                for (int i = -1; i <= 1; i++) {
                    g.DrawLine(slash, -93 + i * 7, 9, -89 + i * 7, 19);
                    g.DrawLine(slash, 87 + i * 7, 9, 91 + i * 7, 19);
                }
            }
            Save(b, dir, "face_blush");
        }

        // 2. face_whiskers (Crisp Silver Cat Whiskers)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(299.5f, 150f);
            g.RotateTransform(17.1f);
            using (Pen w = new Pen(Color.FromArgb(235, 234, 236, 248), 2.8f) { StartCap = LineCap.Round, EndCap = LineCap.Round }) {
                g.DrawLine(w, -100, -4, -138, -14);
                g.DrawLine(w, -102, 5, -142, 5);
                g.DrawLine(w, -100, 14, -136, 24);

                g.DrawLine(w, 100, -4, 138, -14);
                g.DrawLine(w, 102, 5, 142, 5);
                g.DrawLine(w, 100, 14, 136, 24);
            }
            Save(b, dir, "face_whiskers");
        }

        // 3. face_mustache (Dapper Noir Handlebar Mustache below :3 mouth)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(285f, 156f);
            g.RotateTransform(17.1f);
            using (Brush stache = new SolidBrush(Color.FromArgb(255, 42, 42, 56)))
            using (Pen rim = new Pen(Color.FromArgb(255, 235, 236, 248), 2.4f)) {
                PointF[] leftM = new PointF[] { new PointF(0, 0), new PointF(-16, -6), new PointF(-36, 4), new PointF(-44, -4), new PointF(-34, 14), new PointF(-12, 10) };
                PointF[] rightM = new PointF[] { new PointF(0, 0), new PointF(16, -6), new PointF(36, 4), new PointF(44, -4), new PointF(34, 14), new PointF(12, 10) };
                g.FillClosedCurve(stache, leftM); g.DrawClosedCurve(rim, leftM);
                g.FillClosedCurve(stache, rightM); g.DrawClosedCurve(rim, rightM);
            }
            Save(b, dir, "face_mustache");
        }

        // 4. face_bandaid (Cute Forehead Cross Bandaid)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(415f, 118f);
            g.RotateTransform(32f);
            using (Brush tape = new SolidBrush(Color.FromArgb(255, 245, 205, 175)))
            using (Brush pad = new SolidBrush(Color.FromArgb(255, 255, 235, 220)))
            using (Pen rim = new Pen(Color.FromArgb(255, 65, 45, 38), 2.2f)) {
                using (GraphicsPath p = RoundedRect(-22, -8, 44, 16, 7)) {
                    g.FillPath(tape, p); g.DrawPath(rim, p);
                }
                g.FillRectangle(pad, -7, -6, 14, 12);
            }
            Save(b, dir, "face_bandaid");
        }

        // 5. face_star_eyes (Cyan Glowing Star Pupils Overlay)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            PointF[] eyes = new PointF[] { new PointF(241f, 132f), new PointF(358f, 168f) };
            using (Brush cyan = new SolidBrush(Color.FromArgb(255, 80, 240, 255)))
            using (Brush core = new SolidBrush(Color.FromArgb(255, 255, 255, 255))) {
                foreach (PointF e in eyes) {
                    g.FillEllipse(cyan, e.X - 9, e.Y - 9, 18, 18);
                    PointF[] star = new PointF[] {
                        new PointF(e.X, e.Y - 8), new PointF(e.X + 2.5f, e.Y - 2.5f),
                        new PointF(e.X + 8, e.Y), new PointF(e.X + 2.5f, e.Y + 2.5f),
                        new PointF(e.X, e.Y + 8), new PointF(e.X - 2.5f, e.Y + 2.5f),
                        new PointF(e.X - 8, e.Y), new PointF(e.X - 2.5f, e.Y - 2.5f)
                    };
                    g.FillPolygon(core, star);
                }
            }
            Save(b, dir, "face_star_eyes");
        }

        // ==================== NECK / COLLARS (5) ====================
        // Neck center: (312, 194) rotated +10.1 deg (parallel to desk line!)
        // 1. neck_bowtie (Crimson Velvet Bowtie)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(292f, 188f);
            g.RotateTransform(10.1f);
            using (Brush red = new SolidBrush(Color.FromArgb(255, 230, 38, 72)))
            using (Pen rim = new Pen(Color.FromArgb(255, 245, 235, 240), 2.4f) { LineJoin = LineJoin.Round }) {
                PointF[] lw = new PointF[] { new PointF(0, 0), new PointF(-28, -14), new PointF(-28, 14) };
                PointF[] rw = new PointF[] { new PointF(0, 0), new PointF(28, -14), new PointF(28, 14) };
                g.FillPolygon(red, lw); g.DrawPolygon(rim, lw);
                g.FillPolygon(red, rw); g.DrawPolygon(rim, rw);
                g.FillEllipse(red, -7, -7, 14, 14);
                g.DrawEllipse(rim, -7, -7, 14, 14);
            }
            Save(b, dir, "neck_bowtie");
        }

        // 2. neck_bell_collar (Red Collar with Golden Jingle Bell)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(310f, 196f);
            g.RotateTransform(10.1f);
            using (Pen strap = new Pen(Color.FromArgb(255, 220, 40, 68), 9f) { StartCap = LineCap.Round, EndCap = LineCap.Round })
            using (Brush gold = new SolidBrush(Color.FromArgb(255, 255, 212, 65)))
            using (Brush slot = new SolidBrush(Color.FromArgb(255, 60, 40, 10)))
            using (Pen rim = new Pen(Color.FromArgb(255, 245, 240, 230), 2.2f)) {
                g.DrawArc(strap, -95, -18, 190, 26, 15, 150);
                g.FillEllipse(gold, -13, -4, 26, 26);
                g.DrawEllipse(rim, -13, -4, 26, 26);
                g.FillEllipse(slot, -3, 11, 6, 6);
                g.FillRectangle(slot, -1, 14, 2, 7);
            }
            Save(b, dir, "neck_bell_collar");
        }

        // 3. neck_gold_chain (Bling Gold Chain)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(306f, 192f);
            g.RotateTransform(10.1f);
            using (Pen chainBg = new Pen(Color.FromArgb(255, 95, 65, 10), 8f) { StartCap = LineCap.Round, EndCap = LineCap.Round })
            using (Pen chainFg = new Pen(Color.FromArgb(255, 255, 215, 70), 5f) { DashStyle = DashStyle.Dash, StartCap = LineCap.Round, EndCap = LineCap.Round }) {
                g.DrawArc(chainBg, -82, -16, 164, 30, 10, 160);
                g.DrawArc(chainFg, -82, -16, 164, 30, 10, 160);
            }
            Save(b, dir, "neck_gold_chain");
        }

        // 4. neck_scarf (Cozy Violet Striped Scarf)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(310f, 195f);
            g.RotateTransform(10.1f);
            using (Brush scarf = new SolidBrush(Color.FromArgb(255, 125, 65, 225)))
            using (Brush stripe = new SolidBrush(Color.FromArgb(255, 225, 195, 255)))
            using (Pen rim = new Pen(Color.FromArgb(255, 240, 235, 255), 2.4f)) {
                using (GraphicsPath body = RoundedRect(-96, -12, 192, 22, 10)) {
                    g.FillPath(scarf, body);
                    g.DrawPath(rim, body);
                }
                // Hanging tail
                using (GraphicsPath tail = RoundedRect(24, 4, 24, 38, 6)) {
                    g.FillPath(scarf, tail);
                    g.FillRectangle(stripe, 25, 18, 22, 6);
                    g.FillRectangle(stripe, 25, 29, 22, 5);
                    g.DrawPath(rim, tail);
                }
            }
            Save(b, dir, "neck_scarf");
        }

        // ==================== DESK / COMPANION PROPS (5) ====================
        // Safe crisp desk spots that don't block keyboard/drum/mania: top-left desk corner (x=48, y=185) or floating aura behind/beside cat!
        // 1. prop_coffee (Steaming Pitch-Black Espresso Mug on White Desk Corner)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(42f, 184f);
            using (Brush mug = new SolidBrush(Color.FromArgb(255, 10, 10, 14)))
            using (Brush coffee = new SolidBrush(Color.FromArgb(255, 78, 42, 20)))
            using (Pen rim = new Pen(Color.FromArgb(255, 45, 48, 60), 2.5f))
            using (Pen innerRim = new Pen(Color.FromArgb(255, 230, 232, 242), 1.6f))
            using (Pen steam = new Pen(Color.FromArgb(180, 120, 128, 150), 2.4f) { StartCap = LineCap.Round, EndCap = LineCap.Round }) {
                g.DrawArc(rim, 14, -10, 16, 20, -90, 180);
                using (GraphicsPath body = RoundedRect(-18, -16, 36, 38, 6)) {
                    g.FillPath(mug, body);
                    g.DrawPath(rim, body);
                }
                g.FillEllipse(coffee, -15, -18, 30, 10);
                g.DrawEllipse(innerRim, -15, -18, 30, 10);
                g.DrawBezier(steam, -6, -24, -12, -32, -2, -38, -6, -46);
                g.DrawBezier(steam, 6, -24, 2, -32, 10, -38, 6, -46);
            }
            Save(b, dir, "prop_coffee");
        }

        // 2. prop_bongo_mini (Mini Golden Cat Idol on Right Desk Corner)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            g.TranslateTransform(572f, 258f);
            using (Brush gold = new SolidBrush(Color.FromArgb(255, 255, 210, 75)))
            using (Brush eye = new SolidBrush(Color.FromArgb(255, 30, 24, 15)))
            using (Pen rim = new Pen(Color.FromArgb(255, 255, 245, 195), 2.2f)) {
                PointF[] ears = new PointF[] {
                    new PointF(-20, 8), new PointF(-18, -18), new PointF(-7, -9),
                    new PointF(7, -9), new PointF(18, -18), new PointF(20, 8)
                };
                g.FillPolygon(gold, ears);
                g.DrawPolygon(rim, ears);
                g.FillEllipse(gold, -22, -10, 44, 32);
                g.DrawEllipse(rim, -22, -10, 44, 32);
                g.FillEllipse(eye, -10, 1, 5, 5);
                g.FillEllipse(eye, 5, 1, 5, 5);
            }
            Save(b, dir, "prop_bongo_mini");
        }

        // 3. prop_sparkles (Magical Floating Stars & Sparkles Around Cat)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            PointF[] spots = new PointF[] {
                new PointF(185, 55), new PointF(225, 26), new PointF(518, 56),
                new PointF(542, 132), new PointF(142, 112)
            };
            float[] radii = new float[] { 12f, 8f, 13f, 9f, 10f };
            Color[] cols = new Color[] {
                Color.FromArgb(245, 255, 230, 110),
                Color.FromArgb(245, 130, 235, 255),
                Color.FromArgb(245, 255, 140, 220),
                Color.FromArgb(245, 255, 230, 110),
                Color.FromArgb(245, 175, 145, 255)
            };
            for (int i = 0; i < spots.Length; i++) {
                float cx = spots[i].X, cy = spots[i].Y, r = radii[i];
                PointF[] st = new PointF[] {
                    new PointF(cx, cy - r), new PointF(cx + r*0.28f, cy - r*0.28f),
                    new PointF(cx + r, cy), new PointF(cx + r*0.28f, cy + r*0.28f),
                    new PointF(cx, cy + r), new PointF(cx - r*0.28f, cy + r*0.28f),
                    new PointF(cx - r, cy), new PointF(cx - r*0.28f, cy - r*0.28f)
                };
                using (Brush br = new SolidBrush(cols[i])) {
                    g.FillPolygon(br, st);
                }
            }
            Save(b, dir, "prop_sparkles");
        }

        // 4. prop_music_notes (Floating Rhythm Notes for osu!)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            using (Pen p1 = new Pen(Color.FromArgb(240, 255, 105, 195), 3.2f) { StartCap = LineCap.Round, EndCap = LineCap.Round })
            using (Brush b1 = new SolidBrush(Color.FromArgb(240, 255, 105, 195)))
            using (Pen p2 = new Pen(Color.FromArgb(240, 90, 225, 255), 3.2f) { StartCap = LineCap.Round, EndCap = LineCap.Round })
            using (Brush b2 = new SolidBrush(Color.FromArgb(240, 90, 225, 255))) {
                // Left beamed eighth notes
                g.FillEllipse(b1, 165, 76, 14, 11);
                g.FillEllipse(b1, 191, 68, 14, 11);
                g.DrawLine(p1, 177, 80, 177, 52);
                g.DrawLine(p1, 203, 72, 203, 44);
                g.DrawLine(p1, 177, 52, 203, 44);

                // Right single note
                g.FillEllipse(b2, 522, 128, 15, 12);
                g.DrawLine(p2, 535, 133, 535, 102);
                g.DrawBezier(p2, 535, 102, 548, 106, 550, 116, 544, 122);
            }
            Save(b, dir, "prop_music_notes");
        }

        // 5. prop_bat_wings (Cute Dark Demon/Bat Wings Behind Cat)
        using (Bitmap b = NewCanvas()) using (Graphics g = InitG(b)) {
            using (Brush wing = new SolidBrush(Color.FromArgb(240, 36, 26, 54)))
            using (Pen rim = new Pen(Color.FromArgb(255, 195, 165, 245), 2.8f) { LineJoin = LineJoin.Round }) {
                PointF[] leftW = new PointF[] {
                    new PointF(186, 132), new PointF(122, 72), new PointF(92, 106),
                    new PointF(126, 112), new PointF(108, 138), new PointF(144, 136), new PointF(176, 158)
                };
                PointF[] rightW = new PointF[] {
                    new PointF(492, 172), new PointF(568, 138), new PointF(584, 178),
                    new PointF(552, 176), new PointF(558, 204), new PointF(526, 194), new PointF(495, 206)
                };
                g.FillPolygon(wing, leftW); g.DrawPolygon(rim, leftW);
                g.FillPolygon(wing, rightW); g.DrawPolygon(rim, rightW);
            }
            Save(b, dir, "prop_bat_wings");
        }
    }
}
"@ -ReferencedAssemblies System.Drawing

Write-Host "Generating 26 high-res layered accessories in img/accessories/..."
[AccessoryGenerator]::GenerateAll($accDir)
Write-Host "Generated $((Get-ChildItem $accDir -Filter *.png).Count) accessory PNGs!"
