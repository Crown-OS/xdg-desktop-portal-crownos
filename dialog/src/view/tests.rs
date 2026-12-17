use std::sync::mpsc::{Receiver, channel};

use crowntest::{Role, TestApp, role};

use super::root;
use crate::alert::Alert;
use crate::answer::{Answer, Reply};

struct Dialog {
    app: TestApp,
    replies: Receiver<Reply>,
}

impl Dialog {
    fn open(args: &[&str]) -> Self {
        let alert = Alert::parse(args.iter().map(|arg| (*arg).to_owned()))
            .unwrap_or_else(|error| panic!("the test alert does not parse: {error:#}"));
        let (sender, replies) = channel();
        let app = TestApp::with_size(
            root(alert, move |reply| {
                let _ = sender.send(reply);
            }),
            1280.0,
            800.0,
        );
        Self { app, replies }
    }

    fn share_disabled(&mut self) -> bool {
        self.app
            .find(role(Role::Button).name("Share"))
            .states
            .disabled
    }

    fn answers(&self) -> Vec<Answer> {
        self.replies()
            .into_iter()
            .map(|reply| reply.answer)
            .collect()
    }

    fn replies(&self) -> Vec<Reply> {
        self.replies.try_iter().collect()
    }
}

const QUESTION: &[&str] = &[
    "--icon",
    "access",
    "--title",
    "Allow camera?",
    "--message",
    "Files wants the camera.",
    "--choice",
    "grant=Allow",
    "--cancel",
    "Don't Allow",
];

const PICKER: &[&str] = &[
    "--icon",
    "screen",
    "--title",
    "Share your screen",
    "--message",
    "Choose what to share.",
    "--cancel",
    "Cancel",
    "--confirm",
    "Share",
    "--section",
    "Screens",
    "--choice",
    "output:DP-1=Entire Screen",
    "--section",
    "Windows",
    "--choice",
    "window:a=Inbox",
    "--detail",
    "Mail",
];

#[test]
fn a_question_reports_the_chosen_button() {
    let mut dialog = Dialog::open(QUESTION);
    assert!(dialog.app.exists(role(Role::Text).text("Allow camera?")));
    dialog.app.click(role(Role::Button).name("Allow"));
    assert_eq!(dialog.answers(), [Answer::Choice("grant".to_owned())]);
}

#[test]
fn the_cancel_button_declines() {
    let mut dialog = Dialog::open(QUESTION);
    dialog.app.click(role(Role::Button).name("Don't Allow"));
    assert_eq!(dialog.answers(), [Answer::Cancel]);
}

#[test]
fn escape_declines() {
    let mut dialog = Dialog::open(QUESTION);
    dialog.app.pointer_move(10.0, 10.0).press_key("Escape");
    assert_eq!(dialog.answers(), [Answer::Cancel]);
}

#[test]
fn the_actions_have_the_size_and_the_order_of_the_design() {
    let mut dialog = Dialog::open(QUESTION);
    let allow = dialog.app.find(role(Role::Button).name("Allow")).bounds;
    let refuse = dialog
        .app
        .find(role(Role::Button).name("Don't Allow"))
        .bounds;
    for pill in [allow, refuse] {
        assert_eq!((pill.size.width, pill.size.height), (180.0, 48.0));
    }
    assert_eq!(allow.origin.y, refuse.origin.y);
    assert_eq!(allow.origin.x - refuse.origin.x, 188.0);
}

#[test]
fn a_long_label_takes_a_row_of_its_own() {
    let mut dialog = Dialog::open(&[
        "--title",
        "Share?",
        "--choice",
        "grant=Allow Until I Log Out",
        "--cancel",
        "Don't Allow",
    ]);
    let grant = role(Role::Button).name("Allow Until I Log Out");
    let grant = dialog.app.find(grant).bounds;
    let refuse = dialog
        .app
        .find(role(Role::Button).name("Don't Allow"))
        .bounds;
    assert_eq!((grant.size.width, refuse.size.width), (368.0, 368.0));
    assert_eq!(refuse.origin.y - grant.origin.y, 56.0);
}

#[test]
fn enter_grants_and_tab_reaches_the_refusal() {
    let mut dialog = Dialog::open(QUESTION);
    dialog.app.press_key("Enter");
    assert_eq!(dialog.answers(), [Answer::Choice("grant".to_owned())]);

    let mut dialog = Dialog::open(QUESTION);
    dialog.app.press_key("Tab").press_key("Enter");
    assert_eq!(dialog.answers(), [Answer::Cancel]);
}

#[test]
fn a_picker_confirms_only_a_picked_row_of_the_open_tab() {
    let mut dialog = Dialog::open(PICKER);
    assert!(dialog.share_disabled());

    dialog
        .app
        .click(role(Role::RadioButton).name("Entire Screen"));
    assert!(!dialog.share_disabled());
    dialog.app.click(role(Role::RadioButton).name("Windows"));
    assert!(dialog.share_disabled(), "a tab switch clears the pick");

    dialog.app.click(role(Role::RadioButton).name("Inbox"));
    dialog.app.click(role(Role::Button).name("Share"));
    assert_eq!(dialog.answers(), [Answer::Choice("window:a".to_owned())]);
}

const QUESTION_WITH_OPTIONS: &[&str] = &[
    "--icon",
    "access",
    "--title",
    "Let Notes see your screen?",
    "--message",
    "Notes asks for screen context.",
    "--checkbox",
    "Remember this choice",
    "--list",
    "Notes may see",
    "--item",
    "Window list",
    "--item",
    "Window list and titles",
    "--initial",
    "0",
    "--choice",
    "grant=Allow",
    "--cancel",
    "Don't Allow",
];

#[test]
fn a_question_without_options_reports_no_values() {
    let mut dialog = Dialog::open(QUESTION);
    dialog.app.click(role(Role::Button).name("Allow"));
    assert_eq!(
        dialog.replies(),
        [Reply {
            answer: Answer::Choice("grant".to_owned()),
            option_values: Vec::new(),
        }]
    );
}

#[test]
fn the_options_report_their_initial_values() {
    let mut dialog = Dialog::open(QUESTION_WITH_OPTIONS);
    dialog.app.click(role(Role::Button).name("Allow"));
    assert_eq!(
        dialog.replies(),
        [Reply {
            answer: Answer::Choice("grant".to_owned()),
            option_values: vec!["false".to_owned(), "0".to_owned()],
        }]
    );
}

#[test]
fn changed_options_are_reported_with_a_refusal_too() {
    let mut dialog = Dialog::open(QUESTION_WITH_OPTIONS);
    dialog
        .app
        .click(role(Role::Switch).name("Remember this choice"));
    dialog
        .app
        .click(role(Role::RadioButton).name("Window list and titles"));
    dialog.app.click(role(Role::Button).name("Don't Allow"));
    assert_eq!(
        dialog.replies(),
        [Reply {
            answer: Answer::Cancel,
            option_values: vec!["true".to_owned(), "1".to_owned()],
        }]
    );
}

#[test]
fn escape_declines_without_remembering_the_options() {
    let mut dialog = Dialog::open(QUESTION_WITH_OPTIONS);
    dialog
        .app
        .click(role(Role::Switch).name("Remember this choice"));
    dialog.app.pointer_move(10.0, 10.0).press_key("Escape");
    assert_eq!(
        dialog.replies(),
        [Reply {
            answer: Answer::Cancel,
            option_values: Vec::new(),
        }]
    );
}
