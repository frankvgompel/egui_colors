use crate::{Theme, tokens::ThemeColor};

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

pub const BERRY: Theme = [
    ThemeColor::Gray,
    ThemeColor::Pink,
    ThemeColor::Plum,
    ThemeColor::Plum,
    ThemeColor::Crimson,
    ThemeColor::Plum,
    ThemeColor::Ruby,
    ThemeColor::Crimson,
    ThemeColor::Jade,
    ThemeColor::Jade,
    ThemeColor::Gray,
    ThemeColor::Plum,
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
    BERRY,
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
    "Berry",
];
