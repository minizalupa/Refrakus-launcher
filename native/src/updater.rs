use serde::Serialize;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use std::process::Command;

use crate::common::{APP_VERSION, DEFAULT_GITHUB_REPO, RUNTIME_ASSET_DXR10, RUNTIME_ASSET_DXR11};

#[derive(Debug, Clone, Serialize)]
pub struct ReleaseItem {
    pub tag: String,
    pub version: String,
    pub title: String,
    pub notes: String,
    pub published_at: String,
    pub download_url: String,
    pub asset_name: String,
    pub is_current: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheckResult {
    pub ok: bool,
    pub current_version: String,
    pub latest_version: String,
    pub tag: String,
    pub update_available: bool,
    pub notes: String,
    pub download_url: String,
    pub asset_name: String,
    pub releases: Vec<ReleaseItem>,
    pub error: Option<String>,
}

pub fn parse_version(v: &str) -> Vec<u32> {
    let cleaned = v.trim().trim_start_matches(['v', 'V']);
    let mut nums = Vec::new();
    let mut cur = String::new();
    for ch in cleaned.chars() {
        if ch.is_ascii_digit() {
            cur.push(ch);
        } else if !cur.is_empty() {
            if let Ok(n) = cur.parse::<u32>() {
                nums.push(n);
            }
            cur.clear();
        }
    }
    if !cur.is_empty() {
        if let Ok(n) = cur.parse::<u32>() {
            nums.push(n);
        }
    }
    if nums.is_empty() {
        nums.push(0);
    }
    nums
}

pub fn is_newer(remote: &str, local: &str) -> bool {
    parse_version(remote) > parse_version(local)
}

fn extract_tag_text(block: &str, tag: &str) -> String {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    if let Some(start) = block.find(&open) {
        if let Some(gt) = block[start..].find('>') {
            let content_start = start + gt + 1;
            if let Some(end) = block[content_start..].find(&close) {
                return block[content_start..content_start + end].to_string();
            }
        }
    }
    String::new()
}

fn extract_link_href(block: &str) -> String {
    if let Some(pos) = block.find("<link") {
        let rest = &block[pos..];
        if let Some(end) = rest.find('>') {
            let tag = &rest[..end];
            if let Some(hp) = tag.find("href=\"") {
                let after = &tag[hp + 6..];
                if let Some(q) = after.find('"') {
                    return after[..q].to_string();
                }
            }
        }
    }
    String::new()
}

fn html_unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
}

