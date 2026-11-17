use crate::{emit_key_event, APP_HANDLE, IS_LISTENING, SHOULD_STOP, SHORTCUT_BLOCK_RULE};
use lazy_static::lazy_static;
use rdev::{grab, Button, Event, EventType, Key};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use std::thread::{self, JoinHandle};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER,
    RIDEV_INPUTSINK, RIDEV_REMOVE, RID_INPUT, RIM_TYPEMOUSE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, PostMessageW,
    PostQuitMessage, RegisterClassW, TranslateMessage, CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT,
    HWND_MESSAGE, MSG, WM_DESTROY, WM_INPUT, WM_QUIT, WNDCLASSW,
};

lazy_static! {
    static ref GRAB_THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);
    static ref RAW_INPUT_THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);
    static ref RAW_INPUT_HWND: Mutex<Option<isize>> = Mutex::new(None);
    static ref PRESSED_MODIFIERS: Mutex<HashSet<String>> = Mutex::new(HashSet::new());
}

const MODIFIER_KEYS: &[&str] = &[
    "LeftCtrl", "RightCtrl",
    "LeftShift", "RightShift",
    "LeftAlt", "RightAlt",
    "LeftWindows", "RightWindows",
];

static PREV_RAW_BUTTONS: AtomicU32 = AtomicU32::new(0);
static RAW_INPUT_RUNNING: AtomicBool = AtomicBool::new(false);

