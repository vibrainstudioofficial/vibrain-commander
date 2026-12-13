use serde::Deserialize;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const PRIMARY_RELEASE_API: &str = "https://commander.vibrain.id/api/latest-release";
pub const FALLBACK_GITHUB_API: &str =
    "https://api.github.com/repos/vibrainstudioofficial/vibrain-commander/releases/latest";

#[derive(Debug, Clone, Deserialize)]
pub struct ReleaseInfo {
    pub version: String,
    #[serde(default)]
    pub published_at: String,
    #[serde(default)]
    pub html_url: String,
    #[serde(default)]
    pub setup_url: String,
    #[serde(default)]
    pub setup_size: u64,
    #[serde(default)]
    pub portable_url: String,
    #[serde(default)]
    pub portable_size: u64,
}

#[derive(Debug, Clone)]
pub enum UpdateCheckOutcome {
    UpdateAvailable(ReleaseInfo),
    UpToDate { current: String },
}

#[derive(Debug, Clone)]
pub enum UpdateInstallEvent {
    Progress { downloaded: u64, total: u64 },
    Installing,
    ReadyToExit,
    Cancelled,
    Failed(String),
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    #[serde(default)]
    published_at: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

#[derive(Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

pub fn is_portable_install() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("portable.flag").exists()))
        .unwrap_or(false)
}

pub fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(current: &str, latest: &str) -> bool {
    match (parse_semver(current), parse_semver(latest)) {
        (Some(c), Some(l)) => l > c,
        _ => false,
    }
}

fn build_agent(connect_secs: u64, global_secs: Option<u64>) -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build();
    let mut builder = ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_connect(Some(Duration::from_secs(connect_secs)))
        .user_agent(format!("VibrainCommander/{}", CURRENT_VERSION));
    if let Some(g) = global_secs {
        builder = builder.timeout_global(Some(Duration::from_secs(g)));
    }
    builder.build().into()
}

pub fn fetch_latest_release() -> Result<ReleaseInfo, String> {
    let agent = build_agent(8, Some(15));

    // 1. Primary: Cloudflare Worker edge-cached endpoint (fast, no GitHub API rate limit)
    if let Ok(mut resp) = agent.get(PRIMARY_RELEASE_API).call() {
        if let Ok(info) = resp.body_mut().read_json::<ReleaseInfo>() {
            if !info.version.is_empty()
                && (!info.setup_url.is_empty() || !info.portable_url.is_empty())
            {
                return Ok(info);
            }
        }
    }

    // 2. Fallback: GitHub Releases API directly
    let mut resp = agent
        .get(FALLBACK_GITHUB_API)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Failed to reach update server: {}", e))?;

    let gh: GitHubRelease = resp
        .body_mut()
        .read_json()
        .map_err(|e| format!("Invalid release metadata: {}", e))?;

    let setup = gh.assets.iter().find(|a| a.name.ends_with("-setup.exe"));
    let portable = gh.assets.iter().find(|a| a.name.ends_with("-portable.zip"));

    Ok(ReleaseInfo {
        version: gh.tag_name,
        published_at: gh.published_at.chars().take(10).collect(),
        html_url: gh.html_url,
        setup_url: setup
            .map(|a| a.browser_download_url.clone())
            .unwrap_or_default(),
        setup_size: setup.map(|a| a.size).unwrap_or(0),
        portable_url: portable
            .map(|a| a.browser_download_url.clone())
            .unwrap_or_default(),
        portable_size: portable.map(|a| a.size).unwrap_or(0),
    })
}

pub fn check_for_update() -> Result<UpdateCheckOutcome, String> {
    let info = fetch_latest_release()?;
    if is_newer_version(CURRENT_VERSION, &info.version) {
        Ok(UpdateCheckOutcome::UpdateAvailable(info))
    } else {
        Ok(UpdateCheckOutcome::UpToDate {
            current: format!("v{}", CURRENT_VERSION),
        })
    }
}

/// Streams the update package to `%TEMP%`, then triggers a fully silent install & relaunch.
pub fn execute_silent_update(
    release: ReleaseInfo,
    tx: &mpsc::Sender<UpdateInstallEvent>,
    cancel: &Arc<AtomicBool>,
    notify_ui: &(dyn Fn() + Send + Sync),
) {
    let portable = is_portable_install();
    let (url, fallback_size, ext) = if portable && !release.portable_url.is_empty() {
        (release.portable_url.as_str(), release.portable_size, "zip")
    } else if !release.setup_url.is_empty() {
        (release.setup_url.as_str(), release.setup_size, "exe")
    } else {
        let _ = tx.send(UpdateInstallEvent::Failed(
            "No downloadable package URL found in release.".to_string(),
        ));
        notify_ui();
        return;
    };

    let clean_ver: String = release
        .version
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-')
        .collect();
    let temp_path = std::env::temp_dir().join(format!(
        "VibrainCommander-update-{}.{}",
        clean_ver, ext
    ));

    if let Err(e) = download_file(url, fallback_size, &temp_path, tx, cancel, notify_ui) {
        let _ = fs::remove_file(&temp_path);
        if cancel.load(Ordering::Relaxed) {
            let _ = tx.send(UpdateInstallEvent::Cancelled);
        } else {
            let _ = tx.send(UpdateInstallEvent::Failed(e));
        }
        notify_ui();
        return;
    }

    if cancel.load(Ordering::Relaxed) {
        let _ = fs::remove_file(&temp_path);
        let _ = tx.send(UpdateInstallEvent::Cancelled);
        notify_ui();
        return;
    }

    let _ = tx.send(UpdateInstallEvent::Installing);
    notify_ui();

    let launch_res = if portable && ext == "zip" {
        launch_silent_portable_update(&temp_path)
    } else {
        launch_silent_inno_setup(&temp_path)
    };

    match launch_res {
        Ok(()) => {
            let _ = tx.send(UpdateInstallEvent::ReadyToExit);
        }
        Err(e) => {
            let _ = tx.send(UpdateInstallEvent::Failed(e));
        }
    }
    notify_ui();
}

