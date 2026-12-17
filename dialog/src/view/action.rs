//! The pills at the bottom of the popup.

use crownui::{
    ext::Kind,
    kit::use_theme,
    prelude::{
        Cx, Element, Listeners, Runtime, Semantic, Spring, Styled, View, ViewSeq, WHITE, button,
        hstack,
    },
};

use super::{
    ThemeColor,
    palette::{PopupPalette, accent_action},
    themed,
};

const HEIGHT: f32 = 48.0;
const PADDING: f32 = 16.0;
const GAP: f32 = 8.0;
/// Half a row. A pill with a label that does not fit takes a row of its own.
const MIN_WIDTH: f32 = 180.0;
const LABEL_SIZE: f32 = 17.0;
const LABEL_LEADING: f32 = 22.0 / LABEL_SIZE;
const LABEL_TRACKING: f32 = -0.272;
const HOVERED_OPACITY: f32 = 0.88;
const PRESSED_SCALE: f32 = 0.97;
const DISABLED_OPACITY: f32 = 0.4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emphasis {
    /// The answer that says yes, in the accent.
    Accent,
    Plain,
}

impl Emphasis {
    fn colors(self) -> (ThemeColor, ThemeColor) {
        match self {
            Self::Accent => (accent_action, |_| WHITE),
            Self::Plain => (
                |theme| PopupPalette::of(theme).action,
                |theme| PopupPalette::of(theme).title,
            ),
        }
    }
}

pub fn action<F: Fn(&mut Runtime) + 'static>(
    cx: &mut Cx,
    label: &str,
    emphasis: Emphasis,
    on_press: F,
) -> Element<impl Kind + use<F>> {
    let theme = use_theme(cx);
    let (fill, content) = emphasis.colors();
    button(label.to_owned())
        .focusable(true)
        .min_h(HEIGHT)
        .px(PADDING)
        .rounded(HEIGHT / 2.0)
        .grow(1.0)
        .min_w(MIN_WIDTH)
        .text_size(LABEL_SIZE)
        .leading(LABEL_LEADING)
        .tracking(LABEL_TRACKING)
        .font_medium()
        .text_center()
        .bg(themed(theme, fill))
        .text_color(themed(theme, content))
        .hover(|style| style.opacity(HOVERED_OPACITY))
        .active(|style| style.scale(PRESSED_SCALE))
        .when_disabled(|style| style.opacity(DISABLED_OPACITY))
        .transition(Spring::snappy())
        .on_click(move |cx, _| on_press(cx))
}

/// Lays the actions out from the right, so the first one, which takes the
/// focus, is the one at the right edge.
pub fn action_row(actions: impl ViewSeq + 'static) -> impl View {
    hstack(actions).flex_row_reverse().flex_wrap().gap(GAP)
}
