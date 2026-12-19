use crate::{
    Theme,
    tokens::ThemeColor::{self, CustomPair},
};

pub const VERMILLION: Theme = [
    ThemeColor::Gold,
    ThemeColor::Gold,
    ThemeColor::Gold,
    ThemeColor::Gray,
    ThemeColor::Gray,
    ThemeColor::Gray,
    ThemeColor::Cyan,
    ThemeColor::Cyan,
    ThemeColor::Custom([232, 67, 0]),
    ThemeColor::Custom([232, 67, 0]),
    ThemeColor::Gray,
    ThemeColor::Cyan,
];

pub const EGUI_THEME: Theme = [
    ThemeColor::Gray,
    ThemeColor::Gray,
    ThemeColor::Gray,
    ThemeColor::Gray,
    ThemeColor::Gray,
    ThemeColor::Gray,
    ThemeColor::Gray,
    ThemeColor::Gray,
    ThemeColor::EguiBlue,
    ThemeColor::EguiBlue,
    ThemeColor::Gray,
    ThemeColor::Gray,
];

pub const OFFICE_GRAY: Theme = [
    ThemeColor::Custom([140, 149, 138]),
    ThemeColor::Custom([140, 149, 138]),
    ThemeColor::Custom([140, 149, 138]),
    ThemeColor::Custom([122, 166, 168]),
    ThemeColor::Gray,
    ThemeColor::Custom([122, 166, 168]),
    ThemeColor::Custom([122, 166, 168]),
    ThemeColor::Custom([122, 166, 168]),
    ThemeColor::Custom([59, 71, 97]),
    ThemeColor::Custom([59, 71, 97]),
    ThemeColor::Custom([185, 178, 168]),
    ThemeColor::Custom([185, 178, 168]),
];

pub const INDIGO_JADE: Theme = [
    ThemeColor::Gray,
    ThemeColor::Gray,
    ThemeColor::Indigo,
    ThemeColor::Gray,
    ThemeColor::Gray,
    ThemeColor::Gray,
    ThemeColor::Gray,
    ThemeColor::Jade,
    ThemeColor::Jade,
    ThemeColor::Jade,
    ThemeColor::Gray,
    ThemeColor::Gray,
];

pub const GRASS_BRONZE: Theme = [
    ThemeColor::Gray,
    ThemeColor::Gray,
    ThemeColor::Grass,
    ThemeColor::Bronze,
    ThemeColor::Bronze,
    ThemeColor::Gray,
    ThemeColor::Gray,
    ThemeColor::Green,
    ThemeColor::Bronze,
    ThemeColor::Bronze,
    ThemeColor::Gray,
    ThemeColor::Gray,
];

pub const WARM: Theme = [
    ThemeColor::Gray,
    ThemeColor::Gray,
    ThemeColor::Orange,
    ThemeColor::Gold,
    ThemeColor::Gold,
    ThemeColor::Gold,
    ThemeColor::Red,
    ThemeColor::Red,
    ThemeColor::Gold,
    ThemeColor::Gold,
    ThemeColor::Gray,
    ThemeColor::Teal,
];

pub const COOL: Theme = [
    ThemeColor::Gray,
    ThemeColor::Indigo,
    ThemeColor::Indigo,
    ThemeColor::Iris,
    ThemeColor::Indigo,
    ThemeColor::Gray,
    ThemeColor::Iris,
    ThemeColor::Indigo,
    ThemeColor::Blue,
    ThemeColor::Indigo,
    ThemeColor::Orange,
    ThemeColor::Gray,
];

pub const SEVENTIES: Theme = [
    ThemeColor::Custom([95, 78, 163]),
    ThemeColor::Pink,
    ThemeColor::Pink,
    ThemeColor::Custom([95, 78, 163]),
    ThemeColor::Custom([95, 78, 163]),
    ThemeColor::Custom([254, 180, 0]),
    ThemeColor::Custom([95, 78, 163]),
    ThemeColor::Custom([95, 78, 163]),
    ThemeColor::Custom([254, 180, 0]),
    ThemeColor::Custom([254, 180, 0]),
    ThemeColor::Gray,
    ThemeColor::Gray,
];

pub const LAGOON: Theme = [
    ThemeColor::Cyan,
    ThemeColor::Cyan,
    ThemeColor::Teal,
    ThemeColor::Cyan,
    ThemeColor::Teal,
    ThemeColor::Teal,
    ThemeColor::Cyan,
    ThemeColor::Teal,
    ThemeColor::Tomato,
    ThemeColor::Tomato,
    ThemeColor::Gray,
    ThemeColor::Teal,
];

pub const NORDIC: Theme = [
    ThemeColor::Gray,
    ThemeColor::Blue,
    ThemeColor::Indigo,
    ThemeColor::Gray,
    ThemeColor::Blue,
    ThemeColor::Gray,
    ThemeColor::Indigo,
    ThemeColor::Blue,
    ThemeColor::Custom([214, 64, 64]),
    ThemeColor::Custom([214, 64, 64]),
    ThemeColor::Gray,
    ThemeColor::Indigo,
];

const MYSTIC_VIOLET: [u8; 3] = [76, 42, 133];
const ICY_AQUA: [u8; 3] = [188, 237, 246];

const BG: ThemeColor = CustomPair([155, 137, 164], [225, 135, 255]); // canvas, panel, card, chip
const LINE: ThemeColor = CustomPair([147, 142, 151], [35, 15, 40]);
const BORDER: ThemeColor = CustomPair([3, 1, 6], [179, 152, 195]);
const ACCENT: ThemeColor = CustomPair(MYSTIC_VIOLET, ICY_AQUA);
const LINK: ThemeColor = CustomPair([84, 48, 146], [168, 177, 243]);
const TEXT_SOFT: ThemeColor = CustomPair([94, 78, 102], [161, 143, 178]);
const TEXT: ThemeColor = CustomPair([114, 0, 143], [215, 200, 230]);

pub const BLACKCURRANT: Theme = [
    BG, BG, BG, BG, BG, LINE, BORDER, BORDER, ACCENT, LINK, TEXT_SOFT, TEXT,
];

pub const THEMES: [Theme; 11] = [
    EGUI_THEME,
    INDIGO_JADE,
    GRASS_BRONZE,
    WARM,
    COOL,
    SEVENTIES,
    OFFICE_GRAY,
    VERMILLION,
    LAGOON,
    NORDIC,
    BLACKCURRANT,
];

pub(crate) const LABELS: [&str; 12] = [
    "app background",
    "subtle background",
    "ui element background",
    "hovered ui element background",
    "active ui element background",
    "subtle borders and separators",
    "ui element border and focus rings",
    "hovered ui element border",
    "solid backgrounds",
    "hovered solid backgrounds",
    "low contrast text",
    "high contrast text",
];

pub(crate) const THEME_NAMES: [&str; 11] = [
    "Egui",
    "Indigo/jade",
    "Grass/bronze",
    "Warm",
    "Cool",
    "Seventies",
    "Office Gray",
    "Vermillion",
    "Lagoon",
    "Nordic",
    "Blackcurrant",
];
