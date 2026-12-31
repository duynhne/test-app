#![forbid(unsafe_code)]
use loi_core::{Format, Meeting, Source, prompt};
fn execute(args: &[&str]) -> Option<String> {
    match args {
        ["prompt", kind, task] => prompt(kind, task, "").ok(),
        ["prompt", kind, task, limits] => prompt(kind, task, limits).ok(),
        ["demo", fmt] => {
            let format = match *fmt {
                "md" => Format::Markdown,
                "txt" => Format::Text,
                "srt" => Format::Srt,
                _ => return None,
            };
            let mut m = Meeting::default();
            let id = m
                .commit(Source::Remote, 120, 3220, "Can we resume the rollout?")
                .ok()?;
            m.translate(id, "Mình tiếp tục triển khai được chưa?")
                .ok()?;
            m.toggle_mark(id).ok()?;
            Some(m.export(format))
        }
        _ => None,
    }
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let argv: Vec<_> = args.iter().map(String::as_str).collect();
    if let Some(output) = execute(&argv) {
        print!("{output}");
    } else {
        eprintln!("usage: loi demo md|txt|srt  OR  loi prompt TEMPLATE TASK [CONSTRAINTS]");
        std::process::exit(2)
    }
}
