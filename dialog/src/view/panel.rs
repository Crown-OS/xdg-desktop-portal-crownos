//! The popup's card: a frosted plate with a fine rim and soft shadows. Its
//! first control takes the focus when it opens.

use crownui::{
    ext::{Kind, NodeId},
    kit::{INTER_FAMILY, use_theme},
    prelude::{
        Color, Cx, Element, Material, MaterialBlur, MaterialShadow, Role, Semantic, Shadow, Spring,
        Styled, TRANSPARENT, Vector, View, ViewSeq, bind, rgba, vstack,
    },
};

use super::{palette::PopupPalette, themed};

const WIDTH: f32 = 400.0;
const RADIUS: f32 = 33.0;
const RIM_WIDTH: f32 = 0.75;
const PADDING: f32 = 16.0;
const PADDING_TOP: f32 = 22.0;
const SECTION_GAP: f32 = 18.0;
const BACKDROP_BLUR: f32 = 12.0;
const OUTLINE_WIDTH: f32 = 0.5;
const OUTLINE: Color = rgba(0x00000033);
const CONTACT_SHADOW: Color = rgba(0x0000000b);
const CONTACT_SHADOW_BLUR: f32 = 6.0;
const CONTACT_SHADOW_OFFSET: f32 = 2.0;
const AMBIENT_SHADOW: Color = rgba(0x0000001f);
const AMBIENT_SHADOW_BLUR: f32 = 32.0;
const AMBIENT_SHADOW_OFFSET: f32 = 10.0;
const APPEAR_SCALE: f32 = 0.96;

pub struct PanelKind<C> {
    content: C,
}

impl<C: ViewSeq + 'static> Kind for PanelKind<C> {
    const NAME: &'static str = "popup_panel";

    fn mount(self, cx: &mut Cx, node: NodeId) {
        let plate = plate(cx);
        cx.set_children(node, (plate, self.content));
        if let Some(target) = first_focusable(cx, node) {
            cx.request_focus(target);
        }
    }
}

pub fn panel<C: ViewSeq + 'static>(content: C) -> Element<PanelKind<C>> {
    Element::new(PanelKind { content })
        .role(Role::Dialog)
        .flex_col()
        .relative()
        .w(WIDTH)
        .shrink(0.0)
        .gap(SECTION_GAP)
        .p(PADDING)
        .pt(PADDING_TOP)
        .rounded(RADIUS)
        .font_family(INTER_FAMILY)
        .enter(|style| style.opacity(0.0).scale(APPEAR_SCALE))
        .transition(Spring::snappy())
}

/// A node of its own, so the rim takes no room from the content. The
/// compositor cuts the plate and all that is drawn in its corners, so it also
/// draws the wide shadow. Without blur behind it the plate is opaque, and the
/// text stays readable.
fn plate(cx: &mut Cx) -> impl View + use<> {
    let theme = use_theme(cx);
    let capabilities = cx.platform_capabilities();
    let fill = bind(move |runtime| {
        let panel = theme.with(runtime, |theme| PopupPalette::of(theme).panel);
        if capabilities.get(runtime).materials {
            panel
        } else {
            Color { a: 1.0, ..panel }
        }
    });
    let material = bind(move |runtime| {
        let panel = theme.with(runtime, |theme| PopupPalette::of(theme).panel);
        Material {
            corner_radius: RADIUS,
            border_width: 0.0,
            blur: (panel.a < 1.0).then_some(MaterialBlur {
                radius: BACKDROP_BLUR,
                tint: TRANSPARENT,
                saturation: 1.0,
            }),
            shadow: Some(MaterialShadow {
                radius: AMBIENT_SHADOW_BLUR,
                offset: Vector::new(0.0, AMBIENT_SHADOW_OFFSET),
                color: AMBIENT_SHADOW,
            }),
        }
    });
    vstack(())
        .absolute()
        .inset(0.0)
        .rounded(RADIUS)
        .bg(fill)
        .border(RIM_WIDTH)
        .border_color(themed(theme, |theme| PopupPalette::of(theme).border))
        .ring(OUTLINE_WIDTH, OUTLINE)
        .shadow(Shadow::new(
            CONTACT_SHADOW,
            CONTACT_SHADOW_BLUR,
            Vector::new(0.0, CONTACT_SHADOW_OFFSET),
        ))
        .material(material)
        .pointer_events_none()
}

fn first_focusable(cx: &Cx, panel: NodeId) -> Option<NodeId> {
    let tree = cx.tree();
    let mut pending: Vec<NodeId> = tree.get(panel)?.children().iter().rev().copied().collect();
    while let Some(id) = pending.pop() {
        let node = tree.get(id)?;
        if node.is_focusable() {
            return Some(id);
        }
        pending.extend(node.children().iter().rev());
    }
    None
}