fn strip_html(raw: &str) -> String {
    let decoded = html_unescape(raw);
    let with_breaks = decoded
        .replace("<br/>", "\n")
        .replace("<br />", "\n")
        .replace("<br>", "\n")
        .replace("</p>", "\n")
        .replace("</li>", "\n")
        .replace("</h2>", "\n")
        .replace("</h3>", "\n")
        .replace("<li>", "• ");
    let mut out = String::with_capacity(with_breaks.len());
    let mut in_tag = false;
    for ch in with_breaks.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn check_github_updates(repo_opt: Option<&str>) -> UpdateCheckResult {
    let repo = repo_opt
        .map(|s| s.trim().trim_matches('/'))
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_GITHUB_REPO);

    let url = format!("https://github.com/{repo}/releases.atom");
    let body = match ureq::get(&url).set("User-Agent", "Refrakus-Launcher").call() {
        Ok(resp) => match resp.into_string() {
            Ok(s) => s,
            Err(e) => {
                return UpdateCheckResult {
                    ok: false,
                    current_version: APP_VERSION.to_string(),
                    latest_version: APP_VERSION.to_string(),
                    tag: String::new(),
                    update_available: false,
                    notes: String::new(),
                    download_url: String::new(),
                    asset_name: String::new(),
                    releases: vec![],
                    error: Some(format!("Failed to read update feed: {e}")),
                };
            }
        },
        Err(e) => {
            return UpdateCheckResult {
                ok: false,
                current_version: APP_VERSION.to_string(),
                latest_version: APP_VERSION.to_string(),
                tag: String::new(),
                update_available: false,
                notes: String::new(),
                download_url: String::new(),
                asset_name: String::new(),
                releases: vec![],
                error: Some(format!("Failed to check for updates: {e}")),
            };
        }
    };

    let mut releases = Vec::new();
    for chunk in body.split("<entry>").skip(1) {
        let entry = chunk.split("</entry>").next().unwrap_or(chunk);
        let href = extract_link_href(entry);
        let tag = href.trim_end_matches('/').rsplit('/').next().unwrap_or("").trim().to_string();
        if tag.is_empty() {
            continue;
        }
        let ver = tag.trim_start_matches(['v', 'V']).to_string();
        if ver == "1.0.17" {
            continue;
        }
        let title = html_unescape(extract_tag_text(entry, "title").trim());
        let updated = extract_tag_text(entry, "updated");
        let date = updated.chars().take(10).collect::<String>();
        let notes = strip_html(&extract_tag_text(entry, "content"));
        #[cfg(windows)]
        let asset_name = "RefrakusLauncher_Setup.exe".to_string();
        #[cfg(not(windows))]
        let asset_name = "RefrakusLauncher-linux-x86_64".to_string();
        let dl_url = format!("https://github.com/{repo}/releases/download/{tag}/{asset_name}");

        releases.push(ReleaseItem {
            is_current: parse_version(&ver) == parse_version(APP_VERSION),
            tag,
            version: ver,
            title,
            notes,
            published_at: date,
            download_url: dl_url,
            asset_name,
        });
    }

    releases.sort_by(|a, b| parse_version(&b.version).cmp(&parse_version(&a.version)));

    if let Some(latest) = releases.first().cloned() {
        UpdateCheckResult {
            ok: true,
            current_version: APP_VERSION.to_string(),
            latest_version: latest.version.clone(),
            tag: latest.tag.clone(),
            update_available: is_newer(&latest.version, APP_VERSION),
            notes: latest.notes.clone(),
            download_url: latest.download_url.clone(),
            asset_name: latest.asset_name.clone(),
            releases,
            error: None,
        }
    } else {
        UpdateCheckResult {
            ok: true,
            current_version: APP_VERSION.to_string(),
            latest_version: APP_VERSION.to_string(),
            tag: String::new(),
            update_available: false,
            notes: String::new(),
            download_url: String::new(),
            asset_name: String::new(),
            releases,
            error: None,
        }
    }
}

/// Removes leftover installers, aborted runtime downloads, and `.bak`/`.old` files from older versions.
/// Never touches `data/` (saves), `cache/`, `cache-dxr11/`, `logs/`, `mods/`, or user configs.
pub fn cleanup_old_versions(larp_dir: &str) {
    let tmp = std::env::temp_dir();

    // 1. Old downloaded launcher installers & aborted runtime archives (both new and legacy names)
    for sub in [
        "RefrakusLauncher_Update",
        "RefrakusLauncher_Runtime",
        "GTA6Launcher_Update",
        "GTA6Launcher_Runtime",
    ] {
        let dir = tmp.join(sub);
        if dir.is_dir() {
            if let Ok(entries) = fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_file() {
                        let _ = fs::remove_file(&p);
                    } else if p.is_dir() {
                        let _ = fs::remove_dir_all(&p);
                    }
                }
            }
            let _ = fs::remove_dir(&dir);
        }
    }

    // 2. Old .bak / .old / .tmp backups next to current launcher executable
    if let Ok(cur_exe) = std::env::current_exe() {
        if let Some(parent) = cur_exe.parent() {
            if let Ok(entries) = fs::read_dir(parent) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if !p.is_file() || p == cur_exe {
                        continue;
                    }
                    let name = p.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
                    let is_old_launcher = (name.starts_with("gta6launcher") || name.starts_with("refrakus"))
                        && (name.ends_with(".bak") || name.ends_with(".old") || name.ends_with(".tmp"));
                    if is_old_launcher {
                        let _ = fs::remove_file(&p);
                    }
                }
            }
        }
    }

    // 3. Old .bak / .old / .tmp leftovers inside runtime bin folders (never touches data/cache/logs/mods)
    let base = Path::new(larp_dir);
    for bin_dir in [base.join("bin"), base.join("runtime-dxr11").join("bin")] {
        if !bin_dir.is_dir() {
            continue;
        }
        if let Ok(entries) = fs::read_dir(&bin_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if !p.is_file() {
                    continue;
                }
                let name = p.file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
                if name.ends_with(".bak") || name.ends_with(".old") || name.ends_with(".tmp") {
                    let _ = fs::remove_file(&p);
                }
            }
        }
    }
}

