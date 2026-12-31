use loi_core::{Source::*, *};

fn demo() -> Meeting {
    let mut m = Meeting::default();
    m.commit(Remote, 980, 3_541, "  Resume rollout?  ").unwrap();
    m.translate(1, "Tiếp tục triển khai?").unwrap();
    m
}
#[test]
fn privacy_defaults() {
    let m = Meeting::default();
    assert!(!m.config().history && !m.config().mic);
    assert!(m.segments().is_empty());
}
#[test]
fn mic_is_opt_in() {
    let mut m = Meeting::default();
    assert_eq!(m.commit(Mic, 0, 2, "private"), Err(Error::Muted));
    m.set_mic(true);
    assert_eq!(m.commit(Mic, 0, 2, "hello"), Ok(1));
    m.set_mic(false);
    assert_eq!(m.partial(Mic, "x"), Err(Error::Muted));
}
#[test]
fn partial_replaces_per_source_and_never_exports() {
    let mut m = Meeting::default();
    m.set_mic(true);
    m.partial(Remote, "one").unwrap();
    m.partial(Mic, "two").unwrap();
    m.partial(Remote, "three").unwrap();
    assert_eq!(m.draft(Remote), "three");
    assert_eq!(m.export(Format::Srt), "");
    m.commit(Remote, 0, 20, "3").unwrap();
    assert_eq!(m.draft(Remote), "");
    assert_eq!(m.draft(Mic), "two");
    m.set_mic(false);
    assert_eq!(m.draft(Mic), "");
}
#[test]
fn pause_discards_drafts_blocks_late_input() {
    let mut m = demo();
    m.partial(Remote, "x").unwrap();
    m.pause().unwrap();
    assert_eq!(m.draft(Remote), "");
    assert_eq!(m.commit(Remote, 4000, 5000, "a"), Err(Error::Inactive));
    assert_eq!(m.partial(Remote, "a"), Err(Error::Inactive));
    assert!(m.pause().is_err());
    m.resume().unwrap();
    assert!(m.resume().is_err());
    assert_eq!(m.commit(Remote, 4000, 5000, "a"), Ok(2));
}
#[test]
fn stop_is_terminal_but_review_remains() {
    let mut m = demo();
    m.stop();
    m.stop();
    assert!(m.resume().is_err());
    assert!(m.partial(Remote, "x").is_err());
    assert!(m.commit(Remote, 5000, 6000, "x").is_err());
    assert!(m.translate(1, "late").is_err());
    assert!(m.copy_line(1).is_ok());
}
#[test]
fn reject_invalid_cues_without_consuming_id() {
    let mut m = Meeting::default();
    for (a, b, t) in [(1, 1, "x"), (2, 1, "x"), (1, 2, " \t ")] {
        assert!(m.commit(Remote, a, b, t).is_err())
    }
    assert_eq!(m.commit(Remote, 1, 9, "ok"), Ok(1));
    assert!(m.commit(Remote, 1, 9, "ok").is_err());
    assert!(m.commit(Remote, 0, 5, "late").is_err());
}
#[test]
fn late_translation_uses_stable_ids_across_channels() {
    let mut m = demo();
    m.set_mic(true);
    assert_eq!(m.commit(Mic, 500, 1700, "Me"), Ok(2));
    m.translate(2, "Tôi").unwrap();
    assert_eq!(m.segments()[0].id, 2);
    assert_eq!(m.segments()[1].id, 1);
    assert!(m.copy_line(2).unwrap().contains("Tôi"));
    assert!(!m.copy_line(1).unwrap().contains("Tôi"));
    assert_eq!(m.translate(88, "unknown"), Err(Error::Missing));
    assert!(m.translate(1, " ").is_err());
}
#[test]
fn mark_toggle_and_questions() {
    let mut m = demo();
    assert!(m.segments()[0].question);
    assert_eq!(m.toggle_mark(1), Ok(true));
    assert!(m.export(Format::Markdown).contains('★'));
    assert_eq!(m.toggle_mark(1), Ok(false));
    assert!(!m.export(Format::Markdown).contains('★'));
    assert!(m.toggle_mark(9).is_err());
    assert!(m.copy_line(9).is_err());
}
#[test]
fn bilingual_srt_exact() {
    assert_eq!(
        demo().export(Format::Srt),
        "1\n00:00:00,980 --> 00:00:03,541\n[Meeting] Resume rollout?\nTiếp tục triển khai?\n\n"
    );
}
#[test]
fn vietnamese_only_and_pending_fallback() {
    let mut m = demo();
    m.set_view(View::Vietnamese);
    m.commit(Remote, 4000, 4500, "Waiting").unwrap();
    for f in [Format::Srt, Format::Text, Format::Markdown] {
        let s = m.export(f);
        assert!(!s.contains("Resume"));
        assert!(s.contains("Tiếp tục"));
        assert!(s.contains("[EN] Waiting"));
    }
}
#[test]
fn long_session_and_linebreaks() {
    let mut m = Meeting::default();
    m.commit(Remote, 3_661_234, 3_666_003, "a\r\n\n b").unwrap();
    assert!(
        m.export(Format::Srt)
            .contains("01:01:01,234 --> 01:01:06,003\n[Meeting] a b\n\n")
    );
}
#[test]
fn dictionary_boundary_no_cascade() {
    let d = [("eks", "EKS"), ("EKS", "wrong"), ("ca pen tơ", "Karpenter")];
    assert_eq!(
        clean("  eks,  next_eks eks2 ca pen tơ.\n", &d),
        "EKS, next_eks eks2 Karpenter."
    );
}
#[test]
fn dictionary_longest_first_and_codes() {
    assert_eq!(
        clean(
            "a b i-123 --dry-run v1.2.3 ",
            &[("a", "short"), ("a b", "long")]
        ),
        "long i-123 --dry-run v1.2.3"
    );
    assert_eq!(
        clean("  không đổi region  ", &[("", "oops")]),
        "không đổi region"
    );
}
#[test]
fn templates_are_safe_and_distinct() {
    let mut names = std::collections::HashSet::new();
    for name in [
        "general",
        "review",
        "debug",
        "architecture",
        "refactor",
        "research",
        "docs",
        "incident",
    ] {
        let t = prompt(name, "EKS {task}", "Read only").unwrap();
        assert!(t.contains("EKS {task}") && t.contains("Read only"));
        assert!(names.insert(t));
    }
    assert!(prompt("shell", "x", "").is_err());
    assert!(prompt("general", " ", "").is_err());
}
#[test]
fn constraints_are_literal_and_not_invented() {
    let s = prompt("debug", "check", "  do not apply  ").unwrap();
    assert_eq!(s.matches("do not apply").count(), 1);
    assert!(!s.contains("  do"));
    assert!(!prompt("general", "x", "").unwrap().contains("Constraints"));
}
#[test]
fn appearance_ranges_and_privacy() {
    let mut m = Meeting::default();
    m.style(6, 10);
    assert_eq!(m.config().font, 12);
    assert_eq!(m.config().opacity, 40);
    m.style(70, 130);
    assert_eq!(m.config().font, 32);
    assert_eq!(m.config().opacity, 100);
    assert!(m.config().floating);
}
#[test]
fn kaze_sidebar_contract() {
    assert_eq!(
        SETTINGS,
        [
            "General",
            "Shortcut",
            "Speech Models",
            "Clean Up",
            "Vocabulary",
            "History",
            "About"
        ]
    );
    for (i, p) in SETTINGS.iter().enumerate() {
        assert_eq!(pane(i).unwrap().0, *p);
        assert!(!pane(i).unwrap().1.is_empty());
    }
    assert!(pane(7).is_none());
}
