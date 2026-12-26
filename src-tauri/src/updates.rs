use semver::Version;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{io::Write, path::Path, process::Command, time::Duration};

const CURRENT: &str = env!("CARGO_PKG_VERSION");
const LIMIT: u64 = 350 * 1024 * 1024;

#[derive(Serialize, Debug)]
pub struct Offer {
    current: &'static str,
    version: String,
    notes: String,
    digest: String,
    #[serde(skip)]
    url: String,
    #[serde(skip)]
    size: u64,
}

fn select(releases: &[Value], arch: &str, kind: &str) -> Result<Option<Offer>, String> {
    let current = Version::parse(CURRENT).map_err(|e| e.to_string())?;
    let Some((version, r)) = releases
        .iter()
        .filter_map(|r| {
            if r["draft"] != false || r["prerelease"] != false {
                return None;
            }
            let v = Version::parse(r["tag_name"].as_str()?.strip_prefix("lite-v")?).ok()?;
            (v.pre.is_empty() && v.build.is_empty() && v > current).then_some((v, r))
        })
        .max_by(|a, b| a.0.cmp(&b.0))
    else {
        return Ok(None);
    };
    let name = format!("filesort-lite_{version}_{arch}.{kind}");
    let url = format!(
        "https://github.com/lbg2002/ai-file-sorter/releases/download/lite-v{version}/{name}"
    );
    let asset = r["assets"]
        .as_array()
        .and_then(|assets| {
            assets.iter().find(|a| {
                a["name"] == name && a["state"] == "uploaded" && a["browser_download_url"] == url
            })
        })
        .ok_or("此版本尚无适用于当前系统的 Lite 安装包")?;
    let digest = asset["digest"]
        .as_str()
        .and_then(|s| s.strip_prefix("sha256:"))
        .filter(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
        .ok_or("缺少 GitHub SHA-256 校验值")?
        .to_ascii_lowercase();
    let size = asset["size"]
        .as_u64()
        .filter(|n| (1..=LIMIT).contains(n))
        .ok_or("安装包大小异常")?;
    Ok(Some(Offer {
        current: CURRENT,
        version: version.to_string(),
        notes: r["body"].as_str().unwrap_or_default().trim().into(),
        digest,
        url,
        size,
    }))
}

fn verify(data: &[u8], o: &Offer) -> Result<(), String> {
    if data.len() as u64 != o.size || format!("{:x}", Sha256::digest(data)) != o.digest {
        return Err("安装包校验失败，已停止安装".into());
    }
    Ok(())
}

fn platform() -> Result<(&'static str, &'static str), String> {
    let arch = match std::env::consts::ARCH {
        "x86_64" => "amd64",
        "aarch64" => "arm64",
        _ => return Err("暂不支持该处理器".into()),
    };
    let kind = match std::env::consts::OS {
        "windows" => "exe",
        "linux" if std::env::var_os("APPIMAGE").is_some() => "AppImage",
        "linux" => "deb",
        _ => return Err("暂不支持该系统".into()),
    };
    Ok((arch, kind))
}

fn io_err(e: std::io::Error) -> String {
    e.to_string()
}

#[cfg(target_os = "linux")]
fn install(path: &Path, o: &Offer, arch: &str, kind: &str) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    if kind == "AppImage" {
        let target =
            std::path::PathBuf::from(std::env::var_os("APPIMAGE").ok_or("未找到 AppImage")?);
        if !target.is_absolute() || !target.symlink_metadata().map_err(io_err)?.is_file() {
            return Err("AppImage 路径无效".into());
        }
        let mut staged =
            tempfile::NamedTempFile::new_in(target.parent().ok_or("路径无效")?).map_err(io_err)?;
        std::io::copy(
            &mut std::fs::File::open(path).map_err(io_err)?,
            staged.as_file_mut(),
        )
        .map_err(io_err)?;
        staged
            .as_file()
            .set_permissions(std::fs::Permissions::from_mode(0o755))
            .map_err(io_err)?;
        staged.as_file().sync_all().map_err(io_err)?;
        staged.persist(target).map_err(|e| e.to_string())?;
        return Ok(());
    }
    for (field, expected) in [
        ("Package", "filesort-lite"),
        ("Version", o.version.as_str()),
        ("Architecture", arch),
    ] {
        let output = Command::new("/usr/bin/dpkg-deb")
            .arg("-f")
            .arg(path)
            .arg(field)
            .output()
            .map_err(io_err)?;
        if !output.status.success() || String::from_utf8_lossy(&output.stdout).trim() != expected {
            return Err("安装包元数据不匹配".into());
        }
    }
    let status = Command::new("/usr/bin/pkexec")
        .args(["/usr/bin/apt-get", "install", "-y", "--"])
        .arg(path)
        .status()
        .map_err(io_err)?;
    if !status.success() {
        return Err("授权已取消或安装失败".into());
    }
    Ok(())
}

