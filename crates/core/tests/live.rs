use loi_core::{Format, Source, View, live::*};
fn phrase(a: u64, b: u64, t: &str) -> Cue {
    Cue {
        start: a,
        end: b,
        text: t.into(),
    }
}
fn commit(s: &mut Live, t: &str) -> Vec<Job> {
    let start = s.meeting.segments().last().map_or(0, |v| v.end_ms);
    s.ingest(
        s.generation,
        Event::Commit(vec![phrase(start, start + 100, t)]),
    )
}
#[test]
fn partial_is_in_place() {
    let mut s = Live::new(2);
    for t in ["Can", "Can we"] {
        assert!(s.ingest(0, Event::Draft(t.into())).is_empty())
    }
    assert_eq!(s.meeting.draft(Source::Remote), "Can we");
    assert!(s.meeting.export(Format::Srt).is_empty());
    assert_eq!(commit(&mut s, "Can we?").len(), 1);
    assert_eq!(s.meeting.draft(Source::Remote), "");
}
#[test]
fn translation_order_and_identity() {
    let mut s = Live::new(7);
    let jobs = s.ingest(
        0,
        Event::Commit(vec![phrase(0, 20, "first"), phrase(20, 40, "second")]),
    );
    assert_eq!(jobs.len(), 2);
    assert!(!Live::new(8).result(&jobs[0], "wrong"));
    assert!(s.result(&jobs[1], "hai"));
    assert!(s.result(&jobs[0], "một"));
    assert_eq!(s.meeting.copy_line(2).unwrap(), "second\nhai");
}
#[test]
fn replacement_invalidates_and_preserves_marks() {
    let mut s = Live::new(1);
    let jobs = commit(&mut s, "bad");
    assert_eq!(jobs.len(), 1);
    s.meeting.toggle_mark(1).unwrap();
    let fresh = s.ingest(0, Event::Replace(vec![phrase(0, 140, "fixed")]));
    assert_eq!(s.meeting.segments().len(), 1);
    assert!(!s.result(&jobs[0], "stale"));
    assert!(s.result(&fresh[0], "đúng"));
    assert!(s.meeting.segments()[0].marked);
}
#[test]
fn pause_drops_old_audio_but_keeps_committed_translation() {
    let mut s = Live::new(3);
    let work = commit(&mut s, "yes");
    assert_eq!(work.len(), 1);
    s.ingest(0, Event::Draft("no".into()));
    s.pause();
    assert!(s.paused);
    assert_eq!(s.meeting.draft(Source::Remote), "");
    assert!(commit(&mut s, "late").is_empty());
    assert!(s.result(&work[0], "có"));
    s.resume(8000);
    assert!(
        s.ingest(0, Event::Commit(vec![phrase(0, 120, "stale")]))
            .is_empty()
    );
    s.ingest(s.generation, Event::Replace(vec![phrase(20, 450, "new")]));
    assert_eq!(s.meeting.segments().len(), 2);
    assert_eq!(s.meeting.segments()[1].start_ms, 8020);
}
#[test]
fn stop_and_cancel_are_terminal() {
    let mut s = Live::new(1);
    let old = commit(&mut s, "hello");
    assert_eq!(old.len(), 1);
    s.stop();
    s.resume(300);
    assert!(s.stopped);
    assert!(!s.result(&old[0], "bad"));
    assert!(commit(&mut s, "bad").is_empty());
    assert_eq!(s.current(), Some(1));
    s.cancel();
    assert!(s.meeting.segments().is_empty());
    assert!(s.stopped)
}
#[test]
fn stable_when_reviewing() {
    let mut s = Live::new(1);
    commit(&mut s, "one");
    commit(&mut s, "two");
    s.review(1);
    commit(&mut s, "three");
    assert!(s.reviewing());
    assert_eq!(s.current(), Some(1));
    s.back();
    assert_eq!(s.current(), Some(3));
    assert!(!s.reviewing());
}
#[test]
fn export_selected_mode() {
    let mut s = Live::new(1);
    let job = commit(&mut s, "Friday");
    assert_eq!(job.len(), 1);
    s.meeting.set_view(View::Vietnamese);
    assert_eq!(s.meeting.copy_line(1).unwrap(), "[EN] Friday");
    s.result(&job[0], "Thứ Sáu");
    s.meeting.toggle_mark(1).unwrap();
    for f in [Format::Markdown, Format::Text] {
        let out = s.meeting.export(f);
        assert!(out.contains('★') && out.contains("Thứ Sáu") && !out.contains("Friday"))
    }
    assert_eq!(
        s.meeting.export(Format::Srt),
        "1\n00:00:00,000 --> 00:00:00,100\n[Meeting] Thứ Sáu\n\n"
    )
}
#[test]
fn toolbar_timeout() {
    let mut s = Live::new(1);
    assert!(s.pinned);
    s.touch(42);
    assert!(s.toolbar(3041, false));
    assert!(!s.toolbar(3042, false));
    assert!(s.toolbar(4000, true));
    s.pause();
    assert!(s.toolbar(5000, false))
}
#[test]
fn resize_by_mode_and_font() {
    let mut s = Live::new(1);
    let bi = s.height(true, 1);
    s.meeting.set_view(View::Vietnamese);
    let vi = s.height(true, 1);
    assert!(vi < bi && s.height(false, 1) < vi);
    s.meeting.style(30, 80);
    assert!(s.height(true, 2) > vi)
}
#[test]
fn malformed_batch_is_atomic() {
    let mut s = Live::new(1);
    commit(&mut s, "keep");
    s.ingest(
        0,
        Event::Replace(vec![phrase(0, 2, "x"), phrase(3, 3, "broken")]),
    );
    assert_eq!(s.meeting.copy_line(1).ok().as_deref(), Some("keep"))
}
