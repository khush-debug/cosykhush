use serde::de::DeserializeOwned;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{RequestInit, Response};

pub async fn fetch_json<T: DeserializeOwned>(url: &str) -> Option<T> {
    let win = web_sys::window()?;
    let resp_val = JsFuture::from(win.fetch_with_str(url)).await.ok()?;
    let resp: Response = resp_val.dyn_into().ok()?;
    if !resp.ok() {
        return None;
    }
    let text = JsFuture::from(resp.text().ok()?).await.ok()?.as_string()?;
    serde_json::from_str(&text).ok()
}

pub async fn post_json(url: &str, body_json: &str) -> Option<(u16, String)> {
    let win = web_sys::window()?;
    let opts = RequestInit::new();
    opts.set_method("POST");
    opts.set_body(&wasm_bindgen::JsValue::from_str(body_json));
    let headers = web_sys::Headers::new().ok()?;
    let _ = headers.set("Content-Type", "application/json");
    opts.set_headers(&headers);

    let resp_val = JsFuture::from(win.fetch_with_str_and_init(url, &opts))
        .await
        .ok()?;
    let resp: Response = resp_val.dyn_into().ok()?;
    let status = resp.status();
    let text = JsFuture::from(resp.text().ok()?)
        .await
        .ok()?
        .as_string()
        .unwrap_or_default();
    Some((status, text))
}
