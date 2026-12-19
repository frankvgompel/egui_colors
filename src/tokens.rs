use crate::color_space::LinSrgb;
use crate::{ApplyTo, apca::estimate_lc};
use egui::{self, Color32, Context, Ui};

#[allow(clippy::must_use_candidate)]
pub fn lc(rgb_txt: egui::Color32, rgb_bg: egui::Color32) -> f32 {
    estimate_lc(rgb_txt, rgb_bg)
}

/// The functional UI elements mapped to a scale
#[derive(Default, Debug, Clone, Copy)]
pub struct ColorTokens {
    pub(crate) app_background: Color32,
    pub(crate) subtle_background: Color32,
    pub(crate) ui_element_background: Color32,
    pub(crate) hovered_ui_element_background: Color32,
    pub(crate) active_ui_element_background: Color32,
    pub(crate) subtle_borders_and_separators: Color32,
    pub(crate) ui_element_border_and_focus_rings: Color32,
    pub(crate) hovered_ui_element_border: Color32,
    pub(crate) solid_backgrounds: Color32,
    pub(crate) hovered_solid_backgrounds: Color32,
    pub(crate) low_contrast_text: Color32,
    pub(crate) high_contrast_text: Color32,
    pub(crate) inverse_color: bool,
    pub(crate) on_accent: Color32,
    pub(crate) dark_mode: bool,
    pub(crate) apply_to: ApplyTo,
}

impl ColorTokens {
    #[must_use]
    pub const fn app_background(&self) -> Color32 {
        self.app_background
    }
    #[must_use]
    pub const fn subtle_background(&self) -> Color32 {
        self.subtle_background
    }
    #[must_use]
    pub const fn ui_element_background(&self) -> Color32 {
        self.ui_element_background
    }
    #[must_use]
    pub const fn hovered_ui_element_background(&self) -> Color32 {
        self.hovered_ui_element_background
    }
    #[must_use]
    pub const fn active_ui_element_background(&self) -> Color32 {
        self.active_ui_element_background
    }
    #[must_use]
    pub const fn subtle_borders_and_separators(&self) -> Color32 {
        self.subtle_borders_and_separators
    }
    #[must_use]
    pub const fn ui_element_border_and_focus_rings(&self) -> Color32 {
        self.ui_element_border_and_focus_rings
    }
    #[must_use]
    pub const fn hovered_ui_element_border(&self) -> Color32 {
        self.hovered_ui_element_border
    }
    #[must_use]
    pub const fn solid_backgrounds(&self) -> Color32 {
        self.solid_backgrounds
    }
    #[must_use]
    pub const fn hovered_solid_backgrounds(&self) -> Color32 {
        self.hovered_solid_backgrounds
    }
    #[must_use]
    pub const fn low_contrast_text(&self) -> Color32 {
        self.low_contrast_text
    }
    #[must_use]
    pub const fn high_contrast_text(&self) -> Color32 {
        self.high_contrast_text
    }
    #[must_use]
    pub const fn inverse_color(&self) -> bool {
        self.inverse_color
    }
    #[must_use]
    pub const fn on_accent(&self) -> Color32 {
        self.on_accent
    }

    pub(crate) fn color_on_accent(&mut self) {
        let lc = estimate_lc(egui::Color32::WHITE, self.solid_backgrounds);
        if lc > -46. {
            self.inverse_color = true;
            let mut hsva: egui::ecolor::Hsva = self.solid_backgrounds.into();
            hsva.s = 0.7;
            hsva.v = 0.01;
            self.on_accent = hsva.into();
        } else {
            self.on_accent = egui::Color32::WHITE;
        }
    }

