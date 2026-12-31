use std::{
    io::Read,
    path::Path,
    process::{Command, Stdio},
};
#[derive(serde::Deserialize, Clone)]
pub struct Pack {
    pub file: String,
    pub hash: String,
    pub bytes: u64,
}
const MANIFEST: &str = include_str!("../../../resources/models/manifest.json");
pub fn catalog() -> Vec<Pack> {
    #[derive(serde::Deserialize)]
    struct Catalog {
        packs: Vec<Pack>,
    }
    let mut c: Catalog = serde_json::from_str(MANIFEST).unwrap();
    c.packs.sort_by_key(|p| match p.file.as_str() {
        "en-ru-uk.tzf.gz" => 0,
        "vi.tzf.gz" => 1,
        _ => 2,
    });
    c.packs
}
impl Pack {
    pub fn url(&self) -> String {
        let v: serde_json::Value = serde_json::from_str(MANIFEST).unwrap();
        format!(
            "https://raw.githubusercontent.com/dkaraush/tinyasr/{}/models/{}",
            v["revision"].as_str().unwrap(),
            self.file
        )
    }
    pub fn path(&self, dir: &Path) -> std::path::PathBuf {
        dir.join(self.file.trim_end_matches(".gz"))
    }
    pub fn valid(&self, b: &[u8]) -> bool {
        verify(
            b,
            match self.file.as_str() {
                "en-ru-uk.tzf.gz" => {
                    "78ab8bfdf294829dcc804ec9403283bb9ce4e69483ea59812c49ea5934b7ee69"
                }
                "vi.tzf.gz" => "6c4f2ad58ad6444bae8c636c98d0ed6ef8305f266bac5769d948dcb366ade31f",
                "silero_vad.onnx.gz" => {
                    "f6f4407b41e05e277e7f5cfd9b9ae957b1dfe763c6076a934734c0b448e09b31"
                }
                _ => return false,
            },
        )
    }
    pub fn install(&self, dir: &Path, progress: impl Fn(u8)) -> Result<(), String> {
        let mut child = Command::new("curl")
            .args([
                "--disable",
                "--silent",
                "--fail",
                "--location",
                "--proto",
                "=https",
                "--max-time",
                "180",
                &self.url(),
            ])
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|_| "curl is required")?;
        let mut buf = vec![];
        let mut chunk = [0; 65536];
        let mut stream = child.stdout.take().unwrap();
        let mut last = 0;
        let result = loop {
            match stream.read(&mut chunk) {
                Ok(0) => break Ok(()),
                Ok(n) if accept_len((buf.len() + n) as u64, self.bytes) => {
                    buf.extend_from_slice(&chunk[..n]);
                    let pct = (buf.len() as u64 * 99 / self.bytes) as u8;
                    if pct != last {
                        progress(pct);
                        last = pct;
                    }
                }
                _ => break Err("Unexpected model size or read error"),
            }
        };
        drop(stream);
        if result.is_err() {
            let _ = child.kill();
        }
        let status = child.wait().map_err(|_| "Download interrupted")?;
        result?;
        if !status.success() {
            return Err("Download failed. Check connectivity.".into());
        }
        let bytes = unpack(&buf, self)?;
        std::fs::create_dir_all(dir)
            .and_then(|_| super::prefs::atomic(&self.path(dir), &bytes))
            .map_err(|_| "Could not save model".into())
    }
}
pub fn verify(data: &[u8], hash: &str) -> bool {
    use sha2::{Digest, Sha256};
    Sha256::digest(data)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join("")
        == hash
}
pub fn accept_len(n: u64, max: u64) -> bool {
    n > 0 && n <= max
}
pub fn unpack(buf: &[u8], p: &Pack) -> Result<Vec<u8>, String> {
    if buf.len() as u64 != p.bytes || !verify(buf, &p.hash) {
        return Err("Model checksum failed".into());
    }
    let mut out = vec![];
    flate2::read::GzDecoder::new(buf)
        .take(64 << 20)
        .read_to_end(&mut out)
        .map_err(|_| "Invalid archive")?;
    if !p.valid(&out) {
        return Err("Invalid model data".into());
    }
    Ok(out)
}
