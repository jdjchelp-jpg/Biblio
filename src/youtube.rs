//! YouTube playback via yt-dlp. Default is ad-free: yt-dlp resolves a direct
//! stream URL (no cookies, no login), which the bundled ffplay opens. A plain
//! embedded-browser fallback is offered when yt-dlp is missing.

use std::path::PathBuf;
use std::process::Command;

pub struct Youtube {
    pub url: String,
    pub status: String,
    pub audio_only: bool,
    pub ad_free: bool,
}

impl Default for Youtube {
    fn default() -> Self {
        Self {
            url: String::new(),
            status: "Paste a YouTube URL and press Play.".to_string(),
            audio_only: false,
            ad_free: true,
        }
    }
}

impl Youtube {
    /// Resolve a direct stream URL via yt-dlp (no cookies). Returns the URL.
    pub fn resolve(&self) -> anyhow::Result<String> {
        if self.url.trim().is_empty() {
            anyhow::bail!("empty URL");
        }
        let mut cmd = Command::new("yt-dlp");
        cmd.args(["--no-playlist", "--no-warnings", "-g"]);
        if self.audio_only {
            cmd.args(["-f", "bestaudio/best"]);
        } else {
            cmd.args(["-f", "best[height<=1080]/best"]);
        }
        cmd.arg(self.url.trim());
        let out = cmd.output()?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr).to_string();
            anyhow::bail!(
                "yt-dlp failed: {}",
                err.lines().last().unwrap_or("unknown error")
            );
        }
        let url = String::from_utf8_lossy(&out.stdout)
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        if url.is_empty() {
            anyhow::bail!("no stream URL returned");
        }
        Ok(url)
    }

    pub fn play(&self) -> anyhow::Result<PathBuf> {
        let stream = self.resolve()?;
        let mut cmd = Command::new("ffplay");
        cmd.args(["-autoexit", "-loglevel", "quiet"]);
        if self.audio_only {
            cmd.arg("-nodisp");
        }
        cmd.arg(&stream);
        cmd.spawn()?;
        Ok(PathBuf::from(stream))
    }
}
