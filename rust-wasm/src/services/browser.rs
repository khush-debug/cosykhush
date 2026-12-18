use wasm_bindgen::JsCast;

pub fn open_url(url: &str, new_tab: bool) {
    if let Some(win) = web_sys::window() {
        if new_tab {
            let _ = win.open_with_url_and_target(url, "_blank");
        } else {
            let _ = win.location().set_href(url);
        }
    }
}

pub fn trigger_download(href: &str, filename: &str) {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let Ok(el) = doc.create_element("a") else {
        return;
    };
    let _ = el.set_attribute("href", href);
    let _ = el.set_attribute("download", filename);
    let _ = el.set_attribute("target", "_blank");
    let _ = el.set_attribute("rel", "noopener");
    if let Some(body) = doc.body() {
        let _ = body.append_child(&el);
        if let Ok(html_el) = el.clone().dyn_into::<web_sys::HtmlElement>() {
            html_el.click();
        }
        let _ = body.remove_child(&el);
    }
}

pub fn download_text(filename: &str, content: &str) {
    let encoded = js_sys::encode_uri_component(content)
        .as_string()
        .unwrap_or_default();
    let href = format!("data:text/plain;charset=utf-8,{encoded}");
    trigger_download(&href, filename);
}

pub fn set_document_title(title: &str) {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        doc.set_title(title);
    }
}

pub fn push_path(path: &str) {
    if let Some(win) = web_sys::window() {
        if let Ok(hist) = win.history() {
            let _ = hist.push_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(path));
        }
    }
}