fn key_to_code(key: Key) -> (&'static str, u32) {
    match key {
        Key::ControlLeft => ("LeftCtrl", 0xA2),
        Key::ControlRight => ("RightCtrl", 0xA3),
        Key::ShiftLeft => ("LeftShift", 0xA0),
        Key::ShiftRight => ("RightShift", 0xA1),
        Key::Alt => ("LeftAlt", 0xA4),
        Key::AltGr => ("RightAlt", 0xA5),
        Key::MetaLeft => ("LeftWindows", 0x5B),
        Key::MetaRight => ("RightWindows", 0x5C),
        Key::KeyA => ("KeyA", 0x41),
        Key::KeyB => ("KeyB", 0x42),
        Key::KeyC => ("KeyC", 0x43),
        Key::KeyD => ("KeyD", 0x44),
        Key::KeyE => ("KeyE", 0x45),
        Key::KeyF => ("KeyF", 0x46),
        Key::KeyG => ("KeyG", 0x47),
        Key::KeyH => ("KeyH", 0x48),
        Key::KeyI => ("KeyI", 0x49),
        Key::KeyJ => ("KeyJ", 0x4A),
        Key::KeyK => ("KeyK", 0x4B),
        Key::KeyL => ("KeyL", 0x4C),
        Key::KeyM => ("KeyM", 0x4D),
        Key::KeyN => ("KeyN", 0x4E),
        Key::KeyO => ("KeyO", 0x4F),
        Key::KeyP => ("KeyP", 0x50),
        Key::KeyQ => ("KeyQ", 0x51),
        Key::KeyR => ("KeyR", 0x52),
        Key::KeyS => ("KeyS", 0x53),
        Key::KeyT => ("KeyT", 0x54),
        Key::KeyU => ("KeyU", 0x55),
        Key::KeyV => ("KeyV", 0x56),
        Key::KeyW => ("KeyW", 0x57),
        Key::KeyX => ("KeyX", 0x58),
        Key::KeyY => ("KeyY", 0x59),
        Key::KeyZ => ("KeyZ", 0x5A),
        Key::Num0 => ("Digit0", 0x30),
        Key::Num1 => ("Digit1", 0x31),
        Key::Num2 => ("Digit2", 0x32),
        Key::Num3 => ("Digit3", 0x33),
        Key::Num4 => ("Digit4", 0x34),
        Key::Num5 => ("Digit5", 0x35),
        Key::Num6 => ("Digit6", 0x36),
        Key::Num7 => ("Digit7", 0x37),
        Key::Num8 => ("Digit8", 0x38),
        Key::Num9 => ("Digit9", 0x39),
        Key::F1 => ("F1", 0x70),
        Key::F2 => ("F2", 0x71),
        Key::F3 => ("F3", 0x72),
        Key::F4 => ("F4", 0x73),
        Key::F5 => ("F5", 0x74),
        Key::F6 => ("F6", 0x75),
        Key::F7 => ("F7", 0x76),
        Key::F8 => ("F8", 0x77),
        Key::F9 => ("F9", 0x78),
        Key::F10 => ("F10", 0x79),
        Key::F11 => ("F11", 0x7A),
        Key::F12 => ("F12", 0x7B),
        Key::BackQuote => ("Backquote", 0xC0),
        Key::Minus => ("Minus", 0xBD),
        Key::Equal => ("Equal", 0xBB),
        Key::Backspace => ("Backspace", 0x08),
        Key::Tab => ("Tab", 0x09),
        Key::LeftBracket => ("BracketLeft", 0xDB),
        Key::RightBracket => ("BracketRight", 0xDD),
        Key::BackSlash => ("Backslash", 0xDC),
        Key::SemiColon => ("Semicolon", 0xBA),
        Key::Quote => ("Quote", 0xDE),
        Key::Return => ("Enter", 0x0D),
        Key::Comma => ("Comma", 0xBC),
        Key::Dot => ("Period", 0xBE),
        Key::Slash => ("Slash", 0xBF),
        Key::Space => ("Space", 0x20),
        Key::CapsLock => ("CapsLock", 0x14),
        Key::UpArrow => ("ArrowUp", 0x26),
        Key::DownArrow => ("ArrowDown", 0x28),
        Key::LeftArrow => ("ArrowLeft", 0x25),
        Key::RightArrow => ("ArrowRight", 0x27),
        Key::Home => ("Home", 0x24),
        Key::End => ("End", 0x23),
        Key::PageUp => ("PageUp", 0x21),
        Key::PageDown => ("PageDown", 0x22),
        Key::Insert => ("Insert", 0x2D),
        Key::Delete => ("Delete", 0x2E),
        Key::Kp0 => ("Numpad0", 0x60),
        Key::Kp1 => ("Numpad1", 0x61),
        Key::Kp2 => ("Numpad2", 0x62),
        Key::Kp3 => ("Numpad3", 0x63),
        Key::Kp4 => ("Numpad4", 0x64),
        Key::Kp5 => ("Numpad5", 0x65),
        Key::Kp6 => ("Numpad6", 0x66),
        Key::Kp7 => ("Numpad7", 0x67),
        Key::Kp8 => ("Numpad8", 0x68),
        Key::Kp9 => ("Numpad9", 0x69),
        Key::KpMultiply => ("NumpadMultiply", 0x6A),
        Key::KpPlus => ("NumpadAdd", 0x6B),
        Key::KpMinus => ("NumpadSubtract", 0x6D),
        Key::KpDivide => ("NumpadDivide", 0x6F),
        Key::KpReturn => ("NumpadEnter", 0x0D),
        Key::KpDelete => ("NumpadDecimal", 0x6E),
        Key::Escape => ("Escape", 0x1B),
        Key::PrintScreen => ("PrintScreen", 0x2A),
        Key::Pause => ("Pause", 0x13),
        Key::ScrollLock => ("ScrollLock", 0x91),
        Key::NumLock => ("NumLock", 0x90),
        Key::Function => ("Fn", 0xFF),
        Key::IntlBackslash => ("IntlBackslash", 0xE2),
        Key::Unknown(code) => ("Unknown", code),
    }
}

/// 左/右键不可绑定，返回 None。
fn button_to_keycode(button: Button) -> Option<(&'static str, u32)> {
    match button {
        Button::Middle => Some(("MouseMiddle", 0x04)),
        Button::Unknown(1) => Some(("Mouse4", 0x05)),
        Button::Unknown(2) => Some(("Mouse5", 0x06)),
        Button::Unknown(3) => Some(("Mouse6", 0x07)),
        Button::Unknown(4) => Some(("Mouse7", 0x08)),
        Button::Left | Button::Right | Button::Unknown(_) => None,
    }
}

fn should_block_key(keycode: &str) -> bool {
    let block_rule = match SHORTCUT_BLOCK_RULE.lock() {
        Ok(guard) => guard,
        Err(_) => return false,
    };

    let required_modifiers = match block_rule.blocks.get(keycode) {
        Some(modifiers) => modifiers,
        None => {
            tracing::debug!("[Keyhook] ✅ Key {} not in block list", keycode);
            return false;
        }
    };

    if required_modifiers.is_empty() {
        tracing::info!("[Keyhook] 🚫 Blocking single-key shortcut: {}", keycode);
        return true;
    }

    let pressed_modifiers = match PRESSED_MODIFIERS.lock() {
        Ok(guard) => guard,
        Err(_) => return false,
    };

    for required in required_modifiers {
        if !pressed_modifiers.contains(required) {
            return false;
        }
    }

    tracing::info!(
        "[Keyhook] 🚫 Blocking combo key: {} (modifiers: {:?})",
        keycode, required_modifiers
    );
    true
}

