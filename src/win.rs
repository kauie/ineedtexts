use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    mem::{size_of, zeroed},
    sync::OnceLock,
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    System::{ProcessStatus::*, SystemInformation::*, Threading::*},
    UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
};
pub fn apps() -> Vec<(u32, String)> {
    unsafe extern "system" fn visit(h: HWND, p: LPARAM) -> BOOL {
        if IsWindowVisible(h) != 0 && GetWindowTextLengthW(h) > 0 {
            let mut id = 0;
            GetWindowThreadProcessId(h, &mut id);
            if id != GetCurrentProcessId() {
                let proc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id);
                if !proc.is_null() {
                    let mut buf = [0u16; 1024];
                    let mut n = 1024;
                    if QueryFullProcessImageNameW(proc, 0, buf.as_mut_ptr(), &mut n) != 0 {
                        let path = String::from_utf16_lossy(&buf[..n as usize]);
                        let name = path.rsplit('\\').next().unwrap().trim_end_matches(".exe");
                        (*(p as *mut Vec<(u32, String)>)).push((id, name.into()));
                    }
                    CloseHandle(proc);
                }
            }
        }
        1
    }
    let mut v: Vec<(u32, String)> = vec![];
    unsafe {
        EnumWindows(Some(visit), &mut v as *mut _ as isize);
    }
    v.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    v.dedup();
    v
}
pub fn date() -> String {
    unsafe {
        let mut t = zeroed();
        GetLocalTime(&mut t);
        format!(
            "{}-{:02}-{:02}  {:02}:{:02}:{:02}",
            t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Toggle,
    Compact,
    Pin,
    Pass,
    Open,
    Stop,
    Settings,
    Exit,
    Restart,
}
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Status {
    #[default]
    Ready,
    Loading,
    Live,
    Paused,
    Finishing,
}
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub struct TrayState {
    pub status: Status,
    pub pin: bool,
    pub compact: bool,
    pub can_start: bool,
    pub closing: bool,
}
thread_local! {
 static QUEUE:RefCell<VecDeque<Action>>=const{RefCell::new(VecDeque::new())};
 static MENU:Cell<TrayState>=Cell::new(TrayState::default());
}
static CTX: OnceLock<eframe::egui::Context> = OnceLock::new();
static RESTART: OnceLock<u32> = OnceLock::new();
const TRAY: u32 = WM_APP + 82;
fn enqueue(a: Action) {
    QUEUE.with(|q| q.borrow_mut().push_back(a));
    if let Some(c) = CTX.get() {
        c.request_repaint()
    }
}
pub fn action() -> Option<Action> {
    QUEUE.with(|q| q.borrow_mut().pop_front())
}
fn commands(s: TrayState) -> [(Action, &'static str, bool, bool); 7] {
    use Action::*;
    use Status::*;
    [
        (Open, "Open ineedtexts", true, false),
        (
            Toggle,
            match s.status {
                Ready => "Start transcription",
                Paused => "Resume",
                _ => "Pause",
            },
            !s.closing
                && match s.status {
                    Ready => s.can_start,
                    Live | Paused => true,
                    _ => false,
                },
            false,
        ),
        (
            Stop,
            "Stop transcription",
            !s.closing && matches!(s.status, Loading | Live | Paused),
            false,
        ),
        (Pin, "Always on top", true, s.pin),
        (Compact, "Compact mode", true, s.compact),
        (Settings, "Settings", true, false),
        (Exit, "Exit", !s.closing, false),
    ]
}
unsafe fn popup(h: HWND) -> Option<Action> {
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return None;
    }
    let items = commands(MENU.with(Cell::get));
    for (i, (_, name, enabled, checked)) in items.iter().enumerate() {
        if i == 3 || i == 6 {
            AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        }
        let name: Vec<_> = name.encode_utf16().chain([0]).collect();
        let flags =
            if *enabled { MF_ENABLED } else { MF_GRAYED } | if *checked { MF_CHECKED } else { 0 };
        AppendMenuW(menu, flags, i + 1, name.as_ptr());
    }
    let mut pt = zeroed();
    GetCursorPos(&mut pt);
    SetForegroundWindow(h);
    let chosen = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
        pt.x,
        pt.y,
        0,
        h,
        std::ptr::null(),
    );
    PostMessageW(h, WM_NULL, 0, 0);
    DestroyMenu(menu);
    items
        .get((chosen as usize).wrapping_sub(1))
        .map(|item| item.0)
}
unsafe extern "system" fn callback(
    h: HWND,
    m: u32,
    w: WPARAM,
    l: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    let a = if m == TRAY {
        match l as u32 {
            WM_LBUTTONUP => Action::Open,
            WM_RBUTTONUP => match popup(h) {
                Some(a) => a,
                None => return 0,
            },
            _ => return 0,
        }
    } else if m == WM_HOTKEY && (301..=304).contains(&w) {
        [Action::Toggle, Action::Compact, Action::Pin, Action::Pass][w - 301]
    } else if m != 0 && Some(&m) == RESTART.get() {
        Action::Restart
    } else {
        return DefSubclassProc(h, m, w, l);
    };
    if matches!(a, Action::Open | Action::Settings | Action::Exit) {
        if IsIconic(h) != 0 {
            ShowWindow(h, SW_RESTORE);
        } else {
            ShowWindow(h, SW_SHOW);
        }
        SetForegroundWindow(h);
    }
    enqueue(a);
    0
}
pub struct Window {
    h: HWND,
    tray: NOTIFYICONDATAW,
    last: Option<TrayState>,
    hook: bool,
}
impl Window {
    pub fn new(h: HWND, ctx: eframe::egui::Context) -> Self {
        unsafe {
            let _ = CTX.set(ctx);
            let msg: Vec<_> = "TaskbarCreated".encode_utf16().chain([0]).collect();
            RESTART.get_or_init(|| RegisterWindowMessageW(msg.as_ptr()));
            let hook = SetWindowSubclass(h, Some(callback), 82, 0) != 0;
            let mut tray: NOTIFYICONDATAW = zeroed();
            tray.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
            tray.hWnd = h;
            tray.uID = 82;
            tray.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            tray.uCallbackMessage = TRAY;
            let module =
                windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null());
            tray.hIcon = LoadImageW(
                module,
                1usize as *const u16,
                IMAGE_ICON,
                GetSystemMetrics(SM_CXSMICON),
                GetSystemMetrics(SM_CYSMICON),
                LR_SHARED,
            ) as HICON;
            if tray.hIcon.is_null() {
                tray.hIcon = SendMessageW(h, WM_GETICON, ICON_BIG as usize, 0) as HICON
            }
            Self {
                h,
                tray,
                last: None,
                hook,
            }
        }
    }
    pub fn restart(&mut self) {
        self.last = None
    }
    pub fn sync(&mut self, state: TrayState) -> bool {
        if !self.hook || self.tray.hIcon.is_null() {
            return false;
        }
        MENU.with(|v| v.set(state));
        if self.last == Some(state) {
            return true;
        }
        let status = match state.status {
            Status::Ready => "Ready",
            Status::Loading => "Loading",
            Status::Live => "Transcribing",
            Status::Paused => "Paused",
            Status::Finishing => "Finishing",
        };
        self.tray.szTip.fill(0);
        for (a, b) in self
            .tray
            .szTip
            .iter_mut()
            .zip(format!("ineedtexts • {status}").encode_utf16())
        {
            *a = b
        }
        let ok = unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &self.tray) != 0
                || Shell_NotifyIconW(NIM_ADD, &self.tray) != 0
        };
        self.last = ok.then_some(state);
        ok
    }
    pub fn hide(&mut self) -> bool {
        let Some(state) = self.last.take() else {
            return false;
        };
        if !self.sync(state) {
            return false;
        }
        unsafe {
            ShowWindow(self.h, SW_HIDE);
        }
        true
    }
    pub fn restore(&self) {
        unsafe {
            ShowWindow(
                self.h,
                if IsIconic(self.h) != 0 {
                    SW_RESTORE
                } else {
                    SW_SHOW
                },
            );
            SetForegroundWindow(self.h);
        }
    }
    pub fn keys(&self, keys: &[u8; 4]) -> bool {
        unsafe {
            for i in 301..=304 {
                UnregisterHotKey(self.h, i);
            }
            let mut ok = true;
            for (i, k) in keys.iter().enumerate() {
                if *k != 0
                    && RegisterHotKey(
                        self.h,
                        301 + i as i32,
                        MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
                        *k as u32,
                    ) == 0
                {
                    ok = false
                }
            }
            ok
        }
    }
    pub fn opacity(&self, v: u8) {
        unsafe {
            let s = GetWindowLongW(self.h, GWL_EXSTYLE);
            SetWindowLongW(self.h, GWL_EXSTYLE, s | WS_EX_LAYERED as i32);
            SetLayeredWindowAttributes(self.h, 0, v, LWA_ALPHA);
        }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.tray);
            RemoveWindowSubclass(self.h, Some(callback), 82);
        }
        self.keys(&[0; 4]);
    }
}
#[derive(Default)]
pub struct Meter {
    prev: Option<(Instant, u64)>,
    pub mb: usize,
    pub cpu: f64,
}
impl Meter {
    pub fn read(&mut self) {
        unsafe {
            let p = GetCurrentProcess();
            let mut mem: PROCESS_MEMORY_COUNTERS = zeroed();
            GetProcessMemoryInfo(p, &mut mem, size_of::<PROCESS_MEMORY_COUNTERS>() as u32);
            self.mb = mem.WorkingSetSize / 1048576;
            let (mut a, mut b, mut k, mut u) = (zeroed(), zeroed(), zeroed(), zeroed());
            GetProcessTimes(p, &mut a, &mut b, &mut k, &mut u);
            let ticks = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
            let total = ticks(k) + ticks(u);
            if let Some((when, old)) = self.prev {
                if when.elapsed().as_secs_f64() < 0.8 {
                    return;
                }
                self.cpu = total.saturating_sub(old) as f64
                    / 100000.
                    / when.elapsed().as_secs_f64()
                    / std::thread::available_parallelism().map_or(1, usize::from) as f64;
            }
            self.prev = Some((Instant::now(), total));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tray_queue_preserves_order() {
        enqueue(Action::Pin);
        enqueue(Action::Toggle);
        enqueue(Action::Pin);
        assert_eq!(action(), Some(Action::Pin));
        assert_eq!(action(), Some(Action::Toggle));
        assert_eq!(action(), Some(Action::Pin));
        assert_eq!(action(), None);
    }
    #[test]
    fn menu_follows_capture() {
        let mut s = TrayState {
            can_start: true,
            ..Default::default()
        };
        assert!(commands(s)[1].2);
        assert!(!commands(s)[2].2);
        s.status = Status::Paused;
        assert_eq!(commands(s)[1].1, "Resume");
        assert!(commands(s)[2].2);
        s.status = Status::Finishing;
        assert!(!commands(s)[1].2);
        assert!(!commands(s)[2].2);
    }
}
