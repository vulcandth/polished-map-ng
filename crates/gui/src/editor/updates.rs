//! User-initiated GitHub release checks. No updater process or startup network I/O.
use super::*;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    process::{Command as Process, Stdio},
};

const API: &str = "https://api.github.com/repos/vulcandth/polished-map-ng/releases";
const RELEASES: &str = "https://github.com/vulcandth/polished-map-ng/releases";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const COMMIT: Option<&str> = option_env!("POLISHED_MAP_DEV_COMMIT");
const TITLE: &str = "Check for Updates";
const MAX_ARCHIVE: usize = 128 * 1024 * 1024;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    published_at: Option<String>,
    target_commitish: String,
    assets: Vec<Asset>,
}
#[derive(Clone, Deserialize)]
struct Asset {
    name: String,
    digest: Option<String>,
    size: usize,
}

fn target(os: &str, arch: &str) -> Option<&'static str> {
    match (os, arch) {
        ("windows", "x86_64") => Some("windows-x64.zip"),
        ("linux", "x86_64") if !std::path::Path::new("/.flatpak-info").exists() => {
            Some("linux-x64.tar.gz")
        }
        ("linux", "x86_64") => Some("linux-x64.flatpak"),
        ("macos", "aarch64") => Some("macos-arm64.zip"),
        ("macos", "x86_64") => Some("macos-x64.zip"),
        _ => None,
    }
}

fn safe_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 160
        && !name.starts_with('.')
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}
fn version(tag: &str) -> Option<[u32; 3]> {
    let mut parts = tag.trim_start_matches('v').split('.');
    let triple = [
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ];
    parts.next().is_none().then_some(triple)
}
struct Report {
    text: String,
    tag: String,
    download: Option<Asset>,
}

fn select(bytes: &[u8], commit: Option<&str>, suffix: Option<&str>) -> Result<Report, String> {
    let releases: Vec<Release> =
        serde_json::from_slice(bytes).map_err(|_| "Invalid GitHub release response.")?;
    let releases = releases
        .into_iter()
        .filter(|r| !r.draft && safe_name(&r.tag_name) && r.published_at.is_some());
    let latest = if commit.is_some() {
        releases
            .filter(|r| {
                r.prerelease
                    && r.tag_name.starts_with("dev-")
                    && r.assets
                        .iter()
                        .any(|a| a.name.starts_with("polished-map-ng-dev-"))
            })
            .max_by(|a, b| a.published_at.cmp(&b.published_at))
    } else {
        releases
            .filter(|r| !r.prerelease && version(&r.tag_name).is_some())
            .max_by_key(|r| version(&r.tag_name))
    }
    .ok_or("No published builds found for this channel.")?;
    let tag = latest.tag_name;
    let current = if let Some(sha) = commit {
        latest.target_commitish == sha
            || latest.assets.iter().any(|a| {
                a.name.starts_with(&format!(
                    "polished-map-ng-dev-{}-",
                    sha.chars().take(8).collect::<String>()
                ))
            })
    } else {
        version(&tag) <= version(VERSION)
    };
    let download = latest.assets.into_iter().find(|a| {
        !current
            && safe_name(&a.name)
            && a.name.starts_with(if commit.is_some() {
                "polished-map-ng-dev-"
            } else {
                "polished-map-ng-"
            })
            && suffix.is_some_and(|s| a.name.ends_with(&format!("-{s}")))
            && (1..=MAX_ARCHIVE).contains(&a.size)
            && a.digest
                .as_ref()
                .is_some_and(|s| s.starts_with("sha256:") && s.len() == 71)
    });
    let text = if current {
        "You’re up to date."
    } else if download.is_some() {
        "A new build is available."
    } else {
        "See the release page for available downloads."
    };
    Ok(Report {
        text: text.into(),
        tag,
        download,
    })
}

