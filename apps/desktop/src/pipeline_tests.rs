use super::{Prefs, pipeline::*};
use loi_core::live::{Cue, Event};
#[test]
fn list_only_named_applications() {
    let input=br#"[{"pid":12,"name":"Meet","bundle":"org.meet"},{"pid":0,"name":"system","bundle":"os"},{"pid":5,"name":"","bundle":"ab"}]"#;
    let t = targets(input);
    assert_eq!(t.len(), 1);
    assert_eq!(t[0].pid, 12);
    assert!(targets(b"garbage").is_empty());
}
#[test]
fn audio_exact_frame_and_range() {
    let bytes = [0.5f32.to_le_bytes(); 320].concat();
    let s = samples(&bytes).unwrap_or_default();
    assert_eq!(s, vec![0.5; 320]);
    assert!(samples(&bytes[..1279]).is_none());
    assert!(samples(&[f32::NAN.to_le_bytes(); 320].concat()).is_none());
}
#[test]
fn cleanup_before_translation() {
    let mut e = Event::Commit(vec![Cue {
        start: 5,
        end: 805,
        text: "  e k s   now".into(),
    }]);
    clean(&Prefs::default(), &mut e);
    assert_eq!(
        e,
        Event::Commit(vec![Cue {
            start: 5,
            end: 805,
            text: "EKS now".into()
        }])
    );
}
#[test]
fn response_has_one_nonempty_string() {
    assert_eq!(decode_vi("\"Thứ Sáu\"\n").as_deref(), Some("Thứ Sáu"));
    for s in ["null", "", "\" \"", "{}", "\"a\" \"b\""] {
        assert!(decode_vi(s).is_none())
    }
}
#[test]
fn demo_is_bounded() {
    assert!(replay(0).is_some());
    assert!(replay(3).is_some());
    assert!(replay(500).is_none())
}
#[test]
fn cancel_is_idempotent_and_visible_to_worker() {
    let gate = std::sync::Arc::new(Gate::default());
    let worker = gate.clone();
    gate.close();
    gate.close();
    assert!(std::thread::spawn(move || worker.closed()).join().unwrap());
}

#[test]
#[ignore = "requires the synthetic hello.pcm fixture, real model files and python3"]
fn workers_stream_and_translate() {
    use loi_core::live::Live;
    use std::time::{Duration, Instant};
    let dir = std::path::PathBuf::from(std::env::var_os("LOI_MODELS").unwrap());
    let mut workers = Workers::new();
    let apps = list();
    let mut live = Live::new(10);
    assert_eq!(apps.len(), 1);
    workers.listen(apps[0].clone(), dir, 0, Instant::now());
    let mut ready = false;
    let mut ended = false;
    let mut jobs = 0;
    while !ended || jobs > 0 {
        match workers.rx.recv_timeout(Duration::from_secs(90)).unwrap() {
            Message::Ready(0, _) => ready = true,
            Message::Speech(g, event) => {
                assert!(ready);
                for job in live.ingest(g, event) {
                    assert!(workers.submit(job));
                    jobs += 1;
                }
            }
            Message::Translation(job, vi) => {
                assert!(live.result(&job, &vi.unwrap()));
                jobs -= 1;
            }
            Message::Ended(0, _) => ended = true,
            _ => panic!("wrong capture generation"),
        }
    }
    let transcript = live.meeting.export(loi_core::Format::Text);
    assert!(transcript.to_lowercase().contains("hello"));
    assert!(transcript.contains("Dịch thử"));
}

#[test]
fn bridge_check_accepts_empty_and_valid_lists_only() {
    assert!(valid_list(true, b"[]"));
    assert!(valid_list(
        true,
        br#"[{"pid":71,"bundle":"test","name":"Demo"}]"#
    ));
    assert!(!valid_list(false, b"[]"));
    for data in ["", "{}", "[{}]", "[1]", "[] junk", "null"] {
        assert!(!valid_list(true, data.as_bytes()));
    }
}

#[test]
fn bridge_check_runs_list_protocol() {
    assert!(check_bridge());
}
