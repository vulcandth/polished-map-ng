//! Search GitHub releases only on request. Startup uses no network connection.
use super::*;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    io::{Read, Write},
    process::{Command as Process, Stdio},
};

use identity::{DEV_COMMIT as COMMIT, VERSION};

const DEVELOPMENT_API: &str = "https://api.github.com/repos/vulcandth/polished-map-ng/releases";
const STABLE_API: &str = "https://api.github.com/repos/vulcandth/polished-map-ng/releases/latest";
const RELEASES: &str = "https://github.com/vulcandth/polished-map-ng/releases";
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
    let number = tag.strip_prefix('v').unwrap_or(tag);
    let mut parts = number.split('.');
    let triple = [
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    ];
    (number == format!("{}.{}.{}", triple[0], triple[1], triple[2])).then_some(triple)
}
struct Report {
    text: String,
    tag: String,
    download: Option<Asset>,
}

fn select(bytes: &[u8], commit: Option<&str>, suffix: Option<&str>) -> Result<Report, String> {
    let published = |r: &Release| !r.draft && safe_name(&r.tag_name) && r.published_at.is_some();
    let invalid = "Invalid GitHub release response.";
    let latest = if commit.is_some() {
        let releases: Vec<Release> = serde_json::from_slice(bytes).map_err(|_| invalid)?;
        releases
            .into_iter()
            .filter(published)
            .filter(|r| {
                r.prerelease
                    && r.tag_name.starts_with("dev-")
                    && r.assets
                        .iter()
                        .any(|a| a.name.starts_with("polished-map-ng-dev-"))
            })
            .max_by(|a, b| a.published_at.cmp(&b.published_at))
    } else {
        // The stable release can be older than the first page of development builds.
        let release: Release = serde_json::from_slice(bytes).map_err(|_| invalid)?;
        (published(&release) && !release.prerelease && version(&release.tag_name).is_some())
            .then_some(release)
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
    let download = suffix.filter(|_| !current).and_then(|suffix| {
        let stable_name = format!("polished-map-ng-{}-{suffix}", tag.trim_start_matches('v'));
        latest.assets.into_iter().find(|a| {
            let matches = if commit.is_some() {
                a.name.starts_with("polished-map-ng-dev-")
                    && a.name.ends_with(&format!("-{suffix}"))
            } else {
                a.name == stable_name
            };
            matches
                && safe_name(&a.name)
                && (1..=MAX_ARCHIVE).contains(&a.size)
                && a.digest
                    .as_deref()
                    .and_then(|s| s.strip_prefix("sha256:"))
                    .is_some_and(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        })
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

// Use the system curl and skip local settings. Limit the response because older versions can
// trust Content-Length.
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
                let api = if COMMIT.is_some() {
                    DEVELOPMENT_API
                } else {
                    STABLE_API
                };
                let bytes = fetch(api, 4 * 1024 * 1024)?;
                select(
                    &bytes,
                    COMMIT,
                    target(std::env::consts::OS, std::env::consts::ARCH),
                )
            });
        }
    }

    fn companion(&mut self) -> dialog_host::Companion {
        dialog_host::Companion {
            title: TITLE,
            viewport: egui::ViewportId::from_hash_of("updates"),
            embedded_id: egui::Id::unique("embedded-updates"),
            size: Vec2::new(356.0, 152.0),
            minimum: Vec2::new(330.0, 152.0),
            placement: dialog_host::Placement::Center,
            opening: std::mem::take(&mut self.opening),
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
        let window = self.companion();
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
        let installed = COMMIT.map_or_else(
            || format!("{VERSION} (stable)"),
            |sha| format!("{} (development)", sha.chars().take(8).collect::<String>()),
        );
        let mut download = None;
        let mut retry = false;
        let mut close = false;
        let result = self.report.as_ref();
        let report = result.and_then(|r| r.as_ref().ok());
        let asset = report.and_then(|r| r.download.as_ref());
        let link = report.map_or_else(
            || RELEASES.to_owned(),
            |r| format!("{RELEASES}/tag/{}", r.tag),
        );
        let latest = report.map_or("—", |r| r.tag.as_str());
        let message = match result {
            Some(Ok(r)) => r.text.as_str(),
            Some(Err(error)) => error,
            None => self.progress,
        };
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 6.0);
        let fields = [("Installed:", installed.as_str()), ("Latest:", latest)];
        let font = egui::TextStyle::Body.resolve(ui.style());
        let label_width = fields
            .iter()
            .map(|(label, _)| fonts::width(ui, &font, label))
            .fold(0.0, f32::max);
        ui.set_min_width(ui.available_width().max(310.0));
        // Keep the two values aligned even when a development tag is very long.
        for (label, value) in fields {
            ui.horizontal(|ui| {
                let (slot, _) =
                    ui.allocate_exact_size(Vec2::new(label_width.ceil(), 18.0), Sense::hover());
                widgets::label(ui, slot, label);
                let response = ui.add(egui::Label::new(value).truncate().selectable(true));
                response.on_hover_text(value);
            });
        }
        ui.add(egui::Label::new(egui::RichText::new(message).strong()).truncate())
            .on_hover_text(message);
        ui.hyperlink_to("Open release page", link);
        // Window size controls the space between the content and footer.
        ui.add_space((ui.available_height() - actions::SIZE.y).max(0.0));
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut action = |label: &str| actions::add(ui, label);
                close = action("Close").clicked();
                if let Some(asset) = asset {
                    if action("Download…").on_hover_text(&asset.name).clicked()
                        && let Some(report) = report
                    {
                        download = Some((report.tag.clone(), asset.clone()));
                    }
                } else if matches!(result, Some(Err(_))) {
                    retry = action("Retry").clicked();
                }
            });
        });
        if close || (enabled && ui.input(|i| i.key_pressed(egui::Key::Escape))) {
            self.open = false;
        }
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
    fn center_only_on_open() {
        let mut state = Updates {
            opening: true,
            ..Default::default()
        };
        let parent = Rect::from_min_size(Pos2::new(-700.0, 100.0), Vec2::new(600.0, 400.0));
        let opened = state.companion().builder(parent, Vec2::new(0.0, 32.0));
        assert_eq!(opened.position, Some(Pos2::new(-578.0, 208.0)));
        assert_eq!(opened.min_inner_size, Some(Vec2::new(330., 152.)));
        let next = state.companion().builder(parent, Vec2::new(0.0, 32.0));
        assert_eq!(next.position, None);
        assert_eq!(next.inner_size, None);
    }

    #[test]
    fn update_window_fits_long_tags_and_all_actions() {
        use egui_kittest::{Harness, kittest::Queryable};
        for (width, dpi) in [(330., 1.), (356., 1.5), (330., 2.)] {
            for (report, button) in [
                (
                    Some(Ok(Report {
                        tag: "dev-release-".repeat(12),
                        text: "A new build is available.".into(),
                        download: Some(Asset {
                            name: "build.zip".into(),
                            size: 12,
                            digest: None,
                        }),
                    })),
                    Some("Download…"),
                ),
                (Some(Err("Could not reach GitHub.".into())), Some("Retry")),
                (
                    Some(Ok(Report {
                        tag: "v1.2.3".into(),
                        text: "No matching download.".into(),
                        download: None,
                    })),
                    None,
                ),
                (None, None),
            ] {
                let mut state = Updates {
                    report,
                    ..Default::default()
                };
                let mut h = Harness::builder()
                    .with_pixels_per_point(dpi)
                    .with_context_setup(fonts::install_bundled)
                    .with_size(Vec2::new(width, 152.0))
                    .build_ui(|ui| state.content(ui, true));
                h.run();
                let close = h.get_by_label("Close").rect();
                let link = h.get_by_label("Open release page").rect();
                assert!(link.bottom() < close.top());
                for name in ["Download…", "Retry"] {
                    let action = h.query_by_label(name);
                    assert_eq!(action.is_some(), button == Some(name));
                    if let Some(other) = action {
                        assert!(
                            link.bottom() < other.rect().top()
                                && other.rect().right() < close.left()
                        );
                    }
                }
                let installed = h.get_by_label("Installed:").rect();
                let latest = h.get_by_label("Latest:").rect();
                let text_left = |s| {
                    h.output()
                        .shapes
                        .iter()
                        .find_map(|shape| match &shape.shape {
                            egui::Shape::Text(t) if t.galley.text() == s => Some(t.pos.x),
                            _ => None,
                        })
                        .unwrap()
                };
                assert_eq!(text_left("Installed:"), text_left("Latest:"));
                assert!(installed.bottom() < latest.top() && latest.bottom() < link.top());
                assert!(
                    close.right() <= width
                        && close.bottom() <= 152.0
                        && close.bottom() >= 140.0
                        && close.width() >= 79.0
                );
            }
        }
    }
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
        assert!(select(&data, None, None).is_err());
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
    fn stable_updates_require_the_versioned_asset_for_this_target() {
        let suffixes = [
            "windows-x64.zip",
            "macos-arm64.zip",
            "macos-x64.zip",
            "linux-x64.tar.gz",
            "linux-x64.flatpak",
        ];
        let mut next = version(VERSION).unwrap();
        next[2] += 1;
        let newer = format!("{}.{}.{}", next[0], next[1], next[2]);
        let asset = |name: String| {
            serde_json::json!({
                "name": name, "size": 3, "digest": format!("sha256:{:x}", Sha256::digest(b"abc"))
            })
        };
        let mut assets = vec![
            asset("polished-map-ng-dev-aabbccdd-windows-x64.zip".into()),
            asset(format!("polished-map-ng-{VERSION}-windows-x64.zip")),
        ];
        assets.extend(suffixes.map(|s| asset(format!("polished-map-ng-{newer}-{s}"))));
        let mut release = serde_json::json!({
            "tag_name":format!("v{newer}"), "prerelease":false, "draft":false,
            "target_commitish":"main", "published_at":"2026-12-30", "assets":assets
        });
        let check = |value: &serde_json::Value, suffix| {
            select(&serde_json::to_vec(value).unwrap(), None, Some(suffix))
        };
        for suffix in suffixes {
            let report = check(&release, suffix).unwrap();
            assert_eq!(
                report.download.unwrap().name,
                format!("polished-map-ng-{newer}-{suffix}")
            );
        }
        let windows = suffixes[0];
        assert!(check(&release, "missing").unwrap().download.is_none());
        for field in ["draft", "prerelease"] {
            let mut rejected = release.clone();
            rejected[field] = true.into();
            assert!(check(&rejected, windows).is_err());
        }
        for invalid in [
            "v1.0.0-rc.1",
            "dev-1",
            "vv2.0.0",
            "v2.0",
            "v02.0.0",
            "v2.0.0.0",
        ] {
            let mut rejected = release.clone();
            rejected["tag_name"] = invalid.into();
            assert!(check(&rejected, windows).is_err());
        }
        release["assets"][2]["digest"] = format!("sha256:{}", "g".repeat(64)).into();
        assert!(check(&release, windows).unwrap().download.is_none());
        for tag in [VERSION, "v0.0.1"] {
            release["tag_name"] = tag.into();
            let report = check(&release, windows).unwrap();
            assert_eq!(report.text, "You’re up to date.");
            assert!(report.download.is_none());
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
