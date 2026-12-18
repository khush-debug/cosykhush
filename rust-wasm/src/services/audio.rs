use crate::core::storage::{get_json, set_json, VolumePrefs, KEY_VOLUME};
use std::cell::RefCell;
use web_sys::{AudioContext, AudioContextState, BiquadFilterType, GainNode, OscillatorType};

thread_local! {
    static AUDIO_CTX: RefCell<Option<AudioContext>> = const { RefCell::new(None) };
    static MASTER_GAIN: RefCell<Option<GainNode>> = const { RefCell::new(None) };
    static PREFS: RefCell<VolumePrefs> = RefCell::new(load_prefs());
}

fn load_prefs() -> VolumePrefs {
    let p = get_json::<VolumePrefs>(KEY_VOLUME).unwrap_or_default();
    VolumePrefs {
        v: p.v.clamp(0.0, 1.0),
        m: p.m,
    }
}

fn gain_value(p: VolumePrefs) -> f32 {
    if p.m {
        0.0
    } else {
        (p.v * p.v * 0.9) as f32
    }
}

fn ensure_context() -> Option<(AudioContext, GainNode)> {
    let existing = AUDIO_CTX.with(|c| c.borrow().clone());
    let gain = MASTER_GAIN.with(|g| g.borrow().clone());
    if let (Some(ac), Some(mg)) = (existing, gain) {
        if ac.state() == AudioContextState::Suspended {
            let _ = ac.resume();
        }
        return Some((ac, mg));
    }
    let ac = AudioContext::new().ok()?;
    let comp = ac.create_dynamics_compressor().ok()?;
    comp.threshold().set_value(-14.0);
    comp.ratio().set_value(3.0);
    let mg = ac.create_gain().ok()?;
    let p = PREFS.with(|pr| *pr.borrow());
    mg.gain().set_value(gain_value(p));
    let _ = mg.connect_with_audio_node(&comp);
    let _ = comp.connect_with_audio_node(&ac.destination());
    AUDIO_CTX.with(|c| *c.borrow_mut() = Some(ac.clone()));
    MASTER_GAIN.with(|g| *g.borrow_mut() = Some(mg.clone()));
    Some((ac, mg))
}

pub fn get_prefs() -> VolumePrefs {
    PREFS.with(|p| *p.borrow())
}

pub fn set_volume(v: f64) {
    let clamped = v.clamp(0.0, 1.0);
    let updated = PREFS.with(|p| {
        let mut pr = p.borrow_mut();
        pr.v = clamped;
        *pr
    });
    set_json(KEY_VOLUME, &updated);
    if let (Some(ac), Some(mg)) = (
        AUDIO_CTX.with(|c| c.borrow().clone()),
        MASTER_GAIN.with(|g| g.borrow().clone()),
    ) {
        let _ = mg
            .gain()
            .set_target_at_time(gain_value(updated), ac.current_time(), 0.015);
    }
}

pub fn set_muted(m: bool) {
    let updated = PREFS.with(|p| {
        let mut pr = p.borrow_mut();
        pr.m = m;
        *pr
    });
    set_json(KEY_VOLUME, &updated);
    if let (Some(ac), Some(mg)) = (
        AUDIO_CTX.with(|c| c.borrow().clone()),
        MASTER_GAIN.with(|g| g.borrow().clone()),
    ) {
        let _ = mg
            .gain()
            .set_target_at_time(gain_value(updated), ac.current_time(), 0.015);
    }
}

fn tone(
    ac: &AudioContext,
    dest: &GainNode,
    kind: OscillatorType,
    f0: f32,
    f1: f32,
    t: f64,
    dur: f64,
    peak: f32,
    q: Option<f32>,
) {
    let (Ok(osc), Ok(g)) = (ac.create_oscillator(), ac.create_gain()) else {
        return;
    };
    osc.set_type(kind);
    osc.frequency().set_value_at_time(f0, t).ok();
    if (f1 - f0).abs() > 0.1 {
        let _ = osc
            .frequency()
            .exponential_ramp_to_value_at_time(f1, t + dur * 0.9);
    }
    let _ = g.gain().set_value_at_time(0.0001, t);
    let _ = g
        .gain()
        .exponential_ramp_to_value_at_time(peak.max(0.0002), t + 0.004);
    let _ = g
        .gain()
        .exponential_ramp_to_value_at_time(0.0001, t + 0.004 + dur);

    if let Some(freq) = q {
        if let Ok(filter) = ac.create_biquad_filter() {
            filter.set_type(BiquadFilterType::Lowpass);
            filter.frequency().set_value(freq);
            let _ = osc.connect_with_audio_node(&g);
            let _ = g.connect_with_audio_node(&filter);
            let _ = filter.connect_with_audio_node(dest);
        }
    } else {
        let _ = osc.connect_with_audio_node(&g);
        let _ = g.connect_with_audio_node(dest);
    }
    let _ = osc.start_with_when(t);
    let _ = osc.stop_with_when(t + dur + 0.06);
}

