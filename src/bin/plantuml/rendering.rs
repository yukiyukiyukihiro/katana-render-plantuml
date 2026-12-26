use super::*;

pub(super) fn run(action: DiagramAction) -> Result<(), String> {
    let DiagramAction::Render {
        input,
        output,
        runtime,
        theme,
        theme_from,
        theme_mode,
        cache_dir,
        source_options,
    } = action;
    validate_input_options(&source_options, DiagramKind::PlantUml)?;
    validate_runtime(runtime.as_ref(), cache_dir.as_ref())?;
    let source = read_source(input)?;
    let vendor_config = RenderInputFactory::vendor_config(
        DiagramKind::PlantUml,
        theme,
        theme_from,
        theme_mode,
        cache_dir.clone(),
    )?;
    let renderer = select_renderer(runtime, cache_dir);
    let rendered = render(&renderer, source, vendor_config)?;
    write_result(rendered, output)
}

fn read_source(input: PathBuf) -> Result<String, String> {
    let raw_source = fs::read_to_string(&input)
        .map_err(|error| format!("failed to read {}: {error}", input.display()))?;
    Ok(PlantUmlMarkdownOps::extract(raw_source))
}

fn select_renderer(runtime: Option<PathBuf>, cache_dir: Option<PathBuf>) -> PlantUmlRenderer {
    if let Some(path) = runtime {
        PlantUmlRenderer::with_runtime_path(path)
    } else if let Some(path) = cache_dir {
        PlantUmlRenderer::with_cache_dir(path)
    } else {
        PlantUmlRenderer::with_runtime_path(PlantUmlRendererOps::default_jar_path())
    }
}

fn render(
    renderer: &PlantUmlRenderer,
    source: String,
    vendor_config: serde_json::Value,
) -> Result<katana_render_plantuml::RenderOutput, String> {
    let input = RenderInput {
        kind: DiagramKind::PlantUml,
        source,
        config: RenderConfig { vendor_config },
        policy: RenderPolicy::default(),
        context: RenderContext::default(),
    };
    renderer.render(&input).map_err(|error| error.to_string())
}

fn write_result(
    rendered: katana_render_plantuml::RenderOutput,
    output: Option<PathBuf>,
) -> Result<(), String> {
    for warning in &rendered.diagnostics.warnings {
        eprintln!("{warning}");
    }
    match output {
        Some(path) => fs::write(&path, rendered.svg.as_bytes())
            .map_err(|error| format!("failed to write {}: {error}", path.display())),
        None => {
            print!("{}", rendered.svg);
            Ok(())
        }
    }
}

fn validate_runtime(runtime: Option<&PathBuf>, cache_dir: Option<&PathBuf>) -> Result<(), String> {
    RenderInputFactory::validate_runtime_options(DiagramKind::PlantUml, runtime, cache_dir)
}
