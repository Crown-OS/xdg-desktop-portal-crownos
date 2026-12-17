//! The alert: a frosted popup in the middle of the output with a bold title,
//! the message and the actions. A question has one accent pill per choice
//! beside Cancel; a picker shows tabs over the sections, the open section's
//! rows, and Cancel beside a confirm button that waits for a pick.

use std::rc::Rc;

use crownui::{
    ext::{Key, NamedKey},
    kit::{
        Choice, Theme, ToggleGroupOptions, ToggleItem, choice_list, icons,
        provide_configured_theme, toggle_group, use_theme,
    },
    prelude::{
        AnyView, Color, Cx, IntoProp, Listeners, Runtime, Semantic, Signal, Styled, View, bind,
        component, keyed, scroll_view, text, vstack,
    },
};

use crate::alert::{Alert, Section};
use crate::answer::{Answer, Reply};

mod action;
mod options;
mod palette;
mod panel;
#[cfg(test)]
mod tests;

use action::{Emphasis, action, action_row};
use options::{OptionState, option_states, option_values, options_view};
use palette::PopupPalette;
use panel::panel;

/// Where the user's answer goes, with the values of the extra questions: the
/// binary prints it and exits, tests record it.
type Respond = Rc<dyn Fn(&mut Runtime, Answer)>;

type ThemeColor = fn(&Theme) -> Color;

/// The text stands further in than the controls under it.
const TEXT_INSET: f32 = 14.0;
const TEXT_GAP: f32 = 6.0;
const TITLE_SIZE: f32 = 17.0;
const TITLE_LEADING: f32 = 22.0 / TITLE_SIZE;
const TITLE_TRACKING: f32 = -0.238;
const MESSAGE_SIZE: f32 = 15.0;
const MESSAGE_LEADING: f32 = 20.0 / MESSAGE_SIZE;
const MESSAGE_TRACKING: f32 = -0.27;
const PICKER_GAP: f32 = 12.0;
/// About three rows show before the list scrolls.
const LIST_MAX_HEIGHT: f32 = 236.0;

/// `root`, and `then` once two frames have been laid out: the surface is
/// mapped by then.
pub fn after_first_frames(root: impl View + 'static, then: fn()) -> impl View {
    component(move |cx| {
        cx.request_animation_frame(move |cx, _| {
            cx.request_animation_frame(move |_, _| then());
        });
        root
    })
}

/// The whole overlay: Escape declines without the values of the extra
/// questions, so nothing is remembered.
pub fn root(alert: Alert, deliver: impl Fn(Reply) + 'static) -> impl View {
    let deliver = Rc::new(deliver);
    component(move |cx| {
        provide_configured_theme(cx);
        let states: Rc<[OptionState]> = option_states(cx, &alert.options).into();
        let answered_states = Rc::clone(&states);
        let answer_with_buttons = Rc::clone(&deliver);
        let respond: Respond = Rc::new(move |runtime: &mut Runtime, answer| {
            answer_with_buttons(Reply {
                answer,
                option_values: option_values(&answered_states, runtime),
            });
        });
        vstack(content(cx, &alert, &states, &respond))
            .w_full()
            .h_full()
            .items_center()
            .justify_center()
            .on_key_down(move |_, event| {
                if event.key == Key::Named(NamedKey::Escape) {
                    event.prevent_default();
                    deliver(Reply {
                        answer: Answer::Cancel,
                        option_values: Vec::new(),
                    });
                }
            })
    })
}

fn content(
    cx: &mut Cx,
    alert: &Alert,
    states: &[OptionState],
    respond: &Respond,
) -> impl View + use<> {
    let questions_below_message =
        (!states.is_empty()).then(|| options_view(cx, states).px(TEXT_INSET));
    let actions = match &alert.confirm {
        Some(confirm) => picker(cx, alert, confirm, respond),
        None => questions(cx, alert, respond),
    };
    panel((details(cx, alert), questions_below_message, actions))
}

