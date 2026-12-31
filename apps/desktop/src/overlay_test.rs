use super::{AppContext, Prefs, overlay::Caption, px, size};
use loi_core::View;
#[cfg(target_os = "linux")]
#[test]
fn caption_modes() {
    use gpui::{
        HeadlessAppContext, InputEvent, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, point,
    };
    use std::sync::Arc;
    let text_system = gpui_platform::current_platform(true).text_system();
    let mut cx = HeadlessAppContext::with_platform(
        text_system,
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );

    for (dual, name, h) in [(true, "EN-VI", 118.), (false, "VI", 94.)] {
        let win = cx
            .open_window(size(px(680.), px(h)), |_, cx| {
                cx.new(|_| {
                    Caption::demo(Prefs {
                        bilingual: dual,
                        ..Prefs::default()
                    })
                })
            })
            .unwrap();
        cx.simulate_window_scale_factor_change(win.into(), 2.0);
        cx.run_until_parked();
        let draw = |cx: &mut HeadlessAppContext| {
            cx.update_window(win.into(), |_, w, app| {
                w.refresh();
                w.draw(app).clear(app);
            })
            .unwrap();
            cx.run_until_parked();
        };
        draw(&mut cx);

        let click = |cx: &mut HeadlessAppContext, x: f32, y: f32| {
            let position = point(px(x), px(y));
            cx.update_window(win.into(), |_, w, app| {
                w.simulate_mouse_move(position, app);
                w.dispatch_event(
                    MouseDownEvent {
                        position,
                        modifiers: Modifiers::default(),
                        button: MouseButton::Left,
                        click_count: 1,
                        first_mouse: false,
                    }
                    .to_platform_input(),
                    app,
                );
                w.dispatch_event(
                    MouseUpEvent {
                        position,
                        modifiers: Modifiers::default(),
                        button: MouseButton::Left,
                        click_count: 1,
                    }
                    .to_platform_input(),
                    app,
                );
            })
            .unwrap();
            cx.run_until_parked();

            draw(cx);
        };

        let read = |cx: &mut HeadlessAppContext| {
            win.update(cx, |s, _, _| {
                (
                    s.live.current(),
                    s.live.meeting.config().view == View::Bilingual,
                    s.live.paused,
                    s.live.meeting.segments().last().is_some_and(|v| v.marked),
                )
            })
            .unwrap()
        };
        assert_eq!(read(&mut cx), (Some(1), dual, false, false));
        let image = cx.capture_screenshot(win.into()).unwrap();
        assert_eq!(image.dimensions(), (1360, 2 * h as u32));
        if let Some(dir) = std::env::var_os("LOI_SHOTS") {
            image
                .save(std::path::PathBuf::from(dir).join(format!("Loi-v030-{name}.png")))
                .unwrap();
        }
        click(&mut cx, if dual { 222. } else { 164. }, 23.);
        assert_eq!(read(&mut cx).1, !dual);
        click(&mut cx, 532., 23.);
        assert!(read(&mut cx).2);
        click(&mut cx, 608., 76.);
        assert!(read(&mut cx).3);
        click(&mut cx, 532., 23.);
        assert!(!read(&mut cx).2);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn transcript_review_and_back() {
    use super::overlay::PanelAction;
    use gpui::HeadlessAppContext;
    use std::sync::Arc;
    let mut cx = HeadlessAppContext::with_platform(
        gpui_platform::current_platform(true).text_system(),
        Arc::new(()),
        gpui_platform::current_headless_renderer,
    );
    let win = cx
        .open_window(size(px(680.), px(362.)), |_, cx| {
            cx.new(|_| Caption::demo(Prefs::default()))
        })
        .unwrap();
    cx.simulate_window_scale_factor_change(win.into(), 2.);
    win.update(&mut cx, |s, w, cx| {
        for i in 1..4 {
            s.elapsed = i * 5500;
            s.advance()
        }
        s.act(PanelAction::More, w, cx);
        s.act(PanelAction::Review, w, cx);
        s.act(PanelAction::Mark(2), w, cx);
        assert!(s.live.reviewing());
        assert_eq!(s.live.current(), Some(4));
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(win.into(), |_, w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
    })
    .unwrap();
    cx.run_until_parked();
    let image = cx.capture_screenshot(win.into()).unwrap();
    if let Some(dir) = std::env::var_os("LOI_SHOTS") {
        image
            .save(std::path::PathBuf::from(dir).join("Loi-v030-Transcript.png"))
            .unwrap()
    }
    win.update(&mut cx, |s, w, cx| {
        s.act(PanelAction::Older, w, cx);
        assert_eq!(s.live.current(), Some(3));
        s.act(PanelAction::Back, w, cx);
        assert_eq!(s.live.current(), Some(4));
        assert!(!s.live.reviewing());
        assert!(s.live.meeting.segments()[1].marked);
        s.act(PanelAction::Stop, w, cx);
        assert!(s.live.stopped);
    })
    .unwrap();
}

// Exercise the real caption view without requiring a GPU in a hosted VM.
#[test]
fn headless_caption_actions() {
    use super::overlay::PanelAction::{Mark, Mode, Pause};
    let mut cx = gpui::HeadlessAppContext::new(std::sync::Arc::new(gpui::NoopTextSystem::new()));
    let win = cx
        .open_window(size(px(680.), px(118.)), |_, cx| {
            cx.new(|_| Caption::demo(Prefs::default()))
        })
        .unwrap();
    cx.run_until_parked();
    win.update(&mut cx, |s, w, cx| {
        assert_eq!(s.live.current(), Some(1));
        s.act(Mode(false), w, cx);
        s.act(Pause, w, cx);
        s.act(Mark(1), w, cx);
        assert!(s.live.paused);
        assert!(s.live.meeting.config().view == View::Vietnamese);
        assert!(s.live.meeting.segments()[0].marked);
    })
    .unwrap();
    cx.update_window(win.into(), |_, w, app| {
        w.refresh();
        w.draw(app).clear(app);
    })
    .unwrap();
    cx.run_until_parked();
    win.update(&mut cx, |s, w, cx| {
        s.act(Mode(true), w, cx);
        s.act(Pause, w, cx);
        assert!(!s.live.paused);
        assert!(s.live.meeting.config().view == View::Bilingual);
    })
    .unwrap();
}

#[test]
fn drag_zones_and_empty_failure() {
    use super::{
        panel::DRAGS,
        pipeline::{Message, Target},
    };
    use gpui::{
        HeadlessAppContext, InputEvent, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, point,
    };
    use std::sync::Arc;
    let mut cx = HeadlessAppContext::new(Arc::new(gpui::NoopTextSystem::new()));
    let win = cx
        .open_window(size(px(680.), px(346.)), |_, cx| {
            cx.new(|_| Caption::new(Prefs::default()))
        })
        .unwrap();
    let press = |cx: &mut HeadlessAppContext, x: f32, y: f32| {
        cx.update_window(win.into(), |_, w, app| {
            w.refresh();
            w.draw(app).clear(app);
            let position = point(px(x), px(y));
            w.simulate_mouse_move(position, app);
            w.dispatch_event(
                MouseDownEvent {
                    position,
                    modifiers: Modifiers::default(),
                    button: MouseButton::Left,
                    click_count: 1,
                    first_mouse: false,
                }
                .to_platform_input(),
                app,
            );
            w.dispatch_event(
                MouseUpEvent {
                    position,
                    modifiers: Modifiers::default(),
                    button: MouseButton::Left,
                    click_count: 1,
                }
                .to_platform_input(),
                app,
            );
        })
        .unwrap();
        cx.run_until_parked();
    };
    DRAGS.set(0);
    press(&mut cx, 100., 30.);
    press(&mut cx, 385., 30.);
    assert_eq!(DRAGS.get(), 2);
    win.update(&mut cx, |s, _, _| {
        for i in 0..5 {
            s.targets.push(Target {
                pid: 44 + i,
                bundle: format!("org.test{i}"),
                name: format!("Sample {i}"),
            });
        }
    })
    .unwrap();
    // At the default height the bottom of row five must be visible above the footer.
    press(&mut cx, 55., 230.);
    win.update(&mut cx, |s, _, _| assert_eq!(s.selection, Some(4)))
        .unwrap();
    press(&mut cx, 55., 102.);
    assert_eq!(DRAGS.get(), 2);
    win.update(&mut cx, |s, _, _| {
        assert_eq!(s.selection, Some(0));
        s.setup = false;
    })
    .unwrap();
    press(&mut cx, 360., 20.);
    press(&mut cx, 222., 23.);
    assert_eq!(DRAGS.get(), 3);
    win.update(&mut cx, |s, w, _| {
        assert!(s.live.meeting.config().view == View::Vietnamese);
        s.message(Message::Ended(0, Some("Failed")));
        s.finish();
        assert!(s.height(w) <= 112);
    })
    .unwrap();
}

#[test]
fn picker_footer_never_starts_synthetic_captions() {
    use gpui::{
        HeadlessAppContext, InputEvent, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, point,
    };
    let mut cx = HeadlessAppContext::new(std::sync::Arc::new(gpui::NoopTextSystem::new()));
    let win = cx
        .open_window(size(px(680.), px(346.)), |_, cx| {
            cx.new(|_| Caption::new(Prefs::default()))
        })
        .unwrap();
    cx.run_until_parked();
    cx.update_window(win.into(), |_, w, app| {
        w.refresh();
        w.draw(app).clear(app);
        let position = point(px(50.), px(313.));
        w.simulate_mouse_move(position, app);
        w.dispatch_event(
            MouseDownEvent {
                position,
                modifiers: Modifiers::default(),
                button: MouseButton::Left,
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            app,
        );
        w.dispatch_event(
            MouseUpEvent {
                position,
                modifiers: Modifiers::default(),
                button: MouseButton::Left,
                click_count: 1,
            }
            .to_platform_input(),
            app,
        );
    })
    .unwrap();
    cx.run_until_parked();
    win.update(&mut cx, |s, _, _| {
        assert!(s.setup);
        assert!(s.selection.is_none());
        assert!(s.live.meeting.segments().is_empty());
    })
    .unwrap();
}
