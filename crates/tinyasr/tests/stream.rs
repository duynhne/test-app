use loi_core::speech::{SpeechEngine, Update};
use loi_tinyasr::*;
use tinyasr::{Event, Word};
fn word(text: &str, join: bool) -> Word {
    Word {
        text: text.into(),
        start: 0.,
        end: 1.,
        join,
    }
}
#[test]
fn respects_join_and_punctuation() {
    assert_eq!(
        convert(Event::Commit(vec![
            word("Xin", false),
            word("chào", false),
            word("!", true)
        ])),
        Some(Update::Final("Xin chào!".into()))
    );
}
#[test]
fn partial_is_not_final() {
    assert_eq!(
        convert(Event::Partial {
            open: vec![word("a", false)],
            tail: vec![word("b", false)]
        }),
        Some(Update::Partial("a b".into()))
    );
    assert_eq!(convert(Event::Eou { at: 1., p: 0.9 }), None);
}
#[test]
fn replacement_never_appends() {
    assert_eq!(
        convert(Event::Replace(vec![word("fix", false)])),
        Some(Update::Replace("fix".into()))
    );
}
#[test]
fn broken_assets_rejected() {
    assert!(Engine::load(&[], &[]).is_err());
}
#[test]
fn pcm_shape() {
    assert!(decode(&[1]).is_err());
    assert_eq!(
        decode(&[0, 128, 0, 0, 0, 64]).unwrap(),
        vec![-1.0, 0.0, 0.5]
    );
}
#[test]
#[ignore = "requires local, verified model packs and a synthetic PCM fixture"]
fn local_models() {
    let dir = std::path::PathBuf::from(std::env::var_os("LOI_MODELS").unwrap());
    let vad = std::fs::read(dir.join("silero_vad.onnx")).unwrap();
    for (pack, lang) in [("en-ru-uk.tzf", "en"), ("vi.tzf", "vi")] {
        let e = Engine::load(&std::fs::read(dir.join(pack)).unwrap(), &vad).unwrap();
        assert!(e.start("xx").is_err());
        let mut s = e.start(lang).unwrap();
        assert!(s.push(&[f32::NAN]).is_err());
        assert!(s.push(&[2.]).is_err());
        let mut updates = vec![];
        let frames = if lang == "vi" {
            vec![0.; 16000]
        } else {
            decode(&std::fs::read(dir.join("hello.pcm")).unwrap()).unwrap()
        };
        for chunk in frames.chunks(320) {
            updates.extend(s.push(chunk).unwrap());
        }
        updates.extend(s.finish());
        let text = updates
            .into_iter()
            .filter_map(|e| {
                if let Update::Final(s) = e {
                    Some(s)
                } else {
                    None
                }
            })
            .collect::<String>();
        if lang == "en" {
            assert!(text.to_lowercase().contains("hello"), "{text}");
        } else {
            assert!(text.trim().is_empty());
        }
    }
}
