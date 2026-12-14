#![windows_subsystem = "windows"]
mod audio;
mod engine;
mod models;
mod refine;
mod ultra;
mod win;
use eframe::egui::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde::{Deserialize, Serialize};
#[cfg(test)]
use std::time::Instant;
use std::{
    fs,
    sync::{atomic::Ordering::Relaxed, mpsc},
    time::Duration,
};
const CREDIT: &str = "https://github.com/kauie";
const MODES: [&str; 4] = ["Auto", "Low-end", "Balanced", "Ultra"];
const GREEN: Color32 = Color32::from_rgb(85, 226, 181);
const INK: Color32 = Color32::from_rgb(13, 36, 33);
#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
struct Prefs {
    dark: bool,
    pin: bool,
    clean: bool,
    size: f32,
    alpha: u8,
    mode: usize,
    keys: [u8; 4],
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            dark: true,
            pin: true,
            clean: false,
            size: 21.,
            alpha: 255,
            mode: 0,
            keys: [32, 77, 84, 80],
        }
    }
}
fn automatic(cores: usize, has_ultra: bool) -> usize {
    match cores {
        0..=3 => 1,
        8.. if has_ultra => 3,
        _ => 2,
    }
}
impl Prefs {
    fn effective(&self) -> usize {
        if self.mode != 0 {
            return self.mode;
        }
        automatic(
            std::thread::available_parallelism().map_or(1, usize::from),
            engine::large_present(),
        )
    }
    fn threads(&self) -> i32 {
        let n = std::thread::available_parallelism().map_or(1, usize::from) as i32;
        match self.effective() {
            1 | 2 => 1,
            _ => 4,
        }
        .min(n)
    }
}
#[derive(Clone, Default, Serialize, Deserialize)]
struct Note {
    id: String,
    name: String,
    text: String,
}
fn write<T: Serialize>(file: &str, data: &T) -> Result<(), String> {
    let p = format!("{file}.tmp");
    fs::write(&p, serde_json::to_vec(data).map_err(|e| e.to_string())?)
        .and_then(|_| fs::rename(&p, file))
        .map_err(|e| format!("Cannot save {file}. {e}"))
}
impl Note {
    fn new() -> Self {
        Self {
            id: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis()
                .to_string(),
            name: win::date(),
            text: String::new(),
        }
    }
    fn path(&self) -> String {
        format!("history/{}.json", self.id)
    }
    fn save(&self) -> Result<(), String> {
        if self.id.is_empty() {
            return Ok(());
        }
        fs::create_dir_all("history").map_err(|e| e.to_string())?;
        write(&self.path(), self)
    }
    fn replace_prefix(&mut self, len: usize, t: String) {
        let rest = self.text[len..].trim().to_owned();
        self.text = t;
        self.append(&rest)
    }
    fn append(&mut self, t: &str) {
        if !t.is_empty() {
            if !self.text.is_empty() && !self.text.ends_with(char::is_whitespace) {
                self.text.push(' ')
            }
            self.text.push_str(t)
        }
    }
}
fn history() -> Vec<Note> {
    let mut v = vec![];
    for f in fs::read_dir("history").into_iter().flatten().flatten() {
        let p = f.path();
        if p.extension().is_some_and(|s| s == "json") {
            if let Some(mut n) = fs::read(&p)
                .ok()
                .and_then(|b| serde_json::from_slice::<Note>(&b).ok())
            {
                n.id = p.file_stem().unwrap().to_string_lossy().into();
                v.push(n)
            }
        }
    }
    v.sort_by(|a, b| b.id.cmp(&a.id));
    v
}
fn icon() -> IconData {
    let mut rgba = vec![];
    for y in 0..64i32 {
        for x in 0..64i32 {
            let mut c = [14, 37, 39, 255];
            if (x - x.clamp(14, 49)).pow(2) + (y - y.clamp(14, 49)).pow(2) > 196 {
                c[3] = 0
            }
            for (i, h) in [6, 14, 21, 10].iter().enumerate() {
                if (x - 9 - 7 * i as i32).abs() <= 2 && (y - 32).abs() < *h {
                    c = [85, 226, 181, 255]
                }
            }
            for j in 0..3 {
                if (y - 23 - 9 * j).abs() <= 2 && x >= 38 && x < 56 - 3 * j {
                    c = [230, 255, 249, 255]
                }
            }
            rgba.extend(c)
        }
    }
    IconData {
        rgba,
        width: 64,
        height: 64,
    }
}
fn main() -> eframe::Result {
    let base = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_owned();
    std::env::set_current_dir(&base).unwrap();
    let opts = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([880., 620.])
            .with_min_inner_size([660., 440.])
            .with_icon(icon()),
        ..Default::default()
    };
    eframe::run_native(
        "ineedtexts",
        opts,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
include!("app.rs");
include!("pages.rs");

#[cfg(test)]
mod tests;
