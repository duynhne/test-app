use super::{packs::*, prefs::*};
#[test]
fn defaults_are_private() {
    let p = Prefs::default();
    assert!(!p.save_text);
    assert_eq!(p.theme, 0);
    assert_eq!(p.font, 18);
    assert_eq!(p.opacity, 95);
    assert!(p.pin);
    assert!(p.entries.is_empty());
}
#[test]
fn slider_min_max() {
    let mut p = Prefs::default();
    p.slide(true, -0.1);
    p.slide(false, 1.5);
    assert_eq!((p.font, p.opacity), (12, 100));
    p.slide(true, 1.);
    p.slide(false, 0.);
    assert_eq!((p.font, p.opacity), (32, 40));
}
#[test]
fn slider_rounds() {
    let mut p = Prefs::default();
    p.slide(true, 0.5);
    p.slide(false, 0.25);
    assert_eq!((p.font, p.opacity), (22, 55))
}
#[test]
fn assign_and_reset() {
    let mut p = Prefs::default();
    p.assign(0, "Ctrl + K").unwrap();
    assert_eq!(p.keys[0], "Ctrl + K");
    p.reset();
    assert_eq!(p.keys[0], "Option + Space");
}
#[test]
fn conflict_preserves_old_key() {
    let mut p = Prefs::default();
    let prev = p.keys.clone();
    for k in [
        "Option + T",
        "Q",
        "Escape",
        "Cmd + Q",
        "Cmd + V",
        "Shift + K",
        "Option + ",
    ] {
        assert!(p.assign(0, k).is_err());
    }
    assert_eq!(prev, p.keys);
    assert!(p.assign(33, "Ctrl + T").is_err());
}
#[test]
fn vocabulary_roundtrip() {
    let mut p = Prefs::default();
    p.add("  ca pen tơ ", " Karpenter ").unwrap();
    let json = p.export();
    let mut b = Prefs::default();
    b.words.clear();
    b.import(&json).unwrap();
    assert_eq!(b.words, p.words);
    assert!(
        b.match_words("TƠ")
            .iter()
            .any(|&i| b.words[i].1 == "Karpenter")
    );
}
#[test]
fn reject_duplicate_and_multiline() {
    let mut p = Prefs::default();
    p.words.clear();
    p.add("a", "b").unwrap();
    for (a, b) in [("a", "c"), ("", "a"), ("x", " "), ("a\nb", "value")] {
        assert!(p.add(a, b).is_err());
    }
    assert_eq!(p.words.len(), 1);
}
#[test]
fn import_is_atomic() {
    let mut p = Prefs::default();
    let old = p.words.clone();
    assert!(p.import(r#"[["x","y"],["","z"]]"#).is_err());
    assert_eq!(old, p.words);
    assert!(p.import("not json").is_err());
}
#[test]
fn cleanup_is_live() {
    let mut p = Prefs::default();
    p.words.clear();
    p.add("aws", "AWS").unwrap();
    assert_eq!(p.clean("  aws   was"), "AWS was");
    p.replace = false;
    assert_eq!(p.clean("  aws  "), "aws");
    p.spaces = false;
    assert_eq!(p.clean("  aws  "), "  aws  ");
}
#[test]
fn template_scope() {
    let mut p = Prefs::default();
    let mut seen = std::collections::HashSet::new();
    for i in 0..8 {
        p.template = i;
        let txt = p.preview("Check IAM");
        assert!(txt.contains("Check IAM"));
        assert!(seen.insert(txt));
    }
}
#[test]
fn opt_in_only() {
    let mut p = Prefs::default();
    assert!(p.save("private", "2026-12-30").is_err());
    assert!(p.entries.is_empty());
    p.save_text = true;
    p.save("hello", "2026-12-30").unwrap();
    p.save_text = false;
    assert!(p.save("private", "today").is_err());
    assert_eq!(p.entries.len(), 1);
}
#[test]
fn search_then_delete_by_index() {
    let mut p = Prefs {
        save_text: true,
        ..Prefs::default()
    };
    p.save("Xin chào", "2026-12-30").unwrap();
    p.save("EKS", "2026-12-31").unwrap();
    let ids = p.match_history("CHÀO");
    assert_eq!(ids, vec![1]);
    p.remove_entry(1);
    p.remove_entry(99);
    assert_eq!(p.entries[0].1, "EKS");
}
#[test]
fn invalid_settings_rejected() {
    assert!(Prefs::parse("{}").is_err());
    let p = Prefs {
        template: 99,
        ..Prefs::default()
    };
    assert!(Prefs::parse(&serde_json::to_string(&p).unwrap()).is_err());
}
#[test]
fn local_settings_roundtrip() {
    let p = Prefs {
        opacity: 66,
        ..Prefs::default()
    };
    let b = Prefs::parse(&serde_json::to_string(&p).unwrap()).unwrap();
    assert_eq!(b.opacity, 66);
    assert_eq!(b.keys, p.keys);
}
#[test]
fn validated_model_selection() {
    let mut p = Prefs::default();
    assert!(p.activate(1, [false, true, false]).is_err());
    assert!(p.activate(0, [false, true, true]).is_err());
    p.activate(1, [false, true, true]).unwrap();
    assert_eq!(p.active, Some(1));
    assert!(!p.can_remove(1));
    assert!(!p.can_remove(2));
    assert!(p.can_remove(0));
}
#[test]
fn version_check() {
    assert_eq!(compare("0.2.0", "0.10.0"), Ok(true));
    assert_eq!(compare("0.2.0", "0.2.0"), Ok(false));
    assert!(compare("0.2.0", "weird").is_err());
}
#[test]
fn catalog_checks() {
    let c = catalog();
    assert_eq!(c.len(), 3);
    assert_eq!(c[1].file, "vi.tzf.gz");
    for p in c {
        assert!(
            p.url()
                .starts_with("https://raw.githubusercontent.com/dkaraush/tinyasr/c2e03f26")
        );
        assert_eq!(p.hash.len(), 64);
    }
}
#[test]
fn checksum_enforced() {
    assert!(verify(
        b"abc",
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    ));
    assert!(!verify(
        b"bad",
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    ));
}
#[test]
fn download_cap() {
    assert!(accept_len(1, 5));
    assert!(accept_len(5, 5));
    assert!(!accept_len(6, 5));
}
#[test]
fn date_groups() {
    assert_eq!(date(0), "1970-01-01");
    assert_eq!(date(1709164800), "2024-02-29");
}
#[test]
fn unchecked_spacing() {
    let mut p = Prefs {
        spaces: false,
        ..Prefs::default()
    };
    p.words.clear();
    p.add("eks", "EKS").unwrap();
    assert_eq!(p.clean("  eks  "), "  EKS  ");
}
#[test]
fn import_merges_and_does_not_duplicate() {
    let mut p = Prefs::default();
    p.words.clear();
    p.add("eks", "EKS").unwrap();
    p.import(r#"[["eks","EKS"],["s three","S3"]]"#).unwrap();
    assert_eq!(p.words.len(), 2);
    assert!(p.import(r#"[["eks","changed"]]"#).is_err());
}
#[test]
fn invalid_keys_from_disk() {
    let mut p = Prefs::default();
    p.keys[2] = p.keys[0].clone();
    assert!(Prefs::parse(&serde_json::to_string(&p).unwrap()).is_err());
}
#[test]
fn bad_archive_never_installs() {
    assert!(unpack(b"test", &catalog_fixture()).is_err())
}
fn catalog_fixture() -> Pack {
    Pack {
        file: "vi.tzf.gz".into(),
        hash: "bad".into(),
        bytes: 4,
    }
}
#[test]
fn mic_list() {
    let raw = r#"{"SPAudioDataType":[{"_items":[{"_name":"Mic","coreaudio_device_input":1},{"_name":"Out","coreaudio_device_output":2}]}]}"#;
    assert_eq!(parse_inputs(raw), vec!["Mic"]);
}

#[test]
#[ignore = "requires verified gzip and raw model pairs in LOI_MODELS"]
fn real_pack_roundtrip() {
    let dir = std::path::PathBuf::from(std::env::var_os("LOI_MODELS").unwrap());
    for pack in catalog() {
        let data = std::fs::read(dir.join(&pack.file)).unwrap();
        let raw = unpack(&data, &pack).unwrap();
        assert!(raw == std::fs::read(pack.path(&dir)).unwrap());
    }
}
#[test]
fn microphone_channels_as_strings() {
    let raw = r#"{"SPAudioDataType":[{"_items":[{"_name":"MacBook","coreaudio_device_input":"2"},{"_name":"Speaker","coreaudio_device_input":"0"}]}]}"#;
    assert_eq!(parse_inputs(raw), vec!["MacBook"]);
}
#[test]
fn vocabulary_export_protects_other_files() {
    let root = std::env::temp_dir().join(format!("loi-export-test-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let path = root.join("settings.json");
    std::fs::write(&path, b"original").unwrap();
    let result = export_new(&path, b"new");
    let intact = std::fs::read(&path).unwrap() == b"original";
    std::fs::remove_file(&path).unwrap();
    export_new(&path, b"new").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"new");
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir(root).unwrap();
    assert!(result.is_err() && intact);
}
