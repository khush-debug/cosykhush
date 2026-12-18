use crate::core::configuration::PlaylistData;
use std::cell::RefCell;
use web_sys::{
    AudioContext, AudioContextState, BiquadFilterType, GainNode, HtmlAudioElement, OverSampleType,
};

thread_local! {
    static RADIO_ON: RefCell<bool> = const { RefCell::new(false) };
    static RADIO_CTX: RefCell<Option<AudioContext>> = const { RefCell::new(None) };
    static RADIO_AUDIO: RefCell<Option<HtmlAudioElement>> = const { RefCell::new(None) };
    static RADIO_GAIN: RefCell<Option<GainNode>> = const { RefCell::new(None) };
    static RADIO_IDX: RefCell<usize> = const { RefCell::new(0) };
}

fn ensure_radio_chain() -> Option<(AudioContext, HtmlAudioElement, GainNode)> {
    let existing = (
        RADIO_CTX.with(|c| c.borrow().clone()),
        RADIO_AUDIO.with(|a| a.borrow().clone()),
        RADIO_GAIN.with(|g| g.borrow().clone()),
    );
    if let (Some(ac), Some(el), Some(gn)) = existing {
        if ac.state() == AudioContextState::Suspended {
            let _ = ac.resume();
        }
        return Some((ac, el, gn));
    }

    let ac = AudioContext::new().ok()?;
    let el = HtmlAudioElement::new().ok()?;
    el.set_cross_origin(Some("anonymous"));
    el.set_preload("auto");

    let src = ac.create_media_element_source(&el).ok()?;

    // Boxy old-radio EQ chain
    let hp = ac.create_biquad_filter().ok()?;
    hp.set_type(BiquadFilterType::Highpass);
    hp.frequency().set_value(380.0);
    hp.q().set_value(0.8);

    let lp = ac.create_biquad_filter().ok()?;
    lp.set_type(BiquadFilterType::Lowpass);
    lp.frequency().set_value(3100.0);
    lp.q().set_value(0.9);

    let mid = ac.create_biquad_filter().ok()?;
    mid.set_type(BiquadFilterType::Peaking);
    mid.frequency().set_value(1500.0);
    mid.q().set_value(1.1);
    mid.gain().set_value(7.0);

    // Subtle soft-clip saturation
    let drive = ac.create_wave_shaper().ok()?;
    let mut curve = vec![0.0_f32; 512];
    let denom = 2.4_f32.tanh();
    for (i, item) in curve.iter_mut().enumerate() {
        let x = (i as f32 / 255.5) - 1.0;
        *item = (2.4 * x).tanh() / denom;
    }
    let js_curve = js_sys::Float32Array::from(curve.as_slice());
    drive.set_curve_opt_f32_array(Some(&js_curve));
    drive.set_oversample(OverSampleType::N2x);

    // Tape wobble delay
    let wob = ac.create_delay_with_max_delay_time(0.05).ok()?;
    wob.delay_time().set_value(0.012);

    let comp = ac.create_dynamics_compressor().ok()?;
    comp.threshold().set_value(-24.0);
    comp.ratio().set_value(5.0);

    let master = ac.create_gain().ok()?;
    master.gain().set_value(0.85);

    // Fold to left channel only (matching boombox position on the left shelf)
    let left = ac.create_channel_merger_with_number_of_inputs(2).ok()?;

    let _ = src.connect_with_audio_node(&hp);
    let _ = hp.connect_with_audio_node(&lp);
    let _ = lp.connect_with_audio_node(&mid);
    let _ = mid.connect_with_audio_node(&drive);
    let _ = drive.connect_with_audio_node(&wob);
    let _ = wob.connect_with_audio_node(&comp);
    let _ = comp.connect_with_audio_node(&master);
    let _ = master.connect_with_audio_node_and_output_and_input(&left, 0, 0);
    let _ = left.connect_with_audio_node(&ac.destination());

    RADIO_CTX.with(|c| *c.borrow_mut() = Some(ac.clone()));
    RADIO_AUDIO.with(|a| *a.borrow_mut() = Some(el.clone()));
    RADIO_GAIN.with(|g| *g.borrow_mut() = Some(master.clone()));
    Some((ac, el, master))
}

pub fn stop() {
    RADIO_ON.with(|o| *o.borrow_mut() = false);
    if let Some(el) = RADIO_AUDIO.with(|a| a.borrow().clone()) {
        let _ = el.pause();
    }
}

pub fn toggle(on_status: impl Fn(String) + 'static) -> bool {
    let currently_on = RADIO_ON.with(|o| *o.borrow());
    if currently_on {
        stop();
        on_status("Radio off.".to_string());
        return false;
    }
    RADIO_ON.with(|o| *o.borrow_mut() = true);
    let Some((_ac, el, _gain)) = ensure_radio_chain() else {
        on_status("Audio unavailable in this browser.".to_string());
        return false;
    };
    on_status("Tuning the boombox…".to_string());

    wasm_bindgen_futures::spawn_local(async move {
        let res =
            crate::services::assets::fetch_json::<PlaylistData>("/api/spotify?previews=1").await;
        if !RADIO_ON.with(|o| *o.borrow()) {
            return;
        }
        if let Some(data) = res {
            let previews: Vec<_> = data
                .tracks
                .into_iter()
                .filter(|t| {
                    t.preview
                        .as_deref()
                        .map(|u| u.starts_with("https://"))
                        .unwrap_or(false)
                })
                .collect();
            if let Some(first) = previews.first() {
                if let Some(url) = &first.preview {
                    RADIO_IDX.with(|i| *i.borrow_mut() = 0);
                    el.set_src(url);
                    let _ = el.play();
                    on_status(format!("On the radio: {} · {}", first.title, first.artists));
                    return;
                }
            }
        }
        on_status("No preview signal right now — open My Music on the computer.".to_string());
        stop();
    });
    true
}
