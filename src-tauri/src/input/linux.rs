use crate::core::{KeyClass, PressedKeys, Runtime};
use evdev::{raw_stream::RawDevice, EventType, KeyCode};
use std::{
    collections::HashMap,
    os::fd::AsRawFd,
    path::PathBuf,
    sync::{atomic::Ordering, Arc},
    thread,
    time::{Duration, Instant},
};
struct Keyboard {
    device: RawDevice,
    pressed: PressedKeys,
    dropped: bool,
}
fn class(code: usize) -> KeyClass {
    match code {
        57 => KeyClass::Space,
        28 | 96 => KeyClass::Enter,
        14 => KeyClass::Backspace,
        _ => KeyClass::Ordinary,
    }
}
pub fn run(runtime: Arc<Runtime>) {
    let mut keyboards: HashMap<PathBuf, Keyboard> = HashMap::new();
    let mut last_scan = Instant::now() - Duration::from_secs(3);
    let mut retry = runtime.retry.load(Ordering::Relaxed);
    loop {
        let next_retry = runtime.retry.load(Ordering::Relaxed);
        if next_retry != retry {
            keyboards.clear();
            runtime.reset();
            retry = next_retry;
            last_scan = Instant::now() - Duration::from_secs(3);
        }
        if last_scan.elapsed() >= Duration::from_secs(2) {
            let paths: Vec<PathBuf> = std::fs::read_dir("/dev/input")
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
                .filter(|e| e.file_name().to_string_lossy().starts_with("event"))
                .map(|e| e.path())
                .collect();
            let mut denied = false;
            keyboards.retain(|path, _| paths.contains(path));
            for path in paths {
                if keyboards.contains_key(&path) {
                    continue;
                }
                match RawDevice::open(&path) {
                    Ok(device)
                        if device.supported_keys().is_some_and(|keys| {
                            keys.contains(KeyCode::KEY_A) && keys.contains(KeyCode::KEY_ENTER)
                        }) =>
                    {
                        let fd = device.as_raw_fd();
                        let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
                        if flags < 0
                            || unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) }
                                < 0
                        {
                            continue;
                        }
                        // Passive reads only: deliberately never call Device::grab().
                        keyboards.insert(
                            path,
                            Keyboard {
                                device,
                                pressed: PressedKeys::new(),
                                dropped: false,
                            },
                        );
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => denied = true,
                    _ => {}
                }
            }
            if keyboards.is_empty() {
                if denied {
                    runtime.capture_status("permission","CKCS needs read access to keyboard devices in /dev/input. See Linux setup below, then retry. Works on X11 and Wayland; never run CKCS as root.");
                } else {
                    runtime.capture_status("waiting","No readable keyboard connected. Connect a keyboard or check /dev/input access.");
                }
            } else if denied {
                runtime.capture_status("ready","Listening on accessible keyboards (X11 / Wayland). Some input devices are unreadable; check setup if a keyboard is silent.");
            } else {
                runtime.capture_status("ready", "Listening across your apps on X11 / Wayland.");
            }
            last_scan = Instant::now();
        }
        let mut disconnected = false;
        keyboards.retain(|_, keyboard| match keyboard.device.fetch_events() {
            Ok(events) => {
                for event in events {
                    if event.event_type() == EventType::SYNCHRONIZATION && event.code() == 3 {
                        keyboard.pressed.clear();
                        keyboard.dropped = true;
                        runtime.reset();
                        continue;
                    }
                    if keyboard.dropped {
                        if event.event_type() == EventType::SYNCHRONIZATION && event.code() == 0 {
                            keyboard.dropped = false;
                        }
                        continue;
                    }
                    if event.event_type() != EventType::KEY
                        || event.value() == 2
                        || event.code() >= 256
                    {
                        continue;
                    }
                    if let Some(sound) = keyboard.pressed.event(
                        &runtime,
                        event.code() as usize,
                        class(event.code() as usize),
                        event.value() == 1,
                        false,
                    ) {
                        runtime.send(sound);
                    }
                }
                true
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => true,
            Err(_) => {
                disconnected = true;
                false
            }
        });
        if disconnected {
            runtime.reset();
            last_scan = Instant::now() - Duration::from_secs(3);
        }
        thread::sleep(Duration::from_millis(3));
    }
}
