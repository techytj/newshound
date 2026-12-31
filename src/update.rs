//! Stop Press: looking for a newer version, only ever when the player asks.
//!
//! The answer is a small file, `edition.json`, beside the web version or on a GitHub
//! release. The installed game reads it and opens the download page; the web app
//! downloads the new copy whole, checks it, and only then swaps it in
//! (packaging/web/sw.js). When nobody answers, nothing changes.

#[derive(Clone, PartialEq, Debug)]
pub enum State {
    Idle,
    Checking,
    /// the web app is fetching the new copy: percent
    Fetching(u32),
    Latest,
    /// installed game: this version can be downloaded
    Newer(String),
    /// web app: this version is in, and opens on the next start
    Ready(String),
    /// no answer: no connection, or the site has gone
    Away,
    /// the web page isn't kept on this device, so it is always the site's own copy
    Direct,
    /// something was sent, but it wasn't a sound copy of the game
    Spoiled,
}

impl State {
    pub fn busy(&self) -> bool {
        matches!(self, State::Checking | State::Fetching(_))
    }
}

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(any(not(target_arch = "wasm32"), test))]
fn parts(v: &str) -> Option<[u32; 3]> {
    let mut i = v.trim().trim_start_matches('v').split('.').map(|n| n.parse::<u32>().ok());
    let v = [i.next()??, i.next()??, i.next()??];
    i.next().is_none().then_some(v)
}

/// The version and download page in an `edition.json`; the page may be relative to it.
#[cfg(any(not(target_arch = "wasm32"), test))]
fn read(text: &str, from: &str) -> Option<(String, String)> {
    let j: serde_json::Value = serde_json::from_str(text).ok()?;
    let v = parts(j["version"].as_str()?)?;
    let page = j["page"].as_str()?;
    let page = if page.contains("://") { page.to_string() } else { format!("{}/{page}", from.rsplit_once('/')?.0) };
    // it is handed to the system to open, so nothing but a plain web address will do
    let plain = page.bytes().all(|c| c.is_ascii_alphanumeric() || b":/.-_~".contains(&c));
    let web = page.starts_with("https://") || page.starts_with("http://localhost:") || page.starts_with("http://127.0.0.1:");
    (plain && web).then(|| (format!("{}.{}.{}", v[0], v[1], v[2]), page))
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::*;
    use std::sync::Mutex;

    /// Set NEWSHOUND_UPDATE_URL when building to use your own server.
    const WHERE: &str = match option_env!("NEWSHOUND_UPDATE_URL") {
        Some(u) => u,
        None => "https://github.com/techytj/newshound/releases/latest/download/edition.json",
    };
    static STATE: Mutex<State> = Mutex::new(State::Idle);
    static PAGE: Mutex<String> = Mutex::new(String::new());

    pub fn state() -> State {
        STATE.lock().unwrap().clone()
    }
    fn set(s: State) {
        *STATE.lock().unwrap() = s;
    }

    fn ask(url: &str) -> Option<String> {
        let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(std::time::Duration::from_secs(12))).build().into();
        let mut r = agent.get(url).header("User-Agent", "newshound").call().ok()?;
        r.body_mut().with_config().limit(64 * 1024).read_to_string().ok()
    }

    pub fn check() {
        if state().busy() {
            return;
        }
        set(State::Checking);
        std::thread::spawn(|| {
            let url = std::env::var("NEWSHOUND_UPDATE_URL").unwrap_or(WHERE.into());
            set(match ask(&url) {
                None => State::Away,
                Some(text) => match read(&text, &url) {
                    None => State::Spoiled,
                    Some((v, page)) if parts(&v) > parts(VERSION) => {
                        *PAGE.lock().unwrap() = page;
                        State::Newer(v)
                    }
                    Some(_) => State::Latest,
                },
            });
        });
    }

    /// Open the download page in the browser.
    pub fn go() {
        let page = PAGE.lock().unwrap().clone();
        if page.is_empty() {
            return;
        }
        #[cfg(target_os = "android")]
        crate::platform::open_page(&page);
        #[cfg(not(target_os = "android"))]
        std::thread::spawn(move || {
            let mut c = if cfg!(windows) {
                let mut c = std::process::Command::new("rundll32");
                c.arg("url.dll,FileProtocolHandler");
                c
            } else {
                std::process::Command::new("xdg-open")
            };
            let _ = c.arg(page).status();
        });
    }

    /// An installed game is always all there.
    pub fn saved() -> bool {
        true
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub use native::*;

#[cfg(target_arch = "wasm32")]
mod web {
    use super::State;

    extern "C" {
        fn newshound_update_check();
        fn newshound_update_state() -> i32;
        fn newshound_update_percent() -> i32;
        fn newshound_update_version(dst: *mut u8, max: usize) -> usize;
        fn newshound_update_go();
        fn newshound_saved() -> i32;
    }
    pub fn state() -> State {
        unsafe {
            let version = || {
                let mut b = [0u8; 24];
                let n = newshound_update_version(b.as_mut_ptr(), b.len());
                String::from_utf8_lossy(&b[..n.min(24)]).into_owned()
            };
            match newshound_update_state() {
                1 => State::Checking,
                2 => State::Fetching(newshound_update_percent().clamp(0, 100) as u32),
                3 => State::Latest,
                4 => State::Ready(version()),
                5 => State::Away,
                6 => State::Direct,
                7 => State::Spoiled,
                _ => State::Idle,
            }
        }
    }
    pub fn check() {
        unsafe { newshound_update_check() }
    }
    pub fn go() {
        unsafe { newshound_update_go() }
    }
    pub fn saved() -> bool {
        unsafe { newshound_saved() != 0 }
    }
}
#[cfg(target_arch = "wasm32")]
pub use web::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_as_numbers() {
        assert!(parts("0.10.0") > parts("0.9.9") && parts("v1.0.0") > parts("0.99.0"));
        assert!(parts("1.2").is_none() && parts("1.2.3.4").is_none() && parts("new").is_none());
    }

    #[test]
    fn only_plain_web_pages_are_opened() {
        let at = "https://a.example/x/edition.json";
        let page = |p: &str| read(&format!(r#"{{"version":"0.4.0","page":"{p}"}}"#), at).map(|r| r.1);
        assert_eq!(page("get/").unwrap(), "https://a.example/x/get/");
        assert_eq!(page("https://b.example/d").unwrap(), "https://b.example/d");
        for bad in ["file:///etc/passwd", "http://b.example/", "https://b.example/ --x", "https://b.example/$(x)", "ms-settings://x"] {
            assert!(page(bad).is_none(), "{bad}");
        }
        assert!(read("<html>Not found</html>", at).is_none() && read(r#"{"version":"0.4.0"}"#, at).is_none());
    }
}