fn update_modifier_state(keycode: &str, pressed: bool) {
    if !MODIFIER_KEYS.contains(&keycode) {
        return;
    }
    if let Ok(mut guard) = PRESSED_MODIFIERS.lock() {
        if pressed {
            guard.insert(keycode.to_string());
        } else {
            guard.remove(keycode);
        }
    }
}

fn emit_button_event(keycode: &str, raw_code: u32, is_press: bool) {
    let event_type = if is_press { "down" } else { "up" };
    tracing::debug!("[Keyhook] 🖱️ Mouse event: {} ({})", keycode, event_type);
    if let Ok(guard) = APP_HANDLE.lock() {
        if let Some(app) = guard.as_ref() {
            emit_key_event(
                app,
                crate::KeyEventPayload {
                    keycode: keycode.to_string(),
                    raw_code,
                    event_type: event_type.to_string(),
                },
            );
        }
    }
}

fn handle_raw_extra_buttons(ul_raw_buttons: u32) {
    let prev = PREV_RAW_BUTTONS.swap(ul_raw_buttons, Ordering::SeqCst);
    const EXTRA: &[(&str, u32, u32)] = &[
        ("Mouse6", 0x07, 1 << 5),
        ("Mouse7", 0x08, 1 << 6),
    ];
    for &(keycode, raw_code, mask) in EXTRA {
        let was = (prev & mask) != 0;
        let now = (ul_raw_buttons & mask) != 0;
        if was != now {
            emit_button_event(keycode, raw_code, now);
        }
    }
}

