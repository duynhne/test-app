pub const SETTINGS: [&str; 7] = [
    "General",
    "Shortcut",
    "Speech Models",
    "Clean Up",
    "Vocabulary",
    "History",
    "About",
];
const ROWS: [&[&str]; 7] = [
    &[
        "Input    ·    Default microphone",
        "Meeting    ·    App audio only",
        "Captions    ·    English + Vietnamese",
        "Overlay    ·    Always on top   /   18 pt   /   95%",
    ],
    &[
        "Prompt    ·    Option + Space",
        "Translate    ·    Option + T",
        "Meeting    ·    Option + M",
        "Cancel    ·    Escape",
    ],
    &[
        "TinyASR    ·    Local CPU",
        "English    ·    en-ru-uk   /   31.9 MiB",
        "Vietnamese    ·    vi   /   35.1 MiB",
        "Silero VAD    ·    Speech detection",
    ],
    &[
        "Rules    ·    Whitespace and vocabulary",
        "Prompt    ·    8 templates",
        "Translation    ·    Apple Translation (macOS 26)",
    ],
    &[
        "Technical terms    ·    EKS, ECR, Karpenter",
        "Exact phrases    ·    Longest match first",
    ],
    &[
        "Save meeting text    ·    Off",
        "Audio storage    ·    Never",
        "Export    ·    Markdown, TXT, SRT",
    ],
    &[
        "Lời    ·    0.3.1",
        "Personal desktop assistant",
        "Rust    /    GPUI    /    TinyASR",
    ],
];
pub fn pane(idx: usize) -> Option<(&'static str, &'static [&'static str])> {
    Some((*SETTINGS.get(idx)?, ROWS[idx]))
}
