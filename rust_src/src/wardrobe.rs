#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessoryCategory {
    Hat,
    Glasses,
    Face,
    Neck,
    Props,
    Custom,
}

impl AccessoryCategory {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Hat => "Hats & Headwear",
            Self::Glasses => "Eyewear",
            Self::Face => "Face & Whiskers",
            Self::Neck => "Neckwear",
            Self::Props => "Desk & Aura",
            Self::Custom => "Custom PNGs",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AccessoryMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub category: AccessoryCategory,
    /// True if drawn BEHIND the cat background (e.g. wings / aura), false if on top
    pub behind_cat: bool,
    /// True if drawn UNDER raised paws so raised paws overlap naturally (e.g. neck collars & desk props)
    pub under_paws: bool,
}

pub const CATALOG: &[AccessoryMeta] = &[
    // HATS (10)
    AccessoryMeta { id: "hat_crown", name: "Royal Crown", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "hat_witch", name: "Witch Hat", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "hat_tophat", name: "Gentleman Top Hat", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "hat_halo", name: "Angel Halo", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "hat_horns", name: "Devil Horns", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "hat_headphones", name: "RGB Headphones", category: AccessoryCategory::Hat, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "hat_bow", name: "Crimson Bow", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "hat_santa", name: "Santa Hat", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "hat_sprout", name: "Leaf Sprout", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "hat_party", name: "Party Cone", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },

    // GLASSES (7)
    AccessoryMeta { id: "glasses_sunglasses", name: "Noir Sunglasses", category: AccessoryCategory::Glasses, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "glasses_thuglife", name: "Pixel Shades", category: AccessoryCategory::Glasses, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "glasses_round", name: "Gold Round Glasses", category: AccessoryCategory::Glasses, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "glasses_cyber", name: "Cyberpunk Visor", category: AccessoryCategory::Glasses, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "glasses_monocle", name: "Gold Monocle", category: AccessoryCategory::Glasses, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "glasses_hearts", name: "Heart Shades", category: AccessoryCategory::Glasses, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "glasses_eyepatch", name: "Noir Eyepatch", category: AccessoryCategory::Glasses, behind_cat: false, under_paws: true },

    // FACE (5 - Multi-select!)
    AccessoryMeta { id: "face_whiskers", name: "Silver Whiskers", category: AccessoryCategory::Face, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "face_blush", name: "Rosy Blush", category: AccessoryCategory::Face, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "face_mustache", name: "Dapper Mustache", category: AccessoryCategory::Face, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "face_bandaid", name: "Forehead Bandaid", category: AccessoryCategory::Face, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "face_star_eyes", name: "Cyan Star Eyes", category: AccessoryCategory::Face, behind_cat: false, under_paws: true },

    // NECK (4)
    AccessoryMeta { id: "neck_bell_collar", name: "Golden Bell Collar", category: AccessoryCategory::Neck, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "neck_bowtie", name: "Velvet Bowtie", category: AccessoryCategory::Neck, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "neck_gold_chain", name: "Gold Chain", category: AccessoryCategory::Neck, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "neck_scarf", name: "Cozy Winter Scarf", category: AccessoryCategory::Neck, behind_cat: false, under_paws: true },

    // PROPS & AURA (5 - Multi-select!)
    AccessoryMeta { id: "prop_coffee", name: "Hot Espresso Mug", category: AccessoryCategory::Props, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "prop_bongo_mini", name: "Golden Cat Idol", category: AccessoryCategory::Props, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "prop_sparkles", name: "Magic Sparkles", category: AccessoryCategory::Props, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "prop_music_notes", name: "Floating Notes", category: AccessoryCategory::Props, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "prop_bat_wings", name: "Noir Bat Wings", category: AccessoryCategory::Props, behind_cat: true, under_paws: true },
];

pub struct OutfitPreset {
    pub name: &'static str,
    pub hat: Option<&'static str>,
    pub glasses: Option<&'static str>,
    pub face: &'static [&'static str],
    pub neck: Option<&'static str>,
    pub props: &'static [&'static str],
}

pub const PRESETS: &[OutfitPreset] = &[
    OutfitPreset {
        name: "Classic Pure Black Cat",
        hat: None,
        glasses: None,
        face: &["face_whiskers"],
        neck: None,
        props: &[],
    },
    OutfitPreset {
        name: "Royal Noir King",
        hat: Some("hat_crown"),
        glasses: Some("glasses_sunglasses"),
        face: &["face_whiskers"],
        neck: Some("neck_gold_chain"),
        props: &["prop_bongo_mini", "prop_sparkles"],
    },
    OutfitPreset {
        name: "Pro osu! Streamer",
        hat: Some("hat_headphones"),
        glasses: Some("glasses_cyber"),
        face: &["face_whiskers", "face_star_eyes"],
        neck: None,
        props: &["prop_coffee", "prop_music_notes"],
    },
    OutfitPreset {
        name: "Midnight Witch",
        hat: Some("hat_witch"),
        glasses: Some("glasses_round"),
        face: &["face_whiskers", "face_blush"],
        neck: Some("neck_bell_collar"),
        props: &["prop_sparkles", "prop_bat_wings"],
    },
    OutfitPreset {
        name: "Dapper Gentleman",
        hat: Some("hat_tophat"),
        glasses: Some("glasses_monocle"),
        face: &["face_mustache", "face_whiskers"],
        neck: Some("neck_bowtie"),
        props: &["prop_coffee"],
    },
    OutfitPreset {
        name: "Kawaii Little Devil",
        hat: Some("hat_horns"),
        glasses: Some("glasses_hearts"),
        face: &["face_blush", "face_bandaid"],
        neck: Some("neck_bell_collar"),
        props: &["prop_bat_wings"],
    },
    OutfitPreset {
        name: "Cozy Holiday Cat",
        hat: Some("hat_santa"),
        glasses: None,
        face: &["face_blush", "face_whiskers"],
        neck: Some("neck_scarf"),
        props: &["prop_coffee", "prop_sparkles"],
    },
];
