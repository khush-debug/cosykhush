pub fn clamp_window_rect(x: f64, y: f64, w: f64, h: f64, vw: f64, vh: f64) -> (f64, f64, f64, f64) {
    let cw = w.min((vw - 12.0).max(260.0));
    let ch = h.min((vh - 42.0).max(160.0));
    let cx = x.clamp(-(cw - 80.0), (vw - 80.0).max(0.0));
    let cy = y.clamp(0.0, (vh - 60.0).max(0.0));
    (cx, cy, cw, ch)
}

pub fn viewport_size() -> (f64, f64) {
    let Some(win) = web_sys::window() else {
        return (1280.0, 800.0);
    };
    let vw = win
        .inner_width()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(1280.0);
    let vh = win
        .inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(800.0);
    (vw, vh)
}
