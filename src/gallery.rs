use crate::Result;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_GALLERY_ROOT: &str = "wallpapers";

pub fn is_supported_image(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "webp" | "jpg" | "jpeg" | "png" | "bmp" | "gif"
    )
}

pub fn list_images_in_dir(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_file() && is_supported_image(p))
        .collect();
    files.sort_by_key(|p| {
        p.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_ascii_lowercase()
    });
    files
}

fn dir_display_name(dir: &Path) -> String {
    dir.file_name()
        .and_then(|n| n.to_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| dir.to_string_lossy().to_string())
}

pub(crate) fn canonical_key(p: &Path) -> String {
    let resolved = fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    resolved.to_string_lossy().to_ascii_lowercase()
}

pub fn scan_gallery(root: &Path, extra_folders: &[String]) -> Value {
    let mut albums: Vec<Value> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    if root.is_dir() {
        let direct = list_images_in_dir(root);
        if !direct.is_empty() {
            let key = canonical_key(root);
            seen.insert(key);
            let files: Vec<String> = direct
                .iter()
                .filter_map(|p| p.file_name().and_then(|n| n.to_str()).map(str::to_string))
                .collect();
            let path_str = root.to_string_lossy().to_string();
            albums.push(json!({
                "id": path_str,
                "name": format!("{} (Root)", dir_display_name(root)),
                "path": path_str,
                "count": files.len(),
                "files": files,
                "isExtra": false
            }));
        }

        if let Ok(entries) = fs::read_dir(root) {
            let mut subdirs: Vec<PathBuf> = entries
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.is_dir())
                .collect();
            subdirs.sort_by_key(|p| dir_display_name(p).to_ascii_lowercase());

            for sub in subdirs {
                let key = canonical_key(&sub);
                if !seen.insert(key) {
                    continue;
                }
                let imgs = list_images_in_dir(&sub);
                let files: Vec<String> = imgs
                    .iter()
                    .filter_map(|p| p.file_name().and_then(|n| n.to_str()).map(str::to_string))
                    .collect();
                let path_str = sub.to_string_lossy().to_string();
                albums.push(json!({
                    "id": path_str,
                    "name": dir_display_name(&sub),
                    "path": path_str,
                    "count": files.len(),
                    "files": files,
                    "isExtra": false
                }));
            }
        }
    }

    for raw in extra_folders {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let p = Path::new(trimmed);
        if !p.is_dir() {
            continue;
        }
        let key = canonical_key(p);
        if !seen.insert(key) {
            continue;
        }
        let imgs = list_images_in_dir(p);
        let files: Vec<String> = imgs
            .iter()
            .filter_map(|f| f.file_name().and_then(|n| n.to_str()).map(str::to_string))
            .collect();
        let path_str = p.to_string_lossy().to_string();
        albums.push(json!({
            "id": path_str,
            "name": dir_display_name(p),
            "path": path_str,
            "count": files.len(),
            "files": files,
            "isExtra": true
        }));
    }

    json!({
        "root": root.to_string_lossy().to_string(),
        "albums": albums
    })
}

pub fn load_album_image(album_path: &Path, index: usize, step: isize) -> Result<Value> {
    if !album_path.is_dir() {
        return Err(format!("Album folder not found: {}", album_path.display()).into());
    }
    let files = list_images_in_dir(album_path);
    if files.is_empty() {
        return Err(format!("No supported images in {}", album_path.display()).into());
    }
    let len = files.len() as isize;
    let cur = (index as isize).rem_euclid(len);
    let next_idx = (cur + step).rem_euclid(len) as usize;
    let chosen = &files[next_idx];

    let file_name = chosen
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_string();

    Ok(json!({
        "albumPath": album_path.to_string_lossy().to_string(),
        "albumName": dir_display_name(album_path),
        "index": next_idx,
        "total": files.len(),
        "fileName": file_name,
        "filePath": chosen.to_string_lossy().to_string()
    }))
}

#[cfg(windows)]
fn ps_single_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

pub fn pick_folder_dialog(initial_dir: Option<&str>) -> Option<String> {
    #[cfg(windows)]
    {
        use std::process::Command;
        let init_block = initial_dir
            .map(str::trim)
            .filter(|s| !s.is_empty() && Path::new(s).is_dir())
            .map(|s| format!("$dlg.SelectedPath = {};", ps_single_quote(s)))
            .unwrap_or_default();

        let script = format!(
            "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
             Add-Type -AssemblyName System.Windows.Forms; \
             $owner = New-Object System.Windows.Forms.Form; \
             $owner.TopMost = $true; \
             $owner.StartPosition = 'Manual'; \
             $owner.Location = New-Object System.Drawing.Point(-32000, -32000); \
             $owner.Size = New-Object System.Drawing.Size(1, 1); \
             $owner.ShowInTaskbar = $false; \
             $dlg = New-Object System.Windows.Forms.FolderBrowserDialog; \
             $dlg.Description = 'Chon thu muc chua bo anh nen cho Codex'; \
             $dlg.ShowNewFolderButton = $true; \
             {init_block} \
             try {{ \
               if ($dlg.ShowDialog($owner) -eq [System.Windows.Forms.DialogResult]::OK) {{ \
                 [Console]::Out.Write($dlg.SelectedPath) \
               }} \
             }} finally {{ $owner.Dispose() }}"
        );

        let out = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-STA",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &script,
            ])
            .output()
            .ok()?;

        if !out.status.success() {
            return None;
        }
        let picked = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if picked.is_empty() {
            None
        } else {
            Some(picked)
        }
    }
    #[cfg(not(windows))]
    {
        let _ = initial_dir;
        None
    }
}
