#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessoryCategory {
    Hat,
    Glasses,
    Face,
    Neck,
    Props,
}

impl AccessoryCategory {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Hat => "Topi & Kepala",
            Self::Glasses => "Kacamata",
            Self::Face => "Wajah & Kumis",
            Self::Neck => "Kalung & Dasi",
            Self::Props => "Meja & Aura",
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
    AccessoryMeta { id: "hat_crown", name: "Mahkota Raja", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "hat_witch", name: "Topi Penyihir", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "hat_tophat", name: "Topi Gentleman", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "hat_halo", name: "Halo Malaikat", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "hat_horns", name: "Tanduk Iblis", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "hat_headphones", name: "Headset RGB", category: AccessoryCategory::Hat, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "hat_bow", name: "Pita Merah", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "hat_santa", name: "Topi Santa", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "hat_sprout", name: "Tunas Daun", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "hat_party", name: "Topi Pesta", category: AccessoryCategory::Hat, behind_cat: false, under_paws: false },

    // GLASSES (7)
    AccessoryMeta { id: "glasses_sunglasses", name: "Sunglasses Noir", category: AccessoryCategory::Glasses, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "glasses_thuglife", name: "Pixel Thug Life", category: AccessoryCategory::Glasses, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "glasses_round", name: "Kacamata Bulat Emas", category: AccessoryCategory::Glasses, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "glasses_cyber", name: "Visor Cyberpunk", category: AccessoryCategory::Glasses, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "glasses_monocle", name: "Monokel Bangsawan", category: AccessoryCategory::Glasses, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "glasses_hearts", name: "Kacamata Hati", category: AccessoryCategory::Glasses, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "glasses_eyepatch", name: "Penutup Mata Bajak Laut", category: AccessoryCategory::Glasses, behind_cat: false, under_paws: true },

    // FACE (5 - Multi-select!)
    AccessoryMeta { id: "face_whiskers", name: "Kumis Kucing Perak", category: AccessoryCategory::Face, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "face_blush", name: "Pipi Merona Kawaii", category: AccessoryCategory::Face, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "face_mustache", name: "Kumis Gentleman", category: AccessoryCategory::Face, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "face_bandaid", name: "Plester Dahi", category: AccessoryCategory::Face, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "face_star_eyes", name: "Mata Bintang Cyan", category: AccessoryCategory::Face, behind_cat: false, under_paws: true },

    // NECK (4)
    AccessoryMeta { id: "neck_bell_collar", name: "Kalung Lonceng Emas", category: AccessoryCategory::Neck, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "neck_bowtie", name: "Dasi Kupu-Kupu", category: AccessoryCategory::Neck, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "neck_gold_chain", name: "Kalung Rantai Emas", category: AccessoryCategory::Neck, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "neck_scarf", name: "Syal Musim Dingin", category: AccessoryCategory::Neck, behind_cat: false, under_paws: true },

    // PROPS & AURA (5 - Multi-select!)
    AccessoryMeta { id: "prop_coffee", name: "Kopi Hangat di Meja", category: AccessoryCategory::Props, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "prop_bongo_mini", name: "Patung Kucing Emas", category: AccessoryCategory::Props, behind_cat: false, under_paws: true },
    AccessoryMeta { id: "prop_sparkles", name: "Kilau Bintang Ajaib", category: AccessoryCategory::Props, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "prop_music_notes", name: "Nada Musik Melayang", category: AccessoryCategory::Props, behind_cat: false, under_paws: false },
    AccessoryMeta { id: "prop_bat_wings", name: "Sayap Kelelawar Noir", category: AccessoryCategory::Props, behind_cat: true, under_paws: true },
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
        name: "Polos (Kucing Hitam Murni)",
        hat: None,
        glasses: None,
        face: &["face_whiskers"],
        neck: None,
        props: &[],
    },
    OutfitPreset {
        name: "Raja Kucing Noir",
        hat: Some("hat_crown"),
        glasses: Some("glasses_sunglasses"),
        face: &["face_whiskers"],
        neck: Some("neck_gold_chain"),
        props: &["prop_bongo_mini", "prop_sparkles"],
    },
    OutfitPreset {
        name: "Pro Gamer osu!",
        hat: Some("hat_headphones"),
        glasses: Some("glasses_cyber"),
        face: &["face_whiskers", "face_star_eyes"],
        neck: None,
        props: &["prop_coffee", "prop_music_notes"],
    },
    OutfitPreset {
        name: "Penyihir Tengah Malam",
        hat: Some("hat_witch"),
        glasses: Some("glasses_round"),
        face: &["face_whiskers", "face_blush"],
        neck: Some("neck_bell_collar"),
        props: &["prop_sparkles", "prop_bat_wings"],
    },
    OutfitPreset {
        name: "Gentleman Mafia",
        hat: Some("hat_tophat"),
        glasses: Some("glasses_monocle"),
        face: &["face_mustache", "face_whiskers"],
        neck: Some("neck_bowtie"),
        props: &["prop_coffee"],
    },
    OutfitPreset {
        name: "Iblis Kecil Kawaii",
        hat: Some("hat_horns"),
        glasses: Some("glasses_hearts"),
        face: &["face_blush", "face_bandaid"],
        neck: Some("neck_bell_collar"),
        props: &["prop_bat_wings"],
    },
    OutfitPreset {
        name: "Kucing Natal Cozy",
        hat: Some("hat_santa"),
        glasses: None,
        face: &["face_blush", "face_whiskers"],
        neck: Some("neck_scarf"),
        props: &["prop_coffee", "prop_sparkles"],
    },
];
