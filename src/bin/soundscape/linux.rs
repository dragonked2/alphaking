//! Device discovery and writes run on a worker, never in the render loop.
//! Pulse is preferred (also works with PipeWire's Pulse service); ALSA is a
//! fallback. If devices disappear, mute locally without crashing the game.
use super::{CUES, Cue};
use std::{
    ffi::{c_char, c_int, c_uint, c_void},
    ptr::{self, NonNull},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, SyncSender, TryRecvError},
    },
    thread,
    time::Duration,
};
const HZ: u32 = 44_100;
const FRAMES: usize = 882; // 20ms
type PulseNew = unsafe extern "C" fn(
    *const c_char,
    *const c_char,
    c_int,
    *const c_char,
    *const c_char,
    *const SampleSpec,
    *const c_void,
    *const BufferAttr,
    *mut c_int,
) -> *mut c_void;
type PulseWrite = unsafe extern "C" fn(*mut c_void, *const c_void, usize, *mut c_int) -> c_int;
type PulseFree = unsafe extern "C" fn(*mut c_void);
#[repr(C)]
struct SampleSpec {
    format: c_int,
    rate: u32,
    channels: u8,
}
#[repr(C)]
struct BufferAttr {
    max_len: u32,
    target: u32,
    pre_buffer: u32,
    min_request: u32,
    fragment: u32,
}

