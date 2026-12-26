#[path = "../src/markdown/plantuml_renderer/test_env_override.rs"]
mod test_env_override;
use test_env_override::EnvOverride;

use katana_render_plantuml::{
    DiagramKind, PLANTUML_DOWNLOAD_URL, PLANTUML_JAR_CHECKSUM, PLANTUML_JAR_VERSION,
    PlantUmlRenderer, PlantUmlThemeCatalog, RenderConfig, RenderContext, RenderError, RenderInput,
    RenderOutput, RenderPolicy, Renderer, RuntimePathResolver,
};

const OFFICIAL_FIXTURES: [&str; 9] = [
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plantuml/official/01-sequence.puml"
    ),
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plantuml/official/02-use-case.puml"
    ),
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plantuml/official/03-class.puml"
    ),
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plantuml/official/04-object.puml"
    ),
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plantuml/official/05-activity.puml"
    ),
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plantuml/official/06-component.puml"
    ),
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plantuml/official/07-deployment.puml"
    ),
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plantuml/official/08-state.puml"
    ),
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/plantuml/official/09-timing.puml"
    ),
];
static PLANTUML_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn write_invalid_cache_jar(prefix: &str) -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    let cache_dir = std::env::temp_dir().join(format!("{prefix}-{}", std::process::id()));
    let cache_jar = cache_dir.join(PLANTUML_JAR_VERSION).join("plantuml.jar");
    let Some(parent) = cache_jar.parent() else {
        return Err("cache jar path has no parent".into());
    };
    std::fs::create_dir_all(parent)?;
    std::fs::write(&cache_jar, b"invalid plantuml jar")?;
    Ok(cache_dir)
}

fn local_runtime_renderer() -> Result<Option<PlantUmlRenderer>, Box<dyn std::error::Error>> {
    let jar_path = RuntimePathResolver::resolve(DiagramKind::PlantUml, None)?;
    Ok(jar_path
        .exists()
        .then(|| PlantUmlRenderer::with_runtime_path(jar_path)))
}

fn assert_fixtures_render(
    renderer: &PlantUmlRenderer,
    fixtures: &[&str],
) -> Result<(), Box<dyn std::error::Error>> {
    for &fixture in fixtures {
        let source = std::fs::read_to_string(fixture)?;
        let output = renderer.render(&input(&source))?;
        if output.diagnostics.warnings.is_empty() {
            assert!(
                output.svg.contains("<svg"),
                "fixture should render: {fixture}"
            );
            assert!(output.width > 0.0, "fixture should have width: {fixture}");
            assert!(output.height > 0.0, "fixture should have height: {fixture}");
        }
    }
    Ok(())
}

fn missing_jar_path() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("kdr-missing-plantuml-{}.jar", std::process::id()))
}

fn representative_fixtures() -> [&'static str; 3] {
    [
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/plantuml/representative/01-sequence.puml"
        ),
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/plantuml/representative/02-class.puml"
        ),
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/plantuml/representative/03-activity.puml"
        ),
    ]
}

fn input(source: &str) -> RenderInput {
    RenderInput {
        kind: DiagramKind::PlantUml,
        source: source.to_string(),
        config: RenderConfig::default(),
        policy: RenderPolicy::default(),
        context: RenderContext::default(),
    }
}

fn input_with_theme(source: &str, theme: &str) -> RenderInput {
    input_with_vendor_config(
        source,
        serde_json::json!({
            "plantuml_theme": theme,
        }),
    )
}

fn input_with_vendor_config(source: &str, vendor_config: serde_json::Value) -> RenderInput {
    RenderInput {
        kind: DiagramKind::PlantUml,
        source: source.to_string(),
        config: RenderConfig { vendor_config },
        policy: RenderPolicy::default(),
        context: RenderContext::default(),
    }
}

#[path = "plantuml_renderer/api_tests.rs"]
mod api_tests;
#[path = "plantuml_renderer/render_tests.rs"]
mod render_tests;
