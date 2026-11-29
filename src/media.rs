use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::chapters::Chapter;

pub struct Player {
    pub path: Option<PathBuf>,
    pub chapters: Vec<Chapter>,
    pub duration: f64,
    pub position: f64,
    pub playing: bool,
    pub speed: f32,
    pub volume: f32,
    pub sleep_timer: Option<Instant>,
    last_tick: Instant,
    child: Option<Child>,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            path: None,
            chapters: Vec::new(),
            duration: 0.0,
            position: 0.0,
            playing: false,
            speed: 1.0,
            volume: 1.0,
            sleep_timer: None,
            last_tick: Instant::now(),
            child: None,
        }
    }
}

impl Player {
    pub fn load(&mut self, path: &Path) {
        self.stop_child();
        self.path = Some(path.to_path_buf());
        self.chapters = crate::chapters::ffprobe_chapters(path).unwrap_or_default();
        self.duration = crate::chapters::media_duration(path);
        if self.duration == 0.0 {
            self.duration = self.chapters.last().map(|c| c.end).unwrap_or(0.0);
        }
        self.position = 0.0;
        self.playing = false;
    }

    pub fn is_loaded(&self) -> bool {
        self.path.is_some()
    }

    pub fn current_chapter(&self) -> Option<usize> {
        self.chapters
            .iter()
            .position(|c| self.position >= c.start && self.position < c.end)
            .or_else(|| {
                if self.chapters.is_empty() {
                    None
                } else {
                    Some(self.chapters.len() - 1)
                }
            })
    }

    pub fn play(&mut self) {
        if let Some(p) = &self.path {
            if self.child.is_none() {
                let mut cmd = Command::new("ffplay");
                cmd.args(["-nodisp", "-autoexit", "-loglevel", "quiet"])
                    .arg("-ss")
                    .arg(format!("{:.3}", self.position))
                    .arg(p)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null());
                self.child = cmd.spawn().ok();
            }
        }
        self.playing = true;
        self.last_tick = Instant::now();
    }

    pub fn pause(&mut self) {
        self.playing = false;
        self.stop_child();
    }

    pub fn toggle(&mut self) {
        if self.playing {
            self.pause();
        } else {
            self.play();
        }
    }

    pub fn stop_child(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }

    pub fn seek(&mut self, secs: f64) {
        self.position = secs.clamp(0.0, self.duration.max(0.0));
        let was = self.playing;
        self.stop_child();
        if was {
            self.play();
        }
    }

    pub fn seek_chapter(&mut self, idx: usize) {
        if let Some(c) = self.chapters.get(idx) {
            self.seek(c.start);
        }
    }

    pub fn next_chapter(&mut self) {
        if let Some(i) = self.current_chapter() {
            self.seek_chapter((i + 1).min(self.chapters.len().saturating_sub(1)));
        }
    }

    pub fn prev_chapter(&mut self) {
        if let Some(i) = self.current_chapter() {
            self.seek_chapter(i.saturating_sub(1));
        }
    }

    pub fn tick(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f64();
        self.last_tick = now;
        if self.playing {
            self.position += dt * self.speed as f64;
            if self.duration > 0.0 && self.position >= self.duration {
                self.position = self.duration;
                self.pause();
            }
            if let Some(deadline) = self.sleep_timer {
                if Instant::now() >= deadline {
                    self.pause();
                    self.sleep_timer = None;
                }
            }
            if let Some(c) = &mut self.child {
                if let Ok(Some(_)) = c.try_wait() {
                    self.child = None;
                    self.playing = false;
                }
            }
        }
    }

    pub fn set_sleep_minutes(&mut self, mins: u32) {
        self.sleep_timer = if mins == 0 {
            None
        } else {
            Some(Instant::now() + Duration::from_secs(mins as u64 * 60))
        };
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.stop_child();
    }
}
