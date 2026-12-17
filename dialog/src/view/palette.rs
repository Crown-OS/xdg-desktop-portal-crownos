//! The colors of the "Popup" page in the CrownOS design file. The kit's dark
//! theme is the design's "Black" mode.

use crownui::{
    kit::Theme,
    prelude::{Color, rgb, rgba},
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PopupPalette {
    pub panel: Color,
    pub border: Color,
    pub title: Color,
    pub body: Color,
    pub action: Color,
}

const LIGHT: PopupPalette = PopupPalette {
    panel: rgba(0xffffffa8),
    border: rgba(0xffffffcc),
    title: rgb(0x000000),
    body: rgba(0x000000a1),
    action: rgba(0x00000021),
};

const DARK: PopupPalette = PopupPalette {
    panel: rgb(0x0f1011),
    border: rgb(0x34343a),
    title: rgb(0xf7f8f8),
    body: rgb(0xd0d6e0),
    action: rgb(0x232326),
};

/// The deep end of each named accent, and the fill the design gives an action
/// in that accent. White text is readable on each fill.
const ACCENT_ACTIONS: [(Color, Color); 6] = [
    (rgb(0x6d48e8), rgb(0x6d48e8)),
    (rgb(0x7170ff), rgb(0x6d48e8)),
    (rgb(0x2563eb), rgb(0x0868dc)),
    (rgb(0x16a34a), rgb(0x10793d)),
    (rgb(0xea580c), rgb(0xb64009)),
    (rgb(0xdb2777), rgb(0xbe185d)),
];

impl PopupPalette {
    pub const fn of(theme: &Theme) -> Self {
        if theme.mode.is_dark() { DARK } else { LIGHT }
    }
}

/// The fill of the action that says yes. A custom accent fills it as it is.
pub fn accent_action(theme: &Theme) -> Color {
    let accent = theme.accent.end;
    ACCENT_ACTIONS
        .iter()
        .find(|(end, _)| *end == accent)
        .map_or(accent, |(_, action)| *action)
}

#[cfg(test)]
mod tests {
    use crownui::kit::{GradientStops, ThemeMode};

    use super::*;

    #[test]
    fn the_default_accent_has_the_same_action_in_both_modes() {
        assert_eq!(accent_action(&Theme::light()), rgb(0x6d48e8));
        assert_eq!(accent_action(&Theme::dark()), rgb(0x6d48e8));
    }

    #[test]
    fn a_custom_accent_fills_the_action_unchanged() {
        let custom = rgb(0x123456);
        let theme = Theme::with_stops(ThemeMode::Light, GradientStops::flat(custom));
        assert_eq!(accent_action(&theme), custom);
    }
}