// Use only the OS-provided curl, without local curl configuration. Bound
// reads ourselves too, since older curl versions trust Content-Length.
fn fetch(url: &str, limit: usize) -> Result<Vec<u8>, String> {
    #[cfg(windows)]
    let path =
        PathBuf::from(std::env::var_os("SystemRoot").ok_or("Windows directory unavailable")?)
            .join("System32/curl.exe");
    #[cfg(not(windows))]
    let path = "/usr/bin/curl";
    let mut cmd = Process::new(path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .args([
            "--disable",
            "--silent",
            "--location",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--connect-timeout",
            "10",
            "--max-time",
            "120",
            "--user-agent",
            "Polished-Map-NG",
            "--write-out",
            "%{http_code}",
            url,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "System curl is unavailable. Open the releases page.")?;
    let mut data = Vec::new();
    let result = child
        .stdout
        .take()
        .expect("piped stdout")
        .take(limit as u64 + 4)
        .read_to_end(&mut data);
    if data.len() > limit + 3 || result.is_err() {
        let _ = child.kill();
    }
    let status = child
        .wait()
        .map_err(|_| "Could not complete the request.")?;
    if !status.success() || data.len() < 3 || data.len() > limit + 3 || result.is_err() {
        return Err("Could not reach GitHub. Check your connection and retry.".into());
    }
    match &data[data.len() - 3..] {
        b"200" => {
            data.truncate(data.len() - 3);
            Ok(data)
        }
        b"403" | b"429" => Err("GitHub denied or rate-limited the request. Retry later.".into()),
        _ => Err("GitHub could not serve this request. Retry later.".into()),
    }
}

fn store(path: &std::path::Path, asset: &Asset, bytes: &[u8]) -> Result<(), String> {
    if bytes.len() != asset.size
        || asset.digest.as_deref() != Some(&format!("sha256:{:x}", Sha256::digest(bytes)))
    {
        return Err("Download verification failed. No archive was saved.".into());
    }
    let mut file = tempfile::NamedTempFile::new_in(path.parent().ok_or("Invalid destination")?)
        .map_err(|e| e.to_string())?;
    file.write_all(bytes).map_err(|e| e.to_string())?;
    file.persist_noclobber(path)
        .map_err(|e| e.error.to_string())?;
    Ok(())
}

type Outcome = Result<Report, String>;

#[derive(Default)]
pub(super) struct Updates {
    open: bool,
    opening: bool,
    worker: Option<mpsc::Receiver<Outcome>>,
    report: Option<Outcome>,
    progress: &'static str,
}

impl Updates {
    fn start(
        &mut self,
        ctx: &egui::Context,
        progress: &'static str,
        task: impl FnOnce() -> Outcome + Send + 'static,
    ) {
        self.progress = progress;
        self.report = None;
        let (tx, rx) = mpsc::channel();
        self.worker = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(task());
            ctx.request_repaint_of(egui::ViewportId::ROOT);
        });
    }

    pub fn check(&mut self, ctx: &egui::Context) {
        self.opening = !self.open;
        self.open = true;
        if self.worker.is_none() {
            self.start(ctx, "Checking GitHub Releases…", || {
                let bytes = fetch(API, 4 * 1024 * 1024)?;
                select(
                    &bytes,
                    COMMIT,
                    target(std::env::consts::OS, std::env::consts::ARCH),
                )
            });
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, enabled: bool) {
        if let Some(rx) = &self.worker {
            match rx.try_recv() {
                Ok(result) => self.report = Some(result),
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.report = Some(Err("Update check interrupted.".into()))
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
            if self.report.is_some() {
                self.worker = None;
            }
        }
        if !self.open {
            return;
        }
        let window = dialog_host::Companion {
            title: TITLE,
            viewport: egui::ViewportId::from_hash_of("updates"),
            embedded_id: egui::Id::unique("embedded-updates"),
            size: Vec2::new(420.0, 170.0),
            opening: std::mem::take(&mut self.opening),
        };
        if window.show(ctx, enabled, |ui| {
            if ctx.embed_viewports() {
                self.content(ui, enabled);
            } else {
                egui::CentralPanel::default().show(ui, |ui| self.content(ui, enabled));
            }
        }) {
            self.open = false;
        }
    }

    fn content(&mut self, ui: &mut egui::Ui, enabled: bool) {
        ui.label(match COMMIT {
            Some(sha) => format!(
                "Installed development build  {}",
                sha.chars().take(8).collect::<String>()
            ),
            None => format!("Installed version  {VERSION} (stable channel)"),
        });
        let mut download = None;
        let mut retry = false;
        let mut link = RELEASES.to_owned();
        match &self.report {
            Some(Ok(report)) => {
                ui.label(format!("Latest release  {}", report.tag));
                ui.label(&report.text);
                link = format!("{RELEASES}/tag/{}", report.tag);
                if let Some(asset) = &report.download
                    && ui.button("Download…").on_hover_text(&asset.name).clicked()
                {
                    download = Some((report.tag.clone(), asset.clone()));
                }
            }
            Some(Err(error)) => {
                ui.label(error);
                retry = ui.button("Retry").clicked();
            }
            None => {
                ui.label(self.progress);
            }
        }
        ui.horizontal(|ui| {
            ui.hyperlink_to("Open release page", link);
            if ui.button("Close").clicked()
                || (enabled && ui.input(|i| i.key_pressed(egui::Key::Escape)))
            {
                self.open = false;
            }
        });
        if retry {
            self.check(ui.ctx());
        }
        if let Some((tag, asset)) = download
            && let Some(path) = rfd::FileDialog::new()
                .set_file_name(&asset.name)
                .save_file()
        {
            if path.exists() {
                self.report = Some(Err(
                    "Choose a new filename. Existing files are protected.".into()
                ));
                return;
            }
            self.start(ui.ctx(), "Downloading and verifying…", move || {
                let data = fetch(
                    &format!("{RELEASES}/download/{tag}/{}", asset.name),
                    asset.size,
                )?;
                store(&path, &asset, &data)?;
                Ok(Report {
                    text: "Archive verified and saved. Install it manually.".into(),
                    tag,
                    download: None,
                })
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_selection_is_channel_and_cpu_specific() {
        let assets: Vec<_> = [
            "windows-x64.zip",
            "macos-arm64.zip",
            "macos-x64.zip",
            "linux-x64.tar.gz",
            "linux-x64.flatpak",
        ]
        .map(|suffix| {
            serde_json::json!({
                "name":format!("polished-map-ng-dev-aabbccdd-{suffix}"),
                "size":3,"digest":format!("sha256:{:x}",Sha256::digest(b"abc"))
            })
        })
        .into();
        let data=serde_json::to_vec(&serde_json::json!([
            {"tag_name":"dev-new","prerelease":true,"draft":false,"target_commitish":"aabbccdd","published_at":"2026-12-12","assets":assets},
            {"tag_name":"v1.0.0","prerelease":false,"draft":false,"target_commitish":"stable","published_at":"2026-12-11","assets":[]}
        ])).unwrap();
        assert_eq!(select(&data, None, None).unwrap().tag, "v1.0.0");
        assert!(
            select(&data, Some("aabbccdd"), Some("windows-x64.zip"))
                .unwrap()
                .download
                .is_none()
        );
        assert!(select(&data, Some("old"), None).unwrap().download.is_none());
        for (os, cpu, suffix) in [
            ("macos", "aarch64", "macos-arm64.zip"),
            ("macos", "x86_64", "macos-x64.zip"),
            ("windows", "x86_64", "windows-x64.zip"),
            ("linux", "x86_64", "linux-x64.tar.gz"),
        ] {
            let report = select(&data, Some("older"), target(os, cpu)).unwrap();
            assert!(report.download.unwrap().name.ends_with(suffix));
        }
        for input in [b"[]".as_slice(), b"bad", b"{}", b"[{}]"] {
            assert!(select(input, None, None).is_err());
        }
    }
    #[test]
    fn download_is_verified_and_never_clobbers() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("build.zip");
        let asset = Asset {
            name: "build.zip".into(),
            size: 3,
            digest: Some(format!("sha256:{:x}", Sha256::digest(b"abc"))),
        };
        assert!(store(&path, &asset, b"bad").is_err());
        assert!(!path.exists());
        store(&path, &asset, b"abc").unwrap();
        assert!(store(&path, &asset, b"abc").is_err());
        assert_eq!(std::fs::read(path).unwrap(), b"abc");
    }
}