fn details(cx: &mut Cx, alert: &Alert) -> impl View + use<> {
    let theme = use_theme(cx);
    vstack((
        text(alert.title.clone())
            .text_size(TITLE_SIZE)
            .leading(TITLE_LEADING)
            .tracking(TITLE_TRACKING)
            .font_semibold()
            .text_color(themed(theme, |theme| PopupPalette::of(theme).title)),
        text(alert.message.clone())
            .text_size(MESSAGE_SIZE)
            .leading(MESSAGE_LEADING)
            .tracking(MESSAGE_TRACKING)
            .text_color(themed(theme, |theme| PopupPalette::of(theme).body)),
    ))
    .gap(TEXT_GAP)
    .px(TEXT_INSET)
}

fn questions(cx: &mut Cx, alert: &Alert, respond: &Respond) -> AnyView {
    let choices: Vec<AnyView> = alert
        .choices()
        .map(|choice| {
            let id = choice.id.clone();
            let respond = Rc::clone(respond);
            action(cx, &choice.label, Emphasis::Accent, move |runtime| {
                respond(runtime, Answer::Choice(id.clone()));
            })
            .boxed()
        })
        .collect();
    action_row((choices, cancel_action(cx, &alert.cancel, respond))).boxed()
}

fn picker(cx: &mut Cx, alert: &Alert, confirm: &str, respond: &Respond) -> AnyView {
    let tab = cx.signal(0);
    let picked = cx.signal(None);
    cx.effect(move |runtime| {
        tab.get(runtime);
        picked.set(runtime, None);
    });
    let tabs = (alert.sections.len() > 1).then(|| {
        let items = alert
            .sections
            .iter()
            .map(|section| ToggleItem::text(section.title.clone()));
        toggle_group(items, tab).stretch()
    });
    let sections: Rc<[Section]> = alert.sections.as_slice().into();
    let shown_sections = Rc::clone(&sections);
    let rows = keyed(
        move |runtime| tab.get(runtime),
        move |_, open| match shown_sections.get(open) {
            Some(section) => choice_list(section_choices(section), picked).boxed(),
            None => vstack(()).boxed(),
        },
    );
    let confirm_respond = Rc::clone(respond);
    let share = action(cx, confirm, Emphasis::Accent, move |runtime| {
        let id = picked.get(runtime).and_then(|row: usize| {
            let section = sections.get(tab.get(runtime))?;
            Some(section.choices.get(row)?.id.clone())
        });
        if let Some(id) = id {
            confirm_respond(runtime, Answer::Choice(id));
        }
    })
    .disabled(bind(move |runtime: &mut Runtime| {
        picked.get(runtime).is_none()
    }));
    vstack((
        tabs,
        scroll_view(rows).max_h(LIST_MAX_HEIGHT),
        action_row((share, cancel_action(cx, &alert.cancel, respond))),
    ))
    .gap(PICKER_GAP)
    .boxed()
}

fn section_choices(section: &Section) -> Vec<Choice> {
    let glyph = section_icon(&section.title);
    section
        .choices
        .iter()
        .map(|choice| Choice::new(choice.label.clone(), choice.detail.clone()).icon(glyph))
        .collect()
}

fn cancel_action(cx: &mut Cx, label: &str, respond: &Respond) -> impl View + use<> {
    let respond = Rc::clone(respond);
    action(cx, label, Emphasis::Plain, move |runtime| {
        respond(runtime, Answer::Cancel);
    })
}

fn section_icon(title: &str) -> &'static str {
    match title {
        "Windows" => icons::APP_WINDOW,
        "Workspaces" => icons::LAYOUT_DASHBOARD,
        _ => icons::MONITOR,
    }
}

fn themed(theme: Signal<Theme>, pick: ThemeColor) -> impl IntoProp<Color> {
    bind(move |runtime| theme.with(runtime, pick))
}
