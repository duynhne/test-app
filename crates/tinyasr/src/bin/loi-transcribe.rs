#![forbid(unsafe_code)]
use loi_core::speech::{SpeechEngine, Update};
use loi_tinyasr::{Engine, decode};
use std::{io::Read, path::PathBuf};
fn run() -> Result<(), String> {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let [folder, lang, path] = args.as_slice() else {
        return Err("usage: loi-transcribe MODEL_DIR en|vi FILE.pcm".into());
    };
    let dir = PathBuf::from(folder);
    let (language, model) = match lang.to_str() {
        Some("en") => ("en", "en-ru-uk.tzf"),
        Some("vi") => ("vi", "vi.tzf"),
        _ => return Err("expected en or vi".into()),
    };
    let read = |name| std::fs::read(dir.join(name)).map_err(|_| "cannot read model");
    let engine = Engine::load(&read(model)?, &read("silero_vad.onnx")?)?;
    let mut session = engine.start(language)?;
    let mut file = std::fs::File::open(path).map_err(|_| "cannot open PCM")?;
    let mut buf = [0u8; 640];
    let mut result = Vec::new();
    let mut accept = |event| match event {
        Update::Final(text) => result.push(text),
        Update::Replace(text) => {
            result.clear();
            result.push(text)
        }
        Update::Partial(_) => (),
    };
    loop {
        let mut n = 0;
        while n < buf.len() {
            let count = file.read(&mut buf[n..]).map_err(|_| "PCM read error")?;
            if count == 0 {
                break;
            }
            n += count;
        }
        if n == 0 {
            break;
        }
        for update in session.push(&decode(&buf[..n])?)? {
            accept(update)
        }
    }
    for update in session.finish() {
        accept(update)
    }
    println!("{}", result.join(" "));
    Ok(())
}
fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        std::process::exit(2)
    }
}
