//! Real egui pointer and keyboard frames on the production slider readout.
use super::{SliderOut, slider, take_registry};
use crate::headless::HeadlessView;
use egui::{Event, Key, Modifiers, PointerButton, Rect, vec2};
use lightcraft_develop::{ControlSpec, controls};

struct Harness {
    view: HeadlessView,
    spec: ControlSpec,
    value: f64,
    enabled: bool,
    time: f64,
    rect: Rect,
    track: Rect,
}
impl Harness {
    fn new() -> Self {
        let mut h = Self {
            view: HeadlessView::new(),
            spec: *controls::find("light.exposure").unwrap(),
            value: 0.71,
            enabled: true,
            time: 0.0,
            rect: Rect::NOTHING,
            track: Rect::NOTHING,
        };
        for _ in 0..3 {
            h.frame(vec![]);
        }
        h
    }
    fn frame(&mut self, events: Vec<Event>) -> SliderOut {
        self.time += 0.02;
        let mut out = SliderOut::default();
        self.view.run(HeadlessView::raw_input(vec2(330.0, 100.0), 1.0, self.time, events), |ui| {
            out = slider(ui, &self.spec, self.value, self.enabled, None);
        });
        let widgets = take_registry(&self.view.ctx);
        self.rect = widgets.iter().find(|(id, _)| id == &format!("sliderValue:{}", self.spec.id)).unwrap().1;
        self.track = widgets.iter().find(|(id, _)| id == &format!("slider:{}", self.spec.id)).unwrap().1;
        if let Some(v) = out.value {
            self.value = v;
        }
        out
    }
    fn key(&mut self, key: Key) -> SliderOut {
        self.frame(vec![Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE }])
    }
}

#[test]
fn opening_release_honors_return_and_escape_immediately() {
    for key in [Key::Enter, Key::Escape] {
        let mut h = Harness::new();
        let pos = h.rect.center();
        h.frame(vec![Event::PointerMoved(pos)]);
        h.frame(vec![Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
        let out = h.frame(vec![
            Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE },
            Event::Text("2".into()),
            Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE },
        ]);
        assert_eq!(out.value, (key == Key::Enter).then_some(2.0));
        assert!(!h.view.ctx.egui_wants_keyboard_input());
        assert!(h.key(Key::Enter).value.is_none(), "no retired draft can commit later");
    }
}

#[test]
fn dragging_away_from_readout_does_not_capture_keyboard() {
    let mut h = Harness::new();
    let inside = h.rect.center();
    let outside = egui::pos2(5.0, 80.0);
    let button = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    for events in [vec![Event::PointerMoved(inside)], vec![button(inside, true)], vec![Event::PointerMoved(outside)], vec![button(outside, false)]] {
        let out = h.frame(events);
        assert_eq!(out.value, None, "a cancelled readout gesture must not emit a value");
        assert_eq!(h.value, 0.71, "a cancelled readout gesture must preserve the stored value");
    }
    assert!(!h.view.ctx.egui_wants_keyboard_input(), "a cancelled readout gesture must not retain keyboard focus");
}

#[test]
fn leaving_a_slider_disarms_wheel_edits_until_it_is_selected_again() {
    let mut h = Harness::new();
    let inside = h.track.center();
    let outside = egui::pos2(5.0, 80.0);
    let button = |pressed| Event::PointerButton { pos: inside, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    let wheel = || Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: vec2(0.0, 120.0),
        phase: egui::TouchPhase::Move,
        modifiers: Modifiers::NONE,
    };
    h.frame(vec![Event::PointerMoved(inside)]);
    h.frame(vec![button(true)]);
    h.frame(vec![button(false)]);
    let selected = h.value;
    h.frame(vec![wheel()]);
    for _ in 0..40 {
        h.frame(vec![]);
    }
    assert!(h.value > selected, "selecting a slider enables wheel nudges");
    h.frame(vec![Event::PointerMoved(outside)]);
    let before_return = h.value;
    h.frame(vec![Event::PointerMoved(inside), wheel()]);
    for _ in 0..40 {
        h.frame(vec![]);
    }
    assert_eq!(h.value, before_return, "scrolling back over a previously selected slider must not edit it");
    h.frame(vec![Event::PointerMoved(outside)]);
    let before_arrow = h.value;
    h.key(Key::ArrowUp);
    assert!(h.value > before_arrow, "leaving must preserve keyboard arrows");
    h.frame(vec![Event::PointerMoved(inside)]);
    h.frame(vec![button(true)]);
    h.frame(vec![button(false)]);
    let selected_again = h.value;
    h.frame(vec![wheel()]);
    for _ in 0..40 {
        h.frame(vec![]);
    }
    assert!(h.value > selected_again, "selecting it again restores wheel nudges");
}

#[test]
fn leaving_the_row_during_a_drag_keeps_dragging_but_release_disarms_the_wheel() {
    let mut h = Harness::new();
    let inside = h.track.center();
    let outside = egui::pos2(h.track.right() - 20.0, 80.0);
    let button = |pos, pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    h.frame(vec![Event::PointerMoved(inside)]);
    h.frame(vec![button(inside, true)]);
    let initial = h.value;
    h.frame(vec![Event::PointerMoved(outside)]);
    assert!(h.value > initial, "an owned drag keeps editing outside the row");
    h.frame(vec![button(outside, false)]);
    let released = h.value;
    h.frame(vec![
        Event::PointerMoved(inside),
        Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -120.0), phase: egui::TouchPhase::Move, modifiers: Modifiers::NONE },
    ]);
    for _ in 0..40 {
        h.frame(vec![]);
    }
    assert_eq!(h.value, released, "releasing outside disarms subsequent wheel edits");
}