    pub(crate) const fn update_schema(&mut self, i: usize, fill: Color32) {
        match i {
            0 => self.app_background = fill,
            1 => self.subtle_background = fill,
            2 => self.ui_element_background = fill,
            3 => self.hovered_ui_element_background = fill,
            4 => self.active_ui_element_background = fill,
            5 => self.subtle_borders_and_separators = fill,
            6 => self.ui_element_border_and_focus_rings = fill,
            7 => self.hovered_ui_element_border = fill,
            8 => self.solid_backgrounds = fill,
            9 => self.hovered_solid_backgrounds = fill,
            10 => self.low_contrast_text = fill,
            11 => self.high_contrast_text = fill,
            _ => {}
        }
    }
    pub(crate) const fn get_token(&self, i: usize) -> Color32 {
        match i {
            0 => self.app_background,
            1 => self.subtle_background,
            2 => self.ui_element_background,
            3 => self.hovered_ui_element_background,
            4 => self.active_ui_element_background,
            5 => self.subtle_borders_and_separators,
            6 => self.ui_element_border_and_focus_rings,
            7 => self.hovered_ui_element_border,
            8 => self.solid_backgrounds,
            9 => self.hovered_solid_backgrounds,
            10 => self.low_contrast_text,
            11 => self.high_contrast_text,
            _ => Color32::TRANSPARENT,
        }
    }

    pub(crate) fn set_ctx_visuals(&self, ctx: &Context) {
        ctx.global_style_mut(|style| self.set_egui_style(style));
    }
    pub(crate) fn set_ui_visuals(&self, ui: &mut Ui) {
        self.set_egui_style(ui.style_mut());
    }

    pub fn set_egui_style(&self, style: &mut egui::style::Style) {
        let shadow = if self.dark_mode {
            Color32::from_black_alpha(96)
        } else {
            Color32::from_black_alpha(25)
        };
        if self.apply_to != ApplyTo::ExtraScale {
            style.visuals.text_cursor.stroke.color = self.low_contrast_text;
            style.visuals.selection.bg_fill = self.solid_backgrounds;
            style.visuals.selection.stroke.color = self.on_accent;
            style.visuals.widgets.noninteractive.weak_bg_fill = self.subtle_background;
            style.visuals.widgets.noninteractive.bg_fill = self.subtle_background;
            style.visuals.widgets.noninteractive.bg_stroke.color =
                self.subtle_borders_and_separators; // separators, indentation lines
            style.visuals.widgets.noninteractive.fg_stroke.color = self.low_contrast_text; // normal text color;
            style.visuals.widgets.inactive.weak_bg_fill = self.ui_element_background; // button background
            style.visuals.widgets.inactive.bg_fill = self.ui_element_background; // checkbox background
            style.visuals.widgets.inactive.bg_stroke.color = self.ui_element_background;
            style.visuals.widgets.inactive.fg_stroke.color = self.low_contrast_text; // button text
            style.visuals.widgets.hovered.weak_bg_fill = self.hovered_ui_element_background;
            style.visuals.widgets.hovered.bg_fill = self.hovered_ui_element_background;
            style.visuals.widgets.hovered.bg_stroke.color = self.hovered_ui_element_border; // e.g. hover over window edge or button
            style.visuals.widgets.hovered.fg_stroke.color = self.high_contrast_text;
            style.visuals.widgets.active.weak_bg_fill = self.active_ui_element_background;
            style.visuals.widgets.active.bg_fill = self.active_ui_element_background;
            style.visuals.widgets.active.bg_stroke.color = self.ui_element_border_and_focus_rings;
            style.visuals.widgets.active.fg_stroke.color = self.high_contrast_text;
            style.visuals.widgets.open.weak_bg_fill = self.active_ui_element_background;
            style.visuals.widgets.open.bg_fill = self.active_ui_element_background;
            style.visuals.widgets.open.bg_stroke.color = self.ui_element_border_and_focus_rings;
            style.visuals.widgets.open.fg_stroke.color = self.high_contrast_text;
            style.visuals.extreme_bg_color = self.app_background; // e.g. TextEdit background
            style.visuals.faint_bg_color = self.app_background; // striped grid is originally from_additive_luminance(5)
            style.visuals.code.bg_color = self.ui_element_background;
            style.visuals.window_fill = self.subtle_background;
            style.visuals.window_stroke.color = self.subtle_borders_and_separators;
            style.visuals.panel_fill = self.subtle_background;
            style.visuals.hyperlink_color = self.hovered_solid_backgrounds;
            style.visuals.window_shadow.color = shadow;
        }
    }
}