#[derive(Debug, Clone, Copy)]
pub enum UiSound {
    Click,
    Open,
    Close,
    Minimize,
    Restore,
    Error,
    Ding,
    Balloon,
    Startup,
    Shutdown,
    Beep,
}

pub fn play(sound: UiSound) {
    let p = get_prefs();
    if p.m || p.v <= 0.0 {
        return;
    }
    let Some((ac, dest)) = ensure_context() else {
        return;
    };
    let t = ac.current_time() + 0.01;
    match sound {
        UiSound::Click => {
            tone(
                &ac,
                &dest,
                OscillatorType::Sine,
                2100.0,
                1500.0,
                t,
                0.035,
                0.18,
                None,
            );
            tone(
                &ac,
                &dest,
                OscillatorType::Triangle,
                900.0,
                700.0,
                t,
                0.02,
                0.06,
                None,
            );
        }
        UiSound::Open => {
            tone(
                &ac,
                &dest,
                OscillatorType::Triangle,
                523.25,
                523.25,
                t,
                0.09,
                0.16,
                None,
            );
            tone(
                &ac,
                &dest,
                OscillatorType::Triangle,
                783.99,
                783.99,
                t + 0.06,
                0.16,
                0.14,
                None,
            );
            tone(
                &ac,
                &dest,
                OscillatorType::Sine,
                1567.98,
                1567.98,
                t + 0.06,
                0.12,
                0.03,
                None,
            );
        }
        UiSound::Close => {
            tone(
                &ac,
                &dest,
                OscillatorType::Triangle,
                659.25,
                659.25,
                t,
                0.07,
                0.13,
                None,
            );
            tone(
                &ac,
                &dest,
                OscillatorType::Triangle,
                440.0,
                392.0,
                t + 0.05,
                0.14,
                0.12,
                None,
            );
        }
        UiSound::Minimize => {
            tone(
                &ac,
                &dest,
                OscillatorType::Sine,
                920.0,
                320.0,
                t,
                0.14,
                0.08,
                None,
            );
        }
        UiSound::Restore => {
            tone(
                &ac,
                &dest,
                OscillatorType::Sine,
                320.0,
                920.0,
                t,
                0.14,
                0.08,
                None,
            );
        }
        UiSound::Error => {
            tone(
                &ac,
                &dest,
                OscillatorType::Square,
                220.0,
                220.0,
                t,
                0.16,
                0.09,
                Some(1400.0),
            );
            tone(
                &ac,
                &dest,
                OscillatorType::Square,
                164.8,
                164.8,
                t + 0.17,
                0.26,
                0.09,
                Some(1200.0),
            );
        }
        UiSound::Ding => {
            tone(
                &ac,
                &dest,
                OscillatorType::Sine,
                1318.5,
                1318.5,
                t,
                1.0,
                0.14,
                None,
            );
            tone(
                &ac,
                &dest,
                OscillatorType::Sine,
                2637.0,
                2637.0,
                t,
                0.5,
                0.05,
                None,
            );
        }
        UiSound::Balloon => {
            tone(
                &ac,
                &dest,
                OscillatorType::Sine,
                987.77,
                987.77,
                t,
                0.12,
                0.08,
                None,
            );
            tone(
                &ac,
                &dest,
                OscillatorType::Sine,
                1318.5,
                1318.5,
                t + 0.09,
                0.22,
                0.07,
                None,
            );
        }
        UiSound::Startup => {
            let notes = [622.25_f32, 783.99, 932.33, 1244.5, 1396.9, 1864.7];
            for (i, &f) in notes.iter().enumerate() {
                tone(
                    &ac,
                    &dest,
                    OscillatorType::Sine,
                    f,
                    f,
                    t + 0.2 + i as f64 * 0.15,
                    1.1,
                    0.06,
                    None,
                );
            }
            tone(
                &ac,
                &dest,
                OscillatorType::Sine,
                155.56,
                155.56,
                t,
                2.5,
                0.06,
                None,
            );
        }
        UiSound::Shutdown => {
            let notes = [1244.5_f32, 932.33, 783.99, 622.25];
            for (i, &f) in notes.iter().enumerate() {
                tone(
                    &ac,
                    &dest,
                    OscillatorType::Sine,
                    f,
                    f,
                    t + i as f64 * 0.16,
                    0.85,
                    0.06,
                    None,
                );
            }
        }
        UiSound::Beep => {
            tone(
                &ac,
                &dest,
                OscillatorType::Square,
                880.0,
                660.0,
                t,
                0.08,
                0.07,
                Some(1600.0),
            );
        }
    }
}