unsafe extern "C" {
    fn dlopen(file: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> c_int;
}

#[link(name = "asound")]
unsafe extern "C" {
    fn snd_pcm_open(
        dev: *mut *mut c_void,
        name: *const c_char,
        stream: c_int,
        mode: c_int,
    ) -> c_int;
    fn snd_pcm_set_params(
        dev: *mut c_void,
        format: c_int,
        access: c_int,
        channels: c_uint,
        rate: c_uint,
        soft_resample: c_int,
        latency: c_uint,
    ) -> c_int;
    fn snd_pcm_writei(
        dev: *mut c_void,
        frames: *const c_void,
        count: std::ffi::c_ulong,
    ) -> std::ffi::c_long;
    fn snd_pcm_recover(dev: *mut c_void, error: c_int, silent: c_int) -> c_int;
    fn snd_pcm_close(dev: *mut c_void) -> c_int;
}

struct Lib(NonNull<c_void>);
impl Drop for Lib {
    fn drop(&mut self) {
        unsafe {
            dlclose(self.0.as_ptr());
        }
    }
}
enum Device {
    Pulse {
        dev: NonNull<c_void>,
        write: PulseWrite,
        free: PulseFree,
        _lib: Lib,
    },
    Alsa(NonNull<c_void>),
}

impl Device {
    fn pulse() -> Option<Self> {
        // Fixed system SONAME and symbols. No user-supplied executable paths.
        unsafe {
            let lib = Lib(NonNull::new(dlopen(c"libpulse-simple.so.0".as_ptr(), 2))?);
            let sym = |name: &std::ffi::CStr| NonNull::new(dlsym(lib.0.as_ptr(), name.as_ptr()));
            let new: PulseNew = std::mem::transmute(sym(c"pa_simple_new")?.as_ptr());
            let write: PulseWrite = std::mem::transmute(sym(c"pa_simple_write")?.as_ptr());
            let free: PulseFree = std::mem::transmute(sym(c"pa_simple_free")?.as_ptr());
            // PA_SAMPLE_S16LE = 3, PA_STREAM_PLAYBACK = 1. Device format is
            // always explicit, and loop writes byte-encode accordingly.
            let format = SampleSpec {
                format: 3,
                rate: HZ,
                channels: 1,
            };
            let attr = BufferAttr {
                max_len: 11024,
                target: (FRAMES * 2 * 3) as u32,
                pre_buffer: 0,
                min_request: (FRAMES * 2) as u32,
                fragment: u32::MAX,
            };
            let dev = new(
                ptr::null(),
                c"Lantern Vale".as_ptr(),
                1,
                ptr::null(),
                c"Game effects".as_ptr(),
                &format,
                ptr::null(),
                &attr,
                ptr::null_mut(),
            );
            Some(Self::Pulse {
                dev: NonNull::new(dev)?,
                write,
                free,
                _lib: lib,
            })
        }
    }
    fn alsa() -> Option<Self> {
        unsafe {
            let mut dev = ptr::null_mut();
            // Playback (0); only the default device. Keep the sample worker
            // off the main thread even when an audio driver blocks recovering.
            if snd_pcm_open(&mut dev, c"default".as_ptr(), 0, 0) < 0 {
                return None;
            }
            let dev = NonNull::new(dev)?;
            let device = Self::Alsa(dev);
            // S16_LE=2, RW_INTERLEAVED=3.
            (snd_pcm_set_params(dev.as_ptr(), 2, 3, 1, HZ, 1, 60_000) >= 0).then_some(device)
        }
    }
    fn write(&self, bytes: &[u8; FRAMES * 2]) -> bool {
        unsafe {
            match self {
                Self::Pulse { dev, write, .. } => {
                    write(
                        dev.as_ptr(),
                        bytes.as_ptr().cast(),
                        bytes.len(),
                        ptr::null_mut(),
                    ) >= 0
                }
                Self::Alsa(dev) => {
                    let mut pos = 0;
                    let mut recovered = false;
                    while pos < FRAMES {
                        let n = snd_pcm_writei(
                            dev.as_ptr(),
                            bytes.as_ptr().add(pos * 2).cast(),
                            (FRAMES - pos) as _,
                        );
                        if n <= 0 {
                            if n == 0
                                || recovered
                                || snd_pcm_recover(dev.as_ptr(), n as c_int, 1) < 0
                            {
                                return false;
                            }
                            recovered = true;
                        } else {
                            pos += n as usize;
                        }
                    }
                    true
                }
            }
        }
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        unsafe {
            match self {
                Self::Pulse { dev, free, .. } => free(dev.as_ptr()),
                Self::Alsa(dev) => {
                    snd_pcm_close(dev.as_ptr());
                }
            }
        }
    }
}

pub(super) struct Output {
    sender: SyncSender<Cue>,
    mute: Arc<AtomicBool>,
}
impl Output {
    pub fn open() -> Option<Self> {
        let (sender, rx) = mpsc::sync_channel(24);
        let mute = Arc::new(AtomicBool::new(false));
        let state = mute.clone();
        thread::Builder::new()
            .name("vale-effects".into())
            .spawn(move || {
                let Some(device) = Device::pulse().or_else(Device::alsa) else {
                    return;
                };
                let mut playing: Vec<(Cue, usize)> = Vec::with_capacity(12);
                loop {
                    loop {
                        match rx.try_recv() {
                            Ok(cue) if playing.len() < 12 => playing.push((cue, 44)),
                            Ok(_) => (),
                            Err(TryRecvError::Empty) => break,
                            Err(TryRecvError::Disconnected) => return,
                        }
                    }
                    if state.load(Ordering::Relaxed) {
                        playing.clear();
                    }
                    let mut buf = [0u8; FRAMES * 2];
                    for out in buf.chunks_exact_mut(2) {
                        let mut mix: i32 = 0;
                        for (cue, offset) in &mut playing {
                            let data = CUES[*cue as usize];
                            if *offset + 1 < data.len() {
                                let pcm = i32::from(i16::from_le_bytes([
                                    data[*offset],
                                    data[*offset + 1],
                                ]));
                                mix += if *cue == Cue::Foot {
                                    pcm / 3
                                } else {
                                    (pcm * 3) / 5
                                };
                                *offset += 2;
                            }
                        }
                        out.copy_from_slice(
                            &(mix.clamp(i16::MIN as i32, i16::MAX as i32) as i16).to_le_bytes(),
                        );
                    }
                    playing.retain(|(cue, offset)| *offset < CUES[*cue as usize].len());
                    let start = std::time::Instant::now();
                    if !device.write(&buf) {
                        break;
                    }
                    // Some virtual ALSA devices never wait. Do not spin in them.
                    if let Some(rest) = Duration::from_millis(18).checked_sub(start.elapsed()) {
                        thread::sleep(rest);
                    }
                }
            })
            .ok()?;
        Some(Self { sender, mute })
    }
    pub fn play(&self, cue: Cue) {
        let _ = self.sender.try_send(cue);
    }
    pub fn set_muted(&self, value: bool) {
        self.mute.store(value, Ordering::Relaxed);
    }
}
