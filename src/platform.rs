//! What differs between a desktop, an Android phone and a browser: where saves
//! live, what day it is, and how dense the screen is.

/// Open a web page (MainActivity.openPage, packaging/android/activity-body.java).
#[cfg(target_os = "android")]
pub fn open_page(url: &str) {
    use macroquad::miniquad::native::android::{attach_jni_env, ACTIVITY};
    let Ok(url) = std::ffi::CString::new(url) else { return };
    unsafe {
        let env = attach_jni_env();
        let activity = ACTIVITY;
        if env.is_null() || activity.is_null() {
            return;
        }
        let f = &**env;
        let (Some(new_str), Some(class_of), Some(method), Some(call), Some(failed), Some(clear), Some(del)) =
            (f.NewStringUTF, f.GetObjectClass, f.GetMethodID, f.CallVoidMethod, f.ExceptionCheck, f.ExceptionClear, f.DeleteLocalRef)
        else {
            return;
        };
        let text = new_str(env, url.as_ptr());
        let class = class_of(env, activity);
        let id = method(env, class, c"openPage".as_ptr(), c"(Ljava/lang/String;)V".as_ptr());
        if !id.is_null() {
            call(env, activity, id, text);
        }
        if failed(env) != 0 {
            clear(env);
        }
        del(env, text);
        del(env, class);
    }
}

/// Seconds since 1970, and the same in local time.
pub fn unix_secs() -> f64 {
    macroquad::miniquad::date::now()
}

pub fn date(fmt: &str) -> String {
    #[cfg(not(target_arch = "wasm32"))]
    return chrono::Local::now().format(fmt).to_string();
    #[cfg(target_arch = "wasm32")]
    {
        let secs = unix_secs() as i64;
        let local = secs + unsafe { newshound_tz_offset(secs as f64) } as i64 * 60;
        chrono::DateTime::from_timestamp(local, 0).map_or(String::new(), |d| d.format(fmt).to_string())
    }
}

/// The player's own day.
pub fn today() -> String {
    crate::arg("--day").unwrap_or_else(|| date("%Y-%m-%d"))
}

/// From six o'clock until midnight, by the player's own clock.
pub fn evening() -> bool {
    let hour = crate::arg("--hour").unwrap_or_else(|| date("%H"));
    hour.parse::<u32>().is_ok_and(|h| h >= 18)
}

/// A phone or tablet: a finger, a dense screen and a small graphics chip.
pub const HANDHELD: bool = cfg!(any(target_os = "android", target_arch = "wasm32"));

/// Real pixels per layout pixel, beyond what the window system already handles.
pub fn density() -> f32 {
    #[cfg(target_os = "android")]
    return f32::from_bits(DENSITY.load(std::sync::atomic::Ordering::Relaxed));
    #[cfg(not(target_os = "android"))]
    crate::arg("--density").and_then(|d| d.parse().ok()).unwrap_or(1.0)
}

#[cfg(target_os = "android")]
static DENSITY: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x4020_0000); // 2.5

/// Called by the activity as it starts (packaging/android/Screen.java).
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_rust_newshound_Screen_density(_env: *mut std::ffi::c_void, _class: *mut std::ffi::c_void, d: f32) {
    DENSITY.store(d.clamp(0.75, 6.0).to_bits(), std::sync::atomic::Ordering::Relaxed);
}

#[cfg(target_arch = "wasm32")]
extern "C" {
    fn newshound_tz_offset(secs: f64) -> f64;
    fn newshound_store_len() -> i32;
    fn newshound_store_read(dst: *mut u8);
    fn newshound_store_write(p: *const u8, len: usize);
}

#[cfg(target_arch = "wasm32")]
pub fn read_save() -> Option<String> {
    unsafe {
        let n = newshound_store_len();
        if n < 0 {
            return None;
        }
        let mut b = vec![0u8; n as usize];
        newshound_store_read(b.as_mut_ptr());
        String::from_utf8(b).ok()
    }
}
#[cfg(target_arch = "wasm32")]
pub fn write_save(s: &str) {
    unsafe { newshound_store_write(s.as_ptr(), s.len()) }
}
#[cfg(target_arch = "wasm32")]
pub fn set_aside_save() {}

#[cfg(not(target_arch = "wasm32"))]
mod disk {
    use std::path::PathBuf;

    #[cfg(target_os = "android")]
    fn dir() -> PathBuf {
        // the app's own files folder
        let cmd = std::fs::read("/proc/self/cmdline").unwrap_or_default();
        let pkg = String::from_utf8_lossy(cmd.split(|&b| b == 0).next().unwrap_or(&[])).trim().to_string();
        format!("/data/data/{pkg}/files").into()
    }
    #[cfg(not(target_os = "android"))]
    fn dir() -> PathBuf {
        if let Some(d) = std::env::var_os("NEWSHOUND_DIR") {
            return d.into();
        }
        let var = |k: &str| std::env::var_os(k).map(PathBuf::from);
        let base = if cfg!(windows) { var("APPDATA") } else { var("XDG_DATA_HOME").or_else(|| var("HOME").map(|h| h.join(".local/share"))) };
        base.unwrap_or_default().join("newshound")
    }

    pub fn read_save() -> Option<String> {
        // the game's first name was Daily Seeker: bring those saves along
        #[cfg(target_os = "linux")]
        {
            let old = dir().with_file_name("daily-seeker");
            if std::env::var_os("NEWSHOUND_DIR").is_none() && old.exists() && !dir().exists() {
                let _ = std::fs::rename(&old, dir());
            }
        }
        std::fs::read_to_string(dir().join("save.json")).ok()
    }
    pub fn write_save(s: &str) {
        let d = dir();
        let _ = std::fs::create_dir_all(&d);
        let tmp = d.join("save.json.tmp");
        if std::fs::write(&tmp, s).is_ok() {
            let _ = std::fs::rename(tmp, d.join("save.json"));
        }
    }
    /// Keep a file we can't read, rather than writing over it.
    pub fn set_aside_save() {
        let _ = std::fs::rename(dir().join("save.json"), dir().join("save.json.bad"));
    }
}
#[cfg(not(target_arch = "wasm32"))]
pub use disk::*;
