use crate::engine::{self, LARGE};
use std::{
    fs, io,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        atomic::{AtomicU8, Ordering::Relaxed},
        mpsc, Arc,
    },
    thread,
    time::Duration,
};
pub const SIZE: u64 = 482440461;
pub const PART: &str = "ultra.tar.bz2.part";
const HASH: &str = "6fc4426b54aa549a0019b8a75b8dea59164e71790a37ac56a045ad57f915f714";
const URL:&str="https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8.tar.bz2";
pub const PAUSE: u8 = 1;
pub const CANCEL: u8 = 2;
pub const CHECK: u8 = 3;
pub const UNPACK: u8 = 4;
pub struct Transfer {
    pub control: Arc<AtomicU8>,
    pub result: mpsc::Receiver<Result<bool, String>>,
}
pub fn bytes() -> u64 {
    fs::metadata(PART).map_or(0, |m| m.len())
}
fn system(tool: &str) -> Command {
    let path =
        PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()))
            .join("System32")
            .join(tool);
    let mut c = Command::new(path);
    c.creation_flags(0x08000000);
    c
}
fn free() -> io::Result<u64> {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetDiskFreeSpaceExW(
            path: *const u16,
            available: *mut u64,
            total: *mut u64,
            free: *mut u64,
        ) -> i32;
    }
    let mut space = 0;
    let null = std::ptr::null_mut();
    if unsafe { GetDiskFreeSpaceExW([46u16, 0].as_ptr(), &mut space, null, null) } == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(space)
    }
}
fn delete(p: &Path) -> io::Result<()> {
    match fs::remove_file(p) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        r => r,
    }
}
fn lock() -> io::Result<fs::File> {
    let f = fs::File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(".models.lock")?;
    f.try_lock()
        .map_err(|_| io::Error::other("Another copy is managing speech models."))?;
    Ok(f)
}
pub fn remove() -> io::Result<()> {
    if Path::new("parakeet").is_symlink() {
        return Err(io::Error::other("Invalid model directory"));
    }
    let _guard = lock()?;
    for (n, _) in LARGE {
        delete(&Path::new("parakeet").join(n))?;
    }
    let _ = fs::remove_dir("parakeet");
    Ok(())
}
pub fn discard() -> io::Result<()> {
    let _guard = lock()?;
    delete(Path::new(PART))
}
pub fn start() -> Transfer {
    let (send, result) = mpsc::channel();
    let control = Arc::new(AtomicU8::new(0));
    let state = control.clone();
    thread::spawn(move || {
        let _ = send.send(install(&state).map_err(|e| e.to_string()));
    });
    Transfer { control, result }
}
fn check_space(remaining: u64, free: u64) -> io::Result<()> {
    if free < remaining + 700_000_000 {
        return Err(io::Error::other(
            "Free at least 1.2 GB on this drive to install Ultra.",
        ));
    }
    Ok(())
}
fn download(state: &AtomicU8) -> io::Result<bool> {
    if Path::new(PART).is_symlink() {
        return Err(io::Error::other("Invalid download path"));
    }
    if bytes() > SIZE {
        delete(Path::new(PART))?
    }
    check_space(SIZE.saturating_sub(bytes()), free()?)?;
    for attempt in 0..3 {
        if bytes() == SIZE {
            break;
        }
        let mut job = system("curl.exe")
            .args([
                "-q",
                "--proto",
                "=https",
                "-fsSL",
                "--connect-timeout",
                "20",
                "--speed-limit",
                "1024",
                "--speed-time",
                "45",
                "-C",
                "-",
                "-o",
                PART,
                URL,
            ])
            .spawn()?;
        let status = loop {
            if let Some(code) = job.try_wait()? {
                break code;
            }
            let request = state.load(Relaxed);
            if request == PAUSE || request == CANCEL {
                let _ = job.kill();
                job.wait()?;
                if request == CANCEL {
                    delete(Path::new(PART))?
                }
                return Ok(false);
            }
            thread::sleep(Duration::from_millis(120));
        };
        if status.success() && bytes() == SIZE {
            break;
        }
        if status.code() == Some(33) {
            delete(Path::new(PART))?
        }
        if attempt == 2 {
            return Err(io::Error::other(
                "Download interrupted. Check your connection and retry.",
            ));
        }
        thread::sleep(Duration::from_millis(600));
    }
    if let Err(request) = state.compare_exchange(0, CHECK, Relaxed, Relaxed) {
        if request == CANCEL {
            delete(Path::new(PART))?
        }
        return Ok(false);
    }
    Ok(true)
}
fn install(state: &AtomicU8) -> io::Result<bool> {
    let _guard = lock()?;
    let stage = Path::new(".ultra-staging");
    if stage.is_symlink() {
        return Err(io::Error::other("Invalid staging directory"));
    }
    if stage.exists() {
        for (n, _) in LARGE {
            delete(&stage.join(n))?
        }
        fs::remove_dir(stage)?
    }
    if !download(state)? {
        return Ok(false);
    }
    if !engine::valid(Path::new(PART), HASH) {
        delete(Path::new(PART))?;
        return Err(io::Error::other(
            "The download failed verification. Retry to download a fresh copy.",
        ));
    }
    state.store(UNPACK, Relaxed);
    fs::create_dir(stage)?;
    let extraction = system("tar.exe")
        .args(["-xf", PART, "-C", ".ultra-staging", "--strip-components=1"])
        .args(LARGE.map(|(n, _)| format!("sherpa-onnx-nemo-parakeet-tdt-0.6b-v2-int8/{n}")))
        .status()?;
    if !extraction.success() || !engine::verified(stage) {
        return Err(io::Error::other(
            "Could not extract and verify Ultra. Check free space and retry.",
        ));
    }
    let dest = Path::new("parakeet");
    if !dest.exists() {
        fs::rename(stage, dest)?
    } else {
        if dest.is_symlink() {
            return Err(io::Error::other("Invalid model directory"));
        }
        for (n, _) in LARGE {
            fs::rename(stage.join(n), dest.join(n))?
        }
        fs::remove_dir(stage)?;
    }
    delete(Path::new(PART))?;
    Ok(true)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn low_space() {
        assert!(check_space(SIZE, 700_000_000).is_err());
        assert!(check_space(100, 720_000_000).is_ok())
    }
    #[test]
    #[ignore]
    fn transfer_controls() {
        let p = PathBuf::from(std::env::var_os("MODEL_SANDBOX").unwrap())
            .canonicalize()
            .unwrap();
        assert!(p.ends_with("transfer-test"));
        std::env::set_current_dir(p).unwrap();
        let t = start();
        thread::sleep(Duration::from_millis(900));
        t.control.store(PAUSE, Relaxed);
        assert!(!t.result.recv().unwrap().unwrap());
        let t = start();
        thread::sleep(Duration::from_millis(800));
        t.control.store(CANCEL, Relaxed);
        assert!(!t.result.recv().unwrap().unwrap());
        assert_eq!(bytes(), 0);
        fs::File::create(PART).unwrap().set_len(SIZE).unwrap();
        assert!(install(&AtomicU8::new(0)).is_err());
        assert_eq!(bytes(), 0);
        assert!(!engine::large_present());
    }
    #[test]
    #[ignore]
    fn resume_archive() {
        let p = PathBuf::from(std::env::var_os("MODEL_SANDBOX").unwrap())
            .canonicalize()
            .unwrap();
        assert!(p.ends_with("resume-test"));
        std::env::set_current_dir(p).unwrap();
        assert_eq!(bytes(), SIZE - 1000000);
        assert!(download(&AtomicU8::new(0)).unwrap());
        assert!(engine::valid(Path::new(PART), HASH));
    }
    #[test]
    #[ignore]
    fn install_cached() {
        let path = std::env::var_os("MODEL_SANDBOX").unwrap();
        std::env::set_current_dir(path).unwrap();
        assert_eq!(bytes(), SIZE);
        assert!(install(&AtomicU8::new(0)).unwrap());
        assert!(engine::parakeet_ready());
        assert_eq!(bytes(), 0);
    }
}
#[cfg(test)]
#[test]
#[ignore]
fn remove_preserves_user_data() {
    let root = PathBuf::from(std::env::var_os("MODEL_SANDBOX").unwrap())
        .canonicalize()
        .unwrap();
    assert!(root.ends_with("remove-test"));
    std::env::set_current_dir(root).unwrap();
    fs::create_dir("history").unwrap();
    fs::create_dir("parakeet").unwrap();
    fs::write("history/example.json", b"retain").unwrap();
    fs::write("parakeet/other", b"unrelated").unwrap();
    for (n, _) in LARGE {
        fs::write(Path::new("parakeet").join(n), b"model").unwrap()
    }
    assert!(engine::large_present());
    remove().unwrap();
    assert!(!engine::large_present());
    assert_eq!(fs::read("history/example.json").unwrap(), b"retain");
    assert_eq!(fs::read("parakeet/other").unwrap(), b"unrelated");
}
