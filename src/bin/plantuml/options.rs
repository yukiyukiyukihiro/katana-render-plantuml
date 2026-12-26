use super::*;

pub(super) fn validate_input_options(
    options: &DiagramSourceOptions,
    kind: DiagramKind,
) -> Result<(), String> {
    if kind != DiagramKind::Mermaid
        && (options.input_format != DiagramInputFormat::Auto
            || options.render_attestation.is_some()
            || options.attempt_token.is_some())
    {
        return Err("--input-format and render attestation are supported only for mermaid".into());
    }
    if options.render_attestation.is_none() && options.attempt_token.is_some() {
        return Err("--attempt-token requires --render-attestation".into());
    }
    Ok(())
}

pub(super) struct RenderInputFactory;

impl RenderInputFactory {
    pub(super) fn validate_runtime_options(
        kind: DiagramKind,
        runtime: Option<&PathBuf>,
        cache_dir: Option<&PathBuf>,
    ) -> Result<(), String> {
        if kind == DiagramKind::PlantUml && runtime.is_some() && cache_dir.is_some() {
            return Err("--runtime and --cache-dir cannot be used together for plantuml".into());
        }
        Ok(())
    }

    pub(super) fn vendor_config(
        kind: DiagramKind,
        theme: Option<String>,
        theme_from: Option<String>,
        theme_mode: Option<ThemeModeArg>,
        cache_dir: Option<PathBuf>,
    ) -> Result<serde_json::Value, String> {
        if Self::has_no_vendor_config(&theme, &theme_from, &theme_mode, &cache_dir) {
            return Ok(serde_json::Value::Null);
        }
        Self::ensure_plantuml_vendor_config(kind)?;
        Ok(Self::plantuml_vendor_config(
            theme, theme_from, theme_mode, cache_dir,
        ))
    }

    fn has_no_vendor_config(
        theme: &Option<String>,
        theme_from: &Option<String>,
        theme_mode: &Option<ThemeModeArg>,
        cache_dir: &Option<PathBuf>,
    ) -> bool {
        theme.is_none() && theme_from.is_none() && theme_mode.is_none() && cache_dir.is_none()
    }

    fn ensure_plantuml_vendor_config(kind: DiagramKind) -> Result<(), String> {
        if kind == DiagramKind::PlantUml {
            return Ok(());
        }
        Err("--theme, --theme-from, --theme-mode, and --cache-dir are currently supported only for plantuml".into())
    }

    fn plantuml_vendor_config(
        theme: Option<String>,
        theme_from: Option<String>,
        theme_mode: Option<ThemeModeArg>,
        cache_dir: Option<PathBuf>,
    ) -> serde_json::Value {
        serde_json::json!({
            "plantuml_theme": Self::string_or_empty(theme),
            "plantuml_theme_from": Self::string_or_empty(theme_from),
            "plantuml_theme_mode": theme_mode.map_or("", ThemeModeArg::as_str),
            "plantuml_cache_dir": cache_dir
                .map_or_else(String::new, |it| it.display().to_string()),
        })
    }

    fn string_or_empty(value: Option<String>) -> String {
        value.into_iter().collect()
    }
}