fn download_file(
    url: &str,
    fallback_total: u64,
    dest: &Path,
    tx: &mpsc::Sender<UpdateInstallEvent>,
    cancel: &Arc<AtomicBool>,
    notify_ui: &(dyn Fn() + Send + Sync),
) -> Result<(), String> {
    let agent = build_agent(15, None);
    let mut resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("Download failed: {}", e))?;

    let total = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(fallback_total);

    let mut reader = resp.body_mut().as_reader();
    let mut out = File::create(dest)
        .map_err(|e| format!("Cannot create temp file {}: {}", dest.display(), e))?;

    let mut buf = vec![0u8; 64 * 1024];
    let mut downloaded: u64 = 0;
    let mut last_emit = Instant::now() - Duration::from_secs(1);

    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("Cancelled".to_string());
        }
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("Network read error: {}", e))?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])
            .map_err(|e| format!("Disk write error: {}", e))?;
        downloaded += n as u64;

        if last_emit.elapsed() >= Duration::from_millis(60) {
            last_emit = Instant::now();
            let _ = tx.send(UpdateInstallEvent::Progress { downloaded, total });
            notify_ui();
        }
    }

    out.flush()
        .map_err(|e| format!("Disk flush error: {}", e))?;

    if downloaded < 64 * 1024 {
        return Err("Downloaded update file appears incomplete or corrupted.".to_string());
    }

    let _ = tx.send(UpdateInstallEvent::Progress {
        downloaded,
        total: total.max(downloaded),
    });
    notify_ui();
    Ok(())
}

/// Launches Inno Setup installer completely silently and restarts Vibrain Commander upon completion.
fn launch_silent_inno_setup(installer_path: &Path) -> Result<(), String> {
    Command::new(installer_path)
        .args([
            "/VERYSILENT",
            "/SUPPRESSMSGBOXES",
            "/NORESTART",
            "/CLOSEAPPLICATIONS",
            "/RESTARTAPPLICATIONS",
            "/SP-",
        ])
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to launch silent installer: {}", e))
}

/// Silently extracts the new Portable ZIP over the current portable folder once this process exits,
/// preserving `config.toml` and `portable.flag`, then relaunches the executable.
fn launch_silent_portable_update(zip_path: &Path) -> Result<(), String> {
    let exe_path = std::env::current_exe()
        .map_err(|e| format!("Cannot locate current executable: {}", e))?;
    let exe_dir = exe_path
        .parent()
        .ok_or_else(|| "Cannot determine executable folder.".to_string())?;
    let exe_name = exe_path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "VibrainCommander.exe".to_string());

    let pid = std::process::id();
    let stage_dir: PathBuf = std::env::temp_dir().join(format!("vc-portable-stage-{}", pid));

    let ps_script = format!(
        "$ProgressPreference='SilentlyContinue'; \
         for ($i=0; $i -lt 30; $i++) {{ if (-not (Get-Process -Id {pid} -ErrorAction SilentlyContinue)) {{ break }}; Start-Sleep -Milliseconds 300 }}; \
         if (Test-Path '{stage}') {{ Remove-Item -Recurse -Force '{stage}' }}; \
         Expand-Archive -Path '{zip}' -DestinationPath '{stage}' -Force; \
         $newExe = Join-Path '{stage}' 'VibrainCommander.exe'; \
         if (Test-Path $newExe) {{ Copy-Item -Force $newExe '{dst_exe}' }}; \
         foreach ($f in @('README.md','LICENSE')) {{ $p = Join-Path '{stage}' $f; if (Test-Path $p) {{ Copy-Item -Force $p (Join-Path '{dst_dir}' $f) }} }}; \
         Remove-Item -Recurse -Force '{stage}' -ErrorAction SilentlyContinue; \
         Remove-Item -Force '{zip}' -ErrorAction SilentlyContinue; \
         Start-Process -FilePath '{dst_exe}'",
        pid = pid,
        stage = escape_ps(&stage_dir),
        zip = escape_ps(zip_path),
        dst_exe = escape_ps(&exe_dir.join(&exe_name)),
        dst_dir = escape_ps(exe_dir),
    );

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        Command::new("powershell.exe")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_script])
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map(|_| ())
            .map_err(|e| format!("Failed to start portable updater: {}", e))
    }
    #[cfg(not(windows))]
    {
        let _ = ps_script;
        Err("Silent portable update is only supported on Windows.".to_string())
    }
}

fn escape_ps(p: &Path) -> String {
    p.to_string_lossy().replace('\'', "''")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_correctly() {
        assert_eq!(parse_semver("1.0.0"), Some((1, 0, 0)));
        assert_eq!(parse_semver("v1.2.3-beta.1"), Some((1, 2, 3)));
        assert!(is_newer_version("0.1.0", "v1.0.0"));
        assert!(is_newer_version("1.0.0", "1.0.1"));
        assert!(is_newer_version("1.0.9", "v1.1.0"));
        assert!(!is_newer_version("1.0.0", "v1.0.0"));
        assert!(!is_newer_version("1.1.0", "1.0.9"));
    }

    #[test]
    fn builds_native_tls_agent_without_panic() {
        let _agent = build_agent(5, Some(10));
    }

    #[test]
    #[ignore]
    fn live_check_for_update_succeeds() {
        let res = check_for_update();
        assert!(res.is_ok(), "live update check failed: {:?}", res);
    }
}