unsafe extern "system" fn raw_input_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_INPUT => {
            let mut size: u32 = 0;
            GetRawInputData(
                lparam as HRAWINPUT,
                RID_INPUT,
                std::ptr::null_mut(),
                &mut size,
                std::mem::size_of::<RAWINPUTHEADER>() as u32,
            );
            if size > 0 {
                let mut buffer = vec![0u8; size as usize];
                let result = GetRawInputData(
                    lparam as HRAWINPUT,
                    RID_INPUT,
                    buffer.as_mut_ptr() as *mut _,
                    &mut size,
                    std::mem::size_of::<RAWINPUTHEADER>() as u32,
                );
                if result as u32 == size {
                    let raw = &*(buffer.as_ptr() as *const RAWINPUT);
                    if raw.header.dwType == RIM_TYPEMOUSE && !SHOULD_STOP.load(Ordering::SeqCst) {
                        handle_raw_extra_buttons(raw.data.mouse.ulRawButtons);
                    }
                }
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn start_raw_input_thread() {
    if RAW_INPUT_RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    PREV_RAW_BUTTONS.store(0, Ordering::SeqCst);

    let handle = thread::spawn(|| {
        tracing::info!("[Keyhook] Raw Input thread started");
        unsafe {
            let class_name = wide_null("VoconlyKeyhookRawInput");
            let hinstance = GetModuleHandleW(std::ptr::null());

            let wc = WNDCLASSW {
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(raw_input_wnd_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: 0 as _,
                hCursor: 0 as _,
                hbrBackground: 0 as _,
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name.as_ptr(),
            };
            let _ = RegisterClassW(&wc);

            let window_name = wide_null("Voconly Raw Input");
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                window_name.as_ptr(),
                0,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                HWND_MESSAGE,
                0 as _,
                hinstance,
                std::ptr::null(),
            );

            if hwnd.is_null() {
                tracing::error!("[Keyhook] CreateWindowExW failed for Raw Input");
                RAW_INPUT_RUNNING.store(false, Ordering::SeqCst);
                return;
            }

            if let Ok(mut guard) = RAW_INPUT_HWND.lock() {
                *guard = Some(hwnd as isize);
            }

            let rid = RAWINPUTDEVICE {
                usUsagePage: 0x01,
                usUsage: 0x02,
                dwFlags: RIDEV_INPUTSINK,
                hwndTarget: hwnd,
            };
            if RegisterRawInputDevices(&rid, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32) == 0 {
                tracing::error!("[Keyhook] RegisterRawInputDevices failed");
                DestroyWindow(hwnd);
                RAW_INPUT_RUNNING.store(false, Ordering::SeqCst);
                return;
            }

            tracing::info!("[Keyhook] Raw Input registered for extra mouse buttons");

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, 0 as HWND, 0, 0) > 0 {
                if SHOULD_STOP.load(Ordering::SeqCst) || msg.message == WM_QUIT {
                    break;
                }
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let rid_remove = RAWINPUTDEVICE {
                usUsagePage: 0x01,
                usUsage: 0x02,
                dwFlags: RIDEV_REMOVE,
                hwndTarget: 0 as HWND,
            };
            let _ = RegisterRawInputDevices(
                &rid_remove,
                1,
                std::mem::size_of::<RAWINPUTDEVICE>() as u32,
            );
            DestroyWindow(hwnd);
            if let Ok(mut guard) = RAW_INPUT_HWND.lock() {
                *guard = None;
            }
            RAW_INPUT_RUNNING.store(false, Ordering::SeqCst);
            tracing::info!("[Keyhook] Raw Input thread ended");
        }
    });

    if let Ok(mut guard) = RAW_INPUT_THREAD.lock() {
        *guard = Some(handle);
    }
}

fn stop_raw_input_thread() {
    if let Ok(guard) = RAW_INPUT_HWND.lock() {
        if let Some(hwnd_val) = *guard {
            unsafe {
                PostMessageW(hwnd_val as HWND, WM_QUIT, 0, 0);
            }
        }
    }
    if let Ok(mut guard) = RAW_INPUT_THREAD.lock() {
        if let Some(handle) = guard.take() {
            thread::spawn(move || {
                let _ = handle.join();
            });
        }
    }
}

pub fn start_hook_thread() {
    if IS_LISTENING.load(Ordering::SeqCst) {
        tracing::warn!("[Keyhook] Already listening, skipping");
        return;
    }

    if let Ok(mut guard) = PRESSED_MODIFIERS.lock() {
        guard.clear();
    }

    IS_LISTENING.store(true, Ordering::SeqCst);
    tracing::info!("[Keyhook] Starting grab thread...");
    start_raw_input_thread();

    let handle = thread::spawn(|| {
        tracing::info!("[Keyhook] Grab thread started, calling rdev::grab...");

        let callback = |event: Event| -> Option<Event> {
            if SHOULD_STOP.load(Ordering::SeqCst) {
                return Some(event);
            }

            match &event.event_type {
                EventType::KeyPress(key) | EventType::KeyRelease(key) => {
                    let (keycode, raw_code) = key_to_code(*key);
                    let is_press = matches!(event.event_type, EventType::KeyPress(_));
                    let event_type = if is_press { "down" } else { "up" };

                    tracing::debug!("[Keyhook] ⌨️ Key event: {} ({})", keycode, event_type);
                    update_modifier_state(keycode, is_press);

                    if let Ok(guard) = APP_HANDLE.lock() {
                        if let Some(app) = guard.as_ref() {
                            emit_key_event(
                                app,
                                crate::KeyEventPayload {
                                    keycode: keycode.to_string(),
                                    raw_code,
                                    event_type: event_type.to_string(),
                                },
                            );
                        }
                    }

                    if should_block_key(keycode) {
                        return None;
                    }
                    Some(event)
                }
                EventType::ButtonPress(button) | EventType::ButtonRelease(button) => {
                    let Some((keycode, raw_code)) = button_to_keycode(*button) else {
                        return Some(event);
                    };
                    let is_press = matches!(event.event_type, EventType::ButtonPress(_));
                    emit_button_event(keycode, raw_code, is_press);
                    if should_block_key(keycode) {
                        return None;
                    }
                    Some(event)
                }
                _ => Some(event),
            }
        };

        match grab(callback) {
            Ok(()) => tracing::info!("[Keyhook] Grab ended normally"),
            Err(e) => tracing::error!("[Keyhook] Grab error: {:?}", e),
        }

        IS_LISTENING.store(false, Ordering::SeqCst);
        tracing::info!("[Keyhook] Grab thread ended");
    });

    if let Ok(mut guard) = GRAB_THREAD.lock() {
        *guard = Some(handle);
    }
}

pub fn stop_hook_thread() {
    SHOULD_STOP.store(true, Ordering::SeqCst);
    stop_raw_input_thread();

    if let Ok(mut guard) = GRAB_THREAD.lock() {
        if let Some(handle) = guard.take() {
            thread::spawn(move || {
                let _ = handle.join();
            });
        }
    }

    if let Ok(mut guard) = APP_HANDLE.lock() {
        *guard = None;
    }
}
