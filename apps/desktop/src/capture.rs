use super::{AppContext, Desktop, Path, SETTINGS, installed, px, size};
#[test]
fn capture_all_panes() {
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
    let win = cx
        .open_window(size(px(760.), px(520.)), |w, cx| {
            cx.new(|cx| {
                let dir = std::env::temp_dir().join(format!("loi-shots-{}", std::process::id()));
                std::fs::create_dir(&dir).unwrap();
                super::input::bind(cx);
                let mut s = Desktop::new(dir.clone(), w, cx);
                std::fs::remove_dir(dir).unwrap();
                if let Some(path) = std::env::var_os("LOI_MODELS") {
                    s.ready = installed(Path::new(&path));
                    s.p.activate(0, s.ready).unwrap();
                }
                s.p.save_text = true;
                for (day, text) in [
                    (
                        "2026-12-30",
                        "We can roll back if the error rate increases.",
                    ),
                    (
                        "2026-12-30",
                        "Review the deployment plan before the next release.",
                    ),
                    (
                        "2026-12-31",
                        "Kiểm tra lại cấu hình Karpenter trên cụm EKS.",
                    ),
                    ("2026-12-31", "Can we move the staging rollout to Friday?"),
                ] {
                    s.p.save(text, day).unwrap()
                }
                s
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
    let ys = [83., 119., 171., 207., 243., 295., 331.];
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
    let key = |cx: &mut HeadlessAppContext, k: &'static str| {
        cx.update_window(win.into(), |_, w, app| {
            w.dispatch_keystroke(gpui::Keystroke::parse(k).unwrap(), app);
        })
        .unwrap();
        draw(cx);
    };
    for (i, name) in SETTINGS.iter().enumerate() {
        if i != 0 {
            click(&mut cx, 80., ys[i]);
        }
        draw(&mut cx);
        let actual = win.update(&mut cx, |s, _, _| s.title()).unwrap();
        println!("{name} -> {actual}");
        assert_eq!(actual, *name);
        let image = cx.capture_screenshot(win.into()).unwrap();
        assert_eq!(image.dimensions(), (1520, 1040));
        if std::env::var_os("LOI_SHOTS").is_some() {
            image
                .save(format!(
                    "{}/Loi-v030-0{}-{}.png",
                    std::env::var("LOI_SHOTS").unwrap(),
                    i + 1,
                    name.replace(' ', "-")
                ))
                .unwrap();
        }
    }

    // Exercise real controls against an isolated directory, after taking the seven images.
    let dir = win.update(&mut cx, |s, _, _| s.dir.clone()).unwrap();
    click(&mut cx, 80., ys[0]);
    click(&mut cx, 698., 166.);
    assert!(!super::load(&dir).0.bilingual);
    click(&mut cx, 577., 305.);
    assert_eq!(super::load(&dir).0.font, 22);
    click(&mut cx, 644., 435.);
    assert_eq!(win.update(&mut cx, |s, _, _| s.dropdown).unwrap(), Some(1));
    click(&mut cx, 592., 421.);
    assert_eq!(super::load(&dir).0.theme, 2);
    click(&mut cx, 80., ys[1]);
    click(&mut cx, 625., 119.);
    key(&mut cx, "ctrl-k");
    assert_eq!(super::load(&dir).0.keys[0], "Ctrl + K");
    click(&mut cx, 80., ys[4]);
    click(&mut cx, 255., 155.);
    key(&mut cx, "x");
    click(&mut cx, 500., 155.);
    key(&mut cx, "y");
    click(&mut cx, 705., 155.);
    assert_eq!(
        super::load(&dir).0.words.last().unwrap(),
        &("x".into(), "y".into())
    );
    click(&mut cx, 80., ys[5]);
    click(&mut cx, 703., 247.);
    assert_eq!(super::load(&dir).0.entries.len(), 4);
    click(&mut cx, 688., 247.);
    assert_eq!(super::load(&dir).0.entries.len(), 3);
    std::fs::remove_file(dir.join("settings.json")).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
