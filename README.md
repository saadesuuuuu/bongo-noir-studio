# Bongo Noir Studio (Rust Edition)

A high-resolution **2K (`2448×1416`, 4× super-resolution) Pitch-Black Bongo Cat** desktop overlay rebuilt from scratch in **Rust** (`eframe` / `egui` + lightweight OpenGL `glow` + Win32 global input hooks), featuring ultra-clean anti-aliased edges, a high-contrast white studio desk, and an in-app **Wardrobe Studio & Settings Drawer** so you never have to edit `config.json` manually.

## Key Features

- **Pitch-Black Cat + High-Contrast White Desk (`2448×1416` 2K):**
  - Pure black cat (`#050507`) with luminous golden eyes, smooth anti-aliased vector-clean contours (zero jagged cut marks or halos), and high-contrast rose toe beans.
  - Clean white desk surface (`#FAFBFE`) so mechanical keyboards, drawing tablets, gaming mice, Taiko drums, and Mania lanes stand out clearly.
- **31 Layered Accessories & 7 Instant Outfit Presets:**
  - **Hats & Headwear (10):** Royal Crown, Witch Hat, Gentleman Top Hat, Angel Halo, Devil Horns, RGB Headphones, Satin Bow, Santa Hat, Leaf Sprout, Party Hat.
  - **Eyewear (7):** Noir Sunglasses, Pixel Deal-With-It, Round Gold Glasses, Cyberpunk Visor, Aristocrat Monocle, Heart Shades, Eyepatch.
  - **Face & Cheeks (5, multi-select):** Silver Whiskers, Kawaii Blush, Handlebar Mustache, Forehead Bandaid, Cyan Star Pupils.
  - **Neckwear (4):** Golden Bell Collar, Velvet Bowtie, Gold Chain, Cozy Scarf.
  - **Desk & Aura Props (5, multi-select):** Espresso Mug, Golden Cat Idol, Floating Sparkles, Rhythm Notes, Noir Bat Wings.
- **Professional Studio UI (Zero Config Editing):**
  - Right-click anywhere or press `Tab` / `F1` to open **Bongo Noir Studio**.
  - Custom vector iconography, live cropped accessory thumbnail cards, interactive 1-click keybind recorder, device offset/scale sliders, Always-on-Top toggle, and OBS Chroma Key presets.
- **Full 4-Mode osu! Support + Global Background Input:**
  - Supports **osu! Standard** (Mouse & Tablet with Kuvster's procedural Bezier arm physics), **osu!taiko**, **osu!catch**, and **osu!mania** (4K & 7K).

## Building from Source

```powershell
cd rust_src
cargo build --release
copy target\release\bongo.exe ..\bongo.exe
```

## Controls

- **Right-Click** / **`Tab`** / **`F1`**: Open or close Bongo Noir Studio
- **`Ctrl + R`**: Hot-reload `config.json` and `img/` textures
