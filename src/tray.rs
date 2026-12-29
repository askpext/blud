//! The shell callback needs a window on a thread that pumps Win32 messages.
use std::{ptr::null_mut, sync::mpsc, thread};
use windows_sys::{
    Win32::UI::{Shell::*, WindowsAndMessaging::*},
    core::w,
};

const TRAY: u32 = WM_APP + 73;
pub struct Tray {
    handle: usize,
    worker: Option<thread::JoinHandle<()>>,
}
impl Tray {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let worker = thread::spawn(move || unsafe {
            let owner = CreateWindowExW(
                0,
                w!("STATIC"),
                null_mut(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                null_mut(),
                null_mut(),
                null_mut(),
            );
            if owner.is_null() {
                return;
            }
            let mut pixels = [0u32; 32 * 32];
            for y in 0usize..32 {
                for x in 0usize..32 {
                    let h = [4, 8, 12, 6, 9, 4][(x / 5).min(5)];
                    pixels[y * 32 + x] =
                        if x >= 2 && x < 30 && (x - 2) % 5 < 3 && y.abs_diff(16) < h {
                            0xfffff4cf
                        } else {
                            0xff0c3142
                        };
                }
            }
            let icon = CreateIcon(
                null_mut(),
                32,
                32,
                1,
                32,
                [0; 128].as_ptr(),
                pixels.as_ptr().cast(),
            );
            let mut data = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as _,
                hWnd: owner,
                uID: 1,
                uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
                uCallbackMessage: TRAY,
                hIcon: icon,
                ..Default::default()
            };
            for (to, from) in data
                .szTip
                .iter_mut()
                .zip("blud · Open earbud controls".encode_utf16())
            {
                *to = from;
            }
            if !icon.is_null() && Shell_NotifyIconW(NIM_ADD, &data) != 0 {
                let _ = tx.send(owner as usize);
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                    if msg.message == WM_CLOSE {
                        break;
                    }
                    if msg.message == TRAY && msg.lParam as u32 == WM_LBUTTONUP {
                        let window = FindWindowW(null_mut(), w!("blud"));
                        let mut pid = 0;
                        GetWindowThreadProcessId(window, &mut pid);
                        if pid == std::process::id() {
                            ShowWindowAsync(window, SW_RESTORE);
                            SetForegroundWindow(window);
                        }
                    }
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                Shell_NotifyIconW(NIM_DELETE, &data);
            }
            if !icon.is_null() {
                DestroyIcon(icon);
            }
            DestroyWindow(owner);
        });
        Self {
            handle: rx.recv().unwrap_or(0),
            worker: Some(worker),
        }
    }
}
impl Drop for Tray {
    fn drop(&mut self) {
        if self.handle != 0 {
            unsafe {
                PostMessageW(self.handle as _, WM_CLOSE, 0, 0);
            }
        }
        if let Some(t) = self.worker.take() {
            let _ = t.join();
        }
    }
}
