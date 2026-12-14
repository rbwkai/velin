//! Finding and loading images.

use std::fs;
use std::path::{Path, PathBuf};

pub const EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "gif", "svg", "webp", "pdf"];

pub struct Images {
    /// Folder of the Markdown file.
    base: PathBuf,
    /// (virtual path in the Typst world, bytes)
    pub files: Vec<(String, Vec<u8>)>,
    loaded: Vec<(PathBuf, String)>,
}

pub fn percent_decode(url: &str) -> String {
    let bytes = url.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(hex) = url.get(i + 1..i + 3)
            && let Ok(byte) = u8::from_str_radix(hex, 16)
        {
            out.push(byte);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn extension(target: &str) -> Option<String> {
    let extension = Path::new(target).extension()?.to_str()?.to_ascii_lowercase();
    EXTENSIONS.contains(&extension.as_str()).then_some(extension)
}

/// Obsidian finds attachments anywhere in the vault, so search sub-folders.
fn search(
    folder: &Path,
    name: &std::ffi::OsStr,
    depth: usize,
    budget: &mut usize,
) -> Option<PathBuf> {
    let mut entries: Vec<_> = fs::read_dir(folder).ok()?.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    let mut folders = Vec::new();
    for entry in entries {
        *budget = budget.checked_sub(1)?;
        let hidden = entry.file_name().to_string_lossy().starts_with('.');
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_dir() && !hidden {
            folders.push(entry.path());
        } else if entry.file_name() == name {
            return Some(entry.path());
        }
    }
    if depth == 0 {
        return None;
    }
    folders.iter().find_map(|f| search(f, name, depth - 1, budget))
}

/// Typst aborts the whole document on a broken image, so check the header.
fn looks_valid(extension: &str, data: &[u8]) -> bool {
    match extension {
        "png" => data.starts_with(b"\x89PNG"),
        "jpg" | "jpeg" => data.starts_with(b"\xff\xd8"),
        "gif" => data.starts_with(b"GIF8"),
        "webp" => data.starts_with(b"RIFF"),
        "pdf" => data.starts_with(b"%PDF"),
        "svg" => std::str::from_utf8(data).is_ok_and(|s| s.contains("<svg")),
        _ => false,
    }
}

impl Images {
    pub fn new(base: PathBuf) -> Self {
        Self { base, files: Vec::new(), loaded: Vec::new() }
    }

    /// Load an image and return its virtual path.
    pub fn load(&mut self, url: &str) -> Result<String, String> {
        if url.contains("://") || url.starts_with("data:") {
            return Err("web images are not downloaded".into());
        }
        let target = percent_decode(url);
        let extension = extension(&target).ok_or("not a supported image type")?;
        let direct = self.base.join(&target);
        let path = if direct.is_file() {
            direct
        } else {
            let name = Path::new(&target).file_name().ok_or("not a file name")?;
            search(&self.base, name, 4, &mut 20_000).ok_or("file not found")?
        };
        if let Some((_, virtual_path)) = self.loaded.iter().find(|(p, _)| *p == path) {
            return Ok(virtual_path.clone());
        }
        let data = fs::read(&path).map_err(|e| e.to_string())?;
        if !looks_valid(&extension, &data) {
            return Err(format!("file is not a valid .{extension}"));
        }
        let virtual_path = format!("/img/{}.{extension}", self.files.len());
        self.files.push((virtual_path.clone(), data));
        self.loaded.push((path, virtual_path.clone()));
        Ok(virtual_path)
    }
}