/// A theme is basically a `[ThemeColor; 12]`.
///
/// # Examples
/// ```
/// use egui_colors::tokens::ThemeColor;
/// let mut my_theme = [ThemeColor::Indigo; 12];
/// my_theme[11] = ThemeColor::Custom([23, 45, 77]);
/// ```
#[derive(Default, Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum ThemeColor {
    #[default]
    Gray,
    EguiBlue,
    Tomato,
    Red,
    Ruby,
    Crimson,
    Pink,
    Plum,
    Purple,
    Violet,
    Iris,
    Indigo,
    Blue,
    Cyan,
    Teal,
    Jade,
    Green,
    Grass,
    Brown,
    Bronze,
    Gold,
    Orange,
    Custom([u8; 3]),
    /// A custom base colour per mode: `CustomPair(light, dark)`.
    CustomPair([u8; 3], [u8; 3]),
}

impl ThemeColor {
    pub(crate) fn get_srgb(self, dark_mode: bool) -> LinSrgb {
        LinSrgb::into_linear(self.rgb_in(dark_mode))
    }
    /// Returns the rgb values of this preset; for a `CustomPair` the light one.
    ///
    /// Useful for example if you want to serialize the color theme.
    #[must_use]
    pub const fn rgb(&self) -> [u8; 3] {
        self.rgb_in(false)
    }
    /// Returns the rgb values this preset uses in light or dark mode.
    #[must_use]
    pub const fn rgb_in(&self, dark_mode: bool) -> [u8; 3] {
        match *self {
            Self::Gray => [117, 117, 117],
            Self::EguiBlue => [0, 109, 143],
            Self::Tomato => [229, 77, 46],
            Self::Red => [229, 72, 77],
            Self::Ruby => [229, 70, 102],
            Self::Crimson => [233, 61, 130],
            Self::Pink => [214, 64, 159],
            Self::Plum => [171, 74, 186],
            Self::Purple => [142, 78, 198],
            Self::Violet => [110, 86, 207],
            Self::Iris => [91, 91, 214],
            Self::Indigo => [62, 99, 214],
            Self::Blue => [0, 144, 255],
            Self::Cyan => [0, 162, 199],
            Self::Teal => [18, 165, 148],
            Self::Jade => [41, 163, 131],
            Self::Green => [48, 164, 108],
            Self::Grass => [70, 167, 88],
            Self::Brown => [173, 127, 88],
            Self::Bronze => [161, 128, 114],
            Self::Gold => [151, 131, 101],
            Self::Orange => [247, 107, 21],
            Self::Custom(rgb) => rgb,
            Self::CustomPair(light, dark) => {
                if dark_mode {
                    dark
                } else {
                    light
                }
            }
        }
    }

    #[allow(clippy::must_use_candidate)]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Gray => "Gray",
            Self::EguiBlue => "EguiBlue",
            Self::Tomato => "Tomato",
            Self::Red => "Red",
            Self::Ruby => "Ruby",
            Self::Crimson => "Crimson",
            Self::Pink => "Pink",
            Self::Plum => "Plum",
            Self::Purple => "Purple",
            Self::Violet => "Violet",
            Self::Iris => "Iris",
            Self::Indigo => "Indigo",
            Self::Blue => "Blue",
            Self::Cyan => "Cyan",
            Self::Teal => "Teal",
            Self::Jade => "Jade",
            Self::Green => "Green",
            Self::Grass => "Grass",
            Self::Brown => "Brown",
            Self::Bronze => "Bronze",
            Self::Gold => "Gold",
            Self::Orange => "Orange",
            Self::Custom(_) => "Custom",
            Self::CustomPair(..) => "Custom pair",
        }
    }
}