pub fn download_and_launch_setup<F>(download_url: &str, asset_name: &str, mut on_progress: F) -> Result<(), String>
where
    F: FnMut(u32),
{
    let tmp_dir = std::env::temp_dir().join("RefrakusLauncher_Update");
    if tmp_dir.is_dir() {
        if let Ok(entries) = fs::read_dir(&tmp_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() {
                    let _ = fs::remove_file(&p);
                }
            }
        }
    }
    fs::create_dir_all(&tmp_dir).map_err(|e| e.to_string())?;
    #[cfg(windows)]
    let default_name = "RefrakusLauncher_Setup.exe";
    #[cfg(not(windows))]
    let default_name = "RefrakusLauncher-linux-x86_64";
    let target = tmp_dir.join(if asset_name.is_empty() { default_name } else { asset_name });

    let resp = ureq::get(download_url)
        .set("User-Agent", "Refrakus-Launcher")
        .call()
        .map_err(|e| format!("Download failed: {e}"))?;

    let total: u64 = resp
        .header("Content-Length")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let mut reader = resp.into_reader();
    let mut file = File::create(&target).map_err(|e| format!("Cannot create file: {e}"))?;
    let mut buf = [0u8; 65536];
    let mut downloaded: u64 = 0;
    let mut last_pct = 0u32;

    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("Read error: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| format!("Write error: {e}"))?;
        downloaded += n as u64;
        if total > 0 {
            let pct = ((downloaded * 100) / total).min(100) as u32;
            if pct != last_pct {
                last_pct = pct;
                on_progress(pct);
            }
        }
    }
    drop(file);
    on_progress(100);

    #[cfg(windows)]
    {
        Command::new(&target)
            .spawn()
            .map_err(|e| format!("Failed to start installer: {e}"))?;
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = fs::metadata(&target) {
            let mut perms = meta.permissions();
            perms.set_mode(0o755);
            let _ = fs::set_permissions(&target, perms);
        }
        if let Ok(cur_exe) = std::env::current_exe() {
            let bak = cur_exe.with_extension("bak");
            let _ = fs::remove_file(&bak);
            if fs::rename(&cur_exe, &bak).is_ok() {
                if fs::copy(&target, &cur_exe).is_ok() {
                    if let Ok(meta) = fs::metadata(&cur_exe) {
                        let mut perms = meta.permissions();
                        perms.set_mode(0o755);
                        let _ = fs::set_permissions(&cur_exe, perms);
                    }
                    let _ = Command::new(&cur_exe).spawn();
                    return Ok(());
                }
            }
        }
        Command::new(&target)
            .spawn()
            .map_err(|e| format!("Failed to start updated launcher: {e}"))?;
    }
    Ok(())
}

/// Version of the installed runtime for the active RT mode (`dxr10` or `dxr11`), empty if unknown.
pub fn read_runtime_version(larp_dir: &str, hardware_rt: bool) -> String {
    let base = if hardware_rt {
        Path::new(larp_dir).join("runtime-dxr11")
    } else {
        Path::new(larp_dir).to_path_buf()
    };
    let ver_file = if hardware_rt {
        "runtime-dxr11-version.txt"
    } else {
        "runtime-version.txt"
    };
    if let Ok(t) = fs::read_to_string(base.join(ver_file)) {
        if let Some(v) = t.lines().next().map(|l| l.trim().trim_start_matches(['v', 'V']).to_string()) {
            if !v.is_empty() {
                return v;
            }
        }
    }
    if let Ok(t) = fs::read_to_string(base.join("BUILD.txt")) {
        for tok in t.split_whitespace() {
            let clean = tok.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '.');
            let v = clean.trim_start_matches(['v', 'V']);
            if v.contains('.') && v.chars().all(|c| c.is_ascii_digit() || c == '.') {
                return v.to_string();
            }
        }
    }
    String::new()
}

