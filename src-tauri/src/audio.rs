use crate::core::{sample_index, KeyClass, Runtime, SoundEvent};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::{
    io::Cursor,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
const SOURCE_RATE: f64 = 48000.0;
const MAX_VOICES: usize = 64;
type Bank = [[Vec<f32>; 12]; crate::settings::PRESET_COUNT];
macro_rules! samples {
    ($preset:literal) => {
        [
            include_bytes!(concat!(
                "../assets/sounds/",
                $preset,
                "/press/GENERIC_R0.wav"
            ))
            .as_slice(),
            include_bytes!(concat!(
                "../assets/sounds/",
                $preset,
                "/press/GENERIC_R1.wav"
            ))
            .as_slice(),
            include_bytes!(concat!(
                "../assets/sounds/",
                $preset,
                "/press/GENERIC_R2.wav"
            ))
            .as_slice(),
            include_bytes!(concat!(
                "../assets/sounds/",
                $preset,
                "/press/GENERIC_R3.wav"
            ))
            .as_slice(),
            include_bytes!(concat!(
                "../assets/sounds/",
                $preset,
                "/press/GENERIC_R4.wav"
            ))
            .as_slice(),
            include_bytes!(concat!("../assets/sounds/", $preset, "/press/SPACE.wav")).as_slice(),
            include_bytes!(concat!("../assets/sounds/", $preset, "/press/ENTER.wav")).as_slice(),
            include_bytes!(concat!(
                "../assets/sounds/",
                $preset,
                "/press/BACKSPACE.wav"
            ))
            .as_slice(),
            include_bytes!(concat!(
                "../assets/sounds/",
                $preset,
                "/release/GENERIC.wav"
            ))
            .as_slice(),
            include_bytes!(concat!("../assets/sounds/", $preset, "/release/SPACE.wav")).as_slice(),
            include_bytes!(concat!("../assets/sounds/", $preset, "/release/ENTER.wav")).as_slice(),
            include_bytes!(concat!(
                "../assets/sounds/",
                $preset,
                "/release/BACKSPACE.wav"
            ))
            .as_slice(),
        ]
    };
}
fn load_bank() -> Result<Bank, String> {
    let bytes = [
        samples!("clicky"),
        samples!("tactile"),
        samples!("deep"),
        samples!("cream"),
        samples!("topre"),
        samples!("buckling"),
        samples!("alpaca"),
        samples!("bluealps"),
        samples!("redink"),
        samples!("mxblack"),
        samples!("mxbrown"),
        samples!("turquoise"),
        samples!("mxblue"),
    ];
    let mut bank: Bank = std::array::from_fn(|_| std::array::from_fn(|_| Vec::new()));
    for (p, preset) in bytes.iter().enumerate() {
        for (i, bytes) in preset.iter().enumerate() {
            let mut wav = hound::WavReader::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
            let spec = wav.spec();
            if spec.channels != 1 || spec.sample_rate != 48000 || spec.bits_per_sample != 16 {
                return Err("Unexpected bundled audio format".into());
            }
            bank[p][i] = wav
                .samples::<i16>()
                .map(|v| v.map(|v| v as f32 / 32768.0))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;
            if bank[p][i].is_empty() {
                return Err("Empty bundled recording".into());
            }
        }
    }
    Ok(bank)
}
#[derive(Clone, Copy)]
struct Voice {
    event: SoundEvent,
    position: f64,
}
struct Mixer {
    bank: Arc<Bank>,
    runtime: Arc<Runtime>,
    voices: [Option<Voice>; MAX_VOICES],
    next: usize,
    step: f64,
    generation: u64,
}
impl Mixer {
    fn new(bank: Arc<Bank>, runtime: Arc<Runtime>, rate: u32) -> Self {
        Self {
            bank,
            runtime,
            voices: [None; MAX_VOICES],
            next: 0,
            step: SOURCE_RATE / rate as f64,
            generation: 0,
        }
    }
    fn prepare(&mut self) {
        let generation = self.runtime.generation.load(Ordering::SeqCst);
        if generation != self.generation {
            for voice in &mut self.voices {
                if voice.is_some_and(|v| !v.event.preview) {
                    *voice = None;
                }
            }
            self.generation = generation;
        }
        // Bound work per callback even if producers keep sending events.
        for _ in 0..256 {
            let Some(event) = self.runtime.queue.pop() else {
                break;
            };
            if !event.preview
                && (event.generation != generation || !self.runtime.enabled.load(Ordering::SeqCst))
            {
                continue;
            }
            let slot = self
                .voices
                .iter()
                .position(Option::is_none)
                .unwrap_or(self.next);
            self.voices[slot] = Some(Voice {
                event,
                position: 0.0,
            });
            self.next = (slot + 1) % MAX_VOICES;
        }
    }
    fn next_sample(&mut self, volume: f32) -> f32 {
        let mut mixed = 0.0;
        for slot in &mut self.voices {
            if let Some(voice) = slot {
                let samples = &self.bank[voice.event.preset][voice.event.sample];
                let index = voice.position as usize;
                if index >= samples.len() {
                    *slot = None;
                    continue;
                }
                let fraction = (voice.position - index as f64) as f32;
                let value = samples[index]
                    + (samples.get(index + 1).copied().unwrap_or(0.0) - samples[index]) * fraction;
                mixed += value * if voice.event.sample >= 8 { 0.55 } else { 1.0 };
                voice.position += self.step;
            }
        }
        (mixed * volume).clamp(-1.0, 1.0)
    }
    fn fill<T>(&mut self, output: &mut [T], channels: usize)
    where
        T: cpal::Sample + cpal::FromSample<f32>,
    {
        self.prepare();
        let volume = self.runtime.volume.load(Ordering::Relaxed) as f32 / 100.0;
        for frame in output.chunks_mut(channels) {
            let sample = T::from_sample(self.next_sample(volume));
            frame.fill(sample);
        }
    }
}
fn stream(
    device: &cpal::Device,
    bank: Arc<Bank>,
    runtime: Arc<Runtime>,
    failed: Arc<AtomicBool>,
) -> Result<cpal::Stream, String> {
    let supported = device.default_output_config().map_err(|e| e.to_string())?;
    let mut config = supported.config();
    let channels = config.channels as usize;
    if let cpal::SupportedBufferSize::Range { min, max } = supported.buffer_size() {
        if *min <= 256 && *max >= 256 {
            config.buffer_size = cpal::BufferSize::Fixed(256);
        }
    }
    let build = |config: &cpal::StreamConfig| {
        let mut mixer = Mixer::new(bank.clone(), runtime.clone(), config.sample_rate.0);
        let failed = failed.clone();
        let error = move |_error: cpal::StreamError| {
            failed.store(true, Ordering::Relaxed);
        };
        match supported.sample_format() {
            cpal::SampleFormat::F32 => device.build_output_stream(
                config,
                move |data: &mut [f32], _| mixer.fill(data, channels),
                error,
                None,
            ),
            cpal::SampleFormat::I16 => device.build_output_stream(
                config,
                move |data: &mut [i16], _| mixer.fill(data, channels),
                error,
                None,
            ),
            cpal::SampleFormat::U16 => device.build_output_stream(
                config,
                move |data: &mut [u16], _| mixer.fill(data, channels),
                error,
                None,
            ),
            _ => return Err("The output device uses an unsupported sample format.".to_string()),
        }
        .map_err(|e| e.to_string())
    };
    let result = build(&config);
    if result.is_err() && config.buffer_size != cpal::BufferSize::Default {
        // Some drivers reject a fixed buffer despite advertising a valid range.
        config.buffer_size = cpal::BufferSize::Default;
        failed.store(false, Ordering::Relaxed);
        build(&config)
    } else {
        result
    }
}

pub fn start(runtime: Arc<Runtime>) {
    thread::Builder::new().name("keyboard-audio".into()).spawn(move|| {
        let bank=match load_bank() {Ok(bank)=>Arc::new(bank),Err(e)=>{runtime.audio_status("unavailable",format!("Could not load recorded sounds: {e}"));return;}};
        let host=cpal::default_host();
        loop {
            let Some(device)=host.default_output_device() else {runtime.audio_status("unavailable","No audio output available. Connect speakers or headphones; CKCS will retry.");thread::sleep(Duration::from_secs(2));continue;};
            let name=device.name().unwrap_or_else(|_|"Default output".into());
            let device_config=device.default_output_config().ok().map(|c|c.config());
            let failed=Arc::new(AtomicBool::new(false));
            while runtime.queue.pop().is_some() {}
            let output=match stream(&device,bank.clone(),runtime.clone(),failed.clone()) {
                Ok(stream)=>stream,Err(e)=>{runtime.audio_status("unavailable",format!("Audio output could not start: {e}. CKCS will retry."));thread::sleep(Duration::from_secs(2));continue;}
            };
            if let Err(e)=output.play() {runtime.audio_status("unavailable",format!("Could not play audio: {e}"));thread::sleep(Duration::from_secs(2));continue;}
            runtime.audio_status("ready",format!("Playing through {name}"));
            let retry=runtime.retry.load(Ordering::Relaxed);let mut check=Instant::now();
            loop {
                thread::sleep(Duration::from_millis(100));
                if failed.load(Ordering::Relaxed) || runtime.retry.load(Ordering::Relaxed)!=retry {break;}
                if check.elapsed()>=Duration::from_secs(1) {
                    let next=host.default_output_device();
                    if next.as_ref().and_then(|d|d.name().ok()).as_deref()!=Some(&name) || next.and_then(|d|d.default_output_config().ok()).map(|c|c.config())!=device_config {break;}
                    check=Instant::now();
                }
            }
            runtime.audio_status("starting","Reconnecting to your audio output…");drop(output);
        }
    }).expect("Could not start audio worker");
}
pub fn preview(runtime: Arc<Runtime>) -> Result<(), String> {
    if runtime
        .audio
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .state
        != "ready"
    {
        return Err("Audio is not ready. Connect an output device and retry.".into());
    }
    if runtime.previewing.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    thread::spawn(move || {
        let preset = runtime.preset.load(Ordering::SeqCst);
        for (i, class) in [
            KeyClass::Ordinary,
            KeyClass::Ordinary,
            KeyClass::Space,
            KeyClass::Ordinary,
            KeyClass::Backspace,
            KeyClass::Enter,
        ]
        .into_iter()
        .enumerate()
        {
            for down in [true, false] {
                runtime.send(SoundEvent {
                    preset,
                    sample: sample_index(class, down, i),
                    generation: 0,
                    preview: true,
                });
                thread::sleep(Duration::from_millis(if down { 55 } else { 80 }));
            }
        }
        runtime.previewing.store(false, Ordering::SeqCst);
    });
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;
    #[test]
    fn all_recordings_decode_and_are_distinct() {
        let bank = load_bank().unwrap();
        for (index, preset) in bank.iter().enumerate() {
            for sample in preset {
                assert!(sample.len() > 48);
                assert!(sample.iter().any(|v| v.abs() > 0.002));
            }
            if index == crate::settings::Preset::MxBlue.index() {
                for special in 5..8 {
                    assert_eq!(preset[0], preset[special]);
                    assert_eq!(preset[8], preset[special + 4]);
                }
                assert_ne!(preset[0], preset[8]);
            } else {
                assert_ne!(preset[0], preset[5]);
                assert_ne!(preset[5], preset[6]);
                assert_ne!(preset[6], preset[7]);
            }
        }
        for a in 0..bank.len() {
            for b in a + 1..bank.len() {
                assert_ne!(bank[a][0], bank[b][0]);
            }
        }
    }
    fn event(sample: usize) -> SoundEvent {
        SoundEvent {
            preset: 0,
            sample,
            generation: 0,
            preview: false,
        }
    }
    #[test]
    fn overlap_volume_and_mute() {
        let bank: Bank = std::array::from_fn(|_| std::array::from_fn(|_| vec![0.25; 100]));
        let runtime = Arc::new(Runtime::new(&Settings::default()));
        let mut mixer = Mixer::new(Arc::new(bank), runtime.clone(), 48000);
        runtime.send(event(0));
        runtime.send(event(1));
        mixer.prepare();
        assert_eq!(mixer.next_sample(1.0), 0.5);
        assert_eq!(mixer.next_sample(0.0), 0.0);
        runtime.apply(&Settings {
            enabled: false,
            ..Settings::default()
        });
        mixer.prepare();
        assert_eq!(mixer.next_sample(1.0), 0.0);
    }
    #[test]
    fn quieter_release_preview_and_rate_conversion() {
        let bank: Bank = std::array::from_fn(|_| std::array::from_fn(|_| vec![0.5; 100]));
        let runtime = Arc::new(Runtime::new(&Settings {
            enabled: false,
            ..Settings::default()
        }));
        let mut mixer = Mixer::new(Arc::new(bank), runtime.clone(), 24000);
        runtime.send(SoundEvent {
            sample: 8,
            preview: true,
            ..event(0)
        });
        mixer.prepare();
        assert_eq!(mixer.next_sample(1.0), 0.275);
        for _ in 0..50 {
            mixer.next_sample(1.0);
        }
        assert_eq!(mixer.next_sample(1.0), 0.0);
    }
    #[test]
    fn stale_events_and_bounded_polyphony() {
        let bank: Bank = std::array::from_fn(|_| std::array::from_fn(|_| vec![0.5; 100]));
        let runtime = Arc::new(Runtime::new(&Settings::default()));
        let mut mixer = Mixer::new(Arc::new(bank), runtime.clone(), 48000);
        runtime.reset();
        runtime.send(event(0));
        mixer.prepare();
        assert_eq!(mixer.next_sample(1.0), 0.0);
        for _ in 0..128 {
            runtime.send(SoundEvent {
                generation: 1,
                ..event(0)
            });
        }
        mixer.prepare();
        assert_eq!(mixer.voices.iter().flatten().count(), 64);
        assert_eq!(mixer.next_sample(1.0), 1.0);
    }
}
