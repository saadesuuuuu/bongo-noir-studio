use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolutionConfig {
    #[serde(default)]
    pub letterboxing: bool,
    #[serde(default = "default_res_w")]
    pub width: i32,
    #[serde(default = "default_res_h")]
    pub height: i32,
    #[serde(rename = "horizontalPosition", default)]
    pub horizontal_position: i32,
    #[serde(rename = "verticalPosition", default)]
    pub vertical_position: i32,
}

fn default_res_w() -> i32 { 1920 }
fn default_res_h() -> i32 { 1080 }

impl Default for ResolutionConfig {
    fn default() -> Self {
        Self {
            letterboxing: false,
            width: 1920,
            height: 1080,
            horizontal_position: 0,
            vertical_position: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecorationConfig {
    #[serde(rename = "leftHanded", default)]
    pub left_handed: bool,
    #[serde(default = "default_bg_rgb")]
    pub rgb: Vec<u8>,
    #[serde(rename = "offsetX", default = "default_offset_x")]
    pub offset_x: Vec<i32>,
    #[serde(rename = "offsetY", default = "default_offset_y")]
    pub offset_y: Vec<i32>,
    #[serde(default = "default_scalar")]
    pub scalar: Vec<f32>,
}

fn default_bg_rgb() -> Vec<u8> { vec![18, 20, 28] }
fn default_offset_x() -> Vec<i32> { vec![0, 11] }
fn default_offset_y() -> Vec<i32> { vec![0, -65] }
fn default_scalar() -> Vec<f32> { vec![1.0, 1.0] }

impl Default for DecorationConfig {
    fn default() -> Self {
        Self {
            left_handed: false,
            rgb: default_bg_rgb(),
            offset_x: default_offset_x(),
            offset_y: default_offset_y(),
            scalar: default_scalar(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsuConfig {
    #[serde(default)]
    pub mouse: bool,
    #[serde(rename = "toggleSmoke", default)]
    pub toggle_smoke_bool: bool,
    #[serde(default = "default_noir_paw")]
    pub paw: Vec<u8>,
    #[serde(rename = "pawEdge", default = "default_noir_paw_edge")]
    pub paw_edge: Vec<u8>,
    #[serde(default = "default_key1")]
    pub key1: Vec<i32>,
    #[serde(default = "default_key2")]
    pub key2: Vec<i32>,
    #[serde(default = "default_smoke_key")]
    pub smoke: Vec<i32>,
    #[serde(rename = "togglesmoke", default)]
    pub legacy_togglesmoke: Vec<i32>,
    #[serde(default = "default_wave_key")]
    pub wave: Vec<i32>,
}

fn default_noir_paw() -> Vec<u8> { vec![5, 5, 7] }
fn default_noir_paw_edge() -> Vec<u8> { vec![228, 230, 238] }
fn default_key1() -> Vec<i32> { vec![65] }
fn default_key2() -> Vec<i32> { vec![68] }
fn default_smoke_key() -> Vec<i32> { vec![67] }
fn default_wave_key() -> Vec<i32> { vec![86] }

impl Default for OsuConfig {
    fn default() -> Self {
        Self {
            mouse: false,
            toggle_smoke_bool: false,
            paw: default_noir_paw(),
            paw_edge: default_noir_paw_edge(),
            key1: default_key1(),
            key2: default_key2(),
            smoke: default_smoke_key(),
            legacy_togglesmoke: Vec::new(),
            wave: default_wave_key(),
        }
    }
}

impl OsuConfig {
    pub fn effective_smoke_keys(&self) -> &[i32] {
        if !self.smoke.is_empty() {
            &self.smoke
        } else {
            &self.legacy_togglesmoke
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaikoConfig {
    #[serde(rename = "leftCentre", default = "default_taiko_lc")]
    pub left_centre: Vec<i32>,
    #[serde(rename = "rightCentre", default = "default_taiko_rc")]
    pub right_centre: Vec<i32>,
    #[serde(rename = "leftRim", default = "default_taiko_lr")]
    pub left_rim: Vec<i32>,
    #[serde(rename = "rightRim", default = "default_taiko_rr")]
    pub right_rim: Vec<i32>,
}

fn default_taiko_lc() -> Vec<i32> { vec![88] }
fn default_taiko_rc() -> Vec<i32> { vec![67] }
fn default_taiko_lr() -> Vec<i32> { vec![90] }
fn default_taiko_rr() -> Vec<i32> { vec![86] }

impl Default for TaikoConfig {
    fn default() -> Self {
        Self {
            left_centre: default_taiko_lc(),
            right_centre: default_taiko_rc(),
            left_rim: default_taiko_lr(),
            right_rim: default_taiko_rr(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatchConfig {
    #[serde(default = "default_catch_l")]
    pub left: Vec<i32>,
    #[serde(default = "default_catch_r")]
    pub right: Vec<i32>,
    #[serde(default = "default_catch_dash")]
    pub dash: Vec<i32>,
}

fn default_catch_l() -> Vec<i32> { vec![37] }
fn default_catch_r() -> Vec<i32> { vec![39] }
fn default_catch_dash() -> Vec<i32> { vec![16] }

impl Default for CatchConfig {
    fn default() -> Self {
        Self {
            left: default_catch_l(),
            right: default_catch_r(),
            dash: default_catch_dash(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManiaConfig {
    #[serde(rename = "4K", default = "default_true")]
    pub is_4k: bool,
    #[serde(rename = "key4K", default = "default_k4")]
    pub key_4k: Vec<i32>,
    #[serde(rename = "key7K", default = "default_k7")]
    pub key_7k: Vec<i32>,
}

fn default_true() -> bool { true }
fn default_k4() -> Vec<i32> { vec![68, 70, 74, 75] }
fn default_k7() -> Vec<i32> { vec![83, 68, 70, 32, 74, 75, 76] }

impl Default for ManiaConfig {
    fn default() -> Self {
        Self {
            is_4k: true,
            key_4k: default_k4(),
            key_7k: default_k7(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MousePawConfig {
    #[serde(rename = "pawStartingPoint", default = "default_paw_start")]
    pub paw_starting_point: [f64; 2],
    #[serde(rename = "pawEndingPoint", default = "default_paw_end")]
    pub paw_ending_point: [f64; 2],
}

fn default_paw_start() -> [f64; 2] { [211.0, 159.0] }
fn default_paw_end() -> [f64; 2] { [258.0, 228.0] }

impl Default for MousePawConfig {
    fn default() -> Self {
        Self {
            paw_starting_point: default_paw_start(),
            paw_ending_point: default_paw_end(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomAccessoryState {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_custom_x")]
    pub x: f32,
    #[serde(default = "default_custom_y")]
    pub y: f32,
    #[serde(default = "default_custom_scale")]
    pub scale: f32,
    #[serde(default)]
    pub rotation_deg: f32,
}

fn default_custom_x() -> f32 { 382.0 }
fn default_custom_y() -> f32 { 62.0 }
fn default_custom_scale() -> f32 { 0.72 }

impl Default for CustomAccessoryState {
    fn default() -> Self {
        Self {
            enabled: false,
            x: default_custom_x(),
            y: default_custom_y(),
            scale: default_custom_scale(),
            rotation_deg: 17.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WardrobeConfig {
    /// Single active hat ID (or None)
    #[serde(default)]
    pub hat: Option<String>,
    /// Single active glasses ID (or None)
    #[serde(default)]
    pub glasses: Option<String>,
    /// Multi-toggle face items (blush, whiskers, mustache, bandaid, star_eyes)
    #[serde(default = "default_face_items")]
    pub face: BTreeSet<String>,
    /// Single active neck item (bowtie, bell_collar, gold_chain, scarf)
    #[serde(default)]
    pub neck: Option<String>,
    /// Multi-toggle desk & aura props (coffee, bongo_mini, sparkles, music_notes, bat_wings)
    #[serde(default)]
    pub props: BTreeSet<String>,
    /// Fine-tune accessory global offset & scale from UI
    #[serde(default)]
    pub offset_x: f32,
    #[serde(default)]
    pub offset_y: f32,
    #[serde(default = "default_acc_scale")]
    pub scale: f32,
    /// Window Always-On-Top toggle
    #[serde(default)]
    pub always_on_top: bool,
    /// Chroma key / Streamer background preset
    #[serde(default)]
    pub chroma_mode: u8, // 0 = Noir Dark, 1 = Pure Black, 2 = Chroma Green, 3 = Chroma Magenta
    /// Active character skin: 0 = Noir Black Cat, 1 = Purple Halo Cat
    #[serde(default)]
    pub character: u8,
    /// Auto-scanned custom PNG overlays from img/accessories/custom/
    #[serde(default)]
    pub custom_items: BTreeMap<String, CustomAccessoryState>,
}

fn default_face_items() -> BTreeSet<String> {
    let mut s = BTreeSet::new();
    s.insert("face_whiskers".to_string());
    s
}
fn default_acc_scale() -> f32 { 1.0 }

impl Default for WardrobeConfig {
    fn default() -> Self {
        Self {
            hat: Some("hat_crown".to_string()),
            glasses: None,
            face: default_face_items(),
            neck: Some("neck_bell_collar".to_string()),
            props: BTreeSet::new(),
            offset_x: 0.0,
            offset_y: 0.0,
            scale: 1.0,
            always_on_top: false,
            chroma_mode: 0,
            character: 0,
            custom_items: BTreeMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BongoConfig {
    #[serde(default = "default_mode")]
    pub mode: u8,
    #[serde(default)]
    pub resolution: ResolutionConfig,
    #[serde(default)]
    pub decoration: DecorationConfig,
    #[serde(default)]
    pub osu: OsuConfig,
    #[serde(default)]
    pub taiko: TaikoConfig,
    #[serde(default)]
    pub catch: CatchConfig,
    #[serde(default)]
    pub mania: ManiaConfig,
    #[serde(rename = "mousePaw", default)]
    pub mouse_paw: MousePawConfig,
    #[serde(default)]
    pub wardrobe: WardrobeConfig,
    #[serde(default)]
    pub noir_migrated: bool,
    #[serde(default)]
    pub noir_v2_pitch_black: bool,
}

fn default_mode() -> u8 { 1 }

impl Default for BongoConfig {
    fn default() -> Self {
        Self {
            mode: 1,
            resolution: ResolutionConfig::default(),
            decoration: DecorationConfig::default(),
            osu: OsuConfig::default(),
            taiko: TaikoConfig::default(),
            catch: CatchConfig::default(),
            mania: ManiaConfig::default(),
            mouse_paw: MousePawConfig::default(),
            wardrobe: WardrobeConfig::default(),
            noir_migrated: true,
            noir_v2_pitch_black: true,
        }
    }
}

impl BongoConfig {
    pub fn load_or_create(path: &Path) -> Self {
        if let Ok(raw) = fs::read_to_string(path) {
            if let Ok(mut cfg) = serde_json::from_str::<BongoConfig>(&raw) {
                if !cfg.noir_v2_pitch_black {
                    if cfg.decoration.rgb == vec![255, 255, 255] || cfg.decoration.rgb == vec![14, 15, 22] {
                        cfg.decoration.rgb = vec![18, 20, 28];
                    }
                    if cfg.osu.paw == vec![255, 255, 255] || cfg.osu.paw == vec![20, 20, 27] {
                        cfg.osu.paw = vec![5, 5, 7];
                        cfg.osu.paw_edge = vec![228, 230, 238];
                    }
                    if cfg.osu.smoke.is_empty() && !cfg.osu.legacy_togglesmoke.is_empty() {
                        cfg.osu.smoke = cfg.osu.legacy_togglesmoke.clone();
                    }
                    cfg.noir_migrated = true;
                    cfg.noir_v2_pitch_black = true;
                    let _ = cfg.save(path);
                }
                return cfg;
            }
        }
        let cfg = BongoConfig::default();
        let _ = cfg.save(path);
        cfg
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }
}
