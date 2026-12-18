use crate::core::state::{AppId, Route};

pub fn current_route() -> Route {
    let Some(win) = web_sys::window() else {
        return Route::Room { slug: None };
    };
    let loc = win.location();
    let path = loc.pathname().unwrap_or_default();
    let search = loc.search().unwrap_or_default();

    let params = web_sys::UrlSearchParams::new_with_str(&search).ok();
    let open = params
        .as_ref()
        .and_then(|p| p.get("open"))
        .and_then(|s| parse_open_target(&s));
    let skip_boot = params
        .as_ref()
        .map(|p| p.has("desktop") || p.has("open") || p.has("room"))
        .unwrap_or(false);

    if let Some(rest) = path.strip_prefix("/hi/") {
        let slug = rest.trim_matches('/').to_lowercase();
        if !slug.is_empty() {
            return Route::Room { slug: Some(slug) };
        }
    }

    if path == "/desktop" || path == "/desktop.html" {
        return Route::Desktop { open, skip_boot };
    }

    Route::Room {
        slug: params.as_ref().and_then(|p| p.get("for")),
    }
}

pub fn parse_open_target(raw: &str) -> Option<(AppId, Option<String>)> {
    let trimmed = raw.trim();
    if let Some(pid) = trimmed.strip_prefix("project:") {
        return Some((AppId::Browser, Some(pid.to_string())));
    }
    AppId::from_str_id(&trimmed.to_lowercase()).map(|id| (id, None))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_project_deep_link() {
        let res = parse_open_target("project:supreme-infosys");
        assert_eq!(
            res,
            Some((AppId::Browser, Some("supreme-infosys".to_string())))
        );
    }

    #[test]
    fn parses_standard_app_deep_link() {
        assert_eq!(parse_open_target("resume"), Some((AppId::Resume, None)));
        assert_eq!(parse_open_target("snake"), Some((AppId::Snake, None)));
        assert_eq!(parse_open_target("unknown_xyz"), None);
    }
}