pub fn download_larp_runtime<F>(target_dir: &Path, hardware_rt: bool, mut on_progress: F) -> Result<(), String>
where
    F: FnMut(u32, String),
{
    let asset_name = if hardware_rt {
        RUNTIME_ASSET_DXR11
    } else {
        RUNTIME_ASSET_DXR10
    };
    let label = if hardware_rt {
        "RTX DXR 1.1 Runtime"
    } else {
        "DXR 1.0 Runtime"
    };
    let url = format!(
        "https://github.com/{DEFAULT_GITHUB_REPO}/releases/latest/download/{asset_name}"
    );
    let tmp_dir = std::env::temp_dir().join("RefrakusLauncher_Runtime");
    if tmp_dir.is_dir() {
        if let Ok(entries) = fs::read_dir(&tmp_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() {
                    let _ = fs::remove_file(&p);
                }
            }
        }
    }
    fs::create_dir_all(&tmp_dir).map_err(|e| e.to_string())?;
    let zip_path = tmp_dir.join(asset_name);

    on_progress(2, format!("Connecting to GitHub Releases ({label})..."));
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(std::time::Duration::from_secs(20))
        .timeout_read(std::time::Duration::from_secs(45))
        .timeout_write(std::time::Duration::from_secs(30))
        .build();

    let mut last_err = String::new();
    let mut resp_opt = None;
    for attempt in 1..=2 {
        match agent.get(&url).set("User-Agent", "Refrakus-Launcher").call() {
            Ok(r) => {
                resp_opt = Some(r);
                break;
            }
            Err(e) => {
                last_err = format!("Download failed ({asset_name}): {e}");
                if attempt < 2 {
                    on_progress(2, format!("Retrying download ({label})..."));
                    std::thread::sleep(std::time::Duration::from_secs(2));
                }
            }
        }
    }
    let resp = resp_opt.ok_or(last_err)?;

    let total: u64 = resp
        .header("Content-Length")
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);

    let mut reader = resp.into_reader();
    let mut file = File::create(&zip_path).map_err(|e| format!("Cannot create zip: {e}"))?;
    let mut buf = [0u8; 131072];
    let mut downloaded: u64 = 0;
    let mut last_pct = 2u32;
    let mut last_report = std::time::Instant::now();

    loop {
        let n = reader.read(&mut buf).map_err(|e| format!("Read error (network stalled or dropped): {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n]).map_err(|e| format!("Write error: {e}"))?;
        downloaded += n as u64;
        let mb_done = downloaded as f64 / (1024.0 * 1024.0);
        if total > 0 {
            let pct = (3 + (downloaded * 82) / total).min(85) as u32;
            if pct != last_pct || last_report.elapsed() >= std::time::Duration::from_millis(500) {
                last_pct = pct;
                last_report = std::time::Instant::now();
                let mb_tot = total as f64 / (1024.0 * 1024.0);
                on_progress(pct, format!("Downloading {label}... {mb_done:.1} / {mb_tot:.1} MB"));
            }
        } else if last_report.elapsed() >= std::time::Duration::from_millis(400) {
            last_report = std::time::Instant::now();
            let pct = (5 + ((downloaded / (1024 * 1024)) / 2)).min(84) as u32;
            on_progress(pct, format!("Downloading {label}... {mb_done:.1} MB"));
        }
    }
    drop(file);

    on_progress(86, format!("Extracting {label} files..."));
    fs::create_dir_all(target_dir).map_err(|e| e.to_string())?;
    let zf = File::open(&zip_path).map_err(|e| e.to_string())?;
    let mut archive = zip::ZipArchive::new(zf).map_err(|e| format!("Invalid zip: {e}"))?;
    let count = archive.len().max(1);
    let mut last_ext_pct = 86u32;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        if let Some(first) = rel.components().next() {
            let top = first.as_os_str().to_string_lossy().to_ascii_lowercase();
            if top == "data" || top == "cache" || top == "cache-dxr11" || top == "logs" {
                continue;
            }
        }
        let out_path = target_dir.join(&rel);
        if entry.is_dir() {
            let _ = fs::create_dir_all(&out_path);
        } else {
            if let Some(parent) = out_path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let mut out_file = File::create(&out_path).map_err(|e| e.to_string())?;
            std::io::copy(&mut entry, &mut out_file).map_err(|e| e.to_string())?;
        }
        let pct = (86 + ((i + 1) * 14) / count).min(99) as u32;
        if pct != last_ext_pct {
            last_ext_pct = pct;
            on_progress(pct, format!("Extracting {label}... ({}/{})", i + 1, count));
        }
    }

    let _ = fs::remove_file(&zip_path);
    on_progress(100, format!("{label} installed!"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_live_atom_feed() {
        let res = check_github_updates(None);
        println!("OK={} LATEST={} CUR={} AVAIL={} COUNT={} ERR={:?}",
            res.ok, res.latest_version, res.current_version, res.update_available, res.releases.len(), res.error);
        assert!(res.ok, "Update check failed: {:?}", res.error);
        assert!(!res.releases.is_empty(), "No releases parsed from atom feed!");
    }
}
