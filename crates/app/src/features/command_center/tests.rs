use std::collections::HashMap;

use super::{CommandCenter, Note, SessionEntry, SessionKey, SessionState, SessionView, Site};
use gpui_kit::{AppContext as _, Modifiers, TestAppContext, px, size};
use pi_rpc::{Incoming, UiMethod, UiRequest};

#[gpui::test]
fn answer_reopens_hidden_context_and_focuses_the_question(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        cx.set_reduce_motion(true);
    });
    let mut built = None;
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let center = cx.new(|cx| CommandCenter::new(window, cx));
        built = Some(center.clone());
        gpui_kit::base::Root::new(center, window, cx)
    });
    let center = built.expect("the Command center was built");
    cx.simulate_resize(size(px(1500.), px(1000.)));
    let agent = cx.update(|window, cx| {
        cx.new(|cx| SessionView::new(std::env::temp_dir(), None, window, cx, false))
    });
    let key = SessionKey::Pane(1);
    center.update_in(cx, |center, window, cx| {
        let workspace = Site::folder("a".into(), "A".into(), "/a");
        center.sync(
            vec![SessionEntry {
                key: key.clone(),
                title: "One".into(),
                machine: None,
                workspace: workspace.clone(),
                state: SessionState::NeedsYou,
                failure: None,
                running_subagents: 0,
                subagents: 0,
                asked_at: None,
                since: None,
                about: vec![],
            }],
            HashMap::from([(key.clone(), agent.downgrade())]),
            HashMap::new(),
            (vec![workspace], 0),
            vec![],
            cx,
        );
        center.choose(Some(key.clone()), window, cx);
        let question = UiRequest {
            id: "confirm".into(),
            timeout: None,
            method: UiMethod::Confirm {
                title: "Deploy?".into(),
                message: "Deploy to staging".into(),
            },
        };
        agent.update(cx, |agent, cx| {
            agent.handle_batch([Incoming::Ui(question)], window, cx);
        });
        center.note = Some(Note {
            to: Some(key),
            ..Note::said("Sent".into())
        });
    });
    cx.run_until_parked();
    let drawer = cx.debug_bounds("command-center-drawer").unwrap();
    cx.simulate_click(drawer.center(), Modifiers::none());
    cx.run_until_parked();
    assert!(!center.read_with(cx, |center, _| center.panel_visible()));
    let answer = cx.debug_bounds("command-center-sent-answer").unwrap();
    cx.simulate_click(answer.center(), Modifiers::none());
    cx.run_until_parked();
    assert!(cx.debug_bounds("command-center-yes").is_some());
    center.update_in(cx, |center, window, _| {
        assert!(center.panel_focus.is_focused(window));
    });
}