async fn read(url: &str, limit: u64, seconds: u64) -> Result<Vec<u8>, String> {
    let mut response = reqwest::Client::builder()
        .https_only(true)
        .timeout(Duration::from_secs(seconds))
        .user_agent("FileSort-Lite")
        .build()
        .map_err(|e| e.to_string())?
        .get(url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("更新请求失败：{}", e.without_url()))?;
    let mut data = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| "下载中断")? {
        if data.len() as u64 + chunk.len() as u64 > limit {
            return Err("下载内容过大".into());
        }
        data.extend_from_slice(&chunk);
    }
    Ok(data)
}

#[tauri::command]
pub async fn check_update() -> Result<Option<Offer>, String> {
    let (arch, kind) = platform()?;
    let data = read(
        "https://api.github.com/repos/lbg2002/ai-file-sorter/releases?per_page=100",
        8 * 1024 * 1024,
        25,
    )
    .await?;
    let releases: Vec<Value> = serde_json::from_slice(&data).map_err(|_| "更新信息无效")?;
    select(&releases, arch, kind)
}

#[tauri::command]
pub async fn install_update(
    app: tauri::AppHandle,
    version: String,
    digest: String,
) -> Result<(), String> {
    let o = check_update()
        .await?
        .filter(|o| o.version == version && o.digest == digest)
        .ok_or("更新内容已变化，请重新检查")?;
    let data = read(&o.url, o.size, 300).await?;
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        verify(&data, &o)?;
        let (arch, kind) = platform()?;
        let temp = tempfile::tempdir().map_err(io_err)?;
        let path = temp.path().join(format!("filesort-lite.{kind}"));
        std::fs::File::create_new(&path)
            .and_then(|mut f| f.write_all(&data))
            .map_err(io_err)?;
        drop(data);
        #[cfg(target_os = "windows")]
        {
            // NSIS needs the parent process to exit before replacing the running binary.
            Command::new(&path).arg("/S").spawn().map_err(io_err)?;
            let _ = temp.keep();
            app.exit(0);
            return Ok(());
        }
        #[cfg(target_os = "linux")]
        {
            let _ = app;
            return install(&path, &o, arch, kind);
        }
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        Err("暂不支持该系统".into())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Value {
        serde_json::json!({"tag_name":"lite-v2.0.0","draft":false,"prerelease":false,"body":" 修复撤销 ","assets":[{"name":"filesort-lite_2.0.0_amd64.deb","state":"uploaded","browser_download_url":"https://github.com/lbg2002/ai-file-sorter/releases/download/lite-v2.0.0/filesort-lite_2.0.0_amd64.deb","size":3,"digest":format!("sha256:{:x}",Sha256::digest(b"abc"))}]})
    }
    #[test]
    fn stable_lite_only() {
        for tag in ["v4.0.0", "lite-v2.0.0-rc.1", "lite-v0.1.0"] {
            let mut r = sample();
            r["tag_name"] = tag.into();
            assert!(select(&[r], "amd64", "deb").unwrap().is_none())
        }
        for flag in ["draft", "prerelease"] {
            let mut r = sample();
            r[flag] = true.into();
            assert!(select(&[r], "amd64", "deb").unwrap().is_none())
        }
        assert!(select(&[], "amd64", "deb").unwrap().is_none());
    }
    #[test]
    fn matches_verified_package() {
        let o = select(&[sample()], "amd64", "deb").unwrap().unwrap();
        assert_eq!(o.notes, "修复撤销");
        assert_eq!(o.version, "2.0.0");
        assert!(verify(b"abc", &o).is_ok());
        assert!(verify(b"abd", &o).is_err());
        assert!(verify(b"ab", &o).is_err());
    }
    #[test]
    fn rejects_foreign_or_incomplete_assets() {
        assert!(select(&[sample()], "arm64", "deb").is_err());
        for field in ["browser_download_url", "digest", "size"] {
            let mut r = sample();
            r["assets"][0][field] = Value::Null;
            assert!(select(&[r], "amd64", "deb").is_err())
        }
    }
}
