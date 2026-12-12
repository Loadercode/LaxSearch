//! Network input is checked both in the UI and again at the native boundary.
use std::{fs, io, path::Path};

pub const SHELL_URL: &str = "https://ui.laxsearch.invalid/index.html";
pub fn site_url(input: &str) -> bool {
    if input.len() > 32768
        || input
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
    {
        return false;
    }
    let Some(rest) = input.strip_prefix("https://") else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    !authority.is_empty()
        && !authority.contains('@')
        && !authority.starts_with(':')
        && !authority.eq_ignore_ascii_case("ui.laxsearch.invalid")
}
pub fn valid_proxy(value: &str) -> bool {
    if value.is_empty() {
        return true;
    } // Explicit operating system settings
    let Some(address) = value
        .strip_prefix("https://")
        .or_else(|| value.strip_prefix("socks5://"))
    else {
        return false;
    };
    let Some((host, port)) = address.rsplit_once(':') else {
        return false;
    };
    if port.is_empty()
        || port.len() > 5
        || !port.bytes().all(|b| b.is_ascii_digit())
        || port.parse::<u16>().unwrap_or(0) == 0
    {
        return false;
    }
    if host.starts_with('[') && host.ends_with(']') {
        return host[1..host.len() - 1]
            .parse::<std::net::Ipv6Addr>()
            .is_ok();
    }
    host.len() <= 253
        && host.split('.').all(|part| {
            !part.is_empty()
                && part.len() <= 63
                && !part.starts_with('-')
                && !part.ends_with('-')
                && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}
pub fn args(proxy: &str) -> Option<String> {
    if !valid_proxy(proxy) {
        return None;
    }
    let mut result=String::from("--disable-background-networking --disable-quic --force-webrtc-ip-handling-policy=disable_non_proxied_udp");
    if !proxy.is_empty() {
        result.push_str(" --proxy-server=");
        result.push_str(proxy);
    }
    Some(result)
}
pub fn load(path: &Path) -> io::Result<String> {
    match fs::read_to_string(path) {
        Ok(v) if valid_proxy(&v)=>Ok(v),
        Ok(_)=>Err(io::Error::new(io::ErrorKind::InvalidData,"Недопустимая настройка прокси. Исправьте или удалите %LOCALAPPDATA%\\LaxSearch\\network.txt.")),
        Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(String::new()),
        Err(e)=>Err(e)
    }
}
pub fn save(path: &Path, proxy: &str) -> io::Result<()> {
    if !valid_proxy(proxy) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Укажите адрес и порт без логина, пароля и пути.",
        ));
    }
    // Never replace a valid preference with a half-written file.
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&tmp, proxy)?;
    fs::rename(&tmp, path)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn navigation_is_https_only() {
        for good in [
            "https://example.org",
            "https://127.0.0.1:443/a?x=%20",
            "https://[::1]/",
            "https://xn--e1afmkfd.xn--p1ai/",
        ] {
            assert!(site_url(good), "{good}");
        }
        for bad in [
            "",
            "file:///a",
            "javascript:alert(1)",
            "http://example.org",
            "https://",
            "https:///x",
            "https://a:b@c",
            "https://a\\b",
            SHELL_URL,
            "https://a\u{0}b",
        ] {
            assert!(!site_url(bad), "{bad}");
        }
    }
    #[test]
    fn proxy_options_are_not_commands() {
        for good in [
            "",
            "https://proxy.example:443",
            "socks5://127.0.0.1:1080",
            "https://[::1]:443",
        ] {
            assert!(valid_proxy(good));
            assert!(args(good).is_some());
        }
        for bad in [
            "bad",
            "http://example.org:80",
            "https://a:99999",
            "https://a:0",
            "https://a:-1",
            "https://a:443/",
            "https://a:b@host:443",
            "https://a:443 --no-sandbox",
            "https://a:443,direct://",
            "https://-test:8443",
            "https://[]:443",
            "https://a:443\n",
        ] {
            assert_eq!(args(bad), None, "{bad}");
        }
    }
    #[test]
    fn invalid_disk_settings_do_not_silently_fall_back() {
        let path = std::env::temp_dir().join(format!("lax-policy-{}.txt", std::process::id()));
        fs::write(&path, "oops").unwrap();
        assert!(load(&path).is_err());
        save(&path, "https://example.com:8443").unwrap();
        assert!(save(&path, "https://name:bad").is_err());
        assert_eq!(load(&path).unwrap(), "https://example.com:8443");
        save(&path, "").unwrap();
        assert_eq!(load(&path).unwrap(), "");
        fs::remove_file(path).unwrap();
    }
}

/// Only top-level, successful completions of the latest navigation are visits.
/// The engine reuses its navigation ID while following HTTP redirects.
#[derive(Default)]
pub struct VisitGate {
    pending: Option<u64>,
    document: bool,
}
impl VisitGate {
    pub fn begin(&mut self, id: u64) {
        self.pending = Some(id);
    }
    pub fn complete(&mut self, id: u64, success: bool) -> bool {
        if self.pending != Some(id) {
            return false;
        }
        self.pending = None;
        self.document = success;
        success
    }
    pub fn same_document(&self) -> bool {
        self.pending.is_none() && self.document
    }
}

#[cfg(test)]
mod visits {
    use super::*;
    #[test]
    fn redirects_and_duplicates() {
        let mut v = VisitGate::default();
        v.begin(41);
        v.begin(41);
        assert!(!v.same_document());
        assert!(v.complete(41, true));
        assert!(!v.complete(41, true));
        assert!(v.same_document());
    }
    #[test]
    fn abandoned_and_failed() {
        let mut v = VisitGate::default();
        v.begin(1);
        v.begin(2);
        assert!(!v.complete(1, true));
        assert!(!v.complete(2, false));
        assert!(!v.same_document());
        v.begin(3);
        assert!(v.complete(3, true));
    }
}
