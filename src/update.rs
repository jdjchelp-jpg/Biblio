// language: Rust, file: src/update.rs, target: Windows 11
// Auto-update against GitHub releases. We shell out to curl.exe (present on
// every Windows 10/11 box) so the app keeps zero HTTP dependencies.

use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub const REPO: &str = "jdjchelp-jpg/Biblio";
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, PartialEq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available { version: String, url: String },
    Downloading { version: String },
    ReadyToInstall(PathBuf),
    Failed(String),
}

pub struct UpdateState {
    pub status: UpdateStatus,
}

impl UpdateState {
    pub fn new() -> Arc<Mutex<Self>> {
        Arc::new(Mutex::new(Self {
            status: UpdateStatus::Idle,
        }))
    }

    pub fn snapshot(state: &Arc<Mutex<Self>>) -> UpdateStatus {
        state.lock().map(|s| s.status.clone()).unwrap_or(UpdateStatus::Idle)
    }
}

/// Compare a dotted version like "v0.2.0" or "0.2.0" against CURRENT.
/// Returns true when `remote` is strictly newer.
pub fn is_newer(remote: &str) -> bool {
    let strip = |s: &str| {
        s.trim_start_matches('v')
            .split('.')
            .map(|p| p.parse::<u64>().unwrap_or(0))
            .collect::<Vec<_>>()
    };
    let mut a = strip(CURRENT);
    let mut b = strip(remote);
    while a.len() < 3 {
        a.push(0);
    }
    while b.len() < 3 {
        b.push(0);
    }
    b > a
}

fn curl_get(url: &str) -> Result<String, String> {
    let out = Command::new("curl.exe")
        .args([
            "-sSL",
            "--fail",
            "--connect-timeout",
            "15",
            "--max-time",
            "40",
            "-H",
            "User-Agent: Biblio-Updater",
            "-H",
            "Accept: application/vnd.github+json",
        ])
        .arg(url)
        .output()
        .map_err(|e| format!("could not run curl: {e}"))?;
    if !out.status.success() {
        return Err(format!("curl failed: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("bad utf8: {e}"))
}

/// Kick off an update check on a background thread; the UI polls the shared state.
pub fn spawn_check(state: Arc<Mutex<UpdateState>>, ctx: egui::Context) {
    if let Ok(mut s) = state.lock() {
        if matches!(s.status, UpdateStatus::Checking | UpdateStatus::Downloading { .. }) {
            return;
        }
        s.status = UpdateStatus::Checking;
    }
    std::thread::spawn(move || {
        let result = check_latest();
        if let Ok(mut s) = state.lock() {
            match result {
                Ok(Some((version, url))) => {
                    s.status = UpdateStatus::Available { version, url };
                }
                Ok(None) => s.status = UpdateStatus::UpToDate,
                Err(e) => s.status = UpdateStatus::Failed(e),
            }
        }
        ctx.request_repaint();
    });
}

fn check_latest() -> Result<Option<(String, String)>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let body = curl_get(&url)?;
    let json: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("bad release json: {e}"))?;
    let tag = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if tag.is_empty() {
        return Err("release has no tag_name".to_string());
    }
    if !is_newer(&tag) {
        return Ok(None);
    }
    // Prefer the installer, fall back to the portable zip.
    let mut installer = None;
    if let Some(assets) = json.get("assets").and_then(|a| a.as_array()) {
        for a in assets {
            let name = a.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let dl = a.get("browser_download_url").and_then(|u| u.as_str());
            if let Some(dl) = dl {
                if name.starts_with("Biblio-Setup") && name.ends_with(".exe") {
                    installer = Some(dl.to_string());
                    break;
                }
            }
        }
    }
    let dl = installer.ok_or_else(|| "no installer asset in latest release".to_string())?;
    Ok(Some((tag, dl)))
}

/// Download the installer to the temp dir on a background thread.
pub fn spawn_download(state: Arc<Mutex<UpdateState>>, ctx: egui::Context, url: String, version: String) {
    if let Ok(mut s) = state.lock() {
        s.status = UpdateStatus::Downloading {
            version: version.clone(),
        };
    }
    std::thread::spawn(move || {
        let target = std::env::temp_dir().join(format!("Biblio-Setup-{version}.exe"));
        let res = Command::new("curl.exe")
            .args(["-sSL", "--fail", "--max-time", "300", "-H", "User-Agent: Biblio-Updater", "-o"])
            .arg(&target)
            .arg(&url)
            .status();
        if let Ok(mut s) = state.lock() {
            match res {
                Ok(st) if st.success() && target.exists() => {
                    s.status = UpdateStatus::ReadyToInstall(target);
                }
                Ok(st) => s.status = UpdateStatus::Failed(format!("download failed ({st})")),
                Err(e) => s.status = UpdateStatus::Failed(format!("curl error: {e}")),
            }
        }
        ctx.request_repaint();
    });
}

/// Launch the downloaded installer and let it replace the running copy.
pub fn run_installer(path: &std::path::Path) -> std::io::Result<()> {
    let _ = Command::new(path).arg("/SILENT").spawn()?;
    let _ = Duration::from_millis(0);
    Ok(())
}
