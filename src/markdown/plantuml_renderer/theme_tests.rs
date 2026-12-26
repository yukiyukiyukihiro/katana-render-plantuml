use super::{PlantUmlThemeConfig, PlantUmlThemeOps};
use crate::markdown::color_preset::DiagramColorPreset;

#[test]
fn dark_preset_uses_official_dark_mode_without_skinparam() {
    let style =
        PlantUmlThemeOps::style(DiagramColorPreset::dark(), &PlantUmlThemeConfig::default());
    assert!(style.dark_mode());
    assert!(style.config_lines().is_empty());
}

#[test]
fn plantuml_theme_config_builds_official_theme_directive() -> Result<(), String> {
    let config = PlantUmlThemeConfig::from_value(
        &serde_json::json!({"plantumlTheme": "cyborg", "plantumlThemeFrom": "/path/to/themes", "plantumlThemeMode": "light"}),
    )?;
    let style = PlantUmlThemeOps::style(DiagramColorPreset::light(), &config);
    assert!(!style.dark_mode());
    assert_eq!(
        style.config_lines(),
        &[String::from("!theme cyborg from /path/to/themes")]
    );
    Ok(())
}

#[test]
fn theme_mode_overrides_preset_dark_mode() -> Result<(), String> {
    let config =
        PlantUmlThemeConfig::from_value(&serde_json::json!({"plantuml_theme_mode": "light"}))?;
    assert!(!PlantUmlThemeOps::style(DiagramColorPreset::dark(), &config).dark_mode());
    Ok(())
}

#[test]
fn plantuml_theme_config_rejects_injection_like_values() {
    let result = PlantUmlThemeConfig::from_value(
        &serde_json::json!({"plantumlTheme": "cyborg\nskinparam monochrome true"}),
    );
    assert!(result.is_err());
}

#[test]
fn plantuml_theme_config_rejects_invalid_theme_mode() {
    let result =
        PlantUmlThemeConfig::from_value(&serde_json::json!({"plantuml_theme_mode": "sepia"}));
    assert!(result.is_err());
}

#[test]
fn theme_config_covers_directive_and_validation_variants() -> Result<(), String> {
    let dark = PlantUmlThemeConfig::from_value(
        &serde_json::json!({"plantuml_theme": "cyborg", "plantuml_theme_mode": "dark"}),
    )?;
    let dark_style = PlantUmlThemeOps::style(DiagramColorPreset::light(), &dark);
    let missing_theme =
        PlantUmlThemeConfig::from_value(&serde_json::json!({"plantuml_theme_from": "local"}));
    let control = PlantUmlThemeConfig::from_value(
        &serde_json::json!({"plantuml_theme": "cyborg", "plantuml_theme_from": "bad\u{0000}"}),
    );
    assert!(dark_style.dark_mode());
    assert_eq!(dark_style.config_lines(), &[String::from("!theme cyborg")]);
    assert!(missing_theme.is_err());
    assert!(control.is_err());
    Ok(())
}
