//! Explicit Chromium package import. No account data, databases, preferences
//! or extension storage are read. Only an approved code package is copied.
use serde_json::Value;
use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub browser: &'static str,
    pub profile: String,
    pub id: String,
    pub version: String,
    pub name: String,
    pub path: PathBuf,
    pub permissions: String,
}
const MAX_JSON: u64 = 2 * 1024 * 1024;
const MAX_SIZE: u64 = 96 * 1024 * 1024;
fn denied() -> io::Error {
    io::Error::other("Неподдерживаемая структура расширения. Повторите поиск или выберите проверенную папку вручную.")
}
fn inspect(p: &Path) -> io::Result<fs::Metadata> {
    let m = fs::symlink_metadata(p)?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Directory junctions and other reparse points can escape the package.
        if m.file_attributes() & 0x400 != 0 {
            return Err(denied());
        }
    }
    if m.file_type().is_symlink() || !(m.is_dir() || m.is_file()) {
        return Err(denied());
    }
    Ok(m)
}
fn dir(p: &Path) -> bool {
    inspect(p).is_ok_and(|m| m.is_dir())
}
fn checked_join(base: &Path, rel: &str) -> Option<PathBuf> {
    let mut p = base.to_owned();
    for piece in rel.split('/') {
        p.push(piece);
        if !dir(&p) {
            return None;
        }
    }
    Some(p)
}
fn json_at(p: &Path) -> Option<Value> {
    let m = inspect(p).ok()?;
    if !m.is_file() || m.len() > MAX_JSON {
        return None;
    }
    let mut buf = Vec::new();
    File::open(p)
        .ok()?
        .take(MAX_JSON + 1)
        .read_to_end(&mut buf)
        .ok()?;
    if buf.len() as u64 > MAX_JSON {
        return None;
    }
    serde_json::from_slice(buf.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&buf)).ok()
}
fn clean(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() && !matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        .take(90)
        .collect()
}
fn display_name(manifest: &Value, p: &Path, id: &str) -> String {
    let name = manifest["name"].as_str().unwrap_or(id);
    if let Some(key) = name
        .strip_prefix("__MSG_")
        .and_then(|n| n.strip_suffix("__"))
    {
        for locale in [
            "ru",
            manifest["default_locale"].as_str().unwrap_or("en"),
            "en",
        ] {
            if locale.is_empty()
                || locale.len() > 30
                || !locale
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
            {
                continue;
            }
            if let Some(dir) = checked_join(p, &format!("_locales/{locale}")) {
                if let Some(text) = json_at(&dir.join("messages.json")) {
                    if let Some(label) = text[key]["message"].as_str() {
                        return clean(label);
                    }
                }
            }
        }
        id.to_string()
    } else {
        clean(name)
    }
}
fn parse_version(s: &str) -> Option<[u32; 4]> {
    let mut rank = [0; 4];
    for (i, piece) in s.split('.').enumerate() {
        if piece.is_empty() || piece.len() > 5 || !piece.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        *rank.get_mut(i)? = piece.parse::<u16>().ok()?.into();
    }
    Some(rank)
}
fn extension(path: &Path, browser: &'static str, profile: &str, id: &str) -> Option<Candidate> {
    if !dir(path) {
        return None;
    }
    let m = json_at(&path.join("manifest.json"))?;
    if m["manifest_version"] != 3
        || m.get("app").is_some()
        || m.get("theme").is_some()
        || !m["name"].is_string()
    {
        return None;
    }
    let version = m["version"].as_str()?;
    parse_version(version)?;
    let mut permissions = Vec::new();
    for field in [
        "permissions",
        "host_permissions",
        "optional_permissions",
        "optional_host_permissions",
    ] {
        for p in m[field]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if p == "nativeMessaging" {
                return None;
            }
            permissions.push(clean(p));
        }
    }
    for script in m["content_scripts"].as_array().into_iter().flatten() {
        for p in script["matches"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            permissions.push(clean(p));
        }
    }
    permissions.sort();
    permissions.dedup();
    let extra = if permissions.len() > 6 { " …" } else { "" };
    permissions.truncate(6);
    let summary = if permissions.is_empty() {
        "см. manifest.json".to_string()
    } else {
        permissions.join(", ") + extra
    };
    Some(Candidate {
        browser,
        profile: profile.to_owned(),
        name: display_name(&m, path, id),
        id: id.to_owned(),
        version: version.to_owned(),
        path: path.to_owned(),
        permissions: summary,
    })
}
fn profile_extensions(
    profile: &Path,
    browser: &'static str,
    label: &str,
    items: &mut Vec<Candidate>,
) {
    let Some(root) = checked_join(profile, "Extensions") else {
        return;
    };
    let Ok(dirs) = fs::read_dir(root) else { return };
    for id_dir in dirs.flatten().take(500) {
        let Some(id) = id_dir.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if id.len() != 32 || !id.bytes().all(|c| matches!(c, b'a'..=b'p')) || !dir(&id_dir.path()) {
            continue;
        }
        let Ok(versions) = fs::read_dir(id_dir.path()) else {
            continue;
        };
        let candidate = versions
            .flatten()
            .take(20)
            .filter(|f| {
                f.file_name().to_str().is_some_and(|s| {
                    s.bytes()
                        .all(|c| c.is_ascii_digit() || matches!(c, b'_' | b'.'))
                })
            })
            .filter_map(|v| extension(&v.path(), browser, label, &id))
            .max_by_key(|c| parse_version(&c.version));
        if let Some(item) = candidate {
            items.push(item);
        }
    }
}
pub fn find(local: &Path, roaming: Option<&Path>) -> Vec<Candidate> {
    let mut items = Vec::new();
    for (base, browser, rel) in [
        (Some(local), "Chrome", "Google/Chrome/User Data"),
        (Some(local), "Edge", "Microsoft/Edge/User Data"),
        (
            Some(local),
            "Brave",
            "BraveSoftware/Brave-Browser/User Data",
        ),
        (Some(local), "Chromium", "Chromium/User Data"),
        (Some(local), "Vivaldi", "Vivaldi/User Data"),
        (
            Some(local),
            "Яндекс Браузер",
            "Yandex/YandexBrowser/User Data",
        ),
        (roaming, "Opera", "Opera Software/Opera Stable"),
    ] {
        let Some(root) = base.and_then(|b| checked_join(b, rel)) else {
            continue;
        };
        if browser == "Opera" {
            profile_extensions(&root, browser, "Opera Stable", &mut items);
        }
        let Ok(entries) = fs::read_dir(&root) else {
            continue;
        };
        for entry in entries.flatten().take(500) {
            let label = entry.file_name().to_string_lossy().to_string();
            if label != "Default"
                && !label
                    .strip_prefix("Profile ")
                    .is_some_and(|s| s.parse::<u32>().is_ok())
            {
                continue;
            }
            if dir(&entry.path()) {
                profile_extensions(&entry.path(), browser, &label, &mut items);
            }
        }
    }
    items.sort_by_cached_key(|c| (c.browser, c.profile.clone(), c.name.to_lowercase()));
    items
}
fn copy_package(
    source: &Path,
    out: &Path,
    depth: u32,
    remaining: &mut (u64, usize),
) -> io::Result<()> {
    if depth > 20 || !dir(source) || !dir(out) {
        return Err(denied());
    }
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let name = entry.file_name();
        let lower = name.to_string_lossy().to_ascii_lowercase();
        if lower == "_metadata" || lower.starts_with('.') || lower == "desktop.ini" {
            continue;
        }
        if lower.contains(':') || lower.ends_with(['.', ' ']) {
            return Err(denied());
        }
        let src = entry.path();
        let dest = out.join(&name);
        let info = inspect(&src)?;
        remaining.1 = remaining.1.checked_sub(1).ok_or_else(denied)?;
        if info.is_dir() {
            fs::create_dir(&dest)?;
            copy_package(&src, &dest, depth + 1, remaining)?;
        } else {
            if matches!(
                src.extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase()
                    .as_str(),
                "exe" | "dll" | "scr" | "msi" | "bat" | "cmd" | "ps1" | "vbs" | "com" | "lnk"
            ) {
                return Err(denied());
            }
            if info.len() > remaining.0 {
                return Err(denied());
            }
            let mut reader = File::open(src)?.take(remaining.0 + 1);
            let mut writer = File::create_new(dest)?;
            let n = io::copy(&mut reader, &mut writer)?;
            remaining.0 = remaining.0.checked_sub(n).ok_or_else(denied)?;
        }
    }
    Ok(())
}
pub fn snapshot(item: &Candidate, home: &Path) -> io::Result<PathBuf> {
    // Re-check all parents of the package (including its profile) after the prompt.
    if item.path.ancestors().take(5).any(|p| !dir(p))
        || extension(&item.path, item.browser, &item.profile, &item.id).as_ref() != Some(item)
    {
        return Err(denied());
    }
    let root = home.join("Imported");
    if !root.exists() {
        fs::create_dir(&root)?;
    }
    if !dir(&root) {
        return Err(denied());
    }
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let out = root.join(format!("{}-{}-{ts}", item.id, item.version));
    fs::create_dir(&out)?;
    let result = copy_package(&item.path, &out, 0, &mut (MAX_SIZE, 8000)).and_then(|_| {
        if json_at(&item.path.join("manifest.json")) != json_at(&out.join("manifest.json")) {
            return Err(denied());
        }
        Ok(())
    });
    if let Err(e) = result {
        let _ = fs::remove_dir_all(&out);
        return Err(e);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    const ID: &str = "abcdefghijklmnopabcdefghijklmnop";
    fn temp(label: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "lax-test-{label}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&path).unwrap();
        path
    }
    fn fixture(home: &Path, profile: &str, id: &str, version: &str, manifest: u32) -> PathBuf {
        let p = home
            .join(profile)
            .join("Extensions")
            .join(id)
            .join(format!("{version}_0"));
        fs::create_dir_all(&p).unwrap();
        fs::write(p.join("manifest.json"),serde_json::json!({"manifest_version":manifest,"name":"__MSG_sample__","default_locale":"en","version":version,"permissions":["storage"]}).to_string()).unwrap();
        p
    }
    #[test]
    fn scan_precedence_and_copy_only_selected_code() {
        let base = temp("import");
        let p = "Google/Chrome/User Data/Default";
        fixture(&base, p, ID, "1.9", 3);
        let pkg = fixture(&base, p, ID, "1.10", 3);
        fixture(&base, p, "invalid", "1.0", 3);
        fixture(&base, "Microsoft/Edge/User Data/Profile 2", ID, "1", 2);
        fixture(
            &base,
            "BraveSoftware/Brave-Browser/User Data/Profile 1",
            ID,
            "1",
            3,
        );
        fs::create_dir_all(pkg.join("_locales/ru")).unwrap();
        fs::write(
            pkg.join("_locales/ru/messages.json"),
            r#"{"sample":{"message":"Тест"}}"#,
        )
        .unwrap();
        fs::create_dir(pkg.join("_metadata")).unwrap();
        fs::write(pkg.join("main.js"), b"// fixture").unwrap();
        fs::write(base.join(p).join("Preferences"), b"not a package").unwrap();
        let results = find(&base, None);
        assert_eq!(results.len(), 2);
        let c = results.iter().find(|r| r.browser == "Chrome").unwrap();
        assert_eq!((&c.name[..], &c.version[..]), ("Тест", "1.10"));
        let dest = snapshot(c, &base).unwrap();
        assert!(dest.join("manifest.json").is_file() && dest.join("main.js").is_file());
        assert!(!dest.join("_metadata").exists() && !dest.join("Preferences").exists());
        fs::write(pkg.join("manifest.json"), "{}").unwrap();
        assert!(snapshot(c, &base).is_err());
        fs::remove_dir_all(base).unwrap();
    }
    #[test]
    fn ignore_unsupported_packages() {
        let base = temp("invalid");
        let pkg = fixture(&base, "Opera Software/Opera Stable", ID, "2.0", 3);
        assert_eq!(find(&base, Some(&base)).len(), 1);
        for extra in [
            serde_json::json!({"theme":{}}),
            serde_json::json!({"permissions":["nativeMessaging"]}),
        ] {
            let mut m = serde_json::json!({"name":"example","version":"2.0","manifest_version":3});
            m.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            fs::write(pkg.join("manifest.json"), m.to_string()).unwrap();
            assert!(find(&base, Some(&base)).is_empty());
        }
        fs::remove_dir_all(base).unwrap();
    }
    #[cfg(unix)]
    #[test]
    fn decline_package_symlinks() {
        let base = temp("link");
        let path = fixture(&base, "Chromium/User Data/Default", ID, "2", 3);
        let candidate = find(&base, None).pop().unwrap();
        std::os::unix::fs::symlink(&base, path.join("outside")).unwrap();
        assert!(snapshot(&candidate, &base).is_err());
        fs::remove_dir_all(base).unwrap();
    }
}
