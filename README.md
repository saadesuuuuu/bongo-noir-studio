# Bongo Noir Studio (Rust Edition)

<img width="828" height="510" alt="image" src="https://github.com/user-attachments/assets/1f08dec8-7071-4fe2-8a90-c1b5900cc148" />
<img width="830" height="516" alt="image" src="https://github.com/user-attachments/assets/d3c43c31-7e50-4a49-ae07-cc66957d8797" />
<img width="831" height="510" alt="image" src="https://github.com/user-attachments/assets/d7a5b45d-4dad-4f18-bff2-86fca8900e77" />
<img width="833" height="508" alt="image" src="https://github.com/user-attachments/assets/6c4a6693-8746-4402-a43c-57cb9ccaebd0" />

A high-resolution **2x HD (`1224×708`) Pitch-Black Bongo Cat** desktop overlay rebuilt from scratch in **Rust** (`eframe` / `egui` + `wgpu` / `glow` + Win32 global input hooks), featuring a high-contrast white studio desk and an in-app **Studio Wardrobe & Settings Drawer** so you never have to edit `config.json` manually.

## Key Features

- **Pitch-Black Cat + High-Contrast White Desk (`1224×708` 2x HD):**
  - Pure black cat (`#050507`) with luminous golden eyes, crisp vector-sharp contours, and high-contrast rose toe beans.
  - Clean white desk surface (`#F9FAFD`) so mechanical keyboards, drawing tablets, gaming mice, Taiko drums, and Mania lanes stand out clearly.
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
