use loi_core::live::{Cue, Event as Update};
use loi_tinyasr::timed;
use tinyasr::{Event, Word};
fn w(t: &str, a: f32, b: f32) -> Word {
    Word {
        text: t.into(),
        start: a,
        end: b,
        join: false,
    }
}
#[test]
fn timed_sentences() {
    let update = timed(Event::Commit(vec![
        w("We", 0., 0.1),
        w("can.", 0.15, 0.4),
        w("Yes!", 0.5, 1.),
    ]));
    assert_eq!(
        update,
        Some(Update::Commit(vec![
            Cue {
                start: 0,
                end: 400,
                text: "We can.".into()
            },
            Cue {
                start: 500,
                end: 1000,
                text: "Yes!".into()
            }
        ]))
    );
}
#[test]
fn replaced_and_empty_partial() {
    assert!(matches!(
        timed(Event::Replace(vec![w("A", 0., 1.)])),
        Some(Update::Replace(_))
    ));
    assert_eq!(
        timed(Event::Partial {
            open: vec![],
            tail: vec![]
        }),
        Some(Update::Draft(String::new()))
    );
}
#[test]
fn bad_word_times() {
    assert_eq!(timed(Event::Commit(vec![w("x", f32::NAN, 0.2)])), None);
    assert!(timed(Event::Commit(vec![w("ok", 0., 1.)])).is_some())
}
#[test]
#[ignore = "requires verified English and Silero models plus a synthetic hello.pcm"]
fn hello_to_timed_export() {
    use loi_core::{Format, live::Live};
    let dir = std::path::PathBuf::from(std::env::var_os("LOI_MODELS").unwrap());
    let read = |name: &str| std::fs::read(dir.join(name)).unwrap();
    let pcm = loi_tinyasr::decode(&read("hello.pcm")).unwrap();
    let engine =
        loi_tinyasr::Engine::load(&read("en-ru-uk.tzf"), &read("silero_vad.onnx")).unwrap();
    let mut s = engine.english().unwrap();
    let mut live = Live::new(9);
    let mut events = Vec::new();
    for frame in pcm.chunks(320) {
        events.extend(s.push(frame).unwrap())
    }
    events.extend(s.finish());
    for e in events {
        for job in live.ingest(0, e) {
            assert!(live.result(&job, "Bản dịch kiểm thử"))
        }
    }
    let srt = live.meeting.export(Format::Srt);
    assert!(
        srt.to_lowercase().contains("hello")
            && srt.contains(" --> ")
            && srt.contains("Bản dịch kiểm thử")
    );
}
