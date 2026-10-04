use crate::settings::Settings;
use crossbeam_queue::ArrayQueue;
use serde::Serialize;
use std::sync::{
    atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering},
    Mutex,
};

#[derive(Clone, Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Health {
    pub state: String,
    pub message: String,
}
impl Health {
    pub fn new(state: &str, message: impl Into<String>) -> Self {
        Self {
            state: state.into(),
            message: message.into(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KeyClass {
    Ordinary,
    Space,
    Enter,
    Backspace,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundEvent {
    pub preset: usize,
    pub sample: usize,
    pub generation: u64,
    pub preview: bool,
}
pub struct Runtime {
    pub enabled: AtomicBool,
    pub preset: AtomicUsize,
    pub volume: AtomicU32,
    pub generation: AtomicU64,
    pub queue: ArrayQueue<SoundEvent>,
    pub capture: Mutex<Health>,
    pub audio: Mutex<Health>,
    pub retry: AtomicU64,
    pub previewing: AtomicBool,
}
impl Runtime {
    pub fn new(settings: &Settings) -> Self {
        Self {
            enabled: AtomicBool::new(settings.enabled),
            preset: AtomicUsize::new(settings.preset.index()),
            volume: AtomicU32::new(settings.volume),
            generation: AtomicU64::new(0),
            queue: ArrayQueue::new(256),
            capture: Mutex::new(Health::new("starting", "Checking keyboard access…")),
            audio: Mutex::new(Health::new("starting", "Connecting to your audio output…")),
            retry: AtomicU64::new(0),
            previewing: AtomicBool::new(false),
        }
    }
    pub fn apply(&self, settings: &Settings) {
        let changed = self.enabled.load(Ordering::SeqCst) != settings.enabled
            || self.preset.load(Ordering::SeqCst) != settings.preset.index();
        self.enabled.store(settings.enabled, Ordering::SeqCst);
        self.preset.store(settings.preset.index(), Ordering::SeqCst);
        self.volume.store(settings.volume, Ordering::Relaxed);
        if changed {
            self.reset();
        }
    }
    pub fn reset(&self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
    }
    pub fn capture_status(&self, state: &str, message: impl Into<String>) {
        *self.capture.lock().unwrap_or_else(|e| e.into_inner()) = Health::new(state, message);
    }
    pub fn audio_status(&self, state: &str, message: impl Into<String>) {
        *self.audio.lock().unwrap_or_else(|e| e.into_inner()) = Health::new(state, message);
    }
    pub fn send(&self, event: SoundEvent) {
        let _ = self.queue.push(event);
    }
}
#[derive(Clone, Copy)]
struct Held {
    preset: usize,
    variant: usize,
}
// Physical codes only, never layout-dependent characters. No allocations in callbacks.
pub struct PressedKeys {
    held: [Option<Held>; 768],
    physical: [bool; 768],
    generation: u64,
    variation: u32,
}
impl PressedKeys {
    pub fn new() -> Self {
        Self {
            held: [None; 768],
            physical: [false; 768],
            generation: u64::MAX,
            variation: 0x6d2b79f5,
        }
    }
    pub fn clear(&mut self) {
        self.held.fill(None);
        self.physical.fill(false);
    }
    pub fn event(
        &mut self,
        runtime: &Runtime,
        code: usize,
        class: KeyClass,
        down: bool,
        repeat: bool,
    ) -> Option<SoundEvent> {
        let generation = runtime.generation.load(Ordering::SeqCst);
        if generation != self.generation {
            self.held.fill(None);
            self.generation = generation;
        }
        let slot = self.held.get_mut(code)?;
        if down {
            if repeat || self.physical[code] {
                self.physical[code] = true;
                return None;
            }
            self.physical[code] = true;
            if !runtime.enabled.load(Ordering::SeqCst) {
                return None;
            }
            self.variation ^= self.variation << 13;
            self.variation ^= self.variation >> 17;
            self.variation ^= self.variation << 5;
            let held = Held {
                preset: runtime.preset.load(Ordering::SeqCst),
                variant: (self.variation % 5) as usize,
            };
            *slot = Some(held);
            Some(SoundEvent {
                preset: held.preset,
                sample: sample_index(class, true, held.variant),
                generation,
                preview: false,
            })
        } else {
            self.physical[code] = false;
            let held = slot.take()?;
            Some(SoundEvent {
                preset: held.preset,
                sample: sample_index(class, false, held.variant),
                generation,
                preview: false,
            })
        }
    }
}
pub fn sample_index(class: KeyClass, down: bool, variation: usize) -> usize {
    match (class, down) {
        (KeyClass::Ordinary, true) => variation % 5,
        (KeyClass::Space, true) => 5,
        (KeyClass::Enter, true) => 6,
        (KeyClass::Backspace, true) => 7,
        (KeyClass::Ordinary, false) => 8,
        (KeyClass::Space, false) => 9,
        (KeyClass::Enter, false) => 10,
        (KeyClass::Backspace, false) => 11,
    }
}
impl Default for PressedKeys {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Preset;
    fn runtime() -> Runtime {
        Runtime::new(&Settings::default())
    }
    #[test]
    fn press_release_pair_and_repeats() {
        let r = runtime();
        let mut p = PressedKeys::new();
        assert!(p.event(&r, 30, KeyClass::Ordinary, false, false).is_none());
        assert!(p.event(&r, 30, KeyClass::Ordinary, true, false).is_some());
        assert!(p.event(&r, 30, KeyClass::Ordinary, true, false).is_none());
        assert!(p.event(&r, 30, KeyClass::Ordinary, true, true).is_none());
        assert_eq!(
            p.event(&r, 30, KeyClass::Ordinary, false, false)
                .unwrap()
                .sample,
            8
        );
        assert!(p.event(&r, 30, KeyClass::Ordinary, false, false).is_none());
    }
    #[test]
    fn simultaneous_keys_keep_independent_releases() {
        let r = runtime();
        let mut p = PressedKeys::new();
        for (code, class) in [
            (57, KeyClass::Space),
            (28, KeyClass::Enter),
            (14, KeyClass::Backspace),
        ] {
            assert!(p.event(&r, code, class, true, false).is_some());
        }
        assert_eq!(
            p.event(&r, 28, KeyClass::Enter, false, false)
                .unwrap()
                .sample,
            10
        );
        assert_eq!(
            p.event(&r, 57, KeyClass::Space, false, false)
                .unwrap()
                .sample,
            9
        );
        assert_eq!(
            p.event(&r, 14, KeyClass::Backspace, false, false)
                .unwrap()
                .sample,
            11
        );
    }
    #[test]
    fn mute_preset_and_interruption_drop_old_pairs() {
        let r = runtime();
        let mut p = PressedKeys::new();
        p.event(&r, 1, KeyClass::Ordinary, true, false);
        r.apply(&Settings {
            enabled: false,
            ..Settings::default()
        });
        assert!(p.event(&r, 1, KeyClass::Ordinary, false, false).is_none());
        assert!(p.event(&r, 2, KeyClass::Ordinary, true, false).is_none());
        p.event(&r, 2, KeyClass::Ordinary, false, false);
        r.apply(&Settings {
            preset: Preset::Deep,
            ..Settings::default()
        });
        assert_eq!(
            p.event(&r, 2, KeyClass::Ordinary, true, false)
                .unwrap()
                .preset,
            2
        );
        r.reset();
        assert!(p.event(&r, 2, KeyClass::Ordinary, false, false).is_none());
    }
    #[test]
    fn invalid_codes_and_explicit_repeat_do_not_sound() {
        let r = runtime();
        let mut p = PressedKeys::new();
        assert!(p.event(&r, 9999, KeyClass::Ordinary, true, false).is_none());
        assert!(p.event(&r, 1, KeyClass::Ordinary, true, true).is_none());
    }
    #[test]
    fn changing_settings_while_held_never_replays_a_repeat() {
        let r = runtime();
        let mut p = PressedKeys::new();
        p.event(&r, 30, KeyClass::Ordinary, true, false);
        r.apply(&Settings {
            enabled: false,
            ..Settings::default()
        });
        r.apply(&Settings::default());
        assert!(p.event(&r, 30, KeyClass::Ordinary, true, false).is_none());
        assert!(p.event(&r, 30, KeyClass::Ordinary, false, false).is_none());
        assert!(p.event(&r, 30, KeyClass::Ordinary, true, false).is_some());
        r.apply(&Settings {
            preset: Preset::Deep,
            ..Settings::default()
        });
        assert!(p.event(&r, 30, KeyClass::Ordinary, true, false).is_none());
    }
    #[test]
    fn ordinary_samples_vary() {
        let r = runtime();
        let mut p = PressedKeys::new();
        let mut seen = [false; 5];
        for _ in 0..64 {
            seen[p
                .event(&r, 1, KeyClass::Ordinary, true, false)
                .unwrap()
                .sample] = true;
            p.event(&r, 1, KeyClass::Ordinary, false, false);
        }
        assert!(seen.iter().all(|x| *x));
    }
}
