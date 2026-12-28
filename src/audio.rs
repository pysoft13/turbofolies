// Moteur synthétisé et musique, via PulseAudio chargé à l'exécution (comme Astrofront)
use std::ffi::{c_char, c_int, c_void};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
pub const BEEP: u32 = 1;
pub const GO: u32 = 2;
pub const CRASH: u32 = 4;
static EVENTS: AtomicU32 = AtomicU32::new(0);
static ENGINE: AtomicU32 = AtomicU32::new(0);
static SKID: AtomicU32 = AtomicU32::new(0);
pub fn play(e: u32) { EVENTS.fetch_or(e, Relaxed); }
pub fn engine(hz: f32, skid: f32) { ENGINE.store(hz.to_bits(), Relaxed); SKID.store(skid.to_bits(), Relaxed); }
#[repr(C)] struct Spec { format: u32, rate: u32, channels: u8 }
#[repr(C)] struct Attr { maxlength: u32, tlength: u32, prebuf: u32, minreq: u32, fragsize: u32 }
type New = unsafe extern "C" fn(*const c_char, *const c_char, c_int, *const c_char, *const c_char, *const Spec, *const c_void, *const Attr, *mut c_int) -> *mut c_void;
type Write = unsafe extern "C" fn(*mut c_void, *const c_void, usize, *mut c_int) -> c_int;
extern "C" {
    fn dlopen(file: *const c_char, mode: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
}
pub fn start() {
    std::thread::spawn(|| unsafe {
        let lib = dlopen(b"libpulse-simple.so.0\0".as_ptr().cast(), 2);
        if lib.is_null() { eprintln!("grandprix audio: libpulse-simple absente"); return; }
        let (new, write) = (dlsym(lib, b"pa_simple_new\0".as_ptr().cast()), dlsym(lib, b"pa_simple_write\0".as_ptr().cast()));
        if new.is_null() || write.is_null() { return; }
        let new: New = std::mem::transmute(new);
        let write: Write = std::mem::transmute(write);
        let spec = Spec { format: 3, rate: 22050, channels: 1 };
        let attr = Attr { maxlength: u32::MAX, tlength: 3528, prebuf: u32::MAX, minreq: u32::MAX, fragsize: u32::MAX };
        let mut err = 0;
        let pa = new(std::ptr::null(), b"Grand Prix\0".as_ptr().cast(), 1, std::ptr::null(), b"jeu\0".as_ptr().cast(), &spec, std::ptr::null(), &attr, &mut err);
        if pa.is_null() { eprintln!("grandprix audio: erreur {err}"); return; }
        let music = include_bytes!("../assets/rock.raw");
        let (mut m, mut noise) = (0usize, 1u32);
        let (mut hz, mut ph, mut low, mut t) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
        let (mut beep, mut pitch, mut crash) = (0.0f32, 660.0f32, 0.0f32);
        loop {
            let ev = EVENTS.swap(0, Relaxed);
            if ev & (BEEP | GO) != 0 { beep = 1.0; pitch = if ev & GO != 0 { 1320.0 } else { 660.0 }; }
            if ev & CRASH != 0 && crash < 0.2 { crash = 1.0; }
            let (goal, skid) = (f32::from_bits(ENGINE.load(Relaxed)), f32::from_bits(SKID.load(Relaxed)));
            let mut buf = [0i16; 441];
            for out in &mut buf {
                noise ^= noise << 13; noise ^= noise >> 17; noise ^= noise << 5;
                let white = noise as f32 / u32::MAX as f32 * 2.0 - 1.0;
                low += (white - low) * 0.08;
                hz += (goal - hz) * 0.002;
                ph = (ph + hz / 44100.0).fract();
                let saw = |k: f32| (ph * k).fract() * 2.0 - 1.0;
                let mut v = if goal > 0.0 { (saw(1.0) * 0.5 + saw(2.0) + saw(3.0) * 0.4 + low).clamp(-1.2, 1.2) * 0.16 } else { 0.0 };
                v += (low * 0.8 + white * 0.12) * skid + low * 2.5 * crash;
                v += (t * pitch * std::f32::consts::TAU).sin() * beep.min(0.3);
                beep = (beep - 0.00013).max(0.0);
                crash *= 0.9995;
                t = (t + 1.0 / 22050.0).fract();
                v += i16::from_le_bytes([music[m], music[m + 1]]) as f32 / 32768.0 * if goal > 0.0 { 0.42 } else { 0.75 };
                m = (m + 2) % music.len();
                *out = (v.clamp(-1.0, 1.0) * 30000.0) as i16;
            }
            if write(pa, buf.as_ptr().cast(), 882, &mut err) < 0 { break; }
        }
    });
}
