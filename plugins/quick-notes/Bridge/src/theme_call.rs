//! `{"op": "theme", "config": path, "glass": bool, "defaults": bool}`: the colours, font and language Cast is set to.

use std::path::Path;

use cast_config::{Language, ThemePalette, default_settings_path, load_settings};
use serde_json::{Value, json};

use crate::Answer;

pub fn theme(request: &Value) -> Answer {
    let path = match request["config"].as_str() {
        Some(path) => Path::new(path).to_owned(),
        None => default_settings_path().ok_or("no settings folder")?,
    };
    let settings = match request["defaults"] == true {
        true => Default::default(),
        false => load_settings(&path).map_err(|error| error.to_string())?,
    };
    let palette = ThemePalette::resolve(&settings, request["glass"] == true);
    Ok(json!({
        "path": path,
        "vietnamese": settings.language == Language::Vi,
        "dark": palette.is_dark,
        "panel": palette.panel_bg,
        "border": palette.panel_border,
        "text": palette.text_primary,
        "muted": palette.text_muted,
        "selected": palette.row_selected_bg,
        "accent": palette.accent,
        "badge": palette.badge_bg,
        "danger": palette.danger,
        "glassTint": palette.glass_tint,
        "font": palette.font_family,
        "fontSize": palette.font_size,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_file_is_the_default_theme_and_a_broken_one_an_error() {
        let theme = theme(&json!({ "config": "/nonexistent/config.toml", "glass": true })).unwrap();
        assert_eq!((&theme["fontSize"], &theme["dark"]), (&json!(14.0), &json!(true)));
        let path = std::env::temp_dir().join(format!("cast-notes-theme-{}.toml", std::process::id()));
        std::fs::write(&path, "theme = [").unwrap();
        assert!(super::theme(&json!({ "config": path })).is_err());
        assert!(super::theme(&json!({ "config": path, "defaults": true })).is_ok());
        std::fs::remove_file(path).unwrap();
    }
}
